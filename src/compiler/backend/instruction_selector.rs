// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/instruction-selector.cc, src/compiler/backend/instruction-selector.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::v8_internal::{Is64, kHeapObjectTag};
use crate::lib::__algorithm::fill::__Cr_fill_T_T_T_57_ecb6f;
use crate::lib::__algorithm::reverse::__Cr_reverse_T_T_54_e3b37;
use crate::lib::__algorithm::rotate::rotate;
use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_178e3, reverse_iterator};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_BitVector_0, __optional_move_base_UseMap_0,
};
use crate::lib::__utility::integer_sequence::__Cr_integer_sequence_9525d;
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, __Cr_make_pair_T_T_525_a8df9, pair};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::vector_CaseInfo;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::map::map_u32_i32;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr___tuple_impl_babb9, tuple_V_Any_V_Any};
use crate::opaque::LazyDeoptOnThrowTag;
use crate::src::base::bit_field::{
    AccessModeField, ArchOpcodeField, BitField_i32_0_5, BitField_i32_23_2, BitField_i32_23_9, BitField_i32_25_7,
    BitField_i32_5_5, FlagsConditionField, FlagsModeField, base_kShift_185f4, base_kShift_28f21, base_kShift_65137,
    base_kShift_aba77, base_kShift_ac8b2, base_kShift_c1c55, base_kShift_c9e3a,
};
use crate::src::base::build_config::kReturnAddressStackSlotCount;
use crate::src::base::container_utils::contains_Vector_const_OpIndex_OpIndex;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::{Flags, base_op_and_T_T_26ac5};
use crate::src::base::iterator::{base_Reversed_T_104_4e1c9, base_Reversed_T_112_9e7f9, iterator_range};
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, base_CmpEQImpl_T_T_424_b1995, kUnimplementedCodeMessage};
use crate::src::base::small_vector::{SmallVector_Block_ptr_8, SmallVector_i32_2, base_kInlineSize_be768};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::codegen::bailout_reason::bailout_reason;
use crate::src::codegen::cpu_features::CpuFeature;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{StaticCallInterfaceDescriptor, WasmFXSuspendDescriptor};
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{
    CanBeTaggedOrCompressedPointer, MachineRepresentation, MachineType, machine_representation,
};
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::codegen::x64::register_x64::{kJavaScriptCallCodeStartRegister, kReturnRegister0};
use crate::src::common::globals::{
    BranchHint, CreateArgumentsType, DeoptimizeKind, SaveFPRegsMode, branch_hint, deoptimize_kind, kNoSourcePosition,
    kSystemPointerSize, kTaggedSize, save_fp_regs_mode,
};
use crate::src::compiler::backend::instruction::{
    CommuteFlagsCondition, Constant, FrameStateDescriptor, Instruction, InstructionBlock, InstructionOperand,
    InstructionSequence, PhiInstruction, RpoNumber, StateValueList, StateValueList_Slice, UnallocatedOperand,
};
use crate::src::compiler::backend::instruction_codes::{
    FlagsCondition, FlagsMode, NegateFlagsCondition, kArchBinarySearchSwitch, kArchCallBuiltinPointer,
    kArchCallCFunction, kArchCallCodeObject, kArchCallJSFunction, kArchCallWasmFunction, kArchCallWasmFunctionIndirect,
    kArchComment, kArchDebugBreak, kArchDeoptimize, kArchFramePointer, kArchJmp, kArchLoadTrustedPointer, kArchNop,
    kArchParentFramePointer, kArchPause, kArchPrepareTailCall, kArchRestoreCallerRegisters, kArchRet, kArchRootPointer,
    kArchSaveCallerRegisters, kArchStackCheckOffset, kArchStackPointer, kArchTableSwitch, kArchTailCallAddress,
    kArchTailCallCodeObject, kArchTailCallWasm, kArchTailCallWasmIndirect, kArchTrap, kEqual, kFlags_branch,
    kFlags_conditional_branch, kFlags_conditional_trap, kFlags_deoptimize, kFlags_none, kFlags_select, kFlags_set,
    kFlags_trap, kFloatLessThan, kFloatLessThanOrEqual, kIeee754Float64Acos, kIeee754Float64Acosh, kIeee754Float64Asin,
    kIeee754Float64Asinh, kIeee754Float64Atan, kIeee754Float64Atan2, kIeee754Float64Atanh, kIeee754Float64Cbrt,
    kIeee754Float64Cos, kIeee754Float64Cosh, kIeee754Float64Exp, kIeee754Float64Expm1, kIeee754Float64Log,
    kIeee754Float64Log10, kIeee754Float64Log1p, kIeee754Float64Log2, kIeee754Float64Pow, kIeee754Float64Sin,
    kIeee754Float64Sinh, kIeee754Float64Tan, kIeee754Float64Tanh, kLazyDeoptOnThrowSentinel, kMemoryAccessDirect,
    kMemoryAccessTrapping, kNotEqual, kSignedGreaterThan, kSignedGreaterThanOrEqual, kSignedLessThan,
    kSignedLessThanOrEqual, kStackPointerGreaterThanCondition, kUnsignedGreaterThan, kUnsignedGreaterThanOrEqual,
    kUnsignedLessThan, kUnsignedLessThanOrEqual,
};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler;
use crate::src::compiler::backend::instruction_selector_impl::{
    CaseInfo, CompareChainNode, CompareSequence, OperandGenerator, SwitchInfo,
};
use crate::src::compiler::backend::simd_shuffle::SimdShuffle;
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::frame_states::{
    FrameStateFunctionInfo, FrameStateInfo, JSToWasmFrameStateFunctionInfo, frame_state_type,
};
use crate::src::compiler::globals::{MemoryAccessKind, memory_access_kind};
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded};
use crate::src::compiler::linkage::{CallDescriptor, Linkage, op_not};
use crate::src::compiler::machine_operator::StoreRepresentation;
use crate::src::compiler::turboshaft::deopt_data::{FrameStateData, FrameStateData_Iterator_, frame_state_data_instr};
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OpIndexIterator};
use crate::src::compiler::turboshaft::index::{Any, EagerFrameState, OpIndex, OptionalOpIndex, OptionalV, V, V_AnyOrNone};
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    AtomicRMWOp, AtomicWord32PairOp, BranchOp, CallOp, ChangeOp, CheckExceptionOp, CommentOp, ComparisonOp, ConstantOp,
    DeoptimizeIfOp, DeoptimizeOp, DidntThrowOp, EffectDimensions, EffectHandler, FloatBinopOp, FloatUnaryOp,
    FrameConstantOp, FrameStateOp, GotoOp, LoadOp, LoadOp_Kind, LoadTrustedPointerOp, OpEffects,
    OpMaskT_Simd128UnaryOp_9ce7, OpMaskT_TaggedBitcastOp_1095216660735_79, OpMaskT_WordBinopOp_8f79,
    OpMaskT_WordBinopOp_ea70, Operation, OperationT, OsrValueOp, OverflowCheckedBinopOp, OverflowCheckedUnaryOp,
    ParameterOp, PhiOp, ProjectionOp, RetainOp, ReturnOp, SelectOp, ShiftOp, ShouldSkipOperation, Simd128BinopOp,
    Simd128ConstantOp, Simd128ExtractLaneOp, Simd128LaneMemoryOp, Simd128LoadPairDeinterleaveOp,
    Simd128LoadTransformOp, Simd128MoveLaneOp, Simd128ReduceOp, Simd128ReplaceLaneOp, Simd128ShiftOp, Simd128ShuffleOp,
    Simd128SplatOp, Simd128TernaryOp, Simd128TestOp, Simd128UnaryOp, Simd256BinopOp, Simd256ConstantOp,
    Simd256LoadTransformOp, Simd256ShiftOp, Simd256SplatOp, Simd256TernaryOp, Simd256UnaryOp, StaticAssertOp, StoreOp,
    SwitchOp, SwitchOp_Case, TaggedBitcastOp, TailCallOp, TrapIfOp, TryChangeOp, WasmTrapOp, Word32PairBinopOp,
    Word64Add3Op, Word64AddSub128BinopOp, Word64MulWideOp, WordBinopOp, WordUnaryOp, atomic_rmw_op_bin_op,
    atomic_word32_pair_op_kind, change_op_assumption, change_op_kind, comparison_op_kind, constant_op_kind,
    float_binop_op_kind, float_unary_op_kind, frame_constant_op_kind, op_shl_Operation_ref, opcode, opcode_,
    overflow_checked_binop_op_kind, overflow_checked_unary_op_kind, shift_op_kind, simd128_binop_op_kind,
    simd128_extract_lane_op_kind, simd128_lane_memory_op_mode, simd128_reduce_op_kind, simd128_replace_lane_op_kind,
    simd128_shift_op_kind, simd128_shuffle_op_kind, simd128_splat_op_kind, simd128_ternary_op_kind,
    simd128_test_op_kind, simd128_unary_op_kind, simd256_binop_op_kind, simd256_shift_op_kind, simd256_splat_op_kind,
    simd256_ternary_op_kind, simd256_unary_op_kind, tagged_bitcast_op_kind, try_change_op_kind,
    turboshaft_input_count_39490, turboshaft_mask_4d841, turboshaft_mask_dc9b0, turboshaft_value_85f4c,
    turboshaft_value_bf85a, turboshaft_value_fdfc2, word32_pair_binop_op_kind, word64_add_sub128_binop_op_kind,
    word64_mul_wide_op_kind, word_binop_op_kind, word_unary_op_kind,
};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, WordRepresentation, op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable;
use crate::src::compiler::turboshaft::use_map::UseMap;
use crate::src::compiler::turboshaft::utils::{
    ShouldSkipOptimizationStep, multi_69c5, multi_7462, multi_Kind_RegisterRepresentation, multi_a9f8, op_eq,
    turboshaft_any_of_2aecf,
};
use crate::src::copies::base::logging::{CmpEQImpl_7eb8, CmpEQImpl_i32_f64, CmpGEImpl_i32_i32};
use crate::src::copies::lib::__algorithm::find::find_96d7;
use crate::src::copies::lib::__iterator::reverse_iterator::op_ne_OpIndexIterator_OpIndexIterator;
use crate::src::copies::lib::tuple::make_tuple_V_Any_V_Any;
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, deoptimize_reason};
use crate::src::execution::isolate::Isolate;
use crate::src::numbers::conversions::IsSmiDouble;
use crate::src::objects::smi::Smi;
use crate::src::roots::roots::{RootIndex, RootsTable, root_index};
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMap_u32_u32_Hash_u32_equal_to_u32, ZoneUnorderedMap_FrameStateInput_f2c2, ZoneVector,
    ZoneVector_pair_OpIndex_InstructionOperand, ZoneVector_pair_OpIndex_i32, ZoneVector_pair_i32_i32,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_iterator_ref_iterator_ref_929b3, raw_hash_set_c8d2, raw_hash_set_c8d2_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

impl InstructionSelector {
    pub unsafe fn ctor(
        this: *mut Self,
        mut zone: *mut Zone,
        node_count: usize,
        linkage: *mut Linkage,
        sequence: *mut InstructionSequence,
        schedule: *mut Graph,
        source_positions: *mut GrowingOpIndexSidetable<SourcePosition>,
        frame: *mut Frame,
        enable_switch_jump_table: InstructionSelector_EnableSwitchJumpTable,
        tick_counter: *mut TickCounter,
        broker: *mut JSHeapBroker,
        max_unoptimized_frame_height: *mut usize,
        max_pushed_argument_count: *mut usize,
        source_position_mode: InstructionSelector_SourcePositionMode,
        features: EnumSet<u32, u32>,
        enable_scheduling: InstructionSelector_EnableScheduling,
        enable_roots_relative_addressing: InstructionSelector_EnableRootsRelativeAddressing,
        trace_turbo: InstructionSelector_EnableTraceTurboJson,
        ensure_deterministic_nan: InstructionSelector_EnsureDeterministicNan,
    ) {
        *(this as *mut OperationMatcher) = OperationMatcher::new(schedule);
        (*this).zone_ = zone;
        (*this).linkage_ = linkage;
        (*this).sequence_ = sequence;
        (*this).source_positions_ = source_positions;
        (*this).source_position_mode_ = source_position_mode;
        (*this).features_ = features;
        (*this).schedule_ = schedule;
        (*this).current_block_ = std::ptr::null::<Block>();
        (*this).instructions_ = ZoneVector::<*mut Instruction>::new(zone);
        (*this).continuation_inputs_ = ZoneVector::<InstructionOperand>::new(InstructionSequence::zone(sequence));
        (*this).continuation_outputs_ = ZoneVector::<InstructionOperand>::new(InstructionSequence::zone(sequence));
        (*this).continuation_temps_ = ZoneVector::<InstructionOperand>::new(InstructionSequence::zone(sequence));
        BitVector::ctor_i32(&raw mut (*this).defined_, node_count as i32, zone);
        BitVector::ctor_i32(&raw mut (*this).used_, node_count as i32, zone);
        (*this).effect_level_ = ZoneVector::<i32>::new_usize_T_Zone_ptr(node_count, 0, zone);
        (*this).virtual_registers_ =
            ZoneVector::<i32>::new_usize_T_Zone_ptr(node_count, InstructionOperand::kInvalidVirtualRegister, zone);
        (*this).virtual_register_rename_ = ZoneVector::<i32>::new(zone);
        (*this).scheduler_ = std::ptr::null_mut::<InstructionScheduler>();
        (*this).enable_scheduling_ = enable_scheduling;
        (*this).enable_roots_relative_addressing_ = enable_roots_relative_addressing;
        (*this).enable_switch_jump_table_ = enable_switch_jump_table;
        ZoneUnorderedMap_FrameStateInput_f2c2::ctor_Zone_ptr(&raw mut (*this).state_values_cache_, zone, 0);
        (*this).frame_ = frame;
        (*this).instruction_selection_failed_ = false;
        (*this).instr_origins_ = ZoneVector_pair_i32_i32::new(InstructionSequence::zone(sequence));
        (*this).trace_turbo_ = trace_turbo;
        (*this).ensure_deterministic_nan_ = ensure_deterministic_nan;
        (*this).tick_counter_ = tick_counter;
        (*this).broker_ = broker;
        (*this).max_unoptimized_frame_height_ = max_unoptimized_frame_height;
        (*this).max_pushed_argument_count_ = max_pushed_argument_count;
        (*this).turboshaft_use_map_ = __Cr_optional_695cf::<UseMap, __optional_move_base_UseMap_0>::__Cr_new_5e35f();
        (*this).trapping_loads_to_remove_ =
            __Cr_optional_695cf::<BitVector, __optional_move_base_BitVector_0>::__Cr_new_c98c5();
        (*this).additional_trapping_instructions_ =
            __Cr_optional_695cf::<BitVector, __optional_move_base_BitVector_0>::__Cr_new_c98c5();
        (*this).node_count_ = node_count;
        (*this).phi_states_ = ZoneVector::<u8>::new(zone);
        (*this).params_to_decompress_ = ZoneVector_pair_OpIndex_i32::new(zone);
        (*this).param_instructions_start_ = -1;
        __Cr_optional_695cf::<UseMap, __optional_move_base_UseMap_0>::emplace_Graph_ref_Zone_ptr_ref_0(
            &raw mut (*this).turboshaft_use_map_,
            (*this).schedule_,
            &raw mut zone,
        );
        __Cr_optional_695cf::<BitVector, __optional_move_base_BitVector_0>::emplace_i32_Zone_ptr_ref_0(
            &raw mut (*this).trapping_loads_to_remove_,
            &mut (node_count as i32),
            &raw mut zone,
        );
        __Cr_optional_695cf::<BitVector, __optional_move_base_BitVector_0>::emplace_i32_Zone_ptr_ref_0(
            &raw mut (*this).additional_trapping_instructions_,
            &mut (node_count as i32),
            &raw mut zone,
        );
        ZoneVector::<*mut Instruction>::internal_reserve_usize_5e1d3(&raw mut (*this).instructions_, node_count);
        ZoneVector::<InstructionOperand>::internal_reserve_usize_5e1d3(&raw mut (*this).continuation_inputs_, 5);
        ZoneVector::<InstructionOperand>::internal_reserve_usize_5e1d3(&raw mut (*this).continuation_outputs_, 2);
        if (*this).trace_turbo_ {
            ZoneVector_pair_i32_i32::assign_pair_i32_i32_ref(
                &raw mut (*this).instr_origins_,
                node_count,
                &pair::<i32, i32>::__Cr_new_T_T_155_a811d(-1, 0),
            );
        }
    }

    /// Visit code for the entire graph with the included schedule.
    pub unsafe fn SelectInstructions(this: *mut Self) -> __Cr_optional_15d95<u8> {
        // Mark the inputs of all phis in loop headers as used.
        rt::local!(blocks, ZoneVector<*mut Block>);
        ZoneVector::<*mut Block>::internal_ctor_T_c54d3(blocks, Self::rpo_order(this, Self::schedule(this)));
        for at_1 in rt::each(ZoneVector::<*mut Block>::begin(blocks), ZoneVector::<*mut Block>::end(blocks)) {
            let block = *at_1 as *const Block;
            if !Self::IsLoopHeader(this, block) {
                continue;
            }
            let range_2 = Self::nodes(this, block);
            let mut begin_2 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_2);
            let end_2 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_2);
            while begin_2.op_ne(end_2) {
                'next: {
                    let node = begin_2.op_deref();
                    let phi = (*this).base.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<PhiOp, { OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(V_AnyOrNone::new_OpIndex(node));
                    if phi.is_null() {
                        break 'next;
                    }
                    // Mark all inputs as used.
                    let range_3 = OperationT::<PhiOp>::turboshaft_inputs_const_1f6ad(phi as *const OperationT<PhiOp>);
                    for input in rt::values(range_3.begin(), range_3.end()) {
                        Self::MarkAsUsed(this, input);
                    }
                }
                Graph_OpIndexIterator::op_inc(&raw mut begin_2);
            }
        }
        // Visit each basic block in post order.
        let range_4 = base_Reversed_T_104_4e1c9::<*mut Block>(blocks);
        let mut begin_4 = range_4.base_begin_const_9c209();
        let end_4 = range_4.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<*mut Block>(begin_4, end_4) {
            let block = *begin_4.__Cr_op_deref_const_71233() as *const Block;
            Self::VisitBlock(this, block);
            if Self::instruction_selection_failed(this) {
                return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(bailout_reason::kTurbofanCodeGenerationFailed);
            }
            reverse_iterator::<*mut *mut Block>::__Cr_op_inc_a5871(&raw mut begin_4);
        }
        // Schedule the selected instructions.
        if Self::UseInstructionScheduling(this) {
            (*this).scheduler_ =
                Zone::New_InstructionScheduler(Self::zone(this), Self::zone(this), Self::sequence(this));
        }
        for at_5 in rt::each(ZoneVector::<*mut Block>::begin(blocks), ZoneVector::<*mut Block>::end(blocks)) {
            let block = *at_5 as *const Block;
            let instruction_block =
                InstructionSequence::InstructionBlockAt(Self::sequence(this), Self::rpo_number(this, block));
            let mut i: usize = 0;
            while i < ZoneVector::<*mut PhiInstruction>::size(InstructionBlock::phis(instruction_block)) {
                Self::UpdateRenamesInPhi(this, InstructionBlock::PhiAt(instruction_block, i));
                i = i.wrapping_add(1);
            }
            let end = InstructionBlock::code_end(instruction_block) as usize;
            let mut start = InstructionBlock::code_start(instruction_block) as usize;
            Self::StartBlock(this, Self::rpo_number(this, block));
            if end != start {
                while {
                    let v_1 = start;
                    start = v_1.wrapping_sub(1);
                    v_1
                } > end.wrapping_add(1)
                {
                    Self::UpdateRenames(
                        this,
                        *ZoneVector::<*mut Instruction>::op_index(&raw mut (*this).instructions_, start),
                    );
                    Self::AddInstruction(
                        this,
                        *ZoneVector::<*mut Instruction>::op_index(&raw mut (*this).instructions_, start),
                    );
                }
                Self::UpdateRenames(
                    this,
                    *ZoneVector::<*mut Instruction>::op_index(&raw mut (*this).instructions_, end),
                );
            }
            let terminator = *ZoneVector::<*mut Instruction>::op_index(&raw mut (*this).instructions_, end);
            Self::EndBlock(this, Self::rpo_number(this, block), terminator);
        }
        __Cr_optional_15d95::<u8>::__Cr_new_nullopt_t_f03a1(nullopt)
    }

    pub unsafe fn StartBlock(this: *mut Self, rpo: RpoNumber) {
        if Self::UseInstructionScheduling(this) {
            InstructionScheduler::StartBlock((*this).scheduler_, rpo);
        } else {
            InstructionSequence::StartBlock(Self::sequence(this), rpo);
        }
    }

    pub unsafe fn EndBlock(this: *mut Self, rpo: RpoNumber, terminator: *mut Instruction) {
        if Self::UseInstructionScheduling(this) {
            InstructionScheduler::EndBlock((*this).scheduler_, rpo, terminator);
        } else {
            InstructionSequence::EndBlock_Instruction_ptr(Self::sequence(this), rpo, terminator);
        }
    }

    pub unsafe fn AddInstruction(this: *mut Self, instr: *mut Instruction) {
        if Self::UseInstructionScheduling(this) {
            InstructionScheduler::AddInstruction((*this).scheduler_, instr);
        } else {
            InstructionSequence::AddInstruction(Self::sequence(this), instr);
        }
    }

    // ===========================================================================
    // ============= Architecture-independent code emission methods. =============
    // ===========================================================================

    pub unsafe fn Emit_u32_InstructionOperand_usize_InstructionOperand(
        this: *mut Self,
        opcode: u32,
        mut output: InstructionOperand,
        temp_count: usize,
        temps: *mut InstructionOperand,
    ) -> *mut Instruction {
        let output_count = if output.IsInvalid() { 0i32 } else { 1i32 } as usize;
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            opcode,
            output_count,
            &raw mut output,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            temp_count,
            temps,
        )
    }

    pub unsafe fn Emit_u32_InstructionOperand_InstructionOperand_usize(
        this: *mut Self,
        opcode: u32,
        mut output: InstructionOperand,
        mut a: InstructionOperand,
        temp_count: usize,
        temps: *mut InstructionOperand,
    ) -> *mut Instruction {
        let output_count = if output.IsInvalid() { 0i32 } else { 1i32 } as usize;
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            opcode,
            output_count,
            &raw mut output,
            1,
            &raw mut a,
            temp_count,
            temps,
        )
    }

    pub unsafe fn compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
        this: *mut Self,
        opcode: u32,
        mut output: InstructionOperand,
        a: InstructionOperand,
        b: InstructionOperand,
        temp_count: usize,
        temps: *mut InstructionOperand,
    ) -> *mut Instruction {
        let output_count = if output.IsInvalid() { 0i32 } else { 1i32 } as usize;
        let mut inputs: [InstructionOperand; 2] = [a, b];
        let input_count: usize = rt::len(&raw const inputs);
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            opcode,
            output_count,
            &raw mut output,
            input_count,
            &raw mut inputs as *mut InstructionOperand,
            temp_count,
            temps,
        )
    }

    pub unsafe fn compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
        this: *mut Self,
        opcode: u32,
        mut output: InstructionOperand,
        a: InstructionOperand,
        b: InstructionOperand,
        c: InstructionOperand,
        temp_count: usize,
        temps: *mut InstructionOperand,
    ) -> *mut Instruction {
        let output_count = if output.IsInvalid() { 0i32 } else { 1i32 } as usize;
        let mut inputs: [InstructionOperand; 3] = [a, b, c];
        let input_count: usize = rt::len(&raw const inputs);
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            opcode,
            output_count,
            &raw mut output,
            input_count,
            &raw mut inputs as *mut InstructionOperand,
            temp_count,
            temps,
        )
    }

    pub unsafe fn compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_17446(
        this: *mut Self,
        opcode: u32,
        mut output: InstructionOperand,
        a: InstructionOperand,
        b: InstructionOperand,
        c: InstructionOperand,
        d: InstructionOperand,
        temp_count: usize,
        temps: *mut InstructionOperand,
    ) -> *mut Instruction {
        let output_count = if output.IsInvalid() { 0i32 } else { 1i32 } as usize;
        let mut inputs: [InstructionOperand; 4] = [a, b, c, d];
        let input_count: usize = rt::len(&raw const inputs);
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            opcode,
            output_count,
            &raw mut output,
            input_count,
            &raw mut inputs as *mut InstructionOperand,
            temp_count,
            temps,
        )
    }

    pub unsafe fn compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_e4b46(
        this: *mut Self,
        opcode: u32,
        mut output: InstructionOperand,
        a: InstructionOperand,
        b: InstructionOperand,
        c: InstructionOperand,
        d: InstructionOperand,
        e: InstructionOperand,
        temp_count: usize,
        temps: *mut InstructionOperand,
    ) -> *mut Instruction {
        let output_count = if output.IsInvalid() { 0i32 } else { 1i32 } as usize;
        let mut inputs: [InstructionOperand; 5] = [a, b, c, d, e];
        let input_count: usize = rt::len(&raw const inputs);
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            opcode,
            output_count,
            &raw mut output,
            input_count,
            &raw mut inputs as *mut InstructionOperand,
            temp_count,
            temps,
        )
    }

    pub unsafe fn compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_8496f(
        this: *mut Self,
        opcode: u32,
        mut output: InstructionOperand,
        a: InstructionOperand,
        b: InstructionOperand,
        c: InstructionOperand,
        d: InstructionOperand,
        e: InstructionOperand,
        f: InstructionOperand,
        temp_count: usize,
        temps: *mut InstructionOperand,
    ) -> *mut Instruction {
        let output_count = if output.IsInvalid() { 0i32 } else { 1i32 } as usize;
        let mut inputs: [InstructionOperand; 6] = [a, b, c, d, e, f];
        let input_count: usize = rt::len(&raw const inputs);
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            opcode,
            output_count,
            &raw mut output,
            input_count,
            &raw mut inputs as *mut InstructionOperand,
            temp_count,
            temps,
        )
    }

    pub unsafe fn compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_fbc04(
        this: *mut Self,
        opcode: u32,
        mut output: InstructionOperand,
        a: InstructionOperand,
        b: InstructionOperand,
        c: InstructionOperand,
        d: InstructionOperand,
        e: InstructionOperand,
        f: InstructionOperand,
        g: InstructionOperand,
        h: InstructionOperand,
        temp_count: usize,
        temps: *mut InstructionOperand,
    ) -> *mut Instruction {
        let output_count = if output.IsInvalid() { 0i32 } else { 1i32 } as usize;
        let mut inputs: [InstructionOperand; 8] = [a, b, c, d, e, f, g, h];
        let input_count: usize = rt::len(&raw const inputs);
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            opcode,
            output_count,
            &raw mut output,
            input_count,
            &raw mut inputs as *mut InstructionOperand,
            temp_count,
            temps,
        )
    }

    pub unsafe fn Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
        this: *mut Self,
        opcode: u32,
        output_count: usize,
        outputs: *mut InstructionOperand,
        input_count: usize,
        inputs: *mut InstructionOperand,
        temp_count: usize,
        temps: *mut InstructionOperand,
    ) -> *mut Instruction {
        if output_count >= Instruction::kMaxOutputCount
            || input_count >= Instruction::kMaxInputCount
            || temp_count >= Instruction::kMaxTempCount
        {
            Self::set_instruction_selection_failed(this);
            return std::ptr::null_mut::<Instruction>();
        }
        let instr = Instruction::New_usize(
            Self::instruction_zone(this),
            opcode,
            output_count,
            outputs,
            input_count,
            inputs,
            temp_count,
            temps,
        );
        Self::Emit(this, instr)
    }

    pub unsafe fn Emit(this: *mut Self, instr: *mut Instruction) -> *mut Instruction {
        ZoneVector::<*mut Instruction>::internal_push_back_T_8c5cf(&raw mut (*this).instructions_, &raw const instr);
        instr
    }

    /// Checks that node is in the current schedule block.
    pub unsafe fn InCurrentBlock(this: *const Self, node: OpIndex) -> bool {
        Self::block(this, Self::schedule(this), node) as *const Block == (*this).current_block_
    }

    // ===========================================================================
    // ============ Architecture-independent graph covering methods. =============
    // ===========================================================================

    /// Used in pattern matching during code generation.
    /// Check if {node} can be covered while generating code for the current
    /// instruction. A node can be covered if {user} holds its single use edge
    /// (directly or via an implicitly covered intermediate input), no previously
    /// selected instruction already requires {node}'s value in a register, the
    /// two are in the same basic block, and there are no side-effects in-between.
    /// The single-use, unused-register, and effect checks are crucial for
    /// soundness, even for pure nodes (since covering a pure node can in turn
    /// cover an effectful input).
    pub unsafe fn CanCover(this: *const Self, user: OpIndex, node: OpIndex) -> bool {
        // 1. Both {user} and {node} must be in the same basic block.
        if !Self::InCurrentBlock(this, node) {
            return false;
        }
        // 2. {node} must have a single static use edge in the graph and must not
        // already be marked as used by a previously selected instruction (e.g. via
        // address reassociation peeking through an intermediate operation). Check
        // this even for pure nodes, since covering a pure node can in turn cover an
        // effectful input such as a load.
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if !(*op).saturated_use_count.Is(1) || Self::IsReallyUsed(this, node) {
            return false;
        }
        // 3. If {node} produces effects, its effect level must match {user}'s.
        if EffectDimensions::bits(&Operation::Effects(op).produces) != 0
            && Self::GetEffectLevel(this, node) != (*this).current_effect_level_
        {
            return false;
        }
        // 4. {user} must hold that single use edge, either directly or through an
        // implicitly folded intermediate operation (e.g. TruncateWord64ToWord32,
        // bitwise and) that {user} can also cover.
        let user_op = (*this).base.Get(V_AnyOrNone::new_OpIndex(user));
        if contains_Vector_const_OpIndex_OpIndex(Operation::inputs(user_op), &raw const node) {
            return true;
        }
        let range_1 = Operation::inputs(user_op);
        for input in rt::values(range_1.begin(), range_1.end()) {
            if contains_Vector_const_OpIndex_OpIndex(
                Operation::inputs((*this).base.Get(V_AnyOrNone::new_OpIndex(input))),
                &raw const node,
            ) {
                return Self::CanCover(this, user, input);
            }
        }
        false
    }

    pub unsafe fn CanCoverTrappingLoad(this: *const Self, user: OpIndex, node: OpIndex) -> bool {
        let graph = Self::turboshaft_graph(this) as *const Graph;
        let mut next = Graph::NextIndex(graph, node);
        while next.valid() {
            if next.op_eq(user) {
                break;
            }
            let op = Graph::Get_const(graph, next);
            let effects = Operation::Effects(op);
            if effects.produces.control_flow() || effects.required_when_unused() {
                return false;
            }
            next = Graph::NextIndex(graph, next);
        }
        true
    }

    /// Used in pattern matching during code generation.
    /// This function checks that {node} and {user} are in the same basic block,
    /// and that {user} is the only user of {node} in this basic block.  This
    /// check guarantees that there are no users of {node} scheduled between
    /// {node} and {user}, and thus we can select a single instruction for both
    /// nodes, if such an instruction exists. This check can be used for example
    /// when selecting instructions for:
    ///   n = Int32Add(a, b)
    ///   c = Word32Compare(n, 0, cond)
    ///   Branch(c, true_label, false_label)
    /// Here we can generate a flag-setting add instruction, even if the add has
    /// uses in other basic blocks, since the flag-setting add instruction will
    /// still generate the result of the addition and not just set the flags.
    /// However, if we had uses of the add in the same basic block, we could have:
    ///   n = Int32Add(a, b)
    ///   o = OtherOp(n, ...)
    ///   c = Word32Compare(n, 0, cond)
    ///   Branch(c, true_label, false_label)
    /// where we cannot select the add and the compare together.  If we were to
    /// select a flag-setting add instruction for Word32Compare and Int32Add while
    /// visiting Word32Compare, we would then have to select an instruction for
    /// OtherOp *afterwards*, which means we would attempt to use the result of
    /// the add before we have defined it.
    pub unsafe fn IsOnlyUserOfNodeInSameBlock(this: *const Self, user: OpIndex, node: OpIndex) -> bool {
        let bb_user = Self::block(this, Self::schedule(this), user);
        let bb_node = Self::block(this, Self::schedule(this), node);
        if bb_user != bb_node {
            return false;
        }
        let node_op = Graph::Get(Self::turboshaft_graph(this), node) as *const Operation;
        if (*node_op).saturated_use_count.Is(1) {
            return true;
        }
        let range_1 = Self::turboshaft_uses(this, node);
        for use_ in rt::values(range_1.begin(), range_1.end()) {
            if use_.op_eq(user) {
                continue;
            }
            if Self::block(this, Self::schedule(this), use_) == bb_user {
                return false;
            }
        }
        true
    }

    pub unsafe fn FindProjection(this: *mut Self, node: OpIndex, projection_index: usize) -> OptionalOpIndex {
        let graph = Self::turboshaft_graph(this) as *const Graph;
        // Projections are always emitted right after the operation.
        let mut next = Graph::NextIndex(graph, node);
        'outer: while next.valid() {
            'next: {
                let projection = Operation::turboshaft_TryCast_const_1024_c504d::<
                    ProjectionOp,
                    { OperationT::<ProjectionOp>::turboshaft_opcode_f33da },
                >(Graph::Get_const(graph, next));
                if projection.is_null() {
                    break 'outer;
                }
                if (*projection).base.base.base.saturated_use_count.Is(0) {
                    break 'next;
                }
                if (*projection).index as usize == projection_index {
                    return OptionalOpIndex::new_OpIndex(next);
                }
            }
            next = Graph::NextIndex(graph, next);
        }
        OptionalOpIndex::new_OpIndex(OpIndex::Invalid())
    }

    pub unsafe fn UpdateRenames(this: *mut Self, instruction: *mut Instruction) {
        let mut i: usize = 0;
        while i < Instruction::InputCount(instruction) {
            Self::TryRename(this, Instruction::InputAt(instruction, i));
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn UpdateRenamesInPhi(this: *mut Self, phi: *mut PhiInstruction) {
        let mut i: usize = 0;
        while i < ZoneVector::<i32>::size(PhiInstruction::operands(phi)) {
            let vreg = *ZoneVector::<i32>::op_index_const(PhiInstruction::operands(phi), i);
            let renamed = Self::GetRename(this, vreg);
            if vreg != renamed {
                PhiInstruction::RenameInput(phi, i, renamed);
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn GetRename(this: *mut Self, virtual_register: i32) -> i32 {
        let mut rename = virtual_register;
        loop {
            if rename as usize >= ZoneVector::<i32>::size(&raw const (*this).virtual_register_rename_) {
                break;
            }
            let next = *ZoneVector::<i32>::op_index(&raw mut (*this).virtual_register_rename_, rename as usize);
            if next == InstructionOperand::kInvalidVirtualRegister {
                break;
            }
            rename = next;
        }
        rename
    }

    pub unsafe fn TryRename(this: *mut Self, op: *mut InstructionOperand) {
        if !(*op).IsUnallocated() {
            return;
        }
        let unalloc = UnallocatedOperand::compiler_cast_InstructionOperand_ptr_cb71e(op);
        let vreg = (*unalloc).virtual_register();
        let rename = Self::GetRename(this, vreg);
        if rename != vreg {
            *unalloc = UnallocatedOperand::new_UnallocatedOperand_ref(*unalloc, rename);
        }
    }

    pub unsafe fn SetRename(this: *mut Self, node: OpIndex, rename: OpIndex) {
        let vreg = Self::GetVirtualRegister(this, node);
        if vreg as usize >= ZoneVector::<i32>::size(&raw const (*this).virtual_register_rename_) {
            let invalid = InstructionOperand::kInvalidVirtualRegister;
            ZoneVector::<i32>::resize_T(
                &raw mut (*this).virtual_register_rename_,
                vreg.wrapping_add(1) as usize,
                &raw const invalid,
            );
        }
        *ZoneVector::<i32>::op_index(&raw mut (*this).virtual_register_rename_, vreg as usize) =
            Self::GetVirtualRegister(this, rename);
    }

    pub unsafe fn GetVirtualRegister(this: *mut Self, node: OpIndex) -> i32 {
        let id = node.id() as usize;
        let mut virtual_register = *ZoneVector::<i32>::op_index(&raw mut (*this).virtual_registers_, id);
        if virtual_register == InstructionOperand::kInvalidVirtualRegister {
            virtual_register = InstructionSequence::NextVirtualRegister(Self::sequence(this));
            *ZoneVector::<i32>::op_index(&raw mut (*this).virtual_registers_, id) = virtual_register;
        }
        virtual_register
    }

    pub unsafe fn GetVirtualRegistersForTesting(ret: *mut map_u32_i32, this: *const Self) {
        map_u32_i32::ctor(ret);
        let _virtual_registers = rt::guard(ret);
        let mut n: usize = 0;
        while n < ZoneVector::<i32>::size(&raw const (*this).virtual_registers_) {
            if *ZoneVector::<i32>::op_index_const(&raw const (*this).virtual_registers_, n)
                != InstructionOperand::kInvalidVirtualRegister
            {
                let id = n as u32;
                map_u32_i32::__Cr_insert_T_1195_73e39(
                    ret,
                    &mut __Cr_make_pair_T_T_525_a8df9::<u32, i32>(
                        id,
                        *ZoneVector::<i32>::op_index_const(&raw const (*this).virtual_registers_, n),
                    ),
                );
            }
            n = n.wrapping_add(1);
        }
        core::mem::forget(_virtual_registers);
    }

    /// Checks if {node} was already defined, and therefore code was already
    /// generated for it.
    pub unsafe fn IsDefined(this: *const Self, node: OpIndex) -> bool {
        BitVector::Contains(&raw const (*this).defined_, node.id() as i32)
    }

    /// Inform the instruction selection that {node} was just defined.
    pub unsafe fn MarkAsDefined(this: *mut Self, node: OpIndex) {
        BitVector::Add(&raw mut (*this).defined_, node.id() as i32);
    }

    /// Checks if {node} has any uses, and therefore code has to be generated for
    /// it. Always returns {true} if the node has effect IsRequiredWhenUnused.
    pub unsafe fn IsUsed(this: *const Self, node: OpIndex) -> bool {
        if !ShouldSkipOptimizationStep() && ShouldSkipOperation((*this).base.Get(V_AnyOrNone::new_OpIndex(node))) {
            return false;
        }
        if Operation::IsRequiredWhenUnused((*this).base.Get(V_AnyOrNone::new_OpIndex(node))) {
            return true;
        }
        BitVector::Contains(&raw const (*this).used_, node.id() as i32)
    }

    /// Checks if {node} has any uses, and therefore code has to be generated for
    /// it. Ignores the IsRequiredWhenUnused effect.
    pub unsafe fn IsReallyUsed(this: *const Self, node: OpIndex) -> bool {
        if !ShouldSkipOptimizationStep() && ShouldSkipOperation((*this).base.Get(V_AnyOrNone::new_OpIndex(node))) {
            return false;
        }
        BitVector::Contains(&raw const (*this).used_, node.id() as i32)
    }

    /// Inform the instruction selection that {node} has at least one use and we
    /// will need to generate code for it.
    pub unsafe fn MarkAsUsed(this: *mut Self, node: OpIndex) {
        BitVector::Add(&raw mut (*this).used_, node.id() as i32);
    }

    /// Gets the effect level of {node}.
    pub unsafe fn GetEffectLevel(this: *const Self, node: OpIndex) -> i32 {
        let id = node.id() as usize;
        *ZoneVector::<i32>::op_index_const(&raw const (*this).effect_level_, id)
    }

    /// Gets the effect level of {node}, appropriately adjusted based on
    /// continuation flags if the node is a branch.
    pub unsafe fn GetEffectLevel_FlagsContinuation_ptr(
        this: *const Self,
        node: OpIndex,
        cont: *mut FlagsContinuation,
    ) -> i32 {
        if FlagsContinuation::IsBranch(cont) {
            Self::GetEffectLevel(
                this,
                Self::block_terminator(this, Self::PredecessorAt(this, FlagsContinuation::true_block(cont), 0)),
            )
        } else {
            Self::GetEffectLevel(this, node)
        }
    }

    /// Sets the effect level of {node}.
    pub unsafe fn SetEffectLevel(this: *mut Self, node: OpIndex, effect_level: i32) {
        let id = node.id() as usize;
        *ZoneVector::<i32>::op_index(&raw mut (*this).effect_level_, id) = effect_level;
    }

    /// Check if we can generate loads and stores of ExternalConstants relative
    /// to the roots register.
    pub unsafe fn CanAddressRelativeToRootsRegister(this: *const Self, reference: *const ExternalReference) -> bool {
        // There are two things to consider here:
        // 1. enable_roots_relative_addressing_: Can we address everything on the heap
        //    through the root register, i.e. are root-relative addresses to arbitrary
        //    addresses guaranteed not to change between code generation and
        //    execution?
        if (*this).enable_roots_relative_addressing_ {
            return true;
        }
        // 2. IsAddressableThroughRootRegister: Is the target address guaranteed to
        //    have a fixed root-relative offset? If so, we can ignore 1.
        let this_root_relative_offset_is_constant =
            MacroAssemblerBase::IsAddressableThroughRootRegister(Self::isolate(this), reference);
        this_root_relative_offset_is_constant
    }

    /// Inform the register allocation of the representation of the unallocated
    /// operand {op}.
    pub unsafe fn MarkAsRepresentation_InstructionOperand_ref(
        this: *mut Self,
        rep: MachineRepresentation,
        op: *const InstructionOperand,
    ) {
        let unalloc = UnallocatedOperand::cast_InstructionOperand_ref(op);
        InstructionSequence::MarkAsRepresentation(Self::sequence(this), rep, unalloc.virtual_register());
    }

    /// Inform the register allocation of the representation of the value produced
    /// by {node}.
    pub unsafe fn MarkAsRepresentation(this: *mut Self, rep: MachineRepresentation, node: OpIndex) {
        InstructionSequence::MarkAsRepresentation(Self::sequence(this), rep, Self::GetVirtualRegister(this, node));
    }
}

pub unsafe fn OperandForDeopt(
    isolate: *mut Isolate,
    g: *mut OperandGenerator,
    input: OpIndex,
    kind: FrameStateInputKind,
    rep: MachineRepresentation,
) -> InstructionOperand {
    if rep == machine_representation::kNone {
        return OperandGenerator::TempImmediate(g, FrameStateDescriptor::kImpossibleValue);
    }
    let op = Graph::Get((*g).turboshaft_graph(), input) as *const Operation;
    let constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(op);
    if !constant.is_null() {
        match (*constant).kind {
            constant_op_kind::kWord32
            | constant_op_kind::kWord64
            | constant_op_kind::kSmi
            | constant_op_kind::kFloat32
            | constant_op_kind::kFloat64 => return OperandGenerator::UseImmediate_OpIndex(g, input),
            constant_op_kind::kNumber => {
                if rep == machine_representation::kWord32 {
                    let d = Float64::get_scalar(&ConstantOp::number(constant));
                    let smi = Smi::FromInt(rt::f64_to_i32(d));
                    let _cmp = CmpEQImpl_i32_f64(smi.value(), d);
                    rt::check!(_cmp, V8_Fatal, c"smi.value() == d");
                    return OperandGenerator::UseImmediate(g, smi.base.ptr() as i32);
                }
                return OperandGenerator::UseImmediate_OpIndex(g, input);
            }
            constant_op_kind::kHeapObject
            | constant_op_kind::kCompressedHeapObject
            | constant_op_kind::kTrustedHeapObject => {
                if !CanBeTaggedOrCompressedPointer(rep) {
                    // If we have inconsistent static and dynamic types, e.g. if we
                    // smi-check a string, we can get here with a heap object that
                    // says it is a smi. In that case, we return an invalid instruction
                    // operand, which will be interpreted as an optimized-out value.

                    // TODO(jarin) Ideally, we should turn the current instruction
                    // into an abort (we should never execute it).
                    return InstructionOperand::new();
                }
                let object = ConstantOp::handle(constant);
                let mut root_index: RootIndex = 0;
                if RootsTable::IsRootHandle_HeapObject(Isolate::roots_table(isolate), object, &raw mut root_index)
                    && root_index == root_index::kOptimizedOut
                {
                    // For an optimized-out object we return an invalid instruction
                    // operand, so that we take the fast path for optimized-out values.
                    return InstructionOperand::new();
                }
                return OperandGenerator::UseImmediate_OpIndex(g, input);
            }
            _ => {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
        }
    } else {
        let bitcast = Operation::turboshaft_TryCast_const_1024_ea395::<
            TaggedBitcastOp,
            { turboshaft_mask_dc9b0 },
            { OpMaskT_TaggedBitcastOp_1095216660735_79::turboshaft_value_f8001 },
        >(op);
        if !bitcast.is_null() {
            let bitcast_input = (*g).base.Get(V_AnyOrNone::new_OpIndex(TaggedBitcastOp::input(bitcast)));
            let cst = Operation::turboshaft_TryCast_const_1024_ea395::<
                ConstantOp,
                { turboshaft_mask_dc9b0 },
                { turboshaft_value_fdfc2 },
            >(bitcast_input);
            if !cst.is_null() {
                return OperandGenerator::UseImmediate(g, ConstantOp::word32(cst) as i32);
            } else if Is64()
                && Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_dc9b0 }, { turboshaft_value_bf85a }>(
                    bitcast_input,
                )
            {
                if rep == machine_representation::kWord32 {
                    return OperandGenerator::UseImmediate(
                        g,
                        ConstantOp::word32(Operation::Cast_const::<ConstantOp>(bitcast_input)) as i32,
                    );
                } else {
                    return OperandGenerator::UseImmediate64(
                        g,
                        ConstantOp::word64(Operation::Cast_const::<ConstantOp>(bitcast_input)) as isize,
                    );
                }
            }
        }
    }
    match kind {
        frame_state_input_kind::kStackSlot => return OperandGenerator::UseUniqueSlot(g, input),
        frame_state_input_kind::kAny => {
            // Currently deopts "wrap" other operations, so the deopt's inputs
            // are potentially needed until the end of the deoptimising code.
            return OperandGenerator::UseAnyAtEnd(g, input);
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub type ObjectType = i32;
pub mod object_type {
    pub const kRegularObject: i32 = 0;
    pub const kStringConcat: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftStateObjectDeduplicator {
    pub next_id_: u32,
    pub objects_ids_mapping_: ZoneAbslFlatHashMap_u32_u32_Hash_u32_equal_to_u32,
    pub string_ids_mapping_: ZoneAbslFlatHashMap_u32_u32_Hash_u32_equal_to_u32,
}

impl rt::Destroy for TurboshaftStateObjectDeduplicator {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurboshaftStateObjectDeduplicator) { TurboshaftStateObjectDeduplicator::dtor(this) }
}

impl TurboshaftStateObjectDeduplicator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashMap_u32_u32_Hash_u32_equal_to_u32::internal_dtor_c4253(&raw mut (*this).string_ids_mapping_);
        ZoneAbslFlatHashMap_u32_u32_Hash_u32_equal_to_u32::internal_dtor_c4253(&raw mut (*this).objects_ids_mapping_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).next_id_ = 0;
        ZoneAbslFlatHashMap_u32_u32_Hash_u32_equal_to_u32::internal_ctor_Zone_ptr_usize_6c854(
            &raw mut (*this).objects_ids_mapping_,
            zone,
            0,
        );
        ZoneAbslFlatHashMap_u32_u32_Hash_u32_equal_to_u32::internal_ctor_Zone_ptr_usize_6c854(
            &raw mut (*this).string_ids_mapping_,
            zone,
            0,
        );
    }

    pub const kNotDuplicated: usize = usize::MAX;

    #[inline]
    pub unsafe fn GetObjectId(this: *mut Self, old_id: u32, type_: ObjectType) -> usize {
        let ids_map = Self::GetMapForType(this, type_);
        let it = raw_hash_set_c8d2::container_internal_find_u32_u32_ref_3509_dd700(
            &raw mut (*ids_map).base.base.base,
            &raw const old_id,
        );
        if container_internal_op_eq_iterator_ref_iterator_ref_929b3::<
            FlatHashMapPolicy<u32, u32>,
            Hash<u32>,
            __Cr_equal_to_7c429<u32>,
            pair<u32, u32>,
            map_slot_type<u32, u32>,
        >(
            &raw const it, &raw_hash_set_c8d2::end::<map_slot_type<u32, u32>>(&raw mut (*ids_map).base.base.base)
        ) {
            return Self::kNotDuplicated;
        }
        (*raw_hash_set_c8d2_iterator::op_arrow(&raw const it)).second as usize
    }

    #[inline]
    pub unsafe fn InsertObject(this: *mut Self, old_id: u32, type_: ObjectType) -> usize {
        let ids_map = Self::GetMapForType(this, type_);
        let new_id = (*this).next_id_;
        (*this).next_id_ = new_id.wrapping_add(1);
        raw_hash_set_c8d2::insert_pair_u32_u32_ref(
            &raw mut (*ids_map).base.base.base,
            &mut pair::<u32, u32>::__Cr_new_T_T_155_a811d(old_id, new_id),
        );
        new_id as usize
    }

    #[inline]
    pub unsafe fn InsertDummyForArgumentsElements(this: *mut Self) {
        (*this).next_id_ = (*this).next_id_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn GetMapForType(
        this: *mut Self,
        type_: ObjectType,
    ) -> *mut ZoneAbslFlatHashMap_u32_u32_Hash_u32_equal_to_u32 {
        match type_ {
            object_type::kRegularObject => return &raw mut (*this).objects_ids_mapping_,
            object_type::kStringConcat => return &raw mut (*this).string_ids_mapping_,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelector_CachedStateValues {
    pub inputs_: ZoneVector<InstructionOperand>,
    pub values_: StateValueList_Slice,
}

pub unsafe fn AddOperandToStateValueDescriptor(
    selector: *mut InstructionSelector,
    values: *mut StateValueList,
    inputs: *mut ZoneVector<InstructionOperand>,
    g: *mut OperandGenerator,
    deduplicator: *mut TurboshaftStateObjectDeduplicator,
    it: *mut FrameStateData_Iterator_,
    kind: FrameStateInputKind,
    zone: *mut Zone,
) -> usize {
    match FrameStateData_Iterator_::current_instr(it) {
        frame_state_data_instr::kUnusedRegister => {
            FrameStateData_Iterator_::ConsumeUnusedRegister(it);
            StateValueList::PushOptimizedOut(values, 1);
            return 0;
        }
        frame_state_data_instr::kInput => {
            let mut type_ = MachineType::new();
            let mut input = OpIndex::new();
            FrameStateData_Iterator_::ConsumeInput(it, &raw mut type_, &raw mut input);
            let op = (*selector).base.Get(V_AnyOrNone::new_OpIndex(input));
            if op_eq_MaybeRegisterRepresentation(
                (*Operation::outputs_rep(op).op_index(0)).base,
                RegisterRepresentation::Word64().base,
            ) && type_.representation() == machine_representation::kWord32
            {
                // 64 to 32-bit conversion is implicit in turboshaft.
                // TODO(nicohartmann@): Fix this once we have explicit truncations.
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            let instr_op =
                OperandForDeopt(InstructionSelector::isolate(selector), g, input, kind, type_.representation());
            if instr_op.kind() == InstructionOperand::INVALID {
                // Invalid operand means the value is impossible or optimized-out.
                StateValueList::PushOptimizedOut(values, 1);
                return 0;
            } else {
                ZoneVector::<InstructionOperand>::internal_push_back_T_8c5cf(inputs, &raw const instr_op);
                StateValueList::PushPlain(values, type_);
                return 1;
            }
        }
        frame_state_data_instr::kDematerializedObject => {
            let mut obj_id: u32 = 0;
            let mut field_count: u32 = 0;
            FrameStateData_Iterator_::ConsumeDematerializedObject(it, &raw mut obj_id, &raw mut field_count);
            let mut id =
                TurboshaftStateObjectDeduplicator::GetObjectId(deduplicator, obj_id, object_type::kRegularObject);
            if id == TurboshaftStateObjectDeduplicator::kNotDuplicated {
                id = TurboshaftStateObjectDeduplicator::InsertObject(deduplicator, obj_id, object_type::kRegularObject);
                let mut entries: usize = 0;
                let nested = StateValueList::PushRecursiveField(values, zone, id);
                let mut i: u32 = 0;
                while i < field_count {
                    entries = entries.wrapping_add(AddOperandToStateValueDescriptor(
                        selector,
                        nested,
                        inputs,
                        g,
                        deduplicator,
                        it,
                        kind,
                        zone,
                    ));
                    i = i.wrapping_add(1);
                }
                return entries;
            } else {
                // Deoptimizer counts duplicate objects for the running id, so we have
                // to push the input again.
                TurboshaftStateObjectDeduplicator::InsertObject(deduplicator, obj_id, object_type::kRegularObject);
                StateValueList::PushDuplicate(values, id);
                return 0;
            }
        }
        frame_state_data_instr::kDematerializedObjectReference => {
            let mut obj_id: u32 = 0;
            FrameStateData_Iterator_::ConsumeDematerializedObjectReference(it, &raw mut obj_id);
            let mut id =
                TurboshaftStateObjectDeduplicator::GetObjectId(deduplicator, obj_id, object_type::kRegularObject);
            // Deoptimizer counts duplicate objects for the running id, so we have
            // to push the input again.
            TurboshaftStateObjectDeduplicator::InsertObject(deduplicator, obj_id, object_type::kRegularObject);
            StateValueList::PushDuplicate(values, id);
            return 0;
        }
        frame_state_data_instr::kDematerializedStringConcat => {
            let mut obj_id: u32 = 0;
            FrameStateData_Iterator_::ConsumeDematerializedStringConcat(it, &raw mut obj_id);
            let mut id =
                TurboshaftStateObjectDeduplicator::GetObjectId(deduplicator, obj_id, object_type::kStringConcat);
            if id == TurboshaftStateObjectDeduplicator::kNotDuplicated {
                id = TurboshaftStateObjectDeduplicator::InsertObject(deduplicator, obj_id, object_type::kStringConcat);
                let nested = StateValueList::PushStringConcat(values, zone, id);
                let mut entries: usize = 0;
                for _ in 0..AddOperandToStateValueDescriptor_kInputCount as u32 {
                    entries = entries.wrapping_add(AddOperandToStateValueDescriptor(
                        selector,
                        nested,
                        inputs,
                        g,
                        deduplicator,
                        it,
                        kind,
                        zone,
                    ));
                }
                return entries;
            } else {
                // Deoptimizer counts duplicate objects for the running id, so we have
                // to push the input again.
                TurboshaftStateObjectDeduplicator::InsertObject(deduplicator, obj_id, object_type::kStringConcat);
                StateValueList::PushDuplicate(values, id);
                return 0;
            }
        }
        frame_state_data_instr::kDematerializedStringConcatReference => {
            let mut obj_id: u32 = 0;
            FrameStateData_Iterator_::ConsumeDematerializedStringConcatReference(it, &raw mut obj_id);
            let mut id =
                TurboshaftStateObjectDeduplicator::GetObjectId(deduplicator, obj_id, object_type::kStringConcat);
            // Deoptimizer counts duplicate objects for the running id, so we have
            // to push the input again.
            TurboshaftStateObjectDeduplicator::InsertObject(deduplicator, obj_id, object_type::kStringConcat);
            StateValueList::PushDuplicate(values, id);
            return 0;
        }
        frame_state_data_instr::kArgumentsElements => {
            let mut type_: CreateArgumentsType = 0;
            FrameStateData_Iterator_::ConsumeArgumentsElements(it, &raw mut type_);
            StateValueList::PushArgumentsElements(values, type_);
            // The elements backing store of an arguments object participates in the
            // duplicate object counting, but can itself never appear duplicated.
            TurboshaftStateObjectDeduplicator::InsertDummyForArgumentsElements(deduplicator);
            return 0;
        }
        frame_state_data_instr::kArgumentsLength => {
            FrameStateData_Iterator_::ConsumeArgumentsLength(it);
            StateValueList::PushArgumentsLength(values);
            return 0;
        }
        frame_state_data_instr::kRestLength => {
            FrameStateData_Iterator_::ConsumeRestLength(it);
            StateValueList::PushRestLength(values);
            return 0;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub const AddOperandToStateValueDescriptor_kInputCount: i32 = 1 + 1;

impl InstructionSelector {
    /// Returns the number of instruction operands added to inputs.
    pub unsafe fn AddInputsToFrameStateDescriptor(
        this: *mut Self,
        descriptor: *mut FrameStateDescriptor,
        state_node: OpIndex,
        g: *mut OperandGenerator,
        deduplicator: *mut TurboshaftStateObjectDeduplicator,
        inputs: *mut ZoneVector<InstructionOperand>,
        kind: FrameStateInputKind,
        zone: *mut Zone,
    ) -> usize {
        let state = Operation::Cast::<FrameStateOp>(Graph::Get(Self::schedule(this), state_node));
        let mut it = FrameStateData::iterator((*state).data, FrameStateOp::state_values(state));
        let mut entries: usize = 0;
        // initial_size is only used for debug.
        if !FrameStateDescriptor::outer_state(descriptor).is_null() {
            entries = entries.wrapping_add(Self::AddInputsToFrameStateDescriptor(
                this,
                FrameStateDescriptor::outer_state(descriptor),
                FrameStateOp::parent_frame_state(state).base,
                g,
                deduplicator,
                inputs,
                kind,
                zone,
            ));
        }
        let values_descriptor = FrameStateDescriptor::GetStateValueDescriptors(descriptor);
        StateValueList::ReserveSize(values_descriptor, FrameStateDescriptor::GetSize(descriptor));
        // Function
        if FrameStateDescriptor::HasClosure(descriptor) {
            entries = entries.wrapping_add(AddOperandToStateValueDescriptor(
                this,
                values_descriptor,
                inputs,
                g,
                deduplicator,
                &raw mut it,
                frame_state_input_kind::kStackSlot,
                zone,
            ));
        } else {
            // Advance the iterator either way.
            let mut unused_type = MachineType::new();
            let mut unused_input = OpIndex::new();
            FrameStateData_Iterator_::ConsumeInput(&raw mut it, &raw mut unused_type, &raw mut unused_input);
        }
        // Parameters
        let mut i: usize = 0;
        while i < FrameStateDescriptor::parameters_count(descriptor) as usize {
            entries = entries.wrapping_add(AddOperandToStateValueDescriptor(
                this,
                values_descriptor,
                inputs,
                g,
                deduplicator,
                &raw mut it,
                kind,
                zone,
            ));
            i = i.wrapping_add(1);
        }
        // Context
        if FrameStateDescriptor::HasContext(descriptor) {
            entries = entries.wrapping_add(AddOperandToStateValueDescriptor(
                this,
                values_descriptor,
                inputs,
                g,
                deduplicator,
                &raw mut it,
                frame_state_input_kind::kStackSlot,
                zone,
            ));
        } else {
            // Advance the iterator either way.
            let mut unused_type = MachineType::new();
            let mut unused_input = OpIndex::new();
            FrameStateData_Iterator_::ConsumeInput(&raw mut it, &raw mut unused_type, &raw mut unused_input);
        }
        // Locals
        let mut i: usize = 0;
        while i < FrameStateDescriptor::locals_count(descriptor) {
            entries = entries.wrapping_add(AddOperandToStateValueDescriptor(
                this,
                values_descriptor,
                inputs,
                g,
                deduplicator,
                &raw mut it,
                kind,
                zone,
            ));
            i = i.wrapping_add(1);
        }
        // Stack
        let mut i: usize = 0;
        while i < FrameStateDescriptor::stack_count(descriptor) {
            entries = entries.wrapping_add(AddOperandToStateValueDescriptor(
                this,
                values_descriptor,
                inputs,
                g,
                deduplicator,
                &raw mut it,
                kind,
                zone,
            ));
            i = i.wrapping_add(1);
        }
        entries
    }

    /// [0-3] operand instructions with no output, uses labels for true and false
    /// blocks of the continuation.
    pub unsafe fn EmitWithContinuation(this: *mut Self, opcode: u32, cont: *mut FlagsContinuation) -> *mut Instruction {
        Self::compiler_EmitWithContinuation_u32_usize_InstructionOperand_ptr_usize_Instruct_0803d(
            this,
            opcode,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            cont,
        )
    }

    pub unsafe fn EmitWithContinuation_u32_InstructionOperand_FlagsContinuation_ptr(
        this: *mut Self,
        opcode: u32,
        mut a: InstructionOperand,
        cont: *mut FlagsContinuation,
    ) -> *mut Instruction {
        Self::compiler_EmitWithContinuation_u32_usize_InstructionOperand_ptr_usize_Instruct_0803d(
            this,
            opcode,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            1,
            &raw mut a,
            cont,
        )
    }

    pub unsafe fn EmitWithContinuation_u32_InstructionOperand_InstructionOperand_Flags(
        this: *mut Self,
        opcode: u32,
        a: InstructionOperand,
        b: InstructionOperand,
        cont: *mut FlagsContinuation,
    ) -> *mut Instruction {
        let mut inputs: [InstructionOperand; 2] = [a, b];
        Self::compiler_EmitWithContinuation_u32_usize_InstructionOperand_ptr_usize_Instruct_0803d(
            this,
            opcode,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            rt::len(&raw const inputs),
            &raw mut inputs as *mut InstructionOperand,
            cont,
        )
    }

    pub unsafe fn EmitWithContinuation_u32_InstructionOperand_InstructionOperand_Instr(
        this: *mut Self,
        opcode: u32,
        a: InstructionOperand,
        b: InstructionOperand,
        c: InstructionOperand,
        cont: *mut FlagsContinuation,
    ) -> *mut Instruction {
        let mut inputs: [InstructionOperand; 3] = [a, b, c];
        Self::compiler_EmitWithContinuation_u32_usize_InstructionOperand_ptr_usize_Instruct_0803d(
            this,
            opcode,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            rt::len(&raw const inputs),
            &raw mut inputs as *mut InstructionOperand,
            cont,
        )
    }

    pub unsafe fn compiler_EmitWithContinuation_u32_usize_InstructionOperand_ptr_usize_Instruct_0803d(
        this: *mut Self,
        opcode: u32,
        output_count: usize,
        outputs: *mut InstructionOperand,
        input_count: usize,
        inputs: *mut InstructionOperand,
        cont: *mut FlagsContinuation,
    ) -> *mut Instruction {
        Self::compiler_EmitWithContinuation_u32_usize_InstructionOperand_ptr_usize_Instruct_391ab(
            this,
            opcode,
            output_count,
            outputs,
            input_count,
            inputs,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            cont,
        )
    }

    pub unsafe fn compiler_EmitWithContinuation_u32_usize_InstructionOperand_ptr_usize_Instruct_391ab(
        this: *mut Self,
        mut opcode: u32,
        output_count: usize,
        outputs: *mut InstructionOperand,
        input_count: usize,
        inputs: *mut InstructionOperand,
        temp_count: usize,
        temps: *mut InstructionOperand,
        cont: *mut FlagsContinuation,
    ) -> *mut Instruction {
        let mut g = OperandGenerator::new(this);
        opcode = FlagsContinuation::Encode(cont, opcode);
        ZoneVector::<InstructionOperand>::internal_resize_usize_2138a(&raw mut (*this).continuation_inputs_, 0);
        for i in 0..input_count {
            ZoneVector::<InstructionOperand>::internal_push_back_T_8c5cf(
                &raw mut (*this).continuation_inputs_,
                inputs.add(i),
            );
        }
        ZoneVector::<InstructionOperand>::internal_resize_usize_2138a(&raw mut (*this).continuation_outputs_, 0);
        for i in 0..output_count {
            ZoneVector::<InstructionOperand>::internal_push_back_T_8c5cf(
                &raw mut (*this).continuation_outputs_,
                outputs.add(i),
            );
        }
        ZoneVector::<InstructionOperand>::internal_resize_usize_2138a(&raw mut (*this).continuation_temps_, 0);
        for i in 0..temp_count {
            ZoneVector::<InstructionOperand>::internal_push_back_T_8c5cf(
                &raw mut (*this).continuation_temps_,
                temps.add(i),
            );
        }
        if FlagsContinuation::IsBranch(cont) || FlagsContinuation::IsConditionalBranch(cont) {
            ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                &raw mut (*this).continuation_inputs_,
                &mut OperandGenerator::Label(&raw mut g, FlagsContinuation::true_block(cont)),
            );
            ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                &raw mut (*this).continuation_inputs_,
                &mut OperandGenerator::Label(&raw mut g, FlagsContinuation::false_block(cont)),
            );
        } else if FlagsContinuation::IsDeoptimize(cont) {
            let immediate_args_count: i32 = 0;
            opcode |= BitField_i32_23_2::base_encode_i32_4bdc3::<
                { BitField_i32_23_2::base_kMax_31ec6 },
                { base_kShift_ac8b2 },
            >(immediate_args_count)
                | BitField_i32_25_7::base_encode_i32_4bdc3::<
                    { BitField_i32_25_7::base_kMax_ba96d },
                    { base_kShift_65137 },
                >(input_count as i32);
            Self::AppendDeoptimizeArguments(
                this,
                &raw mut (*this).continuation_inputs_,
                FlagsContinuation::reason(cont),
                FlagsContinuation::node_id(cont),
                FlagsContinuation::feedback(cont),
                FlagsContinuation::frame_state(cont),
                deoptimize_kind::kEager,
            );
        } else if FlagsContinuation::IsSet(cont) {
            ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                &raw mut (*this).continuation_outputs_,
                &mut OperandGenerator::DefineAsRegister(&raw mut g, FlagsContinuation::result(cont)),
            );
        } else if FlagsContinuation::IsSelect(cont) {
            // The {Select} should put one of two values into the output register,
            // depending on the result of the condition. The two result values are in
            // the last two input slots, the {false_value} in {input_count - 2}, and the
            // true_value in {input_count - 1}. The other inputs are used for the
            // condition.
            Self::AddOutputToSelectContinuation(
                this,
                &raw mut g,
                (input_count as i32).wrapping_sub(2),
                FlagsContinuation::result(cont),
            );
        } else if FlagsContinuation::IsTrap(cont) || FlagsContinuation::IsConditionalTrap(cont) {
            let trap_id = FlagsContinuation::trap_id(cont);
            ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                &raw mut (*this).continuation_inputs_,
                &mut OperandGenerator::UseImmediate(&raw mut g, trap_id),
            );
        }
        let emit_inputs_size = ZoneVector::<InstructionOperand>::size(&raw const (*this).continuation_inputs_);
        let emit_inputs: *mut InstructionOperand = if emit_inputs_size != 0 {
            ZoneVector::<InstructionOperand>::front(&raw mut (*this).continuation_inputs_)
        } else {
            std::ptr::null_mut::<InstructionOperand>()
        };
        let emit_outputs_size = ZoneVector::<InstructionOperand>::size(&raw const (*this).continuation_outputs_);
        let emit_outputs: *mut InstructionOperand = if emit_outputs_size != 0 {
            ZoneVector::<InstructionOperand>::front(&raw mut (*this).continuation_outputs_)
        } else {
            std::ptr::null_mut::<InstructionOperand>()
        };
        let emit_temps_size = ZoneVector::<InstructionOperand>::size(&raw const (*this).continuation_temps_);
        let emit_temps: *mut InstructionOperand = if emit_temps_size != 0 {
            ZoneVector::<InstructionOperand>::front(&raw mut (*this).continuation_temps_)
        } else {
            std::ptr::null_mut::<InstructionOperand>()
        };
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            opcode,
            emit_outputs_size,
            emit_outputs,
            emit_inputs_size,
            emit_inputs,
            emit_temps_size,
            emit_temps,
        )
    }

    /// TODO(manoskouk): Consider adding LoadTrustedPointer.
    pub unsafe fn IsTrappingLoad(this: *const Self, node: OpIndex) -> bool {
        if (*(*this).base.Get(V_AnyOrNone::new_OpIndex(node))).opcode == opcode::kSimd128LoadTransform {
            return true;
        }
        if (*(*this).base.Get(V_AnyOrNone::new_OpIndex(node))).opcode == opcode::kSimd256LoadTransform {
            return true;
        }
        if !Self::IsLoadOrLoadImmutable(this, node) {
            return false;
        }
        {
            rt::local!(t_1, InstructionSelector_LoadView);
            InstructionSelector_LoadView::ctor(t_1, (*this).schedule_, node);
            InstructionSelector_LoadView::is_trapping(t_1)
        }
    }

    pub unsafe fn AppendDeoptimizeArguments(
        this: *mut Self,
        args: *mut ZoneVector<InstructionOperand>,
        reason: DeoptimizeReason,
        node_id: u32,
        feedback: *const FeedbackSource,
        frame_state: OpIndex,
        kind: DeoptimizeKind,
    ) {
        let mut g = OperandGenerator::new(this);
        let descriptor = Self::GetFrameStateDescriptor(this, frame_state);
        let state_id = InstructionSequence::AddDeoptimizationEntry(
            Self::sequence(this),
            descriptor,
            kind,
            reason,
            node_id,
            feedback,
        );
        ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
            args,
            &mut OperandGenerator::TempImmediate(&raw mut g, state_id),
        );
        rt::local!(deduplicator, TurboshaftStateObjectDeduplicator);
        TurboshaftStateObjectDeduplicator::ctor(deduplicator, Self::instruction_zone(this));
        let _deduplicator = rt::guard(deduplicator);
        Self::AddInputsToFrameStateDescriptor(
            this,
            descriptor,
            frame_state,
            &raw mut g,
            deduplicator,
            args,
            frame_state_input_kind::kAny,
            Self::instruction_zone(this),
        );
    }
}

/// An internal helper class for generating the operands to calls.
/// TODO(bmeurer): Get rid of the CallBuffer business and make
/// InstructionSelector::VisitCall platform independent instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuffer {
    pub descriptor: *const CallDescriptor,
    pub frame_state_descriptor: *mut FrameStateDescriptor,
    pub output_nodes: ZoneVector<PushParameter>,
    pub outputs: ZoneVector<InstructionOperand>,
    pub instruction_args: ZoneVector<InstructionOperand>,
    pub pushed_nodes: ZoneVector<PushParameter>,
}

impl CallBuffer {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        call_descriptor: *const CallDescriptor,
        frame_state: *mut FrameStateDescriptor,
    ) {
        (*this).descriptor = call_descriptor;
        (*this).frame_state_descriptor = frame_state;
        (*this).output_nodes = ZoneVector::<PushParameter>::new(zone);
        (*this).outputs = ZoneVector::<InstructionOperand>::new(zone);
        (*this).instruction_args = ZoneVector::<InstructionOperand>::new(zone);
        (*this).pushed_nodes = ZoneVector::<PushParameter>::new(zone);
        ZoneVector::<PushParameter>::internal_reserve_usize_5e1d3(
            &raw mut (*this).output_nodes,
            CallDescriptor::ReturnCount(call_descriptor),
        );
        ZoneVector::<InstructionOperand>::internal_reserve_usize_5e1d3(
            &raw mut (*this).outputs,
            CallDescriptor::ReturnCount(call_descriptor),
        );
        ZoneVector::<PushParameter>::internal_reserve_usize_5e1d3(
            &raw mut (*this).pushed_nodes,
            Self::input_count(this),
        );
        ZoneVector::<InstructionOperand>::internal_reserve_usize_5e1d3(
            &raw mut (*this).instruction_args,
            Self::input_count(this).wrapping_add(Self::frame_state_value_count(this)),
        );
    }

    #[inline]
    pub unsafe fn input_count(this: *const Self) -> usize { CallDescriptor::InputCount((*this).descriptor) }

    #[inline]
    pub unsafe fn frame_state_value_count(this: *const Self) -> usize {
        // Include deopt id.
        if (*this).frame_state_descriptor.is_null() {
            0
        } else {
            FrameStateDescriptor::GetTotalSize((*this).frame_state_descriptor).wrapping_add(1)
        }
    }
}

impl InstructionSelector {
    /// Initialize the call buffer with the InstructionOperands, nodes, etc,
    /// corresponding
    /// to the inputs and outputs of the call.
    /// {call_code_immediate} to generate immediate operands to calls of code.
    /// {call_address_immediate} to generate immediate operands to address calls.
    /// TODO(bmeurer): Get rid of the CallBuffer business and make
    /// InstructionSelector::VisitCall platform independent instead.
    pub unsafe fn InitializeCallBuffer(
        this: *mut Self,
        node: OpIndex,
        buffer: *mut CallBuffer,
        flags: Flags<u32, u32>,
        callee: OpIndex,
        frame_state_opt: OptionalOpIndex,
        arguments: base_Vector_d161b<OpIndex>,
        return_count: i32,
        stack_param_delta: i32,
    ) {
        let mut g = OperandGenerator::new(this);
        let ret_count = CallDescriptor::ReturnCount((*buffer).descriptor);
        let is_tail_call = base_op_and_T_T_26ac5(flags, Self::kCallTail).to_u32() != 0;
        if ret_count > 0 {
            // Collect the projections that represent multiple outputs from this call.
            if ret_count == 1 {
                let result = PushParameter::new(node, CallDescriptor::GetReturnLocation((*buffer).descriptor, 0));
                ZoneVector::<PushParameter>::internal_push_back_T_8c5cf(
                    &raw mut (*buffer).output_nodes,
                    &raw const result,
                );
            } else {
                ZoneVector::<PushParameter>::internal_resize_usize_3ee3e(&raw mut (*buffer).output_nodes, ret_count);
                for i in 0..ret_count {
                    let mut location = CallDescriptor::GetReturnLocation((*buffer).descriptor, i);
                    PushParameter::compiler_op_assign_PushParameter_ref_d5559(
                        ZoneVector::<PushParameter>::op_index(&raw mut (*buffer).output_nodes, i),
                        &mut PushParameter::new(OpIndex::new(), location),
                    );
                }
                let range_1 = Self::turboshaft_uses(this, node);
                for call_use in rt::values(range_1.begin(), range_1.end()) {
                    let use_op = (*this).base.Get(V_AnyOrNone::new_OpIndex(call_use));
                    if Operation::turboshaft_Is_const_1005_d8ecd::<
                        { OperationT::<DidntThrowOp>::turboshaft_opcode_2ed47 },
                    >(use_op)
                    {
                        let range_2 = Self::turboshaft_uses(this, call_use);
                        for use_ in rt::values(range_2.begin(), range_2.end()) {
                            let projection = (*this).base.Cast::<ProjectionOp>(V_AnyOrNone::new_OpIndex(use_));
                            let mut index = (*projection).index as usize;
                            (*ZoneVector::<PushParameter>::op_index(&raw mut (*buffer).output_nodes, index)).node =
                                use_;
                        }
                    }
                }
                Frame::EnsureReturnSlots((*this).frame_, CallDescriptor::ReturnSlotCount((*buffer).descriptor) as i32);
            }
            // Filter out the outputs that aren't live because no projection uses them.
            let outputs_needed_by_framestate: usize = if (*buffer).frame_state_descriptor.is_null() {
                0
            } else {
                FrameStateDescriptor::state_combine((*buffer).frame_state_descriptor).ConsumedOutputCount()
            };
            let mut i: usize = 0;
            while i < ZoneVector::<PushParameter>::size(&raw const (*buffer).output_nodes) {
                'next: {
                    let output_is_live =
                        (*ZoneVector::<PushParameter>::op_index(&raw mut (*buffer).output_nodes, i)).node.valid()
                            || i < outputs_needed_by_framestate;
                    if output_is_live {
                        let mut location =
                            (*ZoneVector::<PushParameter>::op_index(&raw mut (*buffer).output_nodes, i)).location;
                        let mut rep = location.GetType().representation();
                        let output = (*ZoneVector::<PushParameter>::op_index(&raw mut (*buffer).output_nodes, i)).node;
                        let mut is_wasm_tagged_return = false;
                        if !is_tail_call
                            && CallDescriptor::IsAnyWasmFunctionCall((*buffer).descriptor)
                            && location.GetType().op_eq(MachineType::AnyTagged())
                            && output.valid()
                        {
                            let mut out_rep = RegisterRepresentation::new();
                            if ZoneVector::<PushParameter>::size(&raw const (*buffer).output_nodes) == 1 {
                                let range_3 = Self::turboshaft_uses(this, output);
                                for call_use in rt::values(range_3.begin(), range_3.end()) {
                                    let didnt_throw = Operation::turboshaft_TryCast_const_1024_c504d::<
                                        DidntThrowOp,
                                        { OperationT::<DidntThrowOp>::turboshaft_opcode_2ed47 },
                                    >(
                                        (*this).base.Get(V_AnyOrNone::new_OpIndex(call_use))
                                    );
                                    if !didnt_throw.is_null() {
                                        if Self::IsReallyUsed(this, call_use) {
                                            is_wasm_tagged_return = true;
                                            out_rep = *DidntThrowOp::outputs_rep(didnt_throw).op_index(0);
                                        }
                                        break;
                                    }
                                }
                            } else if Self::IsReallyUsed(this, output) {
                                is_wasm_tagged_return = true;
                                out_rep = (*(*this).base.Cast::<ProjectionOp>(V_AnyOrNone::new_OpIndex(output))).rep;
                            }
                            if is_wasm_tagged_return {
                                if op_eq_MaybeRegisterRepresentation(
                                    out_rep.base,
                                    RegisterRepresentation::Compressed().base,
                                ) {
                                    rep = machine_representation::kCompressed;
                                } else {
                                    (*ZoneVector::<PushParameter>::op_index(&raw mut (*buffer).output_nodes, i))
                                        .needs_decompression = true;
                                }
                            }
                        }
                        let mut op: InstructionOperand = if !output.valid() {
                            OperandGenerator::TempLocation(&raw mut g, location)
                        } else {
                            OperandGenerator::DefineAsLocation(&raw mut g, output, location)
                        };
                        Self::MarkAsRepresentation_InstructionOperand_ref(this, rep, &raw const op);
                        // Caller frame slots are defined later via Peek in VisitCall.
                        if !UnallocatedOperand::cast_InstructionOperand_ref(&raw const op).HasFixedSlotPolicy() {
                            if is_wasm_tagged_return {
                                let temp_op = OperandGenerator::TempLocation(&raw mut g, location);
                                Self::MarkAsRepresentation_InstructionOperand_ref(
                                    this,
                                    location.GetType().representation(),
                                    &raw const temp_op,
                                );
                                ZoneVector::<InstructionOperand>::internal_push_back_T_8c5cf(
                                    &raw mut (*buffer).outputs,
                                    &raw const temp_op,
                                );
                                (*ZoneVector::<PushParameter>::op_index(&raw mut (*buffer).output_nodes, i)).op =
                                    if location.IsRegister() {
                                        OperandGenerator::UseRegisterForVreg(
                                            &raw mut g,
                                            UnallocatedOperand::cast_InstructionOperand_ref(&raw const temp_op)
                                                .virtual_register(),
                                        )
                                    } else {
                                        temp_op
                                    };
                                break 'next;
                            }
                            ZoneVector::<InstructionOperand>::internal_push_back_T_8c5cf(
                                &raw mut (*buffer).outputs,
                                &raw const op,
                            );
                            (*ZoneVector::<PushParameter>::op_index(&raw mut (*buffer).output_nodes, i)).node =
                                OpIndex::new();
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        // The first argument is always the callee code.
        let call_code_immediate = base_op_and_T_T_26ac5(flags, Self::kCallCodeImmediate).to_u32() != 0;
        let call_address_immediate = base_op_and_T_T_26ac5(flags, Self::kCallAddressImmediate).to_u32() != 0;
        let call_use_fixed_target_reg = base_op_and_T_T_26ac5(flags, Self::kCallFixedTargetRegister).to_u32() != 0;
        let mut deopt_kind = deoptimize_kind::kLazy;
        match CallDescriptor::kind((*buffer).descriptor) {
            CallDescriptor::kCallCodeObject => {
                ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                    &raw mut (*buffer).instruction_args,
                    &mut if call_code_immediate && Self::IsHeapConstant(this, callee) {
                        OperandGenerator::UseImmediate_OpIndex(&raw mut g, callee)
                    } else if call_use_fixed_target_reg {
                        OperandGenerator::UseFixed(&raw mut g, callee, kJavaScriptCallCodeStartRegister)
                    } else {
                        OperandGenerator::UseRegister(&raw mut g, callee)
                    },
                );
            }
            CallDescriptor::kCallAddress => {
                // TODO(ahaas): Rename kLazyAfterFastCall and similarly called fields on
                // the isolate to reflect that they are used for every direct call to C++
                // and not just for fast API calls.
                deopt_kind = deoptimize_kind::kLazyAfterFastCall;
                ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                    &raw mut (*buffer).instruction_args,
                    &mut if call_address_immediate && Self::IsExternalConstant(this, callee) {
                        OperandGenerator::UseImmediate_OpIndex(&raw mut g, callee)
                    } else if call_use_fixed_target_reg {
                        OperandGenerator::UseFixed(&raw mut g, callee, kJavaScriptCallCodeStartRegister)
                    } else {
                        OperandGenerator::UseRegister(&raw mut g, callee)
                    },
                );
            }
            CallDescriptor::kCallWasmCapiFunction
            | CallDescriptor::kCallWasmFunction
            | CallDescriptor::kCallWasmFunctionIndirect
            | CallDescriptor::kCallWasmImportWrapper => {
                ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                    &raw mut (*buffer).instruction_args,
                    &mut if call_address_immediate && Self::IsRelocatableWasmConstant(this, callee) {
                        OperandGenerator::UseImmediate_OpIndex(&raw mut g, callee)
                    } else if call_use_fixed_target_reg {
                        OperandGenerator::UseFixed(&raw mut g, callee, kJavaScriptCallCodeStartRegister)
                    } else {
                        OperandGenerator::UseRegister(&raw mut g, callee)
                    },
                );
            }
            CallDescriptor::kResumeWasmContinuation => {
                ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                    &raw mut (*buffer).instruction_args,
                    &mut OperandGenerator::UseRegister(&raw mut g, callee),
                );
            }
            CallDescriptor::kCallBuiltinPointer => {
                // The common case for builtin pointers is to have the target in a
                // register. If we have a constant, we use a register anyway to simplify
                // related code.
                let mut location = CallDescriptor::GetInputLocation((*buffer).descriptor, 0);
                let location_is_fixed_register = location.IsRegister() && !location.IsAnyRegister();
                // If earlier phases specified a particular register, don't override
                // their choice.
                let mut op: InstructionOperand = if location_is_fixed_register {
                    OperandGenerator::UseLocation(&raw mut g, callee, location)
                } else if call_use_fixed_target_reg {
                    OperandGenerator::UseFixed(&raw mut g, callee, kJavaScriptCallCodeStartRegister)
                } else {
                    OperandGenerator::UseRegister(&raw mut g, callee)
                };
                ZoneVector::<InstructionOperand>::internal_push_back_T_8c5cf(
                    &raw mut (*buffer).instruction_args,
                    &raw const op,
                );
            }
            CallDescriptor::kCallJSFunction => 'switch: {
                if Self::IsHeapConstant(this, callee) {
                    ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                        &raw mut (*buffer).instruction_args,
                        &mut OperandGenerator::UseImmediate_OpIndex(&raw mut g, callee),
                    );
                    break 'switch;
                }
                ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                    &raw mut (*buffer).instruction_args,
                    &mut OperandGenerator::UseLocation(
                        &raw mut g,
                        callee,
                        CallDescriptor::GetInputLocation((*buffer).descriptor, 0),
                    ),
                );
            }
            _ => {}
        }
        // If the call needs a frame state, we insert the state information as
        // follows (n is the number of value inputs to the frame state):
        // arg 1               : deoptimization id.
        // arg 2 - arg (n + 2) : value inputs to the frame state.
        let mut frame_state_entries: usize = 0;
        // frame_state_entries is only used for debug.
        if !(*buffer).frame_state_descriptor.is_null() {
            let mut frame_state = frame_state_opt.value();
            // If it was a syntactic tail call we need to drop the current frame and
            // all the frames on top of it that are either inlined extra arguments
            // or a tail caller frame.
            if is_tail_call {
                frame_state = FrameStateOp::parent_frame_state(
                    (*this).base.Cast::<FrameStateOp>(V_AnyOrNone::new_OpIndex(frame_state)),
                )
                .base;
                (*buffer).frame_state_descriptor = FrameStateDescriptor::outer_state((*buffer).frame_state_descriptor);
                while !(*buffer).frame_state_descriptor.is_null()
                    && FrameStateDescriptor::type_((*buffer).frame_state_descriptor)
                        == frame_state_type::kInlinedExtraArguments
                {
                    frame_state = FrameStateOp::parent_frame_state(
                        (*this).base.Cast::<FrameStateOp>(V_AnyOrNone::new_OpIndex(frame_state)),
                    )
                    .base;
                    (*buffer).frame_state_descriptor =
                        FrameStateDescriptor::outer_state((*buffer).frame_state_descriptor);
                }
            }
            let state_id = InstructionSequence::AddDeoptimizationEntry(
                Self::sequence(this),
                (*buffer).frame_state_descriptor,
                deopt_kind,
                deoptimize_reason::kUnknown,
                node.id(),
                &FeedbackSource::new(),
            );
            ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                &raw mut (*buffer).instruction_args,
                &mut OperandGenerator::TempImmediate(&raw mut g, state_id),
            );
            rt::local!(deduplicator, TurboshaftStateObjectDeduplicator);
            TurboshaftStateObjectDeduplicator::ctor(deduplicator, Self::instruction_zone(this));
            let _deduplicator = rt::guard(deduplicator);
            frame_state_entries = 1usize.wrapping_add(Self::AddInputsToFrameStateDescriptor(
                this,
                (*buffer).frame_state_descriptor,
                frame_state,
                &raw mut g,
                deduplicator,
                &raw mut (*buffer).instruction_args,
                frame_state_input_kind::kStackSlot,
                Self::instruction_zone(this),
            ));
        }
        let input_count = CallBuffer::input_count(buffer);
        // Split the arguments into pushed_nodes and instruction_args. Pushed
        // arguments require an explicit push instruction before the call and do
        // not appear as arguments to the call. Everything else ends up
        // as an InstructionOperand argument to the call.
        let mut iter = arguments.begin();
        let mut pushed_count: usize = 0;
        let mut index: usize = 1;
        while index < input_count {
            let mut location = CallDescriptor::GetInputLocation((*buffer).descriptor, index);
            if is_tail_call {
                location = LinkageLocation::ConvertToTailCallerLocation(location, stack_param_delta);
            }
            let mut op = OperandGenerator::UseLocation(&raw mut g, *iter, location);
            let unallocated = UnallocatedOperand::cast_InstructionOperand_ref(&raw const op);
            if unallocated.HasFixedSlotPolicy() && !is_tail_call {
                let stack_index = unallocated.fixed_slot_index().wrapping_neg().wrapping_sub(1);
                // This can insert empty slots before stack_index and will insert enough
                // slots after stack_index to store the parameter.
                if stack_index as usize >= ZoneVector::<PushParameter>::size(&raw const (*buffer).pushed_nodes) {
                    let num_slots = location.GetSizeInPointers();
                    ZoneVector::<PushParameter>::internal_resize_usize_3ee3e(
                        &raw mut (*buffer).pushed_nodes,
                        stack_index.wrapping_add(num_slots) as usize,
                    );
                }
                let param = PushParameter::new(*iter, location);
                PushParameter::compiler_op_assign_PushParameter_ref_4c88d(
                    ZoneVector::<PushParameter>::op_index(&raw mut (*buffer).pushed_nodes, stack_index as usize),
                    &raw const param,
                );
                pushed_count = pushed_count.wrapping_add(1);
            } else {
                if location.IsNullRegister() {
                    Self::EmitMoveFPRToParam(this, &raw mut op, location);
                }
                ZoneVector::<InstructionOperand>::internal_push_back_T_8c5cf(
                    &raw mut (*buffer).instruction_args,
                    &raw const op,
                );
            }
            iter = iter.add(1);
            index = index.wrapping_add(1);
        }
        if is_tail_call && stack_param_delta != 0 {
            // For tail calls that change the size of their parameter list and keep
            // their return address on the stack, move the return address to just above
            // the parameters.
            let saved_return_location = LinkageLocation::ForSavedCallerReturnAddress();
            let return_address = OperandGenerator::UsePointerLocation(
                &raw mut g,
                LinkageLocation::ConvertToTailCallerLocation(saved_return_location, stack_param_delta),
                saved_return_location,
            );
            ZoneVector::<InstructionOperand>::internal_push_back_T_8c5cf(
                &raw mut (*buffer).instruction_args,
                &raw const return_address,
            );
        }
    }

    pub unsafe fn UpdateSourcePosition(this: *mut Self, instruction: *mut Instruction, node: OpIndex) {
        InstructionSequence::SetSourcePosition(
            Self::sequence(this),
            instruction,
            *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                (*this).source_positions_,
                node,
            ),
        );
    }

    pub unsafe fn IsSourcePositionUsed(this: *mut Self, node: OpIndex) -> bool {
        if (*this).source_position_mode_ == Self::kAllSourcePositions {
            return true;
        }
        let operation = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        // DidntThrow is where the actual call is generated.
        if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<DidntThrowOp>::turboshaft_opcode_2ed47 }>(
            operation,
        ) {
            return true;
        }
        let load = Operation::turboshaft_TryCast_const_1024_c504d::<
            LoadOp,
            { OperationT::<LoadOp>::turboshaft_opcode_52898 },
        >(operation);
        if !load.is_null() {
            return (*load).kind.with_trap_handler();
        }
        let load = Operation::turboshaft_TryCast_const_1024_c504d::<
            LoadTrustedPointerOp,
            { OperationT::<LoadTrustedPointerOp>::turboshaft_opcode_b729a },
        >(operation);
        if !load.is_null() {
            return (*load).kind.with_trap_handler();
        }
        let store = Operation::turboshaft_TryCast_const_1024_c504d::<
            StoreOp,
            { OperationT::<StoreOp>::turboshaft_opcode_41cbd },
        >(operation);
        if !store.is_null() {
            return (*store).kind.with_trap_handler();
        }
        if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<TrapIfOp>::turboshaft_opcode_4498f }>(operation) {
            return true;
        }
        if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<WasmTrapOp>::turboshaft_opcode_56ff0 }>(operation)
        {
            return true;
        }
        let rmw = Operation::turboshaft_TryCast_const_1024_c504d::<
            AtomicRMWOp,
            { OperationT::<AtomicRMWOp>::turboshaft_opcode_41155 },
        >(operation);
        if !rmw.is_null() {
            return (*rmw).memory_access_kind == memory_access_kind::kTrapping;
        }
        let lt = Operation::turboshaft_TryCast_const_1024_c504d::<
            Simd128LoadTransformOp,
            { OperationT::<Simd128LoadTransformOp>::turboshaft_opcode_61530 },
        >(operation);
        if !lt.is_null() {
            return (*lt).load_kind.with_trap_handler();
        }
        let lt = Operation::turboshaft_TryCast_const_1024_c504d::<
            Simd256LoadTransformOp,
            { OperationT::<Simd256LoadTransformOp>::turboshaft_opcode_62435 },
        >(operation);
        if !lt.is_null() {
            return (*lt).load_kind.with_trap_handler();
        }
        let lm = Operation::turboshaft_TryCast_const_1024_c504d::<
            Simd128LaneMemoryOp,
            { OperationT::<Simd128LaneMemoryOp>::turboshaft_opcode_b90c7 },
        >(operation);
        if !lm.is_null() {
            return (*lm).kind.with_trap_handler();
        }
        let dl = Operation::turboshaft_TryCast_const_1024_c504d::<
            Simd128LoadPairDeinterleaveOp,
            { OperationT::<Simd128LoadPairDeinterleaveOp>::turboshaft_opcode_7db2d },
        >(operation);
        if !dl.is_null() {
            return (*dl).load_kind.with_trap_handler();
        }
        if BitVector::Contains(
            __Cr_optional_695cf::<BitVector, __optional_move_base_BitVector_0>::__Cr_op_arrow_92809(
                &raw mut (*this).additional_trapping_instructions_,
            ),
            node.id() as i32,
        ) {
            return true;
        }
        false
    }

    pub unsafe fn IsCommutative(this: *const Self, node: OpIndex) -> bool {
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let word_binop = Operation::turboshaft_TryCast_const_1024_c504d::<
            WordBinopOp,
            { OperationT::<WordBinopOp>::turboshaft_opcode_1c39e },
        >(op);
        if !word_binop.is_null() {
            return WordBinopOp::IsCommutative((*word_binop).kind);
        } else {
            let overflow_binop = Operation::turboshaft_TryCast_const_1024_c504d::<
                OverflowCheckedBinopOp,
                { OperationT::<OverflowCheckedBinopOp>::turboshaft_opcode_9a481 },
            >(op);
            if !overflow_binop.is_null() {
                return OverflowCheckedBinopOp::IsCommutative((*overflow_binop).kind);
            } else {
                let float_binop = Operation::turboshaft_TryCast_const_1024_c504d::<
                    FloatBinopOp,
                    { OperationT::<FloatBinopOp>::turboshaft_opcode_573f2 },
                >(op);
                if !float_binop.is_null() {
                    return !(*this).ensure_deterministic_nan_ && FloatBinopOp::IsCommutative((*float_binop).kind);
                } else {
                    let comparison = Operation::turboshaft_TryCast_const_1024_c504d::<
                        ComparisonOp,
                        { OperationT::<ComparisonOp>::turboshaft_opcode_3c93f },
                    >(op);
                    if !comparison.is_null() {
                        return ComparisonOp::IsCommutative((*comparison).kind);
                    }
                }
            }
        }
        false
    }
}

pub unsafe fn increment_effect_level_for_node(selector: *mut InstructionSelector, node: OpIndex) -> bool {
    // We need to increment the effect level if the operation consumes any of the
    // dimensions of the {kTurboshaftEffectLevelMask}.
    let op = (*selector).base.Get(V_AnyOrNone::new_OpIndex(node));
    if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<RetainOp>::turboshaft_opcode_06ce1 }>(op) {
        // Retain has CanWrite effect so that it's not reordered before the last
        // read it protects, but it shouldn't increment the effect level, since
        // doing a Load(x) after a Retain(x) is safe as long as there is not call
        // (or something that can trigger GC) in between Retain(x) and Load(x), and
        // if there were, then this call would increment the effect level, which
        // would prevent covering in the ISEL.
        return false;
    }
    {
        let mut t_2 = rt::room!(OpEffects);
        Operation::Effects(op).can_write() || {
            t_2 = Operation::Effects(op);
            t_2.can_allocate()
        }
    }
}

impl InstructionSelector {
    // ===========================================================================
    // ============= Architecture-specific graph covering methods. ===============
    // ===========================================================================

    /// Visit nodes in the given block and generate code.
    pub unsafe fn VisitBlock(this: *mut Self, block: *const Block) {
        (*this).current_block_ = block;
        let mut current_num_instructions = InstructionSelector_VisitBlock_Lambda_1461 { this_: this };
        let current_block_end = InstructionSelector_VisitBlock_Lambda_1461::call(&raw const current_num_instructions);
        let mut effect_level: i32 = 0;
        let range_1 = Self::nodes(this, block);
        let mut begin_1 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let node = begin_1.op_deref();
            Self::SetEffectLevel(this, node, effect_level);
            if increment_effect_level_for_node(this, node) {
                effect_level = effect_level.wrapping_add(1);
            }
            Graph_OpIndexIterator::op_inc(&raw mut begin_1);
        }
        // We visit the control first, then the nodes in the block, so the block's
        // control input should be on the same effect level as the last node.
        let terminator = Self::block_terminator(this, block);
        if terminator.valid() {
            Self::SetEffectLevel(this, terminator, effect_level);
            (*this).current_effect_level_ = effect_level;
        }
        let FinishEmittedInstructions = InstructionSelector_VisitBlock_Lambda_1482 {
            this_: this,
            current_num_instructions: &raw mut current_num_instructions,
        };
        // Generate code for the block control "top down", but schedule the code
        // "bottom up".
        Self::VisitControl(this, block);
        if !InstructionSelector_VisitBlock_Lambda_1482::call(
            &raw const FinishEmittedInstructions,
            Self::block_terminator(this, block),
            current_block_end,
        ) {
            return;
        }
        // Visit code in reverse control flow order, because architecture-specific
        // matching may cover more than one node at a time.
        let range_2 = base_Reversed_T_112_9e7f9::<Graph_OpIndexIterator>(&Self::nodes(this, block));
        let mut begin_2 =
            iterator_range::<reverse_iterator<Graph_OpIndexIterator>>::base_begin_const_1eae7(&raw const range_2);
        let end_2 = iterator_range::<reverse_iterator<Graph_OpIndexIterator>>::base_end_const_5cd47(&raw const range_2);
        while op_ne_OpIndexIterator_OpIndexIterator(begin_2, end_2) {
            let node = begin_2.__Cr_op_deref_const_cc376();
            let current_node_end =
                InstructionSelector_VisitBlock_Lambda_1461::call(&raw const current_num_instructions);
            if BitVector::Contains(
                __Cr_optional_695cf::<BitVector, __optional_move_base_BitVector_0>::__Cr_op_arrow_92809(
                    &raw mut (*this).trapping_loads_to_remove_,
                ),
                node.id() as i32,
            ) && !Self::IsReallyUsed(this, node)
            {
                Self::MarkAsDefined(this, node);
            }
            if !Self::IsUsed(this, node) {
                // Skip nodes that are unused, while marking them as Defined so that it's
                // clear that these unused nodes have been visited and will not be Defined
                // later.
                Self::MarkAsDefined(this, node);
            } else if !Self::IsDefined(this, node) {
                // Generate code for this node "top down", but schedule the code "bottom
                // up".
                (*this).current_effect_level_ = Self::GetEffectLevel(this, node);
                Self::VisitNode(this, node);
                // Nodes that don't produce a value won't be marked as Defined by
                // VisitNode (simply because nodes are marked as defined when instruction
                // selectors do something like `DefinedAsRegister(node)`, which isn't done
                // for non-value nodes like Store). So, we mark every visitted nodes as
                // Defined here, so that it's clear when processing the next nodes (which
                // are earlier in the graph), that this use has already been processed
                // (which is useful for instance when trying to cover inputs, like in
                // `TryPrepareScheduleFirstProjection`).
                Self::MarkAsDefined(this, node);
                if !InstructionSelector_VisitBlock_Lambda_1482::call(
                    &raw const FinishEmittedInstructions,
                    node,
                    current_node_end,
                ) {
                    return;
                }
            }
            if (*this).trace_turbo_ {
                pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                    ZoneVector_pair_i32_i32::op_index(&raw mut (*this).instr_origins_, node.id() as usize),
                    &mut pair::<i32, i32>::__Cr_new_T_T_155_a811d(
                        InstructionSelector_VisitBlock_Lambda_1461::call(&raw const current_num_instructions),
                        current_node_end,
                    ),
                );
            }
            reverse_iterator::<Graph_OpIndexIterator>::__Cr_op_inc_f389a(&raw mut begin_2);
        }
        if !ZoneVector_pair_OpIndex_i32::empty(&raw const (*this).params_to_decompress_) {
            let mut g = OperandGenerator::new(this);
            let mut decompress_ops = ZoneVector_pair_OpIndex_InstructionOperand::new(Self::zone(this));
            ZoneVector_pair_OpIndex_InstructionOperand::internal_reserve_usize_6018d(
                &raw mut decompress_ops,
                ZoneVector_pair_OpIndex_i32::size(&raw const (*this).params_to_decompress_),
            );
            for at_3 in rt::each(
                ZoneVector_pair_OpIndex_i32::begin(&raw mut (*this).params_to_decompress_),
                ZoneVector_pair_OpIndex_i32::end(&raw mut (*this).params_to_decompress_),
            ) {
                let mut parts = *at_3;
                let node = __Cr_get_T_610_8d36b::<OpIndex, i32>(&raw mut parts);
                let index = __Cr_get_T_610_04e97::<OpIndex, i32>(&raw mut parts);
                let location = Linkage::GetParameterLocation(Self::linkage(this), *index);
                let temp_op = OperandGenerator::TempLocation(&raw mut g, location);
                Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
                    this,
                    kArchNop,
                    temp_op,
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                let use_op: InstructionOperand = if location.IsRegister() {
                    OperandGenerator::UseRegisterForVreg(
                        &raw mut g,
                        UnallocatedOperand::cast_InstructionOperand_ref(&raw const temp_op).virtual_register(),
                    )
                } else {
                    temp_op
                };
                ZoneVector_pair_OpIndex_InstructionOperand::internal_push_back_T_687cb(
                    &raw mut decompress_ops,
                    &mut pair::<OpIndex, InstructionOperand>::__Cr_new_T_T_155_a811d(*node, use_op),
                );
            }
            let nop_instructions_end =
                InstructionSelector_VisitBlock_Lambda_1461::call(&raw const current_num_instructions);
            for at_4 in rt::each(
                ZoneVector_pair_OpIndex_InstructionOperand::begin(&raw mut decompress_ops),
                ZoneVector_pair_OpIndex_InstructionOperand::end(&raw mut decompress_ops),
            ) {
                let mut parts_2 = *at_4;
                let node = __Cr_get_T_610_8d36b::<OpIndex, InstructionOperand>(&raw mut parts_2);
                let use_op = __Cr_get_T_610_04e97::<OpIndex, InstructionOperand>(&raw mut parts_2);
                Self::EmitDecompressTaggedParam(this, *node, *use_op);
            }
            // `instructions_` is stored in reverse execution order (higher indices are
            // executed earlier in the block). Rotate so that all `kArchNop` parameter
            // definitions are at the highest indices (executed first on function
            // entry), followed by all `EmitDecompressTaggedParam` instructions, before
            // any physical parameter register can be reused as an output.
            rotate::<*mut Instruction>(
                ZoneVector::<*mut Instruction>::begin(&raw mut (*this).instructions_)
                    .offset((*this).param_instructions_start_ as isize),
                ZoneVector::<*mut Instruction>::begin(&raw mut (*this).instructions_)
                    .offset(nop_instructions_end as isize),
                ZoneVector::<*mut Instruction>::end(&raw mut (*this).instructions_),
            );
            ZoneVector_pair_OpIndex_i32::internal_clear_b4641(&raw mut (*this).params_to_decompress_);
        }
        (*this).param_instructions_start_ = -1;
        // We're done with the block.
        let instruction_block =
            InstructionSequence::InstructionBlockAt(Self::sequence(this), Self::rpo_number(this, block));
        if InstructionSelector_VisitBlock_Lambda_1461::call(&raw const current_num_instructions) == current_block_end {
            // Avoid empty block: insert a {kArchNop} instruction.
            Self::Emit(this, Instruction::New(InstructionSequence::zone(Self::sequence(this)), kArchNop));
        }
        InstructionBlock::set_code_start(
            instruction_block,
            InstructionSelector_VisitBlock_Lambda_1461::call(&raw const current_num_instructions),
        );
        InstructionBlock::set_code_end(instruction_block, current_block_end);
        (*this).current_block_ = std::ptr::null::<Block>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelector_VisitBlock_Lambda_1461 {
    pub this_: *mut InstructionSelector,
}

impl InstructionSelector_VisitBlock_Lambda_1461 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> i32 {
        ZoneVector::<*mut Instruction>::size(&raw const (*(*this).this_).instructions_) as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelector_VisitBlock_Lambda_1482 {
    pub this_: *mut InstructionSelector,
    pub current_num_instructions: *mut InstructionSelector_VisitBlock_Lambda_1461,
}

impl InstructionSelector_VisitBlock_Lambda_1482 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut node: OpIndex, instruction_start: i32) -> bool {
        if InstructionSelector::instruction_selection_failed((*this).this_) {
            return false;
        }
        if InstructionSelector_VisitBlock_Lambda_1461::call((*this).current_num_instructions) == instruction_start {
            return true;
        }
        __Cr_reverse_T_T_54_e3b37::<*mut Instruction>(
            ZoneVector::<*mut Instruction>::begin(&raw mut (*(*this).this_).instructions_)
                .offset(instruction_start as isize),
            ZoneVector::<*mut Instruction>::end(&raw mut (*(*this).this_).instructions_),
        );
        if !node.valid() {
            return true;
        }
        if (*(*this).this_).source_positions_.is_null() {
            return true;
        }
        let mut source_position = SourcePosition::new(kNoSourcePosition, SourcePosition::kNotInlined);
        let op = (*(*this).this_).base.turboshaft_TryCast_V_AnyOrNone_const_100_d4c35::<Simd128UnaryOp, { turboshaft_mask_dc9b0 }, { OpMaskT_Simd128UnaryOp_9ce7::turboshaft_value_0673d }>(V_AnyOrNone::new_OpIndex(node));
        if !op.is_null() {
            // On x64 there exists an optimization that folds
            // `kF64x2PromoteLowF32x4` and `kS128Load64Zero` together into a single
            // instruction. If the instruction causes an out-of-bounds memory
            // access exception, then the stack trace has to show the source
            // position of the `kS128Load64Zero` and not of the
            // `kF64x2PromoteLowF32x4`.
            if InstructionSelector::CanOptimizeF64x2PromoteLowF32x4((*this).this_, node) {
                node = Simd128UnaryOp::input(op).base;
            }
        }
        source_position = *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
            (*(*this).this_).source_positions_,
            node,
        );
        if source_position.IsKnown() && InstructionSelector::IsSourcePositionUsed((*this).this_, node) {
            InstructionSequence::SetSourcePosition(
                InstructionSelector::sequence((*this).this_),
                *ZoneVector::<*mut Instruction>::back(&raw mut (*(*this).this_).instructions_),
                source_position,
            );
        }
        true
    }
}

impl InstructionSelector {
    pub unsafe fn GetComparisonFlagCondition(this: *const Self, op: *const ComparisonOp) -> FlagsCondition {
        match (*op).kind {
            comparison_op_kind::kEqual => return kEqual,
            comparison_op_kind::kSignedLessThan => return kSignedLessThan,
            comparison_op_kind::kSignedLessThanOrEqual => return kSignedLessThanOrEqual,
            comparison_op_kind::kUnsignedLessThan => return kUnsignedLessThan,
            comparison_op_kind::kUnsignedLessThanOrEqual => return kUnsignedLessThanOrEqual,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn MarkPairProjectionsAsWord32(this: *mut Self, node: OpIndex) {
        let projection0 = Self::FindProjection(this, node, 0);
        if projection0.base.valid() {
            Self::MarkAsWord32(this, projection0.value());
        }
        let projection1 = Self::FindProjection(this, node, 1);
        if projection1.base.valid() {
            Self::MarkAsWord32(this, projection1.value());
        }
    }

    pub unsafe fn MarkPairProjectionsAsWord64(this: *mut Self, node: OpIndex) {
        let projection0 = Self::FindProjection(this, node, 0);
        if projection0.base.valid() {
            Self::MarkAsWord64(this, projection0.value());
        }
        let projection1 = Self::FindProjection(this, node, 1);
        if projection1.base.valid() {
            Self::MarkAsWord64(this, projection1.value());
        }
    }

    pub unsafe fn ConsumeEqualZero(
        this: *mut Self,
        user: *mut OpIndex,
        value: *mut OpIndex,
        cont: *mut FlagsContinuation,
    ) {
        // Try to combine with comparisons against 0 by simply inverting the branch.
        loop {
            let equal = (*this).base.turboshaft_TryCast_V_AnyOrNone_const_100_d4c35::<ComparisonOp, { turboshaft_mask_dc9b0 }, { turboshaft_value_85f4c }>(V_AnyOrNone::new_OpIndex(*value));
            if equal.is_null() {
                break;
            }
            if op_eq_MaybeRegisterRepresentation((*equal).rep.base, RegisterRepresentation::Word32().base) {
                if !(*this).base.MatchIntegralZero(ComparisonOp::right::<Any>(equal)) {
                    return;
                }
            } else if op_eq_MaybeRegisterRepresentation((*equal).rep.base, RegisterRepresentation::Tagged().base) {
                if !(*this).base.MatchSmiZero(ComparisonOp::right::<Any>(equal)) {
                    return;
                }
            } else {
                return;
            }
            if !Self::CanCover(this, *user, *value) {
                return;
            }
            *user = *value;
            *value = ComparisonOp::left::<Any>(equal).base;
            FlagsContinuation::Negate(cont);
        }
    }

    /// ===========================================================================
    /// ============= Vector instruction (SIMD) helper fns. =======================
    /// ===========================================================================
    pub unsafe fn VisitI8x16RelaxedSwizzle(this: *mut Self, node: OpIndex) { Self::VisitI8x16Swizzle(this, node); }

    pub unsafe fn VisitStackPointerGreaterThan(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::ForSet(kStackPointerGreaterThanCondition, node);
        Self::VisitStackPointerGreaterThan_FlagsContinuation_ptr(this, node, &raw mut cont);
    }

    pub unsafe fn VisitLoadStackCheckOffset(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
            this,
            kArchStackCheckOffset,
            OperandGenerator::DefineAsRegister(&raw mut g, node),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitLoadFramePointer(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
            this,
            kArchFramePointer,
            OperandGenerator::DefineAsRegister(&raw mut g, node),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitLoadStackPointer(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
            this,
            kArchStackPointer,
            OperandGenerator::DefineAsRegister(&raw mut g, node),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitWasmFXArgBuffer(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        let arg_buffer = LinkageLocation::ForRegister(
            StaticCallInterfaceDescriptor::<WasmFXSuspendDescriptor>::internal_GetRegisterParameter_i32_6e040(2)
                .base
                .code() as i32,
            MachineType::None_(),
        );
        Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
            this,
            kArchNop,
            OperandGenerator::DefineAsLocation(&raw mut g, node, arg_buffer),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitLoadParentFramePointer(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
            this,
            kArchParentFramePointer,
            OperandGenerator::DefineAsRegister(&raw mut g, node),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitLoadRootRegister(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
            this,
            kArchRootPointer,
            OperandGenerator::DefineAsRegister(&raw mut g, node),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitFloat64Acos(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Unop(this, node, kIeee754Float64Acos);
    }

    pub unsafe fn VisitFloat64Acosh(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Unop(this, node, kIeee754Float64Acosh);
    }

    pub unsafe fn VisitFloat64Asin(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Unop(this, node, kIeee754Float64Asin);
    }

    pub unsafe fn VisitFloat64Asinh(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Unop(this, node, kIeee754Float64Asinh);
    }

    pub unsafe fn VisitFloat64Atan(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Unop(this, node, kIeee754Float64Atan);
    }

    pub unsafe fn VisitFloat64Atanh(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Unop(this, node, kIeee754Float64Atanh);
    }

    pub unsafe fn VisitFloat64Atan2(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Binop(this, node, kIeee754Float64Atan2);
    }

    pub unsafe fn VisitFloat64Cbrt(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Unop(this, node, kIeee754Float64Cbrt);
    }

    pub unsafe fn VisitFloat64Cos(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Unop(this, node, kIeee754Float64Cos);
    }

    pub unsafe fn VisitFloat64Cosh(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Unop(this, node, kIeee754Float64Cosh);
    }

    pub unsafe fn VisitFloat64Exp(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Unop(this, node, kIeee754Float64Exp);
    }

    pub unsafe fn VisitFloat64Expm1(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Unop(this, node, kIeee754Float64Expm1);
    }

    pub unsafe fn VisitFloat64Log(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Unop(this, node, kIeee754Float64Log);
    }

    pub unsafe fn VisitFloat64Log1p(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Unop(this, node, kIeee754Float64Log1p);
    }

    pub unsafe fn VisitFloat64Log2(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Unop(this, node, kIeee754Float64Log2);
    }

    pub unsafe fn VisitFloat64Log10(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Unop(this, node, kIeee754Float64Log10);
    }

    pub unsafe fn VisitFloat64Pow(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Binop(this, node, kIeee754Float64Pow);
    }

    pub unsafe fn VisitFloat64Sin(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Unop(this, node, kIeee754Float64Sin);
    }

    pub unsafe fn VisitFloat64Sinh(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Unop(this, node, kIeee754Float64Sinh);
    }

    pub unsafe fn VisitFloat64Tan(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Unop(this, node, kIeee754Float64Tan);
    }

    pub unsafe fn VisitFloat64Tanh(this: *mut Self, node: OpIndex) {
        Self::VisitFloat64Ieee754Unop(this, node, kIeee754Float64Tanh);
    }

    pub unsafe fn VisitLoadTrustedPointer(this: *mut Self, node: OpIndex) {
        let op = Operation::Cast_const::<LoadTrustedPointerOp>((*this).base.Get(V_AnyOrNone::new_OpIndex(node)));
        let mut g = OperandGenerator::new(this);
        let mut access_mode = kMemoryAccessDirect;
        if (*op).kind.with_trap_handler() {
            access_mode = kMemoryAccessTrapping;
        }
        let code = ArchOpcodeField::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(kArchLoadTrustedPointer)
            | AccessModeField::base_encode_T_ab1f7::<{ base_kShift_c1c55 }>(access_mode);
        let mut inputs: [InstructionOperand; 5] = [
            OperandGenerator::UseUniqueRegister(&raw mut g, LoadTrustedPointerOp::base(op).base),
            OperandGenerator::UseImmediate(&raw mut g, (*op).offset.wrapping_sub(kHeapObjectTag)),
            OperandGenerator::UseUniqueRegister(&raw mut g, LoadTrustedPointerOp::table(op).base),
            OperandGenerator::UseImmediate(&raw mut g, (*op).tag_range.first as i32),
            OperandGenerator::UseImmediate(&raw mut g, (*op).tag_range.last as i32),
        ];
        let mut outputs: [InstructionOperand; 1] = [OperandGenerator::DefineAsRegister(&raw mut g, node)];
        let mut temps: [InstructionOperand; 1] = [OperandGenerator::TempRegister(&raw mut g)];
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            code,
            1,
            &raw mut outputs as *mut InstructionOperand,
            rt::len(&raw const inputs),
            &raw mut inputs as *mut InstructionOperand,
            1,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn MarkAsTableSwitchTarget(this: *mut Self, block: *const Block) {
        InstructionBlock::set_table_switch_target(
            InstructionSequence::InstructionBlockAt(Self::sequence(this), Self::rpo_number(this, block)),
            true,
        );
    }

    pub unsafe fn EmitTableSwitch(this: *mut Self, sw: *const SwitchInfo, index_operand: *const InstructionOperand) {
        let mut g = OperandGenerator::new(this);
        let input_count: usize = 2usize.wrapping_add(SwitchInfo::value_range(sw));
        let inputs = Zone::AllocateArray::<InstructionOperand>(Self::zone(this), input_count);
        *inputs.add(0) = *index_operand;
        let default_operand = OperandGenerator::Label(&raw mut g, SwitchInfo::default_branch(sw));
        __Cr_fill_T_T_T_57_ecb6f::<InstructionOperand>(
            inputs.add(1),
            inputs.add(input_count),
            &raw const default_operand,
        );
        let range_1 = SwitchInfo::CasesUnsorted(sw);
        for c in rt::each(ZoneVector::<CaseInfo>::begin_const(range_1), ZoneVector::<CaseInfo>::end_const(range_1)) {
            let value = (*c).value.wrapping_sub(SwitchInfo::min_value(sw)) as usize;
            *inputs.add(value.wrapping_add(2)) = OperandGenerator::Label(&raw mut g, (*c).branch);
            Self::MarkAsTableSwitchTarget(this, (*c).branch);
        }
        // If the default operand still exists in the cases, to fill gaps, then we
        // need to mark the default block as table switch target.
        if find_96d7(inputs.add(2), inputs.add(input_count), &raw const default_operand) != inputs.add(input_count) {
            Self::MarkAsTableSwitchTarget(this, SwitchInfo::default_branch(sw));
        }
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            kArchTableSwitch,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            input_count,
            inputs,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn EmitBinarySearchSwitch(
        this: *mut Self,
        sw: *const SwitchInfo,
        value_operand: *const InstructionOperand,
    ) {
        let mut g = OperandGenerator::new(this);
        let input_count: usize = 2usize.wrapping_add(SwitchInfo::case_count(sw).wrapping_mul(2));
        let inputs = Zone::AllocateArray::<InstructionOperand>(Self::zone(this), input_count);
        *inputs.add(0) = *value_operand;
        *inputs.add(1) = OperandGenerator::Label(&raw mut g, SwitchInfo::default_branch(sw));
        let mut cases = rt::room!(vector_CaseInfo);
        SwitchInfo::CasesSortedByValue(&raw mut cases, sw);
        let _cases = rt::guard(&raw mut cases);
        let mut index: usize = 0;
        while index < vector_CaseInfo::size(&raw const cases) {
            let c = vector_CaseInfo::op_index(&raw mut cases, index) as *const CaseInfo;
            *inputs.add(index.wrapping_mul(2).wrapping_add(2)) =
                OperandGenerator::TempImmediate(&raw mut g, (*c).value);
            *inputs.add(index.wrapping_mul(2).wrapping_add(2).wrapping_add(1)) =
                OperandGenerator::Label(&raw mut g, (*c).branch);
            index = index.wrapping_add(1);
        }
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            kArchBinarySearchSwitch,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            input_count,
            inputs,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitBitcastTaggedToWord(this: *mut Self, node: OpIndex) { Self::EmitIdentity(this, node); }

    pub unsafe fn VisitBitcastWordToTagged(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kArchNop,
            OperandGenerator::DefineSameAsFirst(&raw mut g, node),
            OperandGenerator::Use(
                &raw mut g,
                TaggedBitcastOp::input(Operation::Cast_const::<TaggedBitcastOp>(
                    (*this).base.Get(V_AnyOrNone::new_OpIndex(node)),
                )),
            ),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitBitcastSmiToWord(this: *mut Self, node: OpIndex) { Self::EmitIdentity(this, node); }

    // 64 bit targets do not implement the following instructions.

    pub unsafe fn VisitInt32PairAdd(this: *mut Self, p1: OpIndex) {
        // 64 bit targets do not implement the following instructions.

        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitInt32PairSub(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitInt32PairMul(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitWord32PairShl(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitWord32PairShr(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitWord32PairSar(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitWord32AtomicPairLoad(this: *mut Self, node: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitWord32AtomicPairStore(this: *mut Self, node: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitWord32AtomicPairAdd(this: *mut Self, node: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitWord32AtomicPairSub(this: *mut Self, node: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitWord32AtomicPairAnd(this: *mut Self, node: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitWord32AtomicPairOr(this: *mut Self, node: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitWord32AtomicPairXor(this: *mut Self, node: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitWord32AtomicPairExchange(this: *mut Self, node: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitWord32AtomicPairCompareExchange(this: *mut Self, node: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitI64x2SplatI32Pair(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitI64x2ReplaceLaneI32Pair(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitSimd128LoadPairDeinterleave(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitI8x16AddReduce(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitI16x8AddReduce(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitI32x4AddReduce(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitI64x2AddReduce(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitF32x4AddReduce(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitF64x2AddReduce(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitI8x1Shuffle(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitI8x2Shuffle(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitI8x4Shuffle(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitI8x8Shuffle(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitMemoryCopy(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitMemoryFill(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitI32x4AddPairwise(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitI32x4DotI8x16S(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitI8x16MoveLane(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitI16x8MoveLane(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitI32x4MoveLane(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitI64x2MoveLane(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitF32x4MoveLane(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitF64x2MoveLane(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitF16x8MoveLane(this: *mut Self, p1: OpIndex) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitParameter(this: *mut Self, node: OpIndex) {
        let parameter = (*this).base.Cast::<ParameterOp>(V_AnyOrNone::new_OpIndex(node));
        let index = (*parameter).parameter_index;
        let mut g = OperandGenerator::new(this);
        if (*this).param_instructions_start_ == -1 {
            // ParameterOps are only present at the beginning of the entry block (and
            // thus visited last during the reverse iteration in `VisitBlock`).
            (*this).param_instructions_start_ =
                ZoneVector::<*mut Instruction>::size(&raw const (*this).instructions_) as i32;
        }
        if Linkage::GetParameterLocation(Self::linkage(this), index).IsNullRegister() {
            Self::EmitMoveParamToFPR(this, node, index);
        } else {
            // Parameter 0 is the Wasm instance data (or import data) in trusted space,
            // which uses a different cage base and must not be decompressed.
            let incoming = Linkage::GetIncomingDescriptor(Self::linkage(this)) as *const CallDescriptor;
            if (CallDescriptor::IsAnyWasmFunctionCall(incoming)
                || CallDescriptor::IsWasmImportWrapper(incoming)
                || CallDescriptor::IsWasmCapiFunction(incoming))
                && index > 0
                && (op_eq_MaybeRegisterRepresentation((*parameter).rep.base, RegisterRepresentation::Tagged().base)
                    || op_eq_MaybeRegisterRepresentation(
                        (*parameter).rep.base,
                        RegisterRepresentation::Compressed().base,
                    ))
            {
                ZoneVector_pair_OpIndex_i32::internal_push_back_T_687cb(
                    &raw mut (*this).params_to_decompress_,
                    &mut pair::<OpIndex, i32>::__Cr_new_T_T_155_a811d(node, index),
                );
                return;
            }
            let op: InstructionOperand = if Linkage::ParameterHasSecondaryLocation(Self::linkage(this), index) {
                OperandGenerator::DefineAsDualLocation(
                    &raw mut g,
                    node,
                    Linkage::GetParameterLocation(Self::linkage(this), index),
                    Linkage::GetParameterSecondaryLocation(Self::linkage(this), index),
                )
            } else {
                OperandGenerator::DefineAsLocation(
                    &raw mut g,
                    node,
                    Linkage::GetParameterLocation(Self::linkage(this), index),
                )
            };
            Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
                this,
                kArchNop,
                op,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }
}

pub unsafe fn ExceptionLocation() -> LinkageLocation {
    LinkageLocation::ForRegister(kReturnRegister0.base.code() as i32, MachineType::TaggedPointer())
}

#[inline]
pub unsafe fn EncodeCallDescriptorFlags(opcode: u32, flags: Flags<u32, u32>) -> u32 {
    opcode
        | BitField_i32_23_9::base_encode_i32_4bdc3::<{ BitField_i32_23_9::base_kMax_140e4 }, { base_kShift_ac8b2 }>(
            flags.to_u32() as i32,
        )
}

impl InstructionSelector {
    pub unsafe fn VisitIfException(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
            this,
            kArchNop,
            OperandGenerator::DefineAsLocation(&raw mut g, node, ExceptionLocation()),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitOsrValue(this: *mut Self, node: OpIndex) {
        let osr_value = (*this).base.Cast::<OsrValueOp>(V_AnyOrNone::new_OpIndex(node));
        let mut g = OperandGenerator::new(this);
        Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
            this,
            kArchNop,
            OperandGenerator::DefineAsLocation(
                &raw mut g,
                node,
                Linkage::GetOsrValueLocation(Self::linkage(this), (*osr_value).index),
            ),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitPhi(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if (*op).input_count == 1 {
            Self::EmitIdentity(this, node);
            return;
        }
        let phi = Zone::New_PhiInstruction(
            Self::instruction_zone(this),
            Self::instruction_zone(this),
            Self::GetVirtualRegister(this, node),
            (*op).input_count as usize,
        );
        InstructionBlock::AddPhi(
            InstructionSequence::InstructionBlockAt(
                Self::sequence(this),
                Self::rpo_number(this, (*this).current_block_),
            ),
            phi,
        );
        for i in 0..(*op).input_count as usize {
            let input = Operation::input(op, i);
            Self::MarkAsUsed(this, input);
            PhiInstruction::SetInput(phi, i, Self::GetVirtualRegister(this, input));
        }
    }

    pub unsafe fn VisitProjection(this: *mut Self, node: OpIndex) {
        let projection = Operation::Cast_const::<ProjectionOp>((*this).base.Get(V_AnyOrNone::new_OpIndex(node)));
        let value_op = (*this).base.Get(V_AnyOrNone::new_T::<Any>(ProjectionOp::input(projection)));
        if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<OverflowCheckedBinopOp>::turboshaft_opcode_9a481 }>(
            value_op,
        ) || Operation::turboshaft_Is_const_1005_d8ecd::<
            { OperationT::<OverflowCheckedUnaryOp>::turboshaft_opcode_762a8 },
        >(value_op)
            || Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<TryChangeOp>::turboshaft_opcode_5cd88 }>(
                value_op,
            )
            || Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<Word32PairBinopOp>::turboshaft_opcode_2cd35 }>(
                value_op,
            )
        {
            if (*projection).index == 0 {
                Self::EmitIdentity(this, node);
            } else {
                Self::MarkAsUsed(this, ProjectionOp::input(projection).base);
            }
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<
            { OperationT::<Word64AddSub128BinopOp>::turboshaft_opcode_8c3fb },
        >(value_op)
            || Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<Word64MulWideOp>::turboshaft_opcode_7d24a }>(
                value_op,
            )
            || Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<Word64Add3Op>::turboshaft_opcode_01726 }>(
                value_op,
            )
        {
            Self::MarkAsUsed(this, ProjectionOp::input(projection).base);
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<DidntThrowOp>::turboshaft_opcode_2ed47 }>(
            value_op,
        ) {
            // Nothing to do here?
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<CallOp>::turboshaft_opcode_d52f4 }>(
            value_op,
        ) {
            // Call projections need to be behind the call's DidntThrow.
            rt::fatal!(V8_Fatal, c"unreachable code");
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<
            { OperationT::<AtomicWord32PairOp>::turboshaft_opcode_3b5c3 },
        >(value_op)
        {
            // Nothing to do here.
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<
            { OperationT::<Simd128LoadPairDeinterleaveOp>::turboshaft_opcode_7db2d },
        >(value_op)
        {
            Self::MarkAsUsed(this, ProjectionOp::input(projection).base);
        } else {
            FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
        }
    }

    /// When we want to do branch-if-overflow fusion, we need to be mindful of the
    /// 1st projection of the OverflowBinop:
    ///   - If it has no uses, all good, we can do the fusion.
    ///   - If it has any uses, then they must all be already defined: doing the
    ///     fusion will lead to emitting the 1st projection, and any non-defined
    ///     operation is earlier in the graph by construction, which means that it
    ///     won't be able to use the 1st projection that will now be defined later.
    pub unsafe fn CanDoBranchIfOverflowFusion(this: *mut Self, binop: OpIndex) -> bool {
        let graph = Self::turboshaft_graph(this) as *const Graph;
        // Getting the 1st projection. Projections are always emitted right after the
        // operation, in ascending order.
        let projection0_index = Graph::NextIndex(graph, binop);
        let projection0 = Operation::Cast_const::<ProjectionOp>(Graph::Get_const(graph, projection0_index));
        if Self::IsDefined(this, projection0_index) {
            // In Turboshaft, this can only happen if {projection0_index} has already
            // been eagerly scheduled somewhere else, like in
            // TryPrepareScheduleFirstProjection.
            return true;
        }
        if (*projection0).base.base.base.saturated_use_count.Is(0) {
            return true;
        }
        if !Self::InCurrentBlock(this, binop) {
            // {binop} is not supposed to be defined in the current block, so let's not
            // pull it in this block (the checks would need to be stronger, and it's
            // unlikely that it's doable because of effect levels and all).
            return false;
        }
        // We now need to make sure that all uses of {projection0} are already
        // defined, which will imply that it's fine to define {projection0} and
        // {binop} now.
        let range_1 = Self::turboshaft_uses(this, projection0_index);
        for use_ in rt::values(range_1.begin(), range_1.end()) {
            if Self::IsDefined(this, use_) {
                continue;
            }
            if !Self::InCurrentBlock(this, use_) {
                continue;
            }
            if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(
                (*this).base.Get(V_AnyOrNone::new_OpIndex(use_)),
            ) {
                // If {projection0} is used by a Phi in the current block, then it has to
                // be a loop phi, and {projection0} has to be its backedge value. This
                // doesn't prevent scheduling {projection0} now, since anyways it
                // necessarily needs to be scheduled after the Phi.
                continue;
            }
            // {use} is not defined yet (and is not a special case), which means that
            // {projection0} has a use that comes before {binop}, and we thus can't fuse
            // binop with a branch to do a branch-if-overflow.
            return false;
        }
        Self::VisitProjection(this, projection0_index);
        true
    }

    pub unsafe fn VisitConstant(this: *mut Self, node: OpIndex) {
        // We must emit a NOP here because every live range needs a defining
        // instruction in the register allocator.
        let mut g = OperandGenerator::new(this);
        Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
            this,
            kArchNop,
            OperandGenerator::DefineAsConstant(&raw mut g, node),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn UpdateMaxPushedArgumentCount(this: *mut Self, count: usize) {
        *(*this).max_pushed_argument_count_ = count.max(*(*this).max_pushed_argument_count_);
    }

    pub unsafe fn VisitCall(
        this: *mut Self,
        node: OpIndex,
        exception_handler: *mut Block,
        effect_handlers: base_Vector_02473<EffectHandler>,
    ) {
        let mut g = OperandGenerator::new(this);
        let call_op = (*this).base.Cast::<CallOp>(V_AnyOrNone::new_OpIndex(node));
        let call_descriptor = (*(*call_op).descriptor).descriptor;
        let mode: SaveFPRegsMode = if CallDescriptor::NeedsCallerSavedFPRegisters(call_descriptor) {
            save_fp_regs_mode::kSave
        } else {
            save_fp_regs_mode::kIgnore
        };
        if CallDescriptor::NeedsCallerSavedRegisters(call_descriptor) {
            Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
                this,
                kArchSaveCallerRegisters
                    | BitField_i32_23_9::base_encode_i32_4bdc3::<
                        { BitField_i32_23_9::base_kMax_140e4 },
                        { base_kShift_ac8b2 },
                    >(mode),
                OperandGenerator::NoOutput(&raw mut g),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
        let mut frame_state_descriptor: *mut FrameStateDescriptor = std::ptr::null_mut::<FrameStateDescriptor>();
        if CallDescriptor::NeedsFrameState(call_descriptor) {
            frame_state_descriptor = Self::GetFrameStateDescriptor(this, CallOp::frame_state(call_op).value().base);
        }
        rt::local!(buffer, CallBuffer);
        CallBuffer::ctor(buffer, Self::zone(this), call_descriptor, frame_state_descriptor);
        let mut flags = CallDescriptor::flags(call_descriptor);
        // Compute InstructionOperands for inputs and outputs.
        // TODO(turbofan): on some architectures it's probably better to use
        // the code object in a register if there are multiple uses of it.
        // Improve constant pool and the heuristics in the register allocator
        // for where to emit constants.
        let mut call_buffer_flags =
            Flags::<u32, u32>::base_new_T_8f479(Self::kCallCodeImmediate | Self::kCallAddressImmediate);
        if base_op_and_T_T_26ac5(flags, CallDescriptor::kFixedTargetRegister).to_u32() != 0 {
            Flags::<u32, u32>::base_op_or_assign_T_1775b(&raw mut call_buffer_flags, Self::kCallFixedTargetRegister);
        }
        Self::InitializeCallBuffer(
            this,
            node,
            buffer,
            call_buffer_flags,
            CallOp::callee(call_op).base,
            CallOp::frame_state(call_op).base,
            CallOp::arguments(call_op),
            CallOp::results_rep(call_op).size() as i32,
            0,
        );
        Self::EmitPrepareArguments(this, &raw mut (*buffer).pushed_nodes, call_descriptor, node);
        Self::UpdateMaxPushedArgumentCount(this, ZoneVector::<PushParameter>::size(&raw const (*buffer).pushed_nodes));
        if CallDescriptor::IsIndirectWasmFunctionCall(call_descriptor) {
            ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                &raw mut (*buffer).instruction_args,
                &mut OperandGenerator::UseImmediate64(
                    &raw mut g,
                    CallDescriptor::signature_hash(call_descriptor) as isize,
                ),
            );
        }
        if CallDescriptor::RequiresEntrypointTagForCall(call_descriptor) {
            ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                &raw mut (*buffer).instruction_args,
                &mut OperandGenerator::TempImmediate(&raw mut g, CallDescriptor::shifted_tag(call_descriptor) as i32),
            );
        } else if CallDescriptor::IsJSFunctionCall(call_descriptor) {
            // For JSFunctions we need to know the function's formal parameter count
            // used during code generation.
            let expected_parameter_count = CallDescriptor::expected_parameter_count(call_descriptor) as u32;
            ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                &raw mut (*buffer).instruction_args,
                &mut OperandGenerator::TempImmediate(&raw mut g, expected_parameter_count as i32),
            );
        }
        // Pass label of exception handler block.
        let lazy_deopt_on_throw = *StrongAlias::<LazyDeoptOnThrowTag, bool>::value_const(
            &raw const (*(*call_op).descriptor).lazy_deopt_on_throw,
        );
        if !exception_handler.is_null() {
            Flags::<u32, u32>::base_op_or_assign_T_1775b(&raw mut flags, CallDescriptor::kHasExceptionHandler);
            ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                &raw mut (*buffer).instruction_args,
                &mut OperandGenerator::Label(&raw mut g, exception_handler),
            );
        } else if lazy_deopt_on_throw {
            Flags::<u32, u32>::base_op_or_assign_T_1775b(&raw mut flags, CallDescriptor::kHasExceptionHandler);
            ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                &raw mut (*buffer).instruction_args,
                &mut OperandGenerator::UseImmediate(&raw mut g, kLazyDeoptOnThrowSentinel),
            );
        }
        if !effect_handlers.empty() {
            Flags::<u32, u32>::base_op_or_assign_T_1775b(&raw mut flags, CallDescriptor::kHasEffectHandler);
            for handler in rt::each(effect_handlers.begin(), effect_handlers.end()) {
                if !EffectHandler::is_switch(handler) {
                    ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                        &raw mut (*buffer).instruction_args,
                        &mut OperandGenerator::Label(&raw mut g, (*handler).block),
                    );
                    ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                        &raw mut (*buffer).instruction_args,
                        &mut OperandGenerator::UseImmediate(&raw mut g, (*handler).sig.base.index as i32),
                    );
                } else {
                    ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                        &raw mut (*buffer).instruction_args,
                        &mut OperandGenerator::UseImmediate(&raw mut g, 0),
                    );
                    ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                        &raw mut (*buffer).instruction_args,
                        &mut OperandGenerator::UseImmediate(&raw mut g, 0),
                    );
                }
                ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                    &raw mut (*buffer).instruction_args,
                    &mut OperandGenerator::UseImmediate(&raw mut g, (*handler).tag_and_kind.raw_value() as i32),
                );
            }
            ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                &raw mut (*buffer).instruction_args,
                &mut OperandGenerator::UseImmediate(&raw mut g, effect_handlers.size() as i32),
            );
        } else {
            // This bit had a different meaning before isel, so ensure that it is
            // cleared:
            Flags::<u32, u32>::base_op_and_assign_T_6de1b(&raw mut flags, op_not(CallDescriptor::kHasEffectHandler));
        }
        // Select the appropriate opcode based on the call type.
        let mut opcode: u32 = 0;
        match CallDescriptor::kind(call_descriptor) {
            CallDescriptor::kCallAddress => {
                let gp_param_count = CallDescriptor::GPParameterCount(call_descriptor) as i32;
                let fp_param_count = CallDescriptor::FPParameterCount(call_descriptor) as i32;
                // We store the param counts as a separate input because they need too
                // many bits to be encoded in the opcode.
                ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                    &raw mut (*buffer).instruction_args,
                    &mut OperandGenerator::UseImmediate(
                        &raw mut g,
                        (BitField_i32_0_5::base_encode_i32_4bdc3::<
                            { BitField_i32_0_5::base_kMax_7ab95 },
                            { base_kShift_185f4 },
                        >(gp_param_count)
                            | BitField_i32_5_5::base_encode_i32_4bdc3::<
                                { BitField_i32_5_5::base_kMax_29f41 },
                                { base_kShift_aba77 },
                            >(fp_param_count)) as i32,
                    ),
                );
                opcode = EncodeCallDescriptorFlags(kArchCallCFunction, flags);
            }
            CallDescriptor::kCallCodeObject => {
                opcode = EncodeCallDescriptorFlags(kArchCallCodeObject, flags);
            }
            CallDescriptor::kCallJSFunction => {
                opcode = EncodeCallDescriptorFlags(kArchCallJSFunction, flags);
            }
            CallDescriptor::kCallWasmCapiFunction
            | CallDescriptor::kCallWasmFunction
            | CallDescriptor::kCallWasmImportWrapper => {
                opcode = EncodeCallDescriptorFlags(kArchCallWasmFunction, flags);
            }
            CallDescriptor::kCallWasmFunctionIndirect => {
                opcode = EncodeCallDescriptorFlags(kArchCallWasmFunctionIndirect, flags);
            }
            CallDescriptor::kResumeWasmContinuation => {
                // Should be called via Builtin::kWasmFXResume.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            CallDescriptor::kCallBuiltinPointer => {
                opcode = EncodeCallDescriptorFlags(kArchCallBuiltinPointer, flags);
            }
            _ => {}
        }
        // Emit the call instruction.
        let output_count = ZoneVector::<InstructionOperand>::size(&raw const (*buffer).outputs);
        let outputs: *mut InstructionOperand = if output_count != 0 {
            ZoneVector::<InstructionOperand>::front(&raw mut (*buffer).outputs)
        } else {
            std::ptr::null_mut::<InstructionOperand>()
        };
        let call_instr = Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            opcode,
            output_count,
            outputs,
            ZoneVector::<InstructionOperand>::size(&raw const (*buffer).instruction_args),
            ZoneVector::<InstructionOperand>::front(&raw mut (*buffer).instruction_args),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        if Self::instruction_selection_failed(this) {
            return;
        }
        Instruction::MarkAsCall(call_instr);
        Self::EmitPrepareResults(this, &raw mut (*buffer).output_nodes, call_descriptor, node);
        if CallDescriptor::NeedsCallerSavedRegisters(call_descriptor) {
            Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
                this,
                kArchRestoreCallerRegisters
                    | BitField_i32_23_9::base_encode_i32_4bdc3::<
                        { BitField_i32_23_9::base_kMax_140e4 },
                        { base_kShift_ac8b2 },
                    >(mode),
                OperandGenerator::NoOutput(&raw mut g),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitTailCall(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        let call_op = (*this).base.Cast::<TailCallOp>(V_AnyOrNone::new_OpIndex(node));
        let caller = Linkage::GetIncomingDescriptor(Self::linkage(this));
        let callee = (*(*call_op).descriptor).descriptor;
        let stack_param_delta = CallDescriptor::GetStackParameterDelta(callee, caller);
        rt::local!(buffer, CallBuffer);
        CallBuffer::ctor(buffer, Self::zone(this), callee, std::ptr::null_mut::<FrameStateDescriptor>());
        // Compute InstructionOperands for inputs and outputs.
        let mut flags = Flags::<u32, u32>::base_new_T_8f479(Self::kCallCodeImmediate | Self::kCallTail);
        if Self::IsTailCallAddressImmediate(this) {
            Flags::<u32, u32>::base_op_or_assign_T_1775b(&raw mut flags, Self::kCallAddressImmediate);
        }
        if base_op_and_T_T_26ac5(CallDescriptor::flags(callee), CallDescriptor::kFixedTargetRegister).to_u32() != 0 {
            Flags::<u32, u32>::base_op_or_assign_T_1775b(&raw mut flags, Self::kCallFixedTargetRegister);
        }
        Self::InitializeCallBuffer(
            this,
            node,
            buffer,
            flags,
            TailCallOp::callee(call_op),
            OptionalOpIndex::Nullopt(),
            TailCallOp::arguments(call_op),
            TailCallOp::outputs_rep(call_op).size() as i32,
            stack_param_delta,
        );
        if stack_param_delta > 0 {
            Self::UpdateMaxPushedArgumentCount(this, stack_param_delta as usize);
        }
        // Select the appropriate opcode based on the call type.
        let mut temps = ZoneVector::<InstructionOperand>::new(Self::zone(this));
        let mut opcode: u32 = match CallDescriptor::kind(callee) {
            CallDescriptor::kCallCodeObject => kArchTailCallCodeObject,
            CallDescriptor::kCallAddress => kArchTailCallAddress,
            CallDescriptor::kCallWasmFunction => kArchTailCallWasm,
            CallDescriptor::kCallWasmFunctionIndirect => kArchTailCallWasmIndirect,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        };
        opcode = EncodeCallDescriptorFlags(opcode, CallDescriptor::flags(callee));
        Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
            this,
            kArchPrepareTailCall,
            OperandGenerator::NoOutput(&raw mut g),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        if CallDescriptor::IsIndirectWasmFunctionCall(callee) {
            ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                &raw mut (*buffer).instruction_args,
                &mut OperandGenerator::UseImmediate64(&raw mut g, CallDescriptor::signature_hash(callee) as isize),
            );
        }
        if CallDescriptor::RequiresEntrypointTagForCall(callee) {
            ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
                &raw mut (*buffer).instruction_args,
                &mut OperandGenerator::TempImmediate(&raw mut g, CallDescriptor::shifted_tag(callee) as i32),
            );
        }
        // Add an immediate operand carrying the callee's unpadded stack parameter
        // slot count. Backends that pad odd stack argument areas use this both to
        // check whether a padding slot is present and to zero that slot above the
        // parameters (and above any return address on the stack).
        let unpadded_stack_param_slots = CallDescriptor::GetOffsetToFirstUnusedStackSlot(callee).wrapping_sub(1);
        ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
            &raw mut (*buffer).instruction_args,
            &mut OperandGenerator::TempImmediate(&raw mut g, unpadded_stack_param_slots),
        );
        let first_unused_slot_offset = kReturnAddressStackSlotCount.wrapping_add(stack_param_delta);
        ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
            &raw mut (*buffer).instruction_args,
            &mut OperandGenerator::TempImmediate(&raw mut g, first_unused_slot_offset),
        );
        // Emit the tailcall instruction.
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            opcode,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            ZoneVector::<InstructionOperand>::size(&raw const (*buffer).instruction_args),
            ZoneVector::<InstructionOperand>::front(&raw mut (*buffer).instruction_args),
            ZoneVector::<InstructionOperand>::size(&raw const temps),
            if ZoneVector::<InstructionOperand>::empty(&raw const temps) {
                std::ptr::null_mut::<InstructionOperand>()
            } else {
                ZoneVector::<InstructionOperand>::front(&raw mut temps)
            },
        );
    }

    pub unsafe fn VisitGoto(this: *mut Self, target: *mut Block) {
        // jump to the next block.
        let mut g = OperandGenerator::new(this);
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kArchJmp,
            OperandGenerator::NoOutput(&raw mut g),
            OperandGenerator::Label(&raw mut g, target),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitReturn(this: *mut Self, node: OpIndex) {
        let ret_ = Operation::Cast::<ReturnOp>(Graph::Get(Self::schedule(this), node)) as *const ReturnOp;
        let mut g = OperandGenerator::new(this);
        let return_count = CallDescriptor::ReturnCount(Linkage::GetIncomingDescriptor(Self::linkage(this)));
        let input_count: i32 =
            if return_count == 0 { 1 } else { 1i32.wrapping_add(ReturnOp::return_values(ret_).size() as i32) };
        let value_locations = Zone::AllocateArray::<InstructionOperand>(Self::zone(this), input_count as usize);
        let pop_count = Graph::Get(Self::schedule(this), ReturnOp::pop_count(ret_).base) as *const Operation;
        if Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_dc9b0 }, { turboshaft_value_fdfc2 }>(pop_count)
            || Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_dc9b0 }, { turboshaft_value_bf85a }>(
                pop_count,
            )
        {
            *value_locations.add(0) =
                OperandGenerator::UseImmediate_OpIndex(&raw mut g, ReturnOp::pop_count(ret_).base);
        } else {
            *value_locations.add(0) = OperandGenerator::UseRegister(&raw mut g, ReturnOp::pop_count(ret_).base);
        }
        for i in 0..return_count {
            let loc = Linkage::GetReturnLocation(Self::linkage(this), i);
            *value_locations.add(i.wrapping_add(1)) =
                OperandGenerator::UseLocation(&raw mut g, *ReturnOp::return_values(ret_).op_index(i), loc);
        }
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            kArchRet,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            input_count as usize,
            value_locations,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitBranch(this: *mut Self, branch_node: OpIndex, tbranch: *mut Block, fbranch: *mut Block) {
        let branch = (*this).base.Cast::<BranchOp>(V_AnyOrNone::new_OpIndex(branch_node));
        Self::TryPrepareScheduleFirstProjection(this, BranchOp::condition(branch).base);
        let mut cont = FlagsContinuation::ForHintedBranch(kNotEqual, tbranch, fbranch, (*branch).hint);
        Self::VisitWordCompareZero(this, branch_node, BranchOp::condition(branch).base, &raw mut cont);
    }

    /// When a DeoptimizeIf/DeoptimizeUnless/Branch depends on a BinopOverflow, the
    /// InstructionSelector can sometimes generate a fuse instruction covering both
    /// the BinopOverflow and the DeoptIf/Branch, and the final emitted code will
    /// look like:
    ///
    ///     r = BinopOverflow
    ///     jo branch_target/deopt_target
    ///
    /// When this fusing fails, the final code looks like:
    ///
    ///     r = BinopOverflow
    ///     o = sete  // sets overflow bit
    ///     cmp o, 0
    ///     jnz branch_target/deopt_target
    ///
    /// To be able to fuse tue BinopOverflow and the DeoptIf/Branch, the 1st
    /// projection (Projection[0], which contains the actual result) must already be
    /// scheduled (and a few other conditions must be satisfied, see
    /// InstructionSelectorXXX::VisitWordCompareZero).
    /// TryPrepareScheduleFirstProjection is thus called from
    /// VisitDeoptimizeIf/VisitBranch and detects if the 1st
    /// projection could be scheduled now, and, if so, defines it.
    pub unsafe fn TryPrepareScheduleFirstProjection(this: *mut Self, maybe_projection: OpIndex) {
        // The DeoptimizeIf/Branch condition is not a projection.
        let projection = (*this).base.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ProjectionOp, { OperationT::<ProjectionOp>::turboshaft_opcode_f33da }>(V_AnyOrNone::new_OpIndex(maybe_projection));
        if projection.is_null() {
            return;
        }
        if (*projection).index != 1 {
            // The DeoptimizeIf/Branch isn't on the Projection[1]
            // (ie, not on the overflow bit of a BinopOverflow).
            return;
        }
        let node = ProjectionOp::input(projection).base;
        if !Self::InCurrentBlock(this, node) {
            // The projection input is not in the current block, so it shouldn't be
            // emitted now, so we don't need to eagerly schedule its Projection[0].
            return;
        }
        let binop = (*this).base.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<OverflowCheckedBinopOp, { OperationT::<OverflowCheckedBinopOp>::turboshaft_opcode_9a481 }>(V_AnyOrNone::new_OpIndex(node));
        let unop = (*this).base.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<OverflowCheckedUnaryOp, { OperationT::<OverflowCheckedUnaryOp>::turboshaft_opcode_762a8 }>(V_AnyOrNone::new_OpIndex(node));
        if binop.is_null() && unop.is_null() {
            return;
        }
        if !binop.is_null() {}
        let result = Self::FindProjection(this, node, 0);
        if !result.base.valid() || Self::IsDefined(this, result.value()) {
            // No Projection(0), or it's already defined.
            return;
        }
        if !Self::InCurrentBlock(this, result.value()) {
            // {result} wasn't planned to be scheduled in {current_block_}. To
            // avoid adding checks to see if it can still be scheduled now, we
            // just bail out.
            return;
        }
        // Checking if all uses of {result} that are in the current block have
        // already been Defined.
        // We also ignore Phi uses: if {result} is used in a Phi in the block in
        // which it is defined, this means that this block is a loop header, and
        // {result} back into it through the back edge. In this case, it's
        // normal to schedule {result} before the Phi that uses it.
        let range_1 = Self::turboshaft_uses(this, result.value());
        for use_ in rt::values(range_1.begin(), range_1.end()) {
            if !Self::IsDefined(this, use_)
                && Self::InCurrentBlock(this, use_)
                && !(*this)
                    .base
                    .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(
                        V_AnyOrNone::new_OpIndex(use_),
                    )
            {
                return;
            }
        }
        // Visiting the projection now. Note that this relies on the fact that
        // VisitProjection doesn't Emit something: if it did, then we could be
        // Emitting something after a Branch, which is invalid (Branch can only
        // be at the end of a block, and the end of a block must always be a
        // block terminator). (remember that we emit operation in reverse order,
        // so because we are doing TryPrepareScheduleFirstProjection before
        // actually emitting the Branch, it would be after in the final
        // instruction sequence, not before)
        Self::VisitProjection(this, result.value());
    }

    pub unsafe fn VisitDeoptimizeIf(this: *mut Self, node: OpIndex) {
        let deopt = (*this).base.Cast::<DeoptimizeIfOp>(V_AnyOrNone::new_OpIndex(node));
        Self::TryPrepareScheduleFirstProjection(this, DeoptimizeIfOp::condition(deopt).base);
        let mut cont = FlagsContinuation::ForDeoptimize(
            if (*deopt).negated { kEqual } else { kNotEqual },
            DeoptimizeParameters::reason((*deopt).parameters),
            node.id(),
            *DeoptimizeParameters::feedback((*deopt).parameters),
            DeoptimizeIfOp::frame_state(deopt),
        );
        Self::VisitWordCompareZero(this, node, DeoptimizeIfOp::condition(deopt).base, &raw mut cont);
    }

    pub unsafe fn VisitSelect(this: *mut Self, node: OpIndex) {
        let select = (*this).base.Cast::<SelectOp>(V_AnyOrNone::new_OpIndex(node));
        let mut cont =
            FlagsContinuation::ForSelect(kNotEqual, node, SelectOp::vtrue(select).base, SelectOp::vfalse(select).base);
        Self::VisitWordCompareZero(this, node, SelectOp::cond(select).base, &raw mut cont);
    }

    pub unsafe fn VisitWasmTrap(this: *mut Self, node: OpIndex) {
        let trap = (*this).base.Cast::<WasmTrapOp>(V_AnyOrNone::new_OpIndex(node));
        let mut g = OperandGenerator::new(this);
        let mut input = OperandGenerator::TempImmediate(&raw mut g, (*trap).trap_id);
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            kArchTrap,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            1,
            &raw mut input,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitTrapIf(this: *mut Self, node: OpIndex) {
        let trap_if = (*this).base.Cast::<TrapIfOp>(V_AnyOrNone::new_OpIndex(node));
        // FrameStates are only used for wasm traps inlined in JS. In that case the
        // trap node will be lowered (replaced) before instruction selection.
        // Therefore any TrapIf node has only one input.
        let mut cont =
            FlagsContinuation::ForTrap(if (*trap_if).negated { kEqual } else { kNotEqual }, (*trap_if).trap_id);
        Self::VisitWordCompareZero(this, node, TrapIfOp::condition(trap_if).base, &raw mut cont);
    }

    pub unsafe fn EmitIdentity(this: *mut Self, node: OpIndex) {
        Self::EmitIdentity_OpIndex(this, node, Operation::input((*this).base.Get(V_AnyOrNone::new_OpIndex(node)), 0));
    }

    pub unsafe fn EmitIdentity_OpIndex(this: *mut Self, node: OpIndex, input: OpIndex) {
        Self::MarkAsUsed(this, input);
        Self::MarkAsDefined(this, node);
        Self::SetRename(this, node, input);
    }

    pub unsafe fn VisitDeoptimize(
        this: *mut Self,
        reason: DeoptimizeReason,
        node_id: u32,
        feedback: *const FeedbackSource,
        frame_state: OpIndex,
    ) {
        let mut args = ZoneVector::<InstructionOperand>::new(Self::instruction_zone(this));
        Self::AppendDeoptimizeArguments(
            this,
            &raw mut args,
            reason,
            node_id,
            feedback,
            frame_state,
            deoptimize_kind::kEager,
        );
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            kArchDeoptimize,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            ZoneVector::<InstructionOperand>::size(&raw const args),
            ZoneVector::<InstructionOperand>::front(&raw mut args),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitDebugBreak(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
            this,
            kArchDebugBreak,
            OperandGenerator::NoOutput(&raw mut g),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitUnreachable(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
            this,
            kArchDebugBreak,
            OperandGenerator::NoOutput(&raw mut g),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitStaticAssert(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<StaticAssertOp>(V_AnyOrNone::new_OpIndex(node));
        let asserted = StaticAssertOp::condition(op).base;
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, (*this).broker_, true);
        let _scope = rt::guard(scope);
        rt::local!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os = rt::guard(os);
        op_shl_Operation_ref(os as *mut ostream, (*this).base.Get(V_AnyOrNone::new_OpIndex(asserted)));
        V8_Fatal(
            c"Expected Turbofan static assert to hold, but got non-true input:\n  %s".as_ptr(),
            rt::va!((*op).source),
        )
    }

    pub unsafe fn VisitComment(this: *mut Self, node: OpIndex) {
        let comment = Operation::Cast::<CommentOp>(Graph::Get(Self::turboshaft_graph(this), node)) as *const CommentOp;
        let mut operand = InstructionSequence::AddImmediate(
            Self::sequence(this),
            &Constant::new_isize((*comment).message as usize as isize),
        )
        .base;
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            kArchComment,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            1,
            &raw mut operand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitPause(this: *mut Self, node: OpIndex) {
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            kArchPause,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitRetain(this: *mut Self, node: OpIndex) {
        let retain = (*this).base.Cast::<RetainOp>(V_AnyOrNone::new_OpIndex(node));
        let mut g = OperandGenerator::new(this);
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kArchNop,
            OperandGenerator::NoOutput(&raw mut g),
            OperandGenerator::UseAny(&raw mut g, RetainOp::retained(retain).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    /// Visit the node for the control flow at the end of the block, generating
    /// code if necessary.
    pub unsafe fn VisitControl(this: *mut Self, block: *const Block) {
        let op = Block::turboshaft_LastOperation_Graph_ref_const_70277(block, Self::schedule(this)) as *const Operation;
        let node = Graph::Index(Self::schedule(this), op);
        let instruction_end = ZoneVector::<*mut Instruction>::size(&raw const (*this).instructions_) as i32;
        match (*op).opcode {
            opcode::kGoto => {
                Self::VisitGoto(this, (*Operation::Cast_const::<GotoOp>(op)).destination);
            }
            opcode::kReturn => {
                Self::VisitReturn(this, node);
            }
            opcode::kTailCall => {
                Self::VisitTailCall(this, node);
            }
            opcode::kDeoptimize => {
                let deoptimize = Operation::Cast_const::<DeoptimizeOp>(op);
                Self::VisitDeoptimize(
                    this,
                    DeoptimizeParameters::reason((*deoptimize).parameters),
                    node.id(),
                    DeoptimizeParameters::feedback((*deoptimize).parameters),
                    DeoptimizeOp::frame_state(deoptimize).base,
                );
            }
            opcode::kBranch => {
                let branch = Operation::Cast_const::<BranchOp>(op);
                let tbranch = (*branch).if_true;
                let fbranch = (*branch).if_false;
                if tbranch == fbranch {
                    Self::VisitGoto(this, tbranch);
                    // Cascade CCMP handled the branch.
                } else {
                    Self::VisitBranch(this, node, tbranch, fbranch);
                }
            }
            opcode::kSwitch => {
                let swtch = Operation::Cast_const::<SwitchOp>(op);
                let mut min_value: i32 = i32::MAX;
                let mut max_value: i32 = i32::MIN;
                let mut cases =
                    ZoneVector::<CaseInfo>::internal_new_usize_Zone_ptr_0b163((*swtch).cases.size(), Self::zone(this));
                let mut i: usize = 0;
                while i < (*swtch).cases.size() {
                    let c = (*swtch).cases.op_index(i) as *const SwitchOp_Case;
                    *ZoneVector::<CaseInfo>::op_index(&raw mut cases, i) =
                        CaseInfo { value: (*c).value, order: 0, branch: (*c).destination };
                    if min_value > (*c).value {
                        min_value = (*c).value;
                    }
                    if max_value < (*c).value {
                        max_value = (*c).value;
                    }
                    i = i.wrapping_add(1);
                }
                let sw = SwitchInfo::new(&raw const cases, min_value, max_value, (*swtch).default_case);
                Self::VisitSwitch(this, node, &raw const sw);
                return;
            }
            opcode::kCheckException => {
                let check = Operation::Cast_const::<CheckExceptionOp>(op);
                Self::VisitCall(
                    this,
                    CheckExceptionOp::throwing_operation(check).base,
                    (*check).catch_block,
                    (*check).effect_handlers,
                );
                Self::VisitGoto(this, (*check).didnt_throw_block);
                return;
            }
            opcode::kUnreachable => {
                Self::VisitUnreachable(this, node);
                return;
            }
            opcode::kStaticAssert => {
                Self::VisitStaticAssert(this, node);
                return;
            }
            opcode::kWasmTrap => {
                Self::VisitWasmTrap(this, node);
                return;
            }
            _ => {
                rt::local!(op_string, string);
                Operation::ToString(op_string, op);
                let _op_string = rt::guard(op_string);
                PrintF(
                    c"\x1b[31mNo ISEL support for: %s\x1b[m\n".as_ptr(),
                    rt::va!(string::__Cr_c_str_const_e0295(op_string)),
                );
                V8_Fatal(
                    c"Unexpected operation #%d:%s".as_ptr(),
                    rt::va!(node.id(), string::__Cr_c_str_const_e0295(op_string)),
                );
            }
        }
        if (*this).trace_turbo_ {
            let instruction_start = ZoneVector::<*mut Instruction>::size(&raw const (*this).instructions_) as i32;
            pair::<i32, i32>::__Cr_op_assign_T_a1b69(
                ZoneVector_pair_i32_i32::op_index(&raw mut (*this).instr_origins_, node.id() as usize),
                &mut pair::<i32, i32>::__Cr_new_T_T_155_a811d(instruction_start, instruction_end),
            );
        }
    }

    /// Visit the node and generate code, if any.
    pub unsafe fn VisitNode(this: *mut Self, node: OpIndex) {
        TickCounter::TickAndMaybeEnterSafepoint((*this).tick_counter_);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        match (*op).opcode {
            opcode::kBranch
            | opcode::kGoto
            | opcode::kReturn
            | opcode::kTailCall
            | opcode::kUnreachable
            | opcode::kDeoptimize
            | opcode::kSwitch
            | opcode::kCheckException
            | opcode::kWasmTrap => {
                // Those are already handled in VisitControl.
            }
            opcode::kParameter => {
                // Parameters should always be scheduled to the first block.
                let type_ = Linkage::GetParameterType(
                    Self::linkage(this),
                    (*Operation::Cast_const::<ParameterOp>(op)).parameter_index,
                );
                let mut rep = type_.representation();
                if op_eq_MaybeRegisterRepresentation(
                    (*Operation::Cast_const::<ParameterOp>(op)).rep.base,
                    RegisterRepresentation::Compressed().base,
                ) {
                    rep = machine_representation::kCompressed;
                }
                Self::MarkAsRepresentation(this, rep, node);
                Self::VisitParameter(this, node);
            }
            opcode::kChange => {
                let change = Operation::Cast_const::<ChangeOp>(op);
                Self::MarkAsRepresentation(this, (*change).to.base.machine_representation(), node);
                match (*change).kind {
                    change_op_kind::kFloatConversion => {
                        if op_eq_MaybeRegisterRepresentation(
                            (*change).from.base,
                            RegisterRepresentation::Float64().base,
                        ) {
                            Self::VisitTruncateFloat64ToFloat32(this, node);
                            return;
                        } else {
                            Self::VisitChangeFloat32ToFloat64(this, node);
                            return;
                        }
                    }
                    change_op_kind::kSignedFloatTruncateOverflowToMin
                    | change_op_kind::kUnsignedFloatTruncateOverflowToMin => {
                        let is_signed = (*change).kind == change_op_kind::kSignedFloatTruncateOverflowToMin;
                        match multi_7462((*change).from, (*change).to, is_signed, (*change).assumption) {
                            194 | 66 => {
                                Self::VisitTruncateFloat32ToInt32(this, node);
                                return;
                            }
                            130 | 2 => {
                                Self::VisitTruncateFloat32ToUint32(this, node);
                                return;
                            }
                            323 => {
                                Self::VisitChangeFloat64ToInt32(this, node);
                                return;
                            }
                            259 => {
                                Self::VisitChangeFloat64ToUint32(this, node);
                                return;
                            }
                            195 => {
                                Self::VisitRoundFloat64ToInt32(this, node);
                                return;
                            }
                            3 | 131 => {
                                Self::VisitTruncateFloat64ToUint32(this, node);
                                return;
                            }
                            331 => {
                                Self::VisitChangeFloat64ToInt64(this, node);
                                return;
                            }
                            267 => {
                                Self::VisitChangeFloat64ToUint64(this, node);
                                return;
                            }
                            203 | 75 => {
                                Self::VisitTruncateFloat64ToInt64(this, node);
                                return;
                            }
                            139 | 11 => {
                                Self::VisitChangeFloat64ToUint64(this, node);
                                return;
                            }
                            _ => {
                                // Invalid combination.
                                rt::fatal!(V8_Fatal, c"unreachable code");
                            }
                        }
                    }
                    change_op_kind::kJSFloatTruncate => {
                        Self::VisitTruncateFloat64ToWord32(this, node);
                        return;
                    }
                    change_op_kind::kJSFloat16TruncateWithBitcast => {
                        Self::VisitTruncateFloat64ToFloat16RawBits(this, node);
                        return;
                    }
                    change_op_kind::kJSFloat16ChangeWithBitcast => {
                        Self::VisitChangeFloat16RawBitsToFloat64(this, node);
                        return;
                    }
                    change_op_kind::kSignedToFloat => {
                        if op_eq_MaybeRegisterRepresentation((*change).from.base, RegisterRepresentation::Word32().base)
                        {
                            if op_eq_MaybeRegisterRepresentation(
                                (*change).to.base,
                                RegisterRepresentation::Float32().base,
                            ) {
                                Self::VisitRoundInt32ToFloat32(this, node);
                                return;
                            } else {
                                Self::VisitChangeInt32ToFloat64(this, node);
                                return;
                            }
                        } else if op_eq_MaybeRegisterRepresentation(
                            (*change).to.base,
                            RegisterRepresentation::Float32().base,
                        ) {
                            Self::VisitRoundInt64ToFloat32(this, node);
                            return;
                        } else if (*change).assumption == change_op_assumption::kReversible {
                            Self::VisitChangeInt64ToFloat64(this, node);
                            return;
                        } else {
                            Self::VisitRoundInt64ToFloat64(this, node);
                            return;
                        }
                    }
                    change_op_kind::kUnsignedToFloat => match multi_a9f8((*change).from, (*change).to) {
                        16 => {
                            Self::VisitRoundUint32ToFloat32(this, node);
                            return;
                        }
                        24 => {
                            Self::VisitChangeUint32ToFloat64(this, node);
                            return;
                        }
                        17 => {
                            Self::VisitRoundUint64ToFloat32(this, node);
                            return;
                        }
                        25 => {
                            Self::VisitRoundUint64ToFloat64(this, node);
                            return;
                        }
                        _ => {
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                    },
                    change_op_kind::kExtractHighHalf => {
                        Self::VisitFloat64ExtractHighWord32(this, node);
                        return;
                    }
                    change_op_kind::kExtractLowHalf => {
                        Self::VisitFloat64ExtractLowWord32(this, node);
                        return;
                    }
                    change_op_kind::kZeroExtend => {
                        Self::VisitChangeUint32ToUint64(this, node);
                        return;
                    }
                    change_op_kind::kSignExtend => {
                        Self::VisitChangeInt32ToInt64(this, node);
                        return;
                    }
                    change_op_kind::kTruncate => {
                        Self::MarkAsWord32(this, node);
                        Self::VisitTruncateInt64ToInt32(this, node);
                        return;
                    }
                    change_op_kind::kBitcast => match multi_a9f8((*change).from, (*change).to) {
                        16 => {
                            Self::VisitBitcastInt32ToFloat32(this, node);
                            return;
                        }
                        25 => {
                            Self::VisitBitcastInt64ToFloat64(this, node);
                            return;
                        }
                        2 => {
                            Self::VisitBitcastFloat32ToInt32(this, node);
                            return;
                        }
                        11 => {
                            Self::VisitBitcastFloat64ToInt64(this, node);
                            return;
                        }
                        _ => {
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                    },
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            opcode::kTryChange => {
                let try_change = Operation::Cast_const::<TryChangeOp>(op);
                Self::MarkAsRepresentation(this, (*try_change).to.base.base.machine_representation(), node);
                let is_signed = (*try_change).kind == try_change_op_kind::kSignedFloatTruncateOverflowUndefined;
                match multi_69c5((*try_change).from, (*try_change).to, is_signed) {
                    75 => {
                        Self::VisitTryTruncateFloat64ToInt64(this, node);
                    }
                    11 => {
                        Self::VisitTryTruncateFloat64ToUint64(this, node);
                    }
                    67 => {
                        Self::VisitTryTruncateFloat64ToInt32(this, node);
                    }
                    3 => {
                        Self::VisitTryTruncateFloat64ToUint32(this, node);
                    }
                    74 => {
                        Self::VisitTryTruncateFloat32ToInt64(this, node);
                    }
                    10 => {
                        Self::VisitTryTruncateFloat32ToUint64(this, node);
                    }
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
            }
            opcode::kConstant => {
                let constant = Operation::Cast_const::<ConstantOp>(op);
                match (*constant).kind {
                    constant_op_kind::kWord32
                    | constant_op_kind::kWord64
                    | constant_op_kind::kSmi
                    | constant_op_kind::kTaggedIndex
                    | constant_op_kind::kExternal => {}
                    constant_op_kind::kFloat32 => {
                        Self::MarkAsFloat32(this, node);
                    }
                    constant_op_kind::kFloat64 => {
                        Self::MarkAsFloat64(this, node);
                    }
                    constant_op_kind::kHeapObject | constant_op_kind::kTrustedHeapObject => {
                        Self::MarkAsTagged(this, node);
                    }
                    constant_op_kind::kCompressedHeapObject => {
                        Self::MarkAsCompressed(this, node);
                    }
                    constant_op_kind::kNumber => {
                        if !IsSmiDouble(Float64::get_scalar(&ConstantOp::number(constant))) {
                            Self::MarkAsTagged(this, node);
                        }
                    }
                    constant_op_kind::kRelocatableWasmCall
                    | constant_op_kind::kRelocatableWasmStubCall
                    | constant_op_kind::kRelocatableWasmCanonicalSignatureId
                    | constant_op_kind::kRelocatableWasmIndirectCallTarget
                    | constant_op_kind::kRelocatableWasmCodePointer => {}
                    _ => {}
                }
                Self::VisitConstant(this, node);
            }
            opcode::kWordUnary => {
                let unop = Operation::Cast_const::<WordUnaryOp>(op);
                if op_eq_MaybeRegisterRepresentation((*unop).rep.base.base, WordRepresentation::Word32().base.base) {
                    Self::MarkAsWord32(this, node);
                    match (*unop).kind {
                        word_unary_op_kind::kReverseBytes => {
                            Self::VisitWord32ReverseBytes(this, node);
                            return;
                        }
                        word_unary_op_kind::kCountLeadingZeros => {
                            Self::VisitWord32Clz(this, node);
                            return;
                        }
                        word_unary_op_kind::kCountTrailingZeros => {
                            Self::VisitWord32Ctz(this, node);
                            return;
                        }
                        word_unary_op_kind::kPopCount => {
                            Self::VisitWord32Popcnt(this, node);
                            return;
                        }
                        word_unary_op_kind::kSignExtend8 => {
                            Self::VisitSignExtendWord8ToInt32(this, node);
                            return;
                        }
                        word_unary_op_kind::kSignExtend16 => {
                            Self::VisitSignExtendWord16ToInt32(this, node);
                            return;
                        }
                        _ => {}
                    }
                } else {
                    Self::MarkAsWord64(this, node);
                    match (*unop).kind {
                        word_unary_op_kind::kReverseBytes => {
                            Self::VisitWord64ReverseBytes(this, node);
                            return;
                        }
                        word_unary_op_kind::kCountLeadingZeros => {
                            Self::VisitWord64Clz(this, node);
                            return;
                        }
                        word_unary_op_kind::kCountTrailingZeros => {
                            Self::VisitWord64Ctz(this, node);
                            return;
                        }
                        word_unary_op_kind::kPopCount => {
                            Self::VisitWord64Popcnt(this, node);
                            return;
                        }
                        word_unary_op_kind::kSignExtend8 => {
                            Self::VisitSignExtendWord8ToInt64(this, node);
                            return;
                        }
                        word_unary_op_kind::kSignExtend16 => {
                            Self::VisitSignExtendWord16ToInt64(this, node);
                            return;
                        }
                        _ => {}
                    }
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            opcode::kWordBinop => {
                let binop = Operation::Cast_const::<WordBinopOp>(op);
                if op_eq_MaybeRegisterRepresentation((*binop).rep.base.base, WordRepresentation::Word32().base.base) {
                    Self::MarkAsWord32(this, node);
                    match (*binop).kind {
                        word_binop_op_kind::kAdd => {
                            Self::VisitInt32Add(this, node);
                            return;
                        }
                        word_binop_op_kind::kMul => {
                            Self::VisitInt32Mul(this, node);
                            return;
                        }
                        word_binop_op_kind::kSignedMulOverflownBits => {
                            Self::VisitInt32MulHigh(this, node);
                            return;
                        }
                        word_binop_op_kind::kUnsignedMulOverflownBits => {
                            Self::VisitUint32MulHigh(this, node);
                            return;
                        }
                        word_binop_op_kind::kBitwiseAnd => {
                            Self::VisitWord32And(this, node);
                            return;
                        }
                        word_binop_op_kind::kBitwiseOr => {
                            Self::VisitWord32Or(this, node);
                            return;
                        }
                        word_binop_op_kind::kBitwiseXor => {
                            Self::VisitWord32Xor(this, node);
                            return;
                        }
                        word_binop_op_kind::kSub => {
                            Self::VisitInt32Sub(this, node);
                            return;
                        }
                        word_binop_op_kind::kSignedDiv => {
                            Self::VisitInt32Div(this, node);
                            return;
                        }
                        word_binop_op_kind::kUnsignedDiv => {
                            Self::VisitUint32Div(this, node);
                            return;
                        }
                        word_binop_op_kind::kSignedMod => {
                            Self::VisitInt32Mod(this, node);
                            return;
                        }
                        word_binop_op_kind::kUnsignedMod => {
                            Self::VisitUint32Mod(this, node);
                            return;
                        }
                        _ => {}
                    }
                } else {
                    Self::MarkAsWord64(this, node);
                    match (*binop).kind {
                        word_binop_op_kind::kAdd => {
                            Self::VisitInt64Add(this, node);
                            return;
                        }
                        word_binop_op_kind::kMul => {
                            Self::VisitInt64Mul(this, node);
                            return;
                        }
                        word_binop_op_kind::kSignedMulOverflownBits => {
                            Self::VisitInt64MulHigh(this, node);
                            return;
                        }
                        word_binop_op_kind::kUnsignedMulOverflownBits => {
                            Self::VisitUint64MulHigh(this, node);
                            return;
                        }
                        word_binop_op_kind::kBitwiseAnd => {
                            Self::VisitWord64And(this, node);
                            return;
                        }
                        word_binop_op_kind::kBitwiseOr => {
                            Self::VisitWord64Or(this, node);
                            return;
                        }
                        word_binop_op_kind::kBitwiseXor => {
                            Self::VisitWord64Xor(this, node);
                            return;
                        }
                        word_binop_op_kind::kSub => {
                            Self::VisitInt64Sub(this, node);
                            return;
                        }
                        word_binop_op_kind::kSignedDiv => {
                            Self::VisitInt64Div(this, node);
                            return;
                        }
                        word_binop_op_kind::kUnsignedDiv => {
                            Self::VisitUint64Div(this, node);
                            return;
                        }
                        word_binop_op_kind::kSignedMod => {
                            Self::VisitInt64Mod(this, node);
                            return;
                        }
                        word_binop_op_kind::kUnsignedMod => {
                            Self::VisitUint64Mod(this, node);
                            return;
                        }
                        _ => {}
                    }
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            opcode::kFloatUnary => {
                let unop = Operation::Cast_const::<FloatUnaryOp>(op);
                if op_eq_MaybeRegisterRepresentation((*unop).rep.base.base, RegisterRepresentation::Float32().base) {
                    Self::MarkAsFloat32(this, node);
                    match (*unop).kind {
                        float_unary_op_kind::kAbs => {
                            Self::VisitFloat32Abs(this, node);
                            return;
                        }
                        float_unary_op_kind::kNegate => {
                            Self::VisitFloat32Neg(this, node);
                            return;
                        }
                        float_unary_op_kind::kRoundDown => {
                            Self::VisitFloat32RoundDown(this, node);
                            return;
                        }
                        float_unary_op_kind::kRoundUp => {
                            Self::VisitFloat32RoundUp(this, node);
                            return;
                        }
                        float_unary_op_kind::kRoundToZero => {
                            Self::VisitFloat32RoundTruncate(this, node);
                            return;
                        }
                        float_unary_op_kind::kRoundTiesEven => {
                            Self::VisitFloat32RoundTiesEven(this, node);
                            return;
                        }
                        float_unary_op_kind::kSqrt => {
                            Self::VisitFloat32Sqrt(this, node);
                            return;
                        }
                        // Those operations are only supported on 64 bit.
                        float_unary_op_kind::kSilenceNaN
                        | float_unary_op_kind::kLog
                        | float_unary_op_kind::kLog2
                        | float_unary_op_kind::kLog10
                        | float_unary_op_kind::kLog1p
                        | float_unary_op_kind::kCbrt
                        | float_unary_op_kind::kExp
                        | float_unary_op_kind::kExpm1
                        | float_unary_op_kind::kSin
                        | float_unary_op_kind::kCos
                        | float_unary_op_kind::kSinh
                        | float_unary_op_kind::kCosh
                        | float_unary_op_kind::kAcos
                        | float_unary_op_kind::kAsin
                        | float_unary_op_kind::kAsinh
                        | float_unary_op_kind::kAcosh
                        | float_unary_op_kind::kTan
                        | float_unary_op_kind::kTanh
                        | float_unary_op_kind::kAtan
                        | float_unary_op_kind::kAtanh => {
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                        _ => {}
                    }
                } else {
                    Self::MarkAsFloat64(this, node);
                    match (*unop).kind {
                        float_unary_op_kind::kAbs => {
                            Self::VisitFloat64Abs(this, node);
                            return;
                        }
                        float_unary_op_kind::kNegate => {
                            Self::VisitFloat64Neg(this, node);
                            return;
                        }
                        float_unary_op_kind::kSilenceNaN => {
                            Self::VisitFloat64SilenceNaN(this, node);
                            return;
                        }
                        float_unary_op_kind::kRoundDown => {
                            Self::VisitFloat64RoundDown(this, node);
                            return;
                        }
                        float_unary_op_kind::kRoundUp => {
                            Self::VisitFloat64RoundUp(this, node);
                            return;
                        }
                        float_unary_op_kind::kRoundToZero => {
                            Self::VisitFloat64RoundTruncate(this, node);
                            return;
                        }
                        float_unary_op_kind::kRoundTiesEven => {
                            Self::VisitFloat64RoundTiesEven(this, node);
                            return;
                        }
                        float_unary_op_kind::kLog => {
                            Self::VisitFloat64Log(this, node);
                            return;
                        }
                        float_unary_op_kind::kLog2 => {
                            Self::VisitFloat64Log2(this, node);
                            return;
                        }
                        float_unary_op_kind::kLog10 => {
                            Self::VisitFloat64Log10(this, node);
                            return;
                        }
                        float_unary_op_kind::kLog1p => {
                            Self::VisitFloat64Log1p(this, node);
                            return;
                        }
                        float_unary_op_kind::kSqrt => {
                            Self::VisitFloat64Sqrt(this, node);
                            return;
                        }
                        float_unary_op_kind::kCbrt => {
                            Self::VisitFloat64Cbrt(this, node);
                            return;
                        }
                        float_unary_op_kind::kExp => {
                            Self::VisitFloat64Exp(this, node);
                            return;
                        }
                        float_unary_op_kind::kExpm1 => {
                            Self::VisitFloat64Expm1(this, node);
                            return;
                        }
                        float_unary_op_kind::kSin => {
                            Self::VisitFloat64Sin(this, node);
                            return;
                        }
                        float_unary_op_kind::kCos => {
                            Self::VisitFloat64Cos(this, node);
                            return;
                        }
                        float_unary_op_kind::kSinh => {
                            Self::VisitFloat64Sinh(this, node);
                            return;
                        }
                        float_unary_op_kind::kCosh => {
                            Self::VisitFloat64Cosh(this, node);
                            return;
                        }
                        float_unary_op_kind::kAcos => {
                            Self::VisitFloat64Acos(this, node);
                            return;
                        }
                        float_unary_op_kind::kAsin => {
                            Self::VisitFloat64Asin(this, node);
                            return;
                        }
                        float_unary_op_kind::kAsinh => {
                            Self::VisitFloat64Asinh(this, node);
                            return;
                        }
                        float_unary_op_kind::kAcosh => {
                            Self::VisitFloat64Acosh(this, node);
                            return;
                        }
                        float_unary_op_kind::kTan => {
                            Self::VisitFloat64Tan(this, node);
                            return;
                        }
                        float_unary_op_kind::kTanh => {
                            Self::VisitFloat64Tanh(this, node);
                            return;
                        }
                        float_unary_op_kind::kAtan => {
                            Self::VisitFloat64Atan(this, node);
                            return;
                        }
                        float_unary_op_kind::kAtanh => {
                            Self::VisitFloat64Atanh(this, node);
                            return;
                        }
                        _ => {}
                    }
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            opcode::kFloatBinop => {
                let binop = Operation::Cast_const::<FloatBinopOp>(op);
                if op_eq_MaybeRegisterRepresentation((*binop).rep.base.base, RegisterRepresentation::Float32().base) {
                    Self::MarkAsFloat32(this, node);
                    match (*binop).kind {
                        float_binop_op_kind::kAdd => {
                            Self::VisitFloat32Add(this, node);
                            return;
                        }
                        float_binop_op_kind::kSub => {
                            Self::VisitFloat32Sub(this, node);
                            return;
                        }
                        float_binop_op_kind::kMul => {
                            Self::VisitFloat32Mul(this, node);
                            return;
                        }
                        float_binop_op_kind::kDiv => {
                            Self::VisitFloat32Div(this, node);
                            return;
                        }
                        float_binop_op_kind::kMin => {
                            Self::VisitFloat32Min(this, node);
                            return;
                        }
                        float_binop_op_kind::kMax => {
                            Self::VisitFloat32Max(this, node);
                            return;
                        }
                        float_binop_op_kind::kMod | float_binop_op_kind::kPower | float_binop_op_kind::kAtan2 => {
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                        _ => {}
                    }
                } else {
                    Self::MarkAsFloat64(this, node);
                    match (*binop).kind {
                        float_binop_op_kind::kAdd => {
                            Self::VisitFloat64Add(this, node);
                            return;
                        }
                        float_binop_op_kind::kSub => {
                            Self::VisitFloat64Sub(this, node);
                            return;
                        }
                        float_binop_op_kind::kMul => {
                            Self::VisitFloat64Mul(this, node);
                            return;
                        }
                        float_binop_op_kind::kDiv => {
                            Self::VisitFloat64Div(this, node);
                            return;
                        }
                        float_binop_op_kind::kMod => {
                            Self::VisitFloat64Mod(this, node);
                            return;
                        }
                        float_binop_op_kind::kMin => {
                            Self::VisitFloat64Min(this, node);
                            return;
                        }
                        float_binop_op_kind::kMax => {
                            Self::VisitFloat64Max(this, node);
                            return;
                        }
                        float_binop_op_kind::kPower => {
                            Self::VisitFloat64Pow(this, node);
                            return;
                        }
                        float_binop_op_kind::kAtan2 => {
                            Self::VisitFloat64Atan2(this, node);
                            return;
                        }
                        _ => {}
                    }
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            opcode::kWord64AddSub128Binop => {
                let wideop = Operation::Cast_const::<Word64AddSub128BinopOp>(op);
                Self::MarkPairProjectionsAsWord64(this, node);
                match (*wideop).kind {
                    word64_add_sub128_binop_op_kind::kAdd => {
                        Self::VisitUint64Add128(this, node);
                        return;
                    }
                    word64_add_sub128_binop_op_kind::kSub => {
                        Self::VisitUint64Sub128(this, node);
                        return;
                    }
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            opcode::kWord64Add3 => {
                Self::MarkPairProjectionsAsWord64(this, node);
                Self::VisitUint64Add3WithCarry(this, node);
            }
            opcode::kWord64MulWide => {
                let wideop = Operation::Cast_const::<Word64MulWideOp>(op);
                Self::MarkPairProjectionsAsWord64(this, node);
                match (*wideop).kind {
                    word64_mul_wide_op_kind::kSigned => {
                        Self::VisitWord64MulWide(this, node, true);
                        return;
                    }
                    word64_mul_wide_op_kind::kUnsigned => {
                        Self::VisitWord64MulWide(this, node, false);
                        return;
                    }
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            opcode::kOverflowCheckedBinop => {
                let binop = Operation::Cast_const::<OverflowCheckedBinopOp>(op);
                if op_eq_MaybeRegisterRepresentation((*binop).rep.base.base, WordRepresentation::Word32().base.base) {
                    Self::MarkAsWord32(this, node);
                    match (*binop).kind {
                        overflow_checked_binop_op_kind::kSignedAdd => {
                            Self::VisitInt32AddWithOverflow(this, node);
                            return;
                        }
                        overflow_checked_binop_op_kind::kSignedMul => {
                            Self::VisitInt32MulWithOverflow(this, node);
                            return;
                        }
                        overflow_checked_binop_op_kind::kSignedSub => {
                            Self::VisitInt32SubWithOverflow(this, node);
                            return;
                        }
                        _ => {}
                    }
                } else {
                    Self::MarkAsWord64(this, node);
                    match (*binop).kind {
                        overflow_checked_binop_op_kind::kSignedAdd => {
                            Self::VisitInt64AddWithOverflow(this, node);
                            return;
                        }
                        overflow_checked_binop_op_kind::kSignedMul => {
                            Self::VisitInt64MulWithOverflow(this, node);
                            return;
                        }
                        overflow_checked_binop_op_kind::kSignedSub => {
                            Self::VisitInt64SubWithOverflow(this, node);
                            return;
                        }
                        _ => {}
                    }
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            opcode::kOverflowCheckedUnary => {
                let unop = Operation::Cast_const::<OverflowCheckedUnaryOp>(op);
                if op_eq_MaybeRegisterRepresentation((*unop).rep.base.base, WordRepresentation::Word32().base.base) {
                    Self::MarkAsWord32(this, node);
                    match (*unop).kind {
                        overflow_checked_unary_op_kind::kAbs => {
                            Self::VisitInt32AbsWithOverflow(this, node);
                            return;
                        }
                        _ => {}
                    }
                } else {
                    Self::MarkAsWord64(this, node);
                    match (*unop).kind {
                        overflow_checked_unary_op_kind::kAbs => {
                            Self::VisitInt64AbsWithOverflow(this, node);
                            return;
                        }
                        _ => {}
                    }
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            opcode::kShift => {
                let shift = Operation::Cast_const::<ShiftOp>(op);
                if op_eq_MaybeRegisterRepresentation((*shift).rep.base.base, RegisterRepresentation::Word32().base) {
                    Self::MarkAsWord32(this, node);
                    match (*shift).kind {
                        shift_op_kind::kShiftRightArithmeticShiftOutZeros | shift_op_kind::kShiftRightArithmetic => {
                            Self::VisitWord32Sar(this, node);
                            return;
                        }
                        shift_op_kind::kShiftRightLogical => {
                            Self::VisitWord32Shr(this, node);
                            return;
                        }
                        shift_op_kind::kShiftLeft => {
                            Self::VisitWord32Shl(this, node);
                            return;
                        }
                        shift_op_kind::kRotateRight => {
                            Self::VisitWord32Ror(this, node);
                            return;
                        }
                        shift_op_kind::kRotateLeft => {
                            Self::VisitWord32Rol(this, node);
                            return;
                        }
                        _ => {}
                    }
                } else {
                    Self::MarkAsWord64(this, node);
                    match (*shift).kind {
                        shift_op_kind::kShiftRightArithmeticShiftOutZeros | shift_op_kind::kShiftRightArithmetic => {
                            Self::VisitWord64Sar(this, node);
                            return;
                        }
                        shift_op_kind::kShiftRightLogical => {
                            Self::VisitWord64Shr(this, node);
                            return;
                        }
                        shift_op_kind::kShiftLeft => {
                            Self::VisitWord64Shl(this, node);
                            return;
                        }
                        shift_op_kind::kRotateRight => {
                            Self::VisitWord64Ror(this, node);
                            return;
                        }
                        shift_op_kind::kRotateLeft => {
                            Self::VisitWord64Rol(this, node);
                            return;
                        }
                        _ => {}
                    }
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            opcode::kCall => {
                // Process the call at `DidntThrow`, when we know if exceptions are caught
                // or not.
            }
            opcode::kDidntThrow => {
                if Block::begin((*this).current_block_).op_eq(node) {
                    // In this case, the Call has been generated at the `CheckException`
                    // already.
                } else {
                    Self::VisitCall(
                        this,
                        DidntThrowOp::throwing_operation(Operation::Cast_const::<DidntThrowOp>(op)),
                        std::ptr::null_mut::<Block>(),
                        base_Vector_02473::<EffectHandler>::new(),
                    );
                }
                Self::EmitIdentity(this, node);
            }
            opcode::kFrameConstant => {
                let constant = Operation::Cast_const::<FrameConstantOp>(op);
                let mut g = OperandGenerator::new(this);
                match (*constant).kind {
                    frame_constant_op_kind::kStackCheckOffset => {
                        Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
                            this,
                            kArchStackCheckOffset,
                            OperandGenerator::DefineAsRegister(&raw mut g, node),
                            0,
                            std::ptr::null_mut::<InstructionOperand>(),
                        );
                    }
                    frame_constant_op_kind::kFramePointer => {
                        Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
                            this,
                            kArchFramePointer,
                            OperandGenerator::DefineAsRegister(&raw mut g, node),
                            0,
                            std::ptr::null_mut::<InstructionOperand>(),
                        );
                    }
                    frame_constant_op_kind::kParentFramePointer => {
                        Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
                            this,
                            kArchParentFramePointer,
                            OperandGenerator::DefineAsRegister(&raw mut g, node),
                            0,
                            std::ptr::null_mut::<InstructionOperand>(),
                        );
                    }
                    _ => {}
                }
            }
            opcode::kStackPointerGreaterThan => {
                Self::VisitStackPointerGreaterThan(this, node);
            }
            opcode::kComparison => {
                let comparison = Operation::Cast_const::<ComparisonOp>(op);
                match multi_Kind_RegisterRepresentation((*comparison).kind, (*comparison).rep) {
                    0 => {
                        Self::VisitWord32Equal(this, node);
                    }
                    8 => {
                        Self::VisitWord64Equal(this, node);
                    }
                    16 => {
                        Self::VisitFloat32Equal(this, node);
                    }
                    24 => {
                        Self::VisitFloat64Equal(this, node);
                    }
                    32 => {
                        Self::VisitWord32Equal(this, node);
                    }
                    1 => {
                        Self::VisitInt32LessThan(this, node);
                    }
                    9 => {
                        Self::VisitInt64LessThan(this, node);
                    }
                    17 => {
                        Self::VisitFloat32LessThan(this, node);
                    }
                    25 => {
                        Self::VisitFloat64LessThan(this, node);
                    }
                    2 => {
                        Self::VisitInt32LessThanOrEqual(this, node);
                    }
                    10 => {
                        Self::VisitInt64LessThanOrEqual(this, node);
                    }
                    18 => {
                        Self::VisitFloat32LessThanOrEqual(this, node);
                    }
                    26 => {
                        Self::VisitFloat64LessThanOrEqual(this, node);
                    }
                    3 => {
                        Self::VisitUint32LessThan(this, node);
                    }
                    11 => {
                        Self::VisitUint64LessThan(this, node);
                    }
                    4 => {
                        Self::VisitUint32LessThanOrEqual(this, node);
                    }
                    12 => {
                        Self::VisitUint64LessThanOrEqual(this, node);
                    }
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
            }
            opcode::kLoad => {
                let load = Operation::Cast_const::<LoadOp>(op);
                let loaded_type = LoadOp::machine_type(load);
                Self::MarkAsRepresentation(this, loaded_type.representation(), node);
                if (*load).kind.maybe_unaligned() {
                    if loaded_type.representation() == machine_representation::kWord8
                        || Self::AlignmentRequirements().IsUnalignedLoadSupported(loaded_type.representation())
                    {
                        Self::VisitLoad(this, node);
                        return;
                    } else {
                        Self::VisitUnalignedLoad(this, node);
                        return;
                    }
                } else if (*load).kind.is_atomic() {
                    if op_eq_MaybeRegisterRepresentation((*load).result_rep.base, RegisterRepresentation::Word32().base)
                    {
                        Self::VisitWord32AtomicLoad(this, node);
                        return;
                    } else if op_eq_MaybeRegisterRepresentation(
                        (*load).result_rep.base,
                        RegisterRepresentation::Word64().base,
                    ) {
                        Self::VisitWord64AtomicLoad(this, node);
                        return;
                    } else if op_eq_MaybeRegisterRepresentation(
                        (*load).result_rep.base,
                        RegisterRepresentation::Tagged().base,
                    ) || op_eq_MaybeRegisterRepresentation(
                        (*load).result_rep.base,
                        RegisterRepresentation::Compressed().base,
                    ) {
                        if kTaggedSize == 4 {
                            Self::VisitWord32AtomicLoad(this, node);
                        } else {
                            Self::VisitWord64AtomicLoad(this, node);
                        }
                        return;
                    }
                } else if (*load).kind.with_trap_handler() {
                    Self::VisitTrappingLoad(this, node);
                    return;
                } else {
                    Self::VisitLoad(this, node);
                    return;
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            opcode::kLoadTrustedPointer => {
                Self::MarkAsTagged(this, node);
                Self::VisitLoadTrustedPointer(this, node);
            }
            opcode::kStore => {
                let store = Operation::Cast_const::<StoreOp>(op);
                let mut rep = (*store).stored_rep.ToMachineType().representation();
                if (*store).kind.maybe_unaligned() {
                    if rep == machine_representation::kWord8
                        || Self::AlignmentRequirements().IsUnalignedStoreSupported(rep)
                    {
                        Self::VisitStore(this, node);
                    } else {
                        Self::VisitUnalignedStore(this, node);
                    }
                } else if (*store).kind.is_atomic() {
                    if (*store).stored_rep.SizeInBytes() == 8 {
                        Self::VisitWord64AtomicStore(this, node);
                        return;
                    } else {
                        Self::VisitWord32AtomicStore(this, node);
                        return;
                    }
                } else if (*store).kind.with_trap_handler() {
                    Self::VisitTrappingStore(this, node);
                    return;
                } else {
                    Self::VisitStore(this, node);
                    return;
                }
            }
            opcode::kTaggedBitcast => {
                let cast = Operation::Cast_const::<TaggedBitcastOp>(op);
                match multi_a9f8((*cast).from, (*cast).to) {
                    4 => {
                        Self::MarkAsWord32(this, node);
                        Self::VisitBitcastSmiToWord(this, node);
                    }
                    12 => {
                        Self::MarkAsWord64(this, node);
                        Self::VisitBitcastTaggedToWord(this, node);
                    }
                    32 | 33 => {
                        if (*cast).kind == tagged_bitcast_op_kind::kSmi {
                            Self::MarkAsRepresentation(this, machine_representation::kTaggedSigned, node);
                            Self::EmitIdentity(this, node);
                        } else {
                            Self::MarkAsTagged(this, node);
                            Self::VisitBitcastWordToTagged(this, node);
                        }
                    }
                    5 => {
                        Self::MarkAsWord32(this, node);
                        if (*cast).kind == tagged_bitcast_op_kind::kSmi {
                            Self::VisitBitcastSmiToWord(this, node);
                        } else {
                            Self::VisitBitcastTaggedToWord(this, node);
                        }
                    }
                    _ => {
                        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
                    }
                }
            }
            opcode::kPhi => {
                Self::MarkAsRepresentation_RegisterRepresentation(
                    this,
                    (*Operation::Cast_const::<PhiOp>(op)).rep,
                    node,
                );
                Self::VisitPhi(this, node);
            }
            opcode::kProjection => {
                Self::VisitProjection(this, node);
            }
            opcode::kDeoptimizeIf => {
                Self::VisitDeoptimizeIf(this, node);
            }
            opcode::kTrapIf => {
                Self::VisitTrapIf(this, node);
            }
            opcode::kWasmFXArgBuffer => {
                Self::VisitWasmFXArgBuffer(this, node);
            }
            opcode::kCatchBlockBegin => {
                Self::MarkAsTagged(this, node);
                Self::VisitIfException(this, node);
            }
            opcode::kRetain => {
                Self::VisitRetain(this, node);
            }
            opcode::kOsrValue => {
                Self::MarkAsTagged(this, node);
                Self::VisitOsrValue(this, node);
            }
            opcode::kStackSlot => {
                Self::VisitStackSlot(this, node);
            }
            opcode::kFrameState => {
                // FrameState is covered as part of calls.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            opcode::kLoadRootRegister => {
                Self::VisitLoadRootRegister(this, node);
            }
            opcode::kAssumeMap => {
                // AssumeMap is used as a hint for optimization phases but does not
                // produce any code.
            }
            opcode::kDebugBreak => {
                Self::VisitDebugBreak(this, node);
            }
            opcode::kAbortCSADcheck => {
                Self::VisitAbortCSADcheck(this, node);
            }
            opcode::kSelect => {
                let select = Operation::Cast_const::<SelectOp>(op);
                // If there is a Select, then it should only be one that is supported by
                // the machine, and it should be meant to be implementation with cmove.
                Self::MarkAsRepresentation_RegisterRepresentation(this, (*select).rep, node);
                Self::VisitSelect(this, node);
            }
            opcode::kWord32PairBinop => {
                let binop = Operation::Cast_const::<Word32PairBinopOp>(op);
                Self::MarkPairProjectionsAsWord32(this, node);
                match (*binop).kind {
                    word32_pair_binop_op_kind::kAdd => {
                        Self::VisitInt32PairAdd(this, node);
                        return;
                    }
                    word32_pair_binop_op_kind::kSub => {
                        Self::VisitInt32PairSub(this, node);
                        return;
                    }
                    word32_pair_binop_op_kind::kMul => {
                        Self::VisitInt32PairMul(this, node);
                        return;
                    }
                    word32_pair_binop_op_kind::kShiftLeft => {
                        Self::VisitWord32PairShl(this, node);
                        return;
                    }
                    word32_pair_binop_op_kind::kShiftRightLogical => {
                        Self::VisitWord32PairShr(this, node);
                        return;
                    }
                    word32_pair_binop_op_kind::kShiftRightArithmetic => {
                        Self::VisitWord32PairSar(this, node);
                        return;
                    }
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            opcode::kAtomicWord32Pair | opcode::kBitcastWord32PairToFloat64 => {
                if (*op).opcode == opcode::kAtomicWord32Pair {
                    let atomic_op = Operation::Cast_const::<AtomicWord32PairOp>(op);
                    if (*atomic_op).kind != atomic_word32_pair_op_kind::kStore {
                        Self::MarkPairProjectionsAsWord32(this, node);
                    }
                    match (*atomic_op).kind {
                        atomic_word32_pair_op_kind::kAdd => {
                            Self::VisitWord32AtomicPairAdd(this, node);
                            return;
                        }
                        atomic_word32_pair_op_kind::kAnd => {
                            Self::VisitWord32AtomicPairAnd(this, node);
                            return;
                        }
                        atomic_word32_pair_op_kind::kCompareExchange => {
                            Self::VisitWord32AtomicPairCompareExchange(this, node);
                            return;
                        }
                        atomic_word32_pair_op_kind::kExchange => {
                            Self::VisitWord32AtomicPairExchange(this, node);
                            return;
                        }
                        atomic_word32_pair_op_kind::kLoad => {
                            Self::VisitWord32AtomicPairLoad(this, node);
                            return;
                        }
                        atomic_word32_pair_op_kind::kOr => {
                            Self::VisitWord32AtomicPairOr(this, node);
                            return;
                        }
                        atomic_word32_pair_op_kind::kSub => {
                            Self::VisitWord32AtomicPairSub(this, node);
                            return;
                        }
                        atomic_word32_pair_op_kind::kXor => {
                            Self::VisitWord32AtomicPairXor(this, node);
                            return;
                        }
                        atomic_word32_pair_op_kind::kStore => {
                            Self::VisitWord32AtomicPairStore(this, node);
                            return;
                        }
                        _ => {}
                    }
                }
                Self::MarkAsFloat64(this, node);
                Self::VisitBitcastWord32PairToFloat64(this, node);
            }
            opcode::kAtomicRMW => {
                let atomic_op = Operation::Cast_const::<AtomicRMWOp>(op);
                Self::MarkAsRepresentation_RegisterRepresentation(
                    this,
                    (*atomic_op).memory_rep.ToRegisterRepresentation(),
                    node,
                );
                if op_eq_MaybeRegisterRepresentation(
                    (*atomic_op).in_out_rep.base,
                    RegisterRepresentation::Word32().base,
                ) {
                    match (*atomic_op).bin_op {
                        atomic_rmw_op_bin_op::kAdd => {
                            Self::VisitWord32AtomicAdd(this, node);
                            return;
                        }
                        atomic_rmw_op_bin_op::kSub => {
                            Self::VisitWord32AtomicSub(this, node);
                            return;
                        }
                        atomic_rmw_op_bin_op::kAnd => {
                            Self::VisitWord32AtomicAnd(this, node);
                            return;
                        }
                        atomic_rmw_op_bin_op::kOr => {
                            Self::VisitWord32AtomicOr(this, node);
                            return;
                        }
                        atomic_rmw_op_bin_op::kXor => {
                            Self::VisitWord32AtomicXor(this, node);
                            return;
                        }
                        atomic_rmw_op_bin_op::kExchange => {
                            Self::VisitWord32AtomicExchange(this, node);
                            return;
                        }
                        atomic_rmw_op_bin_op::kCompareExchange => {
                            Self::VisitWord32AtomicCompareExchange(this, node);
                            return;
                        }
                        _ => {}
                    }
                } else if op_eq_MaybeRegisterRepresentation(
                    (*atomic_op).in_out_rep.base,
                    RegisterRepresentation::Word64().base,
                ) {
                    match (*atomic_op).bin_op {
                        atomic_rmw_op_bin_op::kAdd => {
                            Self::VisitWord64AtomicAdd(this, node);
                            return;
                        }
                        atomic_rmw_op_bin_op::kSub => {
                            Self::VisitWord64AtomicSub(this, node);
                            return;
                        }
                        atomic_rmw_op_bin_op::kAnd => {
                            Self::VisitWord64AtomicAnd(this, node);
                            return;
                        }
                        atomic_rmw_op_bin_op::kOr => {
                            Self::VisitWord64AtomicOr(this, node);
                            return;
                        }
                        atomic_rmw_op_bin_op::kXor => {
                            Self::VisitWord64AtomicXor(this, node);
                            return;
                        }
                        atomic_rmw_op_bin_op::kExchange => {
                            Self::VisitWord64AtomicExchange(this, node);
                            return;
                        }
                        atomic_rmw_op_bin_op::kCompareExchange => {
                            Self::VisitWord64AtomicCompareExchange(this, node);
                            return;
                        }
                        _ => {}
                    }
                } else {
                    let _cmp = CmpEQImpl_7eb8((*atomic_op).in_out_rep, RegisterRepresentation::Tagged());
                    rt::check!(_cmp, V8_Fatal, c"atomic_op.in_out_rep == Rep::Tagged()");
                    if (*atomic_op).bin_op == atomic_rmw_op_bin_op::kExchange {
                        Self::VisitTaggedAtomicExchange(this, node);
                        return;
                    }
                    let _cmp =
                        base_CmpEQImpl_T_T_424_b1995((*atomic_op).bin_op, atomic_rmw_op_bin_op::kCompareExchange);
                    rt::check!(_cmp, V8_Fatal, c"atomic_op.bin_op == AtomicRMWOp::BinOp::kCompareExchange");
                    Self::VisitTaggedAtomicCompareExchange(this, node);
                    return;
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            opcode::kMemoryBarrier => {
                Self::VisitMemoryBarrier(this, node);
            }
            opcode::kPause => {
                Self::VisitPause(this, node);
            }
            opcode::kComment => {
                Self::VisitComment(this, node);
            }
            opcode::kSimd128Constant => {
                let constant = Operation::Cast_const::<Simd128ConstantOp>(op);
                Self::MarkAsSimd128(this, node);
                if Simd128ConstantOp::IsZero(constant) {
                    Self::VisitS128Zero(this, node);
                    return;
                }
                Self::VisitS128Const(this, node);
            }
            opcode::kSimd128Unary
            | opcode::kSimd128Reduce
            | opcode::kSimd128Binop
            | opcode::kSimd128Shift
            | opcode::kSimd128Test
            | opcode::kSimd128Splat
            | opcode::kSimd128Shuffle
            | opcode::kSimd128ReplaceLane
            | opcode::kSimd128MoveLane
            | opcode::kSimd128ExtractLane
            | opcode::kSimd128LoadTransform => {
                'case: {
                    'case2: {
                        'case3: {
                            'case4: {
                                'case5: {
                                    'case6: {
                                        'case7: {
                                            'case8: {
                                                'case9: {
                                                    'case10: {
                                                        match (*op).opcode {
                                                            opcode::kSimd128Unary => {}
                                                            opcode::kSimd128Reduce => break 'case10,
                                                            opcode::kSimd128Binop => break 'case9,
                                                            opcode::kSimd128Shift => break 'case8,
                                                            opcode::kSimd128Test => break 'case7,
                                                            opcode::kSimd128Splat => break 'case6,
                                                            opcode::kSimd128Shuffle => break 'case5,
                                                            opcode::kSimd128ReplaceLane => break 'case4,
                                                            opcode::kSimd128MoveLane => break 'case3,
                                                            opcode::kSimd128ExtractLane => break 'case2,
                                                            _ => break 'case,
                                                        }
                                                        let unary = Operation::Cast_const::<Simd128UnaryOp>(op);
                                                        Self::MarkAsSimd128(this, node);
                                                        match (*unary).kind {
                                                            simd128_unary_op_kind::kS128Not => {
                                                                Self::VisitS128Not(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF32x4DemoteF64x2Zero => {
                                                                Self::VisitF32x4DemoteF64x2Zero(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF64x2PromoteLowF32x4 => {
                                                                Self::VisitF64x2PromoteLowF32x4(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI8x16Abs => {
                                                                Self::VisitI8x16Abs(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI8x16Neg => {
                                                                Self::VisitI8x16Neg(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI8x16Popcnt => {
                                                                Self::VisitI8x16Popcnt(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI16x8ExtAddPairwiseI8x16S => {
                                                                Self::VisitI16x8ExtAddPairwiseI8x16S(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI16x8ExtAddPairwiseI8x16U => {
                                                                Self::VisitI16x8ExtAddPairwiseI8x16U(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI32x4ExtAddPairwiseI16x8S => {
                                                                Self::VisitI32x4ExtAddPairwiseI16x8S(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI32x4ExtAddPairwiseI16x8U => {
                                                                Self::VisitI32x4ExtAddPairwiseI16x8U(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI16x8Abs => {
                                                                Self::VisitI16x8Abs(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI16x8Neg => {
                                                                Self::VisitI16x8Neg(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI32x4Abs => {
                                                                Self::VisitI32x4Abs(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI32x4Neg => {
                                                                Self::VisitI32x4Neg(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI64x2Abs => {
                                                                Self::VisitI64x2Abs(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI64x2Neg => {
                                                                Self::VisitI64x2Neg(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF32x4Abs => {
                                                                Self::VisitF32x4Abs(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF32x4Neg => {
                                                                Self::VisitF32x4Neg(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF32x4Sqrt => {
                                                                Self::VisitF32x4Sqrt(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF64x2Abs => {
                                                                Self::VisitF64x2Abs(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF64x2Neg => {
                                                                Self::VisitF64x2Neg(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF64x2Sqrt => {
                                                                Self::VisitF64x2Sqrt(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI32x4SConvertF32x4 => {
                                                                Self::VisitI32x4SConvertF32x4(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI32x4UConvertF32x4 => {
                                                                Self::VisitI32x4UConvertF32x4(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF32x4SConvertI32x4 => {
                                                                Self::VisitF32x4SConvertI32x4(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF32x4UConvertI32x4 => {
                                                                Self::VisitF32x4UConvertI32x4(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI32x4TruncSatF64x2SZero => {
                                                                Self::VisitI32x4TruncSatF64x2SZero(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI32x4TruncSatF64x2UZero => {
                                                                Self::VisitI32x4TruncSatF64x2UZero(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF64x2ConvertLowI32x4S => {
                                                                Self::VisitF64x2ConvertLowI32x4S(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF64x2ConvertLowI32x4U => {
                                                                Self::VisitF64x2ConvertLowI32x4U(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI32x4RelaxedTruncF32x4S => {
                                                                Self::VisitI32x4RelaxedTruncF32x4S(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI32x4RelaxedTruncF32x4U => {
                                                                Self::VisitI32x4RelaxedTruncF32x4U(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI32x4RelaxedTruncF64x2SZero => {
                                                                Self::VisitI32x4RelaxedTruncF64x2SZero(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI32x4RelaxedTruncF64x2UZero => {
                                                                Self::VisitI32x4RelaxedTruncF64x2UZero(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI16x8SConvertI8x16Low => {
                                                                Self::VisitI16x8SConvertI8x16Low(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI16x8SConvertI8x16High => {
                                                                Self::VisitI16x8SConvertI8x16High(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI16x8UConvertI8x16Low => {
                                                                Self::VisitI16x8UConvertI8x16Low(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI16x8UConvertI8x16High => {
                                                                Self::VisitI16x8UConvertI8x16High(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI32x4SConvertI16x8Low => {
                                                                Self::VisitI32x4SConvertI16x8Low(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI32x4SConvertI16x8High => {
                                                                Self::VisitI32x4SConvertI16x8High(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI32x4UConvertI16x8Low => {
                                                                Self::VisitI32x4UConvertI16x8Low(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI32x4UConvertI16x8High => {
                                                                Self::VisitI32x4UConvertI16x8High(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI64x2SConvertI32x4Low => {
                                                                Self::VisitI64x2SConvertI32x4Low(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI64x2SConvertI32x4High => {
                                                                Self::VisitI64x2SConvertI32x4High(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI64x2UConvertI32x4Low => {
                                                                Self::VisitI64x2UConvertI32x4Low(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI64x2UConvertI32x4High => {
                                                                Self::VisitI64x2UConvertI32x4High(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF16x8Abs => {
                                                                Self::VisitF16x8Abs(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF16x8Neg => {
                                                                Self::VisitF16x8Neg(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF16x8Sqrt => {
                                                                Self::VisitF16x8Sqrt(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF16x8Ceil => {
                                                                Self::VisitF16x8Ceil(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF16x8Floor => {
                                                                Self::VisitF16x8Floor(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF16x8Trunc => {
                                                                Self::VisitF16x8Trunc(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF16x8NearestInt => {
                                                                Self::VisitF16x8NearestInt(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI16x8SConvertF16x8 => {
                                                                Self::VisitI16x8SConvertF16x8(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kI16x8UConvertF16x8 => {
                                                                Self::VisitI16x8UConvertF16x8(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF16x8SConvertI16x8 => {
                                                                Self::VisitF16x8SConvertI16x8(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF16x8UConvertI16x8 => {
                                                                Self::VisitF16x8UConvertI16x8(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF16x8DemoteF32x4Zero => {
                                                                Self::VisitF16x8DemoteF32x4Zero(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF16x8DemoteF64x2Zero => {
                                                                Self::VisitF16x8DemoteF64x2Zero(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF32x4PromoteLowF16x8 => {
                                                                Self::VisitF32x4PromoteLowF16x8(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF32x4Ceil => {
                                                                Self::VisitF32x4Ceil(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF32x4Floor => {
                                                                Self::VisitF32x4Floor(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF32x4Trunc => {
                                                                Self::VisitF32x4Trunc(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF32x4NearestInt => {
                                                                Self::VisitF32x4NearestInt(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF64x2Ceil => {
                                                                Self::VisitF64x2Ceil(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF64x2Floor => {
                                                                Self::VisitF64x2Floor(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF64x2Trunc => {
                                                                Self::VisitF64x2Trunc(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kF64x2NearestInt => {
                                                                Self::VisitF64x2NearestInt(this, node);
                                                                return;
                                                            }
                                                            simd128_unary_op_kind::kSimd128ReverseBytes => {
                                                                Self::VisitSimd128ReverseBytes(this, node);
                                                                return;
                                                            }
                                                            _ => {}
                                                        }
                                                    }
                                                    let reduce = Operation::Cast_const::<Simd128ReduceOp>(op);
                                                    Self::MarkAsSimd128(this, node);
                                                    match (*reduce).kind {
                                                        simd128_reduce_op_kind::kI8x16AddReduce => {
                                                            Self::VisitI8x16AddReduce(this, node);
                                                            return;
                                                        }
                                                        simd128_reduce_op_kind::kI16x8AddReduce => {
                                                            Self::VisitI16x8AddReduce(this, node);
                                                            return;
                                                        }
                                                        simd128_reduce_op_kind::kI32x4AddReduce => {
                                                            Self::VisitI32x4AddReduce(this, node);
                                                            return;
                                                        }
                                                        simd128_reduce_op_kind::kI64x2AddReduce => {
                                                            Self::VisitI64x2AddReduce(this, node);
                                                            return;
                                                        }
                                                        simd128_reduce_op_kind::kF32x4AddReduce => {
                                                            Self::VisitF32x4AddReduce(this, node);
                                                            return;
                                                        }
                                                        simd128_reduce_op_kind::kF64x2AddReduce => {
                                                            Self::VisitF64x2AddReduce(this, node);
                                                            return;
                                                        }
                                                        _ => {}
                                                    }
                                                }
                                                let binop = Operation::Cast_const::<Simd128BinopOp>(op);
                                                Self::MarkAsSimd128(this, node);
                                                match (*binop).kind {
                                                    simd128_binop_op_kind::kI8x16Eq => {
                                                        Self::VisitI8x16Eq(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI8x16Ne => {
                                                        Self::VisitI8x16Ne(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI8x16GtS => {
                                                        Self::VisitI8x16GtS(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI8x16GtU => {
                                                        Self::VisitI8x16GtU(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI8x16GeS => {
                                                        Self::VisitI8x16GeS(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI8x16GeU => {
                                                        Self::VisitI8x16GeU(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8Eq => {
                                                        Self::VisitI16x8Eq(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8Ne => {
                                                        Self::VisitI16x8Ne(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8GtS => {
                                                        Self::VisitI16x8GtS(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8GtU => {
                                                        Self::VisitI16x8GtU(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8GeS => {
                                                        Self::VisitI16x8GeS(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8GeU => {
                                                        Self::VisitI16x8GeU(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI32x4Eq => {
                                                        Self::VisitI32x4Eq(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI32x4Ne => {
                                                        Self::VisitI32x4Ne(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI32x4GtS => {
                                                        Self::VisitI32x4GtS(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI32x4GtU => {
                                                        Self::VisitI32x4GtU(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI32x4GeS => {
                                                        Self::VisitI32x4GeS(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI32x4GeU => {
                                                        Self::VisitI32x4GeU(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF32x4Eq => {
                                                        Self::VisitF32x4Eq(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF32x4Ne => {
                                                        Self::VisitF32x4Ne(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF32x4Lt => {
                                                        Self::VisitF32x4Lt(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF32x4Le => {
                                                        Self::VisitF32x4Le(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF64x2Eq => {
                                                        Self::VisitF64x2Eq(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF64x2Ne => {
                                                        Self::VisitF64x2Ne(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF64x2Lt => {
                                                        Self::VisitF64x2Lt(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF64x2Le => {
                                                        Self::VisitF64x2Le(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kS128And => {
                                                        Self::VisitS128And(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kS128AndNot => {
                                                        Self::VisitS128AndNot(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kS128Or => {
                                                        Self::VisitS128Or(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kS128Xor => {
                                                        Self::VisitS128Xor(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI8x16SConvertI16x8 => {
                                                        Self::VisitI8x16SConvertI16x8(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI8x16UConvertI16x8 => {
                                                        Self::VisitI8x16UConvertI16x8(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI8x16Add => {
                                                        Self::VisitI8x16Add(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI8x16AddSatS => {
                                                        Self::VisitI8x16AddSatS(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI8x16AddSatU => {
                                                        Self::VisitI8x16AddSatU(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI8x16Sub => {
                                                        Self::VisitI8x16Sub(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI8x16SubSatS => {
                                                        Self::VisitI8x16SubSatS(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI8x16SubSatU => {
                                                        Self::VisitI8x16SubSatU(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI8x16MinS => {
                                                        Self::VisitI8x16MinS(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI8x16MinU => {
                                                        Self::VisitI8x16MinU(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI8x16MaxS => {
                                                        Self::VisitI8x16MaxS(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI8x16MaxU => {
                                                        Self::VisitI8x16MaxU(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI8x16RoundingAverageU => {
                                                        Self::VisitI8x16RoundingAverageU(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8Q15MulRSatS => {
                                                        Self::VisitI16x8Q15MulRSatS(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8SConvertI32x4 => {
                                                        Self::VisitI16x8SConvertI32x4(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8UConvertI32x4 => {
                                                        Self::VisitI16x8UConvertI32x4(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8Add => {
                                                        Self::VisitI16x8Add(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8AddSatS => {
                                                        Self::VisitI16x8AddSatS(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8AddSatU => {
                                                        Self::VisitI16x8AddSatU(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8Sub => {
                                                        Self::VisitI16x8Sub(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8SubSatS => {
                                                        Self::VisitI16x8SubSatS(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8SubSatU => {
                                                        Self::VisitI16x8SubSatU(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8Mul => {
                                                        Self::VisitI16x8Mul(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8MinS => {
                                                        Self::VisitI16x8MinS(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8MinU => {
                                                        Self::VisitI16x8MinU(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8MaxS => {
                                                        Self::VisitI16x8MaxS(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8MaxU => {
                                                        Self::VisitI16x8MaxU(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8RoundingAverageU => {
                                                        Self::VisitI16x8RoundingAverageU(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI32x4Add => {
                                                        Self::VisitI32x4Add(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI32x4Sub => {
                                                        Self::VisitI32x4Sub(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI32x4Mul => {
                                                        Self::VisitI32x4Mul(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI32x4MinS => {
                                                        Self::VisitI32x4MinS(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI32x4MinU => {
                                                        Self::VisitI32x4MinU(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI32x4MaxS => {
                                                        Self::VisitI32x4MaxS(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI32x4MaxU => {
                                                        Self::VisitI32x4MaxU(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI32x4DotI16x8S => {
                                                        Self::VisitI32x4DotI16x8S(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI64x2Add => {
                                                        Self::VisitI64x2Add(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI64x2Sub => {
                                                        Self::VisitI64x2Sub(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI64x2Mul => {
                                                        Self::VisitI64x2Mul(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI64x2Eq => {
                                                        Self::VisitI64x2Eq(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI64x2Ne => {
                                                        Self::VisitI64x2Ne(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI64x2GtS => {
                                                        Self::VisitI64x2GtS(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI64x2GeS => {
                                                        Self::VisitI64x2GeS(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF32x4Add => {
                                                        Self::VisitF32x4Add(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF32x4Sub => {
                                                        Self::VisitF32x4Sub(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF32x4Mul => {
                                                        Self::VisitF32x4Mul(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF32x4Div => {
                                                        Self::VisitF32x4Div(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF32x4Min => {
                                                        Self::VisitF32x4Min(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF32x4Max => {
                                                        Self::VisitF32x4Max(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF32x4Pmin => {
                                                        Self::VisitF32x4Pmin(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF32x4Pmax => {
                                                        Self::VisitF32x4Pmax(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF64x2Add => {
                                                        Self::VisitF64x2Add(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF64x2Sub => {
                                                        Self::VisitF64x2Sub(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF64x2Mul => {
                                                        Self::VisitF64x2Mul(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF64x2Div => {
                                                        Self::VisitF64x2Div(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF64x2Min => {
                                                        Self::VisitF64x2Min(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF64x2Max => {
                                                        Self::VisitF64x2Max(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF64x2Pmin => {
                                                        Self::VisitF64x2Pmin(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF64x2Pmax => {
                                                        Self::VisitF64x2Pmax(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF32x4RelaxedMin => {
                                                        Self::VisitF32x4RelaxedMin(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF32x4RelaxedMax => {
                                                        Self::VisitF32x4RelaxedMax(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF64x2RelaxedMin => {
                                                        Self::VisitF64x2RelaxedMin(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF64x2RelaxedMax => {
                                                        Self::VisitF64x2RelaxedMax(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8RelaxedQ15MulRS => {
                                                        Self::VisitI16x8RelaxedQ15MulRS(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8DotI8x16I7x16S => {
                                                        Self::VisitI16x8DotI8x16I7x16S(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8ExtMulLowI8x16S => {
                                                        Self::VisitI16x8ExtMulLowI8x16S(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8ExtMulHighI8x16S => {
                                                        Self::VisitI16x8ExtMulHighI8x16S(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8ExtMulLowI8x16U => {
                                                        Self::VisitI16x8ExtMulLowI8x16U(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI16x8ExtMulHighI8x16U => {
                                                        Self::VisitI16x8ExtMulHighI8x16U(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI32x4ExtMulLowI16x8S => {
                                                        Self::VisitI32x4ExtMulLowI16x8S(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI32x4ExtMulHighI16x8S => {
                                                        Self::VisitI32x4ExtMulHighI16x8S(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI32x4ExtMulLowI16x8U => {
                                                        Self::VisitI32x4ExtMulLowI16x8U(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI32x4ExtMulHighI16x8U => {
                                                        Self::VisitI32x4ExtMulHighI16x8U(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI64x2ExtMulLowI32x4S => {
                                                        Self::VisitI64x2ExtMulLowI32x4S(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI64x2ExtMulHighI32x4S => {
                                                        Self::VisitI64x2ExtMulHighI32x4S(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI64x2ExtMulLowI32x4U => {
                                                        Self::VisitI64x2ExtMulLowI32x4U(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI64x2ExtMulHighI32x4U => {
                                                        Self::VisitI64x2ExtMulHighI32x4U(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI8x16Swizzle => {
                                                        Self::VisitI8x16Swizzle(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI8x16RelaxedSwizzle => {
                                                        Self::VisitI8x16RelaxedSwizzle(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF16x8Add => {
                                                        Self::VisitF16x8Add(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF16x8Sub => {
                                                        Self::VisitF16x8Sub(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF16x8Mul => {
                                                        Self::VisitF16x8Mul(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF16x8Div => {
                                                        Self::VisitF16x8Div(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF16x8Min => {
                                                        Self::VisitF16x8Min(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF16x8Max => {
                                                        Self::VisitF16x8Max(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF16x8Pmin => {
                                                        Self::VisitF16x8Pmin(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF16x8Pmax => {
                                                        Self::VisitF16x8Pmax(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF16x8Eq => {
                                                        Self::VisitF16x8Eq(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF16x8Ne => {
                                                        Self::VisitF16x8Ne(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF16x8Lt => {
                                                        Self::VisitF16x8Lt(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kF16x8Le => {
                                                        Self::VisitF16x8Le(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI32x4AddPairwise => {
                                                        Self::VisitI32x4AddPairwise(this, node);
                                                        return;
                                                    }
                                                    simd128_binop_op_kind::kI32x4DotI8x16S => {
                                                        Self::VisitI32x4DotI8x16S(this, node);
                                                        return;
                                                    }
                                                    _ => {}
                                                }
                                            }
                                            let shift = Operation::Cast_const::<Simd128ShiftOp>(op);
                                            Self::MarkAsSimd128(this, node);
                                            match (*shift).kind {
                                                simd128_shift_op_kind::kI8x16Shl => {
                                                    Self::VisitI8x16Shl(this, node);
                                                    return;
                                                }
                                                simd128_shift_op_kind::kI8x16ShrS => {
                                                    Self::VisitI8x16ShrS(this, node);
                                                    return;
                                                }
                                                simd128_shift_op_kind::kI8x16ShrU => {
                                                    Self::VisitI8x16ShrU(this, node);
                                                    return;
                                                }
                                                simd128_shift_op_kind::kI16x8Shl => {
                                                    Self::VisitI16x8Shl(this, node);
                                                    return;
                                                }
                                                simd128_shift_op_kind::kI16x8ShrS => {
                                                    Self::VisitI16x8ShrS(this, node);
                                                    return;
                                                }
                                                simd128_shift_op_kind::kI16x8ShrU => {
                                                    Self::VisitI16x8ShrU(this, node);
                                                    return;
                                                }
                                                simd128_shift_op_kind::kI32x4Shl => {
                                                    Self::VisitI32x4Shl(this, node);
                                                    return;
                                                }
                                                simd128_shift_op_kind::kI32x4ShrS => {
                                                    Self::VisitI32x4ShrS(this, node);
                                                    return;
                                                }
                                                simd128_shift_op_kind::kI32x4ShrU => {
                                                    Self::VisitI32x4ShrU(this, node);
                                                    return;
                                                }
                                                simd128_shift_op_kind::kI64x2Shl => {
                                                    Self::VisitI64x2Shl(this, node);
                                                    return;
                                                }
                                                simd128_shift_op_kind::kI64x2ShrS => {
                                                    Self::VisitI64x2ShrS(this, node);
                                                    return;
                                                }
                                                simd128_shift_op_kind::kI64x2ShrU => {
                                                    Self::VisitI64x2ShrU(this, node);
                                                    return;
                                                }
                                                _ => {}
                                            }
                                        }
                                        let test = Operation::Cast_const::<Simd128TestOp>(op);
                                        Self::MarkAsWord32(this, node);
                                        match (*test).kind {
                                            simd128_test_op_kind::kV128AnyTrue => {
                                                Self::VisitV128AnyTrue(this, node);
                                                return;
                                            }
                                            simd128_test_op_kind::kI8x16AllTrue => {
                                                Self::VisitI8x16AllTrue(this, node);
                                                return;
                                            }
                                            simd128_test_op_kind::kI8x16BitMask => {
                                                Self::VisitI8x16BitMask(this, node);
                                                return;
                                            }
                                            simd128_test_op_kind::kI16x8AllTrue => {
                                                Self::VisitI16x8AllTrue(this, node);
                                                return;
                                            }
                                            simd128_test_op_kind::kI16x8BitMask => {
                                                Self::VisitI16x8BitMask(this, node);
                                                return;
                                            }
                                            simd128_test_op_kind::kI32x4AllTrue => {
                                                Self::VisitI32x4AllTrue(this, node);
                                                return;
                                            }
                                            simd128_test_op_kind::kI32x4BitMask => {
                                                Self::VisitI32x4BitMask(this, node);
                                                return;
                                            }
                                            simd128_test_op_kind::kI64x2AllTrue => {
                                                Self::VisitI64x2AllTrue(this, node);
                                                return;
                                            }
                                            simd128_test_op_kind::kI64x2BitMask => {
                                                Self::VisitI64x2BitMask(this, node);
                                                return;
                                            }
                                            _ => {}
                                        }
                                    }
                                    let splat = Operation::Cast_const::<Simd128SplatOp>(op);
                                    Self::MarkAsSimd128(this, node);
                                    match (*splat).kind {
                                        simd128_splat_op_kind::kI8x16 => {
                                            Self::VisitI8x16Splat(this, node);
                                            return;
                                        }
                                        simd128_splat_op_kind::kI16x8 => {
                                            Self::VisitI16x8Splat(this, node);
                                            return;
                                        }
                                        simd128_splat_op_kind::kI32x4 => {
                                            Self::VisitI32x4Splat(this, node);
                                            return;
                                        }
                                        simd128_splat_op_kind::kI64x2 => {
                                            Self::VisitI64x2Splat(this, node);
                                            return;
                                        }
                                        simd128_splat_op_kind::kF32x4 => {
                                            Self::VisitF32x4Splat(this, node);
                                            return;
                                        }
                                        simd128_splat_op_kind::kF64x2 => {
                                            Self::VisitF64x2Splat(this, node);
                                            return;
                                        }
                                        simd128_splat_op_kind::kF16x8 => {
                                            Self::VisitF16x8Splat(this, node);
                                            return;
                                        }
                                        _ => {}
                                    }
                                }
                                Self::MarkAsSimd128(this, node);
                                let shuffle = Operation::Cast_const::<Simd128ShuffleOp>(op);
                                match (*shuffle).kind {
                                    simd128_shuffle_op_kind::kI8x1 => {
                                        Self::VisitI8x1Shuffle(this, node);
                                        return;
                                    }
                                    simd128_shuffle_op_kind::kI8x2 => {
                                        Self::VisitI8x2Shuffle(this, node);
                                        return;
                                    }
                                    simd128_shuffle_op_kind::kI8x4 => {
                                        Self::VisitI8x4Shuffle(this, node);
                                        return;
                                    }
                                    simd128_shuffle_op_kind::kI8x8 => {
                                        Self::VisitI8x8Shuffle(this, node);
                                        return;
                                    }
                                    simd128_shuffle_op_kind::kI8x16 => {
                                        Self::VisitI8x16Shuffle(this, node);
                                        return;
                                    }
                                    _ => {}
                                }
                            }
                            let replace = Operation::Cast_const::<Simd128ReplaceLaneOp>(op);
                            Self::MarkAsSimd128(this, node);
                            match (*replace).kind {
                                simd128_replace_lane_op_kind::kI8x16 => {
                                    Self::VisitI8x16ReplaceLane(this, node);
                                    return;
                                }
                                simd128_replace_lane_op_kind::kI16x8 => {
                                    Self::VisitI16x8ReplaceLane(this, node);
                                    return;
                                }
                                simd128_replace_lane_op_kind::kI32x4 => {
                                    Self::VisitI32x4ReplaceLane(this, node);
                                    return;
                                }
                                simd128_replace_lane_op_kind::kI64x2 => {
                                    Self::VisitI64x2ReplaceLane(this, node);
                                    return;
                                }
                                simd128_replace_lane_op_kind::kF16x8 => {
                                    Self::VisitF16x8ReplaceLane(this, node);
                                    return;
                                }
                                simd128_replace_lane_op_kind::kF32x4 => {
                                    Self::VisitF32x4ReplaceLane(this, node);
                                    return;
                                }
                                simd128_replace_lane_op_kind::kF64x2 => {
                                    Self::VisitF64x2ReplaceLane(this, node);
                                    return;
                                }
                                _ => {}
                            }
                        }
                        let move_ = Operation::Cast_const::<Simd128MoveLaneOp>(op);
                        Self::MarkAsSimd128(this, node);
                        match (*move_).kind {
                            simd128_replace_lane_op_kind::kI8x16 => {
                                Self::VisitI8x16MoveLane(this, node);
                                return;
                            }
                            simd128_replace_lane_op_kind::kI16x8 => {
                                Self::VisitI16x8MoveLane(this, node);
                                return;
                            }
                            simd128_replace_lane_op_kind::kI32x4 => {
                                Self::VisitI32x4MoveLane(this, node);
                                return;
                            }
                            simd128_replace_lane_op_kind::kI64x2 => {
                                Self::VisitI64x2MoveLane(this, node);
                                return;
                            }
                            simd128_replace_lane_op_kind::kF16x8 => {
                                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
                            }
                            simd128_replace_lane_op_kind::kF32x4 => {
                                Self::VisitF32x4MoveLane(this, node);
                                return;
                            }
                            simd128_replace_lane_op_kind::kF64x2 => {
                                Self::VisitF64x2MoveLane(this, node);
                                return;
                            }
                            _ => {}
                        }
                    }
                    let extract = Operation::Cast_const::<Simd128ExtractLaneOp>(op);
                    match (*extract).kind {
                        simd128_extract_lane_op_kind::kI8x16S => {
                            Self::MarkAsWord32(this, node);
                            Self::VisitI8x16ExtractLaneS(this, node);
                            return;
                        }
                        simd128_extract_lane_op_kind::kI8x16U => {
                            Self::MarkAsWord32(this, node);
                            Self::VisitI8x16ExtractLaneU(this, node);
                            return;
                        }
                        simd128_extract_lane_op_kind::kI16x8S => {
                            Self::MarkAsWord32(this, node);
                            Self::VisitI16x8ExtractLaneS(this, node);
                            return;
                        }
                        simd128_extract_lane_op_kind::kI16x8U => {
                            Self::MarkAsWord32(this, node);
                            Self::VisitI16x8ExtractLaneU(this, node);
                            return;
                        }
                        simd128_extract_lane_op_kind::kI32x4 => {
                            Self::MarkAsWord32(this, node);
                            Self::VisitI32x4ExtractLane(this, node);
                            return;
                        }
                        simd128_extract_lane_op_kind::kI64x2 => {
                            Self::MarkAsWord64(this, node);
                            Self::VisitI64x2ExtractLane(this, node);
                            return;
                        }
                        simd128_extract_lane_op_kind::kF16x8 => {
                            Self::MarkAsFloat32(this, node);
                            Self::VisitF16x8ExtractLane(this, node);
                            return;
                        }
                        simd128_extract_lane_op_kind::kF32x4 => {
                            Self::MarkAsFloat32(this, node);
                            Self::VisitF32x4ExtractLane(this, node);
                            return;
                        }
                        simd128_extract_lane_op_kind::kF64x2 => {
                            Self::MarkAsFloat64(this, node);
                            Self::VisitF64x2ExtractLane(this, node);
                            return;
                        }
                        _ => {}
                    }
                }
                Self::MarkAsSimd128(this, node);
                Self::VisitLoadTransform(this, node);
            }
            opcode::kSimd128LaneMemory => {
                let memory = Operation::Cast_const::<Simd128LaneMemoryOp>(op);
                Self::MarkAsSimd128(this, node);
                if (*memory).mode == simd128_lane_memory_op_mode::kLoad {
                    Self::VisitLoadLane(this, node);
                } else {
                    Self::VisitStoreLane(this, node);
                }
            }
            opcode::kSimd128Ternary | opcode::kSimd128LoadPairDeinterleave => {
                if (*op).opcode == opcode::kSimd128Ternary {
                    let ternary = Operation::Cast_const::<Simd128TernaryOp>(op);
                    Self::MarkAsSimd128(this, node);
                    match (*ternary).kind {
                        simd128_ternary_op_kind::kS128Select => {
                            Self::VisitS128Select(this, node);
                            return;
                        }
                        simd128_ternary_op_kind::kI8x16RelaxedLaneSelect => {
                            Self::VisitI8x16RelaxedLaneSelect(this, node);
                            return;
                        }
                        simd128_ternary_op_kind::kI16x8RelaxedLaneSelect => {
                            Self::VisitI16x8RelaxedLaneSelect(this, node);
                            return;
                        }
                        simd128_ternary_op_kind::kI32x4RelaxedLaneSelect => {
                            Self::VisitI32x4RelaxedLaneSelect(this, node);
                            return;
                        }
                        simd128_ternary_op_kind::kI64x2RelaxedLaneSelect => {
                            Self::VisitI64x2RelaxedLaneSelect(this, node);
                            return;
                        }
                        simd128_ternary_op_kind::kF32x4Qfma => {
                            Self::VisitF32x4Qfma(this, node);
                            return;
                        }
                        simd128_ternary_op_kind::kF32x4Qfms => {
                            Self::VisitF32x4Qfms(this, node);
                            return;
                        }
                        simd128_ternary_op_kind::kF64x2Qfma => {
                            Self::VisitF64x2Qfma(this, node);
                            return;
                        }
                        simd128_ternary_op_kind::kF64x2Qfms => {
                            Self::VisitF64x2Qfms(this, node);
                            return;
                        }
                        simd128_ternary_op_kind::kI32x4DotI8x16I7x16AddS => {
                            Self::VisitI32x4DotI8x16I7x16AddS(this, node);
                            return;
                        }
                        simd128_ternary_op_kind::kF16x8Qfma => {
                            Self::VisitF16x8Qfma(this, node);
                            return;
                        }
                        simd128_ternary_op_kind::kF16x8Qfms => {
                            Self::VisitF16x8Qfms(this, node);
                            return;
                        }
                        _ => {}
                    }
                }
                let projection0 = Self::FindProjection(this, node, 0);
                Self::MarkAsSimd128(this, projection0.value());
                let projection1 = Self::FindProjection(this, node, 1);
                Self::MarkAsSimd128(this, projection1.value());
                Self::VisitSimd128LoadPairDeinterleave(this, node);
            }
            // SIMD256
            opcode::kSimd256Constant => {
                let constant = Operation::Cast_const::<Simd256ConstantOp>(op);
                Self::MarkAsSimd256(this, node);
                if Simd256ConstantOp::IsZero(constant) {
                    Self::VisitS256Zero(this, node);
                    return;
                }
                Self::VisitS256Const(this, node);
            }
            opcode::kSimd256Extract128Lane => {
                Self::MarkAsSimd128(this, node);
                Self::VisitExtractF128(this, node);
            }
            opcode::kSimd256LoadTransform => {
                Self::MarkAsSimd256(this, node);
                Self::VisitSimd256LoadTransform(this, node);
            }
            opcode::kSimd256Unary
            | opcode::kSimd256Binop
            | opcode::kSimd256Shift
            | opcode::kSimd256Ternary
            | opcode::kSimd256Splat
            | opcode::kSimd256Shufd => {
                'case: {
                    'case2: {
                        'case3: {
                            'case4: {
                                'case5: {
                                    match (*op).opcode {
                                        opcode::kSimd256Unary => {}
                                        opcode::kSimd256Binop => break 'case5,
                                        opcode::kSimd256Shift => break 'case4,
                                        opcode::kSimd256Ternary => break 'case3,
                                        opcode::kSimd256Splat => break 'case2,
                                        _ => break 'case,
                                    }
                                    let unary = Operation::Cast_const::<Simd256UnaryOp>(op);
                                    Self::MarkAsSimd256(this, node);
                                    match (*unary).kind {
                                        simd256_unary_op_kind::kS256Not => {
                                            Self::VisitS256Not(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kI8x32Abs => {
                                            Self::VisitI8x32Abs(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kI8x32Neg => {
                                            Self::VisitI8x32Neg(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kI16x16ExtAddPairwiseI8x32S => {
                                            Self::VisitI16x16ExtAddPairwiseI8x32S(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kI16x16ExtAddPairwiseI8x32U => {
                                            Self::VisitI16x16ExtAddPairwiseI8x32U(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kI32x8ExtAddPairwiseI16x16S => {
                                            Self::VisitI32x8ExtAddPairwiseI16x16S(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kI32x8ExtAddPairwiseI16x16U => {
                                            Self::VisitI32x8ExtAddPairwiseI16x16U(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kI16x16Abs => {
                                            Self::VisitI16x16Abs(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kI16x16Neg => {
                                            Self::VisitI16x16Neg(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kI32x8Abs => {
                                            Self::VisitI32x8Abs(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kI32x8Neg => {
                                            Self::VisitI32x8Neg(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kF32x8Abs => {
                                            Self::VisitF32x8Abs(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kF32x8Neg => {
                                            Self::VisitF32x8Neg(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kF32x8Sqrt => {
                                            Self::VisitF32x8Sqrt(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kF64x4Abs => {
                                            Self::VisitF64x4Abs(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kF64x4Neg => {
                                            Self::VisitF64x4Neg(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kF64x4Sqrt => {
                                            Self::VisitF64x4Sqrt(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kI32x8UConvertF32x8 => {
                                            Self::VisitI32x8UConvertF32x8(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kI32x8SConvertF32x8 => {
                                            Self::VisitI32x8SConvertF32x8(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kF32x8UConvertI32x8 => {
                                            Self::VisitF32x8UConvertI32x8(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kF32x8SConvertI32x8 => {
                                            Self::VisitF32x8SConvertI32x8(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kI32x8RelaxedTruncF32x8S => {
                                            Self::VisitI32x8RelaxedTruncF32x8S(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kI32x8RelaxedTruncF32x8U => {
                                            Self::VisitI32x8RelaxedTruncF32x8U(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kF32x8Ceil => {
                                            Self::VisitF32x8Ceil(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kF32x8Floor => {
                                            Self::VisitF32x8Floor(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kF32x8Trunc => {
                                            Self::VisitF32x8Trunc(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kF32x8NearestInt => {
                                            Self::VisitF32x8NearestInt(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kI16x16SConvertI8x16 => {
                                            Self::VisitI16x16SConvertI8x16(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kI16x16UConvertI8x16 => {
                                            Self::VisitI16x16UConvertI8x16(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kI32x8SConvertI16x8 => {
                                            Self::VisitI32x8SConvertI16x8(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kI32x8UConvertI16x8 => {
                                            Self::VisitI32x8UConvertI16x8(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kI64x4SConvertI32x4 => {
                                            Self::VisitI64x4SConvertI32x4(this, node);
                                            return;
                                        }
                                        simd256_unary_op_kind::kI64x4UConvertI32x4 => {
                                            Self::VisitI64x4UConvertI32x4(this, node);
                                            return;
                                        }
                                        _ => {}
                                    }
                                }
                                let binop = Operation::Cast_const::<Simd256BinopOp>(op);
                                Self::MarkAsSimd256(this, node);
                                match (*binop).kind {
                                    simd256_binop_op_kind::kI8x32Eq => {
                                        Self::VisitI8x32Eq(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI8x32Ne => {
                                        Self::VisitI8x32Ne(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI8x32GtS => {
                                        Self::VisitI8x32GtS(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI8x32GtU => {
                                        Self::VisitI8x32GtU(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI8x32GeS => {
                                        Self::VisitI8x32GeS(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI8x32GeU => {
                                        Self::VisitI8x32GeU(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16Eq => {
                                        Self::VisitI16x16Eq(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16Ne => {
                                        Self::VisitI16x16Ne(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16GtS => {
                                        Self::VisitI16x16GtS(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16GtU => {
                                        Self::VisitI16x16GtU(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16GeS => {
                                        Self::VisitI16x16GeS(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16GeU => {
                                        Self::VisitI16x16GeU(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI32x8Eq => {
                                        Self::VisitI32x8Eq(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI32x8Ne => {
                                        Self::VisitI32x8Ne(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI32x8GtS => {
                                        Self::VisitI32x8GtS(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI32x8GtU => {
                                        Self::VisitI32x8GtU(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI32x8GeS => {
                                        Self::VisitI32x8GeS(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI32x8GeU => {
                                        Self::VisitI32x8GeU(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF32x8Eq => {
                                        Self::VisitF32x8Eq(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF32x8Ne => {
                                        Self::VisitF32x8Ne(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF32x8Lt => {
                                        Self::VisitF32x8Lt(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF32x8Le => {
                                        Self::VisitF32x8Le(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF64x4Eq => {
                                        Self::VisitF64x4Eq(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF64x4Ne => {
                                        Self::VisitF64x4Ne(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF64x4Lt => {
                                        Self::VisitF64x4Lt(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF64x4Le => {
                                        Self::VisitF64x4Le(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kS256And => {
                                        Self::VisitS256And(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kS256AndNot => {
                                        Self::VisitS256AndNot(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kS256Or => {
                                        Self::VisitS256Or(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kS256Xor => {
                                        Self::VisitS256Xor(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI8x32SConvertI16x16 => {
                                        Self::VisitI8x32SConvertI16x16(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI8x32UConvertI16x16 => {
                                        Self::VisitI8x32UConvertI16x16(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI8x32Add => {
                                        Self::VisitI8x32Add(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI8x32AddSatS => {
                                        Self::VisitI8x32AddSatS(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI8x32AddSatU => {
                                        Self::VisitI8x32AddSatU(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI8x32Sub => {
                                        Self::VisitI8x32Sub(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI8x32SubSatS => {
                                        Self::VisitI8x32SubSatS(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI8x32SubSatU => {
                                        Self::VisitI8x32SubSatU(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI8x32MinS => {
                                        Self::VisitI8x32MinS(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI8x32MinU => {
                                        Self::VisitI8x32MinU(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI8x32MaxS => {
                                        Self::VisitI8x32MaxS(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI8x32MaxU => {
                                        Self::VisitI8x32MaxU(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI8x32RoundingAverageU => {
                                        Self::VisitI8x32RoundingAverageU(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16SConvertI32x8 => {
                                        Self::VisitI16x16SConvertI32x8(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16UConvertI32x8 => {
                                        Self::VisitI16x16UConvertI32x8(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16Add => {
                                        Self::VisitI16x16Add(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16AddSatS => {
                                        Self::VisitI16x16AddSatS(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16AddSatU => {
                                        Self::VisitI16x16AddSatU(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16Sub => {
                                        Self::VisitI16x16Sub(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16SubSatS => {
                                        Self::VisitI16x16SubSatS(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16SubSatU => {
                                        Self::VisitI16x16SubSatU(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16Mul => {
                                        Self::VisitI16x16Mul(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16MinS => {
                                        Self::VisitI16x16MinS(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16MinU => {
                                        Self::VisitI16x16MinU(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16MaxS => {
                                        Self::VisitI16x16MaxS(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16MaxU => {
                                        Self::VisitI16x16MaxU(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16RoundingAverageU => {
                                        Self::VisitI16x16RoundingAverageU(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI32x8Add => {
                                        Self::VisitI32x8Add(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI32x8Sub => {
                                        Self::VisitI32x8Sub(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI32x8Mul => {
                                        Self::VisitI32x8Mul(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI32x8MinS => {
                                        Self::VisitI32x8MinS(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI32x8MinU => {
                                        Self::VisitI32x8MinU(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI32x8MaxS => {
                                        Self::VisitI32x8MaxS(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI32x8MaxU => {
                                        Self::VisitI32x8MaxU(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI32x8DotI16x16S => {
                                        Self::VisitI32x8DotI16x16S(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI64x4Add => {
                                        Self::VisitI64x4Add(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI64x4Sub => {
                                        Self::VisitI64x4Sub(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI64x4Mul => {
                                        Self::VisitI64x4Mul(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI64x4Eq => {
                                        Self::VisitI64x4Eq(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI64x4Ne => {
                                        Self::VisitI64x4Ne(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI64x4GtS => {
                                        Self::VisitI64x4GtS(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI64x4GeS => {
                                        Self::VisitI64x4GeS(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF32x8Add => {
                                        Self::VisitF32x8Add(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF32x8Sub => {
                                        Self::VisitF32x8Sub(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF32x8Mul => {
                                        Self::VisitF32x8Mul(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF32x8Div => {
                                        Self::VisitF32x8Div(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF32x8Min => {
                                        Self::VisitF32x8Min(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF32x8Max => {
                                        Self::VisitF32x8Max(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF32x8Pmin => {
                                        Self::VisitF32x8Pmin(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF32x8Pmax => {
                                        Self::VisitF32x8Pmax(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF64x4Add => {
                                        Self::VisitF64x4Add(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF64x4Sub => {
                                        Self::VisitF64x4Sub(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF64x4Mul => {
                                        Self::VisitF64x4Mul(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF64x4Div => {
                                        Self::VisitF64x4Div(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF64x4Min => {
                                        Self::VisitF64x4Min(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF64x4Max => {
                                        Self::VisitF64x4Max(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF64x4Pmin => {
                                        Self::VisitF64x4Pmin(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF64x4Pmax => {
                                        Self::VisitF64x4Pmax(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF32x8RelaxedMin => {
                                        Self::VisitF32x8RelaxedMin(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF32x8RelaxedMax => {
                                        Self::VisitF32x8RelaxedMax(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF64x4RelaxedMin => {
                                        Self::VisitF64x4RelaxedMin(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kF64x4RelaxedMax => {
                                        Self::VisitF64x4RelaxedMax(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16DotI8x32I7x32S => {
                                        Self::VisitI16x16DotI8x32I7x32S(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI64x4ExtMulI32x4S => {
                                        Self::VisitI64x4ExtMulI32x4S(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI64x4ExtMulI32x4U => {
                                        Self::VisitI64x4ExtMulI32x4U(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI32x8ExtMulI16x8S => {
                                        Self::VisitI32x8ExtMulI16x8S(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI32x8ExtMulI16x8U => {
                                        Self::VisitI32x8ExtMulI16x8U(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16ExtMulI8x16S => {
                                        Self::VisitI16x16ExtMulI8x16S(this, node);
                                        return;
                                    }
                                    simd256_binop_op_kind::kI16x16ExtMulI8x16U => {
                                        Self::VisitI16x16ExtMulI8x16U(this, node);
                                        return;
                                    }
                                    _ => {}
                                }
                            }
                            let shift = Operation::Cast_const::<Simd256ShiftOp>(op);
                            Self::MarkAsSimd256(this, node);
                            match (*shift).kind {
                                simd256_shift_op_kind::kI16x16Shl => {
                                    Self::VisitI16x16Shl(this, node);
                                    return;
                                }
                                simd256_shift_op_kind::kI16x16ShrS => {
                                    Self::VisitI16x16ShrS(this, node);
                                    return;
                                }
                                simd256_shift_op_kind::kI16x16ShrU => {
                                    Self::VisitI16x16ShrU(this, node);
                                    return;
                                }
                                simd256_shift_op_kind::kI32x8Shl => {
                                    Self::VisitI32x8Shl(this, node);
                                    return;
                                }
                                simd256_shift_op_kind::kI32x8ShrS => {
                                    Self::VisitI32x8ShrS(this, node);
                                    return;
                                }
                                simd256_shift_op_kind::kI32x8ShrU => {
                                    Self::VisitI32x8ShrU(this, node);
                                    return;
                                }
                                simd256_shift_op_kind::kI64x4Shl => {
                                    Self::VisitI64x4Shl(this, node);
                                    return;
                                }
                                simd256_shift_op_kind::kI64x4ShrU => {
                                    Self::VisitI64x4ShrU(this, node);
                                    return;
                                }
                                _ => {}
                            }
                        }
                        let ternary = Operation::Cast_const::<Simd256TernaryOp>(op);
                        Self::MarkAsSimd256(this, node);
                        match (*ternary).kind {
                            simd256_ternary_op_kind::kS256Select => {
                                Self::VisitS256Select(this, node);
                                return;
                            }
                            simd256_ternary_op_kind::kI8x32RelaxedLaneSelect => {
                                Self::VisitI8x32RelaxedLaneSelect(this, node);
                                return;
                            }
                            simd256_ternary_op_kind::kI16x16RelaxedLaneSelect => {
                                Self::VisitI16x16RelaxedLaneSelect(this, node);
                                return;
                            }
                            simd256_ternary_op_kind::kI32x8RelaxedLaneSelect => {
                                Self::VisitI32x8RelaxedLaneSelect(this, node);
                                return;
                            }
                            simd256_ternary_op_kind::kI64x4RelaxedLaneSelect => {
                                Self::VisitI64x4RelaxedLaneSelect(this, node);
                                return;
                            }
                            simd256_ternary_op_kind::kF32x8Qfma => {
                                Self::VisitF32x8Qfma(this, node);
                                return;
                            }
                            simd256_ternary_op_kind::kF32x8Qfms => {
                                Self::VisitF32x8Qfms(this, node);
                                return;
                            }
                            simd256_ternary_op_kind::kF64x4Qfma => {
                                Self::VisitF64x4Qfma(this, node);
                                return;
                            }
                            simd256_ternary_op_kind::kF64x4Qfms => {
                                Self::VisitF64x4Qfms(this, node);
                                return;
                            }
                            simd256_ternary_op_kind::kI32x8DotI8x32I7x32AddS => {
                                Self::VisitI32x8DotI8x32I7x32AddS(this, node);
                                return;
                            }
                            _ => {}
                        }
                    }
                    let splat = Operation::Cast_const::<Simd256SplatOp>(op);
                    Self::MarkAsSimd256(this, node);
                    match (*splat).kind {
                        simd256_splat_op_kind::kI8x32 => {
                            Self::VisitI8x32Splat(this, node);
                            return;
                        }
                        simd256_splat_op_kind::kI16x16 => {
                            Self::VisitI16x16Splat(this, node);
                            return;
                        }
                        simd256_splat_op_kind::kI32x8 => {
                            Self::VisitI32x8Splat(this, node);
                            return;
                        }
                        simd256_splat_op_kind::kI64x4 => {
                            Self::VisitI64x4Splat(this, node);
                            return;
                        }
                        simd256_splat_op_kind::kF16x16 => {
                            Self::VisitF16x16Splat(this, node);
                            return;
                        }
                        simd256_splat_op_kind::kF32x8 => {
                            Self::VisitF32x8Splat(this, node);
                            return;
                        }
                        simd256_splat_op_kind::kF64x4 => {
                            Self::VisitF64x4Splat(this, node);
                            return;
                        }
                        _ => {}
                    }
                }
                Self::MarkAsSimd256(this, node);
                Self::VisitSimd256Shufd(this, node);
            }
            opcode::kSimd256Shufps => {
                Self::MarkAsSimd256(this, node);
                Self::VisitSimd256Shufps(this, node);
            }
            opcode::kSimd256Unpack => {
                Self::MarkAsSimd256(this, node);
                Self::VisitSimd256Unpack(this, node);
            }
            opcode::kSimdPack128To256 => {
                Self::MarkAsSimd256(this, node);
                Self::VisitSimdPack128To256(this, node);
            }
            opcode::kLoadStackPointer => {
                Self::VisitLoadStackPointer(this, node);
            }
            opcode::kSetStackPointer => {
                Frame::set_invalidates_sp((*this).frame_);
                Self::VisitSetStackPointer(this, node);
            }
            opcode::kMemoryCopy => {
                Self::VisitMemoryCopy(this, node);
            }
            opcode::kMemoryFill => {
                Self::VisitMemoryFill(this, node);
            }
            opcode::kGenericBinop
            | opcode::kGenericUnop
            | opcode::kStringLocaleCompareIntl
            | opcode::kStringToCaseIntl
            | opcode::kToNumberOrNumeric
            | opcode::kLoadDictionaryField
            | opcode::kGetContinuationPreservedEmbedderData
            | opcode::kSetContinuationPreservedEmbedderData
            | opcode::kArgumentsLength
            | opcode::kBigIntBinop
            | opcode::kBigIntComparison
            | opcode::kBigIntUnary
            | opcode::kCheckedClosure
            | opcode::kWordBinopDeoptOnOverflow
            | opcode::kCheckEqualsInternalizedString
            | opcode::kCheckHomomorphic
            | opcode::kCheckMaps
            | opcode::kCompareMaps
            | opcode::kFloatIs
            | opcode::kObjectIs
            | opcode::kObjectIsNumericValue
            | opcode::kFloat64SameValue
            | opcode::kSameValue
            | opcode::kChangeOrDeopt
            | opcode::kConvert
            | opcode::kConvertJSPrimitiveToObject
            | opcode::kConvertJSPrimitiveToUntagged
            | opcode::kConvertJSPrimitiveToUntaggedOrDeopt
            | opcode::kConvertUntaggedToJSPrimitive
            | opcode::kConvertWordToSmiOrDeopt
            | opcode::kTruncateJSPrimitiveToUntagged
            | opcode::kTruncateJSPrimitiveToWord32OrDeopt
            | opcode::kDoubleArrayMinMax
            | opcode::kEnsureWritableFastElements
            | opcode::kFastApiCall
            | opcode::kFindOrderedHashEntry
            | opcode::kWeakCollectionGet
            | opcode::kLoadDataViewElement
            | opcode::kLoadFieldByIndex
            | opcode::kLoadMessage
            | opcode::kLoadStackArgument
            | opcode::kLoadTypedElement
            | opcode::kStoreDataViewElement
            | opcode::kStoreMessage
            | opcode::kStoreTypedElement
            | opcode::kMaybeGrowFastElements
            | opcode::kNewArgumentsElements
            | opcode::kNewArray
            | opcode::kRuntimeAbort
            | opcode::kStaticAssert
            | opcode::kStringAt
            | opcode::kStringComparison
            | opcode::kStringConcat
            | opcode::kStringFromCodePointAt
            | opcode::kStringIndexOf
            | opcode::kStringLength
            | opcode::kStringOrOddballStrictEqual
            | opcode::kTypedArrayLength
            | opcode::kStringSubstring
            | opcode::kStringSlice
            | opcode::kNewConsString
            | opcode::kTransitionAndStoreArrayElement
            | opcode::kTransitionElementsKind
            | opcode::kTransitionElementsKindOrCheckMap
            | opcode::kDebugPrint
            | opcode::kCheckTurboshaftTypeOf
            | opcode::kCheckMaglevType
            | opcode::kPrepareForLoop
            | opcode::kWasmStackCheck
            | opcode::kWasmIncCoverageCounter
            | opcode::kGlobalGet
            | opcode::kGlobalSet
            | opcode::kRootConstant
            | opcode::kIsRootConstant
            | opcode::kNull
            | opcode::kIsNull
            | opcode::kAssertNotNull
            | opcode::kRttCanon
            | opcode::kWasmTypeCheck
            | opcode::kWasmTypeCast
            | opcode::kAnyConvertExtern
            | opcode::kExternConvertAny
            | opcode::kWasmTypeAnnotation
            | opcode::kStructGet
            | opcode::kStructSet
            | opcode::kStructAtomicRMW
            | opcode::kArrayGet
            | opcode::kArraySet
            | opcode::kArrayAtomicRMW
            | opcode::kArrayLength
            | opcode::kWasmAllocateArray
            | opcode::kWasmAllocateStruct
            | opcode::kWasmRefFunc
            | opcode::kStringAsWtf16
            | opcode::kStringPrepareForGetCodeUnit
            | opcode::kProcessWasmArgument
            | opcode::kAllocate
            | opcode::kMajorGCForCompilerTesting
            | opcode::kJSStackCheck
            | opcode::kLoadExternalPointer
            | opcode::kPendingLoopPhi
            | opcode::kMakeTuple
            | opcode::kDead => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }

    pub unsafe fn ZeroExtendsWord32ToWord64(this: *mut Self, node: OpIndex, recursion_depth: i32) -> bool {
        // To compute whether a Node sets its upper 32 bits to zero, there are three
        // cases.
        // 1. Phi node, with a computed result already available in phi_states_:
        //    Read the value from phi_states_.
        // 2. Phi node, with no result available in phi_states_ yet:
        //    Recursively check its inputs, and store the result in phi_states_.
        // 3. Anything else:
        //    Call the architecture-specific ZeroExtendsWord32ToWord64NoPhis.

        // Limit recursion depth to avoid the possibility of stack overflow on very
        // large functions.
        let kMaxRecursionDepth: i32 = 100;
        let phi = (*this)
            .base
            .turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<PhiOp, { OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(
                V_AnyOrNone::new_OpIndex(node),
            );
        if !phi.is_null() {
            if recursion_depth == 0 {
                if ZoneVector::<u8>::empty(&raw const (*this).phi_states_) {
                    // This vector is lazily allocated because the majority of compilations
                    // never use it.
                    ZoneVector::<u8>::internal_op_assign_T_d2e55(
                        &raw mut (*this).phi_states_,
                        &mut ZoneVector::<u8>::new_usize_T_Zone_ptr(
                            (*this).node_count_,
                            instruction_selector_upper32_bits_state::kNotYetChecked,
                            Self::zone(this),
                        ),
                    );
                }
            }
            let current = *ZoneVector::<u8>::op_index(&raw mut (*this).phi_states_, node.id() as usize);
            if current != instruction_selector_upper32_bits_state::kNotYetChecked {
                return current == instruction_selector_upper32_bits_state::kZero;
            }
            // If further recursion is prevented, we can't make any assumptions about
            // the output of this phi node.
            if recursion_depth >= kMaxRecursionDepth {
                return false;
            }
            // Optimistically mark the current node as zero-extended so that we skip it
            // if we recursively visit it again due to a cycle. If this optimistic guess
            // is wrong, it will be corrected in MarkNodeAsNotZeroExtended.
            *ZoneVector::<u8>::op_index(&raw mut (*this).phi_states_, node.id() as usize) =
                instruction_selector_upper32_bits_state::kZero;
            for i in 0..(*phi).base.base.input_count as i32 {
                let input = OperationT::<PhiOp>::turboshaft_input_usize_const_f0a95(
                    phi as *const OperationT<PhiOp>,
                    i as usize,
                )
                .base;
                if !Self::ZeroExtendsWord32ToWord64(this, input, recursion_depth.wrapping_add(1)) {
                    Self::MarkNodeAsNotZeroExtended(this, node);
                    return false;
                }
            }
            return true;
        }
        Self::ZeroExtendsWord32ToWord64NoPhis(this, node)
    }

    pub unsafe fn MarkNodeAsNotZeroExtended(this: *mut Self, mut node: OpIndex) {
        if *ZoneVector::<u8>::op_index(&raw mut (*this).phi_states_, node.id() as usize)
            == instruction_selector_upper32_bits_state::kMayBeNonZero
        {
            return;
        }
        *ZoneVector::<u8>::op_index(&raw mut (*this).phi_states_, node.id() as usize) =
            instruction_selector_upper32_bits_state::kMayBeNonZero;
        let mut worklist = ZoneVector::<OpIndex>::new((*this).zone_);
        ZoneVector::<OpIndex>::internal_push_back_T_8c5cf(&raw mut worklist, &raw const node);
        while !ZoneVector::<OpIndex>::empty(&raw const worklist) {
            node = *ZoneVector::<OpIndex>::back(&raw mut worklist);
            ZoneVector::<OpIndex>::internal_pop_back_25ff7(&raw mut worklist);
            // We may have previously marked some uses of this node as zero-extended,
            // but that optimistic guess was proven incorrect.
            let range_1 = Self::turboshaft_uses(this, node);
            for use_ in rt::values(range_1.begin(), range_1.end()) {
                if *ZoneVector::<u8>::op_index(&raw mut (*this).phi_states_, use_.id() as usize)
                    == instruction_selector_upper32_bits_state::kZero
                {
                    *ZoneVector::<u8>::op_index(&raw mut (*this).phi_states_, use_.id() as usize) =
                        instruction_selector_upper32_bits_state::kMayBeNonZero;
                    ZoneVector::<OpIndex>::internal_push_back_T_8c5cf(&raw mut worklist, &raw const use_);
                }
            }
        }
    }
}

pub unsafe fn GetFrameStateDescriptorInternal(
    zone: *mut Zone,
    graph: *mut Graph,
    state: *const FrameStateOp,
) -> *mut FrameStateDescriptor {
    let state_info = (*(*state).data).frame_state_info;
    let parameters = FrameStateInfo::parameter_count(state_info);
    let max_arguments = FrameStateInfo::max_arguments(state_info);
    let locals = FrameStateInfo::local_count(state_info);
    let stack = FrameStateInfo::stack_count(state_info);
    let mut outer_state: *mut FrameStateDescriptor = std::ptr::null_mut::<FrameStateDescriptor>();
    if (*state).inlined {
        outer_state = GetFrameStateDescriptorInternal(
            zone,
            graph,
            Operation::Cast::<FrameStateOp>(Graph::Get(graph, FrameStateOp::parent_frame_state(state).base)),
        );
    }
    if FrameStateInfo::type_(state_info) == frame_state_type::kJSToWasmBuiltinContinuation {
        let function_info = FrameStateInfo::function_info(state_info) as *const JSToWasmFrameStateFunctionInfo;
        return Zone::New_JSToWasmFrameStateDescriptor(
            zone,
            zone,
            FrameStateInfo::type_(state_info),
            FrameStateInfo::bailout_id(state_info),
            FrameStateInfo::state_combine(state_info),
            parameters,
            locals as usize,
            stack as usize,
            FrameStateInfo::shared_info(state_info),
            outer_state,
            JSToWasmFrameStateFunctionInfo::signature(function_info),
        ) as *mut FrameStateDescriptor;
    }
    Zone::New_FrameStateDescriptor(
        zone,
        zone,
        FrameStateInfo::type_(state_info),
        FrameStateInfo::bailout_id(state_info),
        FrameStateInfo::state_combine(state_info),
        parameters,
        max_arguments,
        locals as usize,
        stack as usize,
        FrameStateInfo::shared_info(state_info),
        FrameStateInfo::bytecode_array(state_info),
        outer_state,
        FrameStateFunctionInfo::wasm_liftoff_frame_size(FrameStateInfo::function_info(state_info)),
        FrameStateFunctionInfo::wasm_function_index(FrameStateInfo::function_info(state_info)),
    )
}

impl InstructionSelector {
    pub unsafe fn GetFrameStateDescriptor(this: *mut Self, node: OpIndex) -> *mut FrameStateDescriptor {
        let state =
            Operation::Cast::<FrameStateOp>(Graph::Get(Self::turboshaft_graph(this), node)) as *const FrameStateOp;
        let desc = GetFrameStateDescriptorInternal(Self::instruction_zone(this), Self::turboshaft_graph(this), state);
        // Include the maximum stack size needed by each parent frame in the deopt
        // chain, as a parent frame may have another call site with more outgoing
        // arguments than the inlined call site leading to this frame state.
        let mut iter = desc;
        while !iter.is_null() {
            *(*this).max_unoptimized_frame_height_ = (*(*this).max_unoptimized_frame_height_).max(
                FrameStateDescriptor::total_conservative_frame_size_in_bytes(iter).wrapping_add(
                    (FrameStateDescriptor::max_arguments(iter) as i32).wrapping_mul(kSystemPointerSize) as usize,
                ),
            );
            iter = FrameStateDescriptor::outer_state(iter);
        }
        desc
    }

    /// Swaps the two first input operands of the node, to help match shuffles
    /// to specific architectural instructions.
    pub unsafe fn SwapShuffleInputs(this: *mut Self, view: *mut InstructionSelector_SimdShuffleView) {
        InstructionSelector_SimdShuffleView::SwapInputs(view);
    }

    pub unsafe fn ForTurboshaft(
        ret: *mut Self,
        zone: *mut Zone,
        node_count: usize,
        linkage: *mut Linkage,
        sequence: *mut InstructionSequence,
        graph: *mut Graph,
        frame: *mut Frame,
        enable_switch_jump_table: InstructionSelector_EnableSwitchJumpTable,
        tick_counter: *mut TickCounter,
        broker: *mut JSHeapBroker,
        max_unoptimized_frame_height: *mut usize,
        max_pushed_argument_count: *mut usize,
        source_position_mode: InstructionSelector_SourcePositionMode,
        features: EnumSet<u32, u32>,
        enable_scheduling: InstructionSelector_EnableScheduling,
        enable_roots_relative_addressing: InstructionSelector_EnableRootsRelativeAddressing,
        trace_turbo: InstructionSelector_EnableTraceTurboJson,
        ensure_deterministic_nan: InstructionSelector_EnsureDeterministicNan,
    ) {
        Self::ctor(
            ret,
            zone,
            node_count,
            linkage,
            sequence,
            graph,
            Graph::source_positions(graph),
            frame,
            enable_switch_jump_table,
            tick_counter,
            broker,
            max_unoptimized_frame_height,
            max_pushed_argument_count,
            source_position_mode,
            features,
            enable_scheduling,
            enable_roots_relative_addressing,
            trace_turbo,
            ensure_deterministic_nan,
        );
    }
}

/// `supports_float_cmp` indicates whether the target architecture has a
/// conditional compare that can consume floating-point comparisons (e.g.
/// ARM64's fccmp). x64 has no float ccmp and must pass false, otherwise a
/// matched float chain would reach the arch get_opcode with a Float rep and
/// hit UNREACHABLE().
pub unsafe fn GetFlagsCondition(
    node: OpIndex,
    selector: *mut InstructionSelector,
    supports_float_cmp: bool,
) -> __Cr_optional_15d95<u8> {
    let comparison = Operation::turboshaft_TryCast_const_1024_c504d::<
        ComparisonOp,
        { OperationT::<ComparisonOp>::turboshaft_opcode_3c93f },
    >((*selector).base.Get(V_AnyOrNone::new_OpIndex(node)));
    if !comparison.is_null() {
        if op_eq_MaybeRegisterRepresentation((*comparison).rep.base, RegisterRepresentation::Word32().base)
            || op_eq_MaybeRegisterRepresentation((*comparison).rep.base, RegisterRepresentation::Word64().base)
            || op_eq_MaybeRegisterRepresentation((*comparison).rep.base, RegisterRepresentation::Tagged().base)
        {
            match (*comparison).kind {
                comparison_op_kind::kEqual => return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(kEqual),
                comparison_op_kind::kSignedLessThan => {
                    return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(kSignedLessThan);
                }
                comparison_op_kind::kSignedLessThanOrEqual => {
                    return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(kSignedLessThanOrEqual);
                }
                comparison_op_kind::kUnsignedLessThan => {
                    return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(kUnsignedLessThan);
                }
                comparison_op_kind::kUnsignedLessThanOrEqual => {
                    return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(kUnsignedLessThanOrEqual);
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        } else if supports_float_cmp
            && (op_eq_MaybeRegisterRepresentation((*comparison).rep.base, RegisterRepresentation::Float32().base)
                || op_eq_MaybeRegisterRepresentation((*comparison).rep.base, RegisterRepresentation::Float64().base))
        {
            match (*comparison).kind {
                comparison_op_kind::kEqual => return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(kEqual),
                comparison_op_kind::kSignedLessThan => {
                    return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(kFloatLessThan);
                }
                comparison_op_kind::kSignedLessThanOrEqual => {
                    return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(kFloatLessThanOrEqual);
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
    }
    __Cr_optional_15d95::<u8>::__Cr_new_nullopt_t_f03a1(nullopt)
}

/// Search through AND, OR and comparisons to find a chain of comparisons
/// that can be combined into conditional compare instructions.
/// `supports_test_pattern` indicates whether the target architecture can fold an
/// `(x & mask) == 0` comparison into a TEST-style conditional compare (x64's
/// ctest). ARM64 has no TEST in its ccmp chain and must pass false, otherwise a
/// matched TEST node would reach the arch get_opcode with is_test=true and hit
/// its DCHECK (debug) or silently emit a wrong cmp (release).
/// Search through AND, OR and comparisons.
/// To make life a little easier, we currently don't handle combining two logic
/// operations. There are restrictions on what logical combinations can be
/// performed with ccmp, so this implementation builds a ccmp chain from the LHS
/// of the tree while combining one more compare from the RHS at each step. So,
/// currently, if we discover a pattern like this:
///   logic(logic(cmp, cmp), logic(cmp, cmp))
/// The search will fail from the outermost logic operation, but it will succeed
/// for the two inner operations. This will result in, suboptimal, codegen:
///   cmp
///   ccmp
///   cset x
///   cmp
///   ccmp
///   cset y
///   logic x, y
pub unsafe fn FindCompareChain(
    user: OpIndex,
    node: OpIndex,
    selector: *mut InstructionSelector,
    zone: *mut Zone,
    nodes: *mut ZoneVector<*mut CompareChainNode>,
    supports_float_cmp: bool,
    supports_test_pattern: bool,
) -> __Cr_optional_15d95<*mut CompareChainNode> {
    let op = (*selector).base.Get(V_AnyOrNone::new_OpIndex(node));
    if Operation::turboshaft_Is_const_1005_782df::<
        { turboshaft_mask_4d841 },
        { OpMaskT_WordBinopOp_ea70::turboshaft_value_4e65f },
    >(op)
        || Operation::turboshaft_Is_const_1005_782df::<
            { turboshaft_mask_4d841 },
            { OpMaskT_WordBinopOp_8f79::turboshaft_value_de6e6 },
        >(op)
    {
        let binop = Operation::Cast_const::<WordBinopOp>(op);
        let mut maybe_lhs = FindCompareChain(
            node,
            WordBinopOp::left_Word(binop).base,
            selector,
            zone,
            nodes,
            supports_float_cmp,
            supports_test_pattern,
        );
        let mut maybe_rhs = FindCompareChain(
            node,
            WordBinopOp::right_Word(binop).base,
            selector,
            zone,
            nodes,
            supports_float_cmp,
            supports_test_pattern,
        );
        if maybe_lhs.base.base.base.base.base.__Cr_has_value_const_bef97()
            && maybe_rhs.base.base.base.base.base.__Cr_has_value_const_bef97()
        {
            let lhs = *__Cr_optional_15d95::<*mut CompareChainNode>::__Cr_value_f7c19(&raw mut maybe_lhs);
            let rhs = *__Cr_optional_15d95::<*mut CompareChainNode>::__Cr_value_f7c19(&raw mut maybe_rhs);
            // Ensure we don't try to combine a logic operation with two logic inputs.
            if CompareChainNode::IsFlagSetting(lhs) || CompareChainNode::IsFlagSetting(rhs) {
                ZoneVector::<*mut CompareChainNode>::internal_push_back_T_ed28d(
                    nodes,
                    &mut Zone::New_CompareChainNode(zone, node, lhs, rhs),
                );
                return __Cr_optional_15d95::<*mut CompareChainNode>::__Cr_new_T_389_124fd(*ZoneVector::<
                    *mut CompareChainNode,
                >::back(
                    nodes
                ));
            }
        }
        // Ensure we remove any valid sub-trees that now cannot be used.
        ZoneVector::<*mut CompareChainNode>::internal_clear_b4641(nodes);
        return __Cr_optional_15d95::<*mut CompareChainNode>::__Cr_new_nullopt_t_f4201(nullopt);
    } else if user.valid() && InstructionSelector::CanCover(selector, user, node) {
        let mut user_condition = GetFlagsCondition(node, selector, supports_float_cmp);
        if !user_condition.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return __Cr_optional_15d95::<*mut CompareChainNode>::__Cr_new_nullopt_t_f4201(nullopt);
        }
        let comparison = (*selector).base.Cast::<ComparisonOp>(V_AnyOrNone::new_OpIndex(node));
        if (*comparison).kind == comparison_op_kind::kEqual
            && (*selector).base.MatchIntegralZero(ComparisonOp::right::<Any>(comparison))
        {
            // Check if this is a TEST pattern: Equal(BitwiseAnd(x, mask), 0).
            // If so, create a TEST leaf node instead of recursing into the
            // BitwiseAnd (which would be treated as a logical combiner).
            // Only architectures with a TEST-style conditional compare (x64's ctest)
            // may do this; others fall through to the negation path below.
            let left_op = (*selector).base.Get(V_AnyOrNone::new_T::<Any>(ComparisonOp::left::<Any>(comparison)));
            if supports_test_pattern
                && Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_4d841 },
                    { OpMaskT_WordBinopOp_ea70::turboshaft_value_4e65f },
                >(left_op)
                && InstructionSelector::CanCover(selector, node, ComparisonOp::left::<Any>(comparison).base)
            {
                return __Cr_optional_15d95::<*mut CompareChainNode>::__Cr_new_T_389_124fd(
                    Zone::internal_New_T_102_41a51::<CompareChainNode>(
                        zone,
                        CompareChainNode::new(node, kEqual, /* is_test= */ true),
                    ),
                );
            }
            let mut maybe_negated = FindCompareChain(
                node,
                ComparisonOp::left::<Any>(comparison).base,
                selector,
                zone,
                nodes,
                supports_float_cmp,
                supports_test_pattern,
            );
            if maybe_negated.base.base.base.base.base.__Cr_has_value_const_bef97() {
                let negated = *__Cr_optional_15d95::<*mut CompareChainNode>::__Cr_value_f7c19(&raw mut maybe_negated);
                CompareChainNode::MarkRequiresNegation(negated);
                return __Cr_optional_15d95::<*mut CompareChainNode>::__Cr_new_T_389_124fd(negated);
            }
        }
        return __Cr_optional_15d95::<*mut CompareChainNode>::__Cr_new_T_389_124fd(Zone::internal_New_T_102_41a51::<
            CompareChainNode,
        >(
            zone,
            CompareChainNode::new(node, *__Cr_optional_15d95::<u8>::__Cr_value_f7c19(&raw mut user_condition), false),
        ));
    }
    __Cr_optional_15d95::<*mut CompareChainNode>::__Cr_new_nullopt_t_f4201(nullopt)
}

/// Extract the operands for a flag-setting node. For TEST nodes,
/// the operands come from the inner BitwiseAnd; for CMP nodes,
/// they come directly from the ComparisonOp.
pub unsafe fn GetFlagSettingOperands(
    node: *const CompareChainNode,
    selector: *mut InstructionSelector,
    out_lhs: *mut OpIndex,
    out_rhs: *mut OpIndex,
    out_rep: *mut RegisterRepresentation,
) {
    let cmp = CompareChainNode::node(node);
    let cmp_op = (*selector).base.Cast::<ComparisonOp>(V_AnyOrNone::new_OpIndex(cmp));
    if CompareChainNode::IsTest(node) {
        // TEST pattern: Equal(BitwiseAnd(x, mask), 0)
        // Operands are the BitwiseAnd's inputs.
        let and_op = Operation::Cast_const::<WordBinopOp>(
            (*selector).base.Get(V_AnyOrNone::new_T::<Any>(ComparisonOp::left::<Any>(cmp_op))),
        );
        *out_lhs = WordBinopOp::left_Word(and_op).base;
        *out_rhs = WordBinopOp::right_Word(and_op).base;
        *out_rep = (*cmp_op).rep;
    } else {
        *out_lhs = ComparisonOp::left::<Any>(cmp_op).base;
        *out_rhs = ComparisonOp::right::<Any>(cmp_op).base;
        *out_rep = (*cmp_op).rep;
    }
}

/// Overview -------------------------------------------------------------------
///
/// A compare operation will generate a 'user condition', which is the
/// FlagCondition of the opcode. For this algorithm, we generate the default
/// flags from the LHS of the logic op, while the RHS is used to predicate the
/// new ccmp. Depending on the logical user, those conditions are either used
/// as-is or negated:
/// > For OR, the generated ccmp will negate the LHS condition for its predicate
///   while the default flags are taken from the RHS.
/// > For AND, the generated ccmp will take the LHS condition for its predicate
///   while the default flags are a negation of the RHS.
///
/// The new ccmp will now generate a user condition of its own, and this is
/// always forwarded from the RHS.
///
/// Chaining compares, including with OR, needs to be equivalent to combining
/// all the results with AND, and NOT.
///
/// AND Example ----------------------------------------------------------------
///
///  cmpA      cmpB
///   |         |
/// condA     condB
///   |         |
///   --- AND ---
///
/// As the AND becomes the ccmp, it is predicated on condA and the cset is
/// predicated on condB. The user of the ccmp is always predicated on the
/// condition from the RHS of the logic operation. The default flags are
/// not(condB) so cset only produces one when both condA and condB are true:
///   cmpA
///   ccmpB not(condB), condA
///   cset condB
///
/// OR Example -----------------------------------------------------------------
///
///  cmpA      cmpB
///   |         |
/// condA     condB
///   |         |
///   --- OR  ---
///
///                    cmpA          cmpB
///   equivalent ->     |             |
///                    not(condA)  not(condB)
///                     |             |
///                     ----- AND -----
///                            |
///                           NOT
///
/// In this case, the input conditions to the AND (the ccmp) have been negated
/// so the user condition and default flags have been negated compared to the
/// previous example. The cset still uses condB because it is negated twice:
///   cmpA
///   ccmpB condB, not(condA)
///   cset condB
///
/// Combining AND and OR -------------------------------------------------------
///
///  cmpA      cmpB    cmpC
///   |         |       |
/// condA     condB    condC
///   |         |       |
///   --- AND ---       |
///        |            |
///       OR -----------
///
///  equivalent -> cmpA      cmpB      cmpC
///                 |         |         |
///               condA     condB  not(condC)
///                 |         |         |
///                 --- AND ---         |
///                      |              |
///                     NOT             |
///                      |              |
///                     AND -------------
///                      |
///                     NOT
///
/// For this example the 'user condition', coming out, of the first ccmp is
/// condB but it is negated as the input predicate for the next ccmp as that
/// one is performing an OR:
///   cmpA
///   ccmpB not(condB), condA
///   ccmpC condC, not(condB)
///   cset condC
///
pub unsafe fn CombineFlagSettingOps(
    logic_node: *mut CompareChainNode,
    selector: *mut InstructionSelector,
    sequence: *mut CompareSequence,
    get_opcode: Option<unsafe fn(u8, bool) -> u32>,
    adjust_initial_order: Option<
        unsafe fn(*mut *const CompareChainNode, *mut *const CompareChainNode, *mut InstructionSelector),
    >,
    adjust_ccmp_operands: Option<
        unsafe fn(*mut OpIndex, *mut OpIndex, *mut FlagsCondition, *mut FlagsCondition, *mut InstructionSelector),
    >,
) {
    let mut lhs = CompareChainNode::lhs(logic_node) as *const CompareChainNode;
    let mut rhs = CompareChainNode::rhs(logic_node) as *const CompareChainNode;
    if !CompareSequence::HasCompare(sequence) {
        // This is the beginning of the conditional compare chain.
        // Allow architecture to reorder the initial cmp/ccmp pair for better
        // immediate encoding (e.g., ARM64 ccmp has smaller immediate range).
        if adjust_initial_order.is_some() {
            rt::known(adjust_initial_order)(&raw mut lhs, &raw mut rhs, selector);
        }
        let mut lhs_l = OpIndex::new();
        let mut lhs_r = OpIndex::new();
        let mut lhs_rep = RegisterRepresentation::new();
        GetFlagSettingOperands(lhs, selector, &raw mut lhs_l, &raw mut lhs_r, &raw mut lhs_rep);
        let opcode: u32 = rt::known(get_opcode)(rt::same_bytes(lhs_rep), CompareChainNode::IsTest(lhs));
        CompareSequence::InitialCompare(sequence, CompareChainNode::node(lhs), lhs_l, lhs_r, opcode);
    }
    let is_logical_or = Operation::turboshaft_Is_const_1005_782df::<
        { turboshaft_mask_4d841 },
        { OpMaskT_WordBinopOp_8f79::turboshaft_value_de6e6 },
    >((*selector).base.Get(V_AnyOrNone::new_OpIndex(CompareChainNode::node(logic_node))));
    let ccmp_condition: FlagsCondition = if is_logical_or {
        NegateFlagsCondition(CompareChainNode::user_condition(lhs))
    } else {
        CompareChainNode::user_condition(lhs)
    };
    let mut default_flags: FlagsCondition = if is_logical_or {
        CompareChainNode::user_condition(rhs)
    } else {
        NegateFlagsCondition(CompareChainNode::user_condition(rhs))
    };
    // We canonicalise the chain so that the rhs is always a cmp, whereas lhs
    // will either be the initial cmp or the previous logic, now ccmp, op and
    // only provides ccmp_condition.
    let mut user_condition = CompareChainNode::user_condition(rhs);
    let mut rhs_l = OpIndex::new();
    let mut rhs_r = OpIndex::new();
    let mut rhs_rep = RegisterRepresentation::new();
    GetFlagSettingOperands(rhs, selector, &raw mut rhs_l, &raw mut rhs_r, &raw mut rhs_rep);
    // Allow architecture to adjust ccmp operands (e.g., ARM64 swaps lhs/rhs
    // if lhs is a small immediate to use the immediate encoding).
    if adjust_ccmp_operands.is_some() {
        rt::known(adjust_ccmp_operands)(
            &raw mut rhs_l,
            &raw mut rhs_r,
            &raw mut user_condition,
            &raw mut default_flags,
            selector,
        );
    }
    let code: u32 = rt::known(get_opcode)(rt::same_bytes(rhs_rep), CompareChainNode::IsTest(rhs));
    CompareSequence::AddConditionalCompare(sequence, code, ccmp_condition, default_flags, rhs_l, rhs_r);
    // Ensure the user_condition is kept up-to-date for the next ccmp/cset.
    CompareChainNode::SetCondition(logic_node, user_condition);
}

/// Build a conditional compare chain from the given node.
/// Finds the compare chain, validates it, runs CombineFlagSettingOps on all
/// logic nodes, and computes the final condition. The caller is responsible
/// for emitting the actual instructions via an arch-specific VisitCompareChain.
pub unsafe fn TryBuildConditionalCompareChain(
    selector: *mut InstructionSelector,
    zone: *mut Zone,
    node: OpIndex,
    cont: *mut FlagsContinuation,
    sequence: *mut CompareSequence,
    condition: *mut FlagsCondition,
    get_opcode: Option<unsafe fn(u8, bool) -> u32>,
    supports_float_cmp: bool,
    supports_test_pattern: bool,
    adjust_initial_order: Option<
        unsafe fn(*mut *const CompareChainNode, *mut *const CompareChainNode, *mut InstructionSelector),
    >,
    adjust_ccmp_operands: Option<
        unsafe fn(*mut OpIndex, *mut OpIndex, *mut FlagsCondition, *mut FlagsCondition, *mut InstructionSelector),
    >,
) -> bool {
    if !FlagsContinuation::IsBranch(cont) && !FlagsContinuation::IsTrap(cont) {
        return false;
    }
    // Instead of:
    //  cmp x0, y0
    //  cset cc0
    //  cmp x1, y1
    //  cset cc1
    //  and/orr
    // Try to merge logical combinations of flags into:
    //  cmp x0, y0
    //  ccmp x1, y1 ..
    //  cset ..
    // So, for AND:
    //  (cset cc1 (ccmp x1 y1 !cc1 cc0 (cmp x0, y0)))
    // and for ORR:
    //  (cset cc1 (ccmp x1 y1 cc1 !cc0 (cmp x0, y0))

    // Look for a potential chain.
    let mut logic_nodes = ZoneVector::<*mut CompareChainNode>::new(zone);
    let root = FindCompareChain(
        OpIndex::Invalid(),
        node,
        selector,
        zone,
        &raw mut logic_nodes,
        supports_float_cmp,
        supports_test_pattern,
    );
    if !root.base.base.base.base.base.__Cr_has_value_const_bef97() {
        return false;
    }
    if ZoneVector::<*mut CompareChainNode>::size(&raw const logic_nodes) > FlagsContinuation::kMaxCompareChainSize {
        return false;
    }
    if !CompareChainNode::IsLegalFirstCombine(*ZoneVector::<*mut CompareChainNode>::front(&raw mut logic_nodes)) {
        return false;
    }
    for logic_node in rt::values(
        ZoneVector::<*mut CompareChainNode>::begin(&raw mut logic_nodes),
        ZoneVector::<*mut CompareChainNode>::end(&raw mut logic_nodes),
    ) {
        CombineFlagSettingOps(logic_node, selector, sequence, get_opcode, adjust_initial_order, adjust_ccmp_operands);
    }
    let final_cond = CompareChainNode::user_condition(*ZoneVector::<*mut CompareChainNode>::back(&raw mut logic_nodes));
    *condition =
        if FlagsContinuation::condition(cont) == kNotEqual { final_cond } else { NegateFlagsCondition(final_cond) };
    true
}

/// The flags continuation is a way to combine a branch or a materialization
/// of a boolean value with an instruction that sets the flags register.
/// The whole instruction is treated as a unit by the register allocator, and
/// thus no spills or moves can be introduced between the flags-setting
/// instruction and the branch or set it should be combined with.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsContinuation {
    pub mode_: FlagsMode,
    pub condition_: FlagsCondition,
    /// Only valid if mode_ ==
    /// kFlags_conditional_*
    pub final_condition_: FlagsCondition,
    /// Only valid if mode_ ==
    /// kFlags_conditional_*.
    pub num_conditional_compares_: u32,
    /// Only valid if mode_ == kFlags_conditional_*.
    pub compares_: __Cr_array_b7f31<FlagsContinuation_ConditionalCompare, 4>,
    /// Only valid if mode_ == kFlags_deoptimize*
    pub reason_: DeoptimizeReason,
    /// Only valid if mode_ == kFlags_deoptimize*
    pub node_id_: u32,
    /// Only valid if mode_ == kFlags_deoptimize*
    pub feedback_: FeedbackSource,
    /// Only valid if mode_ == kFlags_deoptimize*
    /// or mode_ == kFlags_set.
    pub frame_state_or_result_: OpIndex,
    /// Only valid if mode_ == kFlags_branch*.
    pub true_block_: *mut Block,
    /// Only valid if mode_ == kFlags_branch*.
    pub false_block_: *mut Block,
    /// Only valid if mode_ == kFlags_trap or
    /// mode_ == kFlags_conditional_trap.
    pub trap_id_: TrapId,
    /// Only valid if mode_ == kFlags_select.
    pub true_value_: OpIndex,
    /// Only valid if mode_ == kFlags_select.
    pub false_value_: OpIndex,
    pub hint_: BranchHint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsContinuation_ConditionalCompare {
    pub code: u32,
    pub compare_condition: FlagsCondition,
    pub default_flags: FlagsCondition,
    pub lhs: OpIndex,
    pub rhs: OpIndex,
}

impl FlagsContinuation_ConditionalCompare {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { code: 0, compare_condition: 0, default_flags: 0, lhs: OpIndex::new(), rhs: OpIndex::new() }
    }
}

impl FlagsContinuation {
    /// This limit covered almost all the opportunities when compiling the debug
    /// builtins.
    pub const kMaxCompareChainSize: usize = 4;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).mode_ = kFlags_none;
        (*this).compares_ = __Cr_array_b7f31::<FlagsContinuation_ConditionalCompare, 4>::__Cr_new_67e7c();
        (*this).feedback_ = FeedbackSource::new();
        (*this).frame_state_or_result_ = OpIndex::new();
        (*this).true_value_ = OpIndex::new();
        (*this).false_value_ = OpIndex::new();
        (*this).hint_ = branch_hint::kNone;
    }

    #[inline]
    pub unsafe fn ForHintedBranch(
        condition: FlagsCondition,
        true_block: *mut Block,
        false_block: *mut Block,
        hint: BranchHint,
    ) -> Self {
        rt::local!(v_1, Self);
        Self::ctor_FlagsMode_FlagsCondition_Block_ptr_Block_ptr_Br(
            v_1,
            kFlags_branch,
            condition,
            true_block,
            false_block,
            hint,
        );
        *v_1
    }

    /// Creates a new flags continuation for an eager deoptimization exit.
    #[inline]
    pub unsafe fn ForDeoptimize(
        condition: FlagsCondition,
        reason: DeoptimizeReason,
        node_id: u32,
        feedback: FeedbackSource,
        frame_state: V<EagerFrameState>,
    ) -> Self {
        rt::local!(v_1, Self);
        Self::ctor_FlagsMode_FlagsCondition_DeoptimizeReason_u32_F(
            v_1,
            kFlags_deoptimize,
            condition,
            reason,
            node_id,
            feedback,
            frame_state.base,
        );
        *v_1
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn ForDeoptimizeForTesting(
        condition: FlagsCondition,
        reason: DeoptimizeReason,
        node_id: u32,
        feedback: FeedbackSource,
        frame_state: OptionalV<EagerFrameState>,
    ) -> Self {
        // Tests (e.g. test-instruction-scheduler.cc) may not pass a valid
        // frame_state as that doesn't matter for the test.
        rt::local!(v_1, Self);
        Self::ctor_FlagsMode_FlagsCondition_DeoptimizeReason_u32_F(
            v_1,
            kFlags_deoptimize,
            condition,
            reason,
            node_id,
            feedback,
            frame_state.value_or_invalid().base,
        );
        *v_1
    }

    /// Creates a new flags continuation for a boolean value.
    #[inline]
    pub unsafe fn ForSet(condition: FlagsCondition, result: OpIndex) -> Self {
        rt::local!(v_1, Self);
        Self::ctor_FlagsCondition_OpIndex(v_1, condition, result);
        *v_1
    }

    /// Creates a new flags continuation for a wasm trap.
    #[inline]
    pub unsafe fn ForTrap(condition: FlagsCondition, trap_id: TrapId) -> Self {
        rt::local!(v_1, Self);
        Self::ctor_FlagsCondition_TrapId(v_1, condition, trap_id);
        *v_1
    }

    #[inline]
    pub unsafe fn ForSelect(
        condition: FlagsCondition,
        result: OpIndex,
        true_value: OpIndex,
        false_value: OpIndex,
    ) -> Self {
        rt::local!(v_1, Self);
        Self::ctor_FlagsCondition_OpIndex_OpIndex_OpIndex(v_1, condition, result, true_value, false_value);
        *v_1
    }

    #[inline]
    pub unsafe fn IsBranch(this: *const Self) -> bool { (*this).mode_ == kFlags_branch }

    #[inline]
    pub unsafe fn IsConditionalBranch(this: *const Self) -> bool { (*this).mode_ == kFlags_conditional_branch }

    #[inline]
    pub unsafe fn IsDeoptimize(this: *const Self) -> bool { (*this).mode_ == kFlags_deoptimize }

    #[inline]
    pub unsafe fn IsSet(this: *const Self) -> bool { (*this).mode_ == kFlags_set }

    #[inline]
    pub unsafe fn IsTrap(this: *const Self) -> bool { (*this).mode_ == kFlags_trap }

    #[inline]
    pub unsafe fn IsConditionalTrap(this: *const Self) -> bool { (*this).mode_ == kFlags_conditional_trap }

    #[inline]
    pub unsafe fn IsSelect(this: *const Self) -> bool { (*this).mode_ == kFlags_select }

    #[inline]
    pub unsafe fn condition(this: *const Self) -> FlagsCondition { (*this).condition_ }

    #[inline]
    pub unsafe fn reason(this: *const Self) -> DeoptimizeReason { (*this).reason_ }

    #[inline]
    pub unsafe fn node_id(this: *const Self) -> u32 { (*this).node_id_ }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback_ }

    #[inline]
    pub unsafe fn frame_state(this: *const Self) -> OpIndex { (*this).frame_state_or_result_ }

    #[inline]
    pub unsafe fn result(this: *const Self) -> OpIndex { (*this).frame_state_or_result_ }

    #[inline]
    pub unsafe fn trap_id(this: *const Self) -> TrapId { (*this).trap_id_ }

    #[inline]
    pub unsafe fn true_block(this: *const Self) -> *mut Block { (*this).true_block_ }

    #[inline]
    pub unsafe fn false_block(this: *const Self) -> *mut Block { (*this).false_block_ }

    #[inline]
    pub unsafe fn true_value(this: *const Self) -> OpIndex { (*this).true_value_ }

    #[inline]
    pub unsafe fn false_value(this: *const Self) -> OpIndex { (*this).false_value_ }

    #[inline]
    pub unsafe fn Negate(this: *mut Self) { (*this).condition_ = NegateFlagsCondition((*this).condition_); }

    #[inline]
    pub unsafe fn Commute(this: *mut Self) { (*this).condition_ = CommuteFlagsCondition((*this).condition_); }

    #[inline]
    pub unsafe fn OverwriteAndNegateIfEqual(this: *mut Self, condition: FlagsCondition) {
        let negate = (*this).condition_ == kEqual;
        (*this).condition_ = condition;
        if negate {
            Self::Negate(this);
        }
    }

    #[inline]
    pub unsafe fn OverwriteUnsignedIfSigned(this: *mut Self) {
        match (*this).condition_ {
            kSignedLessThan => {
                (*this).condition_ = kUnsignedLessThan;
            }
            kSignedLessThanOrEqual => {
                (*this).condition_ = kUnsignedLessThanOrEqual;
            }
            kSignedGreaterThan => {
                (*this).condition_ = kUnsignedGreaterThan;
            }
            kSignedGreaterThanOrEqual => {
                (*this).condition_ = kUnsignedGreaterThanOrEqual;
            }
            _ => {}
        }
    }

    /// Encodes this flags continuation into the given opcode.
    #[inline]
    pub unsafe fn Encode(this: *mut Self, mut opcode: u32) -> u32 {
        opcode |= FlagsModeField::base_encode_T_ab1f7::<{ base_kShift_c9e3a }>((*this).mode_);
        if (*this).mode_ != kFlags_none {
            opcode |= FlagsConditionField::base_encode_T_32665::<{ base_kShift_28f21 }>((*this).condition_);
        }
        opcode
    }

    #[inline]
    pub unsafe fn ctor_FlagsMode_FlagsCondition_Block_ptr_Block_ptr_Br(
        this: *mut Self,
        mode: FlagsMode,
        condition: FlagsCondition,
        true_block: *mut Block,
        false_block: *mut Block,
        hint: BranchHint,
    ) {
        (*this).mode_ = mode;
        (*this).condition_ = condition;
        (*this).compares_ = __Cr_array_b7f31::<FlagsContinuation_ConditionalCompare, 4>::__Cr_new_67e7c();
        (*this).feedback_ = FeedbackSource::new();
        (*this).frame_state_or_result_ = OpIndex::new();
        (*this).true_block_ = true_block;
        (*this).false_block_ = false_block;
        (*this).true_value_ = OpIndex::new();
        (*this).false_value_ = OpIndex::new();
        (*this).hint_ = hint;
    }

    #[inline]
    pub unsafe fn ctor_FlagsMode_FlagsCondition_DeoptimizeReason_u32_F(
        this: *mut Self,
        mode: FlagsMode,
        condition: FlagsCondition,
        reason: DeoptimizeReason,
        node_id: u32,
        feedback: FeedbackSource,
        frame_state: OpIndex,
    ) {
        (*this).mode_ = mode;
        (*this).condition_ = condition;
        (*this).compares_ = __Cr_array_b7f31::<FlagsContinuation_ConditionalCompare, 4>::__Cr_new_67e7c();
        (*this).reason_ = reason;
        (*this).node_id_ = node_id;
        (*this).feedback_ = feedback;
        (*this).frame_state_or_result_ = frame_state;
        (*this).true_value_ = OpIndex::new();
        (*this).false_value_ = OpIndex::new();
        (*this).hint_ = branch_hint::kNone;
        // NOTE: Tests might use this constructor with an invalid frame_state, which
        // is okay because it's never actually accessed.
    }

    #[inline]
    pub unsafe fn ctor_FlagsCondition_OpIndex(this: *mut Self, condition: FlagsCondition, result: OpIndex) {
        (*this).mode_ = kFlags_set;
        (*this).condition_ = condition;
        (*this).compares_ = __Cr_array_b7f31::<FlagsContinuation_ConditionalCompare, 4>::__Cr_new_67e7c();
        (*this).feedback_ = FeedbackSource::new();
        (*this).frame_state_or_result_ = result;
        (*this).true_value_ = OpIndex::new();
        (*this).false_value_ = OpIndex::new();
        (*this).hint_ = branch_hint::kNone;
    }

    #[inline]
    pub unsafe fn ctor_FlagsCondition_TrapId(this: *mut Self, condition: FlagsCondition, trap_id: TrapId) {
        (*this).mode_ = kFlags_trap;
        (*this).condition_ = condition;
        (*this).compares_ = __Cr_array_b7f31::<FlagsContinuation_ConditionalCompare, 4>::__Cr_new_67e7c();
        (*this).feedback_ = FeedbackSource::new();
        (*this).frame_state_or_result_ = OpIndex::new();
        (*this).trap_id_ = trap_id;
        (*this).true_value_ = OpIndex::new();
        (*this).false_value_ = OpIndex::new();
        (*this).hint_ = branch_hint::kNone;
    }

    #[inline]
    pub unsafe fn ctor_FlagsCondition_OpIndex_OpIndex_OpIndex(
        this: *mut Self,
        condition: FlagsCondition,
        result: OpIndex,
        true_value: OpIndex,
        false_value: OpIndex,
    ) {
        (*this).mode_ = kFlags_select;
        (*this).condition_ = condition;
        (*this).compares_ = __Cr_array_b7f31::<FlagsContinuation_ConditionalCompare, 4>::__Cr_new_67e7c();
        (*this).feedback_ = FeedbackSource::new();
        (*this).frame_state_or_result_ = result;
        (*this).true_value_ = true_value;
        (*this).false_value_ = false_value;
        (*this).hint_ = branch_hint::kNone;
    }
}

/// This struct connects nodes of parameters which are going to be pushed on the
/// call stack with their parameter index in the call descriptor of the callee.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushParameter {
    pub node: OpIndex,
    pub location: LinkageLocation,
    /// For Wasm return values in registers that need pointer decompression, `op`
    /// holds the temporary operand at the return location so `EmitPrepareResults`
    /// can decompress it into `node`'s virtual register.
    pub op: InstructionOperand,
    pub needs_decompression: bool,
}

impl PushParameter {
    #[inline]
    pub unsafe fn compiler_op_assign_PushParameter_ref_4c88d(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).node = (*p1).node;
        (*this).location = (*p1).location;
        (*this).op = (*p1).op;
        (*this).needs_decompression = (*p1).needs_decompression;
        this
    }

    #[inline]
    pub unsafe fn compiler_op_assign_PushParameter_ref_d5559(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).node = (*p1).node;
        (*this).location = (*p1).location;
        (*this).op = (*p1).op;
        (*this).needs_decompression = (*p1).needs_decompression;
        this
    }

    #[inline]
    pub unsafe fn new(n: OpIndex, l: LinkageLocation) -> Self {
        Self { node: n, location: l, op: InstructionOperand::new(), needs_decompression: false }
    }
}

pub type FrameStateInputKind = i32;
pub mod frame_state_input_kind {
    pub const kAny: i32 = 0;
    pub const kStackSlot: i32 = 1;
}

/// Instruction selection generates an InstructionSequence for a given Schedule.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelector {
    pub base: OperationMatcher,
    // ===========================================================================
    pub zone_: *mut Zone,
    pub linkage_: *mut Linkage,
    pub sequence_: *mut InstructionSequence,
    pub source_positions_: *mut GrowingOpIndexSidetable<SourcePosition>,
    pub source_position_mode_: InstructionSelector_SourcePositionMode,
    pub features_: EnumSet<u32, u32>,
    pub schedule_: *mut Graph,
    pub current_block_: *const Block,
    pub instructions_: ZoneVector<*mut Instruction>,
    pub continuation_inputs_: ZoneVector<InstructionOperand>,
    pub continuation_outputs_: ZoneVector<InstructionOperand>,
    pub continuation_temps_: ZoneVector<InstructionOperand>,
    pub defined_: BitVector,
    pub used_: BitVector,
    pub effect_level_: ZoneVector<i32>,
    pub current_effect_level_: i32,
    pub virtual_registers_: ZoneVector<i32>,
    pub virtual_register_rename_: ZoneVector<i32>,
    pub scheduler_: *mut InstructionScheduler,
    pub enable_scheduling_: InstructionSelector_EnableScheduling,
    pub enable_roots_relative_addressing_: InstructionSelector_EnableRootsRelativeAddressing,
    pub enable_switch_jump_table_: InstructionSelector_EnableSwitchJumpTable,
    pub state_values_cache_: ZoneUnorderedMap_FrameStateInput_f2c2,
    pub frame_: *mut Frame,
    pub instruction_selection_failed_: bool,
    pub instr_origins_: ZoneVector_pair_i32_i32,
    pub trace_turbo_: InstructionSelector_EnableTraceTurboJson,
    pub ensure_deterministic_nan_: InstructionSelector_EnsureDeterministicNan,
    pub tick_counter_: *mut TickCounter,
    /// The broker is only used for unparking the LocalHeap for diagnostic printing
    /// for failed StaticAsserts.
    pub broker_: *mut JSHeapBroker,
    /// Store the maximal unoptimized frame height and an maximal number of pushed
    /// arguments (for calls). Later used to apply an offset to stack checks.
    pub max_unoptimized_frame_height_: *mut usize,
    pub max_pushed_argument_count_: *mut usize,
    /// Turboshaft-adapter only.
    pub turboshaft_use_map_: __Cr_optional_695cf<UseMap, __optional_move_base_UseMap_0>,
    pub trapping_loads_to_remove_: __Cr_optional_695cf<BitVector, __optional_move_base_BitVector_0>,
    pub additional_trapping_instructions_: __Cr_optional_695cf<BitVector, __optional_move_base_BitVector_0>,
    pub node_count_: usize,
    /// Holds lazily-computed results for whether phi nodes guarantee their upper
    /// 32 bits to be zero. Indexed by node ID; nobody reads or writes the values
    /// for non-phi nodes.
    pub phi_states_: ZoneVector<u8>,
    pub params_to_decompress_: ZoneVector_pair_OpIndex_i32,
    pub param_instructions_start_: i32,
}

impl rt::Destroy for InstructionSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstructionSelector) { InstructionSelector::dtor(this) }
}

impl InstructionSelector {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<UseMap, __optional_move_base_UseMap_0>::__Cr_dtor_c5995(
            &raw mut (*this).turboshaft_use_map_,
        );
        ZoneUnorderedMap_FrameStateInput_f2c2::internal_dtor_01029(&raw mut (*this).state_values_cache_);
    }
}

pub type InstructionSelector_SourcePositionMode = u32;
impl InstructionSelector {
    pub const kCallSourcePositions: InstructionSelector_SourcePositionMode = 0;
    pub const kAllSourcePositions: InstructionSelector_SourcePositionMode = 1;
}

pub type InstructionSelector_EnableScheduling = bool;
impl InstructionSelector {
    pub const kDisableScheduling: InstructionSelector_EnableScheduling = false;
    pub const kEnableScheduling: InstructionSelector_EnableScheduling = true;
}

pub type InstructionSelector_EnableRootsRelativeAddressing = bool;
impl InstructionSelector {
    pub const kDisableRootsRelativeAddressing: InstructionSelector_EnableRootsRelativeAddressing = false;
    pub const kEnableRootsRelativeAddressing: InstructionSelector_EnableRootsRelativeAddressing = true;
}

pub type InstructionSelector_EnableSwitchJumpTable = bool;
impl InstructionSelector {
    pub const kDisableSwitchJumpTable: InstructionSelector_EnableSwitchJumpTable = false;
    pub const kEnableSwitchJumpTable: InstructionSelector_EnableSwitchJumpTable = true;
}

pub type InstructionSelector_EnableTraceTurboJson = bool;
impl InstructionSelector {
    pub const kDisableTraceTurboJson: InstructionSelector_EnableTraceTurboJson = false;
    pub const kEnableTraceTurboJson: InstructionSelector_EnableTraceTurboJson = true;
}

pub type InstructionSelector_EnsureDeterministicNan = bool;
impl InstructionSelector {
    pub const kNoDeterministicNan: InstructionSelector_EnsureDeterministicNan = false;
    pub const kEnsureDeterministicNan: InstructionSelector_EnsureDeterministicNan = true;

    // ===========================================================================
    // ============== Architecture-independent CPU feature methods. ==============
    // ===========================================================================

    #[inline]
    pub unsafe fn IsSupported(this: *const Self, f: CpuFeature) -> bool { (*this).features_.contains_CpuFeature(f) }

    /// Checks if {node} is currently live.
    #[inline]
    pub unsafe fn IsLive(this: *const Self, node: OpIndex) -> bool {
        !Self::IsDefined(this, node) && Self::IsUsed(this, node)
    }

    /// Checks if {node} is currently live, ignoring the IsRequiredWhenUnused
    /// effect.
    #[inline]
    pub unsafe fn IsReallyLive(this: *const Self, node: OpIndex) -> bool {
        !Self::IsDefined(this, node) && Self::IsReallyUsed(this, node)
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { InstructionSequence::isolate(Self::sequence(this)) }

    #[inline]
    pub unsafe fn Inputs_WordBinopOp(this: *mut Self, node: OpIndex) -> tuple_V_Any_V_Any {
        let op = (*this).base.Cast::<WordBinopOp>(V_AnyOrNone::new_OpIndex(node));
        Self::InputsImpl_WordBinopOp_0_1(this, op, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline]
    pub unsafe fn InputsImpl_WordBinopOp_0_1(
        this: *mut Self,
        op: *const WordBinopOp,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> tuple_V_Any_V_Any {
        make_tuple_V_Any_V_Any(
            OperationT::<WordBinopOp>::turboshaft_input_usize_const_07595(op as *const OperationT<WordBinopOp>, 0),
            OperationT::<WordBinopOp>::turboshaft_input_usize_const_07595(op as *const OperationT<WordBinopOp>, 1),
        )
    }

    /// Records that this TrappingLoad node can be deleted if not used, even
    /// though it has a required_when_unused effect.
    #[inline]
    pub unsafe fn SetTrappingLoadToRemove(this: *mut Self, node: OpIndex) {
        BitVector::Add(
            __Cr_optional_695cf::<BitVector, __optional_move_base_BitVector_0>::__Cr_op_arrow_92809(
                &raw mut (*this).trapping_loads_to_remove_,
            ),
            node.id() as i32,
        );
    }

    /// Records that this node embeds a TrappingLoad as operand, and so it is
    /// itself a trapping instruction, for which we'll need to record the source
    /// position.
    #[inline]
    pub unsafe fn MarkAsTrappingInstruction(this: *mut Self, node: OpIndex) {
        BitVector::Add(
            __Cr_optional_695cf::<BitVector, __optional_move_base_BitVector_0>::__Cr_op_arrow_92809(
                &raw mut (*this).additional_trapping_instructions_,
            ),
            node.id() as i32,
        );
    }

    #[inline]
    pub unsafe fn block_terminator(this: *const Self, block: *const Block) -> OpIndex {
        Graph::PreviousIndex((*this).schedule_, Block::end(block))
    }

    /// TODO(nicohartmann): Maybe we should get rid of this.
    #[inline]
    pub unsafe fn turboshaft_graph(this: *const Self) -> *mut Graph { (*this).schedule_ }

    #[inline]
    pub unsafe fn block(this: *const Self, schedule: *mut Graph, node: OpIndex) -> *mut Block {
        // TODO(nicohartmann@): This might be too slow and we should consider
        // precomputing.
        Graph::Get_BlockIndex(schedule, Graph::BlockOf(schedule, node))
    }

    #[inline]
    pub unsafe fn rpo_number(this: *const Self, block: *const Block) -> RpoNumber {
        RpoNumber::FromInt(Block::index(block).id() as i32)
    }

    #[inline]
    pub unsafe fn rpo_order(this: *mut Self, schedule: *mut Graph) -> *const ZoneVector<*mut Block> {
        Graph::blocks_vector(schedule)
    }

    #[inline]
    pub unsafe fn IsLoopHeader(this: *const Self, block: *const Block) -> bool { Block::IsLoop(block) }

    #[inline]
    pub unsafe fn PredecessorAt(this: *const Self, block: *const Block, index: usize) -> *mut Block {
        rt::temp!(t_1, SmallVector_Block_ptr_8);
        Block::Predecessors(t_1.p(), block);
        *SmallVector_Block_ptr_8::op_index(t_1.live(), index)
    }

    #[inline]
    pub unsafe fn nodes(this: *mut Self, block: *const Block) -> iterator_range<Graph_OpIndexIterator> {
        Graph::OperationIndices((*this).schedule_, block)
    }

    #[inline]
    pub unsafe fn IsHeapConstant(this: *const Self, node: OpIndex) -> bool {
        let constant = (*this)
            .base
            .turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(V_AnyOrNone::new_OpIndex(node));
        if constant.is_null() {
            return false;
        }
        (*constant).kind == constant_op_kind::kHeapObject
    }

    #[inline]
    pub unsafe fn IsExternalConstant(this: *const Self, node: OpIndex) -> bool {
        let constant = (*this)
            .base
            .turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(V_AnyOrNone::new_OpIndex(node));
        if constant.is_null() {
            return false;
        }
        (*constant).kind == constant_op_kind::kExternal
    }

    #[inline]
    pub unsafe fn IsRelocatableWasmConstant(this: *const Self, node: OpIndex) -> bool {
        let constant = (*this)
            .base
            .turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(V_AnyOrNone::new_OpIndex(node));
        if constant.is_null() {
            return false;
        }
        op_eq(
            (*constant).kind,
            turboshaft_any_of_2aecf::<u8, __Cr___tuple_impl_babb9>::new_Kind_ref(
                &constant_op_kind::kRelocatableWasmCall,
                &constant_op_kind::kRelocatableWasmStubCall,
            ),
        )
    }

    #[inline]
    pub unsafe fn IsLoadOrLoadImmutable(this: *const Self, node: OpIndex) -> bool {
        (*(*this).base.Get(V_AnyOrNone::new_OpIndex(node))).opcode == opcode::kLoad
    }

    #[inline]
    pub unsafe fn is_load(this: *const Self, node: OpIndex) -> bool {
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<LoadOp>::turboshaft_opcode_52898 }>(op)
            || Operation::turboshaft_Is_const_1005_d8ecd::<
                { OperationT::<Simd128LoadTransformOp>::turboshaft_opcode_61530 },
            >(op)
            || Operation::turboshaft_Is_const_1005_d8ecd::<
                { OperationT::<Simd256LoadTransformOp>::turboshaft_opcode_62435 },
            >(op)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelector_LoadView {
    pub node_: OpIndex,
    pub load_: *const LoadOp,
    pub load_transform_: *const Simd128LoadTransformOp,
    pub load_transform256_: *const Simd256LoadTransformOp,
}

impl InstructionSelector_LoadView {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *mut Graph, node: OpIndex) {
        (*this).node_ = node;
        (*this).load_ = std::ptr::null::<LoadOp>();
        (*this).load_transform_ = std::ptr::null::<Simd128LoadTransformOp>();
        (*this).load_transform256_ = std::ptr::null::<Simd256LoadTransformOp>();
        match (*Graph::Get(graph, (*this).node_)).opcode {
            opcode::kLoad => {
                (*this).load_ = Operation::Cast::<LoadOp>(Graph::Get(graph, (*this).node_));
            }
            opcode::kSimd128LoadTransform => {
                (*this).load_transform_ = Operation::Cast::<Simd128LoadTransformOp>(Graph::Get(graph, (*this).node_));
            }
            opcode::kSimd256LoadTransform => {
                (*this).load_transform256_ =
                    Operation::Cast::<Simd256LoadTransformOp>(Graph::Get(graph, (*this).node_));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn loaded_rep(this: *const Self) -> MachineType { LoadOp::machine_type((*this).load_) }

    #[inline]
    pub unsafe fn ts_loaded_rep(this: *const Self) -> MemoryRepresentation { (*(*this).load_).loaded_rep }

    #[inline]
    pub unsafe fn ts_result_rep(this: *const Self) -> RegisterRepresentation { (*(*this).load_).result_rep }

    #[inline]
    pub unsafe fn is_trapping(this: *const Self) -> bool {
        let t_2 = Self::kind(this);
        t_2.with_trap_handler()
    }

    #[inline]
    pub unsafe fn has_shared_base(this: *const Self) -> bool {
        let t_2 = Self::kind(this);
        t_2.shared_base()
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> LoadOp_Kind {
        if !(*this).load_.is_null() {
            return (*(*this).load_).kind;
        }
        if !(*this).load_transform_.is_null() {
            return (*(*this).load_transform_).load_kind;
        }
        if !(*this).load_transform256_.is_null() {
            return (*(*this).load_transform256_).load_kind;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl InstructionSelector {
    #[inline]
    pub unsafe fn load_view(this: *mut Self, node: OpIndex) -> InstructionSelector_LoadView {
        rt::local!(v_1, InstructionSelector_LoadView);
        InstructionSelector_LoadView::ctor(v_1, (*this).schedule_, node);
        *v_1
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelector_StoreView {
    pub node_: OpIndex,
    pub op_: *const StoreOp,
}

impl InstructionSelector_StoreView {
    #[inline]
    pub unsafe fn new(graph: *mut Graph, node: OpIndex) -> Self {
        let mut this = Self { node_: node, op_: std::ptr::null::<StoreOp>() };
        this.op_ = Operation::Cast::<StoreOp>(Graph::Get(graph, this.node_));
        this
    }

    #[inline]
    pub unsafe fn stored_rep(self) -> StoreRepresentation {
        StoreRepresentation::new((*self.op_).stored_rep.ToMachineType().representation(), (*self.op_).write_barrier)
    }

    #[inline]
    pub unsafe fn ts_stored_rep(self) -> MemoryRepresentation { (*self.op_).stored_rep }

    #[inline]
    pub unsafe fn memory_order(self) -> __Cr_optional_15d95<u8> { StoreOp::memory_order(self.op_) }

    #[inline]
    pub unsafe fn access_kind(self) -> MemoryAccessKind {
        if (*self.op_).kind.with_trap_handler() { memory_access_kind::kTrapping } else { memory_access_kind::kNormal }
    }

    #[inline]
    pub unsafe fn is_atomic(self) -> bool { (*self.op_).kind.is_atomic() }

    #[inline]
    pub unsafe fn base(self) -> OpIndex { StoreOp::base(self.op_) }

    #[inline]
    pub unsafe fn index(self) -> OptionalOpIndex { StoreOp::index(self.op_) }

    #[inline]
    pub unsafe fn value(self) -> OpIndex { StoreOp::value(self.op_) }

    #[inline]
    pub unsafe fn trusted_pointer_tag(self) -> TrustedPointerTag { StoreOp::trusted_pointer_tag(self.op_) }

    #[inline]
    pub unsafe fn displacement(self) -> i32 {
        let mut offset = (*self.op_).offset;
        if (*self.op_).kind.tagged_base() {
            let _cmp = CmpGEImpl_i32_i32(offset, i32::MIN + kHeapObjectTag);
            rt::check!(_cmp, V8_Fatal, c"offset >= std::numeric_limits<int32_t>::min() + kHeapObjectTag");
            offset = offset.wrapping_sub(kHeapObjectTag);
        }
        offset
    }

    #[inline]
    pub unsafe fn element_size_log2(self) -> u8 { (*self.op_).element_size_log2 }

    #[inline]
    pub unsafe fn to_OpIndex(self) -> OpIndex { self.node_ }
}

impl InstructionSelector {
    #[inline]
    pub unsafe fn store_view(this: *mut Self, node: OpIndex) -> InstructionSelector_StoreView {
        InstructionSelector_StoreView::new((*this).schedule_, node)
    }
}

/// TODO(391750831): Inline this.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelector_SimdShuffleView {
    pub node_: OpIndex,
    pub input_mapping_: SmallVector_i32_2,
    pub op128_: *const Simd128ShuffleOp,
}

impl rt::Destroy for InstructionSelector_SimdShuffleView {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstructionSelector_SimdShuffleView) {
        InstructionSelector_SimdShuffleView::dtor(this)
    }
}

impl InstructionSelector_SimdShuffleView {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SmallVector_i32_2::base_dtor_3888b(&raw mut (*this).input_mapping_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *const Graph, node: OpIndex) {
        (*this).node_ = node;
        SmallVector_i32_2::ctor::<{ base_kInlineSize_be768 }>(&raw mut (*this).input_mapping_);
        (*this).op128_ = Operation::Cast_const::<Simd128ShuffleOp>(Graph::Get_const(graph, node));
        // Initialize input mapping.
        let mut i: i32 = 0;
        while i < turboshaft_input_count_39490 as i32 {
            SmallVector_i32_2::push_back(&raw mut (*this).input_mapping_, i);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 {
        __Cr_array_b7f31::<u8, 16>::data_const(&raw const (*(*this).op128_).shuffle)
    }

    #[inline]
    pub unsafe fn input(this: *const Self, index: i32) -> OpIndex {
        OperationT::<Simd128ShuffleOp>::turboshaft_input_usize_const_07595(
            &raw const (*(*this).op128_).base.base,
            *SmallVector_i32_2::op_index_const(&raw const (*this).input_mapping_, index as usize) as usize,
        )
        .base
    }

    #[inline]
    pub unsafe fn SwapInputs(this: *mut Self) {
        __Cr_swap_T_T_41_4e003::<i32>(
            SmallVector_i32_2::op_index(&raw mut (*this).input_mapping_, 0),
            SmallVector_i32_2::op_index(&raw mut (*this).input_mapping_, 1),
        );
    }

    #[inline]
    pub unsafe fn DuplicateFirstInput(this: *mut Self) {
        *SmallVector_i32_2::op_index(&raw mut (*this).input_mapping_, 1) =
            *SmallVector_i32_2::op_index(&raw mut (*this).input_mapping_, 0);
    }

    #[inline]
    pub unsafe fn to_OpIndex(this: *const Self) -> OpIndex { (*this).node_ }
}

impl InstructionSelector {
    #[inline]
    pub unsafe fn simd_shuffle_view(ret: *mut InstructionSelector_SimdShuffleView, this: *mut Self, node: OpIndex) {
        InstructionSelector_SimdShuffleView::ctor(ret, (*this).schedule_, node);
    }

    #[inline]
    pub unsafe fn UseInstructionScheduling(this: *const Self) -> bool {
        (*this).enable_scheduling_ && InstructionScheduler::SchedulerSupported()
    }

    #[inline]
    pub unsafe fn MarkAsRepresentation_RegisterRepresentation(
        this: *mut Self,
        rep: RegisterRepresentation,
        node: OpIndex,
    ) {
        Self::MarkAsRepresentation(this, rep.base.machine_representation(), node);
    }

    #[inline]
    pub unsafe fn MarkAsWord32(this: *mut Self, node: OpIndex) {
        Self::MarkAsRepresentation(this, machine_representation::kWord32, node);
    }

    #[inline]
    pub unsafe fn MarkAsWord64(this: *mut Self, node: OpIndex) {
        Self::MarkAsRepresentation(this, machine_representation::kWord64, node);
    }

    #[inline]
    pub unsafe fn MarkAsFloat32(this: *mut Self, node: OpIndex) {
        Self::MarkAsRepresentation(this, machine_representation::kFloat32, node);
    }

    #[inline]
    pub unsafe fn MarkAsFloat64(this: *mut Self, node: OpIndex) {
        Self::MarkAsRepresentation(this, machine_representation::kFloat64, node);
    }

    #[inline]
    pub unsafe fn MarkAsSimd128(this: *mut Self, node: OpIndex) {
        Self::MarkAsRepresentation(this, machine_representation::kSimd128, node);
    }

    #[inline]
    pub unsafe fn MarkAsSimd256(this: *mut Self, node: OpIndex) {
        Self::MarkAsRepresentation(this, machine_representation::kSimd256, node);
    }

    #[inline]
    pub unsafe fn MarkAsTagged(this: *mut Self, node: OpIndex) {
        Self::MarkAsRepresentation(this, machine_representation::kTagged, node);
    }

    #[inline]
    pub unsafe fn MarkAsCompressed(this: *mut Self, node: OpIndex) {
        Self::MarkAsRepresentation(this, machine_representation::kCompressed, node);
    }
}

pub type InstructionSelector_CallBufferFlag = u32;
impl InstructionSelector {
    pub const kCallCodeImmediate: InstructionSelector_CallBufferFlag = 1 << 0;
    pub const kCallAddressImmediate: InstructionSelector_CallBufferFlag = 1 << 1;
    pub const kCallTail: InstructionSelector_CallBufferFlag = 1 << 2;
    pub const kCallFixedTargetRegister: InstructionSelector_CallBufferFlag = 1 << 3;

    /// Canonicalize shuffles to make pattern matching simpler. Returns the shuffle
    /// indices, and a boolean indicating if the shuffle is a swizzle (one input).
    #[inline]
    pub unsafe fn CanonicalizeShuffle_16_16(
        this: *mut Self,
        view: *mut InstructionSelector_SimdShuffleView,
        shuffle: *mut u8,
        is_swizzle: *mut bool,
    ) {
        // Get raw shuffle indices.
        rt::memcpy_inline(
            shuffle as *mut rt::c_void,
            InstructionSelector_SimdShuffleView::data(view) as *const rt::c_void,
            16usize,
        );
        let mut needs_swap = false;
        let inputs_equal = Self::GetVirtualRegister(this, InstructionSelector_SimdShuffleView::input(view, 0))
            == Self::GetVirtualRegister(this, InstructionSelector_SimdShuffleView::input(view, 1));
        SimdShuffle::CanonicalizeShuffle::<16>(inputs_equal, shuffle, &raw mut needs_swap, is_swizzle);
        if needs_swap {
            Self::SwapShuffleInputs(this, view);
        }
        // Duplicate the first input; for some shuffles on some architectures, it's
        // easiest to implement a swizzle as a shuffle so it might be used.
        if *is_swizzle {
            InstructionSelector_SimdShuffleView::DuplicateFirstInput(view);
        }
    }

    // ===========================================================================

    #[inline]
    pub unsafe fn schedule(this: *const Self) -> *mut Graph { (*this).schedule_ }

    #[inline]
    pub unsafe fn linkage(this: *const Self) -> *mut Linkage { (*this).linkage_ }

    #[inline]
    pub unsafe fn sequence(this: *const Self) -> *mut InstructionSequence { (*this).sequence_ }

    #[inline]
    pub unsafe fn turboshaft_uses(this: *const Self, node: OpIndex) -> base_Vector_d161b<OpIndex> {
        UseMap::uses(
            __Cr_optional_695cf::<UseMap, __optional_move_base_UseMap_0>::__Cr_op_arrow_const_70623(
                &raw const (*this).turboshaft_use_map_,
            ),
            node,
        )
    }

    #[inline]
    pub unsafe fn instruction_zone(this: *const Self) -> *mut Zone { InstructionSequence::zone(Self::sequence(this)) }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn set_instruction_selection_failed(this: *mut Self) { (*this).instruction_selection_failed_ = true; }

    #[inline]
    pub unsafe fn instruction_selection_failed(this: *mut Self) -> bool { (*this).instruction_selection_failed_ }
}

pub type InstructionSelector_Upper32BitsState = u8;
pub mod instruction_selector_upper32_bits_state {
    pub const kNotYetChecked: u8 = 0;
    pub const kZero: u8 = 1;
    pub const kMayBeNonZero: u8 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelector_FrameStateInput {
    pub node: OpIndex,
    pub kind: FrameStateInputKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelector_FrameStateInput_Hash {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelector_FrameStateInput_Equal {
    pub _empty: u8,
}
