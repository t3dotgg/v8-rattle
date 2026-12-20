// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/register-allocator.cc, src/compiler/backend/register-allocator.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__algorithm::copy::__Cr_copy_T_T_T_128_8e2cf;
use crate::lib::__algorithm::copy_backward::copy_backward;
use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_68ed5;
use crate::lib::__algorithm::find_if::{
    __Cr_find_if_UseInterval_ptr_Lambda_UseInterval_ptr_UseInterval_ptr_Lambda_37_81a60,
    __Cr_find_if_UseInterval_ptr_Lambda_UseInterval_ptr_UseInterval_ptr_Lambda_37_9dc42,
    __Cr_find_if_const_UsePosition_ptr_ptr_Lambda_UsePosition_ptr_ptr_UsePosition_ptr_ptr_Lambda__32a74,
    __Cr_find_if_const_UsePosition_ptr_ptr_Lambda_UsePosition_ptr_ptr_UsePosition_ptr_ptr_Lambda__85ca4,
    __Cr_find_if_const_UsePosition_ptr_ptr_Lambda_UsePosition_ptr_ptr_UsePosition_ptr_ptr_Lambda__ca2dd,
    find_if_UsePosition_ptr_ptr_Lambda,
};
use crate::lib::__algorithm::iter_swap::__Cr_iter_swap_T_T_23_5e72f;
use crate::lib::__algorithm::lower_bound::{
    lower_bound_0c99, lower_bound_200d, lower_bound_780c, lower_bound_7ede, lower_bound_UseInterval_ptr_UseInterval,
    lower_bound_UseInterval_ptr_a474, lower_bound_a187, lower_bound_c909, lower_bound_daba,
};
use crate::lib::__algorithm::max::max_LifetimePosition;
use crate::lib::__algorithm::min::min_LifetimePosition;
use crate::lib::__algorithm::sort::{sort_e272, sort_f7bc};
use crate::lib::__algorithm::upper_bound::{upper_bound_7ae9, upper_bound_UseInterval_ptr_48cd, upper_bound_bab8};
use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_8eaa9, __policy_storage};
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_f178b;
use crate::lib::__iterator::prev::__Cr_prev_T_41_9bb1b;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_31f13, reverse_iterator};
use crate::lib::__optional::optional::optional_pair_UseInterval_UseInterval;
use crate::lib::__ostream::basic_ostream::{endl_i8_char_traits_i8, op_shl_StdoutStream_LifetimePosition_0};
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __tree_const_iterator_LiveRange_ptr_e887, __tree_iterator_1b75, __tree_iterator_4bc5,
    __tree_iterator_a2d3, __tree_iterator_bdb7, __tree_node_8293, __tree_node_d1cc,
};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, __Cr_make_pair_T_T_525_a8df9, get, pair, pair_fa6c};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{op_shl_i8_char_traits_i8, setw};
use crate::lib::map::{
    __Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_c0603, __map_iterator, map_310c, map_d304, map_df5e, map_i32_1478,
};
use crate::lib::set::multiset_LiveRange_ptr_9b38;
use crate::lib::sstream::ostringstream;
use crate::lib::string::basic_string;
use crate::opaque::__value_type_5775;
use crate::src::base::bit_field::{
    BitField_FastIterableState_0_2, BitField_FunctionKind_0_5, BitField_SlotUseKind_20_2, BitField_SpillType_24_2,
    BitField_UsePositionHintType_2_3, BitField_bool_12_1, BitField_bool_22_1, BitField_bool_23_1, BitField_bool_26_1,
    BitField_bool_27_1, BitField_bool_28_1, BitField_bool_5_1, BitField_bool_6_1, BitField_i32_6_6, BitField_i32_8_6,
    BitField_u8_14_6, base_kShift_185f4, base_kShift_195f7, base_kShift_1b599, base_kShift_20d63, base_kShift_39a91,
    base_kShift_46c08, base_kShift_5b854, base_kShift_a1b38, base_kShift_aba77, base_kShift_ac8b2, base_kShift_af837,
    base_kShift_c1c55, base_kShift_caed2, base_kShift_e82a8,
};
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_b1ce5};
use crate::src::base::small_map::{
    SmallMap_4241, SmallMap_4241_const_iterator, SmallMap_4241_iterator, SmallMap_aef9, SmallMap_aef9_iterator,
    SmallMap_b8ea, SmallMap_b8ea_iterator,
};
use crate::src::base::small_vector::{base_SmallVector_cb3a9, base_kInlineSize_d7631};
use crate::src::base::vector::{
    VectorOf_UseIntervalVector_ref, VectorOf_UsePositionVector_ref, base_VectorOf_T_256_aec57,
    base_VectorOf_T_usize_249_a1b3f, base_Vector_02473, base_Vector_d161b,
};
use crate::src::codegen::machine_type::{IsFloatingPoint, IsSimd128, MachineRepresentation, machine_representation};
use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::codegen::x64::register_x64::{
    Register, RegisterName, RegisterName_XMMRegister, RegisterName_YMMRegister, XMMRegister, YMMRegister, kFPAliasing,
    kReturnRegister0,
};
use crate::src::common::globals::{aliasing_kind, kMaxInt};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, Instruction, InstructionBlock, InstructionOperand, InstructionSequence,
    Instruction_GapPosition, LocationOperand, MoveOperands, ParallelMove, PhiInstruction, ReferenceMap, RpoNumber,
    UnallocatedOperand, op_shl_InstructionOperand_ref,
};
use crate::src::compiler::backend::register_allocation::{
    ByteWidthForStackSlot, GetAllocatableRegisterCodes, GetAllocatableRegisterCount, GetRegisterCount, RegisterKind,
    RegisterKindFor, register_kind,
};
use crate::src::compiler::backend::spill_placer::SpillPlacer;
use crate::src::compiler::frame::Frame;
use crate::src::copies::base::iterator::Reversed_302a;
use crate::src::copies::base::logging::{CmpGEImpl_i32_i32, CmpGTImpl_4f2d, CmpLTImpl_8a3e};
use crate::src::copies::lib::__algorithm::remove_if::remove_if_SpillRange_ptr_ptr_Lambda;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::sparse_bit_vector::{SparseBitVector, SparseBitVector_Iterator_};
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    DelayedInsertionMap, SmallZoneMap_5481, SmallZoneMap_TopLevelLiveRange_ptr_Dummy_16,
    SmallZoneMap_TopLevelLiveRange_ptr_i32_16, SmallZoneVector, ZoneMap_2d6a, ZoneMap_33f4,
    ZoneMultiset_LiveRange_ptr_0067, ZoneVector, ZoneVector_pair_TopLevelLiveRange_ptr_i32, internal_ZoneMap_b5bd3,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{op_eq_7002, tie_2657};

pub const kFloat32Bit: i32 = 131072;

pub const kSimd128Bit: i32 = 524288;

pub unsafe fn GetContainingLoop(
    sequence: *const InstructionSequence,
    block: *const InstructionBlock,
) -> *const InstructionBlock {
    let index = InstructionBlock::loop_header(block);
    if !index.IsValid() {
        return std::ptr::null::<InstructionBlock>();
    }
    InstructionSequence::InstructionBlockAt_const(sequence, index)
}

pub unsafe fn GetInstructionBlock(code: *const InstructionSequence, pos: LifetimePosition) -> *const InstructionBlock {
    InstructionSequence::GetInstructionBlock(code, pos.ToInstructionIndex())
}

pub unsafe fn GetLastInstruction(code: *mut InstructionSequence, block: *const InstructionBlock) -> *mut Instruction {
    InstructionSequence::InstructionAt(code, InstructionBlock::last_instruction_index(block))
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
            return a.second.Compare(b.second);
        }
        a.first < b.first
    }
}

impl UsePosition {
    pub unsafe fn ctor(
        this: *mut Self,
        pos: LifetimePosition,
        operand: *mut InstructionOperand,
        hint: *mut rt::c_void,
        hint_type: UsePositionHintType,
    ) {
        (*this).operand_ = operand;
        (*this).hint_ = hint;
        (*this).pos_ = pos;
        (*this).flags_ = 0;
        let mut register_beneficial = true;
        let mut type_ = use_position_type::kRegisterOrSlot;
        if !(*this).operand_.is_null() && (*(*this).operand_).IsUnallocated() {
            let unalloc = UnallocatedOperand::compiler_cast_InstructionOperand_ptr_cb71e((*this).operand_)
                as *const UnallocatedOperand;
            if (*unalloc).HasRegisterPolicy() {
                type_ = use_position_type::kRequiresRegister;
            } else if (*unalloc).HasSlotPolicy() {
                type_ = use_position_type::kRequiresSlot;
                register_beneficial = false;
            } else if (*unalloc).HasRegisterOrSlotOrConstantPolicy() {
                type_ = use_position_type::kRegisterOrSlotOrConstant;
                register_beneficial = false;
            } else {
                register_beneficial = !(*unalloc).HasRegisterOrSlotPolicy();
            }
        }
        (*this).flags_ = BitField_FastIterableState_0_2::base_encode_T_32665::<{ base_kShift_185f4 }>(type_)
            | BitField_UsePositionHintType_2_3::base_encode_T_32665::<{ base_kShift_e82a8 }>(hint_type)
            | BitField_bool_5_1::base_encode_bool_2f93b::<{ base_kShift_aba77 }>(register_beneficial)
            | BitField_i32_6_6::base_encode_i32_4bdc3::<{ BitField_i32_6_6::base_kMax_bf122 }, { base_kShift_1b599 }>(
                kUnassignedRegister,
            );
    }

    pub unsafe fn HasHint(this: *const Self) -> bool {
        let mut hint_register: i32 = 0;
        Self::HintRegister(this, &raw mut hint_register)
    }

    pub unsafe fn HintRegister(this: *const Self, register_code: *mut i32) -> bool {
        if (*this).hint_.is_null() {
            return false;
        }
        match BitField_UsePositionHintType_2_3::base_decode_u32_b9b77::<
            { BitField_UsePositionHintType_2_3::base_kMask_4ee9c },
            { base_kShift_e82a8 },
        >((*this).flags_)
        {
            use_position_hint_type::kNone | use_position_hint_type::kUnresolved => return false,
            use_position_hint_type::kUsePos => {
                let use_pos = (*this).hint_ as *mut Self;
                let assigned_register = BitField_i32_6_6::base_decode_u32_94e85::<
                    { BitField_i32_6_6::base_kMask_78bf0 },
                    { base_kShift_1b599 },
                >((*use_pos).flags_);
                if assigned_register == kUnassignedRegister {
                    return false;
                }
                *register_code = assigned_register;
                return true;
            }
            use_position_hint_type::kOperand => {
                let operand = (*this).hint_ as *mut InstructionOperand;
                *register_code =
                    (*LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(operand)).register_code();
                return true;
            }
            use_position_hint_type::kPhi => {
                let phi = (*this).hint_ as *mut RegisterAllocationData_PhiMapValue;
                let assigned_register = RegisterAllocationData_PhiMapValue::assigned_register(phi);
                if assigned_register == kUnassignedRegister {
                    return false;
                }
                *register_code = assigned_register;
                return true;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn HintTypeForOperand(op: *const InstructionOperand) -> UsePositionHintType {
        match (*op).kind() {
            InstructionOperand::CONSTANT | InstructionOperand::IMMEDIATE => return use_position_hint_type::kNone,
            InstructionOperand::UNALLOCATED => return use_position_hint_type::kUnresolved,
            InstructionOperand::ALLOCATED => {
                if InstructionOperand::IsRegister(op) || InstructionOperand::IsFPRegister(op) {
                    return use_position_hint_type::kOperand;
                } else {
                    return use_position_hint_type::kNone;
                }
            }
            InstructionOperand::PENDING | InstructionOperand::INVALID => {}
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ResolveHint(this: *mut Self, use_pos: *mut Self) {
        if BitField_UsePositionHintType_2_3::base_decode_u32_b9b77::<
            { BitField_UsePositionHintType_2_3::base_kMask_4ee9c },
            { base_kShift_e82a8 },
        >((*this).flags_)
            != use_position_hint_type::kUnresolved
        {
            return;
        }
        (*this).hint_ = use_pos as *mut rt::c_void;
        (*this).flags_ = BitField_UsePositionHintType_2_3::base_update_u32_T_a3d73::<
            { BitField_UsePositionHintType_2_3::base_kMask_4ee9c },
            { base_kShift_e82a8 },
        >((*this).flags_, use_position_hint_type::kUsePos);
    }
}

impl LifetimePosition {
    /// APIs to aid debugging. For general-stream APIs, use operator<<.
    pub unsafe fn Print(this: *const Self) {
        {
            rt::temp!(t_1, StdoutStream);
            StdoutStream::ctor(t_1.p());
            ostream::__Cr_op_shl_fn_54236(
                op_shl_StdoutStream_LifetimePosition_0(t_1.live(), *this) as *mut ostream,
                Some(endl_i8_char_traits_i8),
            );
        }
    }
}

impl LiveRange {
    pub unsafe fn ctor(
        this: *mut Self,
        relative_id: i32,
        rep: MachineRepresentation,
        top_level: *mut TopLevelLiveRange,
    ) {
        (*this).relative_id_ = relative_id;
        (*this).bits_ = 0;
        (*this).intervals_ = DoubleEndedSplitVector::<UseInterval>::new();
        (*this).positions_span_ = base_Vector_02473::<*mut UsePosition>::new();
        (*this).top_level_ = top_level;
        (*this).next_ = std::ptr::null_mut::<Self>();
        (*this).current_interval_ = DoubleEndedSplitVector::<UseInterval>::begin(&raw mut (*this).intervals_);
        (*this).current_hint_position_index_ = 0;
        (*this).next_start_ = LifetimePosition::new();
        (*this).start_ = LifetimePosition::new();
        (*this).end_ = LifetimePosition::new();
        (*this).bits_ = BitField_i32_8_6::base_encode_i32_4bdc3::<
            { BitField_i32_8_6::base_kMax_3c8bb },
            { base_kShift_20d63 },
        >(kUnassignedRegister)
            | BitField_FunctionKind_0_5::base_encode_T_32665::<{ base_kShift_185f4 }>(rep)
            | BitField_u8_14_6::base_encode_u8_0ad4d::<{ BitField_u8_14_6::base_kMax_a02ea }, { base_kShift_af837 }>(
                kUnassignedRegister as u8,
            );
    }

    pub unsafe fn set_assigned_register(this: *mut Self, reg: i32) {
        (*this).bits_ = BitField_i32_8_6::update_u32_i32::<
            { BitField_i32_8_6::base_kMask_95197 },
            { BitField_i32_8_6::base_kMax_3c8bb },
            { base_kShift_20d63 },
        >((*this).bits_, reg);
    }

    pub unsafe fn AttachToNext(this: *mut Self, zone: *mut Zone) {
        // Update cache for `TopLevelLiveRange::GetChildCovers()`.
        let children = &raw mut (*Self::TopLevel(this)).children_;
        ZoneVector::<*mut Self>::erase(
            children,
            lower_bound_a187(
                ZoneVector::<*mut Self>::begin(children),
                ZoneVector::<*mut Self>::end(children),
                &raw const (*this).next_,
                rt::zeroed!(LiveRangeOrdering),
            ),
        );
        // Merge use intervals.
        DoubleEndedSplitVector::<UseInterval>::Append(&raw mut (*this).intervals_, zone, (*(*this).next_).intervals_);
        // `start_` doesn't change.
        (*this).end_ = (*(*this).next_).end_;
        // Merge use positions.
        let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<*mut UsePosition>(
            (*this).positions_span_.end(),
            (*(*this).next_).positions_span_.begin(),
        );
        rt::check!(_cmp, V8_Fatal, c"positions_span_.end() == next_->positions_span_.begin()");
        (*this).positions_span_ = base_VectorOf_T_usize_249_a1b3f::<*mut UsePosition>(
            (*this).positions_span_.begin(),
            (*this).positions_span_.size().wrapping_add((*(*this).next_).positions_span_.size()),
        );
        // Join linked lists of live ranges.
        let old_next = (*this).next_;
        (*this).next_ = (*(*this).next_).next_;
        (*old_next).next_ = std::ptr::null_mut::<Self>();
    }

    pub unsafe fn Unspill(this: *mut Self) {
        Self::set_spilled(this, false);
        (*this).bits_ = BitField_i32_8_6::update_u32_i32::<
            { BitField_i32_8_6::base_kMask_95197 },
            { BitField_i32_8_6::base_kMax_3c8bb },
            { base_kShift_20d63 },
        >((*this).bits_, kUnassignedRegister);
    }

    pub unsafe fn Spill(this: *mut Self) {
        Self::set_spilled(this, true);
        (*this).bits_ = BitField_i32_8_6::update_u32_i32::<
            { BitField_i32_8_6::base_kMask_95197 },
            { BitField_i32_8_6::base_kMax_3c8bb },
            { base_kShift_20d63 },
        >((*this).bits_, kUnassignedRegister);
    }

    pub unsafe fn kind(this: *const Self) -> RegisterKind {
        if kFPAliasing == aliasing_kind::kIndependent && IsSimd128(Self::representation(this)) {
            register_kind::kSimd128
        } else if IsFloatingPoint(Self::representation(this)) {
            register_kind::kDouble
        } else {
            register_kind::kGeneral
        }
    }

    /// Returns false when no register is hinted, otherwise sets register_index.
    /// Uses {current_hint_position_index_} as a cache, and tries to update it.
    pub unsafe fn RegisterFromFirstHint(this: *mut Self, register_index: *mut i32) -> bool {
        if (*this).current_hint_position_index_ == (*this).positions_span_.size() {
            return false;
        }
        let mut needs_revisit = false;
        let mut pos_it = (*this).positions_span_.begin().add((*this).current_hint_position_index_);
        while pos_it != (*this).positions_span_.end() {
            if UsePosition::HintRegister(*pos_it, register_index) {
                break;
            }
            // Phi and use position hints can be assigned during allocation which
            // would invalidate the cached hint position. Make sure we revisit them.
            needs_revisit = needs_revisit
                || UsePosition::hint_type(*pos_it) == use_position_hint_type::kPhi
                || UsePosition::hint_type(*pos_it) == use_position_hint_type::kUsePos;
            pos_it = pos_it.add(1);
        }
        if !needs_revisit {
            (*this).current_hint_position_index_ =
                __Cr_distance_T_T_73_f178b::<*mut UsePosition>((*this).positions_span_.begin(), pos_it) as usize;
        }
        pos_it != (*this).positions_span_.end()
    }

    /// Returns use position in this live range that follows both start
    /// and last processed use position.
    pub unsafe fn NextUsePosition(this: *const Self, start: LifetimePosition) -> *const *mut UsePosition {
        lower_bound_0c99(
            (*this).positions_span_.cbegin(),
            (*this).positions_span_.cend(),
            &raw const start,
            LiveRange_NextUsePosition_Lambda { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRange_NextUsePosition_Lambda {
    pub _empty: u8,
}

impl LiveRange_NextUsePosition_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, use_: *mut UsePosition, start: LifetimePosition) -> bool {
        UsePosition::pos(use_).op_lt(start)
    }
}

impl LiveRange {
    /// Returns use position for which register is beneficial in this live
    /// range and which follows both start and last processed use position
    pub unsafe fn NextUsePositionRegisterIsBeneficial(this: *const Self, start: LifetimePosition) -> *mut UsePosition {
        let use_pos_it =
            __Cr_find_if_const_UsePosition_ptr_ptr_Lambda_UsePosition_ptr_ptr_UsePosition_ptr_ptr_Lambda__ca2dd(
                Self::NextUsePosition(this, start),
                (*this).positions_span_.cend(),
                LiveRange_NextUsePositionRegisterIsBeneficial_Lambda { _empty: 0 },
            );
        if use_pos_it == (*this).positions_span_.cend() { std::ptr::null_mut::<UsePosition>() } else { *use_pos_it }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRange_NextUsePositionRegisterIsBeneficial_Lambda {
    pub _empty: u8,
}

impl LiveRange_NextUsePositionRegisterIsBeneficial_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, pos: *const UsePosition) -> bool { UsePosition::RegisterIsBeneficial(pos) }
}

impl LiveRange {
    /// Returns lifetime position for which register is beneficial in this live
    /// range and which follows both start and last processed use position.
    pub unsafe fn NextLifetimePositionRegisterIsBeneficial(
        this: *const Self,
        start: *const LifetimePosition,
    ) -> LifetimePosition {
        let next_use = Self::NextUsePositionRegisterIsBeneficial(this, *start);
        if next_use.is_null() {
            return Self::End(this);
        }
        UsePosition::pos(next_use)
    }

    /// Returns use position for which spilling is detrimental in this live
    /// range and which follows both start and last processed use position
    pub unsafe fn NextUsePositionSpillDetrimental(this: *const Self, start: LifetimePosition) -> *mut UsePosition {
        let use_pos_it =
            __Cr_find_if_const_UsePosition_ptr_ptr_Lambda_UsePosition_ptr_ptr_UsePosition_ptr_ptr_Lambda__85ca4(
                Self::NextUsePosition(this, start),
                (*this).positions_span_.cend(),
                LiveRange_NextUsePositionSpillDetrimental_Lambda { _empty: 0 },
            );
        if use_pos_it == (*this).positions_span_.cend() { std::ptr::null_mut::<UsePosition>() } else { *use_pos_it }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRange_NextUsePositionSpillDetrimental_Lambda {
    pub _empty: u8,
}

impl LiveRange_NextUsePositionSpillDetrimental_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, pos: *const UsePosition) -> bool {
        UsePosition::type_(pos) == use_position_type::kRequiresRegister || UsePosition::SpillDetrimental(pos)
    }
}

impl LiveRange {
    /// Returns use position for which register is required in this live
    /// range and which follows both start and last processed use position
    pub unsafe fn NextRegisterPosition(this: *const Self, start: LifetimePosition) -> *mut UsePosition {
        let use_pos_it =
            __Cr_find_if_const_UsePosition_ptr_ptr_Lambda_UsePosition_ptr_ptr_UsePosition_ptr_ptr_Lambda__32a74(
                Self::NextUsePosition(this, start),
                (*this).positions_span_.cend(),
                LiveRange_NextRegisterPosition_Lambda { _empty: 0 },
            );
        if use_pos_it == (*this).positions_span_.cend() { std::ptr::null_mut::<UsePosition>() } else { *use_pos_it }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRange_NextRegisterPosition_Lambda {
    pub _empty: u8,
}

impl LiveRange_NextRegisterPosition_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, pos: *const UsePosition) -> bool {
        UsePosition::type_(pos) == use_position_type::kRequiresRegister
    }
}

impl LiveRange {
    /// Can this live range be spilled at this position.
    pub unsafe fn CanBeSpilled(this: *const Self, pos: LifetimePosition) -> bool {
        // We cannot spill a live range that has a use requiring a register
        // at the current or the immediate next position.
        let use_pos = Self::NextRegisterPosition(this, pos);
        if use_pos.is_null() {
            return true;
        }
        UsePosition::pos(use_pos).op_gt(pos.NextStart().End())
    }

    pub unsafe fn IsTopLevel(this: *const Self) -> bool { (*this).top_level_ as *const Self == this }

    pub unsafe fn GetAssignedOperand(this: *const Self) -> InstructionOperand {
        if Self::HasRegisterAssigned(this) {
            return AllocatedOperand::new(
                LocationOperand::REGISTER,
                Self::representation(this),
                Self::assigned_register(this),
            )
            .base
            .base;
        }
        if TopLevelLiveRange::HasSpillOperand(Self::TopLevel_const(this)) {
            let op = TopLevelLiveRange::GetSpillOperand(Self::TopLevel_const(this));
            return *op;
        }
        TopLevelLiveRange::GetSpillRangeOperand(Self::TopLevel_const(this)).base.base
    }

    pub unsafe fn FirstSearchIntervalForPosition(this: *mut Self, position: LifetimePosition) -> *mut UseInterval {
        if (*(*this).current_interval_).start().op_gt(position) {
            (*this).current_interval_ = lower_bound_UseInterval_ptr_a474(
                DoubleEndedSplitVector::<UseInterval>::begin(&raw mut (*this).intervals_),
                DoubleEndedSplitVector::<UseInterval>::end(&raw mut (*this).intervals_),
                &raw const position,
                LiveRange_FirstSearchIntervalForPosition_Lambda { _empty: 0 },
            );
        }
        (*this).current_interval_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRange_FirstSearchIntervalForPosition_Lambda {
    pub _empty: u8,
}

impl LiveRange_FirstSearchIntervalForPosition_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, interval: UseInterval, position: LifetimePosition) -> bool {
        interval.end().op_lt(position)
    }
}

impl LiveRange {
    pub unsafe fn AdvanceLastProcessedMarker(
        this: *mut Self,
        to_start_of: *mut UseInterval,
        but_not_past: LifetimePosition,
    ) {
        if (*to_start_of).start().op_gt(but_not_past) {
            return;
        }
        if (*to_start_of).start().op_gt((*(*this).current_interval_).start()) {
            (*this).current_interval_ = to_start_of;
        }
    }

    /// Splits this live range and links the resulting ranges together.
    /// Returns the child, which starts at position.
    /// All uses following the given position will be moved from this
    /// live range to the result live range.
    /// The current range will terminate at position, while result will start from
    /// position.
    pub unsafe fn SplitAt(this: *mut Self, position: LifetimePosition, zone: *mut Zone) -> *mut Self {
        let _cmp = CmpLTImpl_8a3e(Self::Start(this), position);
        rt::check!(_cmp, V8_Fatal, c"Start() < position");
        let _cmp = CmpGTImpl_4f2d(Self::End(this), position);
        rt::check!(_cmp, V8_Fatal, c"End() > position");
        let new_id = TopLevelLiveRange::GetNextChildId(Self::TopLevel(this));
        let result = Zone::New_LiveRange(zone, new_id, Self::representation(this), Self::TopLevel(this));
        // Partition original use intervals to the two live ranges.

        // Find the first interval that ends after the position. (This either needs
        // to be split or completely belongs to the split-off LiveRange.)
        let mut split_interval = upper_bound_UseInterval_ptr_48cd(
            DoubleEndedSplitVector::<UseInterval>::begin(&raw mut (*this).intervals_),
            DoubleEndedSplitVector::<UseInterval>::end(&raw mut (*this).intervals_),
            &raw const position,
            LiveRange_SplitAt_Lambda_405 { _empty: 0 },
        );
        let mut split_at_start = false;
        if (*split_interval).start().op_eq(position) {
            split_at_start = true;
        } else if UseInterval::Contains(split_interval, position) {
            let new_interval = UseInterval::SplitAt(split_interval, position);
            split_interval = DoubleEndedSplitVector::<UseInterval>::compiler_insert_Zone_ptr_T_T_600_d4947(
                &raw mut (*this).intervals_,
                zone,
                split_interval.add(1),
                &raw const new_interval,
            );
        }
        (*result).intervals_ =
            DoubleEndedSplitVector::<UseInterval>::SplitAt(&raw mut (*this).intervals_, split_interval);
        (*result).start_ = (*DoubleEndedSplitVector::<UseInterval>::front(&raw mut (*result).intervals_)).start();
        (*result).end_ = (*this).end_;
        (*this).end_ = (*DoubleEndedSplitVector::<UseInterval>::back(&raw mut (*this).intervals_)).end();
        // Partition use positions.
        let split_position_it: *mut *mut UsePosition = if split_at_start {
            // The split position coincides with the beginning of a use interval
            // (the end of a lifetime hole). Use at this position should be attributed
            // to the split child because split child owns use interval covering it.
            lower_bound_c909(
                (*this).positions_span_.begin(),
                (*this).positions_span_.end(),
                &raw const position,
                LiveRange_SplitAt_Lambda_433 { _empty: 0 },
            )
        } else {
            lower_bound_7ede(
                (*this).positions_span_.begin(),
                (*this).positions_span_.end(),
                &raw const position,
                LiveRange_SplitAt_Lambda_439 { _empty: 0 },
            )
        };
        let result_size =
            __Cr_distance_T_T_73_f178b::<*mut UsePosition>(split_position_it, (*this).positions_span_.end()) as usize;
        (*result).positions_span_ = base_VectorOf_T_usize_249_a1b3f::<*mut UsePosition>(split_position_it, result_size);
        base_Vector_02473::<*mut UsePosition>::Truncate(
            &raw mut (*this).positions_span_,
            (*this).positions_span_.size().wrapping_sub(result_size),
        );
        // Update or discard cached iteration state to make sure it does not point
        // to use positions and intervals that no longer belong to this live range.
        if (*this).current_hint_position_index_ >= (*this).positions_span_.size() {
            (*result).current_hint_position_index_ =
                (*this).current_hint_position_index_.wrapping_sub((*this).positions_span_.size());
            (*this).current_hint_position_index_ = 0;
        }
        (*this).current_interval_ = DoubleEndedSplitVector::<UseInterval>::begin(&raw mut (*this).intervals_);
        (*result).current_interval_ = DoubleEndedSplitVector::<UseInterval>::begin(&raw mut (*result).intervals_);
        (*result).top_level_ = Self::TopLevel(this);
        (*result).next_ = (*this).next_;
        (*this).next_ = result;
        // Update cache for `TopLevelLiveRange::GetChildCovers()`.
        let children = &raw mut (*Self::TopLevel(this)).children_;
        ZoneVector::<*mut Self>::insert(
            children,
            upper_bound_bab8(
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
pub struct LiveRange_SplitAt_Lambda_405 {
    pub _empty: u8,
}

impl LiveRange_SplitAt_Lambda_405 {
    #[inline]
    pub unsafe fn call(this: *const Self, position: LifetimePosition, interval: UseInterval) -> bool {
        position.op_lt(interval.end())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRange_SplitAt_Lambda_433 {
    pub _empty: u8,
}

impl LiveRange_SplitAt_Lambda_433 {
    #[inline]
    pub unsafe fn call(this: *const Self, use_pos: *const UsePosition, pos: LifetimePosition) -> bool {
        UsePosition::pos(use_pos).op_lt(pos)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRange_SplitAt_Lambda_439 {
    pub _empty: u8,
}

impl LiveRange_SplitAt_Lambda_439 {
    #[inline]
    pub unsafe fn call(this: *const Self, use_pos: *const UsePosition, pos: LifetimePosition) -> bool {
        UsePosition::pos(use_pos).op_le(pos)
    }
}

impl LiveRange {
    pub unsafe fn ConvertUsesToOperand(
        this: *mut Self,
        op: *const InstructionOperand,
        spill_op: *const InstructionOperand,
    ) {
        for pos in rt::values((*this).positions_span_.begin(), (*this).positions_span_.end()) {
            if !UsePosition::HasOperand(pos) {
                continue;
            }
            match UsePosition::type_(pos) {
                use_position_type::kRequiresSlot => {
                    InstructionOperand::ReplaceWith(UsePosition::operand(pos), spill_op);
                }
                use_position_type::kRequiresRegister
                | use_position_type::kRegisterOrSlot
                | use_position_type::kRegisterOrSlotOrConstant => {
                    InstructionOperand::ReplaceWith(UsePosition::operand(pos), op);
                }
                _ => {}
            }
        }
    }

    /// This implements an ordering on live ranges so that they are ordered by their
    /// start positions.  This is needed for the correctness of the register
    /// allocation algorithm.  If two live ranges start at the same offset then there
    /// is a tie breaker based on where the value is first used.  This part of the
    /// ordering is merely a heuristic.
    pub unsafe fn ShouldBeAllocatedBefore(this: *const Self, other: *const Self) -> bool {
        let start = Self::Start(this);
        let other_start = Self::Start(other);
        if start.op_eq(other_start) {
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
            if (*this).positions_span_.empty() && (*other).positions_span_.empty() {
                return TopLevelLiveRange::vreg(Self::TopLevel_const(this))
                    < TopLevelLiveRange::vreg(Self::TopLevel_const(other));
            }
            if (*this).positions_span_.empty() {
                return false;
            }
            if (*other).positions_span_.empty() {
                return true;
            }
            let pos = *(*this).positions_span_.front();
            let other_pos = *(*other).positions_span_.front();
            // To make the order total, handle the case where both positions are equal.
            if UsePosition::pos(pos).op_eq(UsePosition::pos(other_pos)) {
                return TopLevelLiveRange::vreg(Self::TopLevel_const(this))
                    < TopLevelLiveRange::vreg(Self::TopLevel_const(other));
            }
            return UsePosition::pos(pos).op_lt(UsePosition::pos(other_pos));
        }
        start.op_lt(other_start)
    }

    pub unsafe fn SetUseHints(this: *mut Self, register_index: i32) {
        for pos in rt::values((*this).positions_span_.begin(), (*this).positions_span_.end()) {
            if !UsePosition::HasOperand(pos) {
                continue;
            }
            match UsePosition::type_(pos) {
                use_position_type::kRequiresSlot => {}
                use_position_type::kRequiresRegister
                | use_position_type::kRegisterOrSlot
                | use_position_type::kRegisterOrSlotOrConstant => {
                    UsePosition::set_assigned_register(pos, register_index);
                }
                _ => {}
            }
        }
    }

    pub unsafe fn CanCover(this: *const Self, position: LifetimePosition) -> bool {
        if Self::IsEmpty(this) {
            return false;
        }
        Self::Start(this).op_le(position) && position.op_lt(Self::End(this))
    }

    pub unsafe fn Covers(this: *mut Self, position: LifetimePosition) -> bool {
        if !Self::CanCover(this, position) {
            return false;
        }
        let mut covers = false;
        let mut interval = Self::FirstSearchIntervalForPosition(this, position);
        while interval as *const UseInterval != DoubleEndedSplitVector::<UseInterval>::end_const(Self::intervals(this))
            && (*interval).start().op_le(position)
        {
            // The list of `UseInterval`s shall be sorted.
            if UseInterval::Contains(interval, position) {
                covers = true;
                break;
            }
            interval = interval.add(1);
        }
        if !covers && interval > DoubleEndedSplitVector::<UseInterval>::begin(&raw mut (*this).intervals_) {
            // To ensure that we advance {current_interval_} below, move back to the
            // last interval starting before position.
            interval = interval.sub(1);
        }
        Self::AdvanceLastProcessedMarker(this, interval, position);
        covers
    }

    pub unsafe fn NextEndAfter(this: *mut Self, position: LifetimePosition) -> LifetimePosition {
        // NOTE: A binary search was measured to be slower, e.g., on the binary from
        // https://crbug.com/v8/9529.
        let interval = __Cr_find_if_UseInterval_ptr_Lambda_UseInterval_ptr_UseInterval_ptr_Lambda_37_9dc42(
            Self::FirstSearchIntervalForPosition(this, position),
            DoubleEndedSplitVector::<UseInterval>::end(&raw mut (*this).intervals_),
            LiveRange_NextEndAfter_Lambda { position },
        );
        (*interval).end()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRange_NextEndAfter_Lambda {
    pub position: LifetimePosition,
}

impl LiveRange_NextEndAfter_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, interval: UseInterval) -> bool { interval.end().op_ge((*this).position) }
}

impl LiveRange {
    pub unsafe fn NextStartAfter(this: *mut Self, position: LifetimePosition) -> LifetimePosition {
        // NOTE: A binary search was measured to be slower, e.g., on the binary from
        // https://crbug.com/v8/9529.
        let interval = __Cr_find_if_UseInterval_ptr_Lambda_UseInterval_ptr_UseInterval_ptr_Lambda_37_81a60(
            Self::FirstSearchIntervalForPosition(this, position),
            DoubleEndedSplitVector::<UseInterval>::end(&raw mut (*this).intervals_),
            LiveRange_NextStartAfter_Lambda { position },
        );
        (*this).next_start_ = (*interval).start();
        (*this).next_start_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRange_NextStartAfter_Lambda {
    pub position: LifetimePosition,
}

impl LiveRange_NextStartAfter_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, interval: UseInterval) -> bool { interval.start().op_ge((*this).position) }
}

impl LiveRange {
    pub unsafe fn FirstIntersection(this: *mut Self, other: *mut Self) -> LifetimePosition {
        if Self::IsEmpty(this)
            || Self::IsEmpty(other)
            || Self::Start(other).op_gt(Self::End(this))
            || Self::Start(this).op_gt(Self::End(other))
        {
            return LifetimePosition::Invalid();
        }
        let min_end = *min_LifetimePosition(&Self::End(this), &Self::End(other));
        let mut b = DoubleEndedSplitVector::<UseInterval>::begin(&raw mut (*other).intervals_);
        let advance_last_processed_up_to = (*b).start();
        let mut a = Self::FirstSearchIntervalForPosition(this, (*b).start());
        while a as *const UseInterval != DoubleEndedSplitVector::<UseInterval>::end_const(Self::intervals(this))
            && b as *const UseInterval != DoubleEndedSplitVector::<UseInterval>::end_const(Self::intervals(other))
        {
            if (*a).start().op_gt(min_end) || (*b).start().op_gt(min_end) {
                break;
            }
            let cur_intersection = UseInterval::Intersect(a, b);
            if cur_intersection.IsValid() {
                return cur_intersection;
            }
            if (*a).start().op_lt((*b).start()) {
                a = a.add(1);
                if a as *const UseInterval == DoubleEndedSplitVector::<UseInterval>::end_const(Self::intervals(this))
                    || (*a).start().op_gt(Self::End(other))
                {
                    break;
                }
                Self::AdvanceLastProcessedMarker(this, a, advance_last_processed_up_to);
            } else {
                b = b.add(1);
            }
        }
        LifetimePosition::Invalid()
    }

    pub unsafe fn Print_RegisterConfiguration_ptr(
        this: *const Self,
        config: *const RegisterConfiguration,
        with_children: bool,
    ) {
        rt::local!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os = rt::guard(os);
        let mut wrapper = rt::room!(PrintableLiveRange);
        wrapper.register_configuration_ = config;
        let mut i = this;
        while !i.is_null() {
            wrapper.range_ = i;
            ostream::__Cr_op_shl_fn_54236(
                op_shl_PrintableLiveRange_ref(os as *mut ostream, &raw const wrapper),
                Some(endl_i8_char_traits_i8),
            );
            if !with_children {
                break;
            }
            i = Self::next(i);
        }
    }

    pub unsafe fn Print(this: *const Self, with_children: bool) {
        Self::Print_RegisterConfiguration_ptr(this, RegisterConfiguration::Default_(), with_children);
    }

    pub unsafe fn RegisterFromBundle(this: *const Self, hint: *mut i32) -> bool {
        let bundle = TopLevelLiveRange::get_bundle(Self::TopLevel_const(this));
        if bundle.is_null() || LiveRangeBundle::reg(bundle) == kUnassignedRegister {
            return false;
        }
        *hint = LiveRangeBundle::reg(bundle);
        true
    }

    pub unsafe fn UpdateBundleRegister(this: *const Self, reg: i32) {
        let bundle = TopLevelLiveRange::get_bundle(Self::TopLevel_const(this));
        if bundle.is_null() || LiveRangeBundle::reg(bundle) != kUnassignedRegister {
            return;
        }
        LiveRangeBundle::set_reg(bundle, reg);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TopLevelLiveRange_SpillMoveInsertionList {
    pub gap_index: i32,
    pub operand: *mut InstructionOperand,
    pub next: *mut TopLevelLiveRange_SpillMoveInsertionList,
}

impl TopLevelLiveRange_SpillMoveInsertionList {
    #[inline]
    pub unsafe fn new(gap_index: i32, operand: *mut InstructionOperand, next: *mut Self) -> Self {
        Self { gap_index, operand, next }
    }
}

impl TopLevelLiveRange {
    pub unsafe fn ctor(this: *mut Self, vreg: i32, rep: MachineRepresentation, zone: *mut Zone) {
        LiveRange::ctor(this as *mut LiveRange, 0, rep, this);
        (*this).vreg_ = vreg;
        (*this).last_child_id_ = 0;
        (*this).spill_start_index_ = kMaxInt;
        (*this).spill_operand_ = std::ptr::null_mut::<InstructionOperand>();
        (*this).spill_move_insertion_locations_ = std::ptr::null_mut::<TopLevelLiveRange_SpillMoveInsertionList>();
        (*this).bundle_ = std::ptr::null_mut::<LiveRangeBundle>();
        (*this).positions_ = DoubleEndedSplitVector::<*mut UsePosition>::new();
        (*this).children_ = ZoneVector::<*mut LiveRange>::new_T(
            initializer_list::<*mut LiveRange> {
                __begin_: &[this as *mut LiveRange] as *const [*mut LiveRange; 1] as *const *mut LiveRange,
                __size_: 1,
            },
            zone,
        );
        (*this).bits_ |= BitField_SpillType_24_2::base_encode_T_32665::<{ base_kShift_caed2 }>(
            top_level_live_range_spill_type::kNoSpillType,
        );
    }

    pub unsafe fn RecordSpillLocation(
        this: *mut Self,
        zone: *mut Zone,
        gap_index: i32,
        operand: *mut InstructionOperand,
    ) {
        (*this).spill_move_insertion_locations_ = Zone::internal_New_T_102_41a51::<
            TopLevelLiveRange_SpillMoveInsertionList,
        >(
            zone,
            TopLevelLiveRange_SpillMoveInsertionList::new(gap_index, operand, (*this).spill_move_insertion_locations_),
        );
    }

    /// Writes all moves from spill_move_insertion_locations_ to the schedule.
    pub unsafe fn CommitSpillMoves(this: *mut Self, data: *mut RegisterAllocationData) {
        let sequence = RegisterAllocationData::code(data);
        let zone = InstructionSequence::zone(sequence);
        let op = Self::GetSpillRangeOperand(this);
        let mut to_spill = (*this).spill_move_insertion_locations_;
        while !to_spill.is_null() {
            let instr = InstructionSequence::InstructionAt(sequence, (*to_spill).gap_index);
            let move_ = Instruction::GetOrCreateParallelMove(instr, Instruction::START, zone);
            ParallelMove::AddMove(move_, (*to_spill).operand, &raw const op.base.base);
            InstructionBlock::mark_needs_frame(Instruction::block(instr));
            to_spill = (*to_spill).next;
        }
    }

    /// Omits any moves from spill_move_insertion_locations_ that can be skipped.
    pub unsafe fn FilterSpillMoves(this: *mut Self, data: *mut RegisterAllocationData) {
        let might_be_duplicated = Self::has_slot_use(this) || LiveRange::spilled(this as *const LiveRange);
        let sequence = RegisterAllocationData::code(data);
        let op = Self::GetSpillRangeOperand(this);
        let mut previous: *mut TopLevelLiveRange_SpillMoveInsertionList =
            std::ptr::null_mut::<TopLevelLiveRange_SpillMoveInsertionList>();
        let mut to_spill = (*this).spill_move_insertion_locations_;
        while !to_spill.is_null() {
            let instr = InstructionSequence::InstructionAt(sequence, (*to_spill).gap_index);
            let move_ = Instruction::GetParallelMove(instr, Instruction::START);
            // Skip insertion if it's possible that the move exists already as a
            // constraint move from a fixed output register to a slot.
            let mut found = false;
            if !move_.is_null() && (might_be_duplicated || Self::has_preassigned_slot(this)) {
                for move_op in rt::values(
                    ZoneVector::<*mut MoveOperands>::begin(move_ as *mut ZoneVector<*mut MoveOperands>),
                    ZoneVector::<*mut MoveOperands>::end(move_ as *mut ZoneVector<*mut MoveOperands>),
                ) {
                    if MoveOperands::IsEliminated(move_op) {
                        continue;
                    }
                    if InstructionOperand::Equals(MoveOperands::source(move_op), (*to_spill).operand)
                        && InstructionOperand::Equals(MoveOperands::destination(move_op), &raw const op.base.base)
                    {
                        found = true;
                        if Self::has_preassigned_slot(this) {
                            MoveOperands::Eliminate(move_op);
                        }
                        break;
                    }
                }
            }
            if found || Self::has_preassigned_slot(this) {
                // Remove the item from the list.
                if previous.is_null() {
                    (*this).spill_move_insertion_locations_ = (*to_spill).next;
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

    pub unsafe fn SetSpillOperand(this: *mut Self, operand: *mut InstructionOperand) {
        Self::set_spill_type(this, top_level_live_range_spill_type::kSpillOperand);
        (*this).spill_operand_ = operand;
    }

    /// Spill range management.
    pub unsafe fn SetSpillRange(this: *mut Self, spill_range: *mut SpillRange) {
        Self::set_spill_type(this, top_level_live_range_spill_type::kSpillRange);
        *(*this).spill_range_() = spill_range;
    }

    pub unsafe fn GetSpillRangeOperand(this: *const Self) -> AllocatedOperand {
        let spill_range = Self::GetSpillRange(this);
        let index = SpillRange::assigned_slot(spill_range);
        AllocatedOperand::new(LocationOperand::STACK_SLOT, LiveRange::representation(this as *const LiveRange), index)
    }

    /// Returns the child `LiveRange` covering the given position, or `nullptr`
    /// if no such range exists. Uses a binary search.
    pub unsafe fn GetChildCovers(this: *mut Self, pos: LifetimePosition) -> *mut LiveRange {
        let child_it = lower_bound_daba(
            ZoneVector::<*mut LiveRange>::begin(&raw mut (*this).children_),
            ZoneVector::<*mut LiveRange>::end(&raw mut (*this).children_),
            &raw const pos,
            TopLevelLiveRange_GetChildCovers_Lambda { _empty: 0 },
        );
        if child_it == ZoneVector::<*mut LiveRange>::end(&raw mut (*this).children_)
            || !LiveRange::Covers(*child_it, pos)
        {
            std::ptr::null_mut::<LiveRange>()
        } else {
            *child_it
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TopLevelLiveRange_GetChildCovers_Lambda {
    pub _empty: u8,
}

impl TopLevelLiveRange_GetChildCovers_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, range: *const LiveRange, pos: LifetimePosition) -> bool {
        LiveRange::End(range).op_le(pos)
    }
}

impl TopLevelLiveRange {
    /// Shorten the most recently added interval by setting a new start.
    pub unsafe fn ShortenTo(this: *mut Self, start: LifetimePosition) {
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(c"Shorten live range %d to [%d\n".as_ptr(), rt::va!(Self::vreg(this), start.value()));
        }
        UseInterval::set_start(DoubleEndedSplitVector::<UseInterval>::front(&raw mut (*this).intervals_), start);
        (*this).start_ = start;
    }

    /// Add a new interval or a new use position to this live range.
    pub unsafe fn EnsureInterval(this: *mut Self, start: LifetimePosition, end: LifetimePosition, zone: *mut Zone) {
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(
                c"Ensure live range %d in interval [%d %d[\n".as_ptr(),
                rt::va!(Self::vreg(this), start.value(), end.value()),
            );
        }
        // Drop front intervals until intervals_.front().start() > end.
        let mut new_end = end;
        while !DoubleEndedSplitVector::<UseInterval>::empty(&raw const (*this).intervals_)
            && (*DoubleEndedSplitVector::<UseInterval>::front(&raw mut (*this).intervals_)).start().op_le(end)
        {
            if (*DoubleEndedSplitVector::<UseInterval>::front(&raw mut (*this).intervals_)).end().op_gt(end) {
                new_end = (*DoubleEndedSplitVector::<UseInterval>::front(&raw mut (*this).intervals_)).end();
            }
            DoubleEndedSplitVector::<UseInterval>::pop_front(&raw mut (*this).intervals_);
        }
        DoubleEndedSplitVector::<UseInterval>::push_front(
            &raw mut (*this).intervals_,
            zone,
            &UseInterval::new(start, new_end),
        );
        (*this).current_interval_ = DoubleEndedSplitVector::<UseInterval>::begin(&raw mut (*this).intervals_);
        if (*this).end_.op_lt(new_end) {
            (*this).end_ = new_end;
        }
        if (*this).start_.op_gt(start) {
            (*this).start_ = start;
        }
    }

    pub unsafe fn AddUseInterval(this: *mut Self, start: LifetimePosition, end: LifetimePosition, zone: *mut Zone) {
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(
                c"Add to live range %d interval [%d %d[\n".as_ptr(),
                rt::va!(Self::vreg(this), start.value(), end.value()),
            );
        }
        if DoubleEndedSplitVector::<UseInterval>::empty(&raw const (*this).intervals_) {
            DoubleEndedSplitVector::<UseInterval>::push_front(
                &raw mut (*this).intervals_,
                zone,
                &UseInterval::new(start, end),
            );
            (*this).start_ = start;
            (*this).end_ = end;
        } else {
            let first_interval = DoubleEndedSplitVector::<UseInterval>::front(&raw mut (*this).intervals_);
            if end.op_eq((*first_interval).start()) {
                // Coalesce directly adjacent intervals.
                UseInterval::set_start(first_interval, start);
                (*this).start_ = start;
            } else if end.op_lt((*first_interval).start()) {
                DoubleEndedSplitVector::<UseInterval>::push_front(
                    &raw mut (*this).intervals_,
                    zone,
                    &UseInterval::new(start, end),
                );
                (*this).start_ = start;
            } else {
                // Order of instruction's processing (see ProcessInstructions) guarantees
                // that each new use interval either precedes, intersects with or touches
                // the last added interval.
                UseInterval::set_start(
                    first_interval,
                    *min_LifetimePosition(&raw const start, &(*first_interval).start()),
                );
                UseInterval::set_end(first_interval, *max_LifetimePosition(&raw const end, &(*first_interval).end()));
                if (*this).start_.op_gt(start) {
                    (*this).start_ = start;
                }
                if (*this).end_.op_lt(end) {
                    (*this).end_ = end;
                }
            }
        }
        (*this).current_interval_ = DoubleEndedSplitVector::<UseInterval>::begin(&raw mut (*this).intervals_);
    }

    pub unsafe fn AddUsePosition(this: *mut Self, use_pos: *mut UsePosition, zone: *mut Zone) {
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(
                c"Add to live range %d use position %d\n".as_ptr(),
                rt::va!(Self::vreg(this), UsePosition::pos(use_pos).value()),
            );
        }
        // Since we `ProcessInstructions` in reverse, the `use_pos` is almost always
        // inserted at the front of `positions_`, hence (i) use linear instead of
        // binary search and (ii) grow towards the `kFront` exclusively on `insert`.
        let insert_it = find_if_UsePosition_ptr_ptr_Lambda(
            DoubleEndedSplitVector::<*mut UsePosition>::begin(&raw mut (*this).positions_),
            DoubleEndedSplitVector::<*mut UsePosition>::end(&raw mut (*this).positions_),
            TopLevelLiveRange_AddUsePosition_Lambda { use_pos },
        );
        DoubleEndedSplitVector::<*mut UsePosition>::compiler_insert_Zone_ptr_T_T_600_6f1b1(
            &raw mut (*this).positions_,
            zone,
            insert_it,
            &raw const use_pos,
        );
        (*this).positions_span_ = VectorOf_UsePositionVector_ref(&raw mut (*this).positions_);
        // We must not have child `LiveRange`s yet (e.g. from splitting), otherwise we
        // would have to adjust their `positions_span_` as well.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TopLevelLiveRange_AddUsePosition_Lambda {
    pub use_pos: *mut UsePosition,
}

impl TopLevelLiveRange_AddUsePosition_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, pos: *const UsePosition) -> bool {
        rt::zeroed!(UsePosition_Ordering).call((*this).use_pos, pos)
    }
}

pub unsafe fn op_shl_PrintableLiveRange_ref(
    os: *mut ostream,
    printable_range: *const PrintableLiveRange,
) -> *mut ostream {
    let range = (*printable_range).range_;
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(os, c"Range: ".as_ptr()),
                    TopLevelLiveRange::vreg(LiveRange::TopLevel_const(range)),
                ),
                c":".as_ptr(),
            ),
            LiveRange::relative_id(range),
        ),
        c" ".as_ptr(),
    );
    if TopLevelLiveRange::is_phi(LiveRange::TopLevel_const(range)) {
        op_shl_char_traits_i8_i8_ptr(os, c"phi ".as_ptr());
    }
    if TopLevelLiveRange::is_loop_phi(LiveRange::TopLevel_const(range)) {
        op_shl_char_traits_i8_i8_ptr(os, c"lphi ".as_ptr());
    }
    ostream::__Cr_op_shl_fn_54236(op_shl_char_traits_i8_i8_ptr(os, c"{".as_ptr()), Some(endl_i8_char_traits_i8));
    let range_1 = LiveRange::positions(range);
    for use_pos in rt::values(range_1.begin(), range_1.end()) {
        if UsePosition::HasOperand(use_pos) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl(op_shl_InstructionOperand_ref(os, UsePosition::operand(use_pos)), UsePosition::pos(use_pos)),
                c" ".as_ptr(),
            );
        }
    }
    ostream::__Cr_op_shl_fn_54236(os, Some(endl_i8_char_traits_i8));
    let range_2 = LiveRange::intervals(range);
    for interval in rt::each(
        DoubleEndedSplitVector::<UseInterval>::begin_const(range_2),
        DoubleEndedSplitVector::<UseInterval>::end_const(range_2),
    ) {
        UseInterval::PrettyPrint(interval, os);
        ostream::__Cr_op_shl_fn_54236(os, Some(endl_i8_char_traits_i8));
    }
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
    os
}

pub unsafe fn PrintBlockRow(os: *mut ostream, blocks: *const ZoneVector<*mut InstructionBlock>) {
    op_shl_char_traits_i8_i8_ptr(os, c"     ".as_ptr());
    for block in rt::values(
        ZoneVector::<*mut InstructionBlock>::begin_const(blocks),
        ZoneVector::<*mut InstructionBlock>::end_const(blocks),
    ) {
        let start_pos = LifetimePosition::GapFromInstructionIndex(InstructionBlock::first_instruction_index(block));
        let end_pos =
            LifetimePosition::GapFromInstructionIndex(InstructionBlock::last_instruction_index(block)).NextFullStart();
        let length = end_pos.value().wrapping_sub(start_pos.value());
        let kMaxPrefixLength: i32 = 32;
        rt::local!(buffer, [i8; 32]);
        let rpo_number = InstructionBlock::rpo_number(block).ToInt();
        let deferred_marker: *const i8 =
            if InstructionBlock::IsDeferred(block) { c"(deferred)".as_ptr() } else { rt::EMPTY.as_ptr() };
        let max_prefix_length = length.min(kMaxPrefixLength);
        let prefix: i32 = rt::snprintf(
            buffer as *mut i8,
            max_prefix_length as usize,
            c"[-B%d-%s".as_ptr(),
            rt::va!(rpo_number, deferred_marker),
        );
        op_shl_char_traits_i8_i8_ptr(os, buffer as *const i8);
        let remaining = length.wrapping_sub(prefix.min(max_prefix_length)).wrapping_sub(1);
        for _ in 0..remaining {
            op_shl_char_traits_i8(os, b'-' as i8);
        }
        op_shl_char_traits_i8(os, b']' as i8);
    }
    op_shl_char_traits_i8(os, b'\n' as i8);
}

impl LinearScanAllocator {
    pub unsafe fn PrintRangeRow(this: *mut Self, os: *mut ostream, toplevel: *const TopLevelLiveRange) {
        let mut position: i32 = 0;
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_i8_char_traits_i8(os, setw(3)), TopLevelLiveRange::vreg(toplevel)),
            c": ".as_ptr(),
        );
        let mut kind_string = std::ptr::null::<i8>();
        match TopLevelLiveRange::spill_type(toplevel) {
            top_level_live_range_spill_type::kSpillRange => {
                kind_string = c"ss".as_ptr();
            }
            top_level_live_range_spill_type::kSpillOperand => {
                kind_string = c"so".as_ptr();
            }
            top_level_live_range_spill_type::kNoSpillType => {
                kind_string = c"s?".as_ptr();
            }
            _ => {}
        }
        let mut range = toplevel as *const LiveRange;
        while !range.is_null() {
            let range_1 = LiveRange::intervals(range);
            for interval in rt::each(
                DoubleEndedSplitVector::<UseInterval>::begin_const(range_1),
                DoubleEndedSplitVector::<UseInterval>::end_const(range_1),
            ) {
                let start = (*interval).start();
                let end = (*interval).end();
                let _cmp = CmpGEImpl_i32_i32(start.value(), position);
                rt::check!(_cmp, V8_Fatal, c"start.value() >= position");
                while start.value() > position {
                    op_shl_char_traits_i8(os, b' ' as i8);
                    position += 1;
                }
                let length = end.value().wrapping_sub(start.value());
                let kMaxPrefixLength: i32 = 32;
                rt::local!(buffer, [i8; 32]);
                let max_prefix_length = length.wrapping_add(1).min(kMaxPrefixLength);
                let prefix: i32 = if LiveRange::spilled(range) {
                    rt::snprintf(buffer as *mut i8, max_prefix_length as usize, c"|%s".as_ptr(), rt::va!(kind_string))
                } else {
                    rt::snprintf(
                        buffer as *mut i8,
                        max_prefix_length as usize,
                        c"|%s".as_ptr(),
                        rt::va!(RegisterAllocator::RegisterName_MachineRepresentation(
                            this as *const RegisterAllocator,
                            LiveRange::assigned_register(range),
                            LiveRange::representation(range)
                        )),
                    )
                };
                op_shl_char_traits_i8_i8_ptr(os, buffer as *const i8);
                position = position.wrapping_add(prefix.min(max_prefix_length.wrapping_sub(1)));
                let _cmp = CmpGEImpl_i32_i32(end.value(), position);
                rt::check!(_cmp, V8_Fatal, c"end.value() >= position");
                let line_style: i8 = if LiveRange::spilled(range) { b'-' as i8 } else { b'=' as i8 };
                while end.value() > position {
                    op_shl_char_traits_i8(os, line_style);
                    position += 1;
                }
            }
            range = LiveRange::next(range);
        }
        op_shl_char_traits_i8(os, b'\n' as i8);
    }

    pub unsafe fn PrintRangeOverview(this: *mut Self) {
        rt::local!(os, ostringstream);
        ostringstream::ctor(os);
        let _os = rt::guard(os);
        PrintBlockRow(
            os as *mut ostream,
            InstructionSequence::instruction_blocks(RegisterAllocator::code(this as *const RegisterAllocator)),
        );
        let range_1 =
            RegisterAllocationData::fixed_live_ranges(RegisterAllocator::data(this as *const RegisterAllocator));
        for toplevel in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range_1),
            ZoneVector::<*mut TopLevelLiveRange>::end(range_1),
        ) {
            if toplevel.is_null() {
                continue;
            }
            Self::PrintRangeRow(this, os as *mut ostream, toplevel);
        }
        let mut rowcount: i32 = 0;
        let range_2 = RegisterAllocationData::live_ranges(RegisterAllocator::data(this as *const RegisterAllocator));
        for toplevel in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range_2),
            ZoneVector::<*mut TopLevelLiveRange>::end(range_2),
        ) {
            if !RegisterAllocator::CanProcessRange(this as *const RegisterAllocator, toplevel as *mut LiveRange) {
                continue;
            }
            let is_1 = rowcount % 10 == 0;
            rowcount = rowcount.wrapping_add(1);
            if is_1 {
                PrintBlockRow(
                    os as *mut ostream,
                    InstructionSequence::instruction_blocks(RegisterAllocator::code(this as *const RegisterAllocator)),
                );
            }
            Self::PrintRangeRow(this, os as *mut ostream, toplevel);
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            PrintF(
                c"%s\n".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    ostringstream::str__const(t_2.p(), os);
                    t_2.live()
                })),
            );
        }
    }
}

impl SpillRange {
    pub unsafe fn ctor(this: *mut Self, parent: *mut TopLevelLiveRange, zone: *mut Zone) {
        (*this).ranges_ = ZoneVector::<*mut TopLevelLiveRange>::new(zone);
        (*this).intervals_ = ZoneVector::<UseInterval>::new(zone);
        (*this).assigned_slot_ = Self::kUnassignedSlot;
        (*this).byte_width_ = ByteWidthForStackSlot(LiveRange::representation(parent as *const LiveRange));
        // Spill ranges are created for top level. This is so that, when merging
        // decisions are made, we consider the full extent of the virtual register,
        // and avoid clobbering it.
        let mut last_end = LifetimePosition::MaxPosition();
        let mut range = parent as *const LiveRange;
        while !range.is_null() {
            // Deep copy the `UseInterval`s, since the `LiveRange`s are subsequently
            // modified, so just storing those has correctness issues.
            let range_1 = LiveRange::intervals(range);
            for interval in rt::values(
                DoubleEndedSplitVector::<UseInterval>::begin_const(range_1),
                DoubleEndedSplitVector::<UseInterval>::end_const(range_1),
            ) {
                let can_coalesce = last_end.op_eq(interval.start());
                if can_coalesce {
                    UseInterval::set_end(ZoneVector::<UseInterval>::back(&raw mut (*this).intervals_), interval.end());
                } else {
                    ZoneVector::<UseInterval>::internal_push_back_T_8c5cf(
                        &raw mut (*this).intervals_,
                        &raw const interval,
                    );
                }
                last_end = interval.end();
            }
            range = LiveRange::next(range);
        }
        ZoneVector::<*mut TopLevelLiveRange>::internal_push_back_T_8c5cf(&raw mut (*this).ranges_, &raw const parent);
        TopLevelLiveRange::SetSpillRange(parent, this);
    }
}

/// Checks if the `UseInterval`s in `a` intersect with those in `b`.
/// Returns the two intervals that intersected, or `std::nullopt` if none did.
pub unsafe fn AreUseIntervalsIntersectingVector(
    mut a: base_Vector_d161b<UseInterval>,
    mut b: base_Vector_d161b<UseInterval>,
) -> optional_pair_UseInterval_UseInterval {
    if a.empty()
        || b.empty()
        || (*a.back()).end().op_le((*b.front()).start())
        || (*b.back()).end().op_le((*a.front()).start())
    {
        return optional_pair_UseInterval_UseInterval::__Cr_new_9b70d();
    }
    // `a` shall have less intervals then `b`.
    if a.size() > b.size() {
        __Cr_swap_T_T_41_4e003::<base_Vector_d161b<UseInterval>>(&raw mut a, &raw mut b);
    }
    let mut a_it = a.begin();
    // Advance `b` already to the interval that ends at or after `a_start`.
    let a_start = (*a.front()).start();
    let mut b_it = lower_bound_200d(
        b.begin(),
        b.end(),
        &raw const a_start,
        AreUseIntervalsIntersectingVector_Lambda { _empty: 0 },
    );
    while a_it != a.end() && b_it != b.end() {
        if (*a_it).end().op_le((*b_it).start()) {
            a_it = a_it.add(1);
        } else if (*b_it).end().op_le((*a_it).start()) {
            b_it = b_it.add(1);
        } else {
            return optional_pair_UseInterval_UseInterval::__Cr_new_T_389_979e9(__Cr_make_pair_T_T_525_a8df9::<
                UseInterval,
                UseInterval,
            >(*a_it, *b_it));
        }
    }
    optional_pair_UseInterval_UseInterval::__Cr_new_9b70d()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AreUseIntervalsIntersectingVector_Lambda {
    pub _empty: u8,
}

impl AreUseIntervalsIntersectingVector_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, interval: UseInterval, position: LifetimePosition) -> bool {
        interval.end().op_lt(position)
    }
}

/// Used by `LiveRangeBundle`s and `SpillRange`s, hence allow passing different
/// containers of `UseInterval`s, as long as they can be converted to a
/// `base::Vector` (which is essentially just a memory span).
pub unsafe fn AreUseIntervalsIntersecting_0d2a(
    a: *const ZoneVector<UseInterval>,
    b: *const ZoneVector<UseInterval>,
) -> optional_pair_UseInterval_UseInterval {
    AreUseIntervalsIntersectingVector(
        base_VectorOf_T_256_aec57::<UseInterval>(a),
        base_VectorOf_T_256_aec57::<UseInterval>(b),
    )
}

pub unsafe fn AreUseIntervalsIntersecting_18a3(
    a: *const ZoneVector<UseInterval>,
    b: *const DoubleEndedSplitVector<UseInterval>,
) -> optional_pair_UseInterval_UseInterval {
    AreUseIntervalsIntersectingVector(base_VectorOf_T_256_aec57::<UseInterval>(a), VectorOf_UseIntervalVector_ref(b))
}

impl SpillRange {
    pub unsafe fn TryMerge(this: *mut Self, other: *mut Self) -> bool {
        if Self::HasSlot(this) || Self::HasSlot(other) {
            return false;
        }
        if Self::byte_width(this) != Self::byte_width(other) {
            return false;
        }
        if optional_pair_UseInterval_UseInterval::__Cr_to_bool_const_f2ef7(&AreUseIntervalsIntersecting_0d2a(
            &raw const (*this).intervals_,
            &raw const (*other).intervals_,
        )) {
            return false;
        }
        // Merge vectors of `UseInterval`s.
        ZoneVector::<UseInterval>::internal_reserve_usize_5e1d3(
            &raw mut (*this).intervals_,
            ZoneVector::<UseInterval>::size(&raw const (*this).intervals_)
                .wrapping_add(ZoneVector::<UseInterval>::size(&raw const (*other).intervals_)),
        );
        for interval in rt::values(
            ZoneVector::<UseInterval>::begin(&raw mut (*other).intervals_),
            ZoneVector::<UseInterval>::end(&raw mut (*other).intervals_),
        ) {
            let insert_it = lower_bound_UseInterval_ptr_UseInterval(
                ZoneVector::<UseInterval>::begin(&raw mut (*this).intervals_),
                ZoneVector::<UseInterval>::end(&raw mut (*this).intervals_),
                &raw const interval,
            );
            // Since the intervals didn't intersect, they should also be unique.
            ZoneVector::<UseInterval>::insert(&raw mut (*this).intervals_, insert_it, 1, &raw const interval);
        }
        ZoneVector::<UseInterval>::internal_clear_b4641(&raw mut (*other).intervals_);
        // Merge vectors of `TopLevelLiveRange`s.
        for range in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(&raw mut (*other).ranges_),
            ZoneVector::<*mut TopLevelLiveRange>::end(&raw mut (*other).ranges_),
        ) {
            TopLevelLiveRange::SetSpillRange(range, this);
        }
        ZoneVector::<*mut TopLevelLiveRange>::internal_insert_T_T_T_332_debc1(
            &raw mut (*this).ranges_,
            ZoneVector::<*mut TopLevelLiveRange>::end(&raw mut (*this).ranges_),
            ZoneVector::<*mut TopLevelLiveRange>::begin(&raw mut (*other).ranges_),
            ZoneVector::<*mut TopLevelLiveRange>::end(&raw mut (*other).ranges_),
        );
        ZoneVector::<*mut TopLevelLiveRange>::internal_clear_b4641(&raw mut (*other).ranges_);
        true
    }

    pub unsafe fn Print(this: *const Self) {
        rt::local!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os = rt::guard(os);
        ostream::__Cr_op_shl_fn_54236(
            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"{".as_ptr()),
            Some(endl_i8_char_traits_i8),
        );
        for at_1 in rt::each(
            ZoneVector::<*mut TopLevelLiveRange>::begin_const(&raw const (*this).ranges_),
            ZoneVector::<*mut TopLevelLiveRange>::end_const(&raw const (*this).ranges_),
        ) {
            let range = *at_1 as *const TopLevelLiveRange;
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(os as *mut ostream, TopLevelLiveRange::vreg(range)),
                c" ".as_ptr(),
            );
        }
        ostream::__Cr_op_shl_fn_54236(os as *mut ostream, Some(endl_i8_char_traits_i8));
        for interval in rt::each(
            ZoneVector::<UseInterval>::begin_const(&raw const (*this).intervals_),
            ZoneVector::<UseInterval>::end_const(&raw const (*this).intervals_),
        ) {
            UseInterval::PrettyPrint(interval, os as *mut ostream);
            ostream::__Cr_op_shl_fn_54236(os as *mut ostream, Some(endl_i8_char_traits_i8));
        }
        ostream::__Cr_op_shl_fn_54236(
            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"}".as_ptr()),
            Some(endl_i8_char_traits_i8),
        );
    }
}

impl RegisterAllocationData_PhiMapValue {
    pub unsafe fn ctor(this: *mut Self, phi: *mut PhiInstruction, block: *const InstructionBlock, zone: *mut Zone) {
        (*this).phi_ = phi;
        (*this).block_ = block;
        (*this).incoming_operands_ = ZoneVector::<*mut InstructionOperand>::new(zone);
        (*this).assigned_register_ = kUnassignedRegister;
        ZoneVector::<*mut InstructionOperand>::internal_reserve_usize_5e1d3(
            &raw mut (*this).incoming_operands_,
            ZoneVector::<i32>::size(PhiInstruction::operands(phi)),
        );
    }

    pub unsafe fn AddOperand(this: *mut Self, operand: *mut InstructionOperand) {
        ZoneVector::<*mut InstructionOperand>::internal_push_back_T_8c5cf(
            &raw mut (*this).incoming_operands_,
            &raw const operand,
        );
    }

    pub unsafe fn CommitAssignment(this: *mut Self, assigned: *const InstructionOperand) {
        for operand in rt::values(
            ZoneVector::<*mut InstructionOperand>::begin(&raw mut (*this).incoming_operands_),
            ZoneVector::<*mut InstructionOperand>::end(&raw mut (*this).incoming_operands_),
        ) {
            InstructionOperand::ReplaceWith(operand, assigned);
        }
    }
}

impl RegisterAllocationData {
    pub unsafe fn ctor(
        this: *mut Self,
        config: *const RegisterConfiguration,
        zone: *mut Zone,
        frame: *mut Frame,
        code: *mut InstructionSequence,
        tick_counter: *mut TickCounter,
        debug_name: *const i8,
    ) {
        (*this).allocation_zone_ = zone;
        (*this).frame_ = frame;
        (*this).code_ = code;
        (*this).debug_name_ = debug_name;
        (*this).config_ = config;
        <internal_ZoneMap_b5bd3<i32, *mut RegisterAllocationData_PhiMapValue>>::ctor(
            &raw mut (*this).phi_map_,
            Self::allocation_zone(this),
        );
        (*this).live_in_sets_ = ZoneVector::<*mut SparseBitVector>::internal_new_usize_T_Zone_ptr_9f577(
            InstructionSequence::InstructionBlockCount(code) as usize,
            std::ptr::null_mut::<SparseBitVector>(),
            Self::allocation_zone(this),
        );
        (*this).live_out_sets_ = ZoneVector::<*mut SparseBitVector>::internal_new_usize_T_Zone_ptr_9f577(
            InstructionSequence::InstructionBlockCount(code) as usize,
            std::ptr::null_mut::<SparseBitVector>(),
            Self::allocation_zone(this),
        );
        (*this).live_ranges_ = ZoneVector::<*mut TopLevelLiveRange>::internal_new_usize_T_Zone_ptr_9f577(
            InstructionSequence::VirtualRegisterCount(code) as usize,
            std::ptr::null_mut::<TopLevelLiveRange>(),
            Self::allocation_zone(this),
        );
        (*this).fixed_live_ranges_ = ZoneVector::<*mut TopLevelLiveRange>::internal_new_usize_T_Zone_ptr_9f577(
            Self::kNumberOfFixedRangesPerRegister
                .wrapping_mul(RegisterConfiguration::num_general_registers(Self::config(this))) as usize,
            std::ptr::null_mut::<TopLevelLiveRange>(),
            Self::allocation_zone(this),
        );
        (*this).fixed_float_live_ranges_ = ZoneVector::<*mut TopLevelLiveRange>::new(Self::allocation_zone(this));
        (*this).fixed_double_live_ranges_ = ZoneVector::<*mut TopLevelLiveRange>::internal_new_usize_T_Zone_ptr_9f577(
            Self::kNumberOfFixedRangesPerRegister
                .wrapping_mul(RegisterConfiguration::num_double_registers(Self::config(this))) as usize,
            std::ptr::null_mut::<TopLevelLiveRange>(),
            Self::allocation_zone(this),
        );
        (*this).fixed_simd128_live_ranges_ = ZoneVector::<*mut TopLevelLiveRange>::new(Self::allocation_zone(this));
        (*this).delayed_references_ =
            ZoneVector::<RegisterAllocationData_DelayedReference>::new(Self::allocation_zone(this));
        (*this).assigned_registers_ = std::ptr::null_mut::<BitVector>();
        (*this).assigned_double_registers_ = std::ptr::null_mut::<BitVector>();
        (*this).preassigned_slot_ranges_ = ZoneVector_pair_TopLevelLiveRange_ptr_i32::new(zone);
        (*this).spill_state_ = ZoneVector::<ZoneVector<*mut LiveRange>>::new_usize_ZoneVector_LiveRange_ptr_Zone_ptr(
            InstructionSequence::InstructionBlockCount(code) as usize,
            &mut ZoneVector::<*mut LiveRange>::new(zone),
            zone,
        );
        (*this).tick_counter_ = tick_counter;
        ZoneMap_33f4::ctor(&raw mut (*this).slot_for_const_range_, zone);
        if kFPAliasing == aliasing_kind::kCombine {
            ZoneVector::<*mut TopLevelLiveRange>::internal_resize_usize_T_6a373(
                &raw mut (*this).fixed_float_live_ranges_,
                Self::kNumberOfFixedRangesPerRegister
                    .wrapping_mul(RegisterConfiguration::num_float_registers(Self::config(this)))
                    as usize,
                &std::ptr::null_mut::<TopLevelLiveRange>(),
            );
            ZoneVector::<*mut TopLevelLiveRange>::internal_resize_usize_T_6a373(
                &raw mut (*this).fixed_simd128_live_ranges_,
                Self::kNumberOfFixedRangesPerRegister
                    .wrapping_mul(RegisterConfiguration::num_simd128_registers(Self::config(this)))
                    as usize,
                &std::ptr::null_mut::<TopLevelLiveRange>(),
            );
        } else if kFPAliasing == aliasing_kind::kIndependent {
            ZoneVector::<*mut TopLevelLiveRange>::internal_resize_usize_T_6a373(
                &raw mut (*this).fixed_simd128_live_ranges_,
                Self::kNumberOfFixedRangesPerRegister
                    .wrapping_mul(RegisterConfiguration::num_simd128_registers(Self::config(this)))
                    as usize,
                &std::ptr::null_mut::<TopLevelLiveRange>(),
            );
        }
        // Eagerly initialize live ranges to avoid repeated null checks.
        let mut i: i32 = 0;
        while i < InstructionSequence::VirtualRegisterCount(code) {
            *ZoneVector::<*mut TopLevelLiveRange>::op_index(&raw mut (*this).live_ranges_, i as usize) =
                Self::NewLiveRange(this, i, Self::RepresentationFor(this, i));
            i += 1;
        }
        (*this).assigned_registers_ = Zone::New_BitVector(
            Self::code_zone(this),
            RegisterConfiguration::num_general_registers(Self::config(this)),
            Self::code_zone(this),
        );
        (*this).assigned_double_registers_ = Zone::New_BitVector(
            Self::code_zone(this),
            RegisterConfiguration::num_double_registers(Self::config(this)),
            Self::code_zone(this),
        );
        (*this).fixed_register_use_ = Zone::New_BitVector(
            Self::code_zone(this),
            RegisterConfiguration::num_general_registers(Self::config(this)),
            Self::code_zone(this),
        );
        (*this).fixed_fp_register_use_ = Zone::New_BitVector(
            Self::code_zone(this),
            RegisterConfiguration::num_double_registers(Self::config(this)),
            Self::code_zone(this),
        );
        if kFPAliasing == aliasing_kind::kIndependent {
            (*this).fixed_simd128_register_use_ = Zone::New_BitVector(
                Self::code_zone(this),
                RegisterConfiguration::num_simd128_registers(Self::config(this)),
                Self::code_zone(this),
            );
        }
        Frame::SetAllocatedRegisters(Self::frame(this), (*this).assigned_registers_);
        Frame::SetAllocatedDoubleRegisters(Self::frame(this), (*this).assigned_double_registers_);
    }

    pub unsafe fn AddGapMove(
        this: *mut Self,
        index: i32,
        position: Instruction_GapPosition,
        from: *const InstructionOperand,
        to: *const InstructionOperand,
    ) -> *mut MoveOperands {
        let instr = InstructionSequence::InstructionAt(Self::code(this), index);
        let moves = Instruction::GetOrCreateParallelMove(instr, position, Self::code_zone(this));
        ParallelMove::AddMove(moves, from, to)
    }

    pub unsafe fn RepresentationFor(this: *mut Self, virtual_register: i32) -> MachineRepresentation {
        InstructionSequence::GetRepresentation(Self::code(this), virtual_register)
    }

    pub unsafe fn GetLiveRangeFor(this: *mut Self, index: i32) -> *mut TopLevelLiveRange {
        let result = *ZoneVector::<*mut TopLevelLiveRange>::op_index(Self::live_ranges(this), index as usize);
        result
    }

    /// Creates a new live range.
    pub unsafe fn NewLiveRange(this: *mut Self, index: i32, rep: MachineRepresentation) -> *mut TopLevelLiveRange {
        Zone::New_TopLevelLiveRange(Self::allocation_zone(this), index, rep, Self::allocation_zone(this))
    }

    pub unsafe fn InitializePhiMap(
        this: *mut Self,
        block: *const InstructionBlock,
        phi: *mut PhiInstruction,
    ) -> *mut RegisterAllocationData_PhiMapValue {
        let map_value = Zone::New_PhiMapValue(Self::allocation_zone(this), phi, block, Self::allocation_zone(this));
        map_i32_1478::insert_pair_i32_PhiMapValue_ptr_0(
            &raw mut (*this).phi_map_.base,
            &mut __Cr_make_pair_T_T_525_9be21::<i32, *mut RegisterAllocationData_PhiMapValue>(
                PhiInstruction::virtual_register(phi),
                map_value,
            ),
        );
        map_value
    }

    pub unsafe fn GetPhiMapValueFor(this: *mut Self, virtual_register: i32) -> *mut RegisterAllocationData_PhiMapValue {
        let it = map_i32_1478::__Cr_find_i32_ref_c8631(&raw mut (*this).phi_map_.base, &raw const virtual_register);
        (*__map_iterator::<__tree_iterator_4bc5>::__Cr_op_arrow_const_f7497(&raw const it)).second
    }

    pub unsafe fn GetPhiMapValueFor_TopLevelLiveRange_ptr(
        this: *mut Self,
        top_range: *mut TopLevelLiveRange,
    ) -> *mut RegisterAllocationData_PhiMapValue {
        Self::GetPhiMapValueFor(this, TopLevelLiveRange::vreg(top_range))
    }

    pub unsafe fn ExistsUseWithoutDefinition(this: *mut Self) -> bool {
        let mut found = false;
        let range_1 = *ZoneVector::<*mut SparseBitVector>::op_index(Self::live_in_sets(this), 0);
        let mut begin_1 = SparseBitVector::begin(range_1);
        let end_1 = SparseBitVector::end(range_1);
        while begin_1.op_ne(end_1) {
            let operand_index = begin_1.op_deref();
            found = true;
            PrintF(c"Register allocator error: live v%d reached first block.\n".as_ptr(), rt::va!(operand_index));
            let range = Self::GetLiveRangeFor(this, operand_index) as *mut LiveRange;
            PrintF(
                c"  (first use is at position %d in instruction %d)\n".as_ptr(),
                rt::va!(
                    UsePosition::pos(*LiveRange::positions(range).front()).value(),
                    UsePosition::pos(*LiveRange::positions(range).front()).ToInstructionIndex()
                ),
            );
            if Self::debug_name(this).is_null() {
                PrintF(c"\n".as_ptr(), rt::va!());
            } else {
                PrintF(c"  (function: %s)\n".as_ptr(), rt::va!(Self::debug_name(this)));
            }
            SparseBitVector_Iterator_::op_inc(&raw mut begin_1);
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
    pub unsafe fn RangesDefinedInDeferredStayInDeferred(this: *mut Self) -> bool {
        let live_ranges_size = ZoneVector::<*mut TopLevelLiveRange>::size(Self::live_ranges(this));
        let range_1 = Self::live_ranges(this);
        for at_1 in rt::each(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range_1),
            ZoneVector::<*mut TopLevelLiveRange>::end(range_1),
        ) {
            let range = *at_1 as *const TopLevelLiveRange;
            // TODO(neis): crbug.com/831822
            let _cmp = CmpEQImpl_usize_usize(
                live_ranges_size,
                ZoneVector::<*mut TopLevelLiveRange>::size(Self::live_ranges(this)),
            );
            rt::check!(_cmp, V8_Fatal, c"live_ranges_size == live_ranges().size()");
            if LiveRange::IsEmpty(range as *const LiveRange)
                || !InstructionBlock::IsDeferred(InstructionSequence::GetInstructionBlock(
                    Self::code(this),
                    LiveRange::Start(range as *const LiveRange).ToInstructionIndex(),
                ))
            {
                continue;
            }
            let range_2 = LiveRange::intervals(range as *const LiveRange);
            for interval in rt::each(
                DoubleEndedSplitVector::<UseInterval>::begin_const(range_2),
                DoubleEndedSplitVector::<UseInterval>::end_const(range_2),
            ) {
                let first = (*interval).FirstGapIndex();
                let last = (*interval).LastGapIndex();
                let mut instr = first;
                while instr <= last {
                    let block =
                        InstructionSequence::GetInstructionBlock(Self::code(this), instr) as *const InstructionBlock;
                    if !InstructionBlock::IsDeferred(block) {
                        return false;
                    }
                    instr = InstructionBlock::last_instruction_index(block).wrapping_add(1);
                }
            }
        }
        true
    }

    pub unsafe fn AssignSpillRangeToLiveRange(this: *mut Self, range: *mut TopLevelLiveRange) -> *mut SpillRange {
        Zone::New_SpillRange(Self::allocation_zone(this), range, Self::allocation_zone(this))
    }

    pub unsafe fn MarkFixedUse(this: *mut Self, rep: MachineRepresentation, index: i32) {
        match rep {
            machine_representation::kFloat16
            | machine_representation::kFloat32
            | machine_representation::kSimd128
            | machine_representation::kSimd256 => {
                if kFPAliasing == aliasing_kind::kOverlap {
                    BitVector::Add((*this).fixed_fp_register_use_, index);
                } else if kFPAliasing == aliasing_kind::kIndependent {
                    if rep == machine_representation::kFloat16 || rep == machine_representation::kFloat32 {
                        BitVector::Add((*this).fixed_fp_register_use_, index);
                    } else {
                        BitVector::Add((*this).fixed_simd128_register_use_, index);
                    }
                } else {
                    let mut alias_base_index: i32 = -1;
                    let mut aliases = RegisterConfiguration::GetAliases(
                        Self::config(this),
                        rep,
                        index,
                        machine_representation::kFloat64,
                        &raw mut alias_base_index,
                    );
                    while {
                        let v_1 = aliases;
                        aliases = v_1.wrapping_sub(1);
                        v_1
                    } != 0
                    {
                        let aliased_reg = alias_base_index.wrapping_add(aliases);
                        BitVector::Add((*this).fixed_fp_register_use_, aliased_reg);
                    }
                }
            }
            machine_representation::kFloat64 => {
                BitVector::Add((*this).fixed_fp_register_use_, index);
            }
            _ => {
                BitVector::Add((*this).fixed_register_use_, index);
            }
        }
    }

    pub unsafe fn HasFixedUse(this: *mut Self, rep: MachineRepresentation, index: i32) -> bool {
        match rep {
            machine_representation::kFloat16
            | machine_representation::kFloat32
            | machine_representation::kSimd128
            | machine_representation::kSimd256 => {
                if kFPAliasing == aliasing_kind::kOverlap {
                    BitVector::Contains((*this).fixed_fp_register_use_, index)
                } else if kFPAliasing == aliasing_kind::kIndependent {
                    if rep == machine_representation::kFloat16 || rep == machine_representation::kFloat32 {
                        BitVector::Contains((*this).fixed_fp_register_use_, index)
                    } else {
                        BitVector::Contains((*this).fixed_simd128_register_use_, index)
                    }
                } else {
                    let mut alias_base_index: i32 = -1;
                    let mut aliases = RegisterConfiguration::GetAliases(
                        Self::config(this),
                        rep,
                        index,
                        machine_representation::kFloat64,
                        &raw mut alias_base_index,
                    );
                    let mut result = false;
                    while {
                        let v_1 = aliases;
                        aliases = v_1.wrapping_sub(1);
                        v_1
                    } != 0
                        && !result
                    {
                        let aliased_reg = alias_base_index.wrapping_add(aliases);
                        result |= BitVector::Contains((*this).fixed_fp_register_use_, aliased_reg);
                    }
                    result
                }
            }
            machine_representation::kFloat64 => BitVector::Contains((*this).fixed_fp_register_use_, index),
            _ => BitVector::Contains((*this).fixed_register_use_, index),
        }
    }

    pub unsafe fn MarkAllocated(this: *mut Self, rep: MachineRepresentation, index: i32) {
        match rep {
            machine_representation::kFloat16
            | machine_representation::kFloat32
            | machine_representation::kSimd128
            | machine_representation::kSimd256 => {
                if kFPAliasing == aliasing_kind::kOverlap {
                    BitVector::Add((*this).assigned_double_registers_, index);
                } else if kFPAliasing == aliasing_kind::kIndependent {
                    if rep == machine_representation::kFloat16 || rep == machine_representation::kFloat32 {
                        BitVector::Add((*this).assigned_double_registers_, index);
                    }
                } else {
                    let mut alias_base_index: i32 = -1;
                    let mut aliases = RegisterConfiguration::GetAliases(
                        Self::config(this),
                        rep,
                        index,
                        machine_representation::kFloat64,
                        &raw mut alias_base_index,
                    );
                    while {
                        let v_1 = aliases;
                        aliases = v_1.wrapping_sub(1);
                        v_1
                    } != 0
                    {
                        let aliased_reg = alias_base_index.wrapping_add(aliases);
                        BitVector::Add((*this).assigned_double_registers_, aliased_reg);
                    }
                }
            }
            machine_representation::kFloat64 => {
                BitVector::Add((*this).assigned_double_registers_, index);
            }
            _ => {
                BitVector::Add((*this).assigned_registers_, index);
            }
        }
    }

    pub unsafe fn IsBlockBoundary(this: *const Self, pos: LifetimePosition) -> bool {
        pos.IsFullStart()
            && (pos.ToInstructionIndex() as usize
                == ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions(Self::code(this)))
                || InstructionBlock::code_start(InstructionSequence::GetInstructionBlock(
                    Self::code(this),
                    pos.ToInstructionIndex(),
                )) == pos.ToInstructionIndex())
    }
}

impl ConstraintBuilder {
    pub unsafe fn ctor(this: *mut Self, data: *mut RegisterAllocationData) { (*this).data_ = data; }

    pub unsafe fn AllocateFixed(
        this: *mut Self,
        operand: *mut UnallocatedOperand,
        pos: i32,
        is_tagged: bool,
        is_input: bool,
        is_output: bool,
    ) {
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(c"Allocating fixed reg for op %d\n".as_ptr(), rt::va!((*operand).virtual_register()));
        }
        let mut rep = InstructionSequence::DefaultRepresentation();
        let virtual_register = (*operand).virtual_register();
        if virtual_register != InstructionOperand::kInvalidVirtualRegister {
            rep = RegisterAllocationData::RepresentationFor(Self::data(this), virtual_register);
        }
        let allocated: InstructionOperand = if (*operand).HasFixedSlotPolicy() {
            // A fixed slot is only ever used for ABI-visible locations (e.g. a wasm
            // return value spilled to its caller frame slot), and Simd256 is never
            // an ABI-visible type. So a Simd256 representation here can only come
            // from an ExtractF128 node with lane 0 that got elided and aliased to
            // its Simd256 input (see VisitExtractF128 on x64). Narrow it back to
            // Simd128 so the move only writes the low 128 bits into the fixed slot,
            // instead of overwriting the adjacent stack slot with the upper 128
            // bits of the aliased Simd256 value.
            if rep == machine_representation::kSimd256 {
                rep = machine_representation::kSimd128;
            }
            AllocatedOperand::new(LocationOperand::STACK_SLOT, rep, (*operand).fixed_slot_index()).base.base
        } else if (*operand).HasFixedRegisterPolicy() {
            AllocatedOperand::new(LocationOperand::REGISTER, rep, (*operand).fixed_register_index()).base.base
        } else if (*operand).HasFixedFPRegisterPolicy() {
            if !(rep == machine_representation::kFloat16 || rep == machine_representation::kFloat32) {
                if rep != machine_representation::kFloat64 {
                    if rep == machine_representation::kSimd128 {
                        // The ExtractF128 node with lane 0 to Simd128 maybe elided as alias to
                        // the corresponding Simd256 ymm register on x64.
                    } else if rep != machine_representation::kSimd256 {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
            }
            AllocatedOperand::new(LocationOperand::REGISTER, rep, (*operand).fixed_register_index()).base.base
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code")
        };
        if is_input && InstructionOperand::IsAnyRegister(&raw const allocated) {
            RegisterAllocationData::MarkFixedUse(Self::data(this), rep, (*operand).fixed_register_index());
        }
        InstructionOperand::ReplaceWith(operand as *mut InstructionOperand, &raw const allocated);
        if is_tagged {
            if FlagValues::trace_turbo_alloc.to_bool() {
                PrintF(c"Fixed reg is tagged at %d\n".as_ptr(), rt::va!(pos));
            }
            let instr = InstructionSequence::InstructionAt(Self::code(this), pos);
            if Instruction::HasReferenceMap(instr) {
                ReferenceMap::RecordReference(
                    Instruction::reference_map(instr),
                    AllocatedOperand::compiler_cast_InstructionOperand_ptr_68857(operand as *mut InstructionOperand),
                );
            }
        }
    }

    /// Phase 1 : insert moves to account for fixed register operands.
    pub unsafe fn MeetRegisterConstraints(this: *mut Self) {
        let range_1 = InstructionSequence::instruction_blocks(Self::code(this));
        for block in rt::values(
            ZoneVector::<*mut InstructionBlock>::begin_const(range_1),
            ZoneVector::<*mut InstructionBlock>::end_const(range_1),
        ) {
            TickCounter::TickAndMaybeEnterSafepoint(RegisterAllocationData::tick_counter((*this).data_));
            Self::MeetRegisterConstraints_InstructionBlock_ptr(this, block);
        }
    }

    pub unsafe fn MeetRegisterConstraints_InstructionBlock_ptr(this: *mut Self, block: *const InstructionBlock) {
        let start = InstructionBlock::first_instruction_index(block);
        let end = InstructionBlock::last_instruction_index(block);
        let mut i = start;
        while i <= end {
            Self::MeetConstraintsBefore(this, i);
            if i != end {
                Self::MeetConstraintsAfter(this, i);
            }
            i = i.wrapping_add(1);
        }
        // Meet register constraints for the instruction in the end.
        Self::MeetRegisterConstraintsForLastInstructionInBlock(this, block);
    }

    pub unsafe fn MeetRegisterConstraintsForLastInstructionInBlock(this: *mut Self, block: *const InstructionBlock) {
        let end = InstructionBlock::last_instruction_index(block);
        let last_instruction = InstructionSequence::InstructionAt(Self::code(this), end);
        let mut i: usize = 0;
        while i < Instruction::OutputCount(last_instruction) {
            let output_operand = Instruction::OutputAt(last_instruction, i);
            let output = UnallocatedOperand::compiler_cast_InstructionOperand_ptr_cb71e(output_operand);
            let output_vreg = (*output).virtual_register();
            let range = RegisterAllocationData::GetLiveRangeFor(Self::data(this), output_vreg);
            let mut assigned = false;
            if (*output).HasFixedPolicy() {
                Self::AllocateFixed(this, output, -1, false, false, true);
                // This value is produced on the stack, we never need to spill it.
                if InstructionOperand::IsStackSlot(output as *const InstructionOperand) {
                    TopLevelLiveRange::SetSpillOperand(
                        range,
                        LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(output as *mut InstructionOperand)
                            as *mut InstructionOperand,
                    );
                    TopLevelLiveRange::SetSpillStartIndex(range, end);
                    assigned = true;
                }
                let range_1 = InstructionBlock::successors_const(block);
                for succ in
                    rt::each(ZoneVector::<RpoNumber>::begin_const(range_1), ZoneVector::<RpoNumber>::end_const(range_1))
                {
                    let successor =
                        InstructionSequence::InstructionBlockAt(Self::code(this), *succ) as *const InstructionBlock;
                    let gap_index = InstructionBlock::first_instruction_index(successor);
                    // Create an unconstrained operand for the same virtual register
                    // and insert a gap move from the fixed output to the operand.
                    let output_copy =
                        UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::REGISTER_OR_SLOT, output_vreg);
                    RegisterAllocationData::AddGapMove(
                        Self::data(this),
                        gap_index,
                        Instruction::START,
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
                        InstructionSequence::InstructionBlockAt(Self::code(this), *succ) as *const InstructionBlock;
                    let gap_index = InstructionBlock::first_instruction_index(successor);
                    TopLevelLiveRange::RecordSpillLocation(
                        range,
                        Self::allocation_zone(this),
                        gap_index,
                        output as *mut InstructionOperand,
                    );
                    TopLevelLiveRange::SetSpillStartIndex(range, gap_index);
                }
            }
            i += 1;
        }
    }

    pub unsafe fn MeetConstraintsAfter(this: *mut Self, instr_index: i32) {
        let first = InstructionSequence::InstructionAt(Self::code(this), instr_index);
        // Handle fixed temporaries.
        let mut i: usize = 0;
        while i < Instruction::TempCount(first) {
            let temp = UnallocatedOperand::compiler_cast_InstructionOperand_ptr_cb71e(Instruction::TempAt(first, i));
            if (*temp).HasFixedPolicy() {
                Self::AllocateFixed(this, temp, instr_index, false, false, false);
            }
            i += 1;
        }
        // Handle constant/fixed output operands.
        let mut i: usize = 0;
        while i < Instruction::OutputCount(first) {
            'next: {
                let output = Instruction::OutputAt(first, i);
                if (*output).IsConstant() {
                    let output_vreg =
                        (*ConstantOperand::compiler_cast_InstructionOperand_ptr_50454(output)).virtual_register();
                    let range = RegisterAllocationData::GetLiveRangeFor(Self::data(this), output_vreg);
                    TopLevelLiveRange::SetSpillStartIndex(range, instr_index.wrapping_add(1));
                    TopLevelLiveRange::SetSpillOperand(range, output);
                    break 'next;
                }
                let first_output = UnallocatedOperand::compiler_cast_InstructionOperand_ptr_cb71e(output);
                let range =
                    RegisterAllocationData::GetLiveRangeFor(Self::data(this), (*first_output).virtual_register());
                let mut assigned = false;
                if (*first_output).HasFixedPolicy() {
                    let output_vreg = (*first_output).virtual_register();
                    let output_copy =
                        UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::REGISTER_OR_SLOT, output_vreg);
                    let is_tagged = InstructionSequence::IsReference(Self::code(this), output_vreg);
                    if (*first_output).HasSecondaryStorage() {
                        TopLevelLiveRange::MarkHasPreassignedSlot(range);
                        ZoneVector_pair_TopLevelLiveRange_ptr_i32::internal_push_back_T_687cb(
                            RegisterAllocationData::preassigned_slot_ranges(Self::data(this)),
                            &mut __Cr_make_pair_T_T_525_9be21::<*mut TopLevelLiveRange, i32>(
                                range,
                                (*first_output).GetSecondaryStorage(),
                            ),
                        );
                    }
                    Self::AllocateFixed(this, first_output, instr_index, is_tagged, false, true);
                    // This value is produced on the stack, we never need to spill it.
                    if InstructionOperand::IsStackSlot(first_output as *const InstructionOperand) {
                        TopLevelLiveRange::SetSpillOperand(
                            range,
                            LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(
                                first_output as *mut InstructionOperand,
                            ) as *mut InstructionOperand,
                        );
                        TopLevelLiveRange::SetSpillStartIndex(range, instr_index.wrapping_add(1));
                        assigned = true;
                    }
                    RegisterAllocationData::AddGapMove(
                        Self::data(this),
                        instr_index.wrapping_add(1),
                        Instruction::START,
                        first_output as *const InstructionOperand,
                        &raw const output_copy.base,
                    );
                }
                // Make sure we add a gap move for spilling (if we have not done
                // so already).
                if !assigned {
                    TopLevelLiveRange::RecordSpillLocation(
                        range,
                        Self::allocation_zone(this),
                        instr_index.wrapping_add(1),
                        first_output as *mut InstructionOperand,
                    );
                    TopLevelLiveRange::SetSpillStartIndex(range, instr_index.wrapping_add(1));
                }
            }
            i += 1;
        }
    }

    pub unsafe fn MeetConstraintsBefore(this: *mut Self, instr_index: i32) {
        let second = InstructionSequence::InstructionAt(Self::code(this), instr_index);
        // Handle fixed input operands of second instruction.
        let mut spilled_consts: *mut ZoneVector<*mut TopLevelLiveRange> =
            std::ptr::null_mut::<ZoneVector<*mut TopLevelLiveRange>>();
        let mut i: usize = 0;
        while i < Instruction::InputCount(second) {
            'next: {
                let input = Instruction::InputAt(second, i);
                if (*input).IsImmediate() {
                    // Ignore immediates.
                    break 'next;
                }
                let cur_input = UnallocatedOperand::compiler_cast_InstructionOperand_ptr_cb71e(input);
                if (*cur_input).HasSlotPolicy() {
                    let mut range =
                        RegisterAllocationData::GetLiveRangeFor(Self::data(this), (*cur_input).virtual_register());
                    if TopLevelLiveRange::HasSpillOperand(range)
                        && (*TopLevelLiveRange::GetSpillOperand(range)).IsConstant()
                    {
                        let mut already_spilled = false;
                        if spilled_consts.is_null() {
                            spilled_consts = Zone::internal_New_T_102_41a51::<ZoneVector<*mut TopLevelLiveRange>>(
                                Self::allocation_zone(this),
                                ZoneVector::<*mut TopLevelLiveRange>::new(Self::allocation_zone(this)),
                            );
                        } else {
                            let mut it = __Cr_find_T_T_T_232_68ed5::<TopLevelLiveRange>(
                                ZoneVector::<*mut TopLevelLiveRange>::begin(spilled_consts),
                                ZoneVector::<*mut TopLevelLiveRange>::end(spilled_consts),
                                &raw const range,
                            );
                            already_spilled = it != ZoneVector::<*mut TopLevelLiveRange>::end(spilled_consts);
                        }
                        let mut it = map_d304::find(
                            RegisterAllocationData::slot_for_const_range(Self::data(this)) as *mut map_d304,
                            &raw const range,
                        );
                        if __Cr_op_eq_T_T_414b9::<*mut TopLevelLiveRange, *mut AllocatedOperand, __tree_node_8293>(
                            it,
                            map_d304::end(
                                RegisterAllocationData::slot_for_const_range(Self::data(this)) as *mut map_d304
                            ),
                        ) {
                            let width = ByteWidthForStackSlot(LiveRange::representation(range as *const LiveRange));
                            let index = Frame::AllocateSpillSlot(
                                RegisterAllocationData::frame(Self::data(this)),
                                width,
                                0,
                                false,
                            );
                            let mut slot = AllocatedOperand::New(
                                Self::allocation_zone(this),
                                LocationOperand::STACK_SLOT,
                                LiveRange::representation(range as *const LiveRange),
                                index,
                            );
                            it = map_d304::__Cr_emplace_T_T_1185_2289f::<
                                *mut TopLevelLiveRange,
                                *mut *mut AllocatedOperand,
                            >(
                                RegisterAllocationData::slot_for_const_range(Self::data(this)) as *mut map_d304,
                                &raw mut range,
                                &raw mut slot,
                            )
                            .first;
                        }
                        if !already_spilled {
                            let mut slot =
                                (*__map_iterator::<__tree_iterator_bdb7>::__Cr_op_arrow_const_f7497(&raw const it))
                                    .second;
                            let input_vreg = (*cur_input).virtual_register();
                            let input_copy = UnallocatedOperand::new_ExtendedPolicy_i32(
                                UnallocatedOperand::REGISTER_OR_SLOT,
                                input_vreg,
                            );
                            // Spill at every use position for simplicity, this case is very rare.
                            RegisterAllocationData::AddGapMove(
                                Self::data(this),
                                instr_index,
                                Instruction::END,
                                &raw const input_copy.base,
                                &raw const (*slot).base.base,
                            );
                            if Instruction::HasReferenceMap(second)
                                && InstructionSequence::IsReference(Self::code(this), input_vreg)
                            {
                                ReferenceMap::RecordReference(Instruction::reference_map(second), slot);
                            }
                            ZoneVector::<*mut TopLevelLiveRange>::internal_push_back_T_8c5cf(
                                spilled_consts,
                                &raw const range,
                            );
                        }
                    }
                }
                if (*cur_input).HasFixedPolicy() {
                    let input_vreg = (*cur_input).virtual_register();
                    let input_copy =
                        UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::REGISTER_OR_SLOT, input_vreg);
                    let is_tagged = InstructionSequence::IsReference(Self::code(this), input_vreg);
                    Self::AllocateFixed(this, cur_input, instr_index, is_tagged, true, false);
                    RegisterAllocationData::AddGapMove(
                        Self::data(this),
                        instr_index,
                        Instruction::END,
                        &raw const input_copy.base,
                        cur_input as *const InstructionOperand,
                    );
                }
            }
            i += 1;
        }
        // Handle "output same as input" for second instruction.
        let mut i: usize = 0;
        while i < Instruction::OutputCount(second) {
            'next: {
                let output = Instruction::OutputAt(second, i);
                if !(*output).IsUnallocated() {
                    break 'next;
                }
                let second_output = UnallocatedOperand::compiler_cast_InstructionOperand_ptr_cb71e(output);
                if !(*second_output).HasSameAsInputPolicy() {
                    break 'next;
                }
                let cur_input = UnallocatedOperand::compiler_cast_InstructionOperand_ptr_cb71e(Instruction::InputAt(
                    second,
                    (*second_output).input_index() as usize,
                ));
                let output_vreg = (*second_output).virtual_register();
                let input_vreg = (*cur_input).virtual_register();
                let input_copy =
                    UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::REGISTER_OR_SLOT, input_vreg);
                *cur_input =
                    UnallocatedOperand::new_UnallocatedOperand_ref(*cur_input, (*second_output).virtual_register());
                let gap_move = RegisterAllocationData::AddGapMove(
                    Self::data(this),
                    instr_index,
                    Instruction::END,
                    &raw const input_copy.base,
                    cur_input as *const InstructionOperand,
                );
                if InstructionSequence::IsReference(Self::code(this), input_vreg)
                    && !InstructionSequence::IsReference(Self::code(this), output_vreg)
                {
                    if Instruction::HasReferenceMap(second) {
                        let delayed_reference = RegisterAllocationData_DelayedReference {
                            map: Instruction::reference_map(second),
                            operand: MoveOperands::source(gap_move),
                        };
                        ZoneVector::<RegisterAllocationData_DelayedReference>::internal_push_back_T_8c5cf(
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
    pub unsafe fn ResolvePhis(this: *mut Self) {
        // Process the blocks in reverse order.
        let range_1 = Reversed_302a(InstructionSequence::instruction_blocks(Self::code(this)));
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_31f13::<*mut InstructionBlock>(begin_1, end_1) {
            let block = *begin_1.__Cr_op_deref_const_6831b();
            TickCounter::TickAndMaybeEnterSafepoint(RegisterAllocationData::tick_counter((*this).data_));
            Self::ResolvePhis_InstructionBlock_ptr(this, block);
            reverse_iterator::<*const *mut InstructionBlock>::__Cr_op_inc_f7f1b(&raw mut begin_1);
        }
    }

    pub unsafe fn ResolvePhis_InstructionBlock_ptr(this: *mut Self, block: *const InstructionBlock) {
        let range_1 = InstructionBlock::phis(block);
        for phi in rt::values(
            ZoneVector::<*mut PhiInstruction>::begin_const(range_1),
            ZoneVector::<*mut PhiInstruction>::end_const(range_1),
        ) {
            let phi_vreg = PhiInstruction::virtual_register(phi);
            let map_value = RegisterAllocationData::InitializePhiMap(Self::data(this), block, phi);
            let output = PhiInstruction::output(phi);
            // Map the destination operands, so the commitment phase can find them.
            let mut i: usize = 0;
            while i < ZoneVector::<i32>::size(PhiInstruction::operands(phi)) {
                let cur_block = InstructionSequence::InstructionBlockAt(
                    Self::code(this),
                    *ZoneVector::<RpoNumber>::op_index_const(InstructionBlock::predecessors_const(block), i),
                );
                let input = UnallocatedOperand::new_ExtendedPolicy_i32(
                    UnallocatedOperand::REGISTER_OR_SLOT,
                    *ZoneVector::<i32>::op_index_const(PhiInstruction::operands(phi), i),
                );
                let move_ = RegisterAllocationData::AddGapMove(
                    Self::data(this),
                    InstructionBlock::last_instruction_index(cur_block),
                    Instruction::END,
                    &raw const input.base,
                    output,
                );
                RegisterAllocationData_PhiMapValue::AddOperand(map_value, MoveOperands::destination(move_));
                i += 1;
            }
            let live_range = RegisterAllocationData::GetLiveRangeFor(Self::data(this), phi_vreg);
            let gap_index = InstructionBlock::first_instruction_index(block);
            TopLevelLiveRange::RecordSpillLocation(live_range, Self::allocation_zone(this), gap_index, output);
            TopLevelLiveRange::SetSpillStartIndex(live_range, gap_index);
            // We use the phi-ness of some nodes in some later heuristics.
            TopLevelLiveRange::set_is_phi(live_range, true);
            TopLevelLiveRange::set_is_loop_phi(live_range, InstructionBlock::IsLoopHeader(block));
        }
    }
}

impl LiveRangeBuilder {
    pub unsafe fn ctor(this: *mut Self, data: *mut RegisterAllocationData, local_zone: *mut Zone) {
        (*this).data_ = data;
        ZoneMap_2d6a::ctor(&raw mut (*this).phi_hints_, local_zone);
    }

    pub unsafe fn ComputeLiveOut(
        block: *const InstructionBlock,
        data: *mut RegisterAllocationData,
    ) -> *mut SparseBitVector {
        let block_index = InstructionBlock::rpo_number(block).ToSize();
        let mut live_out =
            *ZoneVector::<*mut SparseBitVector>::op_index(RegisterAllocationData::live_out_sets(data), block_index);
        if live_out.is_null() {
            // Compute live out for the given block, except not including backward
            // successor edges.
            let zone = RegisterAllocationData::allocation_zone(data);
            let code = RegisterAllocationData::code(data) as *const InstructionSequence;
            live_out = Zone::internal_New_T_102_41a51::<SparseBitVector>(zone, SparseBitVector::new(zone));
            // Process all successor blocks.
            let range_1 = InstructionBlock::successors_const(block);
            for succ in
                rt::each(ZoneVector::<RpoNumber>::begin_const(range_1), ZoneVector::<RpoNumber>::end_const(range_1))
            {
                // Add values live on entry to the successor.
                if (*succ).op_le(InstructionBlock::rpo_number(block)) {
                    continue;
                }
                let live_in = *ZoneVector::<*mut SparseBitVector>::op_index(
                    RegisterAllocationData::live_in_sets(data),
                    (*succ).ToSize(),
                );
                if !live_in.is_null() {
                    SparseBitVector::Union(live_out, live_in);
                }
                // All phi input operands corresponding to this successor edge are live
                // out from this block.
                let successor = InstructionSequence::InstructionBlockAt_const(code, *succ);
                let index = InstructionBlock::PredecessorIndexOf(successor, InstructionBlock::rpo_number(block));
                let range_2 = InstructionBlock::phis(successor);
                for phi in rt::values(
                    ZoneVector::<*mut PhiInstruction>::begin_const(range_2),
                    ZoneVector::<*mut PhiInstruction>::end_const(range_2),
                ) {
                    SparseBitVector::Add(
                        live_out,
                        *ZoneVector::<i32>::op_index_const(PhiInstruction::operands(phi), index),
                    );
                }
            }
            *ZoneVector::<*mut SparseBitVector>::op_index(RegisterAllocationData::live_out_sets(data), block_index) =
                live_out;
        }
        live_out
    }

    /// Liveness analysis support.
    pub unsafe fn AddInitialIntervals(this: *mut Self, block: *const InstructionBlock, live_out: *mut SparseBitVector) {
        // Add an interval that includes the entire block to the live range for
        // each live_out value.
        let start = LifetimePosition::GapFromInstructionIndex(InstructionBlock::first_instruction_index(block));
        let end = LifetimePosition::InstructionFromInstructionIndex(InstructionBlock::last_instruction_index(block))
            .NextStart();
        let mut begin_1 = SparseBitVector::begin(live_out);
        let end_1 = SparseBitVector::end(live_out);
        while begin_1.op_ne(end_1) {
            let operand_index = begin_1.op_deref();
            let range = RegisterAllocationData::GetLiveRangeFor(Self::data(this), operand_index);
            TopLevelLiveRange::AddUseInterval(range, start, end, Self::allocation_zone(this));
            SparseBitVector_Iterator_::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn FixedFPLiveRangeID(this: *mut Self, index: i32, rep: MachineRepresentation) -> i32 {
        let mut result = index.wrapping_neg().wrapping_sub(1);
        match rep {
            machine_representation::kSimd256
            | machine_representation::kSimd128
            | machine_representation::kFloat32
            | machine_representation::kFloat64 => {
                'case: {
                    'case2: {
                        'case3: {
                            match rep {
                                machine_representation::kSimd256 => {}
                                machine_representation::kSimd128 => break 'case3,
                                machine_representation::kFloat32 => break 'case2,
                                _ => break 'case,
                            }
                            result =
                                result
                                    .wrapping_sub(Self::kNumberOfFixedRangesPerRegister.wrapping_mul(
                                        RegisterConfiguration::num_simd128_registers(Self::config(this)),
                                    ));
                        }
                        result = result.wrapping_sub(
                            Self::kNumberOfFixedRangesPerRegister
                                .wrapping_mul(RegisterConfiguration::num_float_registers(Self::config(this))),
                        );
                    }
                    result = result.wrapping_sub(
                        Self::kNumberOfFixedRangesPerRegister
                            .wrapping_mul(RegisterConfiguration::num_double_registers(Self::config(this))),
                    );
                }
                result = result.wrapping_sub(
                    Self::kNumberOfFixedRangesPerRegister
                        .wrapping_mul(RegisterConfiguration::num_general_registers(Self::config(this))),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        result
    }

    pub unsafe fn FixedLiveRangeFor(this: *mut Self, index: i32, in_deferred: bool) -> *mut TopLevelLiveRange {
        let offset: i32 =
            if in_deferred { RegisterConfiguration::num_general_registers(Self::config(this)) } else { 0 };
        let mut result = *ZoneVector::<*mut TopLevelLiveRange>::op_index(
            RegisterAllocationData::fixed_live_ranges(Self::data(this)),
            offset.wrapping_add(index) as usize,
        );
        if result.is_null() {
            let rep = InstructionSequence::DefaultRepresentation();
            result = RegisterAllocationData::NewLiveRange(
                Self::data(this),
                Self::FixedLiveRangeID(offset.wrapping_add(index)),
                rep,
            );
            LiveRange::set_assigned_register(result as *mut LiveRange, index);
            RegisterAllocationData::MarkAllocated(Self::data(this), rep, index);
            if in_deferred {
                TopLevelLiveRange::set_deferred_fixed(result);
            }
            *ZoneVector::<*mut TopLevelLiveRange>::op_index(
                RegisterAllocationData::fixed_live_ranges(Self::data(this)),
                offset.wrapping_add(index) as usize,
            ) = result;
        }
        result
    }

    pub unsafe fn FixedFPLiveRangeFor(
        this: *mut Self,
        index: i32,
        rep: MachineRepresentation,
        in_deferred: bool,
    ) -> *mut TopLevelLiveRange {
        let mut num_regs = RegisterConfiguration::num_double_registers(Self::config(this));
        let mut live_ranges = RegisterAllocationData::fixed_double_live_ranges(Self::data(this));
        if kFPAliasing == aliasing_kind::kCombine {
            match rep {
                machine_representation::kFloat16 | machine_representation::kFloat32 => {
                    num_regs = RegisterConfiguration::num_float_registers(Self::config(this));
                    live_ranges = RegisterAllocationData::fixed_float_live_ranges(Self::data(this));
                }
                machine_representation::kSimd128 => {
                    num_regs = RegisterConfiguration::num_simd128_registers(Self::config(this));
                    live_ranges = RegisterAllocationData::fixed_simd128_live_ranges(Self::data(this));
                }
                _ => {}
            }
        }
        let offset: i32 = if in_deferred { num_regs } else { 0 };
        let mut result =
            *ZoneVector::<*mut TopLevelLiveRange>::op_index(live_ranges, offset.wrapping_add(index) as usize);
        if result.is_null() {
            result = RegisterAllocationData::NewLiveRange(
                Self::data(this),
                Self::FixedFPLiveRangeID(this, offset.wrapping_add(index), rep),
                rep,
            );
            LiveRange::set_assigned_register(result as *mut LiveRange, index);
            RegisterAllocationData::MarkAllocated(Self::data(this), rep, index);
            if in_deferred {
                TopLevelLiveRange::set_deferred_fixed(result);
            }
            *ZoneVector::<*mut TopLevelLiveRange>::op_index(live_ranges, offset.wrapping_add(index) as usize) = result;
        }
        result
    }

    pub unsafe fn FixedSIMD128LiveRangeFor(this: *mut Self, index: i32, in_deferred: bool) -> *mut TopLevelLiveRange {
        let num_regs = RegisterConfiguration::num_simd128_registers(Self::config(this));
        let live_ranges = RegisterAllocationData::fixed_simd128_live_ranges(Self::data(this));
        let offset: i32 = if in_deferred { num_regs } else { 0 };
        let mut result =
            *ZoneVector::<*mut TopLevelLiveRange>::op_index(live_ranges, offset.wrapping_add(index) as usize);
        if result.is_null() {
            result = RegisterAllocationData::NewLiveRange(
                Self::data(this),
                Self::FixedFPLiveRangeID(this, offset.wrapping_add(index), machine_representation::kSimd128),
                machine_representation::kSimd128,
            );
            LiveRange::set_assigned_register(result as *mut LiveRange, index);
            RegisterAllocationData::MarkAllocated(Self::data(this), machine_representation::kSimd128, index);
            if in_deferred {
                TopLevelLiveRange::set_deferred_fixed(result);
            }
            *ZoneVector::<*mut TopLevelLiveRange>::op_index(live_ranges, offset.wrapping_add(index) as usize) = result;
        }
        result
    }

    pub unsafe fn LiveRangeFor(
        this: *mut Self,
        operand: *mut InstructionOperand,
        in_deferred: bool,
    ) -> *mut TopLevelLiveRange {
        if (*operand).IsUnallocated() {
            RegisterAllocationData::GetLiveRangeFor(
                Self::data(this),
                (*UnallocatedOperand::compiler_cast_InstructionOperand_ptr_cb71e(operand)).virtual_register(),
            )
        } else if (*operand).IsConstant() {
            RegisterAllocationData::GetLiveRangeFor(
                Self::data(this),
                (*ConstantOperand::compiler_cast_InstructionOperand_ptr_50454(operand)).virtual_register(),
            )
        } else if InstructionOperand::IsRegister(operand) {
            Self::FixedLiveRangeFor(
                this,
                (*LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(operand)).GetRegister().base.code()
                    as i32,
                in_deferred,
            )
        } else if InstructionOperand::IsFPRegister(operand) {
            let op = LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(operand);
            if kFPAliasing == aliasing_kind::kIndependent && (*op).representation() == machine_representation::kSimd128
            {
                return Self::FixedSIMD128LiveRangeFor(this, (*op).register_code(), in_deferred);
            }
            Self::FixedFPLiveRangeFor(this, (*op).register_code(), (*op).representation(), in_deferred)
        } else {
            std::ptr::null_mut::<TopLevelLiveRange>()
        }
    }

    pub unsafe fn NewUsePosition_InstructionOperand_ptr(
        this: *mut Self,
        pos: LifetimePosition,
        operand: *mut InstructionOperand,
        hint: *mut rt::c_void,
        hint_type: UsePositionHintType,
    ) -> *mut UsePosition {
        Zone::New_UsePosition(Self::allocation_zone(this), pos, operand, hint, hint_type)
    }

    /// Helper methods for building intervals.
    pub unsafe fn Define_void_ptr(
        this: *mut Self,
        position: LifetimePosition,
        operand: *mut InstructionOperand,
        hint: *mut rt::c_void,
        hint_type: UsePositionHintType,
        in_deferred: bool,
    ) -> *mut UsePosition {
        let range = Self::LiveRangeFor(this, operand, in_deferred);
        if range.is_null() {
            return std::ptr::null_mut::<UsePosition>();
        }
        if LiveRange::IsEmpty(range as *const LiveRange) || LiveRange::Start(range as *const LiveRange).op_gt(position)
        {
            // Can happen if there is a definition without use.
            TopLevelLiveRange::AddUseInterval(range, position, position.NextStart(), Self::allocation_zone(this));
            TopLevelLiveRange::AddUsePosition(
                range,
                Self::NewUsePosition(this, position.NextStart()),
                Self::allocation_zone(this),
            );
        } else {
            TopLevelLiveRange::ShortenTo(range, position);
        }
        if !(*operand).IsUnallocated() {
            return std::ptr::null_mut::<UsePosition>();
        }
        let unalloc_operand = UnallocatedOperand::compiler_cast_InstructionOperand_ptr_cb71e(operand);
        let use_pos = Self::NewUsePosition_InstructionOperand_ptr(
            this,
            position,
            unalloc_operand as *mut InstructionOperand,
            hint,
            hint_type,
        );
        TopLevelLiveRange::AddUsePosition(range, use_pos, Self::allocation_zone(this));
        use_pos
    }

    pub unsafe fn Use_void_ptr(
        this: *mut Self,
        block_start: LifetimePosition,
        position: LifetimePosition,
        operand: *mut InstructionOperand,
        hint: *mut rt::c_void,
        hint_type: UsePositionHintType,
        in_deferred: bool,
    ) -> *mut UsePosition {
        let range = Self::LiveRangeFor(this, operand, in_deferred);
        if range.is_null() {
            return std::ptr::null_mut::<UsePosition>();
        }
        let mut use_pos: *mut UsePosition = std::ptr::null_mut::<UsePosition>();
        if (*operand).IsUnallocated() {
            let unalloc_operand = UnallocatedOperand::compiler_cast_InstructionOperand_ptr_cb71e(operand);
            use_pos = Self::NewUsePosition_InstructionOperand_ptr(
                this,
                position,
                unalloc_operand as *mut InstructionOperand,
                hint,
                hint_type,
            );
            TopLevelLiveRange::AddUsePosition(range, use_pos, Self::allocation_zone(this));
        }
        TopLevelLiveRange::AddUseInterval(range, block_start, position, Self::allocation_zone(this));
        use_pos
    }

    pub unsafe fn ProcessInstructions(this: *mut Self, block: *const InstructionBlock, live: *mut SparseBitVector) {
        let block_start = InstructionBlock::first_instruction_index(block);
        let block_start_position = LifetimePosition::GapFromInstructionIndex(block_start);
        let mut fixed_float_live_ranges = false;
        let mut fixed_simd128_live_ranges = false;
        if kFPAliasing == aliasing_kind::kCombine {
            let mask = InstructionSequence::representation_mask(RegisterAllocationData::code(Self::data(this)));
            fixed_float_live_ranges = (mask & kFloat32Bit) != 0;
            fixed_simd128_live_ranges = (mask & kSimd128Bit) != 0;
        } else if kFPAliasing == aliasing_kind::kIndependent {
            let mask = InstructionSequence::representation_mask(RegisterAllocationData::code(Self::data(this)));
            fixed_simd128_live_ranges = (mask & kSimd128Bit) != 0;
        }
        let in_deferred = InstructionBlock::IsDeferred(block);
        let mut index = InstructionBlock::last_instruction_index(block);
        while index >= block_start {
            let mut curr_position = LifetimePosition::InstructionFromInstructionIndex(index);
            let instr = InstructionSequence::InstructionAt(Self::code(this), index);
            // Process output, inputs, and temps of this instruction.
            let mut i: usize = 0;
            while i < Instruction::OutputCount(instr) {
                let output = Instruction::OutputAt(instr, i);
                if (*output).IsUnallocated() {
                    // Unsupported.
                    let out_vreg =
                        (*UnallocatedOperand::compiler_cast_InstructionOperand_ptr_cb71e(output)).virtual_register();
                    SparseBitVector::Remove(live, out_vreg);
                } else if (*output).IsConstant() {
                    let out_vreg =
                        (*ConstantOperand::compiler_cast_InstructionOperand_ptr_50454(output)).virtual_register();
                    SparseBitVector::Remove(live, out_vreg);
                }
                if InstructionBlock::IsHandler(block)
                    && index == block_start
                    && (*output).IsAllocated()
                    && InstructionOperand::IsRegister(output)
                    && (*AllocatedOperand::compiler_cast_InstructionOperand_ptr_68857(output))
                        .base
                        .GetRegister()
                        .base
                        .op_eq(kReturnRegister0.base)
                {
                    // The register defined here is blocked from gap start - it is the
                    // exception value.
                    // TODO(mtrofin): should we explore an explicit opcode for
                    // the first instruction in the handler?
                    Self::Define(this, LifetimePosition::GapFromInstructionIndex(index), output, in_deferred);
                } else {
                    Self::Define(this, curr_position, output, in_deferred);
                }
                i += 1;
            }
            if Instruction::ClobbersRegisters(instr) {
                let mut i: i32 = 0;
                while i < RegisterConfiguration::num_allocatable_general_registers(Self::config(this)) {
                    // Create a UseInterval at this instruction for all fixed registers,
                    // (including the instruction outputs). Adding another UseInterval here
                    // is OK because AddUseInterval will just merge it with the existing
                    // one at the end of the range.
                    let code = RegisterConfiguration::GetAllocatableGeneralCode(Self::config(this), i);
                    let range = Self::FixedLiveRangeFor(this, code, in_deferred);
                    TopLevelLiveRange::AddUseInterval(
                        range,
                        curr_position,
                        curr_position.End(),
                        Self::allocation_zone(this),
                    );
                    i += 1;
                }
            }
            if Instruction::ClobbersDoubleRegisters(instr) {
                let mut i: i32 = 0;
                while i < RegisterConfiguration::num_allocatable_double_registers(Self::config(this)) {
                    // Add a UseInterval for all DoubleRegisters. See comment above for
                    // general registers.
                    let code = RegisterConfiguration::GetAllocatableDoubleCode(Self::config(this), i);
                    let range = Self::FixedFPLiveRangeFor(this, code, machine_representation::kFloat64, in_deferred);
                    TopLevelLiveRange::AddUseInterval(
                        range,
                        curr_position,
                        curr_position.End(),
                        Self::allocation_zone(this),
                    );
                    i += 1;
                }
                // Clobber fixed float registers on archs with non-simple aliasing.
                if kFPAliasing == aliasing_kind::kCombine {
                    if fixed_float_live_ranges {
                        let mut i: i32 = 0;
                        while i < RegisterConfiguration::num_allocatable_float_registers(Self::config(this)) {
                            // Add a UseInterval for all FloatRegisters. See comment above for
                            // general registers.
                            let code = RegisterConfiguration::GetAllocatableFloatCode(Self::config(this), i);
                            let range =
                                Self::FixedFPLiveRangeFor(this, code, machine_representation::kFloat32, in_deferred);
                            TopLevelLiveRange::AddUseInterval(
                                range,
                                curr_position,
                                curr_position.End(),
                                Self::allocation_zone(this),
                            );
                            i += 1;
                        }
                    }
                    if fixed_simd128_live_ranges {
                        let mut i: i32 = 0;
                        while i < RegisterConfiguration::num_allocatable_simd128_registers(Self::config(this)) {
                            let code = RegisterConfiguration::GetAllocatableSimd128Code(Self::config(this), i);
                            let range =
                                Self::FixedFPLiveRangeFor(this, code, machine_representation::kSimd128, in_deferred);
                            TopLevelLiveRange::AddUseInterval(
                                range,
                                curr_position,
                                curr_position.End(),
                                Self::allocation_zone(this),
                            );
                            i += 1;
                        }
                    }
                } else if kFPAliasing == aliasing_kind::kIndependent {
                    if fixed_simd128_live_ranges {
                        let mut i: i32 = 0;
                        while i < RegisterConfiguration::num_allocatable_simd128_registers(Self::config(this)) {
                            let code = RegisterConfiguration::GetAllocatableSimd128Code(Self::config(this), i);
                            let range = Self::FixedSIMD128LiveRangeFor(this, code, in_deferred);
                            TopLevelLiveRange::AddUseInterval(
                                range,
                                curr_position,
                                curr_position.End(),
                                Self::allocation_zone(this),
                            );
                            i += 1;
                        }
                    }
                }
            }
            let mut i: usize = 0;
            while i < Instruction::InputCount(instr) {
                'next: {
                    let input = Instruction::InputAt(instr, i);
                    if (*input).IsImmediate() {
                        // Ignore immediates.
                        break 'next;
                    }
                    let use_pos: LifetimePosition = if (*input).IsUnallocated()
                        && (*UnallocatedOperand::compiler_cast_InstructionOperand_ptr_cb71e(input)).IsUsedAtStart()
                    {
                        curr_position
                    } else {
                        curr_position.End()
                    };
                    if (*input).IsUnallocated() {
                        let unalloc = UnallocatedOperand::compiler_cast_InstructionOperand_ptr_cb71e(input);
                        let vreg = (*unalloc).virtual_register();
                        SparseBitVector::Add(live, vreg);
                        if (*unalloc).HasSlotPolicy() {
                            TopLevelLiveRange::register_slot_use(
                                RegisterAllocationData::GetLiveRangeFor(Self::data(this), vreg),
                                if in_deferred {
                                    TopLevelLiveRange::kDeferredSlotUse
                                } else {
                                    TopLevelLiveRange::kGeneralSlotUse
                                },
                            );
                        }
                    }
                    Self::Use(this, block_start_position, use_pos, input, in_deferred);
                }
                i += 1;
            }
            let mut i: usize = 0;
            while i < Instruction::TempCount(instr) {
                'next: {
                    let temp = Instruction::TempAt(instr, i);
                    // Unsupported.
                    if Instruction::ClobbersTemps(instr) {
                        if InstructionOperand::IsRegister(temp) {
                            break 'next;
                        }
                        if (*temp).IsUnallocated() {
                            let temp_unalloc = UnallocatedOperand::compiler_cast_InstructionOperand_ptr_cb71e(temp);
                            if (*temp_unalloc).HasFixedPolicy() {
                                break 'next;
                            }
                        }
                    }
                    Self::Use(this, block_start_position, curr_position.End(), temp, in_deferred);
                    Self::Define(this, curr_position, temp, in_deferred);
                }
                i += 1;
            }
            // Process the moves of the instruction's gaps, making their sources live.
            curr_position = curr_position.PrevStart();
            for position in rt::each_in(LiveRangeBuilder_ProcessInstructions_kPositions.p()) {
                let move_ = Instruction::GetParallelMove(instr, *position);
                if move_.is_null() {
                    continue;
                }
                if *position == Instruction::END {
                    curr_position = curr_position.End();
                } else {
                    curr_position = curr_position.Start();
                }
                for cur in rt::values(
                    ZoneVector::<*mut MoveOperands>::begin(move_ as *mut ZoneVector<*mut MoveOperands>),
                    ZoneVector::<*mut MoveOperands>::end(move_ as *mut ZoneVector<*mut MoveOperands>),
                ) {
                    let from = MoveOperands::source(cur);
                    let to = MoveOperands::destination(cur);
                    let mut hint = to as *mut rt::c_void;
                    let mut hint_type = UsePosition::HintTypeForOperand(to);
                    let mut to_use: *mut UsePosition = std::ptr::null_mut::<UsePosition>();
                    let mut phi_vreg: i32 = -1;
                    if (*to).IsUnallocated() {
                        let to_vreg = UnallocatedOperand::cast_InstructionOperand_ref(to).virtual_register();
                        let to_range = RegisterAllocationData::GetLiveRangeFor(Self::data(this), to_vreg);
                        if TopLevelLiveRange::is_phi(to_range) {
                            phi_vreg = to_vreg;
                            if TopLevelLiveRange::is_loop_phi(to_range) {
                                hint_type = use_position_hint_type::kPhi;
                                hint = RegisterAllocationData::GetPhiMapValueFor(Self::data(this), to_vreg)
                                    as *mut rt::c_void;
                            } else {
                                hint_type = use_position_hint_type::kNone;
                                hint = std::ptr::null_mut::<rt::c_void>();
                            }
                        } else if SparseBitVector::Contains(live, to_vreg) {
                            to_use = Self::Define_void_ptr(
                                this,
                                curr_position,
                                to,
                                from as *mut rt::c_void,
                                UsePosition::HintTypeForOperand(from),
                                in_deferred,
                            );
                            SparseBitVector::Remove(live, to_vreg);
                        } else {
                            MoveOperands::Eliminate(cur);
                            continue;
                        }
                    } else {
                        Self::Define(this, curr_position, to, in_deferred);
                    }
                    let from_use = Self::Use_void_ptr(
                        this,
                        block_start_position,
                        curr_position,
                        from,
                        hint,
                        hint_type,
                        in_deferred,
                    );
                    // Mark range live.
                    if (*from).IsUnallocated() {
                        SparseBitVector::Add(
                            live,
                            UnallocatedOperand::cast_InstructionOperand_ref(from).virtual_register(),
                        );
                    }
                    // When the value is moved to a register to meet input constraints,
                    // we should consider this value use similar as a register use in the
                    // backward spilling heuristics, even though this value use is not
                    // register benefical at the AllocateBlockedReg stage.
                    if InstructionOperand::IsAnyRegister(to)
                        || ((*to).IsUnallocated()
                            && (*UnallocatedOperand::compiler_cast_InstructionOperand_ptr_cb71e(to))
                                .HasRegisterPolicy())
                    {
                        UsePosition::set_spill_detrimental(from_use);
                    }
                    // Resolve use position hints just created.
                    if !to_use.is_null() && !from_use.is_null() {
                        UsePosition::ResolveHint(to_use, from_use);
                        UsePosition::ResolveHint(from_use, to_use);
                    }
                    // Potentially resolve phi hint.
                    if phi_vreg != -1 {
                        Self::ResolvePhiHint(this, from, from_use);
                    }
                }
            }
            index = index.wrapping_sub(1);
        }
    }
}

/// Process the moves of the instruction's gaps, making their sources live.
pub static LiveRangeBuilder_ProcessInstructions_kPositions: rt::Const<[Instruction_GapPosition; 2]> =
    rt::Const::new([Instruction::END, Instruction::START]);

impl LiveRangeBuilder {
    pub unsafe fn ProcessPhis(this: *mut Self, block: *const InstructionBlock, live: *mut SparseBitVector) {
        let range_1 = InstructionBlock::phis(block);
        for phi in rt::values(
            ZoneVector::<*mut PhiInstruction>::begin_const(range_1),
            ZoneVector::<*mut PhiInstruction>::end_const(range_1),
        ) {
            // The live range interval already ends at the first instruction of the
            // block.
            let phi_vreg = PhiInstruction::virtual_register(phi);
            SparseBitVector::Remove(live, phi_vreg);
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
                    InstructionSequence::InstructionBlockAt(Self::code(this), predecessor) as *const InstructionBlock;
                // Only take hints from earlier rpo numbers.
                if predecessor.op_ge(InstructionBlock::rpo_number(block)) {
                    continue;
                }
                // Look up the predecessor instruction.
                let predecessor_instr = GetLastInstruction(Self::code(this), predecessor_block) as *const Instruction;
                let mut predecessor_hint: *mut InstructionOperand = std::ptr::null_mut::<InstructionOperand>();
                // Phis are assigned in the END position of the last instruction in each
                // predecessor block.
                let range_3 = Instruction::GetParallelMove_const(predecessor_instr, Instruction::END);
                for move_ in rt::values(
                    ZoneVector::<*mut MoveOperands>::begin_const(range_3 as *const ZoneVector<*mut MoveOperands>),
                    ZoneVector::<*mut MoveOperands>::end_const(range_3 as *const ZoneVector<*mut MoveOperands>),
                ) {
                    let to = MoveOperands::destination(move_);
                    if (*to).IsUnallocated()
                        && UnallocatedOperand::cast_InstructionOperand_ref(to).virtual_register() == phi_vreg
                    {
                        predecessor_hint = MoveOperands::source(move_);
                        break;
                    }
                }
                // For each predecessor, generate a score according to the priorities
                // described above, and pick the best one. Flags in higher-order bits have
                // a higher priority than those in lower-order bits.
                let mut predecessor_hint_preference: i32 = 0;
                let kNotDeferredBlockPreference: i32 = 1 << 2;
                let kMoveIsAllocatedPreference: i32 = 1 << 1;
                let kBlockIsEmptyPreference: i32 = 1 << 0;
                // - Avoid hints from deferred blocks.
                if !InstructionBlock::IsDeferred(predecessor_block) {
                    predecessor_hint_preference |= kNotDeferredBlockPreference;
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
                // BuildLiveRanges so that we can use the O(1) live-range look-up.
                let moves = Instruction::GetParallelMove_const(predecessor_instr, Instruction::START);
                if !moves.is_null() {
                    for move_ in rt::values(
                        ZoneVector::<*mut MoveOperands>::begin_const(moves as *const ZoneVector<*mut MoveOperands>),
                        ZoneVector::<*mut MoveOperands>::end_const(moves as *const ZoneVector<*mut MoveOperands>),
                    ) {
                        let to = MoveOperands::destination(move_);
                        if InstructionOperand::Equals(predecessor_hint, to) {
                            if (*MoveOperands::source(move_)).IsAllocated() {
                                predecessor_hint_preference |= kMoveIsAllocatedPreference;
                            }
                            break;
                        }
                    }
                }
                // - Prefer hints from empty blocks.
                if InstructionBlock::last_instruction_index(predecessor_block)
                    == InstructionBlock::first_instruction_index(predecessor_block)
                {
                    predecessor_hint_preference |= kBlockIsEmptyPreference;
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
                LifetimePosition::GapFromInstructionIndex(InstructionBlock::first_instruction_index(block));
            let use_pos = Self::Define_void_ptr(
                this,
                block_start,
                PhiInstruction::output(phi),
                hint as *mut rt::c_void,
                UsePosition::HintTypeForOperand(hint),
                InstructionBlock::IsDeferred(block),
            );
            Self::MapPhiHint(this, hint, use_pos);
        }
    }

    pub unsafe fn ProcessLoopHeader(this: *mut Self, block: *const InstructionBlock, live: *mut SparseBitVector) {
        // Add a live range stretching from the first loop instruction to the last
        // for each value live on entry to the header.
        let start = LifetimePosition::GapFromInstructionIndex(InstructionBlock::first_instruction_index(block));
        let end = LifetimePosition::GapFromInstructionIndex(InstructionSequence::LastLoopInstructionIndex(
            Self::code(this),
            block,
        ))
        .NextFullStart();
        let mut begin_1 = SparseBitVector::begin(live);
        let end_1 = SparseBitVector::end(live);
        while begin_1.op_ne(end_1) {
            let operand_index = begin_1.op_deref();
            let range = RegisterAllocationData::GetLiveRangeFor(Self::data(this), operand_index);
            TopLevelLiveRange::EnsureInterval(range, start, end, Self::allocation_zone(this));
            SparseBitVector_Iterator_::op_inc(&raw mut begin_1);
        }
        // Insert all values into the live in sets of all blocks in the loop.
        let mut i = InstructionBlock::rpo_number(block).ToInt().wrapping_add(1);
        while i < InstructionBlock::loop_end(block).ToInt() {
            SparseBitVector::Union(
                *ZoneVector::<*mut SparseBitVector>::op_index(Self::live_in_sets(this), i as usize),
                live,
            );
            i += 1;
        }
    }

    /// Phase 3: compute liveness of all virtual register.
    pub unsafe fn BuildLiveRanges(this: *mut Self) {
        // Process the blocks in reverse order.
        let mut block_id = InstructionSequence::InstructionBlockCount(Self::code(this)).wrapping_sub(1);
        while block_id >= 0 {
            TickCounter::TickAndMaybeEnterSafepoint(RegisterAllocationData::tick_counter((*this).data_));
            let block = InstructionSequence::InstructionBlockAt(Self::code(this), RpoNumber::FromInt(block_id));
            let live = Self::ComputeLiveOut(block, Self::data(this));
            // Initially consider all live_out values live for the entire block. We
            // will shorten these intervals if necessary.
            Self::AddInitialIntervals(this, block, live);
            // Process the instructions in reverse order, generating and killing
            // live values.
            Self::ProcessInstructions(this, block, live);
            // All phi output operands are killed by this block.
            Self::ProcessPhis(this, block, live);
            // Now live is live_in for this block except not including values live
            // out on backward successor edges.
            if InstructionBlock::IsLoopHeader(block) {
                Self::ProcessLoopHeader(this, block, live);
            }
            *ZoneVector::<*mut SparseBitVector>::op_index(Self::live_in_sets(this), block_id as usize) = live;
            block_id -= 1;
        }
        // Postprocess the ranges.
        let live_ranges_size =
            ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges(Self::data(this)));
        let range_1 = RegisterAllocationData::live_ranges(Self::data(this));
        for range in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range_1),
            ZoneVector::<*mut TopLevelLiveRange>::end(range_1),
        ) {
            TickCounter::TickAndMaybeEnterSafepoint(RegisterAllocationData::tick_counter((*this).data_));
            // TODO(neis): crbug.com/831822
            let _cmp = CmpEQImpl_usize_usize(
                live_ranges_size,
                ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges(Self::data(this))),
            );
            rt::check!(_cmp, V8_Fatal, c"live_ranges_size == data()->live_ranges().size()");
            // Give slots to all ranges with a non fixed slot use.
            if TopLevelLiveRange::has_slot_use(range) && TopLevelLiveRange::HasNoSpillType(range) {
                RegisterAllocationData::AssignSpillRangeToLiveRange(Self::data(this), range);
            }
            // TODO(bmeurer): This is a horrible hack to make sure that for constant
            // live ranges, every use requires the constant to be in a register.
            // Without this hack, all uses with "any" policy would get the constant
            // operand assigned.
            if TopLevelLiveRange::HasSpillOperand(range) && (*TopLevelLiveRange::GetSpillOperand(range)).IsConstant() {
                let range_2 = LiveRange::positions(range as *const LiveRange);
                for pos in rt::values(range_2.begin(), range_2.end()) {
                    if UsePosition::type_(pos) == use_position_type::kRequiresSlot
                        || UsePosition::type_(pos) == use_position_type::kRegisterOrSlotOrConstant
                    {
                        continue;
                    }
                    let mut new_type = use_position_type::kRegisterOrSlot;
                    // Can't mark phis as needing a register.
                    if !UsePosition::pos(pos).IsGapPosition() {
                        new_type = use_position_type::kRequiresRegister;
                    }
                    UsePosition::set_register_beneficial(pos, new_type);
                }
            }
        }
        let range_3 = RegisterAllocationData::preassigned_slot_ranges(Self::data(this));
        for preassigned in rt::values(
            ZoneVector_pair_TopLevelLiveRange_ptr_i32::begin(range_3),
            ZoneVector_pair_TopLevelLiveRange_ptr_i32::end(range_3),
        ) {
            let range = preassigned.first;
            let slot_id = preassigned.second;
            let spill: *mut SpillRange = if TopLevelLiveRange::HasSpillRange(range) {
                TopLevelLiveRange::GetSpillRange(range)
            } else {
                RegisterAllocationData::AssignSpillRangeToLiveRange(Self::data(this), range)
            };
            SpillRange::set_assigned_slot(spill, slot_id);
        }
    }

    pub unsafe fn MapPhiHint(this: *mut Self, operand: *mut InstructionOperand, use_pos: *mut UsePosition) {
        map_df5e::__Cr_insert_T_1195_bf813(
            &raw mut (*this).phi_hints_.base,
            &mut __Cr_make_pair_T_T_525_9be21::<*mut InstructionOperand, *mut UsePosition>(operand, use_pos),
        );
    }

    pub unsafe fn ResolvePhiHint(this: *mut Self, operand: *mut InstructionOperand, use_pos: *mut UsePosition) {
        let it = map_df5e::find(&raw mut (*this).phi_hints_.base, &raw const operand);
        if __Cr_op_eq_T_T_414b9::<*mut InstructionOperand, *mut UsePosition, __tree_node_d1cc>(
            it,
            map_df5e::end(&raw mut (*this).phi_hints_.base),
        ) {
            return;
        }
        UsePosition::ResolveHint(
            (*__map_iterator::<__tree_iterator_1b75>::__Cr_op_arrow_const_f7497(&raw const it)).second,
            use_pos,
        );
    }
}

impl BundleBuilder {
    pub unsafe fn BuildBundles(this: *mut Self) {
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(c"Build bundles\n".as_ptr(), rt::va!());
        }
        // Process the blocks in reverse order.
        let mut block_id = InstructionSequence::InstructionBlockCount((*this).code()).wrapping_sub(1);
        while block_id >= 0 {
            let block = InstructionSequence::InstructionBlockAt((*this).code(), RpoNumber::FromInt(block_id));
            if FlagValues::trace_turbo_alloc.to_bool() {
                PrintF(c"Block B%d\n".as_ptr(), rt::va!(block_id));
            }
            let range_1 = InstructionBlock::phis(block);
            for phi in rt::values(
                ZoneVector::<*mut PhiInstruction>::begin_const(range_1),
                ZoneVector::<*mut PhiInstruction>::end_const(range_1),
            ) {
                let out_range =
                    RegisterAllocationData::GetLiveRangeFor((*this).data(), PhiInstruction::virtual_register(phi));
                let mut out = TopLevelLiveRange::get_bundle(out_range);
                if out.is_null() {
                    out = Zone::internal_New_T_102_41a51::<LiveRangeBundle>(
                        RegisterAllocationData::allocation_zone((*this).data()),
                        LiveRangeBundle::new(RegisterAllocationData::allocation_zone((*this).data()), {
                            let v_1 = (*this).next_bundle_id_;
                            (*this).next_bundle_id_ = v_1.wrapping_add(1);
                            v_1
                        }),
                    );
                    LiveRangeBundle::TryAddRange(out, out_range);
                }
                if FlagValues::trace_turbo_alloc.to_bool() {
                    PrintF(
                        c"Processing phi for v%d with %d:%d\n".as_ptr(),
                        rt::va!(
                            PhiInstruction::virtual_register(phi),
                            TopLevelLiveRange::vreg(LiveRange::TopLevel(out_range as *mut LiveRange)),
                            LiveRange::relative_id(out_range as *const LiveRange)
                        ),
                    );
                }
                let mut phi_interferes_with_backedge_input = false;
                let range_2 = PhiInstruction::operands(phi);
                for input in rt::values(ZoneVector::<i32>::begin_const(range_2), ZoneVector::<i32>::end_const(range_2))
                {
                    let input_range = RegisterAllocationData::GetLiveRangeFor((*this).data(), input);
                    if FlagValues::trace_turbo_alloc.to_bool() {
                        PrintF(
                            c"Input value v%d with range %d:%d\n".as_ptr(),
                            rt::va!(
                                input,
                                TopLevelLiveRange::vreg(LiveRange::TopLevel(input_range as *mut LiveRange)),
                                LiveRange::relative_id(input_range as *const LiveRange)
                            ),
                        );
                    }
                    let input_bundle = TopLevelLiveRange::get_bundle(input_range);
                    if !input_bundle.is_null() {
                        if FlagValues::trace_turbo_alloc.to_bool() {
                            PrintF(c"Merge\n".as_ptr(), rt::va!());
                        }
                        let merged = LiveRangeBundle::TryMerge(out, input_bundle);
                        if !merged.is_null() {
                            out = merged;
                            if FlagValues::trace_turbo_alloc.to_bool() {
                                PrintF(
                                    c"Merged %d and %d to %d\n".as_ptr(),
                                    rt::va!(PhiInstruction::virtual_register(phi), input, LiveRangeBundle::id(out)),
                                );
                            }
                        } else if LiveRange::Start(input_range as *const LiveRange)
                            .op_gt(LiveRange::Start(out_range as *const LiveRange))
                        {
                            // We are only interested in values defined after the phi, because
                            // those are values that will go over a back-edge.
                            phi_interferes_with_backedge_input = true;
                        }
                    } else {
                        if FlagValues::trace_turbo_alloc.to_bool() {
                            PrintF(c"Add\n".as_ptr(), rt::va!());
                        }
                        if LiveRangeBundle::TryAddRange(out, input_range) {
                            if FlagValues::trace_turbo_alloc.to_bool() {
                                PrintF(
                                    c"Added %d and %d to %d\n".as_ptr(),
                                    rt::va!(PhiInstruction::virtual_register(phi), input, LiveRangeBundle::id(out)),
                                );
                            }
                        } else if LiveRange::Start(input_range as *const LiveRange)
                            .op_gt(LiveRange::Start(out_range as *const LiveRange))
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
                    TopLevelLiveRange::set_spilling_at_loop_header_not_beneficial(LiveRange::TopLevel(
                        out_range as *mut LiveRange,
                    ));
                }
            }
            if FlagValues::trace_turbo_alloc.to_bool() {
                PrintF(c"Done block B%d\n".as_ptr(), rt::va!(block_id));
            }
            block_id -= 1;
        }
    }
}

impl LiveRangeBundle {
    pub unsafe fn TryAddRange(this: *mut Self, range: *mut TopLevelLiveRange) -> bool {
        // We may only add a new live range if its use intervals do not
        // overlap with existing intervals in the bundle.
        if optional_pair_UseInterval_UseInterval::__Cr_to_bool_const_f2ef7(&AreUseIntervalsIntersecting_18a3(
            &raw const (*this).intervals_,
            LiveRange::intervals(range as *const LiveRange),
        )) {
            return false;
        }
        Self::AddRange(this, range);
        true
    }

    pub unsafe fn AddRange(this: *mut Self, range: *mut TopLevelLiveRange) {
        let range_insert_it = lower_bound_780c(
            ZoneVector::<*mut TopLevelLiveRange>::begin(&raw mut (*this).ranges_),
            ZoneVector::<*mut TopLevelLiveRange>::end(&raw mut (*this).ranges_),
            &raw const range,
            rt::zeroed!(LiveRangeOrdering),
        );
        // TODO(dlehmann): We might save some memory by using
        // `DoubleEndedSplitVector::insert<kFront>()` here: Since we add ranges
        // mostly backwards, ranges with an earlier `Start()` are inserted mostly
        // at the front.
        ZoneVector::<*mut TopLevelLiveRange>::insert(&raw mut (*this).ranges_, range_insert_it, 1, &raw const range);
        TopLevelLiveRange::set_bundle(range, this);
        // We also tried `std::merge`ing the sorted vectors of `intervals_` directly,
        // but it turns out the (always happening) copies are more expensive
        // than the (apparently seldom) copies due to insertion in the middle.
        let range_1 = LiveRange::intervals(range as *const LiveRange);
        for interval in rt::values(
            DoubleEndedSplitVector::<UseInterval>::begin_const(range_1),
            DoubleEndedSplitVector::<UseInterval>::end_const(range_1),
        ) {
            let interval_insert_it = lower_bound_UseInterval_ptr_UseInterval(
                ZoneVector::<UseInterval>::begin(&raw mut (*this).intervals_),
                ZoneVector::<UseInterval>::end(&raw mut (*this).intervals_),
                &raw const interval,
            );
            ZoneVector::<UseInterval>::insert(&raw mut (*this).intervals_, interval_insert_it, 1, &raw const interval);
        }
    }

    /// If merging is possible, merge either {lhs} into {rhs} or {rhs} into
    /// {lhs}, clear the source and return the result. Otherwise return nullptr.
    pub unsafe fn TryMerge(mut lhs: *mut Self, mut rhs: *mut Self) -> *mut Self {
        if rhs == lhs {
            return lhs;
        }
        let mut found = AreUseIntervalsIntersecting_0d2a(&raw const (*lhs).intervals_, &raw const (*rhs).intervals_);
        if optional_pair_UseInterval_UseInterval::__Cr_to_bool_const_f2ef7(&raw const found) {
            let pair { first: interval1, second: interval2 } =
                *optional_pair_UseInterval_UseInterval::__Cr_op_deref_6b635(&raw mut found);
            if FlagValues::trace_turbo_alloc.to_bool() {
                PrintF(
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
        if ZoneVector::<UseInterval>::size(&raw const (*lhs).intervals_)
            < ZoneVector::<UseInterval>::size(&raw const (*rhs).intervals_)
        {
            __Cr_swap_T_T_41_4e003::<*mut Self>(&raw mut lhs, &raw mut rhs);
        }
        for range in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(&raw mut (*rhs).ranges_),
            ZoneVector::<*mut TopLevelLiveRange>::end(&raw mut (*rhs).ranges_),
        ) {
            Self::AddRange(lhs, range);
        }
        ZoneVector::<*mut TopLevelLiveRange>::internal_clear_b4641(&raw mut (*rhs).ranges_);
        ZoneVector::<UseInterval>::internal_clear_b4641(&raw mut (*rhs).intervals_);
        lhs
    }

    pub unsafe fn MergeSpillRangesAndClear(this: *mut Self) {
        let mut target: *mut SpillRange = std::ptr::null_mut::<SpillRange>();
        for range in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(&raw mut (*this).ranges_),
            ZoneVector::<*mut TopLevelLiveRange>::end(&raw mut (*this).ranges_),
        ) {
            if TopLevelLiveRange::HasSpillRange(LiveRange::TopLevel(range as *mut LiveRange)) {
                let current = TopLevelLiveRange::GetSpillRange(LiveRange::TopLevel(range as *mut LiveRange));
                if target.is_null() {
                    target = current;
                } else if target != current {
                    SpillRange::TryMerge(target, current);
                }
            }
        }
        // Clear the fields so that we don't try to merge the spill ranges again when
        // we hit the same bundle from a different LiveRange in AssignSpillSlots.
        // LiveRangeBundles are not used after this.
        ZoneVector::<*mut TopLevelLiveRange>::internal_clear_b4641(&raw mut (*this).ranges_);
        ZoneVector::<UseInterval>::internal_clear_b4641(&raw mut (*this).intervals_);
    }
}

impl RegisterAllocator {
    pub unsafe fn ctor(this: *mut Self, data: *mut RegisterAllocationData, kind: RegisterKind) {
        (*this).data_ = data;
        (*this).mode_ = kind;
        (*this).num_registers_ = GetRegisterCount(RegisterAllocationData::config(data), kind);
        (*this).num_allocatable_registers_ = GetAllocatableRegisterCount(RegisterAllocationData::config(data), kind);
        (*this).allocatable_register_codes_ = GetAllocatableRegisterCodes(RegisterAllocationData::config(data), kind);
        (*this).check_fp_aliasing_ = false;
        if kFPAliasing == aliasing_kind::kCombine && kind == register_kind::kDouble {
            (*this).check_fp_aliasing_ = (InstructionSequence::representation_mask(RegisterAllocationData::code(data))
                & (kFloat32Bit | kSimd128Bit))
                != 0;
        }
    }

    /// TODO(mtrofin): explain why splitting in gap START is always OK.
    pub unsafe fn GetSplitPositionForInstruction(
        this: *mut Self,
        range: *const LiveRange,
        instruction_index: i32,
    ) -> LifetimePosition {
        let ret_ = LifetimePosition::GapFromInstructionIndex(instruction_index);
        if LiveRange::Start(range).op_ge(ret_) || ret_.op_ge(LiveRange::End(range)) {
            return LifetimePosition::Invalid();
        }
        ret_
    }

    /// Find the optimal split for ranges defined by a memory operand, e.g.
    /// constants or function parameters passed on the stack.
    pub unsafe fn SplitAndSpillRangesDefinedByMemoryOperand(this: *mut Self) {
        let initial_range_count =
            ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges(Self::data(this)));
        for i in 0..initial_range_count {
            // TODO(neis): crbug.com/831822
            let _cmp = CmpEQImpl_usize_usize(
                initial_range_count,
                ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges(Self::data(this))),
            );
            rt::check!(_cmp, V8_Fatal, c"initial_range_count == data()->live_ranges().size()");
            let range = *ZoneVector::<*mut TopLevelLiveRange>::op_index(
                RegisterAllocationData::live_ranges(Self::data(this)),
                i,
            );
            if !Self::CanProcessRange(this, range as *mut LiveRange) {
                continue;
            }
            // Only assume defined by memory operand if we are guaranteed to spill it or
            // it has a spill operand.
            if TopLevelLiveRange::HasNoSpillType(range)
                || (TopLevelLiveRange::HasSpillRange(range) && !TopLevelLiveRange::has_non_deferred_slot_use(range))
            {
                continue;
            }
            let start = LiveRange::Start(range as *const LiveRange);
            if FlagValues::trace_turbo_alloc.to_bool() {
                PrintF(
                    c"Live range %d:%d is defined by a spill operand.\n".as_ptr(),
                    rt::va!(
                        TopLevelLiveRange::vreg(LiveRange::TopLevel(range as *mut LiveRange)),
                        LiveRange::relative_id(range as *const LiveRange)
                    ),
                );
            }
            let mut next_pos = start;
            if next_pos.IsGapPosition() {
                next_pos = next_pos.NextStart();
            }
            let pos = LiveRange::NextUsePositionRegisterIsBeneficial(range as *const LiveRange, next_pos);
            // If the range already has a spill operand and it doesn't need a
            // register immediately, split it and spill the first part of the range.
            if pos.is_null() {
                Self::Spill(this, range as *mut LiveRange);
            } else if UsePosition::pos(pos).op_gt(LiveRange::Start(range as *const LiveRange).NextStart()) {
                // Do not spill live range eagerly if use position that can benefit from
                // the register is too close to the start of live range.
                let mut split_pos = Self::GetSplitPositionForInstruction(
                    this,
                    range as *const LiveRange,
                    UsePosition::pos(pos).ToInstructionIndex(),
                );
                // There is no place to split, so we can't split and spill.
                if !split_pos.IsValid() {
                    continue;
                }
                split_pos = Self::FindOptimalSplitPos(
                    this,
                    LiveRange::Start(range as *const LiveRange).NextFullStart(),
                    split_pos,
                );
                Self::SplitRangeAt(this, range as *mut LiveRange, split_pos);
                Self::Spill(this, range as *mut LiveRange);
            }
        }
    }

    /// Split the given range at the given position.
    /// If range starts at or after the given position then the
    /// original range is returned.
    /// Otherwise returns the live range that starts at pos and contains
    /// all uses from the original range that follow pos. Uses at pos will
    /// still be owned by the original range after splitting.
    pub unsafe fn SplitRangeAt(this: *mut Self, range: *mut LiveRange, pos: LifetimePosition) -> *mut LiveRange {
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(
                c"Splitting live range %d:%d at %d\n".as_ptr(),
                rt::va!(
                    TopLevelLiveRange::vreg(LiveRange::TopLevel(range)),
                    LiveRange::relative_id(range),
                    pos.value()
                ),
            );
        }
        if pos.op_le(LiveRange::Start(range)) {
            return range;
        }
        // We can't properly connect liveranges if splitting occurred at the end
        // a block.
        let result = LiveRange::SplitAt(range, pos, Self::allocation_zone(this));
        result
    }

    /// Split the given range in a position from the interval [start, end].
    pub unsafe fn SplitBetween(
        this: *mut Self,
        range: *mut LiveRange,
        start: LifetimePosition,
        end: LifetimePosition,
    ) -> *mut LiveRange {
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(
                c"Splitting live range %d:%d in position between [%d, %d]\n".as_ptr(),
                rt::va!(
                    TopLevelLiveRange::vreg(LiveRange::TopLevel(range)),
                    LiveRange::relative_id(range),
                    start.value(),
                    end.value()
                ),
            );
        }
        let split_pos = Self::FindOptimalSplitPos(this, start, end);
        Self::SplitRangeAt(this, range, split_pos)
    }

    /// Find a lifetime position in the interval [start, end] which
    /// is optimal for splitting: it is either header of the outermost
    /// loop covered by this interval or the latest possible position.
    pub unsafe fn FindOptimalSplitPos(
        this: *mut Self,
        start: LifetimePosition,
        end: LifetimePosition,
    ) -> LifetimePosition {
        let start_instr = start.ToInstructionIndex();
        let end_instr = end.ToInstructionIndex();
        // We have no choice
        if start_instr == end_instr {
            return end;
        }
        let start_block = GetInstructionBlock(Self::code(this), start);
        let end_block = GetInstructionBlock(Self::code(this), end);
        if end_block == start_block {
            // The interval is split in the same basic block. Split at the latest
            // possible position.
            return end;
        }
        let mut block = end_block;
        // Find header of outermost loop.
        loop {
            let loop_ = GetContainingLoop(Self::code(this), block);
            if loop_.is_null()
                || InstructionBlock::rpo_number(loop_).ToInt() <= InstructionBlock::rpo_number(start_block).ToInt()
            {
                // No more loops or loop starts before the lifetime start.
                break;
            }
            block = loop_;
        }
        // We did not find any suitable outer loop. Split at the latest possible
        // position unless end_block is a loop header itself.
        if block == end_block && !InstructionBlock::IsLoopHeader(end_block) {
            return end;
        }
        LifetimePosition::GapFromInstructionIndex(InstructionBlock::first_instruction_index(block))
    }

    /// If we are trying to spill a range inside the loop try to
    /// hoist spill position out to the point just before the loop.
    pub unsafe fn FindOptimalSpillingPos(
        this: *mut Self,
        range: *mut LiveRange,
        mut pos: LifetimePosition,
        begin_spill_out: *mut *mut LiveRange,
    ) -> LifetimePosition {
        *begin_spill_out = range;
        let block = GetInstructionBlock(Self::code(this), pos.Start());
        // TODO(herhut): Be more clever here as long as we do not move pos out of
        // deferred code.
        if InstructionBlock::IsDeferred(block) {
            return pos;
        }
        let mut loop_header: *const InstructionBlock =
            if InstructionBlock::IsLoopHeader(block) { block } else { GetContainingLoop(Self::code(this), block) };
        if loop_header.is_null() {
            return pos;
        }
        while !loop_header.is_null() {
            // We are going to spill live range inside the loop.
            // If possible try to move spilling position backwards to loop header.
            // This will reduce number of memory moves on the back edge.
            let loop_start =
                LifetimePosition::GapFromInstructionIndex(InstructionBlock::first_instruction_index(loop_header));
            // Stop if we moved to a loop header before the value is defined or
            // at the define position that is not beneficial to spill.
            if LiveRange::Start(LiveRange::TopLevel(range) as *const LiveRange).op_gt(loop_start)
                || (LiveRange::Start(LiveRange::TopLevel(range) as *const LiveRange).op_eq(loop_start)
                    && TopLevelLiveRange::SpillAtLoopHeaderNotBeneficial(LiveRange::TopLevel(range)))
            {
                return pos;
            }
            let live_at_header = TopLevelLiveRange::GetChildCovers(LiveRange::TopLevel(range), loop_start);
            if !live_at_header.is_null() && !LiveRange::spilled(live_at_header) {
                let mut check_use = live_at_header as *const LiveRange;
                while !check_use.is_null() && LiveRange::Start(check_use).op_lt(pos) {
                    // If we find a use for which spilling is detrimental, don't spill
                    // at the loop header
                    let next_use = LiveRange::NextUsePositionSpillDetrimental(check_use, loop_start);
                    // UsePosition at the end of a UseInterval may
                    // have the same value as the start of next range.
                    if !next_use.is_null() && UsePosition::pos(next_use).op_le(pos) {
                        return pos;
                    }
                    check_use = LiveRange::next(check_use);
                }
                // No register beneficial use inside the loop before the pos.
                *begin_spill_out = live_at_header;
                pos = loop_start;
            }
            // Try hoisting out to an outer loop.
            loop_header = GetContainingLoop(Self::code(this), loop_header);
        }
        pos
    }

    pub unsafe fn Spill(this: *mut Self, range: *mut LiveRange) {
        let first = LiveRange::TopLevel(range);
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(
                c"Spilling live range %d:%d\n".as_ptr(),
                rt::va!(TopLevelLiveRange::vreg(first), LiveRange::relative_id(range)),
            );
        }
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(c"Starting spill type is %d\n".as_ptr(), rt::va!(TopLevelLiveRange::spill_type(first) as i32));
        }
        if TopLevelLiveRange::HasNoSpillType(first) {
            if FlagValues::trace_turbo_alloc.to_bool() {
                PrintF(c"New spill range needed\n".as_ptr(), rt::va!());
            }
            RegisterAllocationData::AssignSpillRangeToLiveRange(Self::data(this), first);
        }
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(c"Final spill type is %d\n".as_ptr(), rt::va!(TopLevelLiveRange::spill_type(first) as i32));
        }
        LiveRange::Spill(range);
    }

    pub unsafe fn RegisterName(this: *const Self, register_code: i32, kind: RegisterKind) -> *const i8 {
        if register_code == kUnassignedRegister {
            return c"unassigned".as_ptr();
        }
        match kind {
            register_kind::kGeneral => {
                return RegisterName(RegisterBase::<Register>::internal_from_code_i8_468cf(register_code as i8));
            }
            register_kind::kDouble => {
                return RegisterName_XMMRegister(RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(
                    register_code as i8,
                ));
            }
            register_kind::kSimd128 => {
                return RegisterName_XMMRegister(RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(
                    register_code as i8,
                ));
            }
            register_kind::kSimd256 => return RegisterName_YMMRegister(YMMRegister::from_code(register_code)),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn RegisterName_MachineRepresentation(
        this: *const Self,
        register_code: i32,
        rep: MachineRepresentation,
    ) -> *const i8 {
        Self::RegisterName(this, register_code, RegisterKindFor(rep))
    }
}

impl LinearScanAllocator {
    pub unsafe fn ctor(this: *mut Self, data: *mut RegisterAllocationData, kind: RegisterKind, local_zone: *mut Zone) {
        RegisterAllocator::ctor(this as *mut RegisterAllocator, data, kind);
        ZoneMultiset_LiveRange_ptr_0067::ctor(&raw mut (*this).unhandled_live_ranges_, local_zone);
        (*this).active_live_ranges_ = ZoneVector::<*mut LiveRange>::new(local_zone);
        (*this).inactive_live_ranges_ =
            ZoneVector::<ZoneVector<*mut LiveRange>>::new_usize_ZoneVector_LiveRange_ptr_Zone_ptr(
                RegisterAllocator::num_registers(this as *const RegisterAllocator) as usize,
                &mut ZoneVector::<*mut LiveRange>::new(local_zone),
                local_zone,
            );
        (*this).next_active_ranges_change_ = LifetimePosition::Invalid();
        (*this).next_inactive_ranges_change_ = LifetimePosition::Invalid();
        ZoneVector::<*mut LiveRange>::internal_reserve_usize_5e1d3(Self::active_live_ranges(this), 8);
    }

    pub unsafe fn MaybeSpillPreviousRanges(
        this: *mut Self,
        begin_range: *mut LiveRange,
        begin_pos: LifetimePosition,
        end_range: *mut LiveRange,
    ) {
        // Spill begin_range after begin_pos, then spill every live range of this
        // virtual register until but excluding end_range.
        if begin_range != end_range {
            if !LiveRange::spilled(begin_range) {
                Self::SpillAfter(this, begin_range, begin_pos);
            }
            let mut range = LiveRange::next(begin_range);
            while range != end_range {
                if !LiveRange::spilled(range) {
                    LiveRange::Spill(range);
                }
                range = LiveRange::next(range);
            }
        }
    }

    pub unsafe fn MaybeUndoPreviousSplit(this: *mut Self, range: *mut LiveRange) {
        if !LiveRange::next(range).is_null() && LiveRange::ShouldRecombine(LiveRange::next(range)) {
            let to_remove = LiveRange::next(range);
            if FlagValues::trace_turbo_alloc.to_bool() {
                PrintF(
                    c"Recombining %d:%d with %d\n".as_ptr(),
                    rt::va!(
                        TopLevelLiveRange::vreg(LiveRange::TopLevel(range)),
                        LiveRange::relative_id(range),
                        LiveRange::relative_id(to_remove)
                    ),
                );
            }
            // Remove the range from unhandled, as attaching it will change its
            // state and hence ordering in the unhandled set.
            multiset_LiveRange_ptr_9b38::erase(
                Self::unhandled_live_ranges(this) as *mut multiset_LiveRange_ptr_9b38,
                &raw const to_remove,
            );
            LiveRange::AttachToNext(range, RegisterAllocator::allocation_zone(this as *const RegisterAllocator));
        } else if !LiveRange::next(range).is_null() {
            if FlagValues::trace_turbo_alloc.to_bool() {
                PrintF(
                    c"No recombine for %d:%d to %d\n".as_ptr(),
                    rt::va!(
                        TopLevelLiveRange::vreg(LiveRange::TopLevel(range)),
                        LiveRange::relative_id(range),
                        LiveRange::relative_id(LiveRange::next(range))
                    ),
                );
            }
        }
    }

    pub unsafe fn SpillNotLiveRanges(
        this: *mut Self,
        to_be_live: *mut SmallZoneMap_TopLevelLiveRange_ptr_i32_16,
        position: LifetimePosition,
    ) {
        let mut it = ZoneVector::<*mut LiveRange>::begin(Self::active_live_ranges(this));
        while it != ZoneVector::<*mut LiveRange>::end(Self::active_live_ranges(this)) {
            let active_range = *it;
            let toplevel = LiveRange::TopLevel(*it);
            let found =
                SmallMap_4241::find_TopLevelLiveRange_ptr_ref(to_be_live as *mut SmallMap_4241, &raw const toplevel);
            if SmallMap_4241_iterator::base_op_eq_iterator_ref_const_965ef(
                &raw const found,
                SmallMap_4241::base_end_0742d(to_be_live as *mut SmallMap_4241),
            ) {
                // Is not contained in {to_be_live}, spill it.
                // Fixed registers are exempt from this. They might have been
                // added from inactive at the block boundary but we know that
                // they cannot conflict as they are built before register
                // allocation starts. It would be algorithmically fine to split
                // them and reschedule but the code does not allow to do this.
                if TopLevelLiveRange::IsFixed(toplevel) {
                    if FlagValues::trace_turbo_alloc.to_bool() {
                        PrintF(
                            c"Keeping reactivated fixed range for %s\n".as_ptr(),
                            rt::va!(RegisterAllocator::RegisterName_MachineRepresentation(
                                this as *const RegisterAllocator,
                                LiveRange::assigned_register(toplevel as *const LiveRange),
                                LiveRange::representation(toplevel as *const LiveRange)
                            )),
                        );
                    }
                    it = it.add(1);
                } else {
                    // When spilling a previously spilled/reloaded range, we add back the
                    // tail that we might have split off when we reloaded/spilled it
                    // previously. Otherwise we might keep generating small split-offs.
                    Self::MaybeUndoPreviousSplit(this, active_range);
                    if FlagValues::trace_turbo_alloc.to_bool() {
                        PrintF(
                            c"Putting back %d:%d\n".as_ptr(),
                            rt::va!(TopLevelLiveRange::vreg(toplevel), LiveRange::relative_id(active_range)),
                        );
                    }
                    let split = RegisterAllocator::SplitRangeAt(this as *mut RegisterAllocator, active_range, position);
                    // Make sure we revisit this range once it has a use that requires
                    // a register.
                    let next_use = LiveRange::NextRegisterPosition(split, position);
                    if !next_use.is_null() {
                        // Move to the start of the gap before use so that we have a space
                        // to perform the potential reload. Otherwise, do not spill but add
                        // to unhandled for reallocation.
                        let mut revisit_at = UsePosition::pos(next_use).FullStart();
                        if FlagValues::trace_turbo_alloc.to_bool() {
                            PrintF(c"Next use at %d\n".as_ptr(), rt::va!(revisit_at.value()));
                        }
                        if !RegisterAllocationData::IsBlockBoundary(
                            RegisterAllocator::data(this as *const RegisterAllocator),
                            revisit_at,
                        ) {
                            // Leave some space so we have enough gap room.
                            revisit_at = revisit_at.PrevStart().FullStart();
                        }
                        // If this range became life right at the block boundary that we are
                        // currently processing, we do not need to split it. Instead move it
                        // to unhandled right away.
                        if position.op_lt(revisit_at) {
                            let third_part =
                                RegisterAllocator::SplitRangeAt(this as *mut RegisterAllocator, split, revisit_at);
                            RegisterAllocator::Spill(this as *mut RegisterAllocator, split);
                            if FlagValues::trace_turbo_alloc.to_bool() {
                                PrintF(
                                    c"Marking %d:%d to recombine\n".as_ptr(),
                                    rt::va!(TopLevelLiveRange::vreg(toplevel), LiveRange::relative_id(third_part)),
                                );
                            }
                            LiveRange::SetRecombine(third_part);
                            Self::AddToUnhandled(this, third_part);
                        } else {
                            Self::AddToUnhandled(this, split);
                        }
                    } else {
                        RegisterAllocator::Spill(this as *mut RegisterAllocator, split);
                    }
                    it = Self::ActiveToHandled(this, it);
                }
            } else {
                // This range is contained in {to_be_live}, so we can keep it.
                let expected_register = (*SmallMap_4241_iterator::base_op_arrow_const_945fd(&raw const found)).second;
                SmallMap_4241::base_erase_iterator_ref_968f3(to_be_live as *mut SmallMap_4241, &raw const found);
                if expected_register == LiveRange::assigned_register(active_range) {
                    // Was life and in correct register, simply pass through.
                    if FlagValues::trace_turbo_alloc.to_bool() {
                        PrintF(
                            c"Keeping %d:%d in %s\n".as_ptr(),
                            rt::va!(
                                TopLevelLiveRange::vreg(toplevel),
                                LiveRange::relative_id(active_range),
                                RegisterAllocator::RegisterName_MachineRepresentation(
                                    this as *const RegisterAllocator,
                                    LiveRange::assigned_register(active_range),
                                    LiveRange::representation(active_range)
                                )
                            ),
                        );
                    }
                    it = it.add(1);
                } else {
                    // Was life but wrong register. Split and schedule for
                    // allocation.
                    if FlagValues::trace_turbo_alloc.to_bool() {
                        PrintF(
                            c"Scheduling %d:%d\n".as_ptr(),
                            rt::va!(TopLevelLiveRange::vreg(toplevel), LiveRange::relative_id(active_range)),
                        );
                    }
                    let split = RegisterAllocator::SplitRangeAt(this as *mut RegisterAllocator, active_range, position);
                    LiveRange::set_controlflow_hint(split, expected_register);
                    Self::AddToUnhandled(this, split);
                    it = Self::ActiveToHandled(this, it);
                }
            }
        }
    }

    pub unsafe fn AssignRegisterOnReload(this: *mut Self, range: *mut LiveRange, reg: i32) -> *mut LiveRange {
        // We know the register is currently free but it might be in
        // use by a currently inactive range. So we might not be able
        // to reload for the full distance. In such case, split here.
        // TODO(herhut):
        // It might be better if we could use the normal unhandled queue and
        // give reloading registers pecedence. That way we would compute the
        // intersection for the entire future.
        let mut new_end = LiveRange::End(range);
        let mut cur_reg: i32 = 0;
        while cur_reg < RegisterAllocator::num_registers(this as *const RegisterAllocator) {
            'next: {
                if (kFPAliasing != aliasing_kind::kCombine
                    || !RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator))
                    && cur_reg != reg
                {
                    break 'next;
                }
                let range_1 = Self::inactive_live_ranges(this, cur_reg);
                for cur_inactive in
                    rt::values(ZoneVector::<*mut LiveRange>::begin(range_1), ZoneVector::<*mut LiveRange>::end(range_1))
                {
                    if kFPAliasing == aliasing_kind::kCombine
                        && RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
                        && !RegisterConfiguration::AreAliases(
                            RegisterAllocationData::config(RegisterAllocator::data(this as *const RegisterAllocator)),
                            LiveRange::representation(cur_inactive),
                            cur_reg,
                            LiveRange::representation(range),
                            reg,
                        )
                    {
                        continue;
                    }
                    if new_end.op_le(LiveRange::NextStart(cur_inactive)) {
                        // Inactive ranges are sorted by their next start, so the remaining
                        // ranges cannot contribute to new_end.
                        break;
                    }
                    let next_intersection = LiveRange::FirstIntersection(cur_inactive, range);
                    if !next_intersection.IsValid() {
                        continue;
                    }
                    new_end = *min_LifetimePosition(&raw const new_end, &raw const next_intersection);
                }
            }
            cur_reg += 1;
        }
        if new_end.op_ne(LiveRange::End(range)) {
            if FlagValues::trace_turbo_alloc.to_bool() {
                PrintF(
                    c"Found new end for %d:%d at %d\n".as_ptr(),
                    rt::va!(
                        TopLevelLiveRange::vreg(LiveRange::TopLevel(range)),
                        LiveRange::relative_id(range),
                        new_end.value()
                    ),
                );
            }
            // Shift the split position to the last gap position. This is to ensure that
            // if a connecting move is needed, that move coincides with the start of the
            // range that it defines.
            new_end = if new_end.IsGapPosition() { new_end } else { new_end.FullStart().End() };
            let tail = RegisterAllocator::SplitRangeAt(this as *mut RegisterAllocator, range, new_end);
            Self::AddToUnhandled(this, tail);
        }
        Self::SetLiveRangeAssignedRegister(this, range, reg);
        range
    }

    pub unsafe fn ReloadLiveRanges(
        this: *mut Self,
        to_be_live: *const SmallZoneMap_TopLevelLiveRange_ptr_i32_16,
        position: LifetimePosition,
    ) {
        // Assumption: All ranges in {to_be_live} are currently spilled and there are
        // no conflicting registers in the active ranges.
        // The former is ensured by SpillNotLiveRanges, the latter is by construction
        // of the to_be_live set.
        let mut begin_1 = SmallMap_4241::begin_const(to_be_live as *const SmallMap_4241);
        let end_1 = SmallMap_4241::base_end_const_6f0b0(to_be_live as *const SmallMap_4241);
        while !SmallMap_4241_const_iterator::base_op_eq_const_iterator_ref_const_181a5(
            &raw const begin_1,
            &raw const end_1,
        ) {
            let pair { first: range, second: reg } =
                *SmallMap_4241_const_iterator::base_op_deref_const_466d4(&raw const begin_1);
            let mut to_resurrect = TopLevelLiveRange::GetChildCovers(range, position);
            if to_resurrect.is_null() {
                // While the range was life until the end of the predecessor block, it is
                // not live in this block. Either there is a lifetime gap or the range
                // died.
                if FlagValues::trace_turbo_alloc.to_bool() {
                    PrintF(
                        c"No candidate for %d at %d\n".as_ptr(),
                        rt::va!(TopLevelLiveRange::vreg(range), position.value()),
                    );
                }
            } else {
                // We might be resurrecting a range that we spilled until its next use
                // before. In such cases, we have to unsplit it before processing as
                // otherwise we might get register changes from one range to the other
                // in the middle of blocks.
                // If there is a gap between this range and the next, we can just keep
                // it as a register change won't hurt.
                Self::MaybeUndoPreviousSplit(this, to_resurrect);
                if LiveRange::Start(to_resurrect).op_eq(position) {
                    // This range already starts at this block. It might have been spilled,
                    // so we have to unspill it. Otherwise, it is already in the unhandled
                    // queue waiting for processing.
                    if FlagValues::trace_turbo_alloc.to_bool() {
                        PrintF(
                            c"Reload %d:%d starting at %d itself\n".as_ptr(),
                            rt::va!(
                                TopLevelLiveRange::vreg(range),
                                LiveRange::relative_id(to_resurrect),
                                position.value()
                            ),
                        );
                    }
                    if LiveRange::spilled(to_resurrect) {
                        LiveRange::Unspill(to_resurrect);
                        LiveRange::set_controlflow_hint(to_resurrect, reg);
                        Self::AddToUnhandled(this, to_resurrect);
                    } else {
                        // Assign the preassigned register if we know. Otherwise, nothing to
                        // do as already in unhandeled.
                        if reg != kUnassignedRegister {
                            multiset_LiveRange_ptr_9b38::erase(
                                Self::unhandled_live_ranges(this) as *mut multiset_LiveRange_ptr_9b38,
                                &raw const to_resurrect,
                            );
                            // We know that there is no conflict with active ranges, so just
                            // assign the register to the range.
                            to_resurrect = Self::AssignRegisterOnReload(this, to_resurrect, reg);
                            Self::AddToActive(this, to_resurrect);
                        }
                    }
                } else {
                    // This range was spilled before. We have to split it and schedule the
                    // second part for allocation (or assign the register if we know).
                    let mut split =
                        RegisterAllocator::SplitRangeAt(this as *mut RegisterAllocator, to_resurrect, position);
                    if FlagValues::trace_turbo_alloc.to_bool() {
                        PrintF(
                            c"Reload %d:%d starting at %d as %d\n".as_ptr(),
                            rt::va!(
                                TopLevelLiveRange::vreg(range),
                                LiveRange::relative_id(to_resurrect),
                                LiveRange::Start(split).value(),
                                LiveRange::relative_id(split)
                            ),
                        );
                    }
                    if reg != kUnassignedRegister {
                        // We know that there is no conflict with active ranges, so just
                        // assign the register to the range.
                        split = Self::AssignRegisterOnReload(this, split, reg);
                        Self::AddToActive(this, split);
                    } else {
                        // Let normal register assignment find a suitable register.
                        LiveRange::set_controlflow_hint(split, reg);
                        Self::AddToUnhandled(this, split);
                    }
                }
            }
            SmallMap_4241_const_iterator::base_op_inc_c565b(&raw mut begin_1);
        }
    }

    pub unsafe fn ChooseOneOfTwoPredecessorStates(
        this: *mut Self,
        current_block: *mut InstructionBlock,
        boundary: LifetimePosition,
    ) -> RpoNumber {
        // Pick the state that would generate the least spill/reloads.
        // Compute vectors of ranges with use counts for both sides.
        // We count uses only for live ranges that are unique to either the left or
        // the right predecessor since many live ranges are shared between both.
        // Shared ranges don't influence the decision anyway and this is faster.
        let left = RegisterAllocationData::GetSpillState(
            RegisterAllocator::data(this as *const RegisterAllocator),
            *ZoneVector::<RpoNumber>::op_index(InstructionBlock::predecessors(current_block), 0),
        );
        let right = RegisterAllocationData::GetSpillState(
            RegisterAllocator::data(this as *const RegisterAllocator),
            *ZoneVector::<RpoNumber>::op_index(InstructionBlock::predecessors(current_block), 1),
        );
        // Build a set of the `TopLevelLiveRange`s in the left predecessor.
        // Usually this set is very small, e.g., for JetStream2 at most 3 ranges in
        // ~72% of the cases and at most 8 ranges in ~93% of the cases. In those cases
        // `SmallMap` is backed by inline storage and uses fast linear search.
        // In some pathological cases the set grows large (e.g. the Wasm binary of
        // v8:9529) and then `SmallMap` gives us O(log n) worst case lookup when
        // intersecting with the right predecessor below. The set is encoded as a
        // `SmallMap` to `Dummy` values, since we don't have an equivalent `SmallSet`.
        rt::local!(left_set, SmallZoneMap_TopLevelLiveRange_ptr_Dummy_16);
        SmallZoneMap_TopLevelLiveRange_ptr_Dummy_16::internal_ctor_Zone_ptr_b8ca5(
            left_set,
            RegisterAllocator::allocation_zone(this as *const RegisterAllocator),
        );
        let _left_set = rt::guard(left_set);
        for range in rt::values(ZoneVector::<*mut LiveRange>::begin(left), ZoneVector::<*mut LiveRange>::end(left)) {
            let mut parent = LiveRange::TopLevel(range);
            SmallMap_aef9::emplace::<*mut TopLevelLiveRange>(
                left_set as *mut SmallMap_aef9,
                &raw mut parent,
                &mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy { _empty: 0 },
            );
            // The `LiveRange`s in `left` come from the spill state, which is just the
            // list of active `LiveRange`s at the end of the block (see
            // `RememberSpillState`). Since at most one `LiveRange` out of a
            // `TopLevelLiveRange` can be active at the same time, there should never be
            // the same `TopLevelLiveRange` twice in `left_set`, hence this check.
        }
        // Now build a list of ranges unique to either the left or right predecessor.
        rt::local!(unique_range_use_counts, SmallZoneVector<LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount, 16>);
        SmallZoneVector::<LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount, 16>::ctor::<
            { base_kInlineSize_d7631 },
        >(unique_range_use_counts, RegisterAllocator::allocation_zone(this as *const RegisterAllocator));
        for range in rt::values(ZoneVector::<*mut LiveRange>::begin(right), ZoneVector::<*mut LiveRange>::end(right)) {
            let mut parent = LiveRange::TopLevel(range);
            let left_it =
                SmallMap_aef9::find_TopLevelLiveRange_ptr_ref(left_set as *mut SmallMap_aef9, &raw const parent);
            let range_is_shared_left_and_right = !SmallMap_aef9_iterator::base_op_eq_iterator_ref_const_965ef(
                &raw const left_it,
                SmallMap_aef9::base_end_0742d(left_set as *mut SmallMap_aef9),
            );
            if range_is_shared_left_and_right {
                SmallMap_aef9::base_erase_iterator_ref_968f3(left_set as *mut SmallMap_aef9, &raw const left_it);
            } else {
                // This range is unique to the right predecessor, so insert into the list.
                let child = TopLevelLiveRange::GetChildCovers(parent, boundary);
                if !child.is_null() {
                    base_SmallVector_cb3a9::<LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount, 16>::push_back(unique_range_use_counts as *mut base_SmallVector_cb3a9<LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount, 16>, LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount { range: child, use_count_delta: -1 });
                }
            }
        }
        // So far `unique_range_use_counts` contains only the ranges unique in the
        // right predecessor. Now also add the ranges from the left predecessor.
        let mut begin_3 = SmallMap_aef9::base_begin_fc31d(left_set as *mut SmallMap_aef9);
        let end_3 = SmallMap_aef9::base_end_0742d(left_set as *mut SmallMap_aef9);
        while !SmallMap_aef9_iterator::base_op_eq_iterator_ref_const_965ef(&raw const begin_3, end_3) {
            let mut parts = *SmallMap_aef9_iterator::base_op_deref_const_335bd(&raw const begin_3);
            let mut parent = get::<*mut TopLevelLiveRange, LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy>(
                &raw mut parts,
            );
            let child = TopLevelLiveRange::GetChildCovers(*parent, boundary);
            if !child.is_null() {
                base_SmallVector_cb3a9::<LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount, 16>::push_back(unique_range_use_counts as *mut base_SmallVector_cb3a9<LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount, 16>, LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount { range: child, use_count_delta: 1 });
            }
            SmallMap_aef9_iterator::base_op_inc_20aad(&raw mut begin_3);
        }
        // Finally, count the uses for each range.
        let mut use_count_difference: i32 = 0;
        for at_4 in rt::each(
            base_SmallVector_cb3a9::<LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount, 16>::begin(
                unique_range_use_counts
                    as *mut base_SmallVector_cb3a9<
                        LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
                        16,
                    >,
            ),
            base_SmallVector_cb3a9::<LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount, 16>::end(
                unique_range_use_counts
                    as *mut base_SmallVector_cb3a9<
                        LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
                        16,
                    >,
            ),
        ) {
            let LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount { range, use_count_delta: use_count } =
                *at_4;
            if !LiveRange::NextUsePositionRegisterIsBeneficial(range, boundary).is_null() {
                use_count_difference = use_count_difference.wrapping_add(use_count);
            }
        }
        if use_count_difference == 0 {
            // There is a tie in beneficial register uses. Now, look at any use at all.
            // We do not account for all uses, like flowing into a phi.
            // So we just look at ranges still being live.
            if FlagValues::trace_turbo_alloc.to_bool() {
                PrintF(c"Looking at only uses\n".as_ptr(), rt::va!());
            }
            for at_5 in rt::each(
                base_SmallVector_cb3a9::<LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount, 16>::begin(
                    unique_range_use_counts
                        as *mut base_SmallVector_cb3a9<
                            LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
                            16,
                        >,
                ),
                base_SmallVector_cb3a9::<LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount, 16>::end(
                    unique_range_use_counts
                        as *mut base_SmallVector_cb3a9<
                            LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
                            16,
                        >,
                ),
            ) {
                let LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount {
                    range,
                    use_count_delta: use_count,
                } = *at_5;
                if LiveRange::NextUsePosition(range, boundary)
                    != LiveRange::positions(range).end() as *const *mut UsePosition
                {
                    use_count_difference = use_count_difference.wrapping_add(use_count);
                }
            }
        }
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(c"Left predecessor has %d more uses than right\n".as_ptr(), rt::va!(use_count_difference));
        }
        *if use_count_difference > 0 {
            ZoneVector::<RpoNumber>::op_index(InstructionBlock::predecessors(current_block), 0)
        } else {
            ZoneVector::<RpoNumber>::op_index(InstructionBlock::predecessors(current_block), 1)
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
pub struct LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy {
    pub _empty: u8,
}

/// Now build a list of ranges unique to either the left or right predecessor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount {
    /// The set above contains `TopLevelLiveRange`s, but ultimately we want to
    /// count uses of the child `LiveRange` covering `boundary`.
    /// The lookup in `GetChildCovers` is O(log n), so do it only once when
    /// inserting into this list.
    pub range: *mut LiveRange,
    /// +1 if used in the left predecessor, -1 if used in the right predecessor.
    pub use_count_delta: i32,
}

impl LinearScanAllocator {
    pub unsafe fn CheckConflict(
        this: *mut Self,
        rep: MachineRepresentation,
        reg: i32,
        to_be_live: *const SmallZoneMap_TopLevelLiveRange_ptr_i32_16,
    ) -> bool {
        let mut begin_1 = SmallMap_4241::begin_const(to_be_live as *const SmallMap_4241);
        let end_1 = SmallMap_4241::base_end_const_6f0b0(to_be_live as *const SmallMap_4241);
        while !SmallMap_4241_const_iterator::base_op_eq_const_iterator_ref_const_181a5(
            &raw const begin_1,
            &raw const end_1,
        ) {
            let pair { first: range, second: expected_reg } =
                *SmallMap_4241_const_iterator::base_op_deref_const_466d4(&raw const begin_1);
            if RegisterConfiguration::AreAliases(
                RegisterAllocationData::config(RegisterAllocator::data(this as *const RegisterAllocator)),
                LiveRange::representation(range as *const LiveRange),
                expected_reg,
                rep,
                reg,
            ) {
                return true;
            }
            SmallMap_4241_const_iterator::base_op_inc_c565b(&raw mut begin_1);
        }
        false
    }

    pub unsafe fn ComputeStateFromManyPredecessors(
        this: *mut Self,
        current_block: *mut InstructionBlock,
        to_be_live: *mut SmallZoneMap_TopLevelLiveRange_ptr_i32_16,
    ) {
        // Typically this map is very small, e.g., on JetStream2 it has at most 3
        // elements ~80% of the time and at most 8 elements ~94% of the time.
        // Thus use a `SmallZoneMap` to avoid allocations and because linear search
        // in an array is faster than map lookup for such small sizes.
        // We don't want too many inline elements though since `Vote` is pretty large.
        const { assert!(size_of::<SmallZoneMap_5481>() < 4096, "too large stack allocation") };
        rt::local!(counts, SmallZoneMap_5481);
        SmallZoneMap_5481::internal_ctor_Zone_ptr_58df7(
            counts,
            RegisterAllocationData::allocation_zone(RegisterAllocator::data(this as *const RegisterAllocator)),
        );
        let _counts = rt::guard(counts);
        let mut deferred_blocks: i32 = 0;
        let range_1 = InstructionBlock::predecessors(current_block);
        for pred in rt::values(ZoneVector::<RpoNumber>::begin(range_1), ZoneVector::<RpoNumber>::end(range_1)) {
            if !Self::ConsiderBlockForControlFlow(this, current_block, pred) {
                // Back edges of a loop count as deferred here too.
                deferred_blocks = deferred_blocks.wrapping_add(1);
                continue;
            }
            let pred_state =
                RegisterAllocationData::GetSpillState(RegisterAllocator::data(this as *const RegisterAllocator), pred)
                    as *const ZoneVector<*mut LiveRange>;
            for range in rt::values(
                ZoneVector::<*mut LiveRange>::begin_const(pred_state),
                ZoneVector::<*mut LiveRange>::end_const(pred_state),
            ) {
                // We might have spilled the register backwards, so the range we
                // stored might have lost its register. Ignore those.
                if !LiveRange::HasRegisterAssigned(range) {
                    continue;
                }
                let toplevel = LiveRange::TopLevel(range);
                let pair { first: it, second: inserted } = SmallMap_b8ea::try_emplace_i32(
                    counts as *mut SmallMap_b8ea,
                    &raw const toplevel,
                    &mut LiveRange::assigned_register(range),
                );
                if !inserted {
                    let p_2 = &raw mut (*SmallMap_b8ea_iterator::base_op_arrow_const_945fd(&raw const it)).second.count;
                    *p_2 = (*p_2).wrapping_add(1);
                    let p_3 = (&raw mut (*SmallMap_b8ea_iterator::base_op_arrow_const_945fd(&raw const it))
                        .second
                        .used_registers as *mut i32)
                        .offset(LiveRange::assigned_register(range) as isize);
                    *p_3 = (*p_3).wrapping_add(1);
                }
            }
        }
        // Choose the live ranges from the majority.
        let majority =
            InstructionBlock::PredecessorCount(current_block).wrapping_add(2).wrapping_sub(deferred_blocks as usize)
                / 2;
        let mut taken_registers: [bool; RegisterConfiguration::kMaxRegisters as usize] = [
            false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
            false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
            false, false,
        ];
        let assign_to_live =
            LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3319 { this_: this, majority, counts };
        // First round, process fixed registers, as these have precedence.
        // There is only one fixed range per register, so we cannot have
        // conflicts.
        {
            rt::temp!(t_4, __Cr_function_8eaa9<*mut TopLevelLiveRange>);
            <__Cr_function_8eaa9<*mut TopLevelLiveRange>>::__Cr_ctor_Lambda_void_Lambda_647_46af6(
                t_4.p(),
                LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3366 { _empty: 0 },
            );
            LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3319::call(
                &raw const assign_to_live,
                t_4.live(),
                to_be_live,
                &raw mut taken_registers as *mut bool,
            );
        }
        // Second round, process the rest.
        {
            rt::temp!(t_5, __Cr_function_8eaa9<*mut TopLevelLiveRange>);
            <__Cr_function_8eaa9<*mut TopLevelLiveRange>>::__Cr_ctor_Lambda_void_Lambda_647_69666(
                t_5.p(),
                LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3369 { _empty: 0 },
            );
            LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3319::call(
                &raw const assign_to_live,
                t_5.live(),
                to_be_live,
                &raw mut taken_registers as *mut bool,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocator_ComputeStateFromManyPredecessors_Vote {
    pub count: usize,
    pub used_registers: [i32; RegisterConfiguration::kMaxRegisters as usize],
}

impl LinearScanAllocator_ComputeStateFromManyPredecessors_Vote {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, reg: i32) {
        (*this).count = 1;
        (*this).used_registers = [0; RegisterConfiguration::kMaxRegisters as usize];
        *(&raw mut (*this).used_registers as *mut i32).offset(reg as isize) = 1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator {
    pub _empty: u8,
}

impl LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator {
    #[inline]
    pub unsafe fn call(self, lhs: *const TopLevelLiveRange, rhs: *const TopLevelLiveRange) -> bool {
        TopLevelLiveRange::vreg(lhs) < TopLevelLiveRange::vreg(rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3319 {
    pub this_: *mut LinearScanAllocator,
    pub majority: usize,
    pub counts: *mut SmallZoneMap_5481,
}

impl LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3319 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        filter: *mut __Cr_function_8eaa9<*mut TopLevelLiveRange>,
        to_be_live: *mut SmallZoneMap_TopLevelLiveRange_ptr_i32_16,
        taken_registers: *mut bool,
    ) {
        let check_aliasing = kFPAliasing == aliasing_kind::kCombine
            && RegisterAllocator::check_fp_aliasing((*this).this_ as *const RegisterAllocator);
        let mut begin_1 = SmallMap_b8ea::base_begin_0637f((*this).counts as *mut SmallMap_b8ea);
        let end_1 = SmallMap_b8ea::base_end_df363((*this).counts as *mut SmallMap_b8ea);
        while !SmallMap_b8ea_iterator::base_op_eq_iterator_ref_const_965ef(&raw const begin_1, end_1) {
            'next: {
                let val = SmallMap_b8ea_iterator::base_op_deref_const_335bd(&raw const begin_1)
                    as *const pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>;
                if !<__Cr_function_8eaa9<*mut TopLevelLiveRange>>::__Cr_call_T_const_a7ced(filter, (*val).first) {
                    break 'next;
                }
                if (*val).second.count >= (*this).majority {
                    let mut register_max: i32 = 0;
                    let mut reg = kUnassignedRegister;
                    let mut conflict = false;
                    let mut num_regs = RegisterAllocator::num_registers((*this).this_ as *const RegisterAllocator);
                    let mut num_codes =
                        RegisterAllocator::num_allocatable_registers((*this).this_ as *const RegisterAllocator);
                    let mut codes =
                        RegisterAllocator::allocatable_register_codes((*this).this_ as *const RegisterAllocator);
                    let rep = LiveRange::representation((*val).first as *const LiveRange);
                    if check_aliasing
                        && (rep == machine_representation::kFloat32
                            || rep == machine_representation::kSimd128
                            || rep == machine_representation::kSimd256)
                    {
                        LinearScanAllocator::GetFPRegisterSet(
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
                                    LinearScanAllocator::CheckConflict((*this).this_, rep, reg, to_be_live)
                                } else {
                                    *taken_registers.offset(reg as isize)
                                };
                            }
                        }
                        idx += 1;
                    }
                    if conflict {
                        reg = kUnassignedRegister;
                    } else if !check_aliasing {
                        *taken_registers.offset(reg as isize) = true;
                    }
                    if FlagValues::trace_turbo_alloc.to_bool() {
                        PrintF(
                            c"Reset %d as live due vote %zu in %s\n".as_ptr(),
                            rt::va!(
                                TopLevelLiveRange::vreg((*val).first),
                                (*val).second.count,
                                RegisterAllocator::RegisterName_MachineRepresentation(
                                    (*this).this_ as *const RegisterAllocator,
                                    reg,
                                    LiveRange::representation((*val).first as *const LiveRange)
                                )
                            ),
                        );
                    }
                    SmallMap_4241::emplace_f1a1(
                        to_be_live as *mut SmallMap_4241,
                        &raw const (*val).first,
                        &raw mut reg,
                    );
                }
            }
            SmallMap_b8ea_iterator::base_op_inc_20aad(&raw mut begin_1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3366 {
    pub _empty: u8,
}

impl LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3366 {
    #[inline]
    pub unsafe fn call(this: *const Self, r: *mut TopLevelLiveRange) -> bool { TopLevelLiveRange::IsFixed(r) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3369 {
    pub _empty: u8,
}

impl LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3369 {
    #[inline]
    pub unsafe fn call(this: *const Self, r: *mut TopLevelLiveRange) -> bool { !TopLevelLiveRange::IsFixed(r) }
}

impl LinearScanAllocator {
    // Helper methods for choosing state after control flow events.

    pub unsafe fn ConsiderBlockForControlFlow(
        this: *mut Self,
        current_block: *mut InstructionBlock,
        predecessor: RpoNumber,
    ) -> bool {
        // We ignore predecessors on back edges when looking for control flow effects,
        // as those lie in the future of allocation and we have no data yet. Also,
        // deferred bocks are ignored on deferred to non-deferred boundaries, as we do
        // not want them to influence allocation of non deferred code.
        predecessor.op_lt(InstructionBlock::rpo_number(current_block))
            && (InstructionBlock::IsDeferred(current_block)
                || !InstructionBlock::IsDeferred(InstructionSequence::InstructionBlockAt(
                    RegisterAllocator::code(this as *const RegisterAllocator),
                    predecessor,
                )))
    }

    pub unsafe fn UpdateDeferredFixedRanges(this: *mut Self, block: *mut InstructionBlock) {
        if InstructionBlock::IsDeferred(block) {
            let max =
                LifetimePosition::InstructionFromInstructionIndex(Self::LastDeferredInstructionIndex(this, block));
            // Adds range back to inactive, resolving resulting conflicts.
            let add_to_inactive = LinearScanAllocator_UpdateDeferredFixedRanges_Lambda { this_: this, max };
            if RegisterAllocator::mode(this as *const RegisterAllocator) == register_kind::kGeneral {
                let range_1 = RegisterAllocationData::fixed_live_ranges(RegisterAllocator::data(
                    this as *const RegisterAllocator,
                ));
                for current in rt::values(
                    ZoneVector::<*mut TopLevelLiveRange>::begin(range_1),
                    ZoneVector::<*mut TopLevelLiveRange>::end(range_1),
                ) {
                    if !current.is_null() {
                        if TopLevelLiveRange::IsDeferredFixed(current) {
                            LinearScanAllocator_UpdateDeferredFixedRanges_Lambda::call(
                                &raw const add_to_inactive,
                                current as *mut LiveRange,
                            );
                        }
                    }
                }
            } else if RegisterAllocator::mode(this as *const RegisterAllocator) == register_kind::kDouble {
                let range_2 = RegisterAllocationData::fixed_double_live_ranges(RegisterAllocator::data(
                    this as *const RegisterAllocator,
                ));
                for current in rt::values(
                    ZoneVector::<*mut TopLevelLiveRange>::begin(range_2),
                    ZoneVector::<*mut TopLevelLiveRange>::end(range_2),
                ) {
                    if !current.is_null() {
                        if TopLevelLiveRange::IsDeferredFixed(current) {
                            LinearScanAllocator_UpdateDeferredFixedRanges_Lambda::call(
                                &raw const add_to_inactive,
                                current as *mut LiveRange,
                            );
                        }
                    }
                }
                if kFPAliasing == aliasing_kind::kCombine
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
                            if TopLevelLiveRange::IsDeferredFixed(current) {
                                LinearScanAllocator_UpdateDeferredFixedRanges_Lambda::call(
                                    &raw const add_to_inactive,
                                    current as *mut LiveRange,
                                );
                            }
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
                            if TopLevelLiveRange::IsDeferredFixed(current) {
                                LinearScanAllocator_UpdateDeferredFixedRanges_Lambda::call(
                                    &raw const add_to_inactive,
                                    current as *mut LiveRange,
                                );
                            }
                        }
                    }
                }
            } else {
                let range_5 = RegisterAllocationData::fixed_simd128_live_ranges(RegisterAllocator::data(
                    this as *const RegisterAllocator,
                ));
                for current in rt::values(
                    ZoneVector::<*mut TopLevelLiveRange>::begin(range_5),
                    ZoneVector::<*mut TopLevelLiveRange>::end(range_5),
                ) {
                    if !current.is_null() {
                        if TopLevelLiveRange::IsDeferredFixed(current) {
                            LinearScanAllocator_UpdateDeferredFixedRanges_Lambda::call(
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
                    if TopLevelLiveRange::IsDeferredFixed(LiveRange::TopLevel(*it)) {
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
pub struct LinearScanAllocator_UpdateDeferredFixedRanges_Lambda {
    pub this_: *mut LinearScanAllocator,
    pub max: LifetimePosition,
}

impl LinearScanAllocator_UpdateDeferredFixedRanges_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, range: *mut LiveRange) {
        LinearScanAllocator::AddToInactive((*this).this_, range);
        // Splits other if it conflicts with range. Other is placed in unhandled
        // for later reallocation.
        let split_conflicting = LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3393 {
            this_: (*this).this_,
            max: (*this).max,
        };
        // Now check for conflicts in active and inactive ranges. We might have
        // conflicts in inactive, as we do not do this check on every block
        // boundary but only on deferred/non-deferred changes but inactive
        // live ranges might become live on any block boundary.
        let range_1 = LinearScanAllocator::active_live_ranges((*this).this_);
        for active in
            rt::values(ZoneVector::<*mut LiveRange>::begin(range_1), ZoneVector::<*mut LiveRange>::end(range_1))
        {
            {
                rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut LiveRange>);
                __Cr_function_703b7::<*const __policy_storage, *mut LiveRange>::__Cr_ctor_Lambda_void_Lambda_647_347bf(
                    t_1.p(),
                    LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3439 { this_: (*this).this_ },
                );
                LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3393::call(
                    &raw const split_conflicting,
                    range,
                    active,
                    t_1.live(),
                );
            }
        }
        let mut reg: i32 = 0;
        while reg < RegisterAllocator::num_registers((*this).this_ as *const RegisterAllocator) {
            'next: {
                if (kFPAliasing != aliasing_kind::kCombine
                    || !RegisterAllocator::check_fp_aliasing((*this).this_ as *const RegisterAllocator))
                    && reg != LiveRange::assigned_register(range)
                {
                    break 'next;
                }
                let range_2 = LinearScanAllocator::inactive_live_ranges((*this).this_, reg);
                for inactive in
                    rt::values(ZoneVector::<*mut LiveRange>::begin(range_2), ZoneVector::<*mut LiveRange>::end(range_2))
                {
                    if LiveRange::NextStart(inactive).op_gt((*this).max) {
                        break;
                    }
                    {
                        rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *mut LiveRange>);
                        __Cr_function_703b7::<*const __policy_storage, *mut LiveRange>::__Cr_ctor_Lambda_void_Lambda_647_81279(t_2.p(), LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3452 { this_: (*this).this_ });
                        LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3393::call(
                            &raw const split_conflicting,
                            range,
                            inactive,
                            t_2.live(),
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
pub struct LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3393 {
    pub this_: *mut LinearScanAllocator,
    pub max: LifetimePosition,
}

impl LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3393 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        range: *mut LiveRange,
        other: *mut LiveRange,
        update_caches: *mut __Cr_function_703b7<*const __policy_storage, *mut LiveRange>,
    ) {
        if TopLevelLiveRange::IsFixed(LiveRange::TopLevel(other)) {
            return;
        }
        let reg = LiveRange::assigned_register(range);
        if kFPAliasing != aliasing_kind::kCombine
            || !RegisterAllocator::check_fp_aliasing((*this).this_ as *const RegisterAllocator)
        {
            if LiveRange::assigned_register(other) != reg {
                return;
            }
        } else if !RegisterConfiguration::AreAliases(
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
        let next_start = LiveRange::FirstIntersection(range, other);
        if !next_start.IsValid() || next_start.op_gt((*this).max) {
            // There is no conflict or the conflict is outside of the current
            // stretch of deferred code. In either case we can ignore the
            // inactive range.
            return;
        }
        // They overlap. So we need to split active and reschedule it
        // for allocation.
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(
                c"Resolving conflict of %d with deferred fixed for register %s\n".as_ptr(),
                rt::va!(
                    TopLevelLiveRange::vreg(LiveRange::TopLevel(other)),
                    RegisterAllocator::RegisterName_MachineRepresentation(
                        (*this).this_ as *const RegisterAllocator,
                        LiveRange::assigned_register(other),
                        LiveRange::representation(other)
                    )
                ),
            );
        }
        let split_off = LiveRange::SplitAt(
            other,
            next_start,
            RegisterAllocationData::allocation_zone(RegisterAllocator::data((*this).this_ as *const RegisterAllocator)),
        );
        // Try to get the same register after the deferred block.
        LiveRange::set_controlflow_hint(split_off, LiveRange::assigned_register(other));
        LinearScanAllocator::AddToUnhandled((*this).this_, split_off);
        __Cr_function_703b7::<*const __policy_storage, *mut LiveRange>::__Cr_call_T_const_fdabb(update_caches, other);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3439 {
    pub this_: *mut LinearScanAllocator,
}

impl LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3439 {
    #[inline]
    pub unsafe fn call(this: *const Self, updated: *mut LiveRange) {
        (*(*this).this_).next_active_ranges_change_ =
            *min_LifetimePosition(&LiveRange::End(updated), &raw const (*(*this).this_).next_active_ranges_change_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3452 {
    pub this_: *mut LinearScanAllocator,
}

impl LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3452 {
    #[inline]
    pub unsafe fn call(this: *const Self, updated: *mut LiveRange) {
        (*(*this).this_).next_inactive_ranges_change_ =
            *min_LifetimePosition(&LiveRange::End(updated), &raw const (*(*this).this_).next_inactive_ranges_change_);
    }
}

impl LinearScanAllocator {
    pub unsafe fn HasNonDeferredPredecessor(this: *mut Self, block: *mut InstructionBlock) -> bool {
        let range_1 = InstructionBlock::predecessors(block);
        for pred in rt::values(ZoneVector::<RpoNumber>::begin(range_1), ZoneVector::<RpoNumber>::end(range_1)) {
            let pred_block = InstructionSequence::InstructionBlockAt(
                RegisterAllocator::code(this as *const RegisterAllocator),
                pred,
            );
            if !InstructionBlock::IsDeferred(pred_block) {
                return true;
            }
        }
        false
    }

    /// Phase 4: compute register assignments.
    pub unsafe fn AllocateRegisters(this: *mut Self) {
        RegisterAllocator::SplitAndSpillRangesDefinedByMemoryOperand(this as *mut RegisterAllocator);
        RegisterAllocationData::ResetSpillState(RegisterAllocator::data(this as *const RegisterAllocator));
        if FlagValues::trace_turbo_alloc.to_bool() {
            Self::PrintRangeOverview(this);
        }
        let live_ranges_size = ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges(
            RegisterAllocator::data(this as *const RegisterAllocator),
        ));
        let range_1 = RegisterAllocationData::live_ranges(RegisterAllocator::data(this as *const RegisterAllocator));
        for range in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range_1),
            ZoneVector::<*mut TopLevelLiveRange>::end(range_1),
        ) {
            // TODO(neis): crbug.com/831822
            let _cmp = CmpEQImpl_usize_usize(
                live_ranges_size,
                ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges(
                    RegisterAllocator::data(this as *const RegisterAllocator),
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"live_ranges_size == data()->live_ranges().size()");
            if !RegisterAllocator::CanProcessRange(this as *const RegisterAllocator, range as *mut LiveRange) {
                continue;
            }
            let mut to_add = range as *mut LiveRange;
            while !to_add.is_null() {
                if !LiveRange::spilled(to_add) {
                    Self::AddToUnhandled(this, to_add);
                }
                to_add = LiveRange::next(to_add);
            }
        }
        if RegisterAllocator::mode(this as *const RegisterAllocator) == register_kind::kGeneral {
            let range_2 =
                RegisterAllocationData::fixed_live_ranges(RegisterAllocator::data(this as *const RegisterAllocator));
            for current in rt::values(
                ZoneVector::<*mut TopLevelLiveRange>::begin(range_2),
                ZoneVector::<*mut TopLevelLiveRange>::end(range_2),
            ) {
                if !current.is_null() {
                    if TopLevelLiveRange::IsDeferredFixed(current) {
                        continue;
                    }
                    Self::AddToInactive(this, current as *mut LiveRange);
                }
            }
        } else if RegisterAllocator::mode(this as *const RegisterAllocator) == register_kind::kDouble {
            let range_3 = RegisterAllocationData::fixed_double_live_ranges(RegisterAllocator::data(
                this as *const RegisterAllocator,
            ));
            for current in rt::values(
                ZoneVector::<*mut TopLevelLiveRange>::begin(range_3),
                ZoneVector::<*mut TopLevelLiveRange>::end(range_3),
            ) {
                if !current.is_null() {
                    if TopLevelLiveRange::IsDeferredFixed(current) {
                        continue;
                    }
                    Self::AddToInactive(this, current as *mut LiveRange);
                }
            }
            if kFPAliasing == aliasing_kind::kCombine
                && RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
            {
                let range_4 = RegisterAllocationData::fixed_float_live_ranges(RegisterAllocator::data(
                    this as *const RegisterAllocator,
                ));
                for current in rt::values(
                    ZoneVector::<*mut TopLevelLiveRange>::begin(range_4),
                    ZoneVector::<*mut TopLevelLiveRange>::end(range_4),
                ) {
                    if !current.is_null() {
                        if TopLevelLiveRange::IsDeferredFixed(current) {
                            continue;
                        }
                        Self::AddToInactive(this, current as *mut LiveRange);
                    }
                }
                let range_5 = RegisterAllocationData::fixed_simd128_live_ranges(RegisterAllocator::data(
                    this as *const RegisterAllocator,
                ));
                for current in rt::values(
                    ZoneVector::<*mut TopLevelLiveRange>::begin(range_5),
                    ZoneVector::<*mut TopLevelLiveRange>::end(range_5),
                ) {
                    if !current.is_null() {
                        if TopLevelLiveRange::IsDeferredFixed(current) {
                            continue;
                        }
                        Self::AddToInactive(this, current as *mut LiveRange);
                    }
                }
            }
        } else {
            let range_6 = RegisterAllocationData::fixed_simd128_live_ranges(RegisterAllocator::data(
                this as *const RegisterAllocator,
            ));
            for current in rt::values(
                ZoneVector::<*mut TopLevelLiveRange>::begin(range_6),
                ZoneVector::<*mut TopLevelLiveRange>::end(range_6),
            ) {
                if !current.is_null() {
                    if TopLevelLiveRange::IsDeferredFixed(current) {
                        continue;
                    }
                    Self::AddToInactive(this, current as *mut LiveRange);
                }
            }
        }
        let mut last_block = RpoNumber::FromInt(0);
        let max_blocks = RpoNumber::FromInt(
            InstructionSequence::InstructionBlockCount(RegisterAllocator::code(this as *const RegisterAllocator))
                .wrapping_sub(1),
        );
        let mut next_block_boundary = LifetimePosition::InstructionFromInstructionIndex(
            InstructionBlock::last_instruction_index(InstructionSequence::InstructionBlockAt(
                RegisterAllocationData::code(RegisterAllocator::data(this as *const RegisterAllocator)),
                last_block,
            )),
        )
        .NextFullStart();
        let mut in_deferred_block = false;
        // Process all ranges. We also need to ensure that we have seen all block
        // boundaries. Linear scan might have assigned and spilled ranges before
        // reaching the last block and hence we would ignore control flow effects for
        // those. Not only does this produce a potentially bad assignment, it also
        // breaks with the invariant that we undo spills that happen in deferred code
        // when crossing a deferred/non-deferred boundary.
        while !multiset_LiveRange_ptr_9b38::empty(
            Self::unhandled_live_ranges(this) as *const multiset_LiveRange_ptr_9b38
        ) || last_block.op_lt(max_blocks)
        {
            TickCounter::TickAndMaybeEnterSafepoint(RegisterAllocationData::tick_counter(RegisterAllocator::data(
                this as *const RegisterAllocator,
            )));
            let current: *mut LiveRange = if multiset_LiveRange_ptr_9b38::empty(
                Self::unhandled_live_ranges(this) as *const multiset_LiveRange_ptr_9b38
            ) {
                std::ptr::null_mut::<LiveRange>()
            } else {
                *__tree_const_iterator_LiveRange_ptr_e887::__Cr_op_deref_const_5e1ef(
                    &multiset_LiveRange_ptr_9b38::begin(
                        Self::unhandled_live_ranges(this) as *mut multiset_LiveRange_ptr_9b38
                    ),
                )
            };
            let position: LifetimePosition =
                if !current.is_null() { LiveRange::Start(current) } else { next_block_boundary };
            // Check whether we just moved across a block boundary. This will trigger
            // for the first range that is past the current boundary.
            if position.op_ge(next_block_boundary) {
                if FlagValues::trace_turbo_alloc.to_bool() {
                    PrintF(
                        c"Processing boundary at %d leaving %d\n".as_ptr(),
                        rt::va!(next_block_boundary.value(), last_block.ToInt()),
                    );
                }
                // Forward state to before block boundary
                let end_of_block = next_block_boundary.PrevStart().End();
                Self::ForwardStateTo(this, end_of_block);
                // Remember this state.
                let current_block = InstructionSequence::GetInstructionBlock(
                    RegisterAllocationData::code(RegisterAllocator::data(this as *const RegisterAllocator)),
                    next_block_boundary.ToInstructionIndex(),
                );
                // Store current spill state (as the state at end of block). For
                // simplicity, we store the active ranges, e.g., the live ranges that
                // are not spilled.
                RegisterAllocationData::RememberSpillState(
                    RegisterAllocator::data(this as *const RegisterAllocator),
                    last_block,
                    Self::active_live_ranges(this),
                );
                // Only reset the state if this was not a direct fallthrough. Otherwise
                // control flow resolution will get confused (it does not expect changes
                // across fallthrough edges.).
                let fallthrough = InstructionBlock::PredecessorCount(current_block) == 1
                    && (*ZoneVector::<RpoNumber>::op_index(InstructionBlock::predecessors(current_block), 0))
                        .IsNext(InstructionBlock::rpo_number(current_block));
                // When crossing a deferred/non-deferred boundary, we have to load or
                // remove the deferred fixed ranges from inactive.
                if in_deferred_block != InstructionBlock::IsDeferred(current_block) {
                    in_deferred_block = InstructionBlock::IsDeferred(current_block);
                    Self::ForwardStateTo(this, next_block_boundary);
                    Self::UpdateDeferredFixedRanges(this, current_block);
                }
                // Allocation relies on the fact that each non-deferred block has at
                // least one non-deferred predecessor. Check this invariant here.
                if !fallthrough {
                    // We are currently at next_block_boundary - 1. Move the state to the
                    // actual block boundary position. In particular, we have to
                    // reactivate inactive ranges so that they get rescheduled for
                    // allocation if they were not live at the predecessors.
                    Self::ForwardStateTo(this, next_block_boundary);
                    rt::local!(to_be_live, SmallZoneMap_TopLevelLiveRange_ptr_i32_16);
                    SmallZoneMap_TopLevelLiveRange_ptr_i32_16::internal_ctor_Zone_ptr_b8ca5(
                        to_be_live,
                        RegisterAllocator::allocation_zone(this as *const RegisterAllocator),
                    );
                    let _to_be_live = rt::guard(to_be_live);
                    // If we end up deciding to use the state of the immediate
                    // predecessor, it is better not to perform a change. It would lead to
                    // the same outcome anyway.
                    // This may never happen on boundaries between deferred and
                    // non-deferred code, as we rely on explicit respill to ensure we
                    // spill at definition.
                    let mut no_change_required = false;
                    let pick_state_from = LinearScanAllocator_AllocateRegisters_Lambda { this_: this, current_block };
                    // Multiple cases here:
                    // 1) We have a single predecessor => this is a control flow split, so
                    //     just restore the predecessor state.
                    // 2) We have two predecessors => this is a conditional, so break ties
                    //     based on what to do based on forward uses, trying to benefit
                    //     the same branch if in doubt (make one path fast).
                    // 3) We have many predecessors => this is a switch. Compute union
                    //     based on majority, break ties by looking forward.
                    if InstructionBlock::PredecessorCount(current_block) == 1 {
                        if FlagValues::trace_turbo_alloc.to_bool() {
                            PrintF(
                                c"Single predecessor for B%d\n".as_ptr(),
                                rt::va!(InstructionBlock::rpo_number(current_block).ToInt()),
                            );
                        }
                        no_change_required = LinearScanAllocator_AllocateRegisters_Lambda::call(
                            &raw const pick_state_from,
                            *ZoneVector::<RpoNumber>::op_index(InstructionBlock::predecessors(current_block), 0),
                            to_be_live,
                        );
                    } else if InstructionBlock::PredecessorCount(current_block) == 2 {
                        if FlagValues::trace_turbo_alloc.to_bool() {
                            PrintF(
                                c"Two predecessors for B%d\n".as_ptr(),
                                rt::va!(InstructionBlock::rpo_number(current_block).ToInt()),
                            );
                        }
                        // If one of the branches does not contribute any information,
                        // e.g. because it is deferred or a back edge, we can short cut
                        // here right away.
                        let chosen_predecessor: RpoNumber = if !Self::ConsiderBlockForControlFlow(
                            this,
                            current_block,
                            *ZoneVector::<RpoNumber>::op_index(InstructionBlock::predecessors(current_block), 0),
                        ) {
                            *ZoneVector::<RpoNumber>::op_index(InstructionBlock::predecessors(current_block), 1)
                        } else if !Self::ConsiderBlockForControlFlow(
                            this,
                            current_block,
                            *ZoneVector::<RpoNumber>::op_index(InstructionBlock::predecessors(current_block), 1),
                        ) {
                            *ZoneVector::<RpoNumber>::op_index(InstructionBlock::predecessors(current_block), 0)
                        } else {
                            Self::ChooseOneOfTwoPredecessorStates(this, current_block, next_block_boundary)
                        };
                        no_change_required = LinearScanAllocator_AllocateRegisters_Lambda::call(
                            &raw const pick_state_from,
                            chosen_predecessor,
                            to_be_live,
                        );
                    } else {
                        // Merge at the end of, e.g., a switch.
                        Self::ComputeStateFromManyPredecessors(this, current_block, to_be_live);
                    }
                    if !no_change_required {
                        Self::SpillNotLiveRanges(this, to_be_live, next_block_boundary);
                        Self::ReloadLiveRanges(this, to_be_live, next_block_boundary);
                    }
                }
                // Update block information
                last_block = InstructionBlock::rpo_number(current_block);
                next_block_boundary = LifetimePosition::InstructionFromInstructionIndex(
                    InstructionBlock::last_instruction_index(current_block),
                )
                .NextFullStart();
                // We might have created new unhandled live ranges, so cycle around the
                // loop to make sure we pick the top most range in unhandled for
                // processing.
                continue;
            }
            if FlagValues::trace_turbo_alloc.to_bool() {
                PrintF(
                    c"Processing interval %d:%d start=%d\n".as_ptr(),
                    rt::va!(
                        TopLevelLiveRange::vreg(LiveRange::TopLevel(current)),
                        LiveRange::relative_id(current),
                        position.value()
                    ),
                );
            }
            // Now we can erase current, as we are sure to process it.
            multiset_LiveRange_ptr_9b38::erase___tree_const_iterator_LiveRange_ptr_e887(
                Self::unhandled_live_ranges(this) as *mut multiset_LiveRange_ptr_9b38,
                multiset_LiveRange_ptr_9b38::begin(
                    Self::unhandled_live_ranges(this) as *mut multiset_LiveRange_ptr_9b38
                ),
            );
            if LiveRange::IsTopLevel(current) && Self::TryReuseSpillForPhi(this, LiveRange::TopLevel(current)) {
                continue;
            }
            Self::ForwardStateTo(this, position);
            Self::ProcessCurrentRange(this, current);
        }
        if FlagValues::trace_turbo_alloc.to_bool() {
            Self::PrintRangeOverview(this);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocator_AllocateRegisters_Lambda {
    pub this_: *mut LinearScanAllocator,
    pub current_block: *mut InstructionBlock,
}

impl LinearScanAllocator_AllocateRegisters_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        pred: RpoNumber,
        to_be_live: *mut SmallZoneMap_TopLevelLiveRange_ptr_i32_16,
    ) -> bool {
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(c"Using information from B%d\n".as_ptr(), rt::va!(pred.ToInt()));
        }
        // If this is a fall-through that is not across a deferred
        // boundary, there is nothing to do.
        let is_noop = pred.IsNext(InstructionBlock::rpo_number((*this).current_block));
        if !is_noop {
            let spill_state = RegisterAllocationData::GetSpillState(
                RegisterAllocator::data((*this).this_ as *const RegisterAllocator),
                pred,
            );
            if FlagValues::trace_turbo_alloc.to_bool() {
                PrintF(
                    c"Not a fallthrough. Adding %zu elements...\n".as_ptr(),
                    rt::va!(ZoneVector::<*mut LiveRange>::size(spill_state)),
                );
            }
            let pred_end = LifetimePosition::GapFromInstructionIndex(InstructionBlock::code_end(
                InstructionSequence::InstructionBlockAt(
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
                if LiveRange::End(range).op_lt(pred_end) || !LiveRange::HasRegisterAssigned(range) {
                    continue;
                }
                SmallMap_4241::emplace::<TopLevelLiveRange>(
                    to_be_live as *mut SmallMap_4241,
                    &mut LiveRange::TopLevel(range),
                    &mut LiveRange::assigned_register(range),
                );
            }
        }
        is_noop
    }
}

impl LinearScanAllocator {
    pub unsafe fn SetLiveRangeAssignedRegister(this: *mut Self, range: *mut LiveRange, reg: i32) {
        RegisterAllocationData::MarkAllocated(
            RegisterAllocator::data(this as *const RegisterAllocator),
            LiveRange::representation(range),
            reg,
        );
        LiveRange::set_assigned_register(range, reg);
        LiveRange::SetUseHints(range, reg);
        LiveRange::UpdateBundleRegister(range, reg);
        if LiveRange::IsTopLevel(range) && TopLevelLiveRange::is_loop_phi(LiveRange::TopLevel(range)) {
            RegisterAllocationData_PhiMapValue::set_assigned_register(
                RegisterAllocationData::GetPhiMapValueFor_TopLevelLiveRange_ptr(
                    RegisterAllocator::data(this as *const RegisterAllocator),
                    LiveRange::TopLevel(range),
                ),
                reg,
            );
        }
    }

    /// Helper methods for updating the life range lists.
    pub unsafe fn AddToActive(this: *mut Self, range: *mut LiveRange) {
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(
                c"Add live range %d:%d in %s to active\n".as_ptr(),
                rt::va!(
                    TopLevelLiveRange::vreg(LiveRange::TopLevel(range)),
                    LiveRange::relative_id(range),
                    RegisterAllocator::RegisterName_MachineRepresentation(
                        this as *const RegisterAllocator,
                        LiveRange::assigned_register(range),
                        LiveRange::representation(range)
                    )
                ),
            );
        }
        ZoneVector::<*mut LiveRange>::internal_push_back_T_8c5cf(Self::active_live_ranges(this), &raw const range);
        (*this).next_active_ranges_change_ = *min_LifetimePosition(
            &raw const (*this).next_active_ranges_change_,
            &LiveRange::NextEndAfter(range, LiveRange::Start(range)),
        );
    }

    pub unsafe fn AddToInactive(this: *mut Self, range: *mut LiveRange) {
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(
                c"Add live range %d:%d to inactive\n".as_ptr(),
                rt::va!(TopLevelLiveRange::vreg(LiveRange::TopLevel(range)), LiveRange::relative_id(range)),
            );
        }
        (*this).next_inactive_ranges_change_ = *min_LifetimePosition(
            &raw const (*this).next_inactive_ranges_change_,
            &LiveRange::NextStartAfter(range, LiveRange::Start(range)),
        );
        // Keep `inactive_live_ranges` sorted.
        ZoneVector::<*mut LiveRange>::insert(
            Self::inactive_live_ranges(this, LiveRange::assigned_register(range)),
            upper_bound_7ae9(
                ZoneVector::<*mut LiveRange>::begin(Self::inactive_live_ranges(
                    this,
                    LiveRange::assigned_register(range),
                )),
                ZoneVector::<*mut LiveRange>::end(Self::inactive_live_ranges(
                    this,
                    LiveRange::assigned_register(range),
                )),
                &raw const range,
                rt::zeroed!(LinearScanAllocator_InactiveLiveRangeOrdering),
            ),
            1,
            &raw const range,
        );
    }

    pub unsafe fn AddToUnhandled(this: *mut Self, range: *mut LiveRange) {
        if range.is_null() || LiveRange::IsEmpty(range) {
            return;
        }
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(
                c"Add live range %d:%d to unhandled\n".as_ptr(),
                rt::va!(TopLevelLiveRange::vreg(LiveRange::TopLevel(range)), LiveRange::relative_id(range)),
            );
        }
        multiset_LiveRange_ptr_9b38::insert_LiveRange_ptr_ref(
            Self::unhandled_live_ranges(this) as *mut multiset_LiveRange_ptr_9b38,
            &raw const range,
        );
    }

    pub unsafe fn ActiveToHandled(this: *mut Self, it: *mut *mut LiveRange) -> *mut *mut LiveRange {
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(
                c"Moving live range %d:%d from active to handled\n".as_ptr(),
                rt::va!(TopLevelLiveRange::vreg(LiveRange::TopLevel(*it)), LiveRange::relative_id(*it)),
            );
        }
        ZoneVector::<*mut LiveRange>::erase(Self::active_live_ranges(this), it)
    }

    pub unsafe fn ActiveToInactive(
        this: *mut Self,
        it: *mut *mut LiveRange,
        position: LifetimePosition,
    ) -> *mut *mut LiveRange {
        let range = *it;
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(
                c"Moving live range %d:%d from active to inactive\n".as_ptr(),
                rt::va!(TopLevelLiveRange::vreg(LiveRange::TopLevel(range)), LiveRange::relative_id(range)),
            );
        }
        let next_active = LiveRange::NextStartAfter(range, position);
        (*this).next_inactive_ranges_change_ =
            *min_LifetimePosition(&raw const (*this).next_inactive_ranges_change_, &raw const next_active);
        // Keep `inactive_live_ranges` sorted.
        ZoneVector::<*mut LiveRange>::insert(
            Self::inactive_live_ranges(this, LiveRange::assigned_register(range)),
            upper_bound_7ae9(
                ZoneVector::<*mut LiveRange>::begin(Self::inactive_live_ranges(
                    this,
                    LiveRange::assigned_register(range),
                )),
                ZoneVector::<*mut LiveRange>::end(Self::inactive_live_ranges(
                    this,
                    LiveRange::assigned_register(range),
                )),
                &raw const range,
                rt::zeroed!(LinearScanAllocator_InactiveLiveRangeOrdering),
            ),
            1,
            &raw const range,
        );
        ZoneVector::<*mut LiveRange>::erase(Self::active_live_ranges(this), it)
    }

    pub unsafe fn InactiveToHandled(this: *mut Self, it: *mut *mut LiveRange) -> *mut *mut LiveRange {
        let range = *it;
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(
                c"Moving live range %d:%d from inactive to handled\n".as_ptr(),
                rt::va!(TopLevelLiveRange::vreg(LiveRange::TopLevel(range)), LiveRange::relative_id(range)),
            );
        }
        let reg = LiveRange::assigned_register(range);
        // This must keep the order of `inactive_live_ranges` intact since one of its
        // callers `SplitAndSpillIntersecting` relies on it being sorted.
        ZoneVector::<*mut LiveRange>::erase(Self::inactive_live_ranges(this, reg), it)
    }

    pub unsafe fn InactiveToActive(
        this: *mut Self,
        it: *mut *mut LiveRange,
        position: LifetimePosition,
    ) -> *mut *mut LiveRange {
        let range = *it;
        ZoneVector::<*mut LiveRange>::internal_push_back_T_8c5cf(Self::active_live_ranges(this), &raw const range);
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(
                c"Moving live range %d:%d from inactive to active\n".as_ptr(),
                rt::va!(TopLevelLiveRange::vreg(LiveRange::TopLevel(range)), LiveRange::relative_id(range)),
            );
        }
        (*this).next_active_ranges_change_ = *min_LifetimePosition(
            &raw const (*this).next_active_ranges_change_,
            &LiveRange::NextEndAfter(range, position),
        );
        let reg = LiveRange::assigned_register(range);
        // Remove the element without copying O(n) subsequent elements.
        // The order of `inactive_live_ranges` is established afterwards by sorting in
        // `ForwardStateTo`, which is the only caller.
        __Cr_swap_T_T_41_4e003::<*mut LiveRange>(
            it,
            ZoneVector::<*mut LiveRange>::back(Self::inactive_live_ranges(this, reg)),
        );
        ZoneVector::<*mut LiveRange>::internal_pop_back_25ff7(Self::inactive_live_ranges(this, reg));
        it
    }

    pub unsafe fn ForwardStateTo(this: *mut Self, position: LifetimePosition) {
        if position.op_ge((*this).next_active_ranges_change_) {
            (*this).next_active_ranges_change_ = LifetimePosition::MaxPosition();
            let mut it = ZoneVector::<*mut LiveRange>::begin(Self::active_live_ranges(this));
            while it != ZoneVector::<*mut LiveRange>::end(Self::active_live_ranges(this)) {
                let cur_active = *it;
                if LiveRange::End(cur_active).op_le(position) {
                    it = Self::ActiveToHandled(this, it);
                } else if !LiveRange::Covers(cur_active, position) {
                    it = Self::ActiveToInactive(this, it, position);
                } else {
                    (*this).next_active_ranges_change_ = *min_LifetimePosition(
                        &raw const (*this).next_active_ranges_change_,
                        &LiveRange::NextEndAfter(cur_active, position),
                    );
                    it = it.add(1);
                }
            }
        }
        if position.op_ge((*this).next_inactive_ranges_change_) {
            (*this).next_inactive_ranges_change_ = LifetimePosition::MaxPosition();
            let mut reg: i32 = 0;
            while reg < RegisterAllocator::num_registers(this as *const RegisterAllocator) {
                let mut it = ZoneVector::<*mut LiveRange>::begin(Self::inactive_live_ranges(this, reg));
                while it != ZoneVector::<*mut LiveRange>::end(Self::inactive_live_ranges(this, reg)) {
                    let cur_inactive = *it;
                    if LiveRange::End(cur_inactive).op_le(position) {
                        it = Self::InactiveToHandled(this, it);
                    } else if LiveRange::Covers(cur_inactive, position) {
                        it = Self::InactiveToActive(this, it, position);
                    } else {
                        // This modifies `cur_inactive.next_start_` and thus
                        // invalidates the ordering of `inactive_live_ranges(reg)`.
                        (*this).next_inactive_ranges_change_ = *min_LifetimePosition(
                            &raw const (*this).next_inactive_ranges_change_,
                            &LiveRange::NextStartAfter(cur_inactive, position),
                        );
                        it = it.add(1);
                    }
                }
                sort_f7bc(
                    ZoneVector::<*mut LiveRange>::begin(Self::inactive_live_ranges(this, reg)),
                    ZoneVector::<*mut LiveRange>::end(Self::inactive_live_ranges(this, reg)),
                    rt::zeroed!(LinearScanAllocator_InactiveLiveRangeOrdering),
                );
                reg += 1;
            }
        }
    }

    pub unsafe fn LastDeferredInstructionIndex(this: *mut Self, mut start: *mut InstructionBlock) -> i32 {
        let last_block = RpoNumber::FromInt(
            InstructionSequence::InstructionBlockCount(RegisterAllocator::code(this as *const RegisterAllocator))
                .wrapping_sub(1),
        );
        while InstructionBlock::rpo_number(start).op_lt(last_block) {
            let next = InstructionSequence::InstructionBlockAt(
                RegisterAllocator::code(this as *const RegisterAllocator),
                InstructionBlock::rpo_number(start).Next(),
            );
            if !InstructionBlock::IsDeferred(next) {
                break;
            }
            start = next;
        }
        InstructionBlock::last_instruction_index(start)
    }

    pub unsafe fn GetFPRegisterSet(
        this: *const Self,
        rep: MachineRepresentation,
        num_regs: *mut i32,
        num_codes: *mut i32,
        codes: *mut *const i32,
    ) {
        if rep == machine_representation::kFloat32 {
            *num_regs = RegisterConfiguration::num_float_registers(RegisterAllocationData::config(
                RegisterAllocator::data(this as *const RegisterAllocator),
            ));
            *num_codes = RegisterConfiguration::num_allocatable_float_registers(RegisterAllocationData::config(
                RegisterAllocator::data(this as *const RegisterAllocator),
            ));
            *codes = RegisterConfiguration::allocatable_float_codes(RegisterAllocationData::config(
                RegisterAllocator::data(this as *const RegisterAllocator),
            ));
        } else if rep == machine_representation::kSimd128 {
            *num_regs = RegisterConfiguration::num_simd128_registers(RegisterAllocationData::config(
                RegisterAllocator::data(this as *const RegisterAllocator),
            ));
            *num_codes = RegisterConfiguration::num_allocatable_simd128_registers(RegisterAllocationData::config(
                RegisterAllocator::data(this as *const RegisterAllocator),
            ));
            *codes = RegisterConfiguration::allocatable_simd128_codes(RegisterAllocationData::config(
                RegisterAllocator::data(this as *const RegisterAllocator),
            ));
        } else if rep == machine_representation::kSimd256 {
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
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }

    pub unsafe fn GetSIMD128RegisterSet(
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
    /// representation is free (or `MaxPosition` if it has no conflicts).
    /// Results are populated in `free_until_pos`.
    pub unsafe fn FindFreeRegistersForRange(
        this: *mut Self,
        range: *mut LiveRange,
        positions: base_Vector_02473<LifetimePosition>,
    ) {
        let mut num_regs_for_rep = RegisterAllocator::num_registers(this as *const RegisterAllocator);
        let mut num_codes_unused = RegisterAllocator::num_allocatable_registers(this as *const RegisterAllocator);
        let mut codes_unused = RegisterAllocator::allocatable_register_codes(this as *const RegisterAllocator);
        let rep = LiveRange::representation(range);
        if kFPAliasing == aliasing_kind::kCombine
            && (rep == machine_representation::kFloat32 || rep == machine_representation::kSimd128)
        {
            Self::GetFPRegisterSet(
                this,
                rep,
                &raw mut num_regs_for_rep,
                &raw mut num_codes_unused,
                &raw mut codes_unused,
            );
        } else if kFPAliasing == aliasing_kind::kIndependent && rep == machine_representation::kSimd128 {
            Self::GetSIMD128RegisterSet(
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
            *positions.op_index(i as usize) = LifetimePosition::MaxPosition();
            i += 1;
        }
        let range_1 = Self::active_live_ranges(this);
        for cur_active in
            rt::values(ZoneVector::<*mut LiveRange>::begin(range_1), ZoneVector::<*mut LiveRange>::end(range_1))
        {
            let mut cur_reg = LiveRange::assigned_register(cur_active);
            if kFPAliasing != aliasing_kind::kCombine
                || !RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
            {
                *positions.op_index(cur_reg as usize) = LifetimePosition::GapFromInstructionIndex(0);
                if FlagValues::trace_turbo_alloc.to_bool() {
                    PrintF(
                        c"Register %s is free until pos %d (1) due to %d\n".as_ptr(),
                        rt::va!(
                            RegisterAllocator::RegisterName_MachineRepresentation(
                                this as *const RegisterAllocator,
                                cur_reg,
                                LiveRange::representation(cur_active)
                            ),
                            LifetimePosition::GapFromInstructionIndex(0).value(),
                            TopLevelLiveRange::vreg(LiveRange::TopLevel(cur_active))
                        ),
                    );
                }
            } else {
                let mut alias_base_index: i32 = -1;
                let mut aliases = RegisterConfiguration::GetAliases(
                    RegisterAllocationData::config(RegisterAllocator::data(this as *const RegisterAllocator)),
                    LiveRange::representation(cur_active),
                    cur_reg,
                    rep,
                    &raw mut alias_base_index,
                );
                while {
                    let v_1 = aliases;
                    aliases = v_1.wrapping_sub(1);
                    v_1
                } != 0
                {
                    let aliased_reg = alias_base_index.wrapping_add(aliases);
                    *positions.op_index(aliased_reg as usize) = LifetimePosition::GapFromInstructionIndex(0);
                    if FlagValues::trace_turbo_alloc.to_bool() {
                        PrintF(
                            c"Register %s is free until pos %d (1) due to %d\n".as_ptr(),
                            rt::va!(
                                RegisterAllocator::RegisterName_MachineRepresentation(
                                    this as *const RegisterAllocator,
                                    aliased_reg,
                                    rep
                                ),
                                LifetimePosition::GapFromInstructionIndex(0).value(),
                                TopLevelLiveRange::vreg(LiveRange::TopLevel(cur_active))
                            ),
                        );
                    }
                }
            }
        }
        let mut cur_reg: i32 = 0;
        while cur_reg < RegisterAllocator::num_registers(this as *const RegisterAllocator) {
            let range_2 = Self::inactive_live_ranges(this, cur_reg);
            for cur_inactive in
                rt::values(ZoneVector::<*mut LiveRange>::begin(range_2), ZoneVector::<*mut LiveRange>::end(range_2))
            {
                // No need to carry out intersections, when this register won't be
                // interesting to this range anyway.
                // TODO(mtrofin): extend to aliased ranges, too.
                if (kFPAliasing != aliasing_kind::kCombine
                    || !RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator))
                    && ((*positions.op_index(cur_reg as usize)).op_le(LiveRange::NextStart(cur_inactive))
                        || LiveRange::End(range).op_le(LiveRange::NextStart(cur_inactive)))
                {
                    break;
                }
                let next_intersection = LiveRange::FirstIntersection(cur_inactive, range);
                if !next_intersection.IsValid() {
                    continue;
                }
                if kFPAliasing != aliasing_kind::kCombine
                    || !RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
                {
                    *positions.op_index(cur_reg as usize) =
                        *min_LifetimePosition(positions.op_index(cur_reg as usize), &raw const next_intersection);
                    if FlagValues::trace_turbo_alloc.to_bool() {
                        PrintF(
                            c"Register %s is free until pos %d (2)\n".as_ptr(),
                            rt::va!(
                                RegisterAllocator::RegisterName_MachineRepresentation(
                                    this as *const RegisterAllocator,
                                    cur_reg,
                                    LiveRange::representation(cur_inactive)
                                ),
                                (*positions.op_index(cur_reg as usize)).value()
                            ),
                        );
                    }
                } else {
                    let mut alias_base_index: i32 = -1;
                    let mut aliases = RegisterConfiguration::GetAliases(
                        RegisterAllocationData::config(RegisterAllocator::data(this as *const RegisterAllocator)),
                        LiveRange::representation(cur_inactive),
                        cur_reg,
                        rep,
                        &raw mut alias_base_index,
                    );
                    while {
                        let v_4 = aliases;
                        aliases = v_4.wrapping_sub(1);
                        v_4
                    } != 0
                    {
                        let aliased_reg = alias_base_index.wrapping_add(aliases);
                        *positions.op_index(aliased_reg as usize) = *min_LifetimePosition(
                            positions.op_index(aliased_reg as usize),
                            &raw const next_intersection,
                        );
                        if FlagValues::trace_turbo_alloc.to_bool() {
                            PrintF(
                                c"Register %s is free until pos %d (2)\n".as_ptr(),
                                rt::va!(
                                    RegisterAllocator::RegisterName_MachineRepresentation(
                                        this as *const RegisterAllocator,
                                        aliased_reg,
                                        rep
                                    ),
                                    (*positions.op_index(aliased_reg as usize)).value()
                                ),
                            );
                        }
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
    pub unsafe fn ProcessCurrentRange(this: *mut Self, current: *mut LiveRange) {
        let mut free_until_pos = __Cr_array_b7f31::<LifetimePosition, 32>::__Cr_new_1e751();
        Self::FindFreeRegistersForRange(
            this,
            current,
            base_Vector_02473::<LifetimePosition>::new_T_64::<32>(&raw mut free_until_pos),
        );
        if !Self::TryAllocatePreferredReg(
            this,
            current,
            base_Vector_d161b::<LifetimePosition>::new_T_64::<32>(&raw mut free_until_pos),
        ) {
            if !Self::TryAllocateFreeReg(
                this,
                current,
                base_Vector_d161b::<LifetimePosition>::new_T_64::<32>(&raw mut free_until_pos),
            ) {
                Self::AllocateBlockedReg(this, current);
            }
        }
        if LiveRange::HasRegisterAssigned(current) {
            Self::AddToActive(this, current);
        }
    }

    pub unsafe fn TryAllocatePreferredReg(
        this: *mut Self,
        current: *mut LiveRange,
        free_until_pos: base_Vector_d161b<LifetimePosition>,
    ) -> bool {
        let mut hint_register: i32 = 0;
        if LiveRange::RegisterFromControlFlow(current, &raw mut hint_register)
            || LiveRange::RegisterFromFirstHint(current, &raw mut hint_register)
            || LiveRange::RegisterFromBundle(current, &raw mut hint_register)
        {
            if FlagValues::trace_turbo_alloc.to_bool() {
                PrintF(
                    c"Found reg hint %s (free until [%d) for live range %d:%d (end %d[).\n".as_ptr(),
                    rt::va!(
                        RegisterAllocator::RegisterName_MachineRepresentation(
                            this as *const RegisterAllocator,
                            hint_register,
                            LiveRange::representation(current)
                        ),
                        (*free_until_pos.op_index(hint_register as usize)).value(),
                        TopLevelLiveRange::vreg(LiveRange::TopLevel(current)),
                        LiveRange::relative_id(current),
                        LiveRange::End(current).value()
                    ),
                );
            }
            // The desired register is free until the end of the current live range.
            if (*free_until_pos.op_index(hint_register as usize)).op_ge(LiveRange::End(current)) {
                if FlagValues::trace_turbo_alloc.to_bool() {
                    PrintF(
                        c"Assigning preferred reg %s to live range %d:%d\n".as_ptr(),
                        rt::va!(
                            RegisterAllocator::RegisterName_MachineRepresentation(
                                this as *const RegisterAllocator,
                                hint_register,
                                LiveRange::representation(current)
                            ),
                            TopLevelLiveRange::vreg(LiveRange::TopLevel(current)),
                            LiveRange::relative_id(current)
                        ),
                    );
                }
                Self::SetLiveRangeAssignedRegister(this, current, hint_register);
                return true;
            }
        }
        false
    }

    pub unsafe fn PickRegisterThatIsAvailableLongest(
        this: *mut Self,
        current: *mut LiveRange,
        hint_reg: i32,
        free_until_pos: base_Vector_d161b<LifetimePosition>,
    ) -> i32 {
        let mut num_regs: i32 = 0; // used only for the call to GetFPRegisterSet.
        let mut num_codes = RegisterAllocator::num_allocatable_registers(this as *const RegisterAllocator);
        let mut codes = RegisterAllocator::allocatable_register_codes(this as *const RegisterAllocator);
        let rep = LiveRange::representation(current);
        if kFPAliasing == aliasing_kind::kCombine
            && (rep == machine_representation::kFloat32 || rep == machine_representation::kSimd128)
        {
            Self::GetFPRegisterSet(this, rep, &raw mut num_regs, &raw mut num_codes, &raw mut codes);
        } else if kFPAliasing == aliasing_kind::kIndependent && rep == machine_representation::kSimd128 {
            Self::GetSIMD128RegisterSet(this, &raw mut num_regs, &raw mut num_codes, &raw mut codes);
        }
        // Find the register which stays free for the longest time. Check for
        // the hinted register first, as we might want to use that one. Only
        // count full instructions for free ranges, as an instruction's internal
        // positions do not help but might shadow a hinted register. This is
        // typically the case for function calls, where all registered are
        // cloberred after the call except for the argument registers, which are
        // set before the call. Hence, the argument registers always get ignored,
        // as their available time is shorter.
        let mut reg: i32 = if hint_reg == kUnassignedRegister { *codes.add(0) } else { hint_reg };
        let mut current_free = (*free_until_pos.op_index(reg as usize)).ToInstructionIndex();
        let mut i: i32 = 0;
        while i < num_codes {
            let code = *codes.offset(i as isize);
            // Prefer registers that have no fixed uses to avoid blocking later hints.
            // We use the first register that has no fixed uses to ensure we use
            // byte addressable registers in ia32 first.
            let candidate_free = (*free_until_pos.op_index(code as usize)).ToInstructionIndex();
            if FlagValues::trace_turbo_alloc.to_bool() {
                PrintF(
                    c"Register %s in free until %d\n".as_ptr(),
                    rt::va!(
                        RegisterAllocator::RegisterName_MachineRepresentation(
                            this as *const RegisterAllocator,
                            code,
                            LiveRange::representation(current)
                        ),
                        candidate_free
                    ),
                );
            }
            if candidate_free > current_free
                || (candidate_free == current_free
                    && reg != hint_reg
                    && (RegisterAllocationData::HasFixedUse(
                        RegisterAllocator::data(this as *const RegisterAllocator),
                        LiveRange::representation(current),
                        reg,
                    ) && !RegisterAllocationData::HasFixedUse(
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

    pub unsafe fn TryAllocateFreeReg(
        this: *mut Self,
        current: *mut LiveRange,
        free_until_pos: base_Vector_d161b<LifetimePosition>,
    ) -> bool {
        // Compute register hint, if such exists.
        let mut hint_reg = kUnassignedRegister;
        if !(LiveRange::RegisterFromControlFlow(current, &raw mut hint_reg)
            || LiveRange::RegisterFromFirstHint(current, &raw mut hint_reg))
        {
            LiveRange::RegisterFromBundle(current, &raw mut hint_reg);
        }
        let reg = Self::PickRegisterThatIsAvailableLongest(this, current, hint_reg, free_until_pos);
        let pos = *free_until_pos.op_index(reg as usize);
        if pos.op_le(LiveRange::Start(current)) {
            // All registers are blocked.
            return false;
        }
        if pos.op_lt(LiveRange::End(current)) {
            // Register reg is available at the range start but becomes blocked before
            // the range end. Split current before the position where it becomes
            // blocked. Shift the split position to the last gap position. This is to
            // ensure that if a connecting move is needed, that move coincides with the
            // start of the range that it defines. See crbug.com/1182985.
            let gap_pos: LifetimePosition = if pos.IsGapPosition() { pos } else { pos.FullStart().End() };
            if gap_pos.op_le(LiveRange::Start(current)) {
                return false;
            }
            let tail = RegisterAllocator::SplitRangeAt(this as *mut RegisterAllocator, current, gap_pos);
            Self::AddToUnhandled(this, tail);
            // Try to allocate preferred register once more.
            if Self::TryAllocatePreferredReg(this, current, free_until_pos) {
                return true;
            }
        }
        // Register reg is available at the range start and is free until the range
        // end.
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(
                c"Assigning free reg %s to live range %d:%d\n".as_ptr(),
                rt::va!(
                    RegisterAllocator::RegisterName_MachineRepresentation(
                        this as *const RegisterAllocator,
                        reg,
                        LiveRange::representation(current)
                    ),
                    TopLevelLiveRange::vreg(LiveRange::TopLevel(current)),
                    LiveRange::relative_id(current)
                ),
            );
        }
        Self::SetLiveRangeAssignedRegister(this, current, reg);
        true
    }

    pub unsafe fn AllocateBlockedReg(this: *mut Self, current: *mut LiveRange) {
        let register_use = LiveRange::NextRegisterPosition(current, LiveRange::Start(current));
        if register_use.is_null() {
            // There is no use in the current live range that requires a register.
            // We can just spill it.
            let mut begin_spill: *mut LiveRange = std::ptr::null_mut::<LiveRange>();
            let spill_pos = RegisterAllocator::FindOptimalSpillingPos(
                this as *mut RegisterAllocator,
                current,
                LiveRange::Start(current),
                &raw mut begin_spill,
            );
            Self::MaybeSpillPreviousRanges(this, begin_spill, spill_pos, current);
            RegisterAllocator::Spill(this as *mut RegisterAllocator, current);
            return;
        }
        let rep = LiveRange::representation(current);
        // use_pos keeps track of positions a register/alias is used at.
        // block_pos keeps track of positions where a register/alias is blocked
        // from.
        let mut use_pos = __Cr_array_b7f31::<LifetimePosition, 32>::__Cr_new_1e751();
        __Cr_array_b7f31::<LifetimePosition, 32>::fill(&raw mut use_pos, &LifetimePosition::MaxPosition());
        let mut block_pos = __Cr_array_b7f31::<LifetimePosition, 32>::__Cr_new_1e751();
        __Cr_array_b7f31::<LifetimePosition, 32>::fill(&raw mut block_pos, &LifetimePosition::MaxPosition());
        let range_1 = Self::active_live_ranges(this);
        for range in
            rt::values(ZoneVector::<*mut LiveRange>::begin(range_1), ZoneVector::<*mut LiveRange>::end(range_1))
        {
            let mut cur_reg = LiveRange::assigned_register(range);
            let is_fixed_or_cant_spill = TopLevelLiveRange::IsFixed(LiveRange::TopLevel(range))
                || !LiveRange::CanBeSpilled(range, LiveRange::Start(current));
            if kFPAliasing != aliasing_kind::kCombine
                || !RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
            {
                if is_fixed_or_cant_spill {
                    let from_1 = LifetimePosition::GapFromInstructionIndex(0);
                    let to_2 = __Cr_array_b7f31::<LifetimePosition, 32>::op_index(&raw mut use_pos, cur_reg as usize);
                    *to_2 = from_1;
                    let from_3 = to_2 as *const LifetimePosition;
                    let to_4 = __Cr_array_b7f31::<LifetimePosition, 32>::op_index(&raw mut block_pos, cur_reg as usize);
                    *to_4 = *from_3;
                } else {
                    *__Cr_array_b7f31::<LifetimePosition, 32>::op_index(&raw mut use_pos, cur_reg as usize) =
                        LiveRange::NextLifetimePositionRegisterIsBeneficial(range, &LiveRange::Start(current));
                }
            } else {
                let mut alias_base_index: i32 = -1;
                let mut aliases = RegisterConfiguration::GetAliases(
                    RegisterAllocationData::config(RegisterAllocator::data(this as *const RegisterAllocator)),
                    LiveRange::representation(range),
                    cur_reg,
                    rep,
                    &raw mut alias_base_index,
                );
                while {
                    let v_5 = aliases;
                    aliases = v_5.wrapping_sub(1);
                    v_5
                } != 0
                {
                    let aliased_reg = alias_base_index.wrapping_add(aliases);
                    if is_fixed_or_cant_spill {
                        let from_6 = LifetimePosition::GapFromInstructionIndex(0);
                        let to_7 =
                            __Cr_array_b7f31::<LifetimePosition, 32>::op_index(&raw mut use_pos, aliased_reg as usize);
                        *to_7 = from_6;
                        let from_8 = to_7 as *const LifetimePosition;
                        let to_9 = __Cr_array_b7f31::<LifetimePosition, 32>::op_index(
                            &raw mut block_pos,
                            aliased_reg as usize,
                        );
                        *to_9 = *from_8;
                    } else {
                        {
                            let mut t_12 = rt::room!(LifetimePosition);
                            let mut t_13 = rt::room!(LifetimePosition);
                            let from_10 = min_LifetimePosition(
                                __Cr_array_b7f31::<LifetimePosition, 32>::op_index(
                                    &raw mut block_pos,
                                    aliased_reg as usize,
                                ),
                                {
                                    t_12 = LiveRange::Start(current);
                                    t_13 = LiveRange::NextLifetimePositionRegisterIsBeneficial(range, &raw const t_12);
                                    &raw const t_13
                                },
                            );
                            let to_11 = __Cr_array_b7f31::<LifetimePosition, 32>::op_index(
                                &raw mut use_pos,
                                aliased_reg as usize,
                            );
                            *to_11 = *from_10;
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
                let is_fixed = TopLevelLiveRange::IsFixed(LiveRange::TopLevel(range));
                // Don't perform costly intersections if they are guaranteed to not update
                // block_pos or use_pos.
                // TODO(mtrofin): extend to aliased ranges, too.
                if kFPAliasing != aliasing_kind::kCombine
                    || !RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
                {
                    if (*__Cr_array_b7f31::<LifetimePosition, 32>::op_index(&raw mut block_pos, cur_reg as usize))
                        .op_le(LiveRange::NextStart(range))
                    {
                        break;
                    }
                    if !is_fixed
                        && (*__Cr_array_b7f31::<LifetimePosition, 32>::op_index(&raw mut use_pos, cur_reg as usize))
                            .op_le(LiveRange::NextStart(range))
                    {
                        continue;
                    }
                }
                let next_intersection = LiveRange::FirstIntersection(range, current);
                if !next_intersection.IsValid() {
                    continue;
                }
                if kFPAliasing != aliasing_kind::kCombine
                    || !RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
                {
                    if is_fixed {
                        *__Cr_array_b7f31::<LifetimePosition, 32>::op_index(&raw mut block_pos, cur_reg as usize) =
                            *min_LifetimePosition(
                                __Cr_array_b7f31::<LifetimePosition, 32>::op_index(
                                    &raw mut block_pos,
                                    cur_reg as usize,
                                ),
                                &raw const next_intersection,
                            );
                        *__Cr_array_b7f31::<LifetimePosition, 32>::op_index(&raw mut use_pos, cur_reg as usize) =
                            *min_LifetimePosition(
                                __Cr_array_b7f31::<LifetimePosition, 32>::op_index(
                                    &raw mut block_pos,
                                    cur_reg as usize,
                                ),
                                __Cr_array_b7f31::<LifetimePosition, 32>::op_index(&raw mut use_pos, cur_reg as usize),
                            );
                    } else {
                        *__Cr_array_b7f31::<LifetimePosition, 32>::op_index(&raw mut use_pos, cur_reg as usize) =
                            *min_LifetimePosition(
                                __Cr_array_b7f31::<LifetimePosition, 32>::op_index(&raw mut use_pos, cur_reg as usize),
                                &raw const next_intersection,
                            );
                    }
                } else {
                    let mut alias_base_index: i32 = -1;
                    let mut aliases = RegisterConfiguration::GetAliases(
                        RegisterAllocationData::config(RegisterAllocator::data(this as *const RegisterAllocator)),
                        LiveRange::representation(range),
                        cur_reg,
                        rep,
                        &raw mut alias_base_index,
                    );
                    while {
                        let v_16 = aliases;
                        aliases = v_16.wrapping_sub(1);
                        v_16
                    } != 0
                    {
                        let aliased_reg = alias_base_index.wrapping_add(aliases);
                        if is_fixed {
                            *__Cr_array_b7f31::<LifetimePosition, 32>::op_index(
                                &raw mut block_pos,
                                aliased_reg as usize,
                            ) = *min_LifetimePosition(
                                __Cr_array_b7f31::<LifetimePosition, 32>::op_index(
                                    &raw mut block_pos,
                                    aliased_reg as usize,
                                ),
                                &raw const next_intersection,
                            );
                            *__Cr_array_b7f31::<LifetimePosition, 32>::op_index(
                                &raw mut use_pos,
                                aliased_reg as usize,
                            ) = *min_LifetimePosition(
                                __Cr_array_b7f31::<LifetimePosition, 32>::op_index(
                                    &raw mut block_pos,
                                    aliased_reg as usize,
                                ),
                                __Cr_array_b7f31::<LifetimePosition, 32>::op_index(
                                    &raw mut use_pos,
                                    aliased_reg as usize,
                                ),
                            );
                        } else {
                            *__Cr_array_b7f31::<LifetimePosition, 32>::op_index(
                                &raw mut use_pos,
                                aliased_reg as usize,
                            ) = *min_LifetimePosition(
                                __Cr_array_b7f31::<LifetimePosition, 32>::op_index(
                                    &raw mut use_pos,
                                    aliased_reg as usize,
                                ),
                                &raw const next_intersection,
                            );
                        }
                    }
                }
            }
            cur_reg += 1;
        }
        // Compute register hint if it exists.
        let mut hint_reg = kUnassignedRegister;
        if !(LiveRange::RegisterFromControlFlow(current, &raw mut hint_reg)
            || UsePosition::HintRegister(register_use, &raw mut hint_reg))
        {
            LiveRange::RegisterFromBundle(current, &raw mut hint_reg);
        }
        let reg = Self::PickRegisterThatIsAvailableLongest(
            this,
            current,
            hint_reg,
            base_Vector_d161b::<LifetimePosition>::new_T_64::<32>(&raw mut use_pos),
        );
        if (*__Cr_array_b7f31::<LifetimePosition, 32>::op_index(&raw mut use_pos, reg as usize))
            .op_lt(UsePosition::pos(register_use))
        {
            // If there is a gap position before the next register use, we can
            // spill until there. The gap position will then fit the fill move.
            if LifetimePosition::ExistsGapPositionBetween(LiveRange::Start(current), UsePosition::pos(register_use)) {
                Self::SpillBetween(this, current, LiveRange::Start(current), UsePosition::pos(register_use));
                return;
            }
        }
        // When in a deferred block avoid stealing registers beyond the current
        // deferred region. This is required as we otherwise might spill an inactive
        // range with a start outside of deferred code and that would not be reloaded.
        let mut new_end = LiveRange::End(current);
        let block = InstructionSequence::GetInstructionBlock(
            RegisterAllocator::code(this as *const RegisterAllocator),
            LiveRange::Start(current).ToInstructionIndex(),
        );
        if InstructionBlock::IsDeferred(block) {
            new_end = *min_LifetimePosition(
                &raw const new_end,
                &LifetimePosition::InstructionFromInstructionIndex(Self::LastDeferredInstructionIndex(this, block))
                    .NextFullStart(),
            );
        }
        // We couldn't spill until the next register use. Split before the register
        // is blocked, if applicable.
        if (*__Cr_array_b7f31::<LifetimePosition, 32>::op_index(&raw mut block_pos, reg as usize)).op_lt(new_end) {
            // Register becomes blocked before the current range end. Split before that
            // position.
            new_end = (*__Cr_array_b7f31::<LifetimePosition, 32>::op_index(&raw mut block_pos, reg as usize)).Start();
        }
        // If there is no register available at all, we can only spill this range.
        // Happens for instance on entry to deferred code where registers might
        // become blocked yet we aim to reload ranges.
        if new_end.op_eq(LiveRange::Start(current)) {
            Self::SpillBetween(this, current, new_end, UsePosition::pos(register_use));
            return;
        }
        // Split at the new end if we found one.
        if new_end.op_ne(LiveRange::End(current)) {
            let tail = RegisterAllocator::SplitBetween(
                this as *mut RegisterAllocator,
                current,
                LiveRange::Start(current),
                new_end,
            );
            Self::AddToUnhandled(this, tail);
        }
        // Register reg is not blocked for the whole range.
        if FlagValues::trace_turbo_alloc.to_bool() {
            PrintF(
                c"Assigning blocked reg %s to live range %d:%d\n".as_ptr(),
                rt::va!(
                    RegisterAllocator::RegisterName_MachineRepresentation(
                        this as *const RegisterAllocator,
                        reg,
                        LiveRange::representation(current)
                    ),
                    TopLevelLiveRange::vreg(LiveRange::TopLevel(current)),
                    LiveRange::relative_id(current)
                ),
            );
        }
        Self::SetLiveRangeAssignedRegister(this, current, reg);
        // This register was not free. Thus we need to find and spill
        // parts of active and inactive live regions that use the same register
        // at the same lifetime positions as current.
        Self::SplitAndSpillIntersecting(this, current);
    }

    pub unsafe fn SplitAndSpillIntersecting(this: *mut Self, current: *mut LiveRange) {
        let reg = LiveRange::assigned_register(current);
        let split_pos = LiveRange::Start(current);
        let mut it = ZoneVector::<*mut LiveRange>::begin(Self::active_live_ranges(this));
        while it != ZoneVector::<*mut LiveRange>::end(Self::active_live_ranges(this)) {
            let range = *it;
            if kFPAliasing != aliasing_kind::kCombine
                || !RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
            {
                if LiveRange::assigned_register(range) != reg {
                    it = it.add(1);
                    continue;
                }
            } else if !RegisterConfiguration::AreAliases(
                RegisterAllocationData::config(RegisterAllocator::data(this as *const RegisterAllocator)),
                LiveRange::representation(current),
                reg,
                LiveRange::representation(range),
                LiveRange::assigned_register(range),
            ) {
                it = it.add(1);
                continue;
            }
            let next_pos = LiveRange::NextRegisterPosition(range, LiveRange::Start(current));
            let mut begin_spill: *mut LiveRange = std::ptr::null_mut::<LiveRange>();
            let spill_pos = RegisterAllocator::FindOptimalSpillingPos(
                this as *mut RegisterAllocator,
                range,
                split_pos,
                &raw mut begin_spill,
            );
            Self::MaybeSpillPreviousRanges(this, begin_spill, spill_pos, range);
            if next_pos.is_null() {
                Self::SpillAfter(this, range, spill_pos);
            } else {
                // When spilling between spill_pos and next_pos ensure that the range
                // remains spilled at least until the start of the current live range.
                // This guarantees that we will not introduce new unhandled ranges that
                // start before the current range as this violates allocation invariants
                // and will lead to an inconsistent state of active and inactive
                // live-ranges: ranges are allocated in order of their start positions,
                // ranges are retired from active/inactive when the start of the
                // current live-range is larger than their end.
                Self::SpillBetweenUntil(this, range, spill_pos, LiveRange::Start(current), UsePosition::pos(next_pos));
            }
            it = Self::ActiveToHandled(this, it);
        }
        let mut cur_reg: i32 = 0;
        while cur_reg < RegisterAllocator::num_registers(this as *const RegisterAllocator) {
            'next: {
                if kFPAliasing != aliasing_kind::kCombine
                    || !RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
                {
                    if cur_reg != reg {
                        break 'next;
                    }
                }
                let mut it = ZoneVector::<*mut LiveRange>::begin(Self::inactive_live_ranges(this, cur_reg));
                while it != ZoneVector::<*mut LiveRange>::end(Self::inactive_live_ranges(this, cur_reg)) {
                    let range = *it;
                    if kFPAliasing == aliasing_kind::kCombine
                        && RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
                        && !RegisterConfiguration::AreAliases(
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
                    if TopLevelLiveRange::IsFixed(LiveRange::TopLevel(range)) {
                        it = it.add(1);
                        continue;
                    }
                    let mut next_intersection = LiveRange::FirstIntersection(range, current);
                    if next_intersection.IsValid() {
                        let next_pos = LiveRange::NextRegisterPosition(range, LiveRange::Start(current));
                        if next_pos.is_null() {
                            Self::SpillAfter(this, range, split_pos);
                        } else {
                            next_intersection =
                                *min_LifetimePosition(&raw const next_intersection, &UsePosition::pos(next_pos));
                            Self::SpillBetween(this, range, split_pos, next_intersection);
                        }
                        it = Self::InactiveToHandled(this, it);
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
    pub unsafe fn TryReuseSpillForPhi(this: *mut Self, range: *mut TopLevelLiveRange) -> bool {
        if !TopLevelLiveRange::is_phi(range) {
            return false;
        }
        // Check how many operands belong to the same bundle as the output.
        let out_bundle = TopLevelLiveRange::get_bundle(range);
        let phi_map_value = RegisterAllocationData::GetPhiMapValueFor_TopLevelLiveRange_ptr(
            RegisterAllocator::data(this as *const RegisterAllocator),
            range,
        );
        let phi = RegisterAllocationData_PhiMapValue::phi(phi_map_value);
        let block = RegisterAllocationData_PhiMapValue::block(phi_map_value);
        // Count the number of spilled operands.
        let mut spilled_count: usize = 0;
        let mut i: usize = 0;
        while i < ZoneVector::<i32>::size(PhiInstruction::operands(phi)) {
            'next: {
                let op = *ZoneVector::<i32>::op_index_const(PhiInstruction::operands(phi), i);
                let op_range = RegisterAllocationData::GetLiveRangeFor(
                    RegisterAllocator::data(this as *const RegisterAllocator),
                    op,
                );
                if !TopLevelLiveRange::HasSpillRange(op_range) || TopLevelLiveRange::get_bundle(op_range) != out_bundle
                {
                    break 'next;
                }
                let pred = InstructionSequence::InstructionBlockAt(
                    RegisterAllocator::code(this as *const RegisterAllocator),
                    *ZoneVector::<RpoNumber>::op_index_const(InstructionBlock::predecessors_const(block), i),
                ) as *const InstructionBlock;
                let pred_end =
                    LifetimePosition::InstructionFromInstructionIndex(InstructionBlock::last_instruction_index(pred));
                let op_range_child = TopLevelLiveRange::GetChildCovers(op_range, pred_end);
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
        let mut next_pos = LiveRange::Start(range as *const LiveRange);
        if next_pos.IsGapPosition() {
            next_pos = next_pos.NextStart();
        }
        let pos = LiveRange::NextUsePositionRegisterIsBeneficial(range as *const LiveRange, next_pos);
        if pos.is_null() {
            RegisterAllocator::Spill(this as *mut RegisterAllocator, range as *mut LiveRange);
            return true;
        } else if UsePosition::pos(pos).op_gt(LiveRange::Start(range as *const LiveRange).NextStart()) {
            Self::SpillBetween(
                this,
                range as *mut LiveRange,
                LiveRange::Start(range as *const LiveRange),
                UsePosition::pos(pos),
            );
            return true;
        }
        false
    }

    /// Spill the given life range after position pos.
    pub unsafe fn SpillAfter(this: *mut Self, range: *mut LiveRange, pos: LifetimePosition) {
        let second_part = RegisterAllocator::SplitRangeAt(this as *mut RegisterAllocator, range, pos);
        RegisterAllocator::Spill(this as *mut RegisterAllocator, second_part);
    }

    /// Spill the given life range after position [start] and up to position [end].
    pub unsafe fn SpillBetween(this: *mut Self, range: *mut LiveRange, start: LifetimePosition, end: LifetimePosition) {
        Self::SpillBetweenUntil(this, range, start, start, end);
    }

    /// Spill the given life range after position [start] and up to position [end].
    /// Range is guaranteed to be spilled at least until position [until].
    pub unsafe fn SpillBetweenUntil(
        this: *mut Self,
        range: *mut LiveRange,
        start: LifetimePosition,
        until: LifetimePosition,
        end: LifetimePosition,
    ) {
        rt::check!(start.op_lt(end), V8_Fatal, c"start < end");
        let second_part = RegisterAllocator::SplitRangeAt(this as *mut RegisterAllocator, range, start);
        if LiveRange::Start(second_part).op_lt(end) {
            // The split result intersects with [start, end[.
            // Split it at position between ]start+1, end[, spill the middle part
            // and put the rest to unhandled.

            // Make sure that the third part always starts after the start of the
            // second part, as that likely is the current position of the register
            // allocator and we cannot add ranges to unhandled that start before
            // the current position.
            let split_start = *max_LifetimePosition(&LiveRange::Start(second_part).End(), &raw const until);
            // If end is an actual use (which it typically is) we have to split
            // so that there is a gap before so that we have space for moving the
            // value into its position.
            // However, if we have no choice, split right where asked.
            let mut third_part_end = *max_LifetimePosition(&raw const split_start, &end.PrevStart().End());
            // Instead of spliting right after or even before the block boundary,
            // split on the boumndary to avoid extra moves.
            if RegisterAllocationData::IsBlockBoundary(
                RegisterAllocator::data(this as *const RegisterAllocator),
                end.Start(),
            ) {
                third_part_end = *max_LifetimePosition(&raw const split_start, &end.Start());
            }
            let third_part = RegisterAllocator::SplitBetween(
                this as *mut RegisterAllocator,
                second_part,
                split_start,
                third_part_end,
            );
            if InstructionBlock::IsDeferred(GetInstructionBlock(
                RegisterAllocationData::code(RegisterAllocator::data(this as *const RegisterAllocator)),
                LiveRange::Start(second_part),
            )) {
                // Try to use the same register as before.
                if FlagValues::trace_turbo_alloc.to_bool() {
                    PrintF(
                        c"Setting control flow hint for %d:%d to %s\n".as_ptr(),
                        rt::va!(
                            TopLevelLiveRange::vreg(LiveRange::TopLevel(third_part)),
                            LiveRange::relative_id(third_part),
                            RegisterAllocator::RegisterName_MachineRepresentation(
                                this as *const RegisterAllocator,
                                LiveRange::controlflow_hint(range),
                                LiveRange::representation(range)
                            )
                        ),
                    );
                }
                LiveRange::set_controlflow_hint(third_part, LiveRange::controlflow_hint(range));
            }
            Self::AddToUnhandled(this, third_part);
            // This can happen, even if we checked for start < end above, as we fiddle
            // with the end location. However, we are guaranteed to be after or at
            // until, so this is fine.
            if third_part != second_part {
                RegisterAllocator::Spill(this as *mut RegisterAllocator, second_part);
            }
        } else {
            // The split result does not intersect with [start, end[.
            // Nothing to spill. Just put it to unhandled as whole.
            Self::AddToUnhandled(this, second_part);
        }
    }
}

impl OperandAssigner {
    pub unsafe fn ctor(this: *mut Self, data: *mut RegisterAllocationData) { (*this).data_ = data; }

    /// Phase 5: assign spill slots.
    pub unsafe fn AssignSpillSlots(this: *mut Self) {
        let mut spill_ranges =
            ZoneVector::<*mut SpillRange>::new(RegisterAllocationData::allocation_zone(Self::data(this)));
        let range_1 = RegisterAllocationData::live_ranges(Self::data(this));
        for at_1 in rt::each(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range_1),
            ZoneVector::<*mut TopLevelLiveRange>::end(range_1),
        ) {
            let range = *at_1 as *const TopLevelLiveRange;
            if TopLevelLiveRange::HasSpillRange(range) {
                ZoneVector::<*mut SpillRange>::internal_push_back_T_ed28d(
                    &raw mut spill_ranges,
                    &mut TopLevelLiveRange::GetSpillRange(range),
                );
            }
        }
        // At this point, the `SpillRange`s for all `TopLevelLiveRange`s should be
        // unique, since none have been merged yet.
        // Merge all `SpillRange`s that belong to the same `LiveRangeBundle`.
        let range_2 = RegisterAllocationData::live_ranges(Self::data(this));
        for at_2 in rt::each(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range_2),
            ZoneVector::<*mut TopLevelLiveRange>::end(range_2),
        ) {
            let range = *at_2 as *const TopLevelLiveRange;
            TickCounter::TickAndMaybeEnterSafepoint(RegisterAllocationData::tick_counter(Self::data(this)));
            if !TopLevelLiveRange::get_bundle(range).is_null() {
                LiveRangeBundle::MergeSpillRangesAndClear(TopLevelLiveRange::get_bundle(range));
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
        let mut end_nonempty = remove_if_SpillRange_ptr_ptr_Lambda(
            ZoneVector::<*mut SpillRange>::begin(&raw mut spill_ranges),
            ZoneVector::<*mut SpillRange>::end(&raw mut spill_ranges),
            OperandAssigner_AssignSpillSlots_Lambda { _empty: 0 },
        );
        let mut range_it = ZoneVector::<*mut SpillRange>::begin(&raw mut spill_ranges);
        while range_it < end_nonempty {
            TickCounter::TickAndMaybeEnterSafepoint(RegisterAllocationData::tick_counter(Self::data(this)));
            let range = *range_it;
            let kMaxRetries: usize = 1000;
            let mut retries = kMaxRetries;
            let mut stride: usize = 1;
            let mut other_it = range_it.add(1);
            while other_it < end_nonempty {
                let other = *other_it;
                if SpillRange::TryMerge(range, other) {
                    end_nonempty = end_nonempty.sub(1);
                    __Cr_iter_swap_T_T_23_5e72f::<*mut SpillRange>(other_it, end_nonempty);
                } else {
                    retries = retries.wrapping_sub(1);
                    if retries == 0 {
                        retries = kMaxRetries;
                        stride = stride.wrapping_mul(2);
                    }
                }
                other_it = other_it.add(stride);
            }
            range_it = range_it.add(1);
        }
        ZoneVector::<*mut SpillRange>::erase_T(
            &raw mut spill_ranges,
            end_nonempty,
            ZoneVector::<*mut SpillRange>::end(&raw mut spill_ranges),
        );
        // Allocate slots for the merged spill ranges.
        for range in rt::values(
            ZoneVector::<*mut SpillRange>::begin(&raw mut spill_ranges),
            ZoneVector::<*mut SpillRange>::end(&raw mut spill_ranges),
        ) {
            TickCounter::TickAndMaybeEnterSafepoint(RegisterAllocationData::tick_counter(Self::data(this)));
            if !SpillRange::HasSlot(range) {
                // Allocate a new operand referring to the spill slot, aligned to the
                // operand size.
                let width = SpillRange::byte_width(range);
                let index =
                    Frame::AllocateSpillSlot(RegisterAllocationData::frame(Self::data(this)), width, width, false);
                SpillRange::set_assigned_slot(range, index);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandAssigner_AssignSpillSlots_Lambda {
    pub _empty: u8,
}

impl OperandAssigner_AssignSpillSlots_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, range: *const SpillRange) -> bool { SpillRange::IsEmpty(range) }
}

impl OperandAssigner {
    /// Phase 6: commit assignment.
    pub unsafe fn CommitAssignment(this: *mut Self) {
        let live_ranges_size =
            ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges(Self::data(this)));
        let range_1 = RegisterAllocationData::live_ranges(Self::data(this));
        for top_range in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range_1),
            ZoneVector::<*mut TopLevelLiveRange>::end(range_1),
        ) {
            TickCounter::TickAndMaybeEnterSafepoint(RegisterAllocationData::tick_counter(Self::data(this)));
            // TODO(neis): crbug.com/831822
            let _cmp = CmpEQImpl_usize_usize(
                live_ranges_size,
                ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges(Self::data(this))),
            );
            rt::check!(_cmp, V8_Fatal, c"live_ranges_size == data()->live_ranges().size()");
            if LiveRange::IsEmpty(top_range as *const LiveRange) {
                continue;
            }
            let mut spill_operand = InstructionOperand::new();
            if TopLevelLiveRange::HasSpillOperand(top_range) {
                let it = map_d304::find(
                    RegisterAllocationData::slot_for_const_range(Self::data(this)) as *mut map_d304,
                    &raw const top_range,
                );
                if __Cr_op_ne_T_T_c0603::<*mut TopLevelLiveRange, *mut AllocatedOperand, __tree_node_8293>(
                    it,
                    map_d304::end(RegisterAllocationData::slot_for_const_range(Self::data(this)) as *mut map_d304),
                ) {
                    spill_operand =
                        (*(*__map_iterator::<__tree_iterator_bdb7>::__Cr_op_arrow_const_f7497(&raw const it)).second)
                            .base
                            .base;
                } else {
                    spill_operand = *TopLevelLiveRange::GetSpillOperand(top_range);
                }
            } else if TopLevelLiveRange::HasSpillRange(top_range) {
                spill_operand = TopLevelLiveRange::GetSpillRangeOperand(top_range).base.base;
            }
            if TopLevelLiveRange::is_phi(top_range) {
                RegisterAllocationData_PhiMapValue::CommitAssignment(
                    RegisterAllocationData::GetPhiMapValueFor_TopLevelLiveRange_ptr(Self::data(this), top_range),
                    &LiveRange::GetAssignedOperand(top_range as *const LiveRange),
                );
            }
            let mut range = top_range as *mut LiveRange;
            while !range.is_null() {
                let assigned = LiveRange::GetAssignedOperand(range);
                LiveRange::ConvertUsesToOperand(range, &raw const assigned, &raw const spill_operand);
                range = LiveRange::next(range);
            }
        }
    }
}

impl ReferenceMapPopulator {
    pub unsafe fn ctor(this: *mut Self, data: *mut RegisterAllocationData) { (*this).data_ = data; }

    pub unsafe fn SafePointsAreInOrder(this: *const Self) -> bool {
        let mut safe_point: i32 = 0;
        let range_1 = InstructionSequence::reference_maps(RegisterAllocationData::code(Self::data(this)));
        for map in rt::values(
            ZoneVector::<*mut ReferenceMap>::begin_const(range_1),
            ZoneVector::<*mut ReferenceMap>::end_const(range_1),
        ) {
            if safe_point > ReferenceMap::instruction_position(map) {
                return false;
            }
            safe_point = ReferenceMap::instruction_position(map);
        }
        true
    }

    /// Phase 9: compute values for pointer maps.
    pub unsafe fn PopulateReferenceMaps(this: *mut Self) {
        // Map all delayed references.
        let range_1 = RegisterAllocationData::delayed_references(Self::data(this));
        for delayed_reference in rt::each(
            ZoneVector::<RegisterAllocationData_DelayedReference>::begin(range_1),
            ZoneVector::<RegisterAllocationData_DelayedReference>::end(range_1),
        ) {
            ReferenceMap::RecordReference(
                (*delayed_reference).map,
                &AllocatedOperand::cast_InstructionOperand_ref((*delayed_reference).operand),
            );
        }
        // Iterate over all safe point positions and record a pointer
        // for all spilled live ranges at this point.
        let mut last_range_start: i32 = 0;
        let reference_maps = InstructionSequence::reference_maps(RegisterAllocationData::code(Self::data(this)));
        let mut first_it = ZoneVector::<*mut ReferenceMap>::begin_const(reference_maps);
        let live_ranges_size =
            ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges(Self::data(this)));
        // Select subset of `TopLevelLiveRange`s to process, sort them by their start.
        let mut candidate_ranges =
            ZoneVector::<*mut TopLevelLiveRange>::new(RegisterAllocationData::allocation_zone(Self::data(this)));
        ZoneVector::<*mut TopLevelLiveRange>::internal_reserve_usize_5e1d3(
            &raw mut candidate_ranges,
            ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges(Self::data(this))),
        );
        let range_2 = RegisterAllocationData::live_ranges(Self::data(this));
        for range in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range_2),
            ZoneVector::<*mut TopLevelLiveRange>::end(range_2),
        ) {
            // TODO(neis): crbug.com/831822
            let _cmp = CmpEQImpl_usize_usize(
                live_ranges_size,
                ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges(Self::data(this))),
            );
            rt::check!(_cmp, V8_Fatal, c"live_ranges_size == data()->live_ranges().size()");
            // Skip non-reference values.
            if !InstructionSequence::IsReference(
                RegisterAllocationData::code(Self::data(this)),
                TopLevelLiveRange::vreg(range),
            ) {
                continue;
            }
            // Skip empty live ranges.
            if LiveRange::IsEmpty(range as *const LiveRange) {
                continue;
            }
            if TopLevelLiveRange::has_preassigned_slot(range) {
                continue;
            }
            ZoneVector::<*mut TopLevelLiveRange>::internal_push_back_T_8c5cf(
                &raw mut candidate_ranges,
                &raw const range,
            );
        }
        sort_e272(
            ZoneVector::<*mut TopLevelLiveRange>::begin(&raw mut candidate_ranges),
            ZoneVector::<*mut TopLevelLiveRange>::end(&raw mut candidate_ranges),
            rt::zeroed!(LiveRangeOrdering),
        );
        for range in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(&raw mut candidate_ranges),
            ZoneVector::<*mut TopLevelLiveRange>::end(&raw mut candidate_ranges),
        ) {
            // Find the extent of the range and its children.
            let start = LiveRange::Start(range as *const LiveRange).ToInstructionIndex();
            let end = LiveRange::End(*ZoneVector::<*mut LiveRange>::back_const(TopLevelLiveRange::Children(range)))
                .ToInstructionIndex();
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
            if TopLevelLiveRange::HasSpillOperand(range) && !(*TopLevelLiveRange::GetSpillOperand(range)).IsConstant() {
                spill_operand = *TopLevelLiveRange::GetSpillOperand(range);
            } else if TopLevelLiveRange::HasSpillRange(range) {
                spill_operand = TopLevelLiveRange::GetSpillRangeOperand(range).base.base;
            }
            if !spill_operand.IsInvalid() {}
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
                    let safe_point_pos = LifetimePosition::InstructionFromInstructionIndex(safe_point);
                    // Search for the child range (cur) that covers safe_point_pos. If we
                    // don't find it before the children pass safe_point_pos, keep cur at
                    // the last child, because the next safe_point_pos may be covered by cur.
                    // This may happen if cur has more than one interval, and the current
                    // safe_point_pos is in between intervals.
                    // For that reason, cur may be at most the last child.
                    // Use binary search for the first iteration, then linear search after.
                    let mut found = false;
                    if cur.is_null() {
                        cur = TopLevelLiveRange::GetChildCovers(range, safe_point_pos);
                        found = !cur.is_null();
                    } else {
                        while !found {
                            if LiveRange::Covers(cur, safe_point_pos) {
                                found = true;
                            } else {
                                let next = LiveRange::next(cur);
                                if next.is_null() || LiveRange::Start(next).op_gt(safe_point_pos) {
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
                    if !spill_operand.IsInvalid() && safe_point >= spill_index {
                        if FlagValues::trace_turbo_alloc.to_bool() {
                            PrintF(
                                c"Pointer for range %d (spilled at %d) at safe point %d\n".as_ptr(),
                                rt::va!(TopLevelLiveRange::vreg(range), spill_index, safe_point),
                            );
                        }
                        ReferenceMap::RecordReference(
                            map,
                            &AllocatedOperand::cast_InstructionOperand_ref(&raw const spill_operand),
                        );
                    }
                    if !LiveRange::spilled(cur) {
                        if FlagValues::trace_turbo_alloc.to_bool() {
                            PrintF(
                                c"Pointer in register for range %d:%d (start at %d) at safe point %d\n".as_ptr(),
                                rt::va!(
                                    TopLevelLiveRange::vreg(range),
                                    LiveRange::relative_id(cur),
                                    LiveRange::Start(cur).value(),
                                    safe_point
                                ),
                            );
                        }
                        let operand = LiveRange::GetAssignedOperand(cur);
                        ReferenceMap::RecordReference(
                            map,
                            &AllocatedOperand::cast_InstructionOperand_ref(&raw const operand),
                        );
                    }
                }
                it = it.add(1);
            }
        }
    }
}

impl LiveRangeConnector {
    pub unsafe fn ctor(this: *mut Self, data: *mut RegisterAllocationData) { (*this).data_ = data; }

    pub unsafe fn CanEagerlyResolveControlFlow(this: *const Self, block: *const InstructionBlock) -> bool {
        if InstructionBlock::PredecessorCount(block) != 1 {
            return false;
        }
        (*ZoneVector::<RpoNumber>::op_index_const(InstructionBlock::predecessors_const(block), 0))
            .IsNext(InstructionBlock::rpo_number(block))
    }

    /// Phase 8: insert moves to connect ranges across basic blocks, when the
    /// control flow between them cannot be trivially resolved, such as joining
    /// branches. Also determines whether to spill at the definition or later, and
    /// adds spill moves to the gaps in the schedule.
    pub unsafe fn ResolveControlFlow(this: *mut Self, local_zone: *mut Zone) {
        let live_in_sets = RegisterAllocationData::live_in_sets(Self::data(this));
        let range_1 = InstructionSequence::instruction_blocks(Self::code(this));
        for at_1 in rt::each(
            ZoneVector::<*mut InstructionBlock>::begin_const(range_1),
            ZoneVector::<*mut InstructionBlock>::end_const(range_1),
        ) {
            let block = *at_1 as *const InstructionBlock;
            if Self::CanEagerlyResolveControlFlow(this, block) {
                continue;
            }
            let live = *ZoneVector::<*mut SparseBitVector>::op_index(
                live_in_sets,
                InstructionBlock::rpo_number(block).ToInt() as usize,
            );
            let mut begin_2 = SparseBitVector::begin(live);
            let end_2 = SparseBitVector::end(live);
            while begin_2.op_ne(end_2) {
                'next: {
                    let vreg = begin_2.op_deref();
                    TickCounter::TickAndMaybeEnterSafepoint(RegisterAllocationData::tick_counter(Self::data(this)));
                    let live_range = *ZoneVector::<*mut TopLevelLiveRange>::op_index(
                        RegisterAllocationData::live_ranges(Self::data(this)),
                        vreg as usize,
                    );
                    let cur_start =
                        LifetimePosition::GapFromInstructionIndex(InstructionBlock::first_instruction_index(block));
                    let cur_range = TopLevelLiveRange::GetChildCovers(live_range, cur_start);
                    if LiveRange::spilled(cur_range) {
                        break 'next;
                    }
                    let range_3 = InstructionBlock::predecessors_const(block);
                    for pred in rt::each(
                        ZoneVector::<RpoNumber>::begin_const(range_3),
                        ZoneVector::<RpoNumber>::end_const(range_3),
                    ) {
                        // Find ranges that may need to be connected.
                        let pred_block =
                            InstructionSequence::InstructionBlockAt(Self::code(this), *pred) as *const InstructionBlock;
                        let pred_end = LifetimePosition::InstructionFromInstructionIndex(
                            InstructionBlock::last_instruction_index(pred_block),
                        );
                        // We don't need to perform the O(log n) search if we already know it
                        // will be the same range.
                        if LiveRange::CanCover(cur_range, pred_end) {
                            continue;
                        }
                        let pred_range = TopLevelLiveRange::GetChildCovers(live_range, pred_end);
                        // This search should always succeed because the `vreg` associated to
                        // this `live_range` must be live out in all predecessor blocks.
                        // Since the `cur_range` did not cover `pred_end` earlier, the found
                        // `pred_range` must be different.
                        let pred_op = LiveRange::GetAssignedOperand(pred_range);
                        let cur_op = LiveRange::GetAssignedOperand(cur_range);
                        if InstructionOperand::Equals(&raw const pred_op, &raw const cur_op) {
                            continue;
                        }
                        if !InstructionOperand::IsAnyRegister(&raw const pred_op)
                            && InstructionOperand::IsAnyRegister(&raw const cur_op)
                        {
                            // We're doing a reload.
                            // We don't need to, if:
                            // 1) there's no register use in this block, and
                            // 2) the range ends before the block does, and
                            // 3) we don't have a successor, or the successor is spilled.
                            let block_start =
                                LifetimePosition::GapFromInstructionIndex(InstructionBlock::code_start(block));
                            let block_end =
                                LifetimePosition::GapFromInstructionIndex(InstructionBlock::code_end(block));
                            // Note that this is not the successor if we have control flow!
                            // However, in the following condition, we only refer to it if it
                            // begins in the current block, in which case we can safely declare it
                            // to be the successor.
                            let successor = LiveRange::next(cur_range) as *const LiveRange;
                            if LiveRange::End(cur_range).op_lt(block_end)
                                && (successor.is_null() || LiveRange::spilled(successor))
                            {
                                // verify point 1: no register use. We can go to the end of the
                                // range, since it's all within the block.

                                let mut uses_reg = false;
                                let mut use_pos_it = LiveRange::NextUsePosition(cur_range, block_start);
                                while use_pos_it != LiveRange::positions(cur_range).end() as *const *mut UsePosition {
                                    if InstructionOperand::IsAnyRegister(UsePosition::operand(*use_pos_it)) {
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
                        Self::ResolveControlFlow_InstructionBlock_ptr(
                            this,
                            block,
                            &raw const cur_op,
                            pred_block,
                            &raw const pred_op,
                        );
                    }
                }
                SparseBitVector_Iterator_::op_inc(&raw mut begin_2);
            }
        }
        let live_ranges_size =
            ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges(Self::data(this)));
        rt::local!(spill_placer, SpillPlacer);
        SpillPlacer::ctor(spill_placer, Self::data(this), local_zone);
        let _spill_placer = rt::guard(spill_placer);
        let range_4 = RegisterAllocationData::live_ranges(Self::data(this));
        for top in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range_4),
            ZoneVector::<*mut TopLevelLiveRange>::end(range_4),
        ) {
            // TODO(neis): crbug.com/831822
            let _cmp = CmpEQImpl_usize_usize(
                live_ranges_size,
                ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges(Self::data(this))),
            );
            rt::check!(_cmp, V8_Fatal, c"live_ranges_size == data()->live_ranges().size()");
            if LiveRange::IsEmpty(top as *const LiveRange) {
                continue;
            }
            if TopLevelLiveRange::HasSpillRange(top) {
                SpillPlacer::Add(spill_placer, top);
            }
        }
    }

    pub unsafe fn ResolveControlFlow_InstructionBlock_ptr(
        this: *mut Self,
        block: *const InstructionBlock,
        cur_op: *const InstructionOperand,
        pred: *const InstructionBlock,
        pred_op: *const InstructionOperand,
    ) {
        let gap_index: i32;
        let position: Instruction_GapPosition;
        if InstructionBlock::PredecessorCount(block) == 1 {
            gap_index = InstructionBlock::first_instruction_index(block);
            position = Instruction::START;
        } else {
            let last =
                InstructionSequence::InstructionAt(Self::code(this), InstructionBlock::last_instruction_index(pred));
            // The connecting move might invalidate uses of the destination operand in
            // the deoptimization call. See crbug.com/v8/12218. Omitting the move is
            // safe since the deopt call exits the current code.
            if Instruction::IsDeoptimizeCall(last) {
                return;
            }
            // In every other case the last instruction should not participate in
            // register allocation, or it could interfere with the connecting move.
            gap_index = InstructionBlock::last_instruction_index(pred);
            position = Instruction::END;
        }
        RegisterAllocationData::AddGapMove(Self::data(this), gap_index, position, pred_op, cur_op);
    }

    /// Phase 7: reconnect split ranges with moves, when the control flow
    /// between the ranges is trivial (no branches).
    pub unsafe fn ConnectRanges(this: *mut Self, local_zone: *mut Zone) {
        rt::local!(delayed_insertion_map, DelayedInsertionMap);
        DelayedInsertionMap::ctor(delayed_insertion_map, local_zone);
        let _delayed_insertion_map = rt::guard(delayed_insertion_map);
        let live_ranges_size =
            ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges(Self::data(this)));
        let range_1 = RegisterAllocationData::live_ranges(Self::data(this));
        for top_range in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range_1),
            ZoneVector::<*mut TopLevelLiveRange>::end(range_1),
        ) {
            // TODO(neis): crbug.com/831822
            let _cmp = CmpEQImpl_usize_usize(
                live_ranges_size,
                ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges(Self::data(this))),
            );
            rt::check!(_cmp, V8_Fatal, c"live_ranges_size == data()->live_ranges().size()");
            let mut first_range = top_range as *mut LiveRange;
            let mut second_range = LiveRange::next(first_range);
            while !second_range.is_null() {
                'next: {
                    let pos = LiveRange::Start(second_range);
                    // Add gap move if the two live ranges touch and there is no block
                    // boundary.
                    if LiveRange::spilled(second_range) {
                        break 'next;
                    }
                    if LiveRange::End(first_range).op_ne(pos) {
                        break 'next;
                    }
                    if RegisterAllocationData::IsBlockBoundary(Self::data(this), pos)
                        && !Self::CanEagerlyResolveControlFlow(this, GetInstructionBlock(Self::code(this), pos))
                    {
                        break 'next;
                    }
                    let prev_operand = LiveRange::GetAssignedOperand(first_range);
                    let cur_operand = LiveRange::GetAssignedOperand(second_range);
                    if InstructionOperand::Equals(&raw const prev_operand, &raw const cur_operand) {
                        break 'next;
                    }
                    let mut delay_insertion = false;
                    let mut gap_index = pos.ToInstructionIndex();
                    let gap_pos: Instruction_GapPosition = if pos.IsGapPosition() {
                        if pos.IsStart() { Instruction::START } else { Instruction::END }
                    } else {
                        if pos.IsStart() {
                            delay_insertion = true;
                        } else {
                            gap_index = gap_index.wrapping_add(1);
                        }
                        if delay_insertion { Instruction::END } else { Instruction::START }
                    };
                    let move_ = Instruction::GetOrCreateParallelMove(
                        InstructionSequence::InstructionAt(Self::code(this), gap_index),
                        gap_pos,
                        Self::code_zone(this),
                    );
                    if !delay_insertion {
                        ParallelMove::AddMove(move_, &raw const prev_operand, &raw const cur_operand);
                    } else {
                        map_310c::insert_3d9f(
                            delayed_insertion_map as *mut map_310c,
                            &mut __Cr_make_pair_T_T_525_9be21::<
                                pair<*mut ParallelMove, InstructionOperand>,
                                InstructionOperand,
                            >(
                                __Cr_make_pair_T_T_525_9be21::<*mut ParallelMove, InstructionOperand>(
                                    move_,
                                    prev_operand,
                                ),
                                cur_operand,
                            ),
                        );
                    }
                }
                first_range = second_range;
                second_range = LiveRange::next(second_range);
            }
        }
        if map_310c::empty(delayed_insertion_map as *const map_310c) {
            return;
        }
        // Insert all the moves which should occur after the stored move.
        let mut to_insert = ZoneVector::<*mut MoveOperands>::new(local_zone);
        let mut to_eliminate = ZoneVector::<*mut MoveOperands>::new(local_zone);
        ZoneVector::<*mut MoveOperands>::internal_reserve_usize_5e1d3(&raw mut to_insert, 4);
        ZoneVector::<*mut MoveOperands>::internal_reserve_usize_5e1d3(&raw mut to_eliminate, 4);
        let mut moves = (*__map_iterator::<__tree_iterator_a2d3>::__Cr_op_arrow_const_f7497(&map_310c::begin(
            delayed_insertion_map as *mut map_310c,
        )))
        .first
        .first;
        let mut it = map_310c::begin(delayed_insertion_map as *mut map_310c);
        loop {
            let done = __Cr_op_eq_T_T_414b9::<
                pair<*mut ParallelMove, InstructionOperand>,
                InstructionOperand,
                __Cr___tree_node_c55ed<__value_type_5775, pair_fa6c>,
            >(it, map_310c::end(delayed_insertion_map as *mut map_310c));
            if done
                || (*__map_iterator::<__tree_iterator_a2d3>::__Cr_op_arrow_const_f7497(&raw const it)).first.first
                    != moves
            {
                // Commit the MoveOperands for current ParallelMove.
                for move_ in rt::values(
                    ZoneVector::<*mut MoveOperands>::begin(&raw mut to_eliminate),
                    ZoneVector::<*mut MoveOperands>::end(&raw mut to_eliminate),
                ) {
                    MoveOperands::Eliminate(move_);
                }
                for move_ in rt::values(
                    ZoneVector::<*mut MoveOperands>::begin(&raw mut to_insert),
                    ZoneVector::<*mut MoveOperands>::end(&raw mut to_insert),
                ) {
                    ZoneVector::<*mut MoveOperands>::internal_push_back_T_8c5cf(
                        moves as *mut ZoneVector<*mut MoveOperands>,
                        &raw const move_,
                    );
                }
                if done {
                    break;
                }
                // Reset state.
                ZoneVector::<*mut MoveOperands>::internal_clear_b4641(&raw mut to_eliminate);
                ZoneVector::<*mut MoveOperands>::internal_clear_b4641(&raw mut to_insert);
                moves = (*__map_iterator::<__tree_iterator_a2d3>::__Cr_op_arrow_const_f7497(&raw const it)).first.first;
            }
            // Gather all MoveOperands for a single ParallelMove.
            let move_ = Zone::internal_New_T_102_41a51::<MoveOperands>(
                Self::code_zone(this),
                MoveOperands::new(
                    (*__map_iterator::<__tree_iterator_a2d3>::__Cr_op_arrow_const_f7497(&raw const it)).first.second,
                    (*__map_iterator::<__tree_iterator_a2d3>::__Cr_op_arrow_const_f7497(&raw const it)).second,
                ),
            );
            ParallelMove::PrepareInsertAfter(moves, move_, &raw mut to_eliminate);
            ZoneVector::<*mut MoveOperands>::internal_push_back_T_8c5cf(&raw mut to_insert, &raw const move_);
            __map_iterator::<__tree_iterator_a2d3>::op_inc(&raw mut it);
        }
    }
}

pub const kUnassignedRegister: i32 = RegisterConfiguration::kMaxRegisters;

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
    pub value_: i32,
}

impl LifetimePosition {
    /// Return the lifetime position that corresponds to the beginning of
    /// the gap with the given index.
    #[inline]
    pub unsafe fn GapFromInstructionIndex(index: i32) -> Self { Self::new_i32(index.wrapping_mul(Self::kStep)) }

    /// Return the lifetime position that corresponds to the beginning of
    /// the instruction with the given index.
    #[inline]
    pub unsafe fn InstructionFromInstructionIndex(index: i32) -> Self {
        Self::new_i32(index.wrapping_mul(Self::kStep).wrapping_add(Self::kHalfStep))
    }

    #[inline]
    pub unsafe fn ExistsGapPositionBetween(mut pos1: Self, mut pos2: Self) -> bool {
        if pos1.op_gt(pos2) {
            __Cr_swap_T_T_41_4e003::<Self>(&raw mut pos1, &raw mut pos2);
        }
        let next = Self::new_i32(pos1.value_.wrapping_add(1));
        if next.IsGapPosition() {
            return next.op_lt(pos2);
        }
        next.NextFullStart().op_lt(pos2)
    }

    /// Returns a numeric representation of this lifetime position.
    #[inline]
    pub unsafe fn value(self) -> i32 { self.value_ }

    /// Returns the index of the instruction to which this lifetime position
    /// corresponds.
    #[inline]
    pub unsafe fn ToInstructionIndex(self) -> i32 { self.value_ / Self::kStep }

    /// Returns true if this lifetime position corresponds to a START value
    #[inline]
    pub unsafe fn IsStart(self) -> bool { (self.value_ & (Self::kHalfStep - 1)) == 0 }

    /// Returns true if this lifetime position corresponds to a gap START value
    #[inline]
    pub unsafe fn IsFullStart(self) -> bool { (self.value_ & (Self::kStep - 1)) == 0 }

    #[inline]
    pub unsafe fn IsGapPosition(self) -> bool { (self.value_ & 2) == 0 }

    #[inline]
    pub unsafe fn IsInstructionPosition(self) -> bool { !self.IsGapPosition() }

    /// Returns the lifetime position for the current START.
    #[inline]
    pub unsafe fn Start(self) -> Self { Self::new_i32(self.value_ & !(Self::kHalfStep - 1)) }

    /// Returns the lifetime position for the current gap START.
    #[inline]
    pub unsafe fn FullStart(self) -> Self { Self::new_i32(self.value_ & !(Self::kStep - 1)) }

    /// Returns the lifetime position for the current END.
    #[inline]
    pub unsafe fn End(self) -> Self { Self::new_i32(self.Start().value_.wrapping_add(Self::kHalfStep / 2)) }

    /// Returns the lifetime position for the beginning of the next START.
    #[inline]
    pub unsafe fn NextStart(self) -> Self { Self::new_i32(self.Start().value_.wrapping_add(Self::kHalfStep)) }

    /// Returns the lifetime position for the beginning of the next gap START.
    #[inline]
    pub unsafe fn NextFullStart(self) -> Self { Self::new_i32(self.FullStart().value_.wrapping_add(Self::kStep)) }

    /// Returns the lifetime position for the beginning of the previous START.
    #[inline]
    pub unsafe fn PrevStart(self) -> Self { Self::new_i32(self.Start().value_.wrapping_sub(Self::kHalfStep)) }

    /// Constructs the lifetime position which does not correspond to any
    /// instruction.
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: -1 } }

    /// Returns true if this lifetime positions corrensponds to some
    /// instruction.
    #[inline]
    pub unsafe fn IsValid(self) -> bool { self.value_ != -1 }

    #[inline]
    pub unsafe fn op_lt(self, that: Self) -> bool { self.value_ < that.value_ }

    #[inline]
    pub unsafe fn op_le(self, that: Self) -> bool { self.value_ <= that.value_ }

    #[inline]
    pub unsafe fn op_eq(self, that: Self) -> bool { self.value_ == that.value_ }

    #[inline]
    pub unsafe fn op_ne(self, that: Self) -> bool { self.value_ != that.value_ }

    #[inline]
    pub unsafe fn op_gt(self, that: Self) -> bool { self.value_ > that.value_ }

    #[inline]
    pub unsafe fn op_ge(self, that: Self) -> bool { self.value_ >= that.value_ }

    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new() }

    #[inline]
    pub unsafe fn MaxPosition() -> Self {
        // We have to use this kind of getter instead of static member due to
        // crash bug in GDB.
        Self::new_i32(kMaxInt)
    }

    #[inline]
    pub unsafe fn FromInt(value: i32) -> Self { Self::new_i32(value) }

    pub const kHalfStep: i32 = 2;

    pub const kStep: i32 = 2 * Self::kHalfStep;

    #[inline]
    pub unsafe fn new_i32(value: i32) -> Self { Self { value_: value } }
}

#[inline]
pub unsafe fn op_shl(os: *mut ostream, pos: LifetimePosition) -> *mut ostream {
    ostream::op_shl_i32(op_shl_char_traits_i8(os, b'@' as i8), pos.ToInstructionIndex());
    if pos.IsGapPosition() {
        op_shl_char_traits_i8(os, b'g' as i8);
    } else {
        op_shl_char_traits_i8(os, b'i' as i8);
    }
    if pos.IsStart() {
        op_shl_char_traits_i8(os, b's' as i8);
    } else {
        op_shl_char_traits_i8(os, b'e' as i8);
    }
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocationData {
    pub allocation_zone_: *mut Zone,
    pub frame_: *mut Frame,
    pub code_: *mut InstructionSequence,
    pub debug_name_: *const i8,
    pub config_: *const RegisterConfiguration,
    pub phi_map_: internal_ZoneMap_b5bd3<i32, *mut RegisterAllocationData_PhiMapValue>,
    pub live_in_sets_: ZoneVector<*mut SparseBitVector>,
    pub live_out_sets_: ZoneVector<*mut SparseBitVector>,
    pub live_ranges_: ZoneVector<*mut TopLevelLiveRange>,
    pub fixed_live_ranges_: ZoneVector<*mut TopLevelLiveRange>,
    pub fixed_float_live_ranges_: ZoneVector<*mut TopLevelLiveRange>,
    pub fixed_double_live_ranges_: ZoneVector<*mut TopLevelLiveRange>,
    pub fixed_simd128_live_ranges_: ZoneVector<*mut TopLevelLiveRange>,
    pub delayed_references_: ZoneVector<RegisterAllocationData_DelayedReference>,
    pub assigned_registers_: *mut BitVector,
    pub assigned_double_registers_: *mut BitVector,
    pub fixed_register_use_: *mut BitVector,
    pub fixed_fp_register_use_: *mut BitVector,
    pub fixed_simd128_register_use_: *mut BitVector,
    pub preassigned_slot_ranges_: ZoneVector_pair_TopLevelLiveRange_ptr_i32,
    pub spill_state_: ZoneVector<ZoneVector<*mut LiveRange>>,
    pub tick_counter_: *mut TickCounter,
    pub slot_for_const_range_: ZoneMap_33f4,
}

impl RegisterAllocationData {
    pub const kNumberOfFixedRangesPerRegister: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocationData_PhiMapValue {
    pub phi_: *mut PhiInstruction,
    pub block_: *const InstructionBlock,
    pub incoming_operands_: ZoneVector<*mut InstructionOperand>,
    pub assigned_register_: i32,
}

impl RegisterAllocationData_PhiMapValue {
    #[inline]
    pub unsafe fn phi(this: *const Self) -> *const PhiInstruction { (*this).phi_ }

    #[inline]
    pub unsafe fn block(this: *const Self) -> *const InstructionBlock { (*this).block_ }

    /// For hinting.
    #[inline]
    pub unsafe fn assigned_register(this: *const Self) -> i32 { (*this).assigned_register_ }

    #[inline]
    pub unsafe fn set_assigned_register(this: *mut Self, register_code: i32) {
        (*this).assigned_register_ = register_code;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocationData_DelayedReference {
    pub map: *mut ReferenceMap,
    pub operand: *mut InstructionOperand,
}

impl RegisterAllocationData {
    #[inline]
    pub unsafe fn live_ranges_const(this: *const Self) -> *const ZoneVector<*mut TopLevelLiveRange> {
        &raw const (*this).live_ranges_
    }

    #[inline]
    pub unsafe fn live_ranges(this: *mut Self) -> *mut ZoneVector<*mut TopLevelLiveRange> {
        &raw mut (*this).live_ranges_
    }

    #[inline]
    pub unsafe fn fixed_live_ranges_const(this: *const Self) -> *const ZoneVector<*mut TopLevelLiveRange> {
        &raw const (*this).fixed_live_ranges_
    }

    #[inline]
    pub unsafe fn fixed_live_ranges(this: *mut Self) -> *mut ZoneVector<*mut TopLevelLiveRange> {
        &raw mut (*this).fixed_live_ranges_
    }

    #[inline]
    pub unsafe fn fixed_float_live_ranges(this: *mut Self) -> *mut ZoneVector<*mut TopLevelLiveRange> {
        &raw mut (*this).fixed_float_live_ranges_
    }

    #[inline]
    pub unsafe fn fixed_double_live_ranges(this: *mut Self) -> *mut ZoneVector<*mut TopLevelLiveRange> {
        &raw mut (*this).fixed_double_live_ranges_
    }

    #[inline]
    pub unsafe fn fixed_double_live_ranges_const(this: *const Self) -> *const ZoneVector<*mut TopLevelLiveRange> {
        &raw const (*this).fixed_double_live_ranges_
    }

    #[inline]
    pub unsafe fn fixed_simd128_live_ranges(this: *mut Self) -> *mut ZoneVector<*mut TopLevelLiveRange> {
        &raw mut (*this).fixed_simd128_live_ranges_
    }

    #[inline]
    pub unsafe fn live_in_sets(this: *mut Self) -> *mut ZoneVector<*mut SparseBitVector> {
        &raw mut (*this).live_in_sets_
    }

    #[inline]
    pub unsafe fn live_out_sets(this: *mut Self) -> *mut ZoneVector<*mut SparseBitVector> {
        &raw mut (*this).live_out_sets_
    }

    #[inline]
    pub unsafe fn delayed_references(this: *mut Self) -> *mut ZoneVector<RegisterAllocationData_DelayedReference> {
        &raw mut (*this).delayed_references_
    }

    #[inline]
    pub unsafe fn code(this: *const Self) -> *mut InstructionSequence { (*this).code_ }

    /// This zone is for data structures only needed during register allocation
    /// phases.
    #[inline]
    pub unsafe fn allocation_zone(this: *const Self) -> *mut Zone { (*this).allocation_zone_ }

    /// This zone is for InstructionOperands and moves that live beyond register
    /// allocation.
    #[inline]
    pub unsafe fn code_zone(this: *const Self) -> *mut Zone { InstructionSequence::zone(Self::code(this)) }

    #[inline]
    pub unsafe fn frame(this: *const Self) -> *mut Frame { (*this).frame_ }

    #[inline]
    pub unsafe fn debug_name(this: *const Self) -> *const i8 { (*this).debug_name_ }

    #[inline]
    pub unsafe fn config(this: *const Self) -> *const RegisterConfiguration { (*this).config_ }

    #[inline]
    pub unsafe fn preassigned_slot_ranges(this: *mut Self) -> *mut ZoneVector_pair_TopLevelLiveRange_ptr_i32 {
        &raw mut (*this).preassigned_slot_ranges_
    }

    #[inline]
    pub unsafe fn RememberSpillState(this: *mut Self, block: RpoNumber, state: *const ZoneVector<*mut LiveRange>) {
        ZoneVector::<*mut LiveRange>::internal_op_assign_T_fa537(
            ZoneVector::<ZoneVector<*mut LiveRange>>::op_index(&raw mut (*this).spill_state_, block.ToSize()),
            state,
        );
    }

    #[inline]
    pub unsafe fn GetSpillState(this: *mut Self, block: RpoNumber) -> *mut ZoneVector<*mut LiveRange> {
        let result = ZoneVector::<ZoneVector<*mut LiveRange>>::op_index(&raw mut (*this).spill_state_, block.ToSize());
        result
    }

    #[inline]
    pub unsafe fn ResetSpillState(this: *mut Self) {
        for state in rt::each(
            ZoneVector::<ZoneVector<*mut LiveRange>>::begin(&raw mut (*this).spill_state_),
            ZoneVector::<ZoneVector<*mut LiveRange>>::end(&raw mut (*this).spill_state_),
        ) {
            ZoneVector::<*mut LiveRange>::internal_clear_b4641(state);
        }
    }

    #[inline]
    pub unsafe fn tick_counter(this: *mut Self) -> *mut TickCounter { (*this).tick_counter_ }

    #[inline]
    pub unsafe fn slot_for_const_range(this: *mut Self) -> *mut ZoneMap_33f4 { &raw mut (*this).slot_for_const_range_ }
}

/// Representation of the non-empty interval [start,end[.
/// This is a value class given that it only contains two (32-bit) positions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UseInterval {
    pub start_: LifetimePosition,
    pub end_: LifetimePosition,
}

impl UseInterval {
    #[inline]
    pub unsafe fn new(start: LifetimePosition, end: LifetimePosition) -> Self { Self { start_: start, end_: end } }

    #[inline]
    pub unsafe fn start(self) -> LifetimePosition { self.start_ }

    #[inline]
    pub unsafe fn set_start(this: *mut Self, start: LifetimePosition) { (*this).start_ = start; }

    #[inline]
    pub unsafe fn end(self) -> LifetimePosition { self.end_ }

    #[inline]
    pub unsafe fn set_end(this: *mut Self, end: LifetimePosition) { (*this).end_ = end; }

    /// Split this interval at the given position without effecting the
    /// live range that owns it. The interval must contain the position.
    #[inline]
    pub unsafe fn SplitAt(this: *mut Self, pos: LifetimePosition) -> Self {
        let after = Self::new(pos, (*this).end_);
        (*this).end_ = pos;
        after
    }

    /// If this interval intersects with other return smallest position
    /// that belongs to both of them.
    #[inline]
    pub unsafe fn Intersect(this: *const Self, other: *const Self) -> LifetimePosition {
        let intersection_start = *max_LifetimePosition(&raw const (*this).start_, &raw const (*other).start_);
        let intersection_end = *min_LifetimePosition(&raw const (*this).end_, &raw const (*other).end_);
        if intersection_start.op_lt(intersection_end) {
            return intersection_start;
        }
        LifetimePosition::Invalid()
    }

    #[inline]
    pub unsafe fn Contains(this: *const Self, point: LifetimePosition) -> bool {
        (*this).start_.op_le(point) && point.op_lt((*this).end_)
    }

    /// Returns the index of the first gap covered by this interval.
    #[inline]
    pub unsafe fn FirstGapIndex(self) -> i32 {
        let mut ret_ = self.start_.ToInstructionIndex();
        if self.start_.IsInstructionPosition() {
            ret_ = ret_.wrapping_add(1);
        }
        ret_
    }

    /// Returns the index of the last gap covered by this interval.
    #[inline]
    pub unsafe fn LastGapIndex(self) -> i32 {
        let mut ret_ = self.end_.ToInstructionIndex();
        if self.end_.IsGapPosition() && self.end_.IsStart() {
            ret_ = ret_.wrapping_sub(1);
        }
        ret_
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        op_eq_7002(
            &tie_2657(&raw const (*this).start_, &raw const (*this).end_),
            &tie_2657(&raw const (*other).start_, &raw const (*other).end_),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }

    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.start_.op_lt(other.start_) }

    #[inline]
    pub unsafe fn PrettyPrint(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8(
            op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl(op_shl_char_traits_i8(os, b'[' as i8), (*this).start()),
                    c", ".as_ptr(),
                ),
                (*this).end(),
            ),
            b')' as i8,
        );
    }
}

pub type UsePositionType = u8;
pub mod use_position_type {
    pub const kRegisterOrSlot: u8 = 0;
    pub const kRegisterOrSlotOrConstant: u8 = 1;
    pub const kRequiresRegister: u8 = 2;
    pub const kRequiresSlot: u8 = 3;
}

pub type UsePositionHintType = u8;
pub mod use_position_hint_type {
    pub const kNone: u8 = 0;
    pub const kOperand: u8 = 1;
    pub const kUsePos: u8 = 2;
    pub const kPhi: u8 = 3;
    pub const kUnresolved: u8 = 4;
}

/// Representation of a use position.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UsePosition {
    pub operand_: *mut InstructionOperand,
    pub hint_: *mut rt::c_void,
    pub pos_: LifetimePosition,
    pub flags_: u32,
}

impl UsePosition {
    #[inline]
    pub unsafe fn operand(this: *const Self) -> *mut InstructionOperand { (*this).operand_ }

    #[inline]
    pub unsafe fn HasOperand(this: *const Self) -> bool { !(*this).operand_.is_null() }

    #[inline]
    pub unsafe fn RegisterIsBeneficial(this: *const Self) -> bool {
        BitField_bool_5_1::base_decode_u32_37bc9::<{ BitField_bool_5_1::base_kMask_1b288 }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn SpillDetrimental(this: *const Self) -> bool {
        BitField_bool_12_1::base_decode_u32_37bc9::<{ BitField_bool_12_1::base_kMask_30aef }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> UsePositionType {
        BitField_FastIterableState_0_2::base_decode_u32_b9b77::<
            { BitField_FastIterableState_0_2::base_kMask_714e9 },
            { base_kShift_185f4 },
        >((*this).flags_)
    }

    #[inline]
    pub unsafe fn set_register_beneficial(this: *mut Self, type_: UsePositionType) {
        (*this).flags_ = BitField_FastIterableState_0_2::base_update_u32_T_a3d73::<
            { BitField_FastIterableState_0_2::base_kMask_714e9 },
            { base_kShift_185f4 },
        >(
            BitField_bool_5_1::update_u32_bool::<{ BitField_bool_5_1::base_kMask_1b288 }, { base_kShift_aba77 }>(
                (*this).flags_,
                true,
            ),
            type_,
        );
    }

    #[inline]
    pub unsafe fn pos(this: *const Self) -> LifetimePosition { (*this).pos_ }

    /// For hinting only.
    #[inline]
    pub unsafe fn set_assigned_register(this: *mut Self, register_code: i32) {
        (*this).flags_ = BitField_i32_6_6::update_u32_i32::<
            { BitField_i32_6_6::base_kMask_78bf0 },
            { BitField_i32_6_6::base_kMax_bf122 },
            { base_kShift_1b599 },
        >((*this).flags_, register_code);
    }

    #[inline]
    pub unsafe fn set_spill_detrimental(this: *mut Self) {
        (*this).flags_ = BitField_bool_12_1::update_u32_bool::<
            { BitField_bool_12_1::base_kMask_30aef },
            { base_kShift_46c08 },
        >((*this).flags_, true);
    }

    #[inline]
    pub unsafe fn hint_type(this: *const Self) -> UsePositionHintType {
        BitField_UsePositionHintType_2_3::base_decode_u32_b9b77::<
            { BitField_UsePositionHintType_2_3::base_kMask_4ee9c },
            { base_kShift_e82a8 },
        >((*this).flags_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UsePosition_Ordering {
    pub _empty: u8,
}

impl UsePosition_Ordering {
    #[inline]
    pub unsafe fn call(self, left: *const UsePosition, right: *const UsePosition) -> bool {
        UsePosition::pos(left).op_lt(UsePosition::pos(right))
    }
}

pub type GrowthDirection = u32;
pub const kFront: GrowthDirection = 0;
pub const kFrontOrBack: GrowthDirection = 1;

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
    pub storage_begin_: *mut T,
    pub data_begin_: *mut T,
    pub data_end_: *mut T,
    pub storage_end_: *mut T,
}

impl<T: Copy> DoubleEndedSplitVector<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            storage_begin_: std::ptr::null_mut::<T>(),
            data_begin_: std::ptr::null_mut::<T>(),
            data_end_: std::ptr::null_mut::<T>(),
            storage_end_: std::ptr::null_mut::<T>(),
        }
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).data_end_, (*this).data_begin_) as usize }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).storage_end_, (*this).storage_begin_) as usize
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut T { (*this).data_begin_ }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut T { (*this).data_end_ }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut T { Self::begin(this) }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut T { __Cr_prev_T_41_9bb1b::<T>(Self::end(this)) }

    #[inline]
    pub unsafe fn push_front(this: *mut Self, zone: *mut Zone, value: *const T) {
        if Self::space_at_front(this) == 0 {
            Self::GrowAndPushFront(this, zone, value);
            return;
        }
        Self::push_front_unchecked(this, value);
    }

    #[inline]
    pub unsafe fn pop_front(this: *mut Self) { (*this).data_begin_ = (*this).data_begin_.add(1); }

    /// This can be configured to arrange the data in the middle of the backing
    /// store (`kFrontOrBack`, default), or at the end of the backing store, if
    /// subsequent inserts are mostly at the front (`kFront`).
    #[inline]
    pub unsafe fn compiler_insert_Zone_ptr_T_T_600_6f1b1(
        this: *mut Self,
        zone: *mut Zone,
        position: *const T,
        value: *const T,
    ) -> *mut T {
        let insert_index = rt::ptr_diff(position, (*this).data_begin_) as usize;
        Self::compiler_EnsureOneMoreCapacityAt_Zone_ptr_726_1371b(this, zone);
        // Make space for the insertion.
        // Copy towards the end with more remaining space, such that over time
        // the data is roughly centered, which is beneficial in case of splitting.
        if 0 == kFront || Self::space_at_front(this) >= Self::space_at_back(this) {
            // Copy to the left.
            let copy_src_begin = (*this).data_begin_;
            let copy_src_end = (*this).data_begin_.add(insert_index);
            (*this).data_begin_ = (*this).data_begin_.sub(1);
            __Cr_copy_T_T_T_128_8e2cf::<T>(copy_src_begin, copy_src_end, (*this).data_begin_);
        } else {
            // Copy to the right.
            let copy_src_begin = (*this).data_begin_.add(insert_index);
            let copy_src_end = (*this).data_end_;
            (*this).data_end_ = (*this).data_end_.add(1);
            copy_backward::<T>(copy_src_begin, copy_src_end, (*this).data_end_);
        }
        let insert_position = (*this).data_begin_.add(insert_index);
        *insert_position = *value;
        insert_position
    }

    #[inline]
    pub unsafe fn compiler_insert_Zone_ptr_T_T_600_d4947(
        this: *mut Self,
        zone: *mut Zone,
        position: *const T,
        value: *const T,
    ) -> *mut T {
        let insert_index = rt::ptr_diff(position, (*this).data_begin_) as usize;
        Self::compiler_EnsureOneMoreCapacityAt_Zone_ptr_726_97c27(this, zone);
        // Make space for the insertion.
        // Copy towards the end with more remaining space, such that over time
        // the data is roughly centered, which is beneficial in case of splitting.
        if 1 == kFront || Self::space_at_front(this) >= Self::space_at_back(this) {
            // Copy to the left.
            let copy_src_begin = (*this).data_begin_;
            let copy_src_end = (*this).data_begin_.add(insert_index);
            (*this).data_begin_ = (*this).data_begin_.sub(1);
            __Cr_copy_T_T_T_128_8e2cf::<T>(copy_src_begin, copy_src_end, (*this).data_begin_);
        } else {
            // Copy to the right.
            let copy_src_begin = (*this).data_begin_.add(insert_index);
            let copy_src_end = (*this).data_end_;
            (*this).data_end_ = (*this).data_end_.add(1);
            copy_backward::<T>(copy_src_begin, copy_src_end, (*this).data_end_);
        }
        let insert_position = (*this).data_begin_.add(insert_index);
        *insert_position = *value;
        insert_position
    }

    /// Returns a split-off vector from `split_begin` to `end()`.
    /// Afterwards, `this` ends just before `split_begin`.
    /// This does not allocate; it instead splits the backing store in two halves.
    #[inline]
    pub unsafe fn SplitAt(this: *mut Self, split_begin_const: *const T) -> Self {
        let split_begin = split_begin_const as *mut T;
        // NOTE: The splitted allocation might no longer fulfill alignment
        // requirements by the Zone allocator, so do not delete it!
        let mut split_off = Self::new();
        split_off.storage_begin_ = split_begin;
        split_off.data_begin_ = split_begin;
        split_off.data_end_ = (*this).data_end_;
        split_off.storage_end_ = (*this).storage_end_;
        (*this).data_end_ = split_begin;
        (*this).storage_end_ = split_begin;
        split_off
    }

    /// Appends the elements from `other` after the end of `this`.
    /// In particular if `other` is directly adjacent to `this`, it does not
    /// allocate or copy.
    #[inline]
    pub unsafe fn Append(this: *mut Self, zone: *mut Zone, mut other: Self) {
        if (*this).data_end_ == other.data_begin_ {
            // The `other`s elements are directly adjacent to ours, so just extend
            // our storage to encompass them.
            // This could happen if `other` comes from an earlier `this->SplitAt()`.
            // For the usage here in the register allocator, this is always the case.
            (*this).data_end_ = other.data_end_;
            (*this).storage_end_ = other.storage_end_;
            return;
        }
        // General case: Copy into newly allocated vector.
        // TODO(dlehmann): One could check if `this` or `other` has enough capacity
        // such that one can avoid the allocation, but currently we never reach
        // this path anyway.
        let mut result = Self::new();
        let merged_size = Self::size(this).wrapping_add(Self::size(&raw const other));
        Self::GrowAt::<0>(&raw mut result, zone, merged_size);
        result.data_begin_ = result.data_begin_.offset((merged_size as isize).wrapping_neg());
        __Cr_copy_T_T_T_128_8e2cf::<T>(Self::begin(this), Self::end(this), result.data_begin_);
        __Cr_copy_T_T_T_128_8e2cf::<T>(
            Self::begin(&raw mut other),
            Self::end(&raw mut other),
            result.data_begin_.add(Self::size(this)),
        );
        *this = result;
    }

    #[inline]
    pub unsafe fn space_at_front(this: *const Self) -> usize {
        rt::ptr_diff((*this).data_begin_, (*this).storage_begin_) as usize
    }

    #[inline]
    pub unsafe fn space_at_back(this: *const Self) -> usize {
        rt::ptr_diff((*this).storage_end_, (*this).data_end_) as usize
    }

    #[inline(always)]
    pub unsafe fn push_front_unchecked(this: *mut Self, value: *const T) {
        (*this).data_begin_ = (*this).data_begin_.sub(1);
        *(*this).data_begin_ = *value;
    }

    #[inline(never)]
    pub unsafe fn GrowAndPushFront(this: *mut Self, zone: *mut Zone, value: *const T) {
        Self::GrowAt::<0>(this, zone, Self::capacity(this).wrapping_mul(2));
        Self::push_front_unchecked(this, value);
    }

    #[inline(always)]
    pub unsafe fn compiler_EnsureOneMoreCapacityAt_Zone_ptr_726_1371b(this: *mut Self, zone: *mut Zone) {
        if Self::space_at_front(this) > 0 {
            return;
        }
        Self::GrowAt::<0>(this, zone, Self::capacity(this).wrapping_mul(2));
    }

    #[inline(always)]
    pub unsafe fn compiler_EnsureOneMoreCapacityAt_Zone_ptr_726_97c27(this: *mut Self, zone: *mut Zone) {
        if Self::space_at_front(this) > 0 || Self::space_at_back(this) > 0 {
            return;
        }
        Self::GrowAt::<1>(this, zone, Self::capacity(this).wrapping_mul(2));
    }

    #[inline(never)]
    pub unsafe fn GrowAt<const DIRECTION: u32>(this: *mut Self, zone: *mut Zone, new_minimum_capacity: usize) {
        let mut old = *this;
        let new_capacity = kMinCapacity.max(new_minimum_capacity);
        (*this).storage_begin_ = Zone::internal_AllocateArray_usize_115_76b27::<T>(zone, new_capacity);
        (*this).storage_end_ = (*this).storage_begin_.add(new_capacity);
        let remaining_capacity = new_capacity.wrapping_sub(Self::size(&raw const old));
        let remaining_capacity_front: usize =
            if DIRECTION == kFront { remaining_capacity } else { remaining_capacity / 2 };
        (*this).data_begin_ = (*this).storage_begin_.add(remaining_capacity_front);
        (*this).data_end_ = (*this).data_begin_.add(Self::size(&raw const old));
        __Cr_copy_T_T_T_128_8e2cf::<T>(Self::begin(&raw mut old), Self::end(&raw mut old), (*this).data_begin_);
    }
}

impl DoubleEndedSplitVector<UseInterval> {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const UseInterval { (*this).data_begin_ }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const UseInterval { (*this).data_begin_ }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const UseInterval { (*this).data_end_ }
}

impl DoubleEndedSplitVector<*mut UsePosition> {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut UsePosition { (*this).data_begin_ }
}

pub const kMinCapacity: usize = 2;

/// Representation of SSA values' live ranges as a collection of (continuous)
/// intervals over the instruction ordering.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRange {
    /// Unique among children of the same virtual register.
    pub relative_id_: i32,
    pub bits_: u32,
    pub intervals_: DoubleEndedSplitVector<UseInterval>,
    /// This is a view into the `positions_` owned by the `TopLevelLiveRange`.
    /// This allows cheap splitting and merging of `LiveRange`s.
    pub positions_span_: base_Vector_02473<*mut UsePosition>,
    pub top_level_: *mut TopLevelLiveRange,
    /// TODO(dlehmann): Remove linked list fully and instead use only the
    /// `TopLevelLiveRange::children_` vector. This requires API changes to
    /// `SplitAt` and `AttachToNext`, as they need access to a vector iterator.
    pub next_: *mut LiveRange,
    /// This is used as a cache in `FirstSearchIntervalForPosition`.
    pub current_interval_: *mut UseInterval,
    /// This is used as a cache in `RegisterFromFirstHint` during register
    /// allocation.
    pub current_hint_position_index_: usize,
    /// Next interval start, relative to the current linear scan position.
    pub next_start_: LifetimePosition,
    /// Just a cache for `Start()` and `End()` that improves locality
    /// (i.e., one less pointer indirection).
    pub start_: LifetimePosition,
    pub end_: LifetimePosition,
}

impl LiveRange {
    #[inline]
    pub unsafe fn intervals(this: *const Self) -> *const DoubleEndedSplitVector<UseInterval> {
        &raw const (*this).intervals_
    }

    #[inline]
    pub unsafe fn positions(this: *const Self) -> base_Vector_02473<*mut UsePosition> { (*this).positions_span_ }

    #[inline]
    pub unsafe fn TopLevel(this: *mut Self) -> *mut TopLevelLiveRange { (*this).top_level_ }

    #[inline]
    pub unsafe fn TopLevel_const(this: *const Self) -> *const TopLevelLiveRange { (*this).top_level_ }

    #[inline]
    pub unsafe fn next(this: *const Self) -> *mut Self { (*this).next_ }

    #[inline]
    pub unsafe fn relative_id(this: *const Self) -> i32 { (*this).relative_id_ }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        DoubleEndedSplitVector::<UseInterval>::empty(&raw const (*this).intervals_)
    }

    #[inline]
    pub unsafe fn representation(this: *const Self) -> MachineRepresentation {
        BitField_FunctionKind_0_5::base_decode_u32_b9b77::<
            { BitField_FunctionKind_0_5::base_kMask_eb331 },
            { base_kShift_185f4 },
        >((*this).bits_)
    }

    #[inline]
    pub unsafe fn assigned_register(this: *const Self) -> i32 {
        BitField_i32_8_6::base_decode_u32_94e85::<{ BitField_i32_8_6::base_kMask_95197 }, { base_kShift_20d63 }>(
            (*this).bits_,
        )
    }

    #[inline]
    pub unsafe fn HasRegisterAssigned(this: *const Self) -> bool {
        Self::assigned_register(this) != kUnassignedRegister
    }

    #[inline]
    pub unsafe fn ShouldRecombine(this: *const Self) -> bool {
        BitField_bool_6_1::base_decode_u32_37bc9::<{ BitField_bool_6_1::base_kMask_f0941 }>((*this).bits_)
    }

    #[inline]
    pub unsafe fn SetRecombine(this: *mut Self) {
        (*this).bits_ = BitField_bool_6_1::update_u32_bool::<
            { BitField_bool_6_1::base_kMask_f0941 },
            { base_kShift_1b599 },
        >((*this).bits_, true);
    }

    #[inline]
    pub unsafe fn set_controlflow_hint(this: *mut Self, reg: i32) {
        (*this).bits_ = BitField_u8_14_6::update_u32_u8((*this).bits_, reg as u8);
    }

    #[inline]
    pub unsafe fn controlflow_hint(this: *const Self) -> i32 {
        BitField_u8_14_6::base_decode_u32_b9b77::<{ BitField_u8_14_6::base_kMask_3125d }, { base_kShift_af837 }>(
            (*this).bits_,
        ) as i32
    }

    #[inline]
    pub unsafe fn RegisterFromControlFlow(this: *mut Self, reg: *mut i32) -> bool {
        let hint = Self::controlflow_hint(this);
        if hint != kUnassignedRegister {
            *reg = hint;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn spilled(this: *const Self) -> bool {
        BitField_bool_5_1::base_decode_u32_37bc9::<{ BitField_bool_5_1::base_kMask_1b288 }>((*this).bits_)
    }

    #[inline]
    pub unsafe fn Start(this: *const Self) -> LifetimePosition { (*this).start_ }

    #[inline]
    pub unsafe fn End(this: *const Self) -> LifetimePosition { (*this).end_ }

    #[inline]
    pub unsafe fn NextStart(this: *const Self) -> LifetimePosition { (*this).next_start_ }

    #[inline]
    pub unsafe fn set_spilled(this: *mut Self, value: bool) {
        (*this).bits_ = BitField_bool_5_1::update_u32_bool::<
            { BitField_bool_5_1::base_kMask_1b288 },
            { base_kShift_aba77 },
        >((*this).bits_, value);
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
        LiveRange::Start(left).op_lt(LiveRange::Start(right))
    }
}

/// Bundle live ranges that are connected by phis and do not overlap. This tries
/// to restore some pre-SSA information and is used as a hint to allocate the
/// same spill slot or reuse the same register for connected live ranges.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeBundle {
    /// A flat set, sorted by `LiveRangeOrdering`.
    pub ranges_: ZoneVector<*mut TopLevelLiveRange>,
    /// A flat set, sorted by their `start()` position.
    pub intervals_: ZoneVector<UseInterval>,
    pub id_: i32,
    pub reg_: i32,
}

impl LiveRangeBundle {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, id: i32) -> Self {
        Self {
            ranges_: ZoneVector::<*mut TopLevelLiveRange>::new(zone),
            intervals_: ZoneVector::<UseInterval>::new(zone),
            id_: id,
            reg_: kUnassignedRegister,
        }
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 { (*this).id_ }

    #[inline]
    pub unsafe fn reg(this: *const Self) -> i32 { (*this).reg_ }

    #[inline]
    pub unsafe fn set_reg(this: *mut Self, reg: i32) { (*this).reg_ = reg; }
}

/// Register allocation splits LiveRanges so it can make more fine-grained
/// allocation and spilling decisions. The LiveRanges that belong to the same
/// virtual register form a linked-list, and the head of this list is a
/// TopLevelLiveRange.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TopLevelLiveRange {
    /// Unique among children of the same virtual register.
    pub relative_id_: i32,
    pub bits_: u32,
    pub intervals_: DoubleEndedSplitVector<UseInterval>,
    /// This is a view into the `positions_` owned by the `TopLevelLiveRange`.
    /// This allows cheap splitting and merging of `LiveRange`s.
    pub positions_span_: base_Vector_02473<*mut UsePosition>,
    pub top_level_: *mut TopLevelLiveRange,
    /// TODO(dlehmann): Remove linked list fully and instead use only the
    /// `TopLevelLiveRange::children_` vector. This requires API changes to
    /// `SplitAt` and `AttachToNext`, as they need access to a vector iterator.
    pub next_: *mut LiveRange,
    /// This is used as a cache in `FirstSearchIntervalForPosition`.
    pub current_interval_: *mut UseInterval,
    /// This is used as a cache in `RegisterFromFirstHint` during register
    /// allocation.
    pub current_hint_position_index_: usize,
    /// Next interval start, relative to the current linear scan position.
    pub next_start_: LifetimePosition,
    /// Just a cache for `Start()` and `End()` that improves locality
    /// (i.e., one less pointer indirection).
    pub start_: LifetimePosition,
    pub end_: LifetimePosition,
    pub vreg_: i32,
    pub last_child_id_: i32,
    pub spill_start_index_: i32,
    /// Correct value determined by spill_type()
    pub spill_operand_: *mut InstructionOperand,
    pub spill_move_insertion_locations_: *mut TopLevelLiveRange_SpillMoveInsertionList,
    pub bundle_: *mut LiveRangeBundle,
    pub positions_: DoubleEndedSplitVector<*mut UsePosition>,
    /// This is a cache for the binary search in `GetChildCovers`.
    /// The `LiveRange`s are sorted by their `Start()` position.
    pub children_: ZoneVector<*mut LiveRange>,
}

impl TopLevelLiveRange {
    #[inline(always)]
    pub unsafe fn spill_range_(&self) -> *mut *mut SpillRange { &raw const self.spill_operand_ as *mut *mut SpillRange }
}

impl TopLevelLiveRange {
    #[inline]
    pub unsafe fn spill_start_index(this: *const Self) -> i32 { (*this).spill_start_index_ }

    #[inline]
    pub unsafe fn IsFixed(this: *const Self) -> bool { (*this).vreg_ < 0 }

    #[inline]
    pub unsafe fn IsDeferredFixed(this: *const Self) -> bool {
        BitField_bool_26_1::base_decode_u32_37bc9::<{ BitField_bool_26_1::base_kMask_f0dde }>((*this).bits_)
    }

    #[inline]
    pub unsafe fn set_deferred_fixed(this: *mut Self) {
        (*this).bits_ = BitField_bool_26_1::update_u32_bool::<
            { BitField_bool_26_1::base_kMask_f0dde },
            { base_kShift_39a91 },
        >((*this).bits_, true);
    }

    #[inline]
    pub unsafe fn is_phi(this: *const Self) -> bool {
        BitField_bool_22_1::base_decode_u32_37bc9::<{ BitField_bool_22_1::base_kMask_ff123 }>((*this).bits_)
    }

    #[inline]
    pub unsafe fn set_is_phi(this: *mut Self, value: bool) {
        (*this).bits_ = BitField_bool_22_1::update_u32_bool::<
            { BitField_bool_22_1::base_kMask_ff123 },
            { base_kShift_a1b38 },
        >((*this).bits_, value);
    }

    #[inline]
    pub unsafe fn is_loop_phi(this: *const Self) -> bool {
        BitField_bool_23_1::base_decode_u32_37bc9::<{ BitField_bool_23_1::base_kMask_d28f5 }>((*this).bits_)
    }

    #[inline]
    pub unsafe fn set_is_loop_phi(this: *mut Self, value: bool) {
        (*this).bits_ = BitField_bool_23_1::update_u32_bool::<
            { BitField_bool_23_1::base_kMask_d28f5 },
            { base_kShift_ac8b2 },
        >((*this).bits_, value);
    }

    #[inline]
    pub unsafe fn SpillAtLoopHeaderNotBeneficial(this: *const Self) -> bool {
        BitField_bool_27_1::base_decode_u32_37bc9::<{ BitField_bool_27_1::base_kMask_d522e }>((*this).bits_)
    }

    #[inline]
    pub unsafe fn set_spilling_at_loop_header_not_beneficial(this: *mut Self) {
        (*this).bits_ = BitField_bool_27_1::update_u32_bool::<
            { BitField_bool_27_1::base_kMask_d522e },
            { base_kShift_5b854 },
        >((*this).bits_, true);
    }
}

pub type TopLevelLiveRange_SlotUseKind = u32;
impl TopLevelLiveRange {
    pub const kNoSlotUse: TopLevelLiveRange_SlotUseKind = 0;
    pub const kDeferredSlotUse: TopLevelLiveRange_SlotUseKind = 1;
    pub const kGeneralSlotUse: TopLevelLiveRange_SlotUseKind = 2;

    #[inline]
    pub unsafe fn has_slot_use(this: *const Self) -> bool { Self::slot_use_kind(this) as i32 > Self::kNoSlotUse as i32 }

    #[inline]
    pub unsafe fn has_non_deferred_slot_use(this: *const Self) -> bool {
        Self::slot_use_kind(this) == Self::kGeneralSlotUse
    }

    #[inline]
    pub unsafe fn register_slot_use(this: *mut Self, value: TopLevelLiveRange_SlotUseKind) {
        (*this).bits_ = BitField_SlotUseKind_20_2::base_update_u32_T_9f03b::<
            { BitField_SlotUseKind_20_2::base_kMask_1f244 },
            { base_kShift_195f7 },
        >((*this).bits_, Self::slot_use_kind(this).max(value));
    }
}

/// Encodes whether a range is also available from a memory location:
///   kNoSpillType: not available in memory location.
///   kSpillOperand: computed in a memory location at range start.
///   kSpillRange: copied (spilled) to memory location at the definition or
///                at the beginning of some later blocks.
///
/// Ranges either start out at kSpillOperand, which is also their final
/// state, or kNoSpillType. When spilled, a range ends up with kSpillRange.
pub type TopLevelLiveRange_SpillType = u8;
pub mod top_level_live_range_spill_type {
    pub const kNoSpillType: u8 = 0;
    pub const kSpillOperand: u8 = 1;
    pub const kSpillRange: u8 = 2;
}

impl TopLevelLiveRange {
    #[inline]
    pub unsafe fn spill_type(this: *const Self) -> TopLevelLiveRange_SpillType {
        BitField_SpillType_24_2::base_decode_u32_b9b77::<
            { BitField_SpillType_24_2::base_kMask_94ab8 },
            { base_kShift_caed2 },
        >((*this).bits_)
    }

    #[inline]
    pub unsafe fn GetSpillOperand(this: *const Self) -> *mut InstructionOperand { (*this).spill_operand_ }

    #[inline]
    pub unsafe fn GetSpillRange(this: *const Self) -> *mut SpillRange { *(*this).spill_range_() }

    #[inline]
    pub unsafe fn HasNoSpillType(this: *const Self) -> bool {
        Self::spill_type(this) == top_level_live_range_spill_type::kNoSpillType
    }

    #[inline]
    pub unsafe fn HasSpillOperand(this: *const Self) -> bool {
        Self::spill_type(this) == top_level_live_range_spill_type::kSpillOperand
    }

    #[inline]
    pub unsafe fn HasSpillRange(this: *const Self) -> bool {
        Self::spill_type(this) == top_level_live_range_spill_type::kSpillRange
    }

    #[inline]
    pub unsafe fn SetSpillStartIndex(this: *mut Self, start: i32) {
        (*this).spill_start_index_ = start.min((*this).spill_start_index_);
    }

    #[inline]
    pub unsafe fn vreg(this: *const Self) -> i32 { (*this).vreg_ }

    #[inline]
    pub unsafe fn Children(this: *const Self) -> *const ZoneVector<*mut LiveRange> { &raw const (*this).children_ }

    #[inline]
    pub unsafe fn GetNextChildId(this: *mut Self) -> i32 {
        (*this).last_child_id_ = (*this).last_child_id_.wrapping_add(1);
        (*this).last_child_id_
    }

    #[inline]
    pub unsafe fn HasSpillMoveInsertionLocations(this: *const Self) -> bool {
        !(*this).spill_move_insertion_locations_.is_null()
    }

    #[inline]
    pub unsafe fn MarkHasPreassignedSlot(this: *mut Self) {
        (*this).bits_ = BitField_bool_28_1::update_u32_bool::<
            { BitField_bool_28_1::base_kMask_687a3 },
            { base_kShift_c1c55 },
        >((*this).bits_, true);
    }

    #[inline]
    pub unsafe fn has_preassigned_slot(this: *const Self) -> bool {
        BitField_bool_28_1::base_decode_u32_37bc9::<{ BitField_bool_28_1::base_kMask_687a3 }>((*this).bits_)
    }

    #[inline]
    pub unsafe fn get_bundle(this: *const Self) -> *mut LiveRangeBundle { (*this).bundle_ }

    #[inline]
    pub unsafe fn set_bundle(this: *mut Self, bundle: *mut LiveRangeBundle) { (*this).bundle_ = bundle; }

    #[inline]
    pub unsafe fn slot_use_kind(this: *const Self) -> TopLevelLiveRange_SlotUseKind {
        BitField_SlotUseKind_20_2::base_decode_u32_f0a0f::<
            { BitField_SlotUseKind_20_2::base_kMask_1f244 },
            { base_kShift_195f7 },
        >((*this).bits_)
    }

    #[inline]
    pub unsafe fn set_spill_type(this: *mut Self, value: TopLevelLiveRange_SpillType) {
        (*this).bits_ = BitField_SpillType_24_2::base_update_u32_T_a3d73::<
            { BitField_SpillType_24_2::base_kMask_94ab8 },
            { base_kShift_caed2 },
        >((*this).bits_, value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintableLiveRange {
    pub register_configuration_: *const RegisterConfiguration,
    pub range_: *const LiveRange,
}

/// Represent the spill operand of a LiveRange and its use intervals. After
/// register allocation, disjoint spill ranges are merged and they get assigned
/// the same spill slot by OperandAssigner::AssignSpillSlots().
/// TODO(dlehmann): `SpillRange`s seem awefully similar to `LiveRangeBundle`s,
/// especially since both store `ranges_` and `intervals_` and check for
/// intersection in exactly the same way. I wonder if we can merge those two
/// concepts and save a bunch of memory by not storing ranges and intervals
/// twice.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpillRange {
    pub ranges_: ZoneVector<*mut TopLevelLiveRange>,
    /// A flat set, sorted by their `start()` position.
    pub intervals_: ZoneVector<UseInterval>,
    pub assigned_slot_: i32,
    pub byte_width_: i32,
}

impl SpillRange {
    pub const kUnassignedSlot: i32 = -1;

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        ZoneVector::<*mut TopLevelLiveRange>::empty(&raw const (*this).ranges_)
    }

    #[inline]
    pub unsafe fn HasSlot(this: *const Self) -> bool { (*this).assigned_slot_ != Self::kUnassignedSlot }

    #[inline]
    pub unsafe fn set_assigned_slot(this: *mut Self, index: i32) { (*this).assigned_slot_ = index; }

    #[inline]
    pub unsafe fn assigned_slot(this: *const Self) -> i32 { (*this).assigned_slot_ }

    /// Spill slots can be 4, 8, or 16 bytes wide.
    #[inline]
    pub unsafe fn byte_width(this: *const Self) -> i32 { (*this).byte_width_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstraintBuilder {
    pub data_: *mut RegisterAllocationData,
}

impl ConstraintBuilder {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut RegisterAllocationData { (*this).data_ }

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
    pub data_: *mut RegisterAllocationData,
    pub phi_hints_: ZoneMap_2d6a,
}

impl rt::Destroy for LiveRangeBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiveRangeBuilder) { LiveRangeBuilder::dtor(this) }
}

impl LiveRangeBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneMap_2d6a::dtor(&raw mut (*this).phi_hints_); }

    pub const kNumberOfFixedRangesPerRegister: i32 = RegisterAllocationData::kNumberOfFixedRangesPerRegister;

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut RegisterAllocationData { (*this).data_ }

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
    pub unsafe fn FixedLiveRangeID(index: i32) -> i32 { index.wrapping_neg().wrapping_sub(1) }

    #[inline]
    pub unsafe fn NewUsePosition(this: *mut Self, pos: LifetimePosition) -> *mut UsePosition {
        Self::NewUsePosition_InstructionOperand_ptr(
            this,
            pos,
            std::ptr::null_mut::<InstructionOperand>(),
            std::ptr::null_mut::<rt::c_void>(),
            use_position_hint_type::kNone,
        )
    }

    #[inline]
    pub unsafe fn Define(
        this: *mut Self,
        position: LifetimePosition,
        operand: *mut InstructionOperand,
        in_deferred: bool,
    ) {
        Self::Define_void_ptr(
            this,
            position,
            operand,
            std::ptr::null_mut::<rt::c_void>(),
            use_position_hint_type::kNone,
            in_deferred,
        );
    }

    #[inline]
    pub unsafe fn Use(
        this: *mut Self,
        block_start: LifetimePosition,
        position: LifetimePosition,
        operand: *mut InstructionOperand,
        in_deferred: bool,
    ) {
        Self::Use_void_ptr(
            this,
            block_start,
            position,
            operand,
            std::ptr::null_mut::<rt::c_void>(),
            use_position_hint_type::kNone,
            in_deferred,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BundleBuilder {
    pub data_: *mut RegisterAllocationData,
    pub next_bundle_id_: i32,
}

impl BundleBuilder {
    #[inline]
    pub unsafe fn new(data: *mut RegisterAllocationData) -> Self { Self { data_: data, next_bundle_id_: 0 } }

    #[inline]
    pub unsafe fn data(self) -> *mut RegisterAllocationData { self.data_ }

    #[inline]
    pub unsafe fn code(self) -> *mut InstructionSequence { RegisterAllocationData::code(self.data_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocator {
    pub data_: *mut RegisterAllocationData,
    pub mode_: RegisterKind,
    pub num_registers_: i32,
    pub num_allocatable_registers_: i32,
    pub allocatable_register_codes_: *const i32,
    pub check_fp_aliasing_: bool,
}

impl RegisterAllocator {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut RegisterAllocationData { (*this).data_ }

    #[inline]
    pub unsafe fn code(this: *const Self) -> *mut InstructionSequence { RegisterAllocationData::code(Self::data(this)) }

    #[inline]
    pub unsafe fn mode(this: *const Self) -> RegisterKind { (*this).mode_ }

    #[inline]
    pub unsafe fn num_registers(this: *const Self) -> i32 { (*this).num_registers_ }

    #[inline]
    pub unsafe fn num_allocatable_registers(this: *const Self) -> i32 { (*this).num_allocatable_registers_ }

    #[inline]
    pub unsafe fn allocatable_register_codes(this: *const Self) -> *const i32 { (*this).allocatable_register_codes_ }

    /// Returns true iff. we must check float register aliasing.
    #[inline]
    pub unsafe fn check_fp_aliasing(this: *const Self) -> bool { (*this).check_fp_aliasing_ }

    #[inline]
    pub unsafe fn allocation_zone(this: *const Self) -> *mut Zone {
        RegisterAllocationData::allocation_zone(Self::data(this))
    }

    #[inline]
    pub unsafe fn CanProcessRange(this: *const Self, range: *mut LiveRange) -> bool {
        !range.is_null() && !LiveRange::IsEmpty(range) && LiveRange::kind(range) == Self::mode(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocator {
    pub base: RegisterAllocator,
    pub unhandled_live_ranges_: ZoneMultiset_LiveRange_ptr_0067,
    pub active_live_ranges_: ZoneVector<*mut LiveRange>,
    pub inactive_live_ranges_: ZoneVector<ZoneVector<*mut LiveRange>>,
    /// Approximate at what position the set of ranges will change next.
    /// Used to avoid scanning for updates even if none are present.
    pub next_active_ranges_change_: LifetimePosition,
    pub next_inactive_ranges_change_: LifetimePosition,
}

impl rt::Destroy for LinearScanAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut LinearScanAllocator) { LinearScanAllocator::dtor(this) }
}

impl LinearScanAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneMultiset_LiveRange_ptr_0067::dtor(&raw mut (*this).unhandled_live_ranges_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocator_UnhandledLiveRangeOrdering {
    pub _empty: u8,
}

impl LinearScanAllocator_UnhandledLiveRangeOrdering {
    #[inline]
    pub unsafe fn call(self, a: *const LiveRange, b: *const LiveRange) -> bool {
        LiveRange::ShouldBeAllocatedBefore(a, b)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocator_InactiveLiveRangeOrdering {
    pub _empty: u8,
}

impl LinearScanAllocator_InactiveLiveRangeOrdering {
    #[inline]
    pub unsafe fn call(self, a: *const LiveRange, b: *const LiveRange) -> bool {
        LiveRange::NextStart(a).op_lt(LiveRange::NextStart(b))
    }
}

impl LinearScanAllocator {
    #[inline]
    pub unsafe fn unhandled_live_ranges(this: *mut Self) -> *mut ZoneMultiset_LiveRange_ptr_0067 {
        &raw mut (*this).unhandled_live_ranges_
    }

    #[inline]
    pub unsafe fn active_live_ranges(this: *mut Self) -> *mut ZoneVector<*mut LiveRange> {
        &raw mut (*this).active_live_ranges_
    }

    #[inline]
    pub unsafe fn inactive_live_ranges(this: *mut Self, reg: i32) -> *mut ZoneVector<*mut LiveRange> {
        ZoneVector::<ZoneVector<*mut LiveRange>>::op_index(&raw mut (*this).inactive_live_ranges_, reg as usize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandAssigner {
    pub data_: *mut RegisterAllocationData,
}

impl OperandAssigner {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut RegisterAllocationData { (*this).data_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReferenceMapPopulator {
    pub data_: *mut RegisterAllocationData,
}

impl ReferenceMapPopulator {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut RegisterAllocationData { (*this).data_ }
}

/// Insert moves of the form
///
///          Operand(child_(k+1)) = Operand(child_k)
///
/// where child_k and child_(k+1) are consecutive children of a range (so
/// child_k->next() == child_(k+1)), and Operand(...) refers to the
/// assigned operand, be it a register or a slot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeConnector {
    pub data_: *mut RegisterAllocationData,
}

impl LiveRangeConnector {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut RegisterAllocationData { (*this).data_ }

    #[inline]
    pub unsafe fn code(this: *const Self) -> *mut InstructionSequence { RegisterAllocationData::code(Self::data(this)) }

    #[inline]
    pub unsafe fn code_zone(this: *const Self) -> *mut Zone { InstructionSequence::zone(Self::code(this)) }
}
