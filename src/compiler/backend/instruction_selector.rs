// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/instruction-selector.cc, src/compiler/backend/instruction-selector.h

use crate::include::v8_internal::{HEAP_OBJECT_TAG, is64};
use crate::include::v8_maybe::New;
use crate::lib::algorithm::{fill, reverse, rotate};
use crate::lib::array::array;
use crate::lib::iterator::{ne, ne_2, reverse_iterator};
use crate::lib::map::MapI32U32;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalBitVector, OptionalUseMap, optional};
use crate::lib::ostream::ostream;
use crate::lib::string::string;
use crate::lib::tree::TreeNodeI32U32;
use crate::lib::tuple::{TupleVV, make_tuple_with_2_args, tuple_2_2};
use crate::lib::utility::{integer_sequence_2, make_pair_2, pair, swap_mut};
use crate::lib::vector::vector;
use crate::src::base::bit_field::{
    AccessModeField, ArchOpcodeField, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_25, BIT_FIELD_SHIFT_5,
    BitField, FlagsConditionField, FlagsModeField,
};
use crate::src::base::build_config::RETURN_ADDRESS_STACK_SLOT_COUNT;
use crate::src::base::container_utils::contains_op_index;
use crate::src::base::enum_set::CpuFeatureSet;
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::iterator::{iterator_range, reversed, reversed_iterator_range};
use crate::src::base::logging::{
    UNIMPLEMENTED_CODE_MESSAGE, check_ge, fatal, fatal_no_security_impact, unimplemented, unreachable, v8_fatal,
};
use crate::src::base::macros::arraysize;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::LazyDeoptOnThrow;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::codegen::cpu_features::CpuFeature;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{StaticCallInterfaceDescriptor, WasmFXSuspendDescriptor};
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, can_be_tagged_or_compressed_pointer};
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::codegen::x64::register_x64::{JAVA_SCRIPT_CALL_CODE_START_REGISTER, RETURN_REGISTER0};
use crate::src::common::globals::{
    BranchHint, CreateArgumentsType, DeoptimizeKind, NO_SOURCE_POSITION, SYSTEM_POINTER_SIZE, SaveFPRegsMode,
    TAGGED_SIZE,
};
use crate::src::compiler::backend::instruction::{
    Constant, FrameStateDescriptor, Instruction, InstructionBlock, InstructionOperand, InstructionOperandKind,
    InstructionSequence, PhiInstruction, RpoNumber, StateValueList, StateValueListSlice, UnallocatedOperand,
    commute_flags_condition,
};
use crate::src::compiler::backend::instruction_codes::{
    ArchOpcode, FlagsCondition, FlagsMode, LAZY_DEOPT_ON_THROW_SENTINEL, MemoryAccessMode,
    STACK_POINTER_GREATER_THAN_CONDITION, negate_flags_condition,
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
    FrameStateFunctionInfo, FrameStateInfo, FrameStateType, JSToWasmFrameStateFunctionInfo,
};
use crate::src::compiler::globals::MemoryAccessKind;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, CallDescriptorKind, Linkage, bitnot};
use crate::src::compiler::machine_operator::StoreRepresentation;
use crate::src::compiler::turboshaft::representations;
use crate::src::compiler::turboshaft::deopt_data::{FrameStateData, FrameStateDataInstr, FrameStateDataIterator};
use crate::src::compiler::turboshaft::graph::{Block, Graph, OpIndexIterator};
use crate::src::compiler::turboshaft::index::{Any, EagerFrameState, OpIndex, OptionalOpIndex, V};
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    AtomicRMWOp, AtomicRMWOpBinOp, AtomicWord32PairOp, AtomicWord32PairOpKind, BranchOp, CallOp, ChangeOp,
    ChangeOpAssumption, ChangeOpKind, CheckExceptionOp, CommentOp, ComparisonOp, ComparisonOpKind, ConstantOp,
    ConstantOpKind, DeoptimizeIfOp, DeoptimizeOp, DidntThrowOp, EffectDimensions, EffectHandler, FloatBinopOp,
    FloatBinopOpKind, FloatUnaryOp, FloatUnaryOpKind, FrameConstantOp, FrameConstantOpKind, FrameStateOp, GotoOp,
    INPUT_COUNT_2, LoadOp, LoadOpKind, LoadTrustedPointerOp, OPERATION_T_OPCODE, OP_MASK_T_MASK_1095216660735,
    OP_MASK_T_MASK_281470681743615, OP_MASK_T_VALUE_4294967378, OP_MASK_T_VALUE_75, OP_MASK_T_VALUE_82, OpEffects,
    OpMaskT, Opcode, Operation, OperationT, OsrValueOp, OverflowCheckedBinopOp, OverflowCheckedBinopOpKind,
    OverflowCheckedUnaryOp, OverflowCheckedUnaryOpKind, ParameterOp, PhiOp, ProjectionOp, RetainOp, ReturnOp, SelectOp,
    ShiftOp, ShiftOpKind, Simd128BinopOp, Simd128BinopOpKind, Simd128ConstantOp, Simd128ExtractLaneOp,
    Simd128ExtractLaneOpKind, Simd128LaneMemoryOp, Simd128LaneMemoryOpMode, Simd128LoadPairDeinterleaveOp,
    Simd128LoadTransformOp, Simd128MoveLaneOp, Simd128ReduceOp, Simd128ReduceOpKind, Simd128ReplaceLaneOp,
    Simd128ReplaceLaneOpKind, Simd128ShiftOp, Simd128ShiftOpKind, Simd128ShuffleOp, Simd128ShuffleOpKind,
    Simd128SplatOp, Simd128SplatOpKind, Simd128TernaryOp, Simd128TernaryOpKind, Simd128TestOp, Simd128TestOpKind,
    Simd128UnaryOp, Simd128UnaryOpKind, Simd256BinopOp, Simd256BinopOpKind, Simd256ConstantOp, Simd256LoadTransformOp,
    Simd256ShiftOp, Simd256ShiftOpKind, Simd256SplatOp, Simd256SplatOpKind, Simd256TernaryOp, Simd256TernaryOpKind,
    Simd256UnaryOp, Simd256UnaryOpKind, StaticAssertOp, StoreOp, SwitchOp, SwitchOpCase, TaggedBitcastOp,
    TaggedBitcastOpKind, TailCallOp, TrapIfOp, TryChangeOp, TryChangeOpKind, WasmTrapOp, Word32PairBinopOp,
    Word32PairBinopOpKind, Word64Add3Op, Word64AddSub128BinopOp, Word64AddSub128BinopOpKind, Word64MulWideOp,
    Word64MulWideOpKind, WordBinopOp, WordBinopOpKind, WordUnaryOp, WordUnaryOpKind, print_operation,
    should_skip_operation,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MAX_VALUE, MemoryRepresentation, MultiSwitch, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable;
use crate::src::compiler::turboshaft::use_map::UseMap;
use crate::src::compiler::turboshaft::utils::{
    MultiSwitchIntegral, any_of, eq, multi, multi_2, multi_bool, should_skip_optimization_step,
};
use crate::src::copies::base::logging::{cmp_eq_impl_bin_op, cmp_eq_impl_f64, cmp_eq_impl_register_representation};
use crate::src::copies::base::small_vector::INLINE_SIZE_2;
use crate::src::copies::lib::algorithm::find_instruction_operand;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::numbers::conversions::is_smi_double;
use crate::src::objects::smi::Smi;
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::printf;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    InstructionOperandVector, Instructions, IntVector, ZoneAbslFlatHashMapU32U32, ZoneUnorderedMap, ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyBase;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorU32FlatHashMapPolicyU32, RawHashSetU32U32FlatHashMapPolicy,
};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::index::OptionalV;
#[cfg(feature = "dchecks")]
use crate::{
    include::v8_internal::smi_values_are31_bits, src::compiler::turboshaft::operations::INPUT_COUNT_1,
    src::compiler::turboshaft::operations::INPUT_COUNT_3,
    src::compiler::turboshaft::operations::SelectOpImplementation, src::compiler::write_barrier_kind::WriteBarrierKind,
};

/// The flags continuation is a way to combine a branch or a materialization
/// of a boolean value with an instruction that sets the flags register.
/// The whole instruction is treated as a unit by the register allocator, and
/// thus no spills or moves can be introduced between the flags-setting
/// instruction and the branch or set it should be combined with.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsContinuation {
    pub mode: FlagsMode,
    pub condition: FlagsCondition,
    /// Only valid if mode ==
    /// kFlags_conditional_*
    pub final_condition: FlagsCondition,
    /// Only valid if mode ==
    /// kFlags_conditional_*.
    pub num_conditional_compares: u32,
    /// Only valid if mode == kFlags_conditional_*.
    pub compares: array<ConditionalCompare, 4>,
    /// Only valid if mode == Flags_deoptimize*
    pub reason: DeoptimizeReason,
    /// Only valid if mode == Flags_deoptimize*
    pub node_id: u32,
    /// Only valid if mode == Flags_deoptimize*
    pub feedback: FeedbackSource,
    /// Only valid if mode == Flags_deoptimize*
    /// or mode == Flags_set.
    pub frame_state_or_result: OpIndex,
    /// Only valid if mode == Flags_branch*.
    pub true_block: *mut Block,
    /// Only valid if mode == Flags_branch*.
    pub false_block: *mut Block,
    /// Only valid if mode == Flags_trap or
    /// mode == Flags_conditional_trap.
    pub trap_id: TrapId,
    /// Only valid if mode == Flags_select.
    pub true_value: OpIndex,
    /// Only valid if mode == Flags_select.
    pub false_value: OpIndex,
    pub hint: BranchHint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalCompare {
    pub code: u32,
    pub compare_condition: FlagsCondition,
    pub default_flags: FlagsCondition,
    pub lhs: OpIndex,
    pub rhs: OpIndex,
}

impl ConditionalCompare {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            code: 0,
            compare_condition: FlagsCondition::Equal,
            default_flags: FlagsCondition::Equal,
            lhs: OpIndex::new(),
            rhs: OpIndex::new(),
        }
    }
}

impl FlagsContinuation {
    /// This limit covered almost all the opportunities when compiling the debug
    /// builtins.
    pub const MAX_COMPARE_CHAIN_SIZE: usize = 4;

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).mode = FlagsMode::Flags_none;
        (*this).compares = array::new();
        (*this).feedback = FeedbackSource::new();
        (*this).frame_state_or_result = OpIndex::new();
        (*this).true_value = OpIndex::new();
        (*this).false_value = OpIndex::new();
        (*this).hint = BranchHint::None;
    }

    #[inline]
    pub unsafe fn for_hinted_branch(
        condition: FlagsCondition,
        true_block: *mut Block,
        false_block: *mut Block,
        hint: BranchHint,
    ) -> Self {
        rt::local!(v = Self::construct_with_mode(FlagsMode::Flags_branch, condition, true_block, false_block, hint));
        *v
    }

    /// Creates a new flags continuation for an eager deoptimization exit.
    #[inline]
    pub unsafe fn for_deoptimize(
        condition: FlagsCondition,
        reason: DeoptimizeReason,
        node_id: u32,
        feedback: FeedbackSource,
        frame_state: V<EagerFrameState>,
    ) -> Self {
        rt::dcheck!(frame_state.base.valid());
        rt::local!(
            v = Self::construct_with_mode_and_reason(
                FlagsMode::Flags_deoptimize,
                condition,
                reason,
                node_id,
                feedback,
                frame_state.base
            )
        );
        *v
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn for_deoptimize_for_testing(
        condition: FlagsCondition,
        reason: DeoptimizeReason,
        node_id: u32,
        feedback: FeedbackSource,
        frame_state: OptionalV<EagerFrameState>,
    ) -> Self {
        // Tests (e.g. test-instruction-scheduler.cc) may not pass a valid
        // frame_state as that doesn't matter for the test.
        rt::local!(
            v = Self::construct_with_mode_and_reason(
                FlagsMode::Flags_deoptimize,
                condition,
                reason,
                node_id,
                feedback,
                frame_state.value_or_invalid().base
            )
        );
        *v
    }

    /// Creates a new flags continuation for a boolean value.
    #[inline]
    pub unsafe fn for_set(condition: FlagsCondition, result: OpIndex) -> Self {
        rt::local!(v = Self::construct_with_condition(condition, result));
        *v
    }

    /// Creates a new flags continuation for a wasm trap.
    #[inline]
    pub unsafe fn for_trap(condition: FlagsCondition, trap_id: TrapId) -> Self {
        rt::local!(v = Self::construct_with_condition_and_trap_id(condition, trap_id));
        *v
    }

    #[inline]
    pub unsafe fn for_select(
        condition: FlagsCondition,
        result: OpIndex,
        true_value: OpIndex,
        false_value: OpIndex,
    ) -> Self {
        rt::local!(v = Self::construct_with_condition_and_true_value(condition, result, true_value, false_value));
        *v
    }

    #[inline]
    pub unsafe fn is_branch(this: *const Self) -> bool { matches!((*this).mode, FlagsMode::Flags_branch) }

    #[inline]
    pub unsafe fn is_conditional_branch(this: *const Self) -> bool {
        matches!((*this).mode, FlagsMode::Flags_conditional_branch)
    }

    #[inline]
    pub unsafe fn is_deoptimize(this: *const Self) -> bool { matches!((*this).mode, FlagsMode::Flags_deoptimize) }

    #[inline]
    pub unsafe fn is_set(this: *const Self) -> bool { matches!((*this).mode, FlagsMode::Flags_set) }

    #[inline]
    pub unsafe fn is_trap(this: *const Self) -> bool { matches!((*this).mode, FlagsMode::Flags_trap) }

    #[inline]
    pub unsafe fn is_conditional_trap(this: *const Self) -> bool {
        matches!((*this).mode, FlagsMode::Flags_conditional_trap)
    }

    #[inline]
    pub unsafe fn is_select(this: *const Self) -> bool { matches!((*this).mode, FlagsMode::Flags_select) }

    #[inline]
    // DCHECK(!is_none());
    pub unsafe fn condition(this: *const Self) -> FlagsCondition { (*this).condition }

    #[inline]
    // DCHECK(is_deoptimize());
    pub unsafe fn reason(this: *const Self) -> DeoptimizeReason { (*this).reason }

    #[inline]
    // DCHECK(is_deoptimize());
    pub unsafe fn node_id(this: *const Self) -> u32 { (*this).node_id }

    #[inline]
    // DCHECK(is_deoptimize());
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback }

    #[inline]
    // DCHECK(is_deoptimize());
    pub unsafe fn frame_state(this: *const Self) -> OpIndex { (*this).frame_state_or_result }

    #[inline]
    // DCHECK(IsSet() || is_select());
    pub unsafe fn result(this: *const Self) -> OpIndex { (*this).frame_state_or_result }

    #[inline]
    // DCHECK(is_trap() || is_conditional_trap());
    pub unsafe fn trap_id(this: *const Self) -> TrapId { (*this).trap_id }

    #[inline]
    // DCHECK(is_branch() || is_conditional_branch());
    pub unsafe fn true_block(this: *const Self) -> *mut Block { (*this).true_block }

    #[inline]
    // DCHECK(is_branch() || is_conditional_branch());
    pub unsafe fn false_block(this: *const Self) -> *mut Block { (*this).false_block }

    #[inline]
    // DCHECK(is_select());
    pub unsafe fn true_value(this: *const Self) -> OpIndex { (*this).true_value }

    #[inline]
    // DCHECK(is_select());
    pub unsafe fn false_value(this: *const Self) -> OpIndex { (*this).false_value }

    #[inline]
    pub unsafe fn negate(this: *mut Self) {
        // DCHECK(!is_none());
        rt::dcheck!(!Self::is_conditional_trap(this) && !Self::is_conditional_branch(this));
        (*this).condition = negate_flags_condition((*this).condition);
    }

    #[inline]
    pub unsafe fn commute(this: *mut Self) {
        // DCHECK(!is_none());
        rt::dcheck!(!Self::is_conditional_trap(this) && !Self::is_conditional_branch(this));
        (*this).condition = commute_flags_condition((*this).condition);
    }

    #[inline]
    pub unsafe fn overwrite_and_negate_if_equal(this: *mut Self, condition: FlagsCondition) {
        rt::dcheck!(matches!((*this).condition, FlagsCondition::Equal | FlagsCondition::NotEqual));
        rt::dcheck!(!Self::is_conditional_trap(this) && !Self::is_conditional_branch(this));
        let negate = matches!((*this).condition, FlagsCondition::Equal);
        (*this).condition = condition;
        if negate {
            Self::negate(this);
        }
    }

    #[inline]
    pub unsafe fn overwrite_unsigned_if_signed(this: *mut Self) {
        rt::dcheck!(!Self::is_conditional_trap(this) && !Self::is_conditional_branch(this));
        match (*this).condition {
            FlagsCondition::SignedLessThan => {
                (*this).condition = FlagsCondition::UnsignedLessThan;
            }
            FlagsCondition::SignedLessThanOrEqual => {
                (*this).condition = FlagsCondition::UnsignedLessThanOrEqual;
            }
            FlagsCondition::SignedGreaterThan => {
                (*this).condition = FlagsCondition::UnsignedGreaterThan;
            }
            FlagsCondition::SignedGreaterThanOrEqual => {
                (*this).condition = FlagsCondition::UnsignedGreaterThanOrEqual;
            }
            _ => {}
        }
    }

    /// Encodes this flags continuation into the given opcode.
    #[inline]
    pub unsafe fn encode(this: *mut Self, mut opcode: u32) -> u32 {
        opcode |= FlagsModeField::encode((*this).mode);
        if !matches!((*this).mode, FlagsMode::Flags_none) {
            opcode |= FlagsConditionField::encode((*this).condition);
        }
        opcode
    }

    #[inline]
    pub unsafe fn construct_with_mode(
        this: *mut Self,
        mode: FlagsMode,
        condition: FlagsCondition,
        true_block: *mut Block,
        false_block: *mut Block,
        hint: BranchHint,
    ) {
        (*this).mode = mode;
        (*this).condition = condition;
        (*this).compares = array::new();
        (*this).feedback = FeedbackSource::new();
        (*this).frame_state_or_result = OpIndex::new();
        (*this).true_block = true_block;
        (*this).false_block = false_block;
        (*this).true_value = OpIndex::new();
        (*this).false_value = OpIndex::new();
        (*this).hint = hint;
        rt::dcheck!(matches!(mode, FlagsMode::Flags_branch));
        rt::dcheck!(!true_block.is_null());
        rt::dcheck!(!false_block.is_null());
    }

    #[inline]
    pub unsafe fn construct_with_mode_and_reason(
        this: *mut Self,
        mode: FlagsMode,
        condition: FlagsCondition,
        reason: DeoptimizeReason,
        node_id: u32,
        feedback: FeedbackSource,
        frame_state: OpIndex,
    ) {
        (*this).mode = mode;
        (*this).condition = condition;
        (*this).compares = array::new();
        (*this).reason = reason;
        (*this).node_id = node_id;
        (*this).feedback = feedback;
        (*this).frame_state_or_result = frame_state;
        (*this).true_value = OpIndex::new();
        (*this).false_value = OpIndex::new();
        (*this).hint = BranchHint::None;
        rt::dcheck!(matches!(mode, FlagsMode::Flags_deoptimize));
        // NOTE: Tests might use this constructor with an invalid frame_state, which
        // is okay because it's never actually accessed.
    }

    #[inline]
    pub unsafe fn construct_with_condition(this: *mut Self, condition: FlagsCondition, result: OpIndex) {
        (*this).mode = FlagsMode::Flags_set;
        (*this).condition = condition;
        (*this).compares = array::new();
        (*this).feedback = FeedbackSource::new();
        (*this).frame_state_or_result = result;
        (*this).true_value = OpIndex::new();
        (*this).false_value = OpIndex::new();
        (*this).hint = BranchHint::None;
        rt::dcheck!(result.valid());
    }

    #[inline]
    pub unsafe fn construct_with_condition_and_trap_id(this: *mut Self, condition: FlagsCondition, trap_id: TrapId) {
        (*this).mode = FlagsMode::Flags_trap;
        (*this).condition = condition;
        (*this).compares = array::new();
        (*this).feedback = FeedbackSource::new();
        (*this).frame_state_or_result = OpIndex::new();
        (*this).trap_id = trap_id;
        (*this).true_value = OpIndex::new();
        (*this).false_value = OpIndex::new();
        (*this).hint = BranchHint::None;
    }

    #[inline]
    pub unsafe fn construct_with_condition_and_true_value(
        this: *mut Self,
        condition: FlagsCondition,
        result: OpIndex,
        true_value: OpIndex,
        false_value: OpIndex,
    ) {
        (*this).mode = FlagsMode::Flags_select;
        (*this).condition = condition;
        (*this).compares = array::new();
        (*this).feedback = FeedbackSource::new();
        (*this).frame_state_or_result = result;
        (*this).true_value = true_value;
        (*this).false_value = false_value;
        (*this).hint = BranchHint::None;
        rt::dcheck!(result.valid());
        rt::dcheck!(true_value.valid());
        rt::dcheck!(false_value.valid());
    }
}

rt::forward!(ConditionalCompare as New: new() -> Self = Self::new);

/// This struct connects nodes of parameters which are going to be pushed on the
/// call stack with their parameter index in the call descriptor of the callee.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushParameter {
    pub node: OpIndex,
    pub location: LinkageLocation,
    /// For Wasm return values in registers that need pointer decompression, `op`
    /// holds the temporary operand at the return location so `emit_prepare_results`
    /// can decompress it into `node`'s virtual register.
    pub op: InstructionOperand,
    pub needs_decompression: bool,
}

impl PushParameter {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).node = (*other).node;
        (*this).location = (*other).location;
        (*this).op = (*other).op;
        (*this).needs_decompression = (*other).needs_decompression;
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).node = (*other).node;
        (*this).location = (*other).location;
        (*this).op = (*other).op;
        (*this).needs_decompression = (*other).needs_decompression;
        this
    }

    #[inline]
    pub unsafe fn new(n: OpIndex, l: LinkageLocation) -> Self {
        Self { node: n, location: l, op: InstructionOperand::new(), needs_decompression: false }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FrameStateInputKind {
    Any,
    StackSlot,
}

/// Instruction selection generates an InstructionSequence for a given Schedule.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelector {
    pub base: OperationMatcher,
    // ===========================================================================
    pub zone: *mut Zone,
    pub linkage: *mut Linkage,
    pub sequence: *mut InstructionSequence,
    pub source_positions: *mut GrowingOpIndexSidetable<SourcePosition>,
    pub source_position_mode: SourcePositionMode,
    pub features: CpuFeatureSet,
    pub schedule: *mut Graph,
    pub current_block: *const Block,
    pub instructions: Instructions,
    pub continuation_inputs: InstructionOperandVector,
    pub continuation_outputs: InstructionOperandVector,
    pub continuation_temps: InstructionOperandVector,
    pub defined: BitVector,
    pub used: BitVector,
    pub effect_level: IntVector,
    pub current_effect_level: i32,
    pub virtual_registers: IntVector,
    pub virtual_register_rename: IntVector,
    pub scheduler: *mut InstructionScheduler,
    pub enable_scheduling: EnableScheduling,
    pub enable_roots_relative_addressing: EnableRootsRelativeAddressing,
    pub enable_switch_jump_table: EnableSwitchJumpTable,
    pub state_values_cache:
        ZoneUnorderedMap<FrameStateInput, *mut CachedStateValues, FrameStateInputHash, FrameStateInputEqual>,
    pub frame: *mut Frame,
    pub instruction_selection_failed: bool,
    pub instr_origins: ZoneVector<pair<i32, i32>>,
    pub trace_turbo: EnableTraceTurboJson,
    pub ensure_deterministic_nan: EnsureDeterministicNan,
    pub tick_counter: *mut TickCounter,
    /// The broker is only used for unparking the LocalHeap for diagnostic printing
    /// for failed StaticAsserts.
    pub broker: *mut JSHeapBroker,
    /// Store the maximal unoptimized frame height and an maximal number of pushed
    /// arguments (for calls). Later used to apply an offset to stack checks.
    pub max_unoptimized_frame_height: *mut usize,
    pub max_pushed_argument_count: *mut usize,
    /// Turboshaft-adapter only.
    pub turboshaft_use_map: OptionalUseMap,
    pub trapping_loads_to_remove: OptionalBitVector,
    pub additional_trapping_instructions: OptionalBitVector,
    pub node_count: usize,
    /// Holds lazily-computed results for whether phi nodes guarantee their upper
    /// 32 bits to be zero. Indexed by node ID; nobody reads or writes the values
    /// for non-phi nodes.
    pub phi_states: ZoneVector<Upper32BitsState>,
    pub params_to_decompress: ZoneVector<pair<OpIndex, i32>>,
    pub param_instructions_start: i32,
}

impl InstructionSelector {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        OptionalUseMap::destroy_2(&raw mut (*this).turboshaft_use_map);
        ZoneUnorderedMap::destroy(&raw mut (*this).state_values_cache);
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SourcePositionMode {
    CallSourcePositions,
    AllSourcePositions,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EnableScheduling {
    DisableScheduling = 0,
    EnableScheduling = 1,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EnableRootsRelativeAddressing {
    DisableRootsRelativeAddressing = 0,
    EnableRootsRelativeAddressing = 1,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EnableSwitchJumpTable {
    DisableSwitchJumpTable = 0,
    EnableSwitchJumpTable = 1,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EnableTraceTurboJson {
    DisableTraceTurboJson = 0,
    EnableTraceTurboJson = 1,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EnsureDeterministicNan {
    NoDeterministicNan = 0,
    EnsureDeterministicNan = 1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadView {
    pub node: OpIndex,
    pub load: *const LoadOp,
    pub load_transform: *const Simd128LoadTransformOp,
    pub load_transform256: *const Simd256LoadTransformOp,
}

impl LoadView {
    #[inline]
    pub unsafe fn construct(this: *mut Self, graph: *mut Graph, node: OpIndex) {
        (*this).node = node;
        (*this).load = ptr::null();
        (*this).load_transform = ptr::null();
        (*this).load_transform256 = ptr::null();
        match (*Graph::get_mut(graph, (*this).node)).opcode {
            Opcode::Load => {
                (*this).load = Operation::cast_mut::<LoadOp>(Graph::get_mut(graph, (*this).node));
            }
            Opcode::Simd128LoadTransform => {
                (*this).load_transform =
                    Operation::cast_mut::<Simd128LoadTransformOp>(Graph::get_mut(graph, (*this).node));
            }
            Opcode::Simd256LoadTransform => {
                (*this).load_transform256 =
                    Operation::cast_mut::<Simd256LoadTransformOp>(Graph::get_mut(graph, (*this).node));
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    // DCHECK_NOT_NULL(load);
    pub unsafe fn loaded_rep(this: *const Self) -> MachineType { LoadOp::machine_type((*this).load) }

    #[inline]
    // DCHECK_NOT_NULL(load);
    pub unsafe fn ts_loaded_rep(this: *const Self) -> MemoryRepresentation { (*(*this).load).loaded_rep }

    #[inline]
    // DCHECK_NOT_NULL(load);
    pub unsafe fn ts_result_rep(this: *const Self) -> RegisterRepresentation { (*(*this).load).result_rep }

    #[inline]
    pub unsafe fn is_trapping(this: *const Self) -> bool {
        let t = Self::kind(this);
        t.with_trap_handler()
    }

    #[inline]
    pub unsafe fn has_shared_base(this: *const Self) -> bool {
        let t = Self::kind(this);
        t.shared_base_bit()
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> LoadOpKind {
        if !(*this).load.is_null() {
            return (*(*this).load).kind;
        }
        if !(*this).load_transform.is_null() {
            return (*(*this).load_transform).load_kind;
        }
        if !(*this).load_transform256.is_null() {
            return (*(*this).load_transform256).load_kind;
        }
        unreachable!()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreView {
    pub node: OpIndex,
    pub op: *const StoreOp,
}

impl StoreView {
    #[inline]
    pub unsafe fn new(graph: *mut Graph, node: OpIndex) -> Self {
        let mut this = Self { node, op: ptr::null() };
        this.op = Operation::cast_mut::<StoreOp>(Graph::get_mut(graph, this.node));
        this
    }

    #[inline]
    pub unsafe fn stored_rep(self) -> StoreRepresentation {
        StoreRepresentation::new((*self.op).stored_rep.to_machine_type().representation(), (*self.op).write_barrier)
    }

    #[inline]
    pub unsafe fn ts_stored_rep(self) -> MemoryRepresentation { (*self.op).stored_rep }

    #[inline]
    pub unsafe fn memory_order(self) -> optional<u8> { StoreOp::memory_order(self.op) }

    #[inline]
    pub unsafe fn access_kind(self) -> MemoryAccessKind {
        if (*self.op).kind.with_trap_handler() { MemoryAccessKind::Trapping } else { MemoryAccessKind::Normal }
    }

    #[inline]
    pub unsafe fn is_atomic(self) -> bool { (*self.op).kind.is_atomic() }

    #[inline]
    pub unsafe fn base(self) -> OpIndex { StoreOp::base(self.op) }

    #[inline]
    pub unsafe fn index(self) -> OptionalOpIndex { StoreOp::index(self.op) }

    #[inline]
    pub unsafe fn value(self) -> OpIndex { StoreOp::value(self.op) }

    #[inline]
    pub unsafe fn trusted_pointer_tag(self) -> TrustedPointerTag { StoreOp::trusted_pointer_tag(self.op) }

    #[inline]
    pub unsafe fn displacement(self) -> i32 {
        let mut offset = (*self.op).offset;
        if (*self.op).kind.tagged_base_bit() {
            check_ge!(
                offset,
                i32::MIN + HEAP_OBJECT_TAG,
                c"offset >= std::numeric_limits<int32_t>::min() + kHeapObjectTag"
            );
            offset = offset.wrapping_sub(HEAP_OBJECT_TAG);
        }
        offset
    }

    #[inline]
    pub unsafe fn element_size_log2(self) -> u8 { (*self.op).element_size_log2 }

    #[inline]
    pub unsafe fn to_op_index(self) -> OpIndex { self.node }
}

/// TODO(391750831): Inline this.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleView {
    pub node: OpIndex,
    pub input_mapping: SmallVector<i32, 2>,
    pub op128: *const Simd128ShuffleOp,
}

impl SimdShuffleView {
    #[inline]
    pub unsafe fn construct(this: *mut Self, graph: *const Graph, node: OpIndex) {
        (*this).node = node;
        SmallVector::construct::<{ INLINE_SIZE_2 }>(&raw mut (*this).input_mapping);
        (*this).op128 = Operation::cast::<Simd128ShuffleOp>(Graph::get(graph, node));
        // Initialize input mapping.
        let mut i: i32 = 0;
        while i < INPUT_COUNT_2 as i32 {
            SmallVector::push_back(&raw mut (*this).input_mapping, i);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { array::data(&raw const (*(*this).op128).shuffle) }

    #[inline]
    // DCHECK_LT(index, op128->input_count);
    pub unsafe fn input(this: *const Self, index: i32) -> OpIndex {
        OperationT::input(
            &raw const (*(*this).op128).base.base,
            *SmallVector::index(&raw const (*this).input_mapping, index as usize) as usize,
        )
        .base
    }

    #[inline]
    pub unsafe fn swap_inputs(this: *mut Self) {
        swap_mut(
            SmallVector::index_mut(&raw mut (*this).input_mapping, 0),
            SmallVector::index_mut(&raw mut (*this).input_mapping, 1),
        );
    }

    #[inline]
    pub unsafe fn duplicate_first_input(this: *mut Self) {
        // DCHECK_LE(2, input_mapping.size());
        *SmallVector::index_mut(&raw mut (*this).input_mapping, 1) =
            *SmallVector::index_mut(&raw mut (*this).input_mapping, 0);
    }

    #[inline]
    pub unsafe fn to_op_index(this: *const Self) -> OpIndex { (*this).node }
}

impl rt::Destroy for SimdShuffleView {
    #[inline(always)]
    unsafe fn destroy(this: *mut SimdShuffleView) { SimdShuffleView::destroy(this) }
}

pub type CallBufferFlag = u32;
impl InstructionSelector {
    pub const CALL_CODE_IMMEDIATE: CallBufferFlag = 1 << 0;
    pub const CALL_ADDRESS_IMMEDIATE: CallBufferFlag = 1 << 1;
    pub const CALL_TAIL: CallBufferFlag = 1 << 2;
    pub const CALL_FIXED_TARGET_REGISTER: CallBufferFlag = 1 << 3;
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Upper32BitsState {
    NotYetChecked,
    Zero,
    MayBeNonZero,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateInput {
    pub node: OpIndex,
    pub kind: FrameStateInputKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateInputHash {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateInputEqual {
    pub _empty: u8,
}

impl InstructionSelector {
    // ===========================================================================
    // ============== Architecture-independent CPU feature methods. ==============
    // ===========================================================================

    #[inline]
    pub unsafe fn is_supported(this: *const Self, f: CpuFeature) -> bool { (*this).features.contains(f) }

    /// Checks if {node} is currently live.
    #[inline]
    pub unsafe fn is_live(this: *const Self, node: OpIndex) -> bool {
        !Self::is_defined(this, node) && Self::is_used(this, node)
    }

    /// Checks if {node} is currently live, ignoring the is_required_when_unused
    /// effect.
    #[inline]
    pub unsafe fn is_really_live(this: *const Self, node: OpIndex) -> bool {
        !Self::is_defined(this, node) && Self::is_really_used(this, node)
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { InstructionSequence::isolate(Self::sequence(this)) }

    #[inline]
    pub unsafe fn inputs(this: *mut Self, node: OpIndex) -> TupleVV<V<Any>> {
        let op = (*this).base.cast::<WordBinopOp>(V::from_op_index(node));
        Self::inputs_impl(this, op, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline]
    pub unsafe fn inputs_impl(
        this: *mut Self,
        op: *const WordBinopOp,
        p2: integer_sequence_2<usize>,
    ) -> TupleVV<V<Any>> {
        make_tuple_with_2_args::<V<Any>, _, _, _, _>(
            OperationT::input(op as *const OperationT<WordBinopOp>, 0),
            OperationT::input(op as *const OperationT<WordBinopOp>, 1),
        )
    }

    /// Records that this trapping_load node can be deleted if not used, even
    /// though it has a required_when_unused effect.
    #[inline]
    pub unsafe fn set_trapping_load_to_remove(this: *mut Self, node: OpIndex) {
        rt::dcheck!(Self::is_trapping_load(this, node));
        BitVector::add(OptionalBitVector::arrow_mut_2(&raw mut (*this).trapping_loads_to_remove), node.id() as i32);
    }

    /// Records that this node embeds a trapping_load as operand, and so it is
    /// itself a trapping instruction, for which we'll need to record the source
    /// position.
    #[inline]
    pub unsafe fn mark_as_trapping_instruction(this: *mut Self, node: OpIndex) {
        BitVector::add(
            OptionalBitVector::arrow_mut_2(&raw mut (*this).additional_trapping_instructions),
            node.id() as i32,
        );
    }

    #[inline]
    pub unsafe fn block_terminator(this: *const Self, block: *const Block) -> OpIndex {
        Graph::previous_index((*this).schedule, Block::end(block))
    }

    /// TODO(nicohartmann): Maybe we should get rid of this.
    #[inline]
    pub unsafe fn turboshaft_graph(this: *const Self) -> *mut Graph { (*this).schedule }

    #[inline]
    pub unsafe fn block(this: *const Self, schedule: *mut Graph, node: OpIndex) -> *mut Block {
        // TODO(nicohartmann@): This might be too slow and we should consider
        // precomputing.
        Graph::get_block_index_mut(schedule, Graph::block_of(schedule, node))
    }

    #[inline]
    pub unsafe fn rpo_number(this: *const Self, block: *const Block) -> RpoNumber {
        RpoNumber::from_int(Block::index(block).id() as i32)
    }

    #[inline]
    pub unsafe fn rpo_order(this: *mut Self, schedule: *mut Graph) -> *const ZoneVector<*mut Block> {
        Graph::blocks_vector(schedule)
    }

    #[inline]
    pub unsafe fn is_loop_header(this: *const Self, block: *const Block) -> bool { Block::is_loop(block) }

    #[inline]
    pub unsafe fn predecessor_at(this: *const Self, block: *const Block, index: usize) -> *mut Block {
        rt::temp!(t, SmallVector<*mut Block, 8>);
        Block::predecessors(t.p(), block);
        *<SmallVector<*mut Block, 8>>::index_mut(t.live(), index)
    }

    #[inline]
    pub unsafe fn nodes(this: *mut Self, block: *const Block) -> iterator_range<OpIndexIterator> {
        Graph::operation_indices((*this).schedule, block)
    }

    #[inline]
    pub unsafe fn is_heap_constant(this: *const Self, node: OpIndex) -> bool {
        let constant = (*this).base.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::from_op_index(node));
        if constant.is_null() {
            return false;
        }
        matches!((*constant).kind, ConstantOpKind::HeapObject)
    }

    #[inline]
    pub unsafe fn is_external_constant(this: *const Self, node: OpIndex) -> bool {
        let constant = (*this).base.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::from_op_index(node));
        if constant.is_null() {
            return false;
        }
        matches!((*constant).kind, ConstantOpKind::External)
    }

    #[inline]
    pub unsafe fn is_relocatable_wasm_constant(this: *const Self, node: OpIndex) -> bool {
        let constant = (*this).base.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::from_op_index(node));
        if constant.is_null() {
            return false;
        }
        eq(
            (*constant).kind,
            any_of::<tuple_2_2<*const ConstantOpKind, *const ConstantOpKind>>::new(
                &ConstantOpKind::RelocatableWasmCall,
                &ConstantOpKind::RelocatableWasmStubCall,
            ),
        )
    }

    #[inline]
    pub unsafe fn is_load_or_load_immutable(this: *const Self, node: OpIndex) -> bool {
        matches!((*(*this).base.get(V::from_op_index(node))).opcode, Opcode::Load)
    }

    #[inline]
    pub unsafe fn is_load(this: *const Self, node: OpIndex) -> bool {
        let op = (*this).base.get(V::from_op_index(node));
        Operation::is::<{ OperationT::<LoadOp>::OPCODE as u8 }>(op)
            || Operation::is::<{ OperationT::<Simd128LoadTransformOp>::OPCODE as u8 }>(op)
            || Operation::is::<{ OperationT::<Simd256LoadTransformOp>::OPCODE as u8 }>(op)
    }

    #[inline]
    pub unsafe fn load_view(this: *mut Self, node: OpIndex) -> LoadView {
        rt::dcheck!(Self::is_load(this, node));
        rt::local!(v = LoadView::construct((*this).schedule, node));
        *v
    }

    #[inline]
    pub unsafe fn store_view(this: *mut Self, node: OpIndex) -> StoreView { StoreView::new((*this).schedule, node) }
}

impl SimdShuffleView {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SmallVector::destroy(&raw mut (*this).input_mapping); }
}

impl InstructionSelector {
    #[inline]
    pub unsafe fn simd_shuffle_view(ret: *mut SimdShuffleView, this: *mut Self, node: OpIndex) {
        SimdShuffleView::construct(ret, (*this).schedule, node);
    }

    #[inline]
    pub unsafe fn use_instruction_scheduling(this: *const Self) -> bool {
        !matches!((*this).enable_scheduling, EnableScheduling::DisableScheduling)
            && InstructionScheduler::scheduler_supported()
    }

    #[inline]
    pub unsafe fn mark_as_representation(this: *mut Self, rep: RegisterRepresentation, node: OpIndex) {
        Self::mark_as_representation_machine_representation_op_index(this, rep.base.machine_representation(), node);
    }

    #[inline]
    pub unsafe fn mark_as_word32(this: *mut Self, node: OpIndex) {
        Self::mark_as_representation_machine_representation_op_index(this, MachineRepresentation::Word32, node);
    }

    #[inline]
    pub unsafe fn mark_as_word64(this: *mut Self, node: OpIndex) {
        Self::mark_as_representation_machine_representation_op_index(this, MachineRepresentation::Word64, node);
    }

    #[inline]
    pub unsafe fn mark_as_float32(this: *mut Self, node: OpIndex) {
        Self::mark_as_representation_machine_representation_op_index(this, MachineRepresentation::Float32, node);
    }

    #[inline]
    pub unsafe fn mark_as_float64(this: *mut Self, node: OpIndex) {
        Self::mark_as_representation_machine_representation_op_index(this, MachineRepresentation::Float64, node);
    }

    #[inline]
    pub unsafe fn mark_as_simd128(this: *mut Self, node: OpIndex) {
        Self::mark_as_representation_machine_representation_op_index(this, MachineRepresentation::Simd128, node);
    }

    #[inline]
    pub unsafe fn mark_as_simd256(this: *mut Self, node: OpIndex) {
        Self::mark_as_representation_machine_representation_op_index(this, MachineRepresentation::Simd256, node);
    }

    #[inline]
    pub unsafe fn mark_as_tagged(this: *mut Self, node: OpIndex) {
        Self::mark_as_representation_machine_representation_op_index(this, MachineRepresentation::Tagged, node);
    }

    #[inline]
    pub unsafe fn mark_as_compressed(this: *mut Self, node: OpIndex) {
        Self::mark_as_representation_machine_representation_op_index(this, MachineRepresentation::Compressed, node);
    }

    /// Canonicalize shuffles to make pattern matching simpler. Returns the shuffle
    /// indices, and a boolean indicating if the shuffle is a swizzle (one input).
    #[inline]
    pub unsafe fn canonicalize_shuffle(
        this: *mut Self,
        view: *mut SimdShuffleView,
        shuffle: *mut u8,
        is_swizzle: *mut bool,
    ) {
        // Get raw shuffle indices.
        // DCHECK(view.isSimd128());
        rt::memcpy_inline(shuffle as *mut rt::c_void, SimdShuffleView::data(view) as *const rt::c_void, 16usize);
        let mut needs_swap = false;
        let inputs_equal = Self::get_virtual_register(this, SimdShuffleView::input(view, 0))
            == Self::get_virtual_register(this, SimdShuffleView::input(view, 1));
        SimdShuffle::canonicalize_shuffle::<16>(inputs_equal, shuffle, &raw mut needs_swap, is_swizzle);
        if needs_swap {
            Self::swap_shuffle_inputs(this, view);
        }
        // Duplicate the first input; for some shuffles on some architectures, it's
        // easiest to implement a swizzle as a shuffle so it might be used.
        if *is_swizzle {
            SimdShuffleView::duplicate_first_input(view);
        }
    }

    // ===========================================================================

    #[inline]
    pub unsafe fn schedule(this: *const Self) -> *mut Graph { (*this).schedule }

    #[inline]
    pub unsafe fn linkage(this: *const Self) -> *mut Linkage { (*this).linkage }

    #[inline]
    pub unsafe fn sequence(this: *const Self) -> *mut InstructionSequence { (*this).sequence }

    #[inline]
    // DCHECK(turboshaft_use_map.has_value());
    pub unsafe fn turboshaft_uses(this: *const Self, node: OpIndex) -> ConstVector<OpIndex> {
        UseMap::uses(OptionalUseMap::arrow_2(&raw const (*this).turboshaft_use_map), node)
    }

    #[inline]
    pub unsafe fn instruction_zone(this: *const Self) -> *mut Zone { InstructionSequence::zone(Self::sequence(this)) }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn set_instruction_selection_failed(this: *mut Self) { (*this).instruction_selection_failed = true; }

    #[inline]
    pub unsafe fn instruction_selection_failed(this: *mut Self) -> bool { (*this).instruction_selection_failed }
}

impl rt::Destroy for InstructionSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstructionSelector) { InstructionSelector::destroy(this) }
}

impl InstructionSelector {
    pub unsafe fn construct(
        this: *mut Self,
        mut zone: *mut Zone,
        node_count: usize,
        linkage: *mut Linkage,
        sequence: *mut InstructionSequence,
        schedule: *mut Graph,
        source_positions: *mut GrowingOpIndexSidetable<SourcePosition>,
        frame: *mut Frame,
        enable_switch_jump_table: EnableSwitchJumpTable,
        tick_counter: *mut TickCounter,
        broker: *mut JSHeapBroker,
        max_unoptimized_frame_height: *mut usize,
        max_pushed_argument_count: *mut usize,
        source_position_mode: SourcePositionMode,
        features: CpuFeatureSet,
        enable_scheduling: EnableScheduling,
        enable_roots_relative_addressing: EnableRootsRelativeAddressing,
        trace_turbo: EnableTraceTurboJson,
        ensure_deterministic_nan: EnsureDeterministicNan,
    ) {
        *(this as *mut OperationMatcher) = OperationMatcher::new(schedule);
        (*this).zone = zone;
        (*this).linkage = linkage;
        (*this).sequence = sequence;
        (*this).source_positions = source_positions;
        (*this).source_position_mode = source_position_mode;
        (*this).features = features;
        (*this).schedule = schedule;
        (*this).current_block = ptr::null();
        (*this).instructions = Instructions::new(zone);
        (*this).continuation_inputs = InstructionOperandVector::new(InstructionSequence::zone(sequence));
        (*this).continuation_outputs = InstructionOperandVector::new(InstructionSequence::zone(sequence));
        (*this).continuation_temps = InstructionOperandVector::new(InstructionSequence::zone(sequence));
        BitVector::construct_with_length(&raw mut (*this).defined, node_count as i32, zone);
        BitVector::construct_with_length(&raw mut (*this).used, node_count as i32, zone);
        (*this).effect_level = IntVector::with_size_and_def(node_count, 0, zone);
        (*this).virtual_registers =
            IntVector::with_size_and_def(node_count, InstructionOperand::INVALID_VIRTUAL_REGISTER, zone);
        (*this).virtual_register_rename = IntVector::new(zone);
        (*this).scheduler = ptr::null_mut();
        (*this).enable_scheduling = enable_scheduling;
        (*this).enable_roots_relative_addressing = enable_roots_relative_addressing;
        (*this).enable_switch_jump_table = enable_switch_jump_table;
        ZoneUnorderedMap::construct(&raw mut (*this).state_values_cache, zone, 0);
        (*this).frame = frame;
        (*this).instruction_selection_failed = false;
        (*this).instr_origins = ZoneVector::new(InstructionSequence::zone(sequence));
        (*this).trace_turbo = trace_turbo;
        (*this).ensure_deterministic_nan = ensure_deterministic_nan;
        (*this).tick_counter = tick_counter;
        (*this).broker = broker;
        (*this).max_unoptimized_frame_height = max_unoptimized_frame_height;
        (*this).max_pushed_argument_count = max_pushed_argument_count;
        (*this).turboshaft_use_map = OptionalUseMap::new();
        (*this).trapping_loads_to_remove = OptionalBitVector::new();
        (*this).additional_trapping_instructions = OptionalBitVector::new();
        (*this).node_count = node_count;
        (*this).phi_states = ZoneVector::new(zone);
        (*this).params_to_decompress = ZoneVector::new(zone);
        (*this).param_instructions_start = -1;
        OptionalUseMap::emplace_graph(&raw mut (*this).turboshaft_use_map, (*this).schedule, &raw mut zone);
        OptionalBitVector::emplace_with_2_args::<i32, *mut *mut Zone, i32, *mut Zone>(
            &raw mut (*this).trapping_loads_to_remove,
            &mut (node_count as i32),
            &raw mut zone,
        );
        OptionalBitVector::emplace_with_2_args::<i32, *mut *mut Zone, i32, *mut Zone>(
            &raw mut (*this).additional_trapping_instructions,
            &mut (node_count as i32),
            &raw mut zone,
        );
        rt::dcheck!(*max_unoptimized_frame_height == 0); // Caller-initialized.
        Instructions::reserve(&raw mut (*this).instructions, node_count);
        InstructionOperandVector::reserve(&raw mut (*this).continuation_inputs, 5);
        InstructionOperandVector::reserve(&raw mut (*this).continuation_outputs, 2);
        if !matches!((*this).trace_turbo, EnableTraceTurboJson::DisableTraceTurboJson) {
            ZoneVector::<pair<i32, i32>>::assign_i32(
                &raw mut (*this).instr_origins,
                node_count,
                &pair::<i32, i32>::with_u1(-1, 0),
            );
        }
    }

    /// Visit code for the entire graph with the included schedule.
    pub unsafe fn select_instructions(this: *mut Self) -> optional<BailoutReason> {
        // Mark the inputs of all phis in loop headers as used.
        rt::local!(blocks = ZoneVector::<*mut Block>::construct_copy(Self::rpo_order(this, Self::schedule(this))));
        for at_1 in rt::each(ZoneVector::begin_mut(blocks), ZoneVector::end_mut(blocks)) {
            let block = *at_1 as *const Block;
            if !Self::is_loop_header(this, block) {
                continue;
            }
            // DCHECK_LE(2u, predecessor_count(block));
            let range = Self::nodes(this, block);
            let mut begin = iterator_range::begin_2(&raw const range);
            let end = iterator_range::end_2(&raw const range);
            while begin.ne(end) {
                'next: {
                    let node = begin.deref();
                    let phi =
                        (*this).base.try_cast::<PhiOp, { OperationT::<PhiOp>::OPCODE as u8 }>(V::from_op_index(node));
                    if phi.is_null() {
                        break 'next;
                    }
                    // Mark all inputs as used.
                    let range_2 = OperationT::inputs(phi as *const OperationT<PhiOp>);
                    for input in rt::values(range_2.begin(), range_2.end()) {
                        Self::mark_as_used(this, input);
                    }
                }
                OpIndexIterator::inc(&raw mut begin);
            }
        }
        // Visit each basic block in post order.
        let range = reversed::<_, *mut *mut Block, _>(blocks);
        let mut begin = range.begin();
        let end_2 = range.end();
        while ne_2(begin, end_2) {
            let block = *begin.deref() as *const Block;
            Self::visit_block(this, block);
            if Self::instruction_selection_failed(this) {
                return optional::from_value(BailoutReason::TurbofanCodeGenerationFailed);
            }
            reverse_iterator::<*mut *mut Block>::inc_2(&raw mut begin);
        }
        // Schedule the selected instructions.
        if Self::use_instruction_scheduling(this) {
            (*this).scheduler =
                Zone::make_instruction_scheduler(Self::zone(this), Self::zone(this), Self::sequence(this));
        }
        for at_5 in rt::each(ZoneVector::begin_mut(blocks), ZoneVector::end_mut(blocks)) {
            let block = *at_5 as *const Block;
            let instruction_block =
                InstructionSequence::instruction_block_at_mut(Self::sequence(this), Self::rpo_number(this, block));
            let mut i: usize = 0;
            while i < ZoneVector::size(InstructionBlock::phis(instruction_block)) {
                Self::update_renames_in_phi(this, InstructionBlock::phi_at(instruction_block, i));
                i += 1;
            }
            let end = InstructionBlock::code_end(instruction_block) as usize;
            let mut start = InstructionBlock::code_start(instruction_block) as usize;
            rt::dcheck!(end <= start);
            Self::start_block(this, Self::rpo_number(this, block));
            if end != start {
                while {
                    let v = start;
                    start = v.wrapping_sub(1);
                    v
                } > end.wrapping_add(1)
                {
                    Self::update_renames(this, *Instructions::index_mut(&raw mut (*this).instructions, start));
                    Self::add_instruction(this, *Instructions::index_mut(&raw mut (*this).instructions, start));
                }
                Self::update_renames(this, *Instructions::index_mut(&raw mut (*this).instructions, end));
            }
            let terminator = *Instructions::index_mut(&raw mut (*this).instructions, end);
            Self::end_block(this, Self::rpo_number(this, block), terminator);
        }
        optional::<BailoutReason>::from_nullopt_t_bailout_reason(NULLOPT)
    }

    pub unsafe fn start_block(this: *mut Self, rpo: RpoNumber) {
        if Self::use_instruction_scheduling(this) {
            rt::dcheck!(!(*this).scheduler.is_null());
            InstructionScheduler::start_block((*this).scheduler, rpo);
        } else {
            InstructionSequence::start_block(Self::sequence(this), rpo);
        }
    }

    pub unsafe fn end_block(this: *mut Self, rpo: RpoNumber, terminator: *mut Instruction) {
        if Self::use_instruction_scheduling(this) {
            rt::dcheck!(!(*this).scheduler.is_null());
            InstructionScheduler::end_block((*this).scheduler, rpo, terminator);
        } else {
            InstructionSequence::end_block_with_terminator(Self::sequence(this), rpo, terminator);
        }
    }

    pub unsafe fn add_instruction(this: *mut Self, instr: *mut Instruction) {
        if Self::use_instruction_scheduling(this) {
            rt::dcheck!(!(*this).scheduler.is_null());
            InstructionScheduler::add_instruction((*this).scheduler, instr);
        } else {
            InstructionSequence::add_instruction(Self::sequence(this), instr);
        }
    }

    // ===========================================================================
    // ============= Architecture-independent code emission methods. =============
    // ===========================================================================

    pub unsafe fn emit_u32(
        this: *mut Self,
        opcode: u32,
        mut output: InstructionOperand,
        temp_count: usize,
        temps: *mut InstructionOperand,
    ) -> *mut Instruction {
        let output_count = if output.is_invalid() { 0i32 } else { 1i32 } as usize;
        Self::emit_u32_usize(this, opcode, output_count, &raw mut output, 0, ptr::null_mut(), temp_count, temps)
    }

    pub unsafe fn emit_u32_instruction_operand(
        this: *mut Self,
        opcode: u32,
        mut output: InstructionOperand,
        mut a: InstructionOperand,
        temp_count: usize,
        temps: *mut InstructionOperand,
    ) -> *mut Instruction {
        let output_count = if output.is_invalid() { 0i32 } else { 1i32 } as usize;
        Self::emit_u32_usize(this, opcode, output_count, &raw mut output, 1, &raw mut a, temp_count, temps)
    }

    pub unsafe fn emit_u32_2_instruction_operands(
        this: *mut Self,
        opcode: u32,
        mut output: InstructionOperand,
        a: InstructionOperand,
        b: InstructionOperand,
        temp_count: usize,
        temps: *mut InstructionOperand,
    ) -> *mut Instruction {
        let output_count = if output.is_invalid() { 0i32 } else { 1i32 } as usize;
        let mut inputs: [InstructionOperand; 2] = [a, b];
        let input_count: usize = arraysize!(inputs);
        Self::emit_u32_usize(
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

    pub unsafe fn emit_u32_3_instruction_operands(
        this: *mut Self,
        opcode: u32,
        mut output: InstructionOperand,
        a: InstructionOperand,
        b: InstructionOperand,
        c: InstructionOperand,
        temp_count: usize,
        temps: *mut InstructionOperand,
    ) -> *mut Instruction {
        let output_count = if output.is_invalid() { 0i32 } else { 1i32 } as usize;
        let mut inputs: [InstructionOperand; 3] = [a, b, c];
        let input_count: usize = arraysize!(inputs);
        Self::emit_u32_usize(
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

    pub unsafe fn emit_u32_4_instruction_operands(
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
        let output_count = if output.is_invalid() { 0i32 } else { 1i32 } as usize;
        let mut inputs: [InstructionOperand; 4] = [a, b, c, d];
        let input_count: usize = arraysize!(inputs);
        Self::emit_u32_usize(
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

    pub unsafe fn emit_u32_5_instruction_operands(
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
        let output_count = if output.is_invalid() { 0i32 } else { 1i32 } as usize;
        let mut inputs: [InstructionOperand; 5] = [a, b, c, d, e];
        let input_count: usize = arraysize!(inputs);
        Self::emit_u32_usize(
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

    pub unsafe fn emit_u32_6_instruction_operands(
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
        let output_count = if output.is_invalid() { 0i32 } else { 1i32 } as usize;
        let mut inputs: [InstructionOperand; 6] = [a, b, c, d, e, f];
        let input_count: usize = arraysize!(inputs);
        Self::emit_u32_usize(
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

    pub unsafe fn emit_u32_7_instruction_operands(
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
        let output_count = if output.is_invalid() { 0i32 } else { 1i32 } as usize;
        let mut inputs: [InstructionOperand; 8] = [a, b, c, d, e, f, g, h];
        let input_count: usize = arraysize!(inputs);
        Self::emit_u32_usize(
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

    pub unsafe fn emit_u32_usize(
        this: *mut Self,
        opcode: u32,
        output_count: usize,
        outputs: *mut InstructionOperand,
        input_count: usize,
        inputs: *mut InstructionOperand,
        temp_count: usize,
        temps: *mut InstructionOperand,
    ) -> *mut Instruction {
        if output_count >= Instruction::MAX_OUTPUT_COUNT
            || input_count >= Instruction::MAX_INPUT_COUNT
            || temp_count >= Instruction::MAX_TEMP_COUNT
        {
            Self::set_instruction_selection_failed(this);
            return ptr::null_mut();
        }
        let instr = Instruction::make_with_output_count(
            Self::instruction_zone(this),
            opcode,
            output_count,
            outputs,
            input_count,
            inputs,
            temp_count,
            temps,
        );
        Self::emit(this, instr)
    }

    pub unsafe fn emit(this: *mut Self, instr: *mut Instruction) -> *mut Instruction {
        Instructions::push_back_copy(&raw mut (*this).instructions, &raw const instr);
        instr
    }

    /// Checks that node is in the current schedule block.
    pub unsafe fn in_current_block(this: *const Self, node: OpIndex) -> bool {
        Self::block(this, Self::schedule(this), node) as *const Block == (*this).current_block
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
    pub unsafe fn can_cover(this: *const Self, user: OpIndex, node: OpIndex) -> bool {
        rt::dcheck!(user.valid());
        rt::dcheck!(node.valid());
        // 1. Both {user} and {node} must be in the same basic block.
        if !Self::in_current_block(this, node) {
            return false;
        }
        // 2. {node} must have a single static use edge in the graph and must not
        // already be marked as used by a previously selected instruction (e.g. via
        // address reassociation peeking through an intermediate operation). Check
        // this even for pure nodes, since covering a pure node can in turn cover an
        // effectful input such as a load.
        let op = (*this).base.get(V::from_op_index(node));
        if !(*op).saturated_use_count.is(1) || Self::is_really_used(this, node) {
            return false;
        }
        // 3. If {node} produces effects, its effect level must match {user}'s.
        if EffectDimensions::bits(&Operation::effects(op).produces) != 0
            && Self::get_effect_level(this, node) != (*this).current_effect_level
        {
            return false;
        }
        // 4. {user} must hold that single use edge, either directly or through an
        // implicitly folded intermediate operation (e.g. TruncateWord64ToWord32,
        // bitwise and) that {user} can also cover.
        let user_op = (*this).base.get(V::from_op_index(user));
        if contains_op_index(Operation::inputs(user_op), &raw const node) {
            return true;
        }
        let range = Operation::inputs(user_op);
        for input in rt::values(range.begin(), range.end()) {
            if contains_op_index(Operation::inputs((*this).base.get(V::from_op_index(input))), &raw const node) {
                return Self::can_cover(this, user, input);
            }
        }
        false
    }

    pub unsafe fn can_cover_trapping_load(this: *const Self, user: OpIndex, node: OpIndex) -> bool {
        rt::dcheck!(Self::can_cover(this, user, node));
        let graph = Self::turboshaft_graph(this) as *const Graph;
        let mut next = Graph::next_index(graph, node);
        while next.valid() {
            if next.eq(user) {
                break;
            }
            let op = Graph::get(graph, next);
            let effects = Operation::effects(op);
            if effects.produces.control_flow() || effects.required_when_unused_bit() {
                return false;
            }
            next = Graph::next_index(graph, next);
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
    pub unsafe fn is_only_user_of_node_in_same_block(this: *const Self, user: OpIndex, node: OpIndex) -> bool {
        let bb_user = Self::block(this, Self::schedule(this), user);
        let bb_node = Self::block(this, Self::schedule(this), node);
        if bb_user != bb_node {
            return false;
        }
        let node_op = Graph::get_mut(Self::turboshaft_graph(this), node) as *const Operation;
        if (*node_op).saturated_use_count.is(1) {
            return true;
        }
        let range = Self::turboshaft_uses(this, node);
        for use_ in rt::values(range.begin(), range.end()) {
            if use_.eq(user) {
                continue;
            }
            if Self::block(this, Self::schedule(this), use_) == bb_user {
                return false;
            }
        }
        true
    }

    pub unsafe fn find_projection(this: *mut Self, node: OpIndex, projection_index: usize) -> OptionalOpIndex {
        let graph = Self::turboshaft_graph(this) as *const Graph;
        // Projections are always emitted right after the operation.
        let mut next = Graph::next_index(graph, node);
        'outer: while next.valid() {
            'next: {
                let projection = Operation::try_cast::<ProjectionOp, { OperationT::<ProjectionOp>::OPCODE as u8 }>(
                    Graph::get(graph, next),
                );
                if projection.is_null() {
                    break 'outer;
                }
                if (*projection).base.base.base.saturated_use_count.is(0) {
                    // DCHECK(turboshaft_uses(next).empty());
                    break 'next;
                }
                if (*projection).index as usize == projection_index {
                    return OptionalOpIndex::from_op_index(next);
                }
            }
            next = Graph::next_index(graph, next);
        }
        OptionalOpIndex::from_op_index(OpIndex::invalid())
    }

    pub unsafe fn update_renames(this: *mut Self, instruction: *mut Instruction) {
        let mut i: usize = 0;
        while i < Instruction::input_count(instruction) {
            Self::try_rename(this, Instruction::input_at_mut(instruction, i));
            i += 1;
        }
    }

    pub unsafe fn update_renames_in_phi(this: *mut Self, phi: *mut PhiInstruction) {
        let mut i: usize = 0;
        while i < IntVector::size(PhiInstruction::operands(phi)) {
            let vreg = *IntVector::index(PhiInstruction::operands(phi), i);
            let renamed = Self::get_rename(this, vreg);
            if vreg != renamed {
                PhiInstruction::rename_input(phi, i, renamed);
            }
            i += 1;
        }
    }

    pub unsafe fn get_rename(this: *mut Self, virtual_register: i32) -> i32 {
        let mut rename = virtual_register;
        loop {
            if rename as usize >= IntVector::size(&raw const (*this).virtual_register_rename) {
                break;
            }
            let next = *IntVector::index_mut(&raw mut (*this).virtual_register_rename, rename as usize);
            if next == InstructionOperand::INVALID_VIRTUAL_REGISTER {
                break;
            }
            rename = next;
        }
        rename
    }

    pub unsafe fn try_rename(this: *mut Self, op: *mut InstructionOperand) {
        if !(*op).is_unallocated() {
            return;
        }
        let unalloc = UnallocatedOperand::cast_mut(op);
        let vreg = (*unalloc).virtual_register();
        let rename = Self::get_rename(this, vreg);
        if rename != vreg {
            *unalloc = UnallocatedOperand::with_other(*unalloc, rename);
        }
    }

    pub unsafe fn set_rename(this: *mut Self, node: OpIndex, rename: OpIndex) {
        let vreg = Self::get_virtual_register(this, node);
        if vreg as usize >= IntVector::size(&raw const (*this).virtual_register_rename) {
            let invalid = InstructionOperand::INVALID_VIRTUAL_REGISTER;
            IntVector::resize_with_value(
                &raw mut (*this).virtual_register_rename,
                vreg.wrapping_add(1) as usize,
                &raw const invalid,
            );
        }
        *IntVector::index_mut(&raw mut (*this).virtual_register_rename, vreg as usize) =
            Self::get_virtual_register(this, rename);
    }

    pub unsafe fn get_virtual_register(this: *mut Self, node: OpIndex) -> i32 {
        rt::dcheck!(node.valid());
        let id = node.id() as usize;
        // DCHECK_LT(id, virtual_registers.size());
        let mut virtual_register = *IntVector::index_mut(&raw mut (*this).virtual_registers, id);
        if virtual_register == InstructionOperand::INVALID_VIRTUAL_REGISTER {
            virtual_register = InstructionSequence::next_virtual_register(Self::sequence(this));
            *IntVector::index_mut(&raw mut (*this).virtual_registers, id) = virtual_register;
        }
        virtual_register
    }

    pub unsafe fn get_virtual_registers_for_testing(ret: *mut MapI32U32, this: *const Self) {
        MapI32U32::construct(ret);
        let _virtual_registers = rt::guard(ret);
        let mut n: usize = 0;
        while n < IntVector::size(&raw const (*this).virtual_registers) {
            if *IntVector::index(&raw const (*this).virtual_registers, n)
                != InstructionOperand::INVALID_VIRTUAL_REGISTER
            {
                let id = n as u32;
                MapI32U32::insert_pair_pair_move::<TreeNodeI32U32, ()>(
                    ret,
                    &mut make_pair_2(id, *IntVector::index(&raw const (*this).virtual_registers, n)),
                );
            }
            n += 1;
        }
        core::mem::forget(_virtual_registers);
    }

    /// Checks if {node} was already defined, and therefore code was already
    /// generated for it.
    // DCHECK(node.valid());
    pub unsafe fn is_defined(this: *const Self, node: OpIndex) -> bool {
        BitVector::contains(&raw const (*this).defined, node.id() as i32)
    }

    /// Inform the instruction selection that {node} was just defined.
    pub unsafe fn mark_as_defined(this: *mut Self, node: OpIndex) {
        rt::dcheck!(node.valid());
        BitVector::add(&raw mut (*this).defined, node.id() as i32);
    }

    /// Checks if {node} has any uses, and therefore code has to be generated for
    /// it. Always returns {true} if the node has effect IsRequiredWhenUnused.
    pub unsafe fn is_used(this: *const Self, node: OpIndex) -> bool {
        rt::dcheck!(node.valid());
        if !should_skip_optimization_step() && should_skip_operation((*this).base.get(V::from_op_index(node))) {
            return false;
        }
        if Operation::is_required_when_unused((*this).base.get(V::from_op_index(node))) {
            return true;
        }
        BitVector::contains(&raw const (*this).used, node.id() as i32)
    }

    /// Checks if {node} has any uses, and therefore code has to be generated for
    /// it. Ignores the IsRequiredWhenUnused effect.
    pub unsafe fn is_really_used(this: *const Self, node: OpIndex) -> bool {
        rt::dcheck!(node.valid());
        if !should_skip_optimization_step() && should_skip_operation((*this).base.get(V::from_op_index(node))) {
            return false;
        }
        BitVector::contains(&raw const (*this).used, node.id() as i32)
    }

    /// Inform the instruction selection that {node} has at least one use and we
    /// will need to generate code for it.
    pub unsafe fn mark_as_used(this: *mut Self, node: OpIndex) {
        rt::dcheck!(node.valid());
        BitVector::add(&raw mut (*this).used, node.id() as i32);
    }

    /// Gets the effect level of {node}.
    pub unsafe fn get_effect_level(this: *const Self, node: OpIndex) -> i32 {
        rt::dcheck!(node.valid());
        let id = node.id() as usize;
        // DCHECK_LT(id, effect_level.size());
        *IntVector::index(&raw const (*this).effect_level, id)
    }

    /// Gets the effect level of {node}, appropriately adjusted based on
    /// continuation flags if the node is a branch.
    pub unsafe fn get_effect_level_with_cont(this: *const Self, node: OpIndex, cont: *mut FlagsContinuation) -> i32 {
        if FlagsContinuation::is_branch(cont) {
            Self::get_effect_level(
                this,
                Self::block_terminator(this, Self::predecessor_at(this, FlagsContinuation::true_block(cont), 0)),
            )
        } else {
            Self::get_effect_level(this, node)
        }
    }

    /// Sets the effect level of {node}.
    pub unsafe fn set_effect_level(this: *mut Self, node: OpIndex, effect_level: i32) {
        rt::dcheck!(node.valid());
        let id = node.id() as usize;
        // DCHECK_LT(id, effect_level.size());
        *IntVector::index_mut(&raw mut (*this).effect_level, id) = effect_level;
    }

    /// Check if we can generate loads and stores of ExternalConstants relative
    /// to the roots register.
    pub unsafe fn can_address_relative_to_roots_register(
        this: *const Self,
        reference: *const ExternalReference,
    ) -> bool {
        // There are two things to consider here:
        // 1. enable_roots_relative_addressing_: Can we address everything on the heap
        //    through the root register, i.e. are root-relative addresses to arbitrary
        //    addresses guaranteed not to change between code generation and
        //    execution?
        if !matches!(
            (*this).enable_roots_relative_addressing,
            EnableRootsRelativeAddressing::DisableRootsRelativeAddressing
        ) {
            return true;
        }
        // 2. IsAddressableThroughRootRegister: Is the target address guaranteed to
        //    have a fixed root-relative offset? If so, we can ignore 1.
        let this_root_relative_offset_is_constant =
            MacroAssemblerBase::is_addressable_through_root_register(Self::isolate(this), reference);
        this_root_relative_offset_is_constant
    }

    /// Inform the register allocation of the representation of the unallocated
    /// operand {op}.
    pub unsafe fn mark_as_representation_machine_representation(
        this: *mut Self,
        rep: MachineRepresentation,
        op: *const InstructionOperand,
    ) {
        let unalloc = UnallocatedOperand::cast_instruction_operand(op);
        InstructionSequence::mark_as_representation(Self::sequence(this), rep, unalloc.virtual_register());
    }

    /// Inform the register allocation of the representation of the value produced
    /// by {node}.
    pub unsafe fn mark_as_representation_machine_representation_op_index(
        this: *mut Self,
        rep: MachineRepresentation,
        node: OpIndex,
    ) {
        InstructionSequence::mark_as_representation(Self::sequence(this), rep, Self::get_virtual_register(this, node));
    }
}

pub unsafe fn operand_for_deopt(
    isolate: *mut Isolate,
    g: *mut OperandGenerator,
    input: OpIndex,
    kind: FrameStateInputKind,
    rep: MachineRepresentation,
) -> InstructionOperand {
    if matches!(rep, MachineRepresentation::None) {
        return OperandGenerator::temp_immediate(g, FrameStateDescriptor::IMPOSSIBLE_VALUE);
    }
    let op = Graph::get_mut((*g).turboshaft_graph(), input) as *const Operation;
    let constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(op);
    if !constant.is_null() {
        match (*constant).kind {
            ConstantOpKind::Word32
            | ConstantOpKind::Word64
            | ConstantOpKind::Smi
            | ConstantOpKind::Float32
            | ConstantOpKind::Float64 => return OperandGenerator::use_immediate_op_index(g, input),
            ConstantOpKind::Number => {
                if matches!(rep, MachineRepresentation::Word32) {
                    let d = Float64::get_scalar(&ConstantOp::number(constant));
                    let smi = Smi::from_int(rt::f64_to_i32(d));
                    let _cmp = cmp_eq_impl_f64(smi.value(), d);
                    rt::check!(_cmp, v8_fatal, c"smi.value() == d");
                    return OperandGenerator::use_immediate(g, smi.base.ptr() as i32);
                }
                return OperandGenerator::use_immediate_op_index(g, input);
            }
            ConstantOpKind::HeapObject | ConstantOpKind::CompressedHeapObject | ConstantOpKind::TrustedHeapObject => {
                if !can_be_tagged_or_compressed_pointer(rep) {
                    // If we have inconsistent static and dynamic types, e.g. if we
                    // smi-check a string, we can get here with a heap object that
                    // says it is a smi. In that case, we return an invalid instruction
                    // operand, which will be interpreted as an optimized-out value.

                    // TODO(jarin) Ideally, we should turn the current instruction
                    // into an abort (we should never execute it).
                    return InstructionOperand::new();
                }
                let object = ConstantOp::handle(constant);
                let mut root_index = RootIndex::UndefinedValue;
                if RootsTable::is_root_handle(Isolate::roots_table(isolate), object, &raw mut root_index)
                    && matches!(root_index, RootIndex::OptimizedOut)
                {
                    // For an optimized-out object we return an invalid instruction
                    // operand, so that we take the fast path for optimized-out values.
                    return InstructionOperand::new();
                }
                return OperandGenerator::use_immediate_op_index(g, input);
            }
            _ => {
                unimplemented!();
            }
        }
    } else {
        let bitcast = Operation::try_cast_op_mask_t::<
            TaggedBitcastOp,
            { OP_MASK_T_MASK_1095216660735 },
            { OpMaskT::<TaggedBitcastOp, 0xff000000ff, 79>::VALUE },
        >(op);
        if !bitcast.is_null() {
            let bitcast_input = (*g).base.get(V::from_op_index(TaggedBitcastOp::input(bitcast)));
            let cst =
                Operation::try_cast_op_mask_t::<ConstantOp, { OP_MASK_T_MASK_1095216660735 }, { OP_MASK_T_VALUE_82 }>(
                    bitcast_input,
                );
            if !cst.is_null() {
                rt::dcheck!(!is64());
                return OperandGenerator::use_immediate(g, ConstantOp::word32(cst) as i32);
            } else if is64()
                && Operation::is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OP_MASK_T_VALUE_4294967378 }>(
                    bitcast_input,
                )
            {
                if matches!(rep, MachineRepresentation::Word32) {
                    return OperandGenerator::use_immediate(
                        g,
                        ConstantOp::word32(Operation::cast::<ConstantOp>(bitcast_input)) as i32,
                    );
                } else {
                    return OperandGenerator::use_immediate64(
                        g,
                        ConstantOp::word64(Operation::cast::<ConstantOp>(bitcast_input)) as isize,
                    );
                }
            }
        }
    }
    match kind {
        FrameStateInputKind::StackSlot => OperandGenerator::use_unique_slot(g, input),
        FrameStateInputKind::Any => {
            // Currently deopts "wrap" other operations, so the deopt's inputs
            // are potentially needed until the end of the deoptimising code.
            OperandGenerator::use_any_at_end(g, input)
        }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ObjectType {
    RegularObject,
    StringConcat,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftStateObjectDeduplicator {
    pub next_id: u32,
    pub objects_ids_mapping: ZoneAbslFlatHashMapU32U32,
    pub string_ids_mapping: ZoneAbslFlatHashMapU32U32,
}

impl TurboshaftStateObjectDeduplicator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneAbslFlatHashMapU32U32::destroy_2(&raw mut (*this).string_ids_mapping);
        ZoneAbslFlatHashMapU32U32::destroy_2(&raw mut (*this).objects_ids_mapping);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).next_id = 0;
        ZoneAbslFlatHashMapU32U32::construct_2(&raw mut (*this).objects_ids_mapping, zone, 0);
        ZoneAbslFlatHashMapU32U32::construct_2(&raw mut (*this).string_ids_mapping, zone, 0);
    }

    pub const NOT_DUPLICATED: usize = usize::MAX;

    #[inline]
    pub unsafe fn get_object_id(this: *mut Self, old_id: u32, type_: ObjectType) -> usize {
        let ids_map = Self::get_map_for_type(this, type_);
        let it = RawHashSetU32U32FlatHashMapPolicy::find_mut::<
            _,
            map_slot_type<u32, u32>,
            FlatHashMapPolicyBase,
            FlatHashMapPolicyBase,
        >(&raw mut (*ids_map).base.base.base, &raw const old_id);
        if raw_hash_set::eq(
            &raw const it,
            &RawHashSetU32U32FlatHashMapPolicy::end_mut::<map_slot_type<u32, u32>>(&raw mut (*ids_map).base.base.base),
        ) {
            return Self::NOT_DUPLICATED;
        }
        (*RawHashSetIteratorU32FlatHashMapPolicyU32::arrow(&raw const it)).second as usize
    }

    #[inline]
    pub unsafe fn insert_object(this: *mut Self, old_id: u32, type_: ObjectType) -> usize {
        let ids_map = Self::get_map_for_type(this, type_);
        let new_id = (*this).next_id;
        (*this).next_id = new_id.wrapping_add(1);
        RawHashSetU32U32FlatHashMapPolicy::insert_move::<FlatHashMapPolicyBase>(
            &raw mut (*ids_map).base.base.base,
            &mut pair::with_u1(old_id, new_id),
        );
        new_id as usize
    }

    #[inline]
    pub unsafe fn insert_dummy_for_arguments_elements(this: *mut Self) {
        (*this).next_id = (*this).next_id.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn get_map_for_type(this: *mut Self, type_: ObjectType) -> *mut ZoneAbslFlatHashMapU32U32 {
        match type_ {
            ObjectType::RegularObject => &raw mut (*this).objects_ids_mapping,
            ObjectType::StringConcat => &raw mut (*this).string_ids_mapping,
        }
    }
}

impl rt::Destroy for TurboshaftStateObjectDeduplicator {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurboshaftStateObjectDeduplicator) { TurboshaftStateObjectDeduplicator::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachedStateValues {
    pub inputs: InstructionOperandVector,
    pub values: StateValueListSlice,
}

pub unsafe fn add_operand_to_state_value_descriptor(
    selector: *mut InstructionSelector,
    values: *mut StateValueList,
    inputs: *mut InstructionOperandVector,
    g: *mut OperandGenerator,
    deduplicator: *mut TurboshaftStateObjectDeduplicator,
    it: *mut FrameStateDataIterator,
    kind: FrameStateInputKind,
    zone: *mut Zone,
) -> usize {
    match FrameStateDataIterator::current_instr(it) {
        FrameStateDataInstr::UnusedRegister => {
            FrameStateDataIterator::consume_unused_register(it);
            StateValueList::push_optimized_out(values, 1);
            0
        }
        FrameStateDataInstr::Input => {
            let mut type_ = MachineType::new();
            let mut input = OpIndex::new();
            FrameStateDataIterator::consume_input(it, &raw mut type_, &raw mut input);
            let op = (*selector).base.get(V::from_op_index(input));
            if representations::eq((*Operation::outputs_rep(op).index(0)).base, RegisterRepresentation::word64().base)
                && matches!(type_.representation(), MachineRepresentation::Word32)
            {
                // 64 to 32-bit conversion is implicit in turboshaft.
                // TODO(nicohartmann@): Fix this once we have explicit truncations.
                unimplemented!();
            }
            let instr_op =
                operand_for_deopt(InstructionSelector::isolate(selector), g, input, kind, type_.representation());
            if matches!(instr_op.kind(), InstructionOperandKind::INVALID) {
                // Invalid operand means the value is impossible or optimized-out.
                StateValueList::push_optimized_out(values, 1);
                0
            } else {
                InstructionOperandVector::push_back_copy(inputs, &raw const instr_op);
                StateValueList::push_plain(values, type_);
                1
            }
        }
        FrameStateDataInstr::DematerializedObject => {
            let mut obj_id: u32 = 0;
            let mut field_count: u32 = 0;
            FrameStateDataIterator::consume_dematerialized_object(it, &raw mut obj_id, &raw mut field_count);
            let mut id =
                TurboshaftStateObjectDeduplicator::get_object_id(deduplicator, obj_id, ObjectType::RegularObject);
            if id == TurboshaftStateObjectDeduplicator::NOT_DUPLICATED {
                id = TurboshaftStateObjectDeduplicator::insert_object(deduplicator, obj_id, ObjectType::RegularObject);
                let mut entries: usize = 0;
                let nested = StateValueList::push_recursive_field(values, zone, id);
                let mut i: u32 = 0;
                while i < field_count {
                    entries = entries.wrapping_add(add_operand_to_state_value_descriptor(
                        selector,
                        nested,
                        inputs,
                        g,
                        deduplicator,
                        it,
                        kind,
                        zone,
                    ));
                    i += 1;
                }
                entries
            } else {
                // Deoptimizer counts duplicate objects for the running id, so we have
                // to push the input again.
                TurboshaftStateObjectDeduplicator::insert_object(deduplicator, obj_id, ObjectType::RegularObject);
                StateValueList::push_duplicate(values, id);
                0
            }
        }
        FrameStateDataInstr::DematerializedObjectReference => {
            let mut obj_id: u32 = 0;
            FrameStateDataIterator::consume_dematerialized_object_reference(it, &raw mut obj_id);
            let mut id =
                TurboshaftStateObjectDeduplicator::get_object_id(deduplicator, obj_id, ObjectType::RegularObject);
            rt::dcheck!(id != TurboshaftStateObjectDeduplicator::NOT_DUPLICATED);
            // Deoptimizer counts duplicate objects for the running id, so we have
            // to push the input again.
            TurboshaftStateObjectDeduplicator::insert_object(deduplicator, obj_id, ObjectType::RegularObject);
            StateValueList::push_duplicate(values, id);
            0
        }
        FrameStateDataInstr::DematerializedStringConcat => {
            // DCHECK(v8_flags.turboshaft_string_concat_escape_analysis);
            let mut obj_id: u32 = 0;
            FrameStateDataIterator::consume_dematerialized_string_concat(it, &raw mut obj_id);
            let mut id =
                TurboshaftStateObjectDeduplicator::get_object_id(deduplicator, obj_id, ObjectType::StringConcat);
            if id == TurboshaftStateObjectDeduplicator::NOT_DUPLICATED {
                id = TurboshaftStateObjectDeduplicator::insert_object(deduplicator, obj_id, ObjectType::StringConcat);
                let nested = StateValueList::push_string_concat(values, zone, id);
                let mut entries: usize = 0;
                for _ in 0..INPUT_COUNT as u32 {
                    entries = entries.wrapping_add(add_operand_to_state_value_descriptor(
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
                entries
            } else {
                // Deoptimizer counts duplicate objects for the running id, so we have
                // to push the input again.
                TurboshaftStateObjectDeduplicator::insert_object(deduplicator, obj_id, ObjectType::StringConcat);
                StateValueList::push_duplicate(values, id);
                0
            }
        }
        FrameStateDataInstr::DematerializedStringConcatReference => {
            // DCHECK(v8_flags.turboshaft_string_concat_escape_analysis);
            let mut obj_id: u32 = 0;
            FrameStateDataIterator::consume_dematerialized_string_concat_reference(it, &raw mut obj_id);
            let mut id =
                TurboshaftStateObjectDeduplicator::get_object_id(deduplicator, obj_id, ObjectType::StringConcat);
            rt::dcheck!(id != TurboshaftStateObjectDeduplicator::NOT_DUPLICATED);
            // Deoptimizer counts duplicate objects for the running id, so we have
            // to push the input again.
            TurboshaftStateObjectDeduplicator::insert_object(deduplicator, obj_id, ObjectType::StringConcat);
            StateValueList::push_duplicate(values, id);
            0
        }
        FrameStateDataInstr::ArgumentsElements => {
            let mut type_ = CreateArgumentsType::MappedArguments;
            FrameStateDataIterator::consume_arguments_elements(it, &raw mut type_);
            StateValueList::push_arguments_elements(values, type_);
            // The elements backing store of an arguments object participates in the
            // duplicate object counting, but can itself never appear duplicated.
            TurboshaftStateObjectDeduplicator::insert_dummy_for_arguments_elements(deduplicator);
            0
        }
        FrameStateDataInstr::ArgumentsLength => {
            FrameStateDataIterator::consume_arguments_length(it);
            StateValueList::push_arguments_length(values);
            0
        }
        FrameStateDataInstr::RestLength => {
            FrameStateDataIterator::consume_rest_length(it);
            StateValueList::push_rest_length(values);
            0
        }
    }
}

pub const INPUT_COUNT: i32 = 1 + 1;

impl InstructionSelector {
    /// Returns the number of instruction operands added to inputs.
    pub unsafe fn add_inputs_to_frame_state_descriptor(
        this: *mut Self,
        descriptor: *mut FrameStateDescriptor,
        state_node: OpIndex,
        g: *mut OperandGenerator,
        deduplicator: *mut TurboshaftStateObjectDeduplicator,
        inputs: *mut InstructionOperandVector,
        kind: FrameStateInputKind,
        zone: *mut Zone,
    ) -> usize {
        let state = Operation::cast_mut::<FrameStateOp>(Graph::get_mut(Self::schedule(this), state_node));
        let mut it = FrameStateData::iterator((*state).data, FrameStateOp::state_values(state));
        let mut entries: usize = 0;
        // initial_size is only used for debug.
        if !FrameStateDescriptor::outer_state(descriptor).is_null() {
            entries = entries.wrapping_add(Self::add_inputs_to_frame_state_descriptor(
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
        // DCHECK_EQ(descriptor->parameters_count(), info.parameter_count());
        // DCHECK_EQ(descriptor->locals_count(), info.local_count());
        // DCHECK_EQ(descriptor->stack_count(), info.stack_count());
        let values_descriptor = FrameStateDescriptor::get_state_value_descriptors(descriptor);
        rt::dcheck!(StateValueList::size(values_descriptor) == 0);
        StateValueList::reserve_size(values_descriptor, FrameStateDescriptor::get_size(descriptor));
        // Function
        if FrameStateDescriptor::has_closure(descriptor) {
            entries = entries.wrapping_add(add_operand_to_state_value_descriptor(
                this,
                values_descriptor,
                inputs,
                g,
                deduplicator,
                &raw mut it,
                FrameStateInputKind::StackSlot,
                zone,
            ));
        } else {
            // Advance the iterator either way.
            let mut unused_type = MachineType::new();
            let mut unused_input = OpIndex::new();
            FrameStateDataIterator::consume_input(&raw mut it, &raw mut unused_type, &raw mut unused_input);
        }
        // Parameters
        let mut i: usize = 0;
        while i < FrameStateDescriptor::parameters_count(descriptor) as usize {
            entries = entries.wrapping_add(add_operand_to_state_value_descriptor(
                this,
                values_descriptor,
                inputs,
                g,
                deduplicator,
                &raw mut it,
                kind,
                zone,
            ));
            i += 1;
        }
        // Context
        if FrameStateDescriptor::has_context(descriptor) {
            entries = entries.wrapping_add(add_operand_to_state_value_descriptor(
                this,
                values_descriptor,
                inputs,
                g,
                deduplicator,
                &raw mut it,
                FrameStateInputKind::StackSlot,
                zone,
            ));
        } else {
            // Advance the iterator either way.
            let mut unused_type = MachineType::new();
            let mut unused_input = OpIndex::new();
            FrameStateDataIterator::consume_input(&raw mut it, &raw mut unused_type, &raw mut unused_input);
        }
        // Locals
        let mut i: usize = 0;
        while i < FrameStateDescriptor::locals_count(descriptor) {
            entries = entries.wrapping_add(add_operand_to_state_value_descriptor(
                this,
                values_descriptor,
                inputs,
                g,
                deduplicator,
                &raw mut it,
                kind,
                zone,
            ));
            i += 1;
        }
        // Stack
        let mut i: usize = 0;
        while i < FrameStateDescriptor::stack_count(descriptor) {
            entries = entries.wrapping_add(add_operand_to_state_value_descriptor(
                this,
                values_descriptor,
                inputs,
                g,
                deduplicator,
                &raw mut it,
                kind,
                zone,
            ));
            i += 1;
        }
        // DCHECK_EQ(initial_size + entries, inputs->size());
        entries
    }

    /// [0-3] operand instructions with no output, uses labels for true and false
    /// blocks of the continuation.
    pub unsafe fn emit_with_continuation(
        this: *mut Self,
        opcode: u32,
        cont: *mut FlagsContinuation,
    ) -> *mut Instruction {
        Self::emit_with_continuation_usize(this, opcode, 0, ptr::null_mut(), 0, ptr::null_mut(), cont)
    }

    pub unsafe fn emit_with_continuation_instruction_operand(
        this: *mut Self,
        opcode: u32,
        mut a: InstructionOperand,
        cont: *mut FlagsContinuation,
    ) -> *mut Instruction {
        Self::emit_with_continuation_usize(this, opcode, 0, ptr::null_mut(), 1, &raw mut a, cont)
    }

    pub unsafe fn emit_with_continuation_2_instruction_operands(
        this: *mut Self,
        opcode: u32,
        a: InstructionOperand,
        b: InstructionOperand,
        cont: *mut FlagsContinuation,
    ) -> *mut Instruction {
        let mut inputs: [InstructionOperand; 2] = [a, b];
        Self::emit_with_continuation_usize(
            this,
            opcode,
            0,
            ptr::null_mut(),
            arraysize!(inputs),
            &raw mut inputs as *mut InstructionOperand,
            cont,
        )
    }

    pub unsafe fn emit_with_continuation_3_instruction_operands(
        this: *mut Self,
        opcode: u32,
        a: InstructionOperand,
        b: InstructionOperand,
        c: InstructionOperand,
        cont: *mut FlagsContinuation,
    ) -> *mut Instruction {
        let mut inputs: [InstructionOperand; 3] = [a, b, c];
        Self::emit_with_continuation_usize(
            this,
            opcode,
            0,
            ptr::null_mut(),
            arraysize!(inputs),
            &raw mut inputs as *mut InstructionOperand,
            cont,
        )
    }

    pub unsafe fn emit_with_continuation_usize(
        this: *mut Self,
        opcode: u32,
        output_count: usize,
        outputs: *mut InstructionOperand,
        input_count: usize,
        inputs: *mut InstructionOperand,
        cont: *mut FlagsContinuation,
    ) -> *mut Instruction {
        Self::emit_with_continuation_usize_usize(
            this,
            opcode,
            output_count,
            outputs,
            input_count,
            inputs,
            0,
            ptr::null_mut(),
            cont,
        )
    }

    pub unsafe fn emit_with_continuation_usize_usize(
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
        opcode = FlagsContinuation::encode(cont, opcode);
        InstructionOperandVector::resize(&raw mut (*this).continuation_inputs, 0);
        for i in 0..input_count {
            InstructionOperandVector::push_back_copy(&raw mut (*this).continuation_inputs, inputs.add(i));
        }
        InstructionOperandVector::resize(&raw mut (*this).continuation_outputs, 0);
        for i in 0..output_count {
            InstructionOperandVector::push_back_copy(&raw mut (*this).continuation_outputs, outputs.add(i));
        }
        InstructionOperandVector::resize(&raw mut (*this).continuation_temps, 0);
        for i in 0..temp_count {
            InstructionOperandVector::push_back_copy(&raw mut (*this).continuation_temps, temps.add(i));
        }
        if FlagsContinuation::is_branch(cont) || FlagsContinuation::is_conditional_branch(cont) {
            InstructionOperandVector::push_back(
                &raw mut (*this).continuation_inputs,
                &mut OperandGenerator::label(&raw mut g, FlagsContinuation::true_block(cont)),
            );
            InstructionOperandVector::push_back(
                &raw mut (*this).continuation_inputs,
                &mut OperandGenerator::label(&raw mut g, FlagsContinuation::false_block(cont)),
            );
        } else if FlagsContinuation::is_deoptimize(cont) {
            let immediate_args_count: i32 = 0;
            rt::dcheck!(input_count <= <BitField<i32, 25, 7>>::MAX as usize);
            opcode |= <BitField<i32, 23, 2>>::encode::<{ <BitField<i32, 23, 2>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                immediate_args_count,
            ) | <BitField<i32, 25, 7>>::encode::<{ <BitField<i32, 25, 7>>::MAX }, { BIT_FIELD_SHIFT_25 }>(
                input_count as i32,
            );
            Self::append_deoptimize_arguments(
                this,
                &raw mut (*this).continuation_inputs,
                FlagsContinuation::reason(cont),
                FlagsContinuation::node_id(cont),
                FlagsContinuation::feedback(cont),
                FlagsContinuation::frame_state(cont),
                DeoptimizeKind::Eager,
            );
        } else if FlagsContinuation::is_set(cont) {
            InstructionOperandVector::push_back(
                &raw mut (*this).continuation_outputs,
                &mut OperandGenerator::define_as_register(&raw mut g, FlagsContinuation::result(cont)),
            );
        } else if FlagsContinuation::is_select(cont) {
            // The {Select} should put one of two values into the output register,
            // depending on the result of the condition. The two result values are in
            // the last two input slots, the {false_value} in {input_count - 2}, and the
            // true_value in {input_count - 1}. The other inputs are used for the
            // condition.
            Self::add_output_to_select_continuation(
                this,
                &raw mut g,
                (input_count as i32).wrapping_sub(2),
                FlagsContinuation::result(cont),
            );
        } else if FlagsContinuation::is_trap(cont) || FlagsContinuation::is_conditional_trap(cont) {
            let trap_id = FlagsContinuation::trap_id(cont);
            InstructionOperandVector::push_back(
                &raw mut (*this).continuation_inputs,
                &mut OperandGenerator::use_immediate(&raw mut g, trap_id),
            );
            // DCHECK(cont->is_none());
        }
        let emit_inputs_size = InstructionOperandVector::size(&raw const (*this).continuation_inputs);
        let emit_inputs: *mut InstructionOperand = if emit_inputs_size != 0 {
            InstructionOperandVector::front_mut(&raw mut (*this).continuation_inputs)
        } else {
            ptr::null_mut()
        };
        let emit_outputs_size = InstructionOperandVector::size(&raw const (*this).continuation_outputs);
        let emit_outputs: *mut InstructionOperand = if emit_outputs_size != 0 {
            InstructionOperandVector::front_mut(&raw mut (*this).continuation_outputs)
        } else {
            ptr::null_mut()
        };
        let emit_temps_size = InstructionOperandVector::size(&raw const (*this).continuation_temps);
        let emit_temps: *mut InstructionOperand = if emit_temps_size != 0 {
            InstructionOperandVector::front_mut(&raw mut (*this).continuation_temps)
        } else {
            ptr::null_mut()
        };
        Self::emit_u32_usize(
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

    /// TODO(manoskouk): Consider adding load_trusted_pointer.
    pub unsafe fn is_trapping_load(this: *const Self, node: OpIndex) -> bool {
        if matches!((*(*this).base.get(V::from_op_index(node))).opcode, Opcode::Simd128LoadTransform) {
            return true;
        }
        if matches!((*(*this).base.get(V::from_op_index(node))).opcode, Opcode::Simd256LoadTransform) {
            return true;
        }
        if !Self::is_load_or_load_immutable(this, node) {
            return false;
        }
        {
            rt::local!(t = LoadView::construct((*this).schedule, node));
            LoadView::is_trapping(t)
        }
    }

    pub unsafe fn append_deoptimize_arguments(
        this: *mut Self,
        args: *mut InstructionOperandVector,
        reason: DeoptimizeReason,
        node_id: u32,
        feedback: *const FeedbackSource,
        frame_state: OpIndex,
        kind: DeoptimizeKind,
    ) {
        let mut g = OperandGenerator::new(this);
        let descriptor = Self::get_frame_state_descriptor(this, frame_state);
        let state_id = InstructionSequence::add_deoptimization_entry(
            Self::sequence(this),
            descriptor,
            kind,
            reason,
            node_id,
            feedback,
        );
        InstructionOperandVector::push_back(args, &mut OperandGenerator::temp_immediate(&raw mut g, state_id));
        rt::object!(deduplicator = TurboshaftStateObjectDeduplicator::construct(Self::instruction_zone(this)));
        Self::add_inputs_to_frame_state_descriptor(
            this,
            descriptor,
            frame_state,
            &raw mut g,
            deduplicator,
            args,
            FrameStateInputKind::Any,
            Self::instruction_zone(this),
        );
    }
}

/// An internal helper class for generating the operands to calls.
/// TODO(bmeurer): Get rid of the CallBuffer business and make
/// InstructionSelector::visit_call platform independent instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuffer {
    pub descriptor: *const CallDescriptor,
    pub frame_state_descriptor: *mut FrameStateDescriptor,
    pub output_nodes: ZoneVector<PushParameter>,
    pub outputs: InstructionOperandVector,
    pub instruction_args: InstructionOperandVector,
    pub pushed_nodes: ZoneVector<PushParameter>,
}

impl CallBuffer {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        call_descriptor: *const CallDescriptor,
        frame_state: *mut FrameStateDescriptor,
    ) {
        (*this).descriptor = call_descriptor;
        (*this).frame_state_descriptor = frame_state;
        (*this).output_nodes = ZoneVector::new(zone);
        (*this).outputs = InstructionOperandVector::new(zone);
        (*this).instruction_args = InstructionOperandVector::new(zone);
        (*this).pushed_nodes = ZoneVector::new(zone);
        ZoneVector::reserve(&raw mut (*this).output_nodes, CallDescriptor::return_count(call_descriptor));
        InstructionOperandVector::reserve(&raw mut (*this).outputs, CallDescriptor::return_count(call_descriptor));
        ZoneVector::reserve(&raw mut (*this).pushed_nodes, Self::input_count(this));
        InstructionOperandVector::reserve(
            &raw mut (*this).instruction_args,
            Self::input_count(this).wrapping_add(Self::frame_state_value_count(this)),
        );
    }

    #[inline]
    pub unsafe fn input_count(this: *const Self) -> usize { CallDescriptor::input_count((*this).descriptor) }

    #[inline]
    pub unsafe fn frame_state_value_count(this: *const Self) -> usize {
        // Include deopt id.
        if (*this).frame_state_descriptor.is_null() {
            0
        } else {
            FrameStateDescriptor::get_total_size((*this).frame_state_descriptor).wrapping_add(1)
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
    /// InstructionSelector::visit_call platform independent instead.
    pub unsafe fn initialize_call_buffer(
        this: *mut Self,
        node: OpIndex,
        buffer: *mut CallBuffer,
        flags: Flags<u32, u32, u32>,
        callee: OpIndex,
        frame_state_opt: OptionalOpIndex,
        arguments: ConstVector<OpIndex>,
        return_count: i32,
        stack_param_delta: i32,
    ) {
        let mut g = OperandGenerator::new(this);
        let ret_count = CallDescriptor::return_count((*buffer).descriptor);
        let is_tail_call = bitand_4(flags, Self::CALL_TAIL).to_mask_type() != 0;
        rt::dcheck!(return_count as i128 <= ret_count as i128);
        if ret_count > 0 {
            // Collect the projections that represent multiple outputs from this call.
            if ret_count == 1 {
                let result = PushParameter::new(node, CallDescriptor::get_return_location((*buffer).descriptor, 0));
                ZoneVector::push_back_copy(&raw mut (*buffer).output_nodes, &raw const result);
            } else {
                ZoneVector::<PushParameter>::resize_push_parameter(&raw mut (*buffer).output_nodes, ret_count);
                for i in 0..ret_count {
                    let mut location = CallDescriptor::get_return_location((*buffer).descriptor, i);
                    PushParameter::assign_move(
                        ZoneVector::index_mut(&raw mut (*buffer).output_nodes, i),
                        &mut PushParameter::new(OpIndex::new(), location),
                    );
                }
                let range = Self::turboshaft_uses(this, node);
                for call_use in rt::values(range.begin(), range.end()) {
                    let use_op = (*this).base.get(V::from_op_index(call_use));
                    if Operation::is::<{ OperationT::<DidntThrowOp>::OPCODE as u8 }>(use_op) {
                        let range_2 = Self::turboshaft_uses(this, call_use);
                        for use_ in rt::values(range_2.begin(), range_2.end()) {
                            let projection = (*this).base.cast::<ProjectionOp>(V::from_op_index(use_));
                            let mut index = (*projection).index as usize;
                            // DCHECK_LT(index, buffer->output_nodes.size());
                            // DCHECK(!buffer->output_nodes[index].node.valid());
                            (*ZoneVector::index_mut(&raw mut (*buffer).output_nodes, index)).node = use_;
                        }
                        // DCHECK(use_op.Is<CheckExceptionOp>());
                    }
                }
                Frame::ensure_return_slots(
                    (*this).frame,
                    CallDescriptor::return_slot_count((*buffer).descriptor) as i32,
                );
            }
            // Filter out the outputs that aren't live because no projection uses them.
            let outputs_needed_by_framestate: usize = if (*buffer).frame_state_descriptor.is_null() {
                0
            } else {
                FrameStateDescriptor::state_combine((*buffer).frame_state_descriptor).consumed_output_count()
            };
            let mut i: usize = 0;
            while i < ZoneVector::size(&raw const (*buffer).output_nodes) {
                'next: {
                    let output_is_live = (*ZoneVector::index_mut(&raw mut (*buffer).output_nodes, i)).node.valid()
                        || i < outputs_needed_by_framestate;
                    if output_is_live {
                        let mut location = (*ZoneVector::index_mut(&raw mut (*buffer).output_nodes, i)).location;
                        let mut rep = location.get_type().representation();
                        let output = (*ZoneVector::index_mut(&raw mut (*buffer).output_nodes, i)).node;
                        let mut is_wasm_tagged_return = false;
                        if !is_tail_call
                            && CallDescriptor::is_any_wasm_function_call((*buffer).descriptor)
                            && location.get_type().eq(MachineType::AnyTagged())
                            && output.valid()
                        {
                            let mut out_rep = RegisterRepresentation::new();
                            if ZoneVector::size(&raw const (*buffer).output_nodes) == 1 {
                                let range = Self::turboshaft_uses(this, output);
                                for call_use in rt::values(range.begin(), range.end()) {
                                    let didnt_throw = Operation::try_cast::<
                                        DidntThrowOp,
                                        { OperationT::<DidntThrowOp>::OPCODE as u8 },
                                    >(
                                        (*this).base.get(V::from_op_index(call_use))
                                    );
                                    if !didnt_throw.is_null() {
                                        if Self::is_really_used(this, call_use) {
                                            is_wasm_tagged_return = true;
                                            out_rep = *DidntThrowOp::outputs_rep(didnt_throw).index(0);
                                        }
                                        break;
                                    }
                                }
                            } else if Self::is_really_used(this, output) {
                                is_wasm_tagged_return = true;
                                out_rep = (*(*this).base.cast::<ProjectionOp>(V::from_op_index(output))).rep;
                            }
                            if is_wasm_tagged_return {
                                if representations::eq(out_rep.base, RegisterRepresentation::compressed().base) {
                                    rep = MachineRepresentation::Compressed;
                                } else {
                                    rt::dcheck!(representations::eq(
                                        out_rep.base,
                                        RegisterRepresentation::tagged().base
                                    ));
                                    (*ZoneVector::index_mut(&raw mut (*buffer).output_nodes, i)).needs_decompression =
                                        true;
                                }
                            }
                        }
                        let mut op: InstructionOperand = if !output.valid() {
                            OperandGenerator::temp_location(&raw mut g, location)
                        } else {
                            OperandGenerator::define_as_location(&raw mut g, output, location)
                        };
                        Self::mark_as_representation_machine_representation(this, rep, &raw const op);
                        // Caller frame slots are defined later via Peek in visit_call.
                        if !UnallocatedOperand::cast_instruction_operand(&raw const op).has_fixed_slot_policy() {
                            if is_wasm_tagged_return {
                                let temp_op = OperandGenerator::temp_location(&raw mut g, location);
                                Self::mark_as_representation_machine_representation(
                                    this,
                                    location.get_type().representation(),
                                    &raw const temp_op,
                                );
                                InstructionOperandVector::push_back_copy(
                                    &raw mut (*buffer).outputs,
                                    &raw const temp_op,
                                );
                                (*ZoneVector::index_mut(&raw mut (*buffer).output_nodes, i)).op =
                                    if location.is_register() {
                                        OperandGenerator::use_register_for_vreg(
                                            &raw mut g,
                                            UnallocatedOperand::cast_instruction_operand(&raw const temp_op)
                                                .virtual_register(),
                                        )
                                    } else {
                                        temp_op
                                    };
                                break 'next;
                            }
                            InstructionOperandVector::push_back_copy(&raw mut (*buffer).outputs, &raw const op);
                            (*ZoneVector::index_mut(&raw mut (*buffer).output_nodes, i)).node = OpIndex::new();
                        }
                    }
                }
                i += 1;
            }
        }
        // The first argument is always the callee code.
        let call_code_immediate = bitand_4(flags, Self::CALL_CODE_IMMEDIATE).to_mask_type() != 0;
        let call_address_immediate = bitand_4(flags, Self::CALL_ADDRESS_IMMEDIATE).to_mask_type() != 0;
        let call_use_fixed_target_reg = bitand_4(flags, Self::CALL_FIXED_TARGET_REGISTER).to_mask_type() != 0;
        let mut deopt_kind = DeoptimizeKind::Lazy;
        match CallDescriptor::kind((*buffer).descriptor) {
            CallDescriptorKind::CallCodeObject => {
                InstructionOperandVector::push_back(
                    &raw mut (*buffer).instruction_args,
                    &mut if call_code_immediate && Self::is_heap_constant(this, callee) {
                        OperandGenerator::use_immediate_op_index(&raw mut g, callee)
                    } else if call_use_fixed_target_reg {
                        OperandGenerator::use_fixed(&raw mut g, callee, JAVA_SCRIPT_CALL_CODE_START_REGISTER)
                    } else {
                        OperandGenerator::use_register(&raw mut g, callee)
                    },
                );
            }
            CallDescriptorKind::CallAddress => {
                // TODO(ahaas): Rename LazyAfterFastCall and similarly called fields on
                // the isolate to reflect that they are used for every direct call to C++
                // and not just for fast API calls.
                deopt_kind = DeoptimizeKind::LazyAfterFastCall;
                InstructionOperandVector::push_back(
                    &raw mut (*buffer).instruction_args,
                    &mut if call_address_immediate && Self::is_external_constant(this, callee) {
                        OperandGenerator::use_immediate_op_index(&raw mut g, callee)
                    } else if call_use_fixed_target_reg {
                        OperandGenerator::use_fixed(&raw mut g, callee, JAVA_SCRIPT_CALL_CODE_START_REGISTER)
                    } else {
                        OperandGenerator::use_register(&raw mut g, callee)
                    },
                );
            }
            CallDescriptorKind::CallWasmCapiFunction
            | CallDescriptorKind::CallWasmFunction
            | CallDescriptorKind::CallWasmFunctionIndirect
            | CallDescriptorKind::CallWasmImportWrapper => {
                InstructionOperandVector::push_back(
                    &raw mut (*buffer).instruction_args,
                    &mut if call_address_immediate && Self::is_relocatable_wasm_constant(this, callee) {
                        OperandGenerator::use_immediate_op_index(&raw mut g, callee)
                    } else if call_use_fixed_target_reg {
                        OperandGenerator::use_fixed(&raw mut g, callee, JAVA_SCRIPT_CALL_CODE_START_REGISTER)
                    } else {
                        OperandGenerator::use_register(&raw mut g, callee)
                    },
                );
            }
            CallDescriptorKind::ResumeWasmContinuation => {
                rt::dcheck!(!call_use_fixed_target_reg);
                InstructionOperandVector::push_back(
                    &raw mut (*buffer).instruction_args,
                    &mut OperandGenerator::use_register(&raw mut g, callee),
                );
            }
            CallDescriptorKind::CallBuiltinPointer => {
                // The common case for builtin pointers is to have the target in a
                // register. If we have a constant, we use a register anyway to simplify
                // related code.
                let mut location = CallDescriptor::get_input_location((*buffer).descriptor, 0);
                let location_is_fixed_register = location.is_register() && !location.is_any_register();
                // If earlier phases specified a particular register, don't override
                // their choice.
                let mut op: InstructionOperand = if location_is_fixed_register {
                    OperandGenerator::use_location(&raw mut g, callee, location)
                } else if call_use_fixed_target_reg {
                    OperandGenerator::use_fixed(&raw mut g, callee, JAVA_SCRIPT_CALL_CODE_START_REGISTER)
                } else {
                    OperandGenerator::use_register(&raw mut g, callee)
                };
                InstructionOperandVector::push_back_copy(&raw mut (*buffer).instruction_args, &raw const op);
            }
            CallDescriptorKind::CallJSFunction => 'switch: {
                if Self::is_heap_constant(this, callee) {
                    InstructionOperandVector::push_back(
                        &raw mut (*buffer).instruction_args,
                        &mut OperandGenerator::use_immediate_op_index(&raw mut g, callee),
                    );
                    break 'switch;
                }
                InstructionOperandVector::push_back(
                    &raw mut (*buffer).instruction_args,
                    &mut OperandGenerator::use_location(
                        &raw mut g,
                        callee,
                        CallDescriptor::get_input_location((*buffer).descriptor, 0),
                    ),
                );
            }
        }
        // DCHECK_EQ(1u, buffer->instruction_args.size());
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
                frame_state =
                    FrameStateOp::parent_frame_state((*this).base.cast::<FrameStateOp>(V::from_op_index(frame_state)))
                        .base;
                (*buffer).frame_state_descriptor = FrameStateDescriptor::outer_state((*buffer).frame_state_descriptor);
                while !(*buffer).frame_state_descriptor.is_null()
                    && matches!(
                        FrameStateDescriptor::type_((*buffer).frame_state_descriptor),
                        FrameStateType::InlinedExtraArguments
                    )
                {
                    frame_state = FrameStateOp::parent_frame_state(
                        (*this).base.cast::<FrameStateOp>(V::from_op_index(frame_state)),
                    )
                    .base;
                    (*buffer).frame_state_descriptor =
                        FrameStateDescriptor::outer_state((*buffer).frame_state_descriptor);
                }
            }
            let state_id = InstructionSequence::add_deoptimization_entry(
                Self::sequence(this),
                (*buffer).frame_state_descriptor,
                deopt_kind,
                DeoptimizeReason::Unknown,
                node.id(),
                &FeedbackSource::new(),
            );
            InstructionOperandVector::push_back(
                &raw mut (*buffer).instruction_args,
                &mut OperandGenerator::temp_immediate(&raw mut g, state_id),
            );
            rt::object!(deduplicator = TurboshaftStateObjectDeduplicator::construct(Self::instruction_zone(this)));
            frame_state_entries = 1usize.wrapping_add(Self::add_inputs_to_frame_state_descriptor(
                this,
                (*buffer).frame_state_descriptor,
                frame_state,
                &raw mut g,
                deduplicator,
                &raw mut (*buffer).instruction_args,
                FrameStateInputKind::StackSlot,
                Self::instruction_zone(this),
            ));
            // DCHECK_EQ(1 + frame_state_entries, buffer->instruction_args.size());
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
            // DCHECK_NE(iter, arguments.end());
            let mut location = CallDescriptor::get_input_location((*buffer).descriptor, index);
            if is_tail_call {
                location = LinkageLocation::convert_to_tail_caller_location(location, stack_param_delta);
            }
            let mut op = OperandGenerator::use_location(&raw mut g, *iter, location);
            let unallocated = UnallocatedOperand::cast_instruction_operand(&raw const op);
            if unallocated.has_fixed_slot_policy() && !is_tail_call {
                let stack_index = unallocated.fixed_slot_index().wrapping_neg().wrapping_sub(1);
                // This can insert empty slots before stack_index and will insert enough
                // slots after stack_index to store the parameter.
                if stack_index as usize >= ZoneVector::size(&raw const (*buffer).pushed_nodes) {
                    let num_slots = location.get_size_in_pointers();
                    ZoneVector::<PushParameter>::resize_push_parameter(
                        &raw mut (*buffer).pushed_nodes,
                        stack_index.wrapping_add(num_slots) as usize,
                    );
                }
                let param = PushParameter::new(*iter, location);
                PushParameter::assign(
                    ZoneVector::index_mut(&raw mut (*buffer).pushed_nodes, stack_index as usize),
                    &raw const param,
                );
                pushed_count = pushed_count.wrapping_add(1);
            } else {
                if location.is_null_register() {
                    Self::emit_move_fpr_to_param(this, &raw mut op, location);
                }
                InstructionOperandVector::push_back_copy(&raw mut (*buffer).instruction_args, &raw const op);
            }
            iter = iter.add(1);
            index += 1;
        }
        // DCHECK_EQ(input_count, buffer->instruction_args.size() + pushed_count - frame_state_entries);
        if is_tail_call && stack_param_delta != 0 {
            // For tail calls that change the size of their parameter list and keep
            // their return address on the stack, move the return address to just above
            // the parameters.
            let saved_return_location = LinkageLocation::for_saved_caller_return_address();
            let return_address = OperandGenerator::use_pointer_location(
                &raw mut g,
                LinkageLocation::convert_to_tail_caller_location(saved_return_location, stack_param_delta),
                saved_return_location,
            );
            InstructionOperandVector::push_back_copy(&raw mut (*buffer).instruction_args, &raw const return_address);
        }
    }

    pub unsafe fn update_source_position(this: *mut Self, instruction: *mut Instruction, node: OpIndex) {
        InstructionSequence::set_source_position(
            Self::sequence(this),
            instruction,
            *GrowingOpIndexSidetable::index_mut((*this).source_positions, node),
        );
    }

    pub unsafe fn is_source_position_used(this: *mut Self, node: OpIndex) -> bool {
        if matches!((*this).source_position_mode, SourcePositionMode::AllSourcePositions) {
            return true;
        }
        let operation = (*this).base.get(V::from_op_index(node));
        // DidntThrow is where the actual call is generated.
        if Operation::is::<{ OperationT::<DidntThrowOp>::OPCODE as u8 }>(operation) {
            return true;
        }
        let load = Operation::try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(operation);
        if !load.is_null() {
            return (*load).kind.with_trap_handler();
        }
        let load = Operation::try_cast::<LoadTrustedPointerOp, { OperationT::<LoadTrustedPointerOp>::OPCODE as u8 }>(
            operation,
        );
        if !load.is_null() {
            return (*load).kind.with_trap_handler();
        }
        let store = Operation::try_cast::<StoreOp, { OperationT::<StoreOp>::OPCODE as u8 }>(operation);
        if !store.is_null() {
            return (*store).kind.with_trap_handler();
        }
        if Operation::is::<{ OperationT::<TrapIfOp>::OPCODE as u8 }>(operation) {
            return true;
        }
        if Operation::is::<{ OperationT::<WasmTrapOp>::OPCODE as u8 }>(operation) {
            return true;
        }
        let rmw = Operation::try_cast::<AtomicRMWOp, { OperationT::<AtomicRMWOp>::OPCODE as u8 }>(operation);
        if !rmw.is_null() {
            return matches!((*rmw).memory_access_kind, MemoryAccessKind::Trapping);
        }
        let lt = Operation::try_cast::<Simd128LoadTransformOp, { OperationT::<Simd128LoadTransformOp>::OPCODE as u8 }>(
            operation,
        );
        if !lt.is_null() {
            return (*lt).load_kind.with_trap_handler();
        }
        let lt = Operation::try_cast::<Simd256LoadTransformOp, { OperationT::<Simd256LoadTransformOp>::OPCODE as u8 }>(
            operation,
        );
        if !lt.is_null() {
            return (*lt).load_kind.with_trap_handler();
        }
        let lm =
            Operation::try_cast::<Simd128LaneMemoryOp, { OperationT::<Simd128LaneMemoryOp>::OPCODE as u8 }>(operation);
        if !lm.is_null() {
            return (*lm).kind.with_trap_handler();
        }
        let dl = Operation::try_cast::<
            Simd128LoadPairDeinterleaveOp,
            { OperationT::<Simd128LoadPairDeinterleaveOp>::OPCODE as u8 },
        >(operation);
        if !dl.is_null() {
            return (*dl).load_kind.with_trap_handler();
        }
        if BitVector::contains(
            OptionalBitVector::arrow_mut_2(&raw mut (*this).additional_trapping_instructions),
            node.id() as i32,
        ) {
            return true;
        }
        false
    }

    pub unsafe fn is_commutative(this: *const Self, node: OpIndex) -> bool {
        let op = (*this).base.get(V::from_op_index(node));
        let word_binop = Operation::try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>(op);
        if !word_binop.is_null() {
            return WordBinopOp::is_commutative_with_kind((*word_binop).kind);
        } else {
            let overflow_binop = Operation::try_cast::<
                OverflowCheckedBinopOp,
                { OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 },
            >(op);
            if !overflow_binop.is_null() {
                return OverflowCheckedBinopOp::is_commutative((*overflow_binop).kind);
            } else {
                let float_binop = Operation::try_cast::<FloatBinopOp, { OperationT::<FloatBinopOp>::OPCODE as u8 }>(op);
                if !float_binop.is_null() {
                    return matches!((*this).ensure_deterministic_nan, EnsureDeterministicNan::NoDeterministicNan)
                        && FloatBinopOp::is_commutative((*float_binop).kind);
                } else {
                    let comparison =
                        Operation::try_cast::<ComparisonOp, { OperationT::<ComparisonOp>::OPCODE as u8 }>(op);
                    if !comparison.is_null() {
                        return ComparisonOp::is_commutative((*comparison).kind);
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
    let op = (*selector).base.get(V::from_op_index(node));
    if Operation::is::<{ OperationT::<RetainOp>::OPCODE as u8 }>(op) {
        // Retain has CanWrite effect so that it's not reordered before the last
        // read it protects, but it shouldn't increment the effect level, since
        // doing a Load(x) after a Retain(x) is safe as long as there is not call
        // (or something that can trigger GC) in between Retain(x) and Load(x), and
        // if there were, then this call would increment the effect level, which
        // would prevent covering in the ISEL.
        return false;
    }
    {
        let mut t = rt::room!(OpEffects);
        Operation::effects(op).can_write() || {
            t = Operation::effects(op);
            t.can_allocate_bit()
        }
    }
}

impl InstructionSelector {
    // ===========================================================================
    // ============= Architecture-specific graph covering methods. ===============
    // ===========================================================================

    /// Visit nodes in the given block and generate code.
    pub unsafe fn visit_block(this: *mut Self, block: *const Block) {
        rt::dcheck!((*this).current_block.is_null());
        (*this).current_block = block;
        // DCHECK_GE(MAX_INT, instructions.size());
        let current_num_instructions = move || Instructions::size(&raw const (*this).instructions) as i32;
        let current_block_end: i32 = current_num_instructions();
        let mut effect_level: i32 = 0;
        let range = Self::nodes(this, block);
        let mut begin = iterator_range::begin_2(&raw const range);
        let end = iterator_range::end_2(&raw const range);
        while begin.ne(end) {
            let mut node = begin.deref();
            Self::set_effect_level(this, node, effect_level);
            if increment_effect_level_for_node(this, node) {
                effect_level = effect_level.wrapping_add(1);
            }
            OpIndexIterator::inc(&raw mut begin);
        }
        // We visit the control first, then the nodes in the block, so the block's
        // control input should be on the same effect level as the last node.
        let terminator = Self::block_terminator(this, block);
        if terminator.valid() {
            Self::set_effect_level(this, terminator, effect_level);
            (*this).current_effect_level = effect_level;
        }
        let finish_emitted_instructions = move |mut node: OpIndex, instruction_start: i32| -> bool {
            if Self::instruction_selection_failed(this) {
                return false;
            }
            if current_num_instructions() == instruction_start {
                return true;
            }
            reverse(
                Instructions::begin_mut(&raw mut (*this).instructions).offset(instruction_start as isize),
                Instructions::end_mut(&raw mut (*this).instructions),
            );
            if !node.valid() {
                return true;
            }
            if (*this).source_positions.is_null() {
                return true;
            }
            let mut source_position = SourcePosition::new(NO_SOURCE_POSITION, SourcePosition::NOT_INLINED);
            let op = (*this).base.try_cast_op_mask_t::<Simd128UnaryOp, { OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<Simd128UnaryOp, 0xff000000ff, 8589934631>::VALUE }>(V::from_op_index(node));
            if !op.is_null() {
                // On x64 there exists an optimization that folds
                // `F64x2PromoteLowF32x4` and `S128Load64Zero` together into a single
                // instruction. If the instruction causes an out-of-bounds memory
                // access exception, then the stack trace has to show the source
                // position of the `S128Load64Zero` and not of the
                // `F64x2PromoteLowF32x4`.
                if Self::can_optimize_f64x2_promote_low_f32x4(this, node) {
                    node = Simd128UnaryOp::input(op).base;
                }
            }
            source_position = *GrowingOpIndexSidetable::index_mut((*this).source_positions, node);
            if source_position.is_known() && Self::is_source_position_used(this, node) {
                InstructionSequence::set_source_position(
                    Self::sequence(this),
                    *Instructions::back_mut(&raw mut (*this).instructions),
                    source_position,
                );
            }
            true
        };
        // Generate code for the block control "top down", but schedule the code
        // "bottom up".
        Self::visit_control(this, block);
        if !finish_emitted_instructions(Self::block_terminator(this, block), current_block_end) {
            return;
        }
        // Visit code in reverse control flow order, because architecture-specific
        // matching may cover more than one node at a time.
        let range_2 = reversed_iterator_range(&Self::nodes(this, block));
        let mut begin_2 = iterator_range::begin_2(&raw const range_2);
        let end_2 = iterator_range::end_2(&raw const range_2);
        while ne(begin_2, end_2) {
            let mut node = begin_2.deref_2::<OpIndex, 0>();
            let current_node_end: i32 = current_num_instructions();
            if BitVector::contains(
                OptionalBitVector::arrow_mut_2(&raw mut (*this).trapping_loads_to_remove),
                node.id() as i32,
            ) && !Self::is_really_used(this, node)
            {
                Self::mark_as_defined(this, node);
            }
            if !Self::is_used(this, node) {
                // Skip nodes that are unused, while marking them as Defined so that it's
                // clear that these unused nodes have been visited and will not be Defined
                // later.
                Self::mark_as_defined(this, node);
            } else if !Self::is_defined(this, node) {
                // Generate code for this node "top down", but schedule the code "bottom
                // up".
                (*this).current_effect_level = Self::get_effect_level(this, node);
                Self::visit_node(this, node);
                // Nodes that don't produce a value won't be marked as Defined by
                // visit_node (simply because nodes are marked as defined when instruction
                // selectors do something like `DefinedAsRegister(node)`, which isn't done
                // for non-value nodes like Store). So, we mark every visitted nodes as
                // Defined here, so that it's clear when processing the next nodes (which
                // are earlier in the graph), that this use has already been processed
                // (which is useful for instance when trying to cover inputs, like in
                // `try_prepare_schedule_first_projection`).
                Self::mark_as_defined(this, node);
                if !finish_emitted_instructions(node, current_node_end) {
                    return;
                }
            }
            if !matches!((*this).trace_turbo, EnableTraceTurboJson::DisableTraceTurboJson) {
                pair::assign_move(
                    ZoneVector::index_mut(&raw mut (*this).instr_origins, node.id() as usize),
                    &mut pair::<i32, i32>::with_u1(current_num_instructions(), current_node_end),
                );
            }
            reverse_iterator::inc(&raw mut begin_2);
        }
        if !ZoneVector::empty(&raw const (*this).params_to_decompress) {
            rt::dcheck!((*this).param_instructions_start != -1);
            let mut g = OperandGenerator::new(this);
            let mut decompress_ops = ZoneVector::<pair<OpIndex, InstructionOperand>>::new(Self::zone(this));
            ZoneVector::reserve_usize_2(
                &raw mut decompress_ops,
                ZoneVector::size(&raw const (*this).params_to_decompress),
            );
            for at_3 in rt::each(
                ZoneVector::begin_mut(&raw mut (*this).params_to_decompress),
                ZoneVector::end_mut(&raw mut (*this).params_to_decompress),
            ) {
                let pair { first: mut node, second: index } = *at_3;
                let location = Linkage::get_parameter_location(Self::linkage(this), index);
                let temp_op = OperandGenerator::temp_location(&raw mut g, location);
                Self::emit_u32(this, ArchOpcode::ArchNop as u32, temp_op, 0, ptr::null_mut());
                let use_op: InstructionOperand = if location.is_register() {
                    OperandGenerator::use_register_for_vreg(
                        &raw mut g,
                        UnallocatedOperand::cast_instruction_operand(&raw const temp_op).virtual_register(),
                    )
                } else {
                    temp_op
                };
                ZoneVector::push_back_2(&raw mut decompress_ops, &mut pair::with_u1(node, use_op));
            }
            let nop_instructions_end: i32 = current_num_instructions();
            for at_4 in
                rt::each(ZoneVector::begin_mut(&raw mut decompress_ops), ZoneVector::end_mut(&raw mut decompress_ops))
            {
                let pair { first: mut node, second: use_op } = *at_4;
                Self::emit_decompress_tagged_param(this, node, use_op);
            }
            // `instructions` is stored in reverse execution order (higher indices are
            // executed earlier in the block). Rotate so that all `ArchNop` parameter
            // definitions are at the highest indices (executed first on function
            // entry), followed by all `emit_decompress_tagged_param` instructions, before
            // any physical parameter register can be reused as an output.
            rotate(
                Instructions::begin_mut(&raw mut (*this).instructions)
                    .offset((*this).param_instructions_start as isize),
                Instructions::begin_mut(&raw mut (*this).instructions).offset(nop_instructions_end as isize),
                Instructions::end_mut(&raw mut (*this).instructions),
            );
            ZoneVector::clear(&raw mut (*this).params_to_decompress);
        }
        (*this).param_instructions_start = -1;
        // We're done with the block.
        let instruction_block =
            InstructionSequence::instruction_block_at_mut(Self::sequence(this), Self::rpo_number(this, block));
        if current_num_instructions() == current_block_end {
            // Avoid empty block: insert a {ArchNop} instruction.
            Self::emit(
                this,
                Instruction::make(InstructionSequence::zone(Self::sequence(this)), ArchOpcode::ArchNop as u32),
            );
        }
        InstructionBlock::set_code_start(instruction_block, current_num_instructions());
        InstructionBlock::set_code_end(instruction_block, current_block_end);
        (*this).current_block = ptr::null();
    }

    pub unsafe fn get_comparison_flag_condition(this: *const Self, op: *const ComparisonOp) -> FlagsCondition {
        match (*op).kind {
            ComparisonOpKind::Equal => FlagsCondition::Equal,
            ComparisonOpKind::SignedLessThan => FlagsCondition::SignedLessThan,
            ComparisonOpKind::SignedLessThanOrEqual => FlagsCondition::SignedLessThanOrEqual,
            ComparisonOpKind::UnsignedLessThan => FlagsCondition::UnsignedLessThan,
            ComparisonOpKind::UnsignedLessThanOrEqual => FlagsCondition::UnsignedLessThanOrEqual,
        }
    }

    pub unsafe fn mark_pair_projections_as_word32(this: *mut Self, node: OpIndex) {
        let projection0 = Self::find_projection(this, node, 0);
        if projection0.base.valid() {
            Self::mark_as_word32(this, projection0.value());
        }
        let projection1 = Self::find_projection(this, node, 1);
        if projection1.base.valid() {
            Self::mark_as_word32(this, projection1.value());
        }
    }

    pub unsafe fn mark_pair_projections_as_word64(this: *mut Self, node: OpIndex) {
        let projection0 = Self::find_projection(this, node, 0);
        if projection0.base.valid() {
            Self::mark_as_word64(this, projection0.value());
        }
        let projection1 = Self::find_projection(this, node, 1);
        if projection1.base.valid() {
            Self::mark_as_word64(this, projection1.value());
        }
    }

    pub unsafe fn consume_equal_zero(
        this: *mut Self,
        user: *mut OpIndex,
        value: *mut OpIndex,
        cont: *mut FlagsContinuation,
    ) {
        // Try to combine with comparisons against 0 by simply inverting the branch.
        loop {
            let equal = (*this)
                .base
                .try_cast_op_mask_t::<ComparisonOp, { OP_MASK_T_MASK_1095216660735 }, { OP_MASK_T_VALUE_75 }>(
                    V::from_op_index(*value),
                );
            if equal.is_null() {
                break;
            }
            if representations::eq((*equal).rep.base, RegisterRepresentation::word32().base) {
                if !(*this).base.match_integral_zero(ComparisonOp::right::<Any>(equal)) {
                    return;
                }
            } else if representations::eq((*equal).rep.base, RegisterRepresentation::tagged().base) {
                if !(*this).base.match_smi_zero(ComparisonOp::right::<Any>(equal)) {
                    return;
                }
            } else {
                return;
            }
            if !Self::can_cover(this, *user, *value) {
                return;
            }
            *user = *value;
            *value = ComparisonOp::left::<Any>(equal).base;
            FlagsContinuation::negate(cont);
        }
    }

    /// ===========================================================================
    /// ============= Vector instruction (SIMD) helper fns. =======================
    /// ===========================================================================
    pub unsafe fn visit_i8x16_relaxed_swizzle(this: *mut Self, node: OpIndex) { Self::visit_i8x16_swizzle(this, node); }

    pub unsafe fn visit_stack_pointer_greater_than(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(STACK_POINTER_GREATER_THAN_CONDITION, node);
        Self::visit_stack_pointer_greater_than_with_cont(this, node, &raw mut cont);
    }

    pub unsafe fn visit_load_stack_check_offset(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        Self::emit_u32(
            this,
            ArchOpcode::ArchStackCheckOffset as u32,
            OperandGenerator::define_as_register(&raw mut g, node),
            0,
            ptr::null_mut(),
        );
    }

    pub unsafe fn visit_load_frame_pointer(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        Self::emit_u32(
            this,
            ArchOpcode::ArchFramePointer as u32,
            OperandGenerator::define_as_register(&raw mut g, node),
            0,
            ptr::null_mut(),
        );
    }

    pub unsafe fn visit_load_stack_pointer(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        Self::emit_u32(
            this,
            ArchOpcode::ArchStackPointer as u32,
            OperandGenerator::define_as_register(&raw mut g, node),
            0,
            ptr::null_mut(),
        );
    }

    pub unsafe fn visit_wasm_fx_arg_buffer(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        let arg_buffer = LinkageLocation::for_register(
            StaticCallInterfaceDescriptor::<WasmFXSuspendDescriptor>::get_register_parameter_i32_4(2).base.code()
                as i32,
            MachineType::None_(),
        );
        Self::emit_u32(
            this,
            ArchOpcode::ArchNop as u32,
            OperandGenerator::define_as_location(&raw mut g, node, arg_buffer),
            0,
            ptr::null_mut(),
        );
    }

    pub unsafe fn visit_load_parent_frame_pointer(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        Self::emit_u32(
            this,
            ArchOpcode::ArchParentFramePointer as u32,
            OperandGenerator::define_as_register(&raw mut g, node),
            0,
            ptr::null_mut(),
        );
    }

    pub unsafe fn visit_load_root_register(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        Self::emit_u32(
            this,
            ArchOpcode::ArchRootPointer as u32,
            OperandGenerator::define_as_register(&raw mut g, node),
            0,
            ptr::null_mut(),
        );
    }

    pub unsafe fn visit_float64_acos(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_unop(this, node, ArchOpcode::Ieee754Float64Acos as u32);
    }

    pub unsafe fn visit_float64_acosh(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_unop(this, node, ArchOpcode::Ieee754Float64Acosh as u32);
    }

    pub unsafe fn visit_float64_asin(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_unop(this, node, ArchOpcode::Ieee754Float64Asin as u32);
    }

    pub unsafe fn visit_float64_asinh(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_unop(this, node, ArchOpcode::Ieee754Float64Asinh as u32);
    }

    pub unsafe fn visit_float64_atan(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_unop(this, node, ArchOpcode::Ieee754Float64Atan as u32);
    }

    pub unsafe fn visit_float64_atanh(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_unop(this, node, ArchOpcode::Ieee754Float64Atanh as u32);
    }

    pub unsafe fn visit_float64_atan2(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_binop(this, node, ArchOpcode::Ieee754Float64Atan2 as u32);
    }

    pub unsafe fn visit_float64_cbrt(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_unop(this, node, ArchOpcode::Ieee754Float64Cbrt as u32);
    }

    pub unsafe fn visit_float64_cos(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_unop(this, node, ArchOpcode::Ieee754Float64Cos as u32);
    }

    pub unsafe fn visit_float64_cosh(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_unop(this, node, ArchOpcode::Ieee754Float64Cosh as u32);
    }

    pub unsafe fn visit_float64_exp(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_unop(this, node, ArchOpcode::Ieee754Float64Exp as u32);
    }

    pub unsafe fn visit_float64_expm1(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_unop(this, node, ArchOpcode::Ieee754Float64Expm1 as u32);
    }

    pub unsafe fn visit_float64_log(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_unop(this, node, ArchOpcode::Ieee754Float64Log as u32);
    }

    pub unsafe fn visit_float64_log1p(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_unop(this, node, ArchOpcode::Ieee754Float64Log1p as u32);
    }

    pub unsafe fn visit_float64_log2(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_unop(this, node, ArchOpcode::Ieee754Float64Log2 as u32);
    }

    pub unsafe fn visit_float64_log10(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_unop(this, node, ArchOpcode::Ieee754Float64Log10 as u32);
    }

    pub unsafe fn visit_float64_pow(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_binop(this, node, ArchOpcode::Ieee754Float64Pow as u32);
    }

    pub unsafe fn visit_float64_sin(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_unop(this, node, ArchOpcode::Ieee754Float64Sin as u32);
    }

    pub unsafe fn visit_float64_sinh(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_unop(this, node, ArchOpcode::Ieee754Float64Sinh as u32);
    }

    pub unsafe fn visit_float64_tan(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_unop(this, node, ArchOpcode::Ieee754Float64Tan as u32);
    }

    pub unsafe fn visit_float64_tanh(this: *mut Self, node: OpIndex) {
        Self::visit_float64_ieee754_unop(this, node, ArchOpcode::Ieee754Float64Tanh as u32);
    }

    pub unsafe fn visit_load_trusted_pointer(this: *mut Self, node: OpIndex) {
        let op = Operation::cast::<LoadTrustedPointerOp>((*this).base.get(V::from_op_index(node)));
        let mut g = OperandGenerator::new(this);
        let mut access_mode = MemoryAccessMode::MemoryAccessDirect;
        if (*op).kind.with_trap_handler() {
            access_mode = MemoryAccessMode::MemoryAccessTrapping;
        }
        let code = ArchOpcodeField::encode(ArchOpcode::ArchLoadTrustedPointer) | AccessModeField::encode(access_mode);
        rt::dcheck!((*op).kind.tagged_base_bit());
        let mut inputs: [InstructionOperand; 5] = [
            OperandGenerator::use_unique_register(&raw mut g, LoadTrustedPointerOp::base(op).base),
            OperandGenerator::use_immediate(&raw mut g, (*op).offset.wrapping_sub(HEAP_OBJECT_TAG)),
            OperandGenerator::use_unique_register(&raw mut g, LoadTrustedPointerOp::table(op).base),
            OperandGenerator::use_immediate(&raw mut g, (*op).tag_range.first as i32),
            OperandGenerator::use_immediate(&raw mut g, (*op).tag_range.last as i32),
        ];
        let mut outputs: [InstructionOperand; 1] = [OperandGenerator::define_as_register(&raw mut g, node)];
        let mut temps: [InstructionOperand; 1] = [OperandGenerator::temp_register(&raw mut g)];
        Self::emit_u32_usize(
            this,
            code,
            1,
            &raw mut outputs as *mut InstructionOperand,
            arraysize!(inputs),
            &raw mut inputs as *mut InstructionOperand,
            1,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn mark_as_table_switch_target(this: *mut Self, block: *const Block) {
        InstructionBlock::set_table_switch_target(
            InstructionSequence::instruction_block_at_mut(Self::sequence(this), Self::rpo_number(this, block)),
            true,
        );
    }

    pub unsafe fn emit_table_switch(this: *mut Self, sw: *const SwitchInfo, index_operand: *const InstructionOperand) {
        let mut g = OperandGenerator::new(this);
        let input_count: usize = 2usize.wrapping_add(SwitchInfo::value_range(sw));
        rt::dcheck!(SwitchInfo::value_range(sw) <= usize::MAX - 2);
        let inputs = Zone::allocate_array::<InstructionOperand>(Self::zone(this), input_count);
        *inputs.add(0) = *index_operand;
        let default_operand = OperandGenerator::label(&raw mut g, SwitchInfo::default_branch(sw));
        fill(inputs.add(1), inputs.add(input_count), &raw const default_operand);
        let range = SwitchInfo::cases_unsorted(sw);
        for c in rt::each(ZoneVector::begin(range), ZoneVector::end(range)) {
            let value = (*c).value.wrapping_sub(SwitchInfo::min_value(sw)) as usize;
            rt::dcheck!(0 <= value);
            rt::dcheck!(value.wrapping_add(2) < input_count);
            *inputs.add(value.wrapping_add(2)) = OperandGenerator::label(&raw mut g, (*c).branch);
            Self::mark_as_table_switch_target(this, (*c).branch);
        }
        // If the default operand still exists in the cases, to fill gaps, then we
        // need to mark the default block as table switch target.
        if find_instruction_operand(inputs.add(2), inputs.add(input_count), &raw const default_operand)
            != inputs.add(input_count)
        {
            Self::mark_as_table_switch_target(this, SwitchInfo::default_branch(sw));
        }
        Self::emit_u32_usize(
            this,
            ArchOpcode::ArchTableSwitch as u32,
            0,
            ptr::null_mut(),
            input_count,
            inputs,
            0,
            ptr::null_mut(),
        );
    }

    pub unsafe fn emit_binary_search_switch(
        this: *mut Self,
        sw: *const SwitchInfo,
        value_operand: *const InstructionOperand,
    ) {
        let mut g = OperandGenerator::new(this);
        let input_count: usize = 2usize.wrapping_add(SwitchInfo::case_count(sw).wrapping_mul(2));
        rt::dcheck!(SwitchInfo::case_count(sw) <= (usize::MAX - 2) / 2);
        let inputs = Zone::allocate_array::<InstructionOperand>(Self::zone(this), input_count);
        *inputs.add(0) = *value_operand;
        *inputs.add(1) = OperandGenerator::label(&raw mut g, SwitchInfo::default_branch(sw));
        let mut cases = rt::room!(vector<CaseInfo, allocator<CaseInfo>>);
        SwitchInfo::cases_sorted_by_value(&raw mut cases, sw);
        let _cases = rt::guard(&raw mut cases);
        let mut index: usize = 0;
        while index < vector::size(&raw const cases) {
            let c = vector::index_mut(&raw mut cases, index) as *const CaseInfo;
            *inputs.add(index.wrapping_mul(2).wrapping_add(2)) =
                OperandGenerator::temp_immediate(&raw mut g, (*c).value);
            *inputs.add(index.wrapping_mul(2).wrapping_add(2).wrapping_add(1)) =
                OperandGenerator::label(&raw mut g, (*c).branch);
            index += 1;
        }
        Self::emit_u32_usize(
            this,
            ArchOpcode::ArchBinarySearchSwitch as u32,
            0,
            ptr::null_mut(),
            input_count,
            inputs,
            0,
            ptr::null_mut(),
        );
    }

    pub unsafe fn visit_bitcast_tagged_to_word(this: *mut Self, node: OpIndex) { Self::emit_identity(this, node); }

    pub unsafe fn visit_bitcast_word_to_tagged(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::ArchNop as u32,
            OperandGenerator::define_same_as_first(&raw mut g, node),
            OperandGenerator::use_(
                &raw mut g,
                TaggedBitcastOp::input(Operation::cast::<TaggedBitcastOp>((*this).base.get(V::from_op_index(node)))),
            ),
            0,
            ptr::null_mut(),
        );
    }

    pub unsafe fn visit_bitcast_smi_to_word(this: *mut Self, node: OpIndex) { Self::emit_identity(this, node); }

    // 64 bit targets do not implement the following instructions.

    pub unsafe fn visit_int32_pair_add(this: *mut Self, p1: OpIndex) {
        // 64 bit targets do not implement the following instructions.

        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_int32_pair_sub(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_int32_pair_mul(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_word32_pair_shl(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_word32_pair_shr(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_word32_pair_sar(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_word32_atomic_pair_load(this: *mut Self, node: OpIndex) { unimplemented!() }

    pub unsafe fn visit_word32_atomic_pair_store(this: *mut Self, node: OpIndex) { unimplemented!() }

    pub unsafe fn visit_word32_atomic_pair_add(this: *mut Self, node: OpIndex) { unimplemented!() }

    pub unsafe fn visit_word32_atomic_pair_sub(this: *mut Self, node: OpIndex) { unimplemented!() }

    pub unsafe fn visit_word32_atomic_pair_and(this: *mut Self, node: OpIndex) { unimplemented!() }

    pub unsafe fn visit_word32_atomic_pair_or(this: *mut Self, node: OpIndex) { unimplemented!() }

    pub unsafe fn visit_word32_atomic_pair_xor(this: *mut Self, node: OpIndex) { unimplemented!() }

    pub unsafe fn visit_word32_atomic_pair_exchange(this: *mut Self, node: OpIndex) { unimplemented!() }

    pub unsafe fn visit_word32_atomic_pair_compare_exchange(this: *mut Self, node: OpIndex) { unimplemented!() }

    pub unsafe fn visit_i64x2_splat_i32_pair(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i64x2_replace_lane_i32_pair(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_simd128_load_pair_deinterleave(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i8x16_add_reduce(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i16x8_add_reduce(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i32x4_add_reduce(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i64x2_add_reduce(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_f32x4_add_reduce(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_f64x2_add_reduce(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i8x1_shuffle(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i8x2_shuffle(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i8x4_shuffle(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i8x8_shuffle(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_memory_copy(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_memory_fill(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i32x4_add_pairwise(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i32x4_dot_i8x16_s(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i8x16_move_lane(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i16x8_move_lane(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i32x4_move_lane(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i64x2_move_lane(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_f32x4_move_lane(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_f64x2_move_lane(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_f16x8_move_lane(this: *mut Self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_parameter(this: *mut Self, node: OpIndex) {
        let parameter = (*this).base.cast::<ParameterOp>(V::from_op_index(node));
        let index = (*parameter).parameter_index;
        let mut g = OperandGenerator::new(this);
        if (*this).param_instructions_start == -1 {
            // ParameterOps are only present at the beginning of the entry block (and
            // thus visited last during the reverse iteration in `visit_block`).
            rt::dcheck!(Block::index((*this).current_block).id() == 0);
            (*this).param_instructions_start = Instructions::size(&raw const (*this).instructions) as i32;
        }
        if Linkage::get_parameter_location(Self::linkage(this), index).is_null_register() {
            Self::emit_move_param_to_fpr(this, node, index);
        } else {
            // Parameter 0 is the Wasm instance data (or import data) in trusted space,
            // which uses a different cage base and must not be decompressed.
            let incoming = Linkage::get_incoming_descriptor(Self::linkage(this)) as *const CallDescriptor;
            if (CallDescriptor::is_any_wasm_function_call(incoming)
                || CallDescriptor::is_wasm_import_wrapper(incoming)
                || CallDescriptor::is_wasm_capi_function(incoming))
                && index > 0
                && (representations::eq((*parameter).rep.base, RegisterRepresentation::tagged().base)
                    || representations::eq((*parameter).rep.base, RegisterRepresentation::compressed().base))
            {
                ZoneVector::push_back_2(&raw mut (*this).params_to_decompress, &mut pair::with_u1(node, index));
                return;
            }
            let op: InstructionOperand = if Linkage::parameter_has_secondary_location(Self::linkage(this), index) {
                OperandGenerator::define_as_dual_location(
                    &raw mut g,
                    node,
                    Linkage::get_parameter_location(Self::linkage(this), index),
                    Linkage::get_parameter_secondary_location(Self::linkage(this), index),
                )
            } else {
                OperandGenerator::define_as_location(
                    &raw mut g,
                    node,
                    Linkage::get_parameter_location(Self::linkage(this), index),
                )
            };
            Self::emit_u32(this, ArchOpcode::ArchNop as u32, op, 0, ptr::null_mut());
        }
    }
}

pub unsafe fn exception_location() -> LinkageLocation {
    LinkageLocation::for_register(RETURN_REGISTER0.base.code() as i32, MachineType::TaggedPointer())
}

#[inline]
// DCHECK(Instruction::IsCallWithDescriptorFlags(opcode));
pub unsafe fn encode_call_descriptor_flags(opcode: u32, flags: Flags<CallDescriptorFlag, u32>) -> u32 {
    opcode
        | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
            flags.to_mask_type() as i32,
        )
}

impl InstructionSelector {
    pub unsafe fn visit_if_exception(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        Self::emit_u32(
            this,
            ArchOpcode::ArchNop as u32,
            OperandGenerator::define_as_location(&raw mut g, node, exception_location()),
            0,
            ptr::null_mut(),
        );
    }

    pub unsafe fn visit_osr_value(this: *mut Self, node: OpIndex) {
        let osr_value = (*this).base.cast::<OsrValueOp>(V::from_op_index(node));
        let mut g = OperandGenerator::new(this);
        Self::emit_u32(
            this,
            ArchOpcode::ArchNop as u32,
            OperandGenerator::define_as_location(
                &raw mut g,
                node,
                Linkage::get_osr_value_location(Self::linkage(this), (*osr_value).index),
            ),
            0,
            ptr::null_mut(),
        );
    }

    pub unsafe fn visit_phi(this: *mut Self, node: OpIndex) {
        let op = (*this).base.get(V::from_op_index(node));
        // DCHECK_EQ(op.input_count, predecessor_count(current_block));
        if (*op).input_count == 1 {
            Self::emit_identity(this, node);
            return;
        }
        let phi = Zone::make_phi_instruction(
            Self::instruction_zone(this),
            Self::instruction_zone(this),
            Self::get_virtual_register(this, node),
            (*op).input_count as usize,
        );
        InstructionBlock::add_phi(
            InstructionSequence::instruction_block_at_mut(
                Self::sequence(this),
                Self::rpo_number(this, (*this).current_block),
            ),
            phi,
        );
        for i in 0..(*op).input_count as usize {
            let input = Operation::input(op, i);
            Self::mark_as_used(this, input);
            PhiInstruction::set_input(phi, i, Self::get_virtual_register(this, input));
        }
    }

    pub unsafe fn visit_projection(this: *mut Self, node: OpIndex) {
        let projection = Operation::cast::<ProjectionOp>((*this).base.get(V::from_op_index(node)));
        let value_op = (*this).base.get(V::from_v(ProjectionOp::input(projection)));
        if Operation::is::<{ OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 }>(value_op)
            || Operation::is::<{ OperationT::<OverflowCheckedUnaryOp>::OPCODE as u8 }>(value_op)
            || Operation::is::<{ OperationT::<TryChangeOp>::OPCODE as u8 }>(value_op)
            || Operation::is::<{ OperationT::<Word32PairBinopOp>::OPCODE as u8 }>(value_op)
        {
            if (*projection).index == 0 {
                Self::emit_identity(this, node);
            } else {
                rt::dcheck!(1 == (*projection).index);
                Self::mark_as_used(this, ProjectionOp::input(projection).base);
            }
        } else if Operation::is::<{ OperationT::<Word64AddSub128BinopOp>::OPCODE as u8 }>(value_op)
            || Operation::is::<{ OperationT::<Word64MulWideOp>::OPCODE as u8 }>(value_op)
            || Operation::is::<{ OperationT::<Word64Add3Op>::OPCODE as u8 }>(value_op)
        {
            Self::mark_as_used(this, ProjectionOp::input(projection).base);
        } else if Operation::is::<{ OperationT::<DidntThrowOp>::OPCODE as u8 }>(value_op) {
            // Nothing to do here?
        } else if Operation::is::<{ OperationT::<CallOp>::OPCODE as u8 }>(value_op) {
            // Call projections need to be behind the call's DidntThrow.
            unreachable!();
        } else if Operation::is::<{ OperationT::<AtomicWord32PairOp>::OPCODE as u8 }>(value_op) {
            // Nothing to do here.
        } else if Operation::is::<{ OperationT::<Simd128LoadPairDeinterleaveOp>::OPCODE as u8 }>(value_op) {
            Self::mark_as_used(this, ProjectionOp::input(projection).base);
        } else {
            unimplemented!();
        }
    }

    /// When we want to do branch-if-overflow fusion, we need to be mindful of the
    /// 1st projection of the OverflowBinop:
    ///   - If it has no uses, all good, we can do the fusion.
    ///   - If it has any uses, then they must all be already defined: doing the
    ///     fusion will lead to emitting the 1st projection, and any non-defined
    ///     operation is earlier in the graph by construction, which means that it
    ///     won't be able to use the 1st projection that will now be defined later.
    pub unsafe fn can_do_branch_if_overflow_fusion(this: *mut Self, binop: OpIndex) -> bool {
        let graph = Self::turboshaft_graph(this) as *const Graph;
        // DCHECK(graph->Get(binop).template Is<OverflowCheckedBinopOp>() || graph->Get(binop).template
        //     Is<OverflowCheckedUnaryOp>());
        // Getting the 1st projection. Projections are always emitted right after the
        // operation, in ascending order.
        let projection0_index = Graph::next_index(graph, binop);
        let projection0 = Operation::cast::<ProjectionOp>(Graph::get(graph, projection0_index));
        rt::dcheck!((*projection0).index == 0);
        if Self::is_defined(this, projection0_index) {
            // In Turboshaft, this can only happen if {projection0_index} has already
            // been eagerly scheduled somewhere else, like in
            // try_prepare_schedule_first_projection.
            return true;
        }
        if (*projection0).base.base.base.saturated_use_count.is(0) {
            // DCHECK(turboshaft_uses(projection0_index).empty());
            return true;
        }
        if !Self::in_current_block(this, binop) {
            // {binop} is not supposed to be defined in the current block, so let's not
            // pull it in this block (the checks would need to be stronger, and it's
            // unlikely that it's doable because of effect levels and all).
            return false;
        }
        // We now need to make sure that all uses of {projection0} are already
        // defined, which will imply that it's fine to define {projection0} and
        // {binop} now.
        let range = Self::turboshaft_uses(this, projection0_index);
        for use_ in rt::values(range.begin(), range.end()) {
            // DCHECK(!Is<MakeTupleOp>(use));
            if Self::is_defined(this, use_) {
                continue;
            }
            if !Self::in_current_block(this, use_) {
                continue;
            }
            if Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>((*this).base.get(V::from_op_index(use_))) {
                rt::dcheck!(Self::in_current_block(this, use_));
                // If {projection0} is used by a Phi in the current block, then it has to
                // be a loop phi, and {projection0} has to be its backedge value. This
                // doesn't prevent scheduling {projection0} now, since anyways it
                // necessarily needs to be scheduled after the Phi.
                rt::dcheck!(Block::is_loop((*this).current_block));
                continue;
            }
            // {use} is not defined yet (and is not a special case), which means that
            // {projection0} has a use that comes before {binop}, and we thus can't fuse
            // binop with a branch to do a branch-if-overflow.
            return false;
        }
        Self::visit_projection(this, projection0_index);
        true
    }

    pub unsafe fn visit_constant(this: *mut Self, node: OpIndex) {
        // We must emit a NOP here because every live range needs a defining
        // instruction in the register allocator.
        let mut g = OperandGenerator::new(this);
        Self::emit_u32(
            this,
            ArchOpcode::ArchNop as u32,
            OperandGenerator::define_as_constant(&raw mut g, node),
            0,
            ptr::null_mut(),
        );
    }

    pub unsafe fn update_max_pushed_argument_count(this: *mut Self, count: usize) {
        *(*this).max_pushed_argument_count = count.max(*(*this).max_pushed_argument_count);
    }

    pub unsafe fn visit_call(
        this: *mut Self,
        node: OpIndex,
        exception_handler: *mut Block,
        effect_handlers: Vector<EffectHandler>,
    ) {
        let mut g = OperandGenerator::new(this);
        let call_op = (*this).base.cast::<CallOp>(V::from_op_index(node));
        let call_descriptor = (*(*call_op).descriptor).descriptor;
        let mode: SaveFPRegsMode = if CallDescriptor::needs_caller_saved_fp_registers(call_descriptor) {
            SaveFPRegsMode::Save
        } else {
            SaveFPRegsMode::Ignore
        };
        if CallDescriptor::needs_caller_saved_registers(call_descriptor) {
            Self::emit_u32(
                this,
                ArchOpcode::ArchSaveCallerRegisters as u32
                    | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                        mode as i32,
                    ),
                OperandGenerator::no_output(&raw mut g),
                0,
                ptr::null_mut(),
            );
        }
        let mut frame_state_descriptor: *mut FrameStateDescriptor = ptr::null_mut();
        if CallDescriptor::needs_frame_state(call_descriptor) {
            frame_state_descriptor = Self::get_frame_state_descriptor(this, CallOp::frame_state(call_op).value().base);
        }
        rt::local!(buffer = CallBuffer::construct(Self::zone(this), call_descriptor, frame_state_descriptor));
        let mut flags = CallDescriptor::flags(call_descriptor);
        // Compute InstructionOperands for inputs and outputs.
        // TODO(turbofan): on some architectures it's probably better to use
        // the code object in a register if there are multiple uses of it.
        // Improve constant pool and the heuristics in the register allocator
        // for where to emit constants.
        let mut call_buffer_flags =
            Flags::<u32, u32, u32>::with_mask(Self::CALL_CODE_IMMEDIATE | Self::CALL_ADDRESS_IMMEDIATE);
        if bitand_4(flags, CallDescriptorFlag::FixedTargetRegister).to_mask_type() != 0 {
            Flags::bitor_assign(&raw mut call_buffer_flags, Self::CALL_FIXED_TARGET_REGISTER);
        }
        Self::initialize_call_buffer(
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
        Self::emit_prepare_arguments(this, &raw mut (*buffer).pushed_nodes, call_descriptor, node);
        Self::update_max_pushed_argument_count(this, ZoneVector::size(&raw const (*buffer).pushed_nodes));
        if CallDescriptor::is_indirect_wasm_function_call(call_descriptor) {
            InstructionOperandVector::push_back(
                &raw mut (*buffer).instruction_args,
                &mut OperandGenerator::use_immediate64(
                    &raw mut g,
                    CallDescriptor::signature_hash(call_descriptor) as isize,
                ),
            );
        }
        if CallDescriptor::requires_entrypoint_tag_for_call(call_descriptor) {
            rt::dcheck!(!CallDescriptor::is_js_function_call(call_descriptor));
            InstructionOperandVector::push_back(
                &raw mut (*buffer).instruction_args,
                &mut OperandGenerator::temp_immediate(&raw mut g, CallDescriptor::shifted_tag(call_descriptor) as i32),
            );
        } else if CallDescriptor::is_js_function_call(call_descriptor) {
            // For JSFunctions we need to know the function's formal parameter count
            // used during code generation.
            let expected_parameter_count = CallDescriptor::expected_parameter_count(call_descriptor) as u32;
            InstructionOperandVector::push_back(
                &raw mut (*buffer).instruction_args,
                &mut OperandGenerator::temp_immediate(&raw mut g, expected_parameter_count as i32),
            );
        }
        // Pass label of exception handler block.
        let lazy_deopt_on_throw = *LazyDeoptOnThrow::value(&raw const (*(*call_op).descriptor).lazy_deopt_on_throw);
        if !exception_handler.is_null() {
            Flags::bitor_assign(&raw mut flags, CallDescriptorFlag::HasExceptionHandler);
            InstructionOperandVector::push_back(
                &raw mut (*buffer).instruction_args,
                &mut OperandGenerator::label(&raw mut g, exception_handler),
            );
        } else if lazy_deopt_on_throw {
            Flags::bitor_assign(&raw mut flags, CallDescriptorFlag::HasExceptionHandler);
            InstructionOperandVector::push_back(
                &raw mut (*buffer).instruction_args,
                &mut OperandGenerator::use_immediate(&raw mut g, LAZY_DEOPT_ON_THROW_SENTINEL),
            );
        }
        if !effect_handlers.empty() {
            Flags::bitor_assign(&raw mut flags, CallDescriptorFlag::HAS_EFFECT_HANDLER);
            for handler in rt::each(effect_handlers.begin(), effect_handlers.end()) {
                if !EffectHandler::is_switch(handler) {
                    InstructionOperandVector::push_back(
                        &raw mut (*buffer).instruction_args,
                        &mut OperandGenerator::label(&raw mut g, (*handler).block),
                    );
                    InstructionOperandVector::push_back(
                        &raw mut (*buffer).instruction_args,
                        &mut OperandGenerator::use_immediate(&raw mut g, (*handler).sig.base.index as i32),
                    );
                } else {
                    InstructionOperandVector::push_back(
                        &raw mut (*buffer).instruction_args,
                        &mut OperandGenerator::use_immediate(&raw mut g, 0),
                    );
                    InstructionOperandVector::push_back(
                        &raw mut (*buffer).instruction_args,
                        &mut OperandGenerator::use_immediate(&raw mut g, 0),
                    );
                }
                InstructionOperandVector::push_back(
                    &raw mut (*buffer).instruction_args,
                    &mut OperandGenerator::use_immediate(&raw mut g, (*handler).tag_and_kind.raw_value() as i32),
                );
            }
            InstructionOperandVector::push_back(
                &raw mut (*buffer).instruction_args,
                &mut OperandGenerator::use_immediate(&raw mut g, effect_handlers.size() as i32),
            );
        } else {
            // This bit had a different meaning before isel, so ensure that it is
            // cleared:
            <Flags<CallDescriptorFlag, u32>>::bitand_assign_flags(
                &raw mut flags,
                bitnot(CallDescriptorFlag::HAS_EFFECT_HANDLER),
            );
        }
        // Select the appropriate opcode based on the call type.
        let opcode: u32 = match CallDescriptor::kind(call_descriptor) {
            CallDescriptorKind::CallAddress => {
                let gp_param_count = CallDescriptor::gp_parameter_count(call_descriptor) as i32;
                let fp_param_count = CallDescriptor::fp_parameter_count(call_descriptor) as i32;
                // We store the param counts as a separate input because they need too
                // many bits to be encoded in the opcode.
                InstructionOperandVector::push_back(
                    &raw mut (*buffer).instruction_args,
                    &mut OperandGenerator::use_immediate(
                        &raw mut g,
                        (<BitField<i32, 0, 5>>::encode::<{ <BitField<i32, 0, 5>>::MAX }, { BIT_FIELD_SHIFT_0 }>(
                            gp_param_count,
                        ) | <BitField<i32, 5, 5>>::encode::<{ <BitField<i32, 5, 5>>::MAX }, { BIT_FIELD_SHIFT_5 }>(
                            fp_param_count,
                        )) as i32,
                    ),
                );
                encode_call_descriptor_flags(ArchOpcode::ArchCallCFunction as u32, flags)
            }
            CallDescriptorKind::CallCodeObject => {
                encode_call_descriptor_flags(ArchOpcode::ArchCallCodeObject as u32, flags)
            }
            CallDescriptorKind::CallJSFunction => {
                encode_call_descriptor_flags(ArchOpcode::ArchCallJSFunction as u32, flags)
            }
            // DCHECK(this->is_relocatable_wasm_constant(call_op.callee()));
            // DCHECK(!this->is_relocatable_wasm_constant(call_op.callee()));
            CallDescriptorKind::CallWasmCapiFunction
            | CallDescriptorKind::CallWasmFunction
            | CallDescriptorKind::CallWasmImportWrapper => {
                encode_call_descriptor_flags(ArchOpcode::ArchCallWasmFunction as u32, flags)
            }
            CallDescriptorKind::CallWasmFunctionIndirect => {
                encode_call_descriptor_flags(ArchOpcode::ArchCallWasmFunctionIndirect as u32, flags)
            }
            CallDescriptorKind::ResumeWasmContinuation => {
                // Should be called via Builtin::kWasmFXResume.
                unreachable!()
            }
            CallDescriptorKind::CallBuiltinPointer => {
                encode_call_descriptor_flags(ArchOpcode::ArchCallBuiltinPointer as u32, flags)
            }
        };
        // Emit the call instruction.
        let output_count = InstructionOperandVector::size(&raw const (*buffer).outputs);
        let outputs: *mut InstructionOperand = if output_count != 0 {
            InstructionOperandVector::front_mut(&raw mut (*buffer).outputs)
        } else {
            ptr::null_mut()
        };
        let call_instr = Self::emit_u32_usize(
            this,
            opcode,
            output_count,
            outputs,
            InstructionOperandVector::size(&raw const (*buffer).instruction_args),
            InstructionOperandVector::front_mut(&raw mut (*buffer).instruction_args),
            0,
            ptr::null_mut(),
        );
        if Self::instruction_selection_failed(this) {
            return;
        }
        Instruction::mark_as_call(call_instr);
        Self::emit_prepare_results(this, &raw mut (*buffer).output_nodes, call_descriptor, node);
        if CallDescriptor::needs_caller_saved_registers(call_descriptor) {
            Self::emit_u32(
                this,
                ArchOpcode::ArchRestoreCallerRegisters as u32
                    | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                        mode as i32,
                    ),
                OperandGenerator::no_output(&raw mut g),
                0,
                ptr::null_mut(),
            );
        }
    }

    pub unsafe fn visit_tail_call(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        let call_op = (*this).base.cast::<TailCallOp>(V::from_op_index(node));
        let caller = Linkage::get_incoming_descriptor(Self::linkage(this));
        let callee = (*(*call_op).descriptor).descriptor;
        rt::dcheck!(CallDescriptor::can_tail_call(caller, callee));
        let stack_param_delta = CallDescriptor::get_stack_parameter_delta(callee, caller);
        rt::local!(buffer = CallBuffer::construct(Self::zone(this), callee, ptr::null_mut()));
        // Compute InstructionOperands for inputs and outputs.
        let mut flags = Flags::<u32, u32, u32>::with_mask(Self::CALL_CODE_IMMEDIATE | Self::CALL_TAIL);
        if Self::is_tail_call_address_immediate(this) {
            Flags::bitor_assign(&raw mut flags, Self::CALL_ADDRESS_IMMEDIATE);
        }
        if bitand_4(CallDescriptor::flags(callee), CallDescriptorFlag::FixedTargetRegister).to_mask_type() != 0 {
            Flags::bitor_assign(&raw mut flags, Self::CALL_FIXED_TARGET_REGISTER);
        }
        Self::initialize_call_buffer(
            this,
            node,
            buffer,
            flags,
            TailCallOp::callee(call_op),
            OptionalOpIndex::nullopt(),
            TailCallOp::arguments(call_op),
            TailCallOp::outputs_rep(call_op).size() as i32,
            stack_param_delta,
        );
        if stack_param_delta > 0 {
            Self::update_max_pushed_argument_count(this, stack_param_delta as usize);
        }
        // Select the appropriate opcode based on the call type.
        let mut temps = InstructionOperandVector::new(Self::zone(this));
        let mut opcode: u32 = match CallDescriptor::kind(callee) {
            CallDescriptorKind::CallCodeObject => ArchOpcode::ArchTailCallCodeObject as u32,
            CallDescriptorKind::CallAddress => ArchOpcode::ArchTailCallAddress as u32,
            CallDescriptorKind::CallWasmFunction => ArchOpcode::ArchTailCallWasm as u32,
            CallDescriptorKind::CallWasmFunctionIndirect => ArchOpcode::ArchTailCallWasmIndirect as u32,
            _ => unreachable!(),
        };
        opcode = encode_call_descriptor_flags(opcode, CallDescriptor::flags(callee));
        Self::emit_u32(
            this,
            ArchOpcode::ArchPrepareTailCall as u32,
            OperandGenerator::no_output(&raw mut g),
            0,
            ptr::null_mut(),
        );
        if CallDescriptor::is_indirect_wasm_function_call(callee) {
            InstructionOperandVector::push_back(
                &raw mut (*buffer).instruction_args,
                &mut OperandGenerator::use_immediate64(&raw mut g, CallDescriptor::signature_hash(callee) as isize),
            );
        }
        if CallDescriptor::requires_entrypoint_tag_for_call(callee) {
            InstructionOperandVector::push_back(
                &raw mut (*buffer).instruction_args,
                &mut OperandGenerator::temp_immediate(&raw mut g, CallDescriptor::shifted_tag(callee) as i32),
            );
        }
        // Add an immediate operand carrying the callee's unpadded stack parameter
        // slot count. Backends that pad odd stack argument areas use this both to
        // check whether a padding slot is present and to zero that slot above the
        // parameters (and above any return address on the stack).
        let unpadded_stack_param_slots = CallDescriptor::get_offset_to_first_unused_stack_slot(callee).wrapping_sub(1);
        InstructionOperandVector::push_back(
            &raw mut (*buffer).instruction_args,
            &mut OperandGenerator::temp_immediate(&raw mut g, unpadded_stack_param_slots),
        );
        let first_unused_slot_offset = RETURN_ADDRESS_STACK_SLOT_COUNT.wrapping_add(stack_param_delta);
        InstructionOperandVector::push_back(
            &raw mut (*buffer).instruction_args,
            &mut OperandGenerator::temp_immediate(&raw mut g, first_unused_slot_offset),
        );
        // Emit the tailcall instruction.
        Self::emit_u32_usize(
            this,
            opcode,
            0,
            ptr::null_mut(),
            InstructionOperandVector::size(&raw const (*buffer).instruction_args),
            InstructionOperandVector::front_mut(&raw mut (*buffer).instruction_args),
            InstructionOperandVector::size(&raw const temps),
            if InstructionOperandVector::empty(&raw const temps) {
                ptr::null_mut()
            } else {
                InstructionOperandVector::front_mut(&raw mut temps)
            },
        );
    }

    pub unsafe fn visit_goto(this: *mut Self, target: *mut Block) {
        // jump to the next block.
        let mut g = OperandGenerator::new(this);
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::ArchJmp as u32,
            OperandGenerator::no_output(&raw mut g),
            OperandGenerator::label(&raw mut g, target),
            0,
            ptr::null_mut(),
        );
    }

    pub unsafe fn visit_return(this: *mut Self, node: OpIndex) {
        let ret_ = Operation::cast_mut::<ReturnOp>(Graph::get_mut(Self::schedule(this), node)) as *const ReturnOp;
        let mut g = OperandGenerator::new(this);
        let return_count = CallDescriptor::return_count(Linkage::get_incoming_descriptor(Self::linkage(this)));
        let input_count: i32 =
            if return_count == 0 { 1 } else { 1i32.wrapping_add(ReturnOp::return_values(ret_).size() as i32) };
        rt::dcheck!(input_count >= 1);
        let value_locations = Zone::allocate_array::<InstructionOperand>(Self::zone(this), input_count as usize);
        let pop_count = Graph::get_mut(Self::schedule(this), ReturnOp::pop_count(ret_).base) as *const Operation;
        if Operation::is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OP_MASK_T_VALUE_82 }>(pop_count)
            || Operation::is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OP_MASK_T_VALUE_4294967378 }>(pop_count)
        {
            *value_locations.add(0) =
                OperandGenerator::use_immediate_op_index(&raw mut g, ReturnOp::pop_count(ret_).base);
        } else {
            *value_locations.add(0) = OperandGenerator::use_register(&raw mut g, ReturnOp::pop_count(ret_).base);
        }
        for i in 0..return_count {
            let loc = Linkage::get_return_location(Self::linkage(this), i);
            *value_locations.add(i + 1) =
                OperandGenerator::use_location(&raw mut g, *ReturnOp::return_values(ret_).index(i), loc);
        }
        Self::emit_u32_usize(
            this,
            ArchOpcode::ArchRet as u32,
            0,
            ptr::null_mut(),
            input_count as usize,
            value_locations,
            0,
            ptr::null_mut(),
        );
    }

    pub unsafe fn visit_branch(this: *mut Self, branch_node: OpIndex, tbranch: *mut Block, fbranch: *mut Block) {
        let branch = (*this).base.cast::<BranchOp>(V::from_op_index(branch_node));
        Self::try_prepare_schedule_first_projection(this, BranchOp::condition(branch).base);
        let mut cont = FlagsContinuation::for_hinted_branch(FlagsCondition::NotEqual, tbranch, fbranch, (*branch).hint);
        Self::visit_word_compare_zero(this, branch_node, BranchOp::condition(branch).base, &raw mut cont);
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
    /// InstructionSelectorXXX::visit_word_compare_zero).
    /// try_prepare_schedule_first_projection is thus called from
    /// VisitDeoptimizeIf/VisitBranch and detects if the 1st
    /// projection could be scheduled now, and, if so, defines it.
    pub unsafe fn try_prepare_schedule_first_projection(this: *mut Self, maybe_projection: OpIndex) {
        // The DeoptimizeIf/Branch condition is not a projection.
        let projection = (*this)
            .base
            .try_cast::<ProjectionOp, { OperationT::<ProjectionOp>::OPCODE as u8 }>(V::from_op_index(maybe_projection));
        if projection.is_null() {
            return;
        }
        if (*projection).index != 1 {
            // The DeoptimizeIf/Branch isn't on the Projection[1]
            // (ie, not on the overflow bit of a BinopOverflow).
            return;
        }
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let node = ProjectionOp::input(projection).base;
        if !Self::in_current_block(this, node) {
            // The projection input is not in the current block, so it shouldn't be
            // emitted now, so we don't need to eagerly schedule its Projection[0].
            return;
        }
        let binop =
            (*this).base.try_cast::<OverflowCheckedBinopOp, { OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 }>(
                V::from_op_index(node),
            );
        let unop =
            (*this).base.try_cast::<OverflowCheckedUnaryOp, { OperationT::<OverflowCheckedUnaryOp>::OPCODE as u8 }>(
                V::from_op_index(node),
            );
        if binop.is_null() && unop.is_null() {
            return;
        }
        // DCHECK(binop->kind == OverflowCheckedBinopOp::Kind::SignedAdd || binop->kind ==
        //     OverflowCheckedBinopOp::Kind::SignedSub || binop->kind == OverflowCheckedBinopOp::Kind::SignedMul);
        // DCHECK_EQ(unop->kind, OverflowCheckedUnaryOp::Kind::Abs);
        if !binop.is_null() {}
        let result = Self::find_projection(this, node, 0);
        if !result.base.valid() || Self::is_defined(this, result.value()) {
            // No Projection(0), or it's already defined.
            return;
        }
        if !Self::in_current_block(this, result.value()) {
            // {result} wasn't planned to be scheduled in {current_block}. To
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
        let range = Self::turboshaft_uses(this, result.value());
        for use_ in rt::values(range.begin(), range.end()) {
            // DCHECK(!Is<MakeTupleOp>(use));
            if !Self::is_defined(this, use_)
                && Self::in_current_block(this, use_)
                && !(*this).base.is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(V::from_op_index(use_))
            {
                return;
            }
        }
        // Visiting the projection now. Note that this relies on the fact that
        // visit_projection doesn't Emit something: if it did, then we could be
        // Emitting something after a Branch, which is invalid (Branch can only
        // be at the end of a block, and the end of a block must always be a
        // block terminator). (remember that we emit operation in reverse order,
        // so because we are doing try_prepare_schedule_first_projection before
        // actually emitting the Branch, it would be after in the final
        // instruction sequence, not before)
        Self::visit_projection(this, result.value());
    }

    pub unsafe fn visit_deoptimize_if(this: *mut Self, node: OpIndex) {
        let deopt = (*this).base.cast::<DeoptimizeIfOp>(V::from_op_index(node));
        Self::try_prepare_schedule_first_projection(this, DeoptimizeIfOp::condition(deopt).base);
        let mut cont = FlagsContinuation::for_deoptimize(
            if (*deopt).negated { FlagsCondition::Equal } else { FlagsCondition::NotEqual },
            DeoptimizeParameters::reason((*deopt).parameters),
            node.id(),
            *DeoptimizeParameters::feedback((*deopt).parameters),
            DeoptimizeIfOp::frame_state(deopt),
        );
        Self::visit_word_compare_zero(this, node, DeoptimizeIfOp::condition(deopt).base, &raw mut cont);
    }

    pub unsafe fn visit_select(this: *mut Self, node: OpIndex) {
        let select = (*this).base.cast::<SelectOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_3 == 3);
        let mut cont = FlagsContinuation::for_select(
            FlagsCondition::NotEqual,
            node,
            SelectOp::vtrue(select).base,
            SelectOp::vfalse(select).base,
        );
        Self::visit_word_compare_zero(this, node, SelectOp::cond(select).base, &raw mut cont);
    }

    pub unsafe fn visit_wasm_trap(this: *mut Self, node: OpIndex) {
        let trap = (*this).base.cast::<WasmTrapOp>(V::from_op_index(node));
        let mut g = OperandGenerator::new(this);
        let mut input = OperandGenerator::temp_immediate(&raw mut g, (*trap).trap_id);
        Self::emit_u32_usize(
            this,
            ArchOpcode::ArchTrap as u32,
            0,
            ptr::null_mut(),
            1,
            &raw mut input,
            0,
            ptr::null_mut(),
        );
    }

    pub unsafe fn visit_trap_if(this: *mut Self, node: OpIndex) {
        let trap_if = (*this).base.cast::<TrapIfOp>(V::from_op_index(node));
        // FrameStates are only used for wasm traps inlined in JS. In that case the
        // trap node will be lowered (replaced) before instruction selection.
        // Therefore any trap_if node has only one input.
        rt::dcheck!((*trap_if).base.base.input_count == 1);
        let mut cont = FlagsContinuation::for_trap(
            if (*trap_if).negated { FlagsCondition::Equal } else { FlagsCondition::NotEqual },
            (*trap_if).trap_id,
        );
        Self::visit_word_compare_zero(this, node, TrapIfOp::condition(trap_if).base, &raw mut cont);
    }

    pub unsafe fn emit_identity(this: *mut Self, node: OpIndex) {
        Self::emit_identity_with_input(this, node, Operation::input((*this).base.get(V::from_op_index(node)), 0));
    }

    pub unsafe fn emit_identity_with_input(this: *mut Self, node: OpIndex, input: OpIndex) {
        Self::mark_as_used(this, input);
        Self::mark_as_defined(this, node);
        Self::set_rename(this, node, input);
    }

    pub unsafe fn visit_deoptimize(
        this: *mut Self,
        reason: DeoptimizeReason,
        node_id: u32,
        feedback: *const FeedbackSource,
        frame_state: OpIndex,
    ) {
        let mut args = InstructionOperandVector::new(Self::instruction_zone(this));
        Self::append_deoptimize_arguments(
            this,
            &raw mut args,
            reason,
            node_id,
            feedback,
            frame_state,
            DeoptimizeKind::Eager,
        );
        Self::emit_u32_usize(
            this,
            ArchOpcode::ArchDeoptimize as u32,
            0,
            ptr::null_mut(),
            InstructionOperandVector::size(&raw const args),
            InstructionOperandVector::front_mut(&raw mut args),
            0,
            ptr::null_mut(),
        );
    }

    pub unsafe fn visit_debug_break(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        Self::emit_u32(
            this,
            ArchOpcode::ArchDebugBreak as u32,
            OperandGenerator::no_output(&raw mut g),
            0,
            ptr::null_mut(),
        );
    }

    pub unsafe fn visit_unreachable(this: *mut Self, node: OpIndex) {
        let mut g = OperandGenerator::new(this);
        Self::emit_u32(
            this,
            ArchOpcode::ArchDebugBreak as u32,
            OperandGenerator::no_output(&raw mut g),
            0,
            ptr::null_mut(),
        );
    }

    pub unsafe fn visit_static_assert(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<StaticAssertOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let asserted = StaticAssertOp::condition(op).base;
        rt::object!(scope = UnparkedScopeIfNeeded::construct((*this).broker, true));
        rt::object!(os = StdoutStream::construct());
        print_operation(os as *mut ostream, (*this).base.get(V::from_op_index(asserted)));
        fatal!(c"Expected Turbofan static assert to hold, but got non-true input:\n  %s".as_ptr(), (*op).source)
    }

    pub unsafe fn visit_comment(this: *mut Self, node: OpIndex) {
        let comment =
            Operation::cast_mut::<CommentOp>(Graph::get_mut(Self::turboshaft_graph(this), node)) as *const CommentOp;
        let mut operand = InstructionSequence::add_immediate(
            Self::sequence(this),
            &Constant::new((*comment).message as usize as isize),
        )
        .base;
        Self::emit_u32_usize(
            this,
            ArchOpcode::ArchComment as u32,
            0,
            ptr::null_mut(),
            1,
            &raw mut operand,
            0,
            ptr::null_mut(),
        );
    }

    pub unsafe fn visit_pause(this: *mut Self, node: OpIndex) {
        Self::emit_u32_usize(
            this,
            ArchOpcode::ArchPause as u32,
            0,
            ptr::null_mut(),
            0,
            ptr::null_mut(),
            0,
            ptr::null_mut(),
        );
    }

    pub unsafe fn visit_retain(this: *mut Self, node: OpIndex) {
        let retain = (*this).base.cast::<RetainOp>(V::from_op_index(node));
        let mut g = OperandGenerator::new(this);
        rt::dcheck!(INPUT_COUNT_1 == 1);
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::ArchNop as u32,
            OperandGenerator::no_output(&raw mut g),
            OperandGenerator::use_any(&raw mut g, RetainOp::retained(retain).base),
            0,
            ptr::null_mut(),
        );
    }

    /// Visit the node for the control flow at the end of the block, generating
    /// code if necessary.
    pub unsafe fn visit_control(this: *mut Self, block: *const Block) {
        let op = Block::last_operation_mut(block, Self::schedule(this)) as *const Operation;
        let node = Graph::index(Self::schedule(this), op);
        let instruction_end = Instructions::size(&raw const (*this).instructions) as i32;
        match (*op).opcode {
            Opcode::Goto => {
                Self::visit_goto(this, (*Operation::cast::<GotoOp>(op)).destination);
            }
            Opcode::Return => {
                Self::visit_return(this, node);
            }
            Opcode::TailCall => {
                Self::visit_tail_call(this, node);
            }
            Opcode::Deoptimize => {
                let deoptimize = Operation::cast::<DeoptimizeOp>(op);
                Self::visit_deoptimize(
                    this,
                    DeoptimizeParameters::reason((*deoptimize).parameters),
                    node.id(),
                    DeoptimizeParameters::feedback((*deoptimize).parameters),
                    DeoptimizeOp::frame_state(deoptimize).base,
                );
            }
            Opcode::Branch => {
                let branch = Operation::cast::<BranchOp>(op);
                let tbranch = (*branch).if_true;
                let fbranch = (*branch).if_false;
                if tbranch == fbranch {
                    Self::visit_goto(this, tbranch);
                    // Cascade CCMP handled the branch.
                } else {
                    Self::visit_branch(this, node, tbranch, fbranch);
                }
            }
            Opcode::Switch => {
                let swtch = Operation::cast::<SwitchOp>(op);
                let mut min_value: i32 = i32::MAX;
                let mut max_value: i32 = i32::MIN;
                let mut cases = ZoneVector::<CaseInfo>::with_size_usize_zone_2((*swtch).cases.size(), Self::zone(this));
                let mut i: usize = 0;
                while i < (*swtch).cases.size() {
                    let c = (*swtch).cases.index(i) as *const SwitchOpCase;
                    *ZoneVector::index_mut(&raw mut cases, i) =
                        CaseInfo { value: (*c).value, order: 0, branch: (*c).destination };
                    if min_value > (*c).value {
                        min_value = (*c).value;
                    }
                    if max_value < (*c).value {
                        max_value = (*c).value;
                    }
                    i += 1;
                }
                let sw = SwitchInfo::new(&raw const cases, min_value, max_value, (*swtch).default_case);
                Self::visit_switch(this, node, &raw const sw);
                return;
            }
            Opcode::CheckException => {
                let check = Operation::cast::<CheckExceptionOp>(op);
                Self::visit_call(
                    this,
                    CheckExceptionOp::throwing_operation(check).base,
                    (*check).catch_block,
                    (*check).effect_handlers,
                );
                Self::visit_goto(this, (*check).didnt_throw_block);
                return;
            }
            Opcode::Unreachable => {
                Self::visit_unreachable(this, node);
                return;
            }
            Opcode::StaticAssert => {
                Self::visit_static_assert(this, node);
                return;
            }
            Opcode::WasmTrap => {
                Self::visit_wasm_trap(this, node);
                return;
            }
            _ => {
                rt::object!(string, op_string = Operation::to_string(op));
                printf(c"\x1b[31mNo ISEL support for: %s\x1b[m\n".as_ptr(), rt::va!(string::c_str_i8(op_string)));
                v8_fatal(c"Unexpected operation #%d:%s".as_ptr(), rt::va!(node.id(), string::c_str_i8(op_string)));
            }
        }
        if !matches!((*this).trace_turbo, EnableTraceTurboJson::DisableTraceTurboJson) {
            rt::dcheck!(node.valid());
            let instruction_start = Instructions::size(&raw const (*this).instructions) as i32;
            pair::assign_move(
                ZoneVector::index_mut(&raw mut (*this).instr_origins, node.id() as usize),
                &mut pair::with_u1(instruction_start, instruction_end),
            );
        }
    }

    /// Visit the node and generate code, if any.
    pub unsafe fn visit_node(this: *mut Self, node: OpIndex) {
        TickCounter::tick_and_maybe_enter_safepoint((*this).tick_counter);
        let op = (*this).base.get(V::from_op_index(node));
        match (*op).opcode {
            Opcode::Branch
            | Opcode::Goto
            | Opcode::Return
            | Opcode::TailCall
            | Opcode::Unreachable
            | Opcode::Deoptimize
            | Opcode::Switch
            | Opcode::CheckException
            | Opcode::WasmTrap => {
                // Those are already handled in visit_control.
                rt::dcheck!(Operation::is_block_terminator(op));
            }
            Opcode::Parameter => {
                // Parameters should always be scheduled to the first block.
                rt::dcheck!(Self::rpo_number(this, Self::block(this, Self::schedule(this), node)).to_int() == 0);
                let type_ = Linkage::get_parameter_type(
                    Self::linkage(this),
                    (*Operation::cast::<ParameterOp>(op)).parameter_index,
                );
                let mut rep = type_.representation();
                if representations::eq(
                    (*Operation::cast::<ParameterOp>(op)).rep.base,
                    RegisterRepresentation::compressed().base,
                ) {
                    rep = MachineRepresentation::Compressed;
                }
                Self::mark_as_representation_machine_representation_op_index(this, rep, node);
                Self::visit_parameter(this, node);
            }
            Opcode::Change => {
                let change = Operation::cast::<ChangeOp>(op);
                Self::mark_as_representation_machine_representation_op_index(
                    this,
                    (*change).to.base.machine_representation(),
                    node,
                );
                match (*change).kind {
                    ChangeOpKind::FloatConversion => {
                        if representations::eq((*change).from.base, RegisterRepresentation::float64().base) {
                            rt::dcheck!(representations::eq((*change).to.base, RegisterRepresentation::float32().base));
                            Self::visit_truncate_float64_to_float32(this, node);
                        } else {
                            rt::dcheck!(representations::eq(
                                (*change).from.base,
                                RegisterRepresentation::float32().base
                            ));
                            rt::dcheck!(representations::eq((*change).to.base, RegisterRepresentation::float64().base));
                            Self::visit_change_float32_to_float64(this, node);
                        }
                    }
                    ChangeOpKind::SignedFloatTruncateOverflowToMin
                    | ChangeOpKind::UnsignedFloatTruncateOverflowToMin => {
                        let is_signed = matches!((*change).kind, ChangeOpKind::SignedFloatTruncateOverflowToMin);
                        match multi_bool((*change).from, (*change).to, is_signed, (*change).assumption) {
                            194 | 66 => {
                                Self::visit_truncate_float32_to_int32(this, node);
                            }
                            130 | 2 => {
                                Self::visit_truncate_float32_to_uint32(this, node);
                            }
                            323 => {
                                Self::visit_change_float64_to_int32(this, node);
                            }
                            259 => {
                                Self::visit_change_float64_to_uint32(this, node);
                            }
                            195 => {
                                Self::visit_round_float64_to_int32(this, node);
                            }
                            3 | 131 => {
                                Self::visit_truncate_float64_to_uint32(this, node);
                            }
                            331 => {
                                Self::visit_change_float64_to_int64(this, node);
                            }
                            267 => {
                                Self::visit_change_float64_to_uint64(this, node);
                            }
                            203 | 75 => {
                                Self::visit_truncate_float64_to_int64(this, node);
                            }
                            139 | 11 => {
                                Self::visit_change_float64_to_uint64(this, node);
                            }
                            _ => {
                                // Invalid combination.
                                unreachable!();
                            }
                        }
                    }
                    ChangeOpKind::JSFloatTruncate => {
                        rt::dcheck!(representations::eq((*change).from.base, RegisterRepresentation::float64().base));
                        rt::dcheck!(representations::eq((*change).to.base, RegisterRepresentation::word32().base));
                        Self::visit_truncate_float64_to_word32(this, node);
                    }
                    ChangeOpKind::JSFloat16TruncateWithBitcast => {
                        rt::dcheck!(representations::eq(RegisterRepresentation::float64().base, (*change).from.base));
                        rt::dcheck!(representations::eq(RegisterRepresentation::word32().base, (*change).to.base));
                        Self::visit_truncate_float64_to_float16_raw_bits(this, node);
                    }
                    ChangeOpKind::JSFloat16ChangeWithBitcast => {
                        rt::dcheck!(representations::eq(RegisterRepresentation::word32().base, (*change).from.base));
                        rt::dcheck!(representations::eq(RegisterRepresentation::float64().base, (*change).to.base));
                        Self::visit_change_float16_raw_bits_to_float64(this, node);
                    }
                    ChangeOpKind::SignedToFloat => {
                        if representations::eq((*change).from.base, RegisterRepresentation::word32().base) {
                            if representations::eq((*change).to.base, RegisterRepresentation::float32().base) {
                                Self::visit_round_int32_to_float32(this, node);
                            } else {
                                rt::dcheck!(representations::eq(
                                    (*change).to.base,
                                    RegisterRepresentation::float64().base
                                ));
                                rt::dcheck!(matches!((*change).assumption, ChangeOpAssumption::NoAssumption));
                                Self::visit_change_int32_to_float64(this, node);
                            }
                        } else if representations::eq((*change).to.base, RegisterRepresentation::float32().base) {
                            Self::visit_round_int64_to_float32(this, node);
                            return;
                        } else if matches!((*change).assumption, ChangeOpAssumption::Reversible) {
                            Self::visit_change_int64_to_float64(this, node);
                            return;
                        } else {
                            Self::visit_round_int64_to_float64(this, node);
                            return;
                        }
                    }
                    ChangeOpKind::UnsignedToFloat => {
                        match multi::<
                            _,
                            _,
                            MultiSwitch<RegisterRepresentation>,
                            { MAX_VALUE },
                            MultiSwitch<RegisterRepresentation>,
                        >((*change).from, (*change).to)
                        {
                            16 => {
                                Self::visit_round_uint32_to_float32(this, node);
                            }
                            24 => {
                                Self::visit_change_uint32_to_float64(this, node);
                            }
                            17 => {
                                Self::visit_round_uint64_to_float32(this, node);
                            }
                            25 => {
                                Self::visit_round_uint64_to_float64(this, node);
                            }
                            _ => {
                                unreachable!();
                            }
                        }
                    }
                    ChangeOpKind::ExtractHighHalf => {
                        rt::dcheck!(representations::eq((*change).from.base, RegisterRepresentation::float64().base));
                        rt::dcheck!(representations::eq((*change).to.base, RegisterRepresentation::word32().base));
                        Self::visit_float64_extract_high_word32(this, node);
                    }
                    ChangeOpKind::ExtractLowHalf => {
                        rt::dcheck!(representations::eq((*change).from.base, RegisterRepresentation::float64().base));
                        rt::dcheck!(representations::eq((*change).to.base, RegisterRepresentation::word32().base));
                        Self::visit_float64_extract_low_word32(this, node);
                    }
                    ChangeOpKind::ZeroExtend => {
                        rt::dcheck!(representations::eq((*change).from.base, RegisterRepresentation::word32().base));
                        rt::dcheck!(representations::eq((*change).to.base, RegisterRepresentation::word64().base));
                        Self::visit_change_uint32_to_uint64(this, node);
                    }
                    ChangeOpKind::SignExtend => {
                        rt::dcheck!(representations::eq((*change).from.base, RegisterRepresentation::word32().base));
                        rt::dcheck!(representations::eq((*change).to.base, RegisterRepresentation::word64().base));
                        Self::visit_change_int32_to_int64(this, node);
                    }
                    ChangeOpKind::Truncate => {
                        rt::dcheck!(representations::eq((*change).from.base, RegisterRepresentation::word64().base));
                        rt::dcheck!(representations::eq((*change).to.base, RegisterRepresentation::word32().base));
                        Self::mark_as_word32(this, node);
                        Self::visit_truncate_int64_to_int32(this, node);
                    }
                    ChangeOpKind::Bitcast => {
                        match multi::<
                            _,
                            _,
                            MultiSwitch<RegisterRepresentation>,
                            { MAX_VALUE },
                            MultiSwitch<RegisterRepresentation>,
                        >((*change).from, (*change).to)
                        {
                            16 => {
                                Self::visit_bitcast_int32_to_float32(this, node);
                            }
                            25 => {
                                Self::visit_bitcast_int64_to_float64(this, node);
                            }
                            2 => {
                                Self::visit_bitcast_float32_to_int32(this, node);
                            }
                            11 => {
                                Self::visit_bitcast_float64_to_int64(this, node);
                            }
                            _ => {
                                unreachable!();
                            }
                        }
                    }
                }
            }
            Opcode::TryChange => {
                let try_change = Operation::cast::<TryChangeOp>(op);
                Self::mark_as_representation_machine_representation_op_index(
                    this,
                    (*try_change).to.base.base.machine_representation(),
                    node,
                );
                rt::dcheck!(matches!(
                    (*try_change).kind,
                    TryChangeOpKind::SignedFloatTruncateOverflowUndefined
                        | TryChangeOpKind::UnsignedFloatTruncateOverflowUndefined
                ));
                let is_signed = matches!((*try_change).kind, TryChangeOpKind::SignedFloatTruncateOverflowUndefined);
                match multi_2::<_, _, _, MultiSwitchIntegral<bool, 2>, { MAX_VALUE }, MultiSwitch<FloatRepresentation>>(
                    (*try_change).from,
                    (*try_change).to,
                    is_signed,
                ) {
                    75 => {
                        Self::visit_try_truncate_float64_to_int64(this, node);
                    }
                    11 => {
                        Self::visit_try_truncate_float64_to_uint64(this, node);
                    }
                    67 => {
                        Self::visit_try_truncate_float64_to_int32(this, node);
                    }
                    3 => {
                        Self::visit_try_truncate_float64_to_uint32(this, node);
                    }
                    74 => {
                        Self::visit_try_truncate_float32_to_int64(this, node);
                    }
                    10 => {
                        Self::visit_try_truncate_float32_to_uint64(this, node);
                    }
                    _ => {
                        unreachable!();
                    }
                }
            }
            Opcode::Constant => {
                let constant = Operation::cast::<ConstantOp>(op);
                match (*constant).kind {
                    ConstantOpKind::Word32
                    | ConstantOpKind::Word64
                    | ConstantOpKind::Smi
                    | ConstantOpKind::TaggedIndex
                    | ConstantOpKind::External => {}
                    ConstantOpKind::Float32 => {
                        Self::mark_as_float32(this, node);
                    }
                    ConstantOpKind::Float64 => {
                        Self::mark_as_float64(this, node);
                    }
                    ConstantOpKind::HeapObject | ConstantOpKind::TrustedHeapObject => {
                        Self::mark_as_tagged(this, node);
                    }
                    ConstantOpKind::CompressedHeapObject => {
                        Self::mark_as_compressed(this, node);
                    }
                    ConstantOpKind::Number => {
                        if !is_smi_double(Float64::get_scalar(&ConstantOp::number(constant))) {
                            Self::mark_as_tagged(this, node);
                        }
                    }
                    ConstantOpKind::RelocatableWasmCall
                    | ConstantOpKind::RelocatableWasmStubCall
                    | ConstantOpKind::RelocatableWasmCanonicalSignatureId
                    | ConstantOpKind::RelocatableWasmIndirectCallTarget
                    | ConstantOpKind::RelocatableWasmCodePointer => {}
                }
                Self::visit_constant(this, node);
            }
            Opcode::WordUnary => {
                let unop = Operation::cast::<WordUnaryOp>(op);
                if representations::eq((*unop).rep.base.base, WordRepresentation::word32().base.base) {
                    Self::mark_as_word32(this, node);
                    match (*unop).kind {
                        WordUnaryOpKind::ReverseBytes => {
                            Self::visit_word32_reverse_bytes(this, node);
                        }
                        WordUnaryOpKind::CountLeadingZeros => {
                            Self::visit_word32_clz(this, node);
                        }
                        WordUnaryOpKind::CountTrailingZeros => {
                            Self::visit_word32_ctz(this, node);
                        }
                        WordUnaryOpKind::PopCount => {
                            Self::visit_word32_popcnt(this, node);
                        }
                        WordUnaryOpKind::SignExtend8 => {
                            Self::visit_sign_extend_word8_to_int32(this, node);
                        }
                        WordUnaryOpKind::SignExtend16 => {
                            Self::visit_sign_extend_word16_to_int32(this, node);
                        }
                    }
                } else {
                    rt::dcheck!(representations::eq((*unop).rep.base.base, WordRepresentation::word64().base.base));
                    Self::mark_as_word64(this, node);
                    match (*unop).kind {
                        WordUnaryOpKind::ReverseBytes => {
                            Self::visit_word64_reverse_bytes(this, node);
                        }
                        WordUnaryOpKind::CountLeadingZeros => {
                            Self::visit_word64_clz(this, node);
                        }
                        WordUnaryOpKind::CountTrailingZeros => {
                            Self::visit_word64_ctz(this, node);
                        }
                        WordUnaryOpKind::PopCount => {
                            Self::visit_word64_popcnt(this, node);
                        }
                        WordUnaryOpKind::SignExtend8 => {
                            Self::visit_sign_extend_word8_to_int64(this, node);
                        }
                        WordUnaryOpKind::SignExtend16 => {
                            Self::visit_sign_extend_word16_to_int64(this, node);
                        }
                    }
                }
            }
            Opcode::WordBinop => {
                let binop = Operation::cast::<WordBinopOp>(op);
                if representations::eq((*binop).rep.base.base, WordRepresentation::word32().base.base) {
                    Self::mark_as_word32(this, node);
                    match (*binop).kind {
                        WordBinopOpKind::Add => {
                            Self::visit_int32_add(this, node);
                        }
                        WordBinopOpKind::Mul => {
                            Self::visit_int32_mul(this, node);
                        }
                        WordBinopOpKind::SignedMulOverflownBits => {
                            Self::visit_int32_mul_high(this, node);
                        }
                        WordBinopOpKind::UnsignedMulOverflownBits => {
                            Self::visit_uint32_mul_high(this, node);
                        }
                        WordBinopOpKind::BitwiseAnd => {
                            Self::visit_word32_and(this, node);
                        }
                        WordBinopOpKind::BitwiseOr => {
                            Self::visit_word32_or(this, node);
                        }
                        WordBinopOpKind::BitwiseXor => {
                            Self::visit_word32_xor(this, node);
                        }
                        WordBinopOpKind::Sub => {
                            Self::visit_int32_sub(this, node);
                        }
                        WordBinopOpKind::SignedDiv => {
                            Self::visit_int32_div(this, node);
                        }
                        WordBinopOpKind::UnsignedDiv => {
                            Self::visit_uint32_div(this, node);
                        }
                        WordBinopOpKind::SignedMod => {
                            Self::visit_int32_mod(this, node);
                        }
                        WordBinopOpKind::UnsignedMod => {
                            Self::visit_uint32_mod(this, node);
                        }
                    }
                } else {
                    rt::dcheck!(representations::eq((*binop).rep.base.base, WordRepresentation::word64().base.base));
                    Self::mark_as_word64(this, node);
                    match (*binop).kind {
                        WordBinopOpKind::Add => {
                            Self::visit_int64_add(this, node);
                        }
                        WordBinopOpKind::Mul => {
                            Self::visit_int64_mul(this, node);
                        }
                        WordBinopOpKind::SignedMulOverflownBits => {
                            Self::visit_int64_mul_high(this, node);
                        }
                        WordBinopOpKind::UnsignedMulOverflownBits => {
                            Self::visit_uint64_mul_high(this, node);
                        }
                        WordBinopOpKind::BitwiseAnd => {
                            Self::visit_word64_and(this, node);
                        }
                        WordBinopOpKind::BitwiseOr => {
                            Self::visit_word64_or(this, node);
                        }
                        WordBinopOpKind::BitwiseXor => {
                            Self::visit_word64_xor(this, node);
                        }
                        WordBinopOpKind::Sub => {
                            Self::visit_int64_sub(this, node);
                        }
                        WordBinopOpKind::SignedDiv => {
                            Self::visit_int64_div(this, node);
                        }
                        WordBinopOpKind::UnsignedDiv => {
                            Self::visit_uint64_div(this, node);
                        }
                        WordBinopOpKind::SignedMod => {
                            Self::visit_int64_mod(this, node);
                        }
                        WordBinopOpKind::UnsignedMod => {
                            Self::visit_uint64_mod(this, node);
                        }
                    }
                }
            }
            Opcode::FloatUnary => {
                let unop = Operation::cast::<FloatUnaryOp>(op);
                if representations::eq((*unop).rep.base.base, RegisterRepresentation::float32().base) {
                    Self::mark_as_float32(this, node);
                    match (*unop).kind {
                        FloatUnaryOpKind::Abs => {
                            Self::visit_float32_abs(this, node);
                        }
                        FloatUnaryOpKind::Negate => {
                            Self::visit_float32_neg(this, node);
                        }
                        FloatUnaryOpKind::RoundDown => {
                            Self::visit_float32_round_down(this, node);
                        }
                        FloatUnaryOpKind::RoundUp => {
                            Self::visit_float32_round_up(this, node);
                        }
                        FloatUnaryOpKind::RoundToZero => {
                            Self::visit_float32_round_truncate(this, node);
                        }
                        FloatUnaryOpKind::RoundTiesEven => {
                            Self::visit_float32_round_ties_even(this, node);
                        }
                        FloatUnaryOpKind::Sqrt => {
                            Self::visit_float32_sqrt(this, node);
                        }
                        // Those operations are only supported on 64 bit.
                        FloatUnaryOpKind::SilenceNaN
                        | FloatUnaryOpKind::Log
                        | FloatUnaryOpKind::Log2
                        | FloatUnaryOpKind::Log10
                        | FloatUnaryOpKind::Log1p
                        | FloatUnaryOpKind::Cbrt
                        | FloatUnaryOpKind::Exp
                        | FloatUnaryOpKind::Expm1
                        | FloatUnaryOpKind::Sin
                        | FloatUnaryOpKind::Cos
                        | FloatUnaryOpKind::Sinh
                        | FloatUnaryOpKind::Cosh
                        | FloatUnaryOpKind::Acos
                        | FloatUnaryOpKind::Asin
                        | FloatUnaryOpKind::Asinh
                        | FloatUnaryOpKind::Acosh
                        | FloatUnaryOpKind::Tan
                        | FloatUnaryOpKind::Tanh
                        | FloatUnaryOpKind::Atan
                        | FloatUnaryOpKind::Atanh => {
                            unreachable!();
                        }
                    }
                } else {
                    rt::dcheck!(representations::eq((*unop).rep.base.base, RegisterRepresentation::float64().base));
                    Self::mark_as_float64(this, node);
                    match (*unop).kind {
                        FloatUnaryOpKind::Abs => {
                            Self::visit_float64_abs(this, node);
                        }
                        FloatUnaryOpKind::Negate => {
                            Self::visit_float64_neg(this, node);
                        }
                        FloatUnaryOpKind::SilenceNaN => {
                            Self::visit_float64_silence_nan(this, node);
                        }
                        FloatUnaryOpKind::RoundDown => {
                            Self::visit_float64_round_down(this, node);
                        }
                        FloatUnaryOpKind::RoundUp => {
                            Self::visit_float64_round_up(this, node);
                        }
                        FloatUnaryOpKind::RoundToZero => {
                            Self::visit_float64_round_truncate(this, node);
                        }
                        FloatUnaryOpKind::RoundTiesEven => {
                            Self::visit_float64_round_ties_even(this, node);
                        }
                        FloatUnaryOpKind::Log => {
                            Self::visit_float64_log(this, node);
                        }
                        FloatUnaryOpKind::Log2 => {
                            Self::visit_float64_log2(this, node);
                        }
                        FloatUnaryOpKind::Log10 => {
                            Self::visit_float64_log10(this, node);
                        }
                        FloatUnaryOpKind::Log1p => {
                            Self::visit_float64_log1p(this, node);
                        }
                        FloatUnaryOpKind::Sqrt => {
                            Self::visit_float64_sqrt(this, node);
                        }
                        FloatUnaryOpKind::Cbrt => {
                            Self::visit_float64_cbrt(this, node);
                        }
                        FloatUnaryOpKind::Exp => {
                            Self::visit_float64_exp(this, node);
                        }
                        FloatUnaryOpKind::Expm1 => {
                            Self::visit_float64_expm1(this, node);
                        }
                        FloatUnaryOpKind::Sin => {
                            Self::visit_float64_sin(this, node);
                        }
                        FloatUnaryOpKind::Cos => {
                            Self::visit_float64_cos(this, node);
                        }
                        FloatUnaryOpKind::Sinh => {
                            Self::visit_float64_sinh(this, node);
                        }
                        FloatUnaryOpKind::Cosh => {
                            Self::visit_float64_cosh(this, node);
                        }
                        FloatUnaryOpKind::Acos => {
                            Self::visit_float64_acos(this, node);
                        }
                        FloatUnaryOpKind::Asin => {
                            Self::visit_float64_asin(this, node);
                        }
                        FloatUnaryOpKind::Asinh => {
                            Self::visit_float64_asinh(this, node);
                        }
                        FloatUnaryOpKind::Acosh => {
                            Self::visit_float64_acosh(this, node);
                        }
                        FloatUnaryOpKind::Tan => {
                            Self::visit_float64_tan(this, node);
                        }
                        FloatUnaryOpKind::Tanh => {
                            Self::visit_float64_tanh(this, node);
                        }
                        FloatUnaryOpKind::Atan => {
                            Self::visit_float64_atan(this, node);
                        }
                        FloatUnaryOpKind::Atanh => {
                            Self::visit_float64_atanh(this, node);
                        }
                    }
                }
            }
            Opcode::FloatBinop => {
                let binop = Operation::cast::<FloatBinopOp>(op);
                if representations::eq((*binop).rep.base.base, RegisterRepresentation::float32().base) {
                    Self::mark_as_float32(this, node);
                    match (*binop).kind {
                        FloatBinopOpKind::Add => {
                            Self::visit_float32_add(this, node);
                        }
                        FloatBinopOpKind::Sub => {
                            Self::visit_float32_sub(this, node);
                        }
                        FloatBinopOpKind::Mul => {
                            Self::visit_float32_mul(this, node);
                        }
                        FloatBinopOpKind::Div => {
                            Self::visit_float32_div(this, node);
                        }
                        FloatBinopOpKind::Min => {
                            Self::visit_float32_min(this, node);
                        }
                        FloatBinopOpKind::Max => {
                            Self::visit_float32_max(this, node);
                        }
                        FloatBinopOpKind::Mod | FloatBinopOpKind::Power | FloatBinopOpKind::Atan2 => {
                            unreachable!();
                        }
                    }
                } else {
                    rt::dcheck!(representations::eq((*binop).rep.base.base, RegisterRepresentation::float64().base));
                    Self::mark_as_float64(this, node);
                    match (*binop).kind {
                        FloatBinopOpKind::Add => {
                            Self::visit_float64_add(this, node);
                        }
                        FloatBinopOpKind::Sub => {
                            Self::visit_float64_sub(this, node);
                        }
                        FloatBinopOpKind::Mul => {
                            Self::visit_float64_mul(this, node);
                        }
                        FloatBinopOpKind::Div => {
                            Self::visit_float64_div(this, node);
                        }
                        FloatBinopOpKind::Mod => {
                            Self::visit_float64_mod(this, node);
                        }
                        FloatBinopOpKind::Min => {
                            Self::visit_float64_min(this, node);
                        }
                        FloatBinopOpKind::Max => {
                            Self::visit_float64_max(this, node);
                        }
                        FloatBinopOpKind::Power => {
                            Self::visit_float64_pow(this, node);
                        }
                        FloatBinopOpKind::Atan2 => {
                            Self::visit_float64_atan2(this, node);
                        }
                    }
                }
            }
            Opcode::Word64AddSub128Binop => {
                let wideop = Operation::cast::<Word64AddSub128BinopOp>(op);
                Self::mark_pair_projections_as_word64(this, node);
                match (*wideop).kind {
                    Word64AddSub128BinopOpKind::Add => {
                        Self::visit_uint64_add128(this, node);
                    }
                    Word64AddSub128BinopOpKind::Sub => {
                        Self::visit_uint64_sub128(this, node);
                    }
                }
            }
            Opcode::Word64Add3 => {
                Self::mark_pair_projections_as_word64(this, node);
                Self::visit_uint64_add3_with_carry(this, node);
            }
            Opcode::Word64MulWide => {
                let wideop = Operation::cast::<Word64MulWideOp>(op);
                Self::mark_pair_projections_as_word64(this, node);
                match (*wideop).kind {
                    Word64MulWideOpKind::Signed => {
                        Self::visit_word64_mul_wide(this, node, true);
                    }
                    Word64MulWideOpKind::Unsigned => {
                        Self::visit_word64_mul_wide(this, node, false);
                    }
                }
            }
            Opcode::OverflowCheckedBinop => {
                let binop = Operation::cast::<OverflowCheckedBinopOp>(op);
                if representations::eq((*binop).rep.base.base, WordRepresentation::word32().base.base) {
                    Self::mark_as_word32(this, node);
                    match (*binop).kind {
                        OverflowCheckedBinopOpKind::SignedAdd => {
                            Self::visit_int32_add_with_overflow(this, node);
                        }
                        OverflowCheckedBinopOpKind::SignedMul => {
                            Self::visit_int32_mul_with_overflow(this, node);
                        }
                        OverflowCheckedBinopOpKind::SignedSub => {
                            Self::visit_int32_sub_with_overflow(this, node);
                        }
                    }
                } else {
                    rt::dcheck!(representations::eq((*binop).rep.base.base, WordRepresentation::word64().base.base));
                    Self::mark_as_word64(this, node);
                    match (*binop).kind {
                        OverflowCheckedBinopOpKind::SignedAdd => {
                            Self::visit_int64_add_with_overflow(this, node);
                        }
                        OverflowCheckedBinopOpKind::SignedMul => {
                            Self::visit_int64_mul_with_overflow(this, node);
                        }
                        OverflowCheckedBinopOpKind::SignedSub => {
                            Self::visit_int64_sub_with_overflow(this, node);
                        }
                    }
                }
            }
            Opcode::OverflowCheckedUnary => {
                let unop = Operation::cast::<OverflowCheckedUnaryOp>(op);
                if representations::eq((*unop).rep.base.base, WordRepresentation::word32().base.base) {
                    Self::mark_as_word32(this, node);
                    match (*unop).kind {
                        OverflowCheckedUnaryOpKind::Abs => {
                            Self::visit_int32_abs_with_overflow(this, node);
                        }
                    }
                } else {
                    rt::dcheck!(representations::eq((*unop).rep.base.base, WordRepresentation::word64().base.base));
                    Self::mark_as_word64(this, node);
                    match (*unop).kind {
                        OverflowCheckedUnaryOpKind::Abs => {
                            Self::visit_int64_abs_with_overflow(this, node);
                        }
                    }
                }
            }
            Opcode::Shift => {
                let shift = Operation::cast::<ShiftOp>(op);
                if representations::eq((*shift).rep.base.base, RegisterRepresentation::word32().base) {
                    Self::mark_as_word32(this, node);
                    match (*shift).kind {
                        ShiftOpKind::ShiftRightArithmeticShiftOutZeros | ShiftOpKind::ShiftRightArithmetic => {
                            Self::visit_word32_sar(this, node);
                        }
                        ShiftOpKind::ShiftRightLogical => {
                            Self::visit_word32_shr(this, node);
                        }
                        ShiftOpKind::ShiftLeft => {
                            Self::visit_word32_shl(this, node);
                        }
                        ShiftOpKind::RotateRight => {
                            Self::visit_word32_ror(this, node);
                        }
                        ShiftOpKind::RotateLeft => {
                            Self::visit_word32_rol(this, node);
                        }
                    }
                } else {
                    rt::dcheck!(representations::eq((*shift).rep.base.base, RegisterRepresentation::word64().base));
                    Self::mark_as_word64(this, node);
                    match (*shift).kind {
                        ShiftOpKind::ShiftRightArithmeticShiftOutZeros | ShiftOpKind::ShiftRightArithmetic => {
                            Self::visit_word64_sar(this, node);
                        }
                        ShiftOpKind::ShiftRightLogical => {
                            Self::visit_word64_shr(this, node);
                        }
                        ShiftOpKind::ShiftLeft => {
                            Self::visit_word64_shl(this, node);
                        }
                        ShiftOpKind::RotateRight => {
                            Self::visit_word64_ror(this, node);
                        }
                        ShiftOpKind::RotateLeft => {
                            Self::visit_word64_rol(this, node);
                        }
                    }
                }
            }
            Opcode::Call => {
                // Process the call at `DidntThrow`, when we know if exceptions are caught
                // or not.
            }
            Opcode::DidntThrow => {
                if Block::begin((*this).current_block).eq(node) {
                    rt::dcheck!(Block::predecessor_count((*this).current_block) == 1);
                // DCHECK(current_block->last_predecessor() ->last_operation(*this->turboshaft_graph()) .Is<CheckExceptionOp>());
                // In this case, the Call has been generated at the `CheckException`
                // already.
                } else {
                    Self::visit_call(
                        this,
                        DidntThrowOp::throwing_operation(Operation::cast::<DidntThrowOp>(op)),
                        ptr::null_mut(),
                        Vector::new(),
                    );
                }
                Self::emit_identity(this, node);
            }
            Opcode::FrameConstant => {
                let constant = Operation::cast::<FrameConstantOp>(op);
                let mut g = OperandGenerator::new(this);
                match (*constant).kind {
                    FrameConstantOpKind::StackCheckOffset => {
                        Self::emit_u32(
                            this,
                            ArchOpcode::ArchStackCheckOffset as u32,
                            OperandGenerator::define_as_register(&raw mut g, node),
                            0,
                            ptr::null_mut(),
                        );
                    }
                    FrameConstantOpKind::FramePointer => {
                        Self::emit_u32(
                            this,
                            ArchOpcode::ArchFramePointer as u32,
                            OperandGenerator::define_as_register(&raw mut g, node),
                            0,
                            ptr::null_mut(),
                        );
                    }
                    FrameConstantOpKind::ParentFramePointer => {
                        Self::emit_u32(
                            this,
                            ArchOpcode::ArchParentFramePointer as u32,
                            OperandGenerator::define_as_register(&raw mut g, node),
                            0,
                            ptr::null_mut(),
                        );
                    }
                }
            }
            Opcode::StackPointerGreaterThan => {
                Self::visit_stack_pointer_greater_than(this, node);
            }
            Opcode::Comparison => {
                let comparison = Operation::cast::<ComparisonOp>(op);
                match multi::<
                    _,
                    _,
                    MultiSwitch<RegisterRepresentation>,
                    { MultiSwitchIntegral::<ComparisonOpKind, 8>::MAX_VALUE },
                    MultiSwitchIntegral<ComparisonOpKind, 8>,
                >((*comparison).kind, (*comparison).rep)
                {
                    0 => {
                        Self::visit_word32_equal(this, node);
                    }
                    8 => {
                        Self::visit_word64_equal(this, node);
                    }
                    16 => {
                        Self::visit_float32_equal(this, node);
                    }
                    24 => {
                        Self::visit_float64_equal(this, node);
                    }
                    32 => {
                        Self::visit_word32_equal(this, node);
                    }
                    1 => {
                        Self::visit_int32_less_than(this, node);
                    }
                    9 => {
                        Self::visit_int64_less_than(this, node);
                    }
                    17 => {
                        Self::visit_float32_less_than(this, node);
                    }
                    25 => {
                        Self::visit_float64_less_than(this, node);
                    }
                    2 => {
                        Self::visit_int32_less_than_or_equal(this, node);
                    }
                    10 => {
                        Self::visit_int64_less_than_or_equal(this, node);
                    }
                    18 => {
                        Self::visit_float32_less_than_or_equal(this, node);
                    }
                    26 => {
                        Self::visit_float64_less_than_or_equal(this, node);
                    }
                    3 => {
                        Self::visit_uint32_less_than(this, node);
                    }
                    11 => {
                        Self::visit_uint64_less_than(this, node);
                    }
                    4 => {
                        Self::visit_uint32_less_than_or_equal(this, node);
                    }
                    12 => {
                        Self::visit_uint64_less_than_or_equal(this, node);
                    }
                    _ => {
                        unreachable!();
                    }
                }
            }
            Opcode::Load => {
                let load = Operation::cast::<LoadOp>(op);
                let loaded_type = LoadOp::machine_type(load);
                Self::mark_as_representation_machine_representation_op_index(this, loaded_type.representation(), node);
                if (*load).kind.maybe_unaligned_bit() {
                    rt::dcheck!(!(*load).kind.with_trap_handler());
                    rt::dcheck!(!(*load).kind.is_atomic());
                    if matches!(loaded_type.representation(), MachineRepresentation::Word8)
                        || Self::alignment_requirements().is_unaligned_load_supported(loaded_type.representation())
                    {
                        Self::visit_load(this, node);
                        return;
                    } else {
                        Self::visit_unaligned_load(this, node);
                        return;
                    }
                } else if (*load).kind.is_atomic() {
                    if representations::eq((*load).result_rep.base, RegisterRepresentation::word32().base) {
                        Self::visit_word32_atomic_load(this, node);
                        return;
                    } else if representations::eq((*load).result_rep.base, RegisterRepresentation::word64().base) {
                        Self::visit_word64_atomic_load(this, node);
                        return;
                    } else if representations::eq((*load).result_rep.base, RegisterRepresentation::tagged().base)
                        || representations::eq((*load).result_rep.base, RegisterRepresentation::compressed().base)
                    {
                        if TAGGED_SIZE == 4 {
                            Self::visit_word32_atomic_load(this, node);
                        } else {
                            Self::visit_word64_atomic_load(this, node);
                        }
                        return;
                    }
                } else if (*load).kind.with_trap_handler() {
                    rt::dcheck!(!(*load).kind.maybe_unaligned_bit());
                    Self::visit_trapping_load(this, node);
                    return;
                } else {
                    Self::visit_load(this, node);
                    return;
                }
                unreachable!();
            }
            Opcode::LoadTrustedPointer => {
                Self::mark_as_tagged(this, node);
                Self::visit_load_trusted_pointer(this, node);
            }
            Opcode::Store => {
                let store = Operation::cast::<StoreOp>(op);
                let mut rep = (*store).stored_rep.to_machine_type().representation();
                if (*store).kind.maybe_unaligned_bit() {
                    rt::dcheck!(!(*store).kind.with_trap_handler());
                    rt::dcheck!(matches!((*store).write_barrier, WriteBarrierKind::NoWriteBarrier));
                    if matches!(rep, MachineRepresentation::Word8)
                        || Self::alignment_requirements().is_unaligned_store_supported(rep)
                    {
                        Self::visit_store(this, node);
                    } else {
                        Self::visit_unaligned_store(this, node);
                    }
                } else if (*store).kind.is_atomic() {
                    if (*store).stored_rep.size_in_bytes() == 8 {
                        Self::visit_word64_atomic_store(this, node);
                        return;
                    } else {
                        rt::dcheck!((*store).stored_rep.size_in_bytes() <= 4);
                        Self::visit_word32_atomic_store(this, node);
                        return;
                    }
                } else if (*store).kind.with_trap_handler() {
                    rt::dcheck!(!(*store).kind.maybe_unaligned_bit());
                    Self::visit_trapping_store(this, node);
                    return;
                } else {
                    Self::visit_store(this, node);
                    return;
                }
            }
            Opcode::TaggedBitcast => {
                let cast = Operation::cast::<TaggedBitcastOp>(op);
                match multi::<
                    _,
                    _,
                    MultiSwitch<RegisterRepresentation>,
                    { MAX_VALUE },
                    MultiSwitch<RegisterRepresentation>,
                >((*cast).from, (*cast).to)
                {
                    4 => {
                        Self::mark_as_word32(this, node);
                        rt::dcheck!(matches!((*cast).kind, TaggedBitcastOpKind::Smi));
                        rt::dcheck!(smi_values_are31_bits());
                        Self::visit_bitcast_smi_to_word(this, node);
                    }
                    12 => {
                        Self::mark_as_word64(this, node);
                        Self::visit_bitcast_tagged_to_word(this, node);
                    }
                    32 | 33 => {
                        if matches!((*cast).kind, TaggedBitcastOpKind::Smi) {
                            rt::dcheck!(representations::eq(
                                (*cast).from.base,
                                RegisterRepresentation::word_ptr().base
                            ));
                            Self::mark_as_representation_machine_representation_op_index(
                                this,
                                MachineRepresentation::TaggedSigned,
                                node,
                            );
                            Self::emit_identity(this, node);
                        } else {
                            Self::mark_as_tagged(this, node);
                            Self::visit_bitcast_word_to_tagged(this, node);
                        }
                    }
                    5 => {
                        Self::mark_as_word32(this, node);
                        if matches!((*cast).kind, TaggedBitcastOpKind::Smi) {
                            Self::visit_bitcast_smi_to_word(this, node);
                        } else {
                            Self::visit_bitcast_tagged_to_word(this, node);
                        }
                    }
                    _ => {
                        unimplemented!();
                    }
                }
            }
            Opcode::Phi => {
                Self::mark_as_representation(this, (*Operation::cast::<PhiOp>(op)).rep, node);
                Self::visit_phi(this, node);
            }
            Opcode::Projection => {
                Self::visit_projection(this, node);
            }
            Opcode::DeoptimizeIf => {
                Self::visit_deoptimize_if(this, node);
            }
            Opcode::TrapIf => {
                Self::visit_trap_if(this, node);
            }
            Opcode::WasmFXArgBuffer => {
                Self::visit_wasm_fx_arg_buffer(this, node);
            }
            Opcode::CatchBlockBegin => {
                Self::mark_as_tagged(this, node);
                Self::visit_if_exception(this, node);
            }
            Opcode::Retain => {
                Self::visit_retain(this, node);
            }
            Opcode::OsrValue => {
                Self::mark_as_tagged(this, node);
                Self::visit_osr_value(this, node);
            }
            Opcode::StackSlot => {
                Self::visit_stack_slot(this, node);
            }
            Opcode::FrameState => {
                // FrameState is covered as part of calls.
                unreachable!();
            }
            Opcode::LoadRootRegister => {
                Self::visit_load_root_register(this, node);
            }
            Opcode::AssumeMap => {
                // AssumeMap is used as a hint for optimization phases but does not
                // produce any code.
            }
            Opcode::DebugBreak => {
                Self::visit_debug_break(this, node);
            }
            Opcode::AbortCSADcheck => {
                Self::visit_abort_csa_dcheck(this, node);
            }
            Opcode::Select => {
                let select = Operation::cast::<SelectOp>(op);
                // If there is a Select, then it should only be one that is supported by
                // the machine, and it should be meant to be implementation with cmove.
                rt::dcheck!(matches!((*select).implem, SelectOpImplementation::ForceCMove));
                Self::mark_as_representation(this, (*select).rep, node);
                Self::visit_select(this, node);
            }
            Opcode::Word32PairBinop => {
                let binop = Operation::cast::<Word32PairBinopOp>(op);
                Self::mark_pair_projections_as_word32(this, node);
                match (*binop).kind {
                    Word32PairBinopOpKind::Add => {
                        Self::visit_int32_pair_add(this, node);
                    }
                    Word32PairBinopOpKind::Sub => {
                        Self::visit_int32_pair_sub(this, node);
                    }
                    Word32PairBinopOpKind::Mul => {
                        Self::visit_int32_pair_mul(this, node);
                    }
                    Word32PairBinopOpKind::ShiftLeft => {
                        Self::visit_word32_pair_shl(this, node);
                    }
                    Word32PairBinopOpKind::ShiftRightLogical => {
                        Self::visit_word32_pair_shr(this, node);
                    }
                    Word32PairBinopOpKind::ShiftRightArithmetic => {
                        Self::visit_word32_pair_sar(this, node);
                    }
                }
            }
            Opcode::AtomicWord32Pair => {
                let atomic_op = Operation::cast::<AtomicWord32PairOp>(op);
                if !matches!((*atomic_op).kind, AtomicWord32PairOpKind::Store) {
                    Self::mark_pair_projections_as_word32(this, node);
                }
                match (*atomic_op).kind {
                    AtomicWord32PairOpKind::Add => {
                        Self::visit_word32_atomic_pair_add(this, node);
                    }
                    AtomicWord32PairOpKind::And => {
                        Self::visit_word32_atomic_pair_and(this, node);
                    }
                    AtomicWord32PairOpKind::CompareExchange => {
                        Self::visit_word32_atomic_pair_compare_exchange(this, node);
                    }
                    AtomicWord32PairOpKind::Exchange => {
                        Self::visit_word32_atomic_pair_exchange(this, node);
                    }
                    AtomicWord32PairOpKind::Load => {
                        Self::visit_word32_atomic_pair_load(this, node);
                    }
                    AtomicWord32PairOpKind::Or => {
                        Self::visit_word32_atomic_pair_or(this, node);
                    }
                    AtomicWord32PairOpKind::Sub => {
                        Self::visit_word32_atomic_pair_sub(this, node);
                    }
                    AtomicWord32PairOpKind::Xor => {
                        Self::visit_word32_atomic_pair_xor(this, node);
                    }
                    AtomicWord32PairOpKind::Store => {
                        Self::visit_word32_atomic_pair_store(this, node);
                    }
                }
            }
            Opcode::BitcastWord32PairToFloat64 => {
                Self::mark_as_float64(this, node);
                Self::visit_bitcast_word32_pair_to_float64(this, node);
            }
            Opcode::AtomicRMW => {
                let atomic_op = Operation::cast::<AtomicRMWOp>(op);
                Self::mark_as_representation(this, (*atomic_op).memory_rep.to_register_representation(), node);
                if representations::eq((*atomic_op).in_out_rep.base, RegisterRepresentation::word32().base) {
                    match (*atomic_op).bin_op {
                        AtomicRMWOpBinOp::Add => {
                            Self::visit_word32_atomic_add(this, node);
                        }
                        AtomicRMWOpBinOp::Sub => {
                            Self::visit_word32_atomic_sub(this, node);
                        }
                        AtomicRMWOpBinOp::And => {
                            Self::visit_word32_atomic_and(this, node);
                        }
                        AtomicRMWOpBinOp::Or => {
                            Self::visit_word32_atomic_or(this, node);
                        }
                        AtomicRMWOpBinOp::Xor => {
                            Self::visit_word32_atomic_xor(this, node);
                        }
                        AtomicRMWOpBinOp::Exchange => {
                            Self::visit_word32_atomic_exchange(this, node);
                        }
                        AtomicRMWOpBinOp::CompareExchange => {
                            Self::visit_word32_atomic_compare_exchange(this, node);
                        }
                    }
                } else if representations::eq((*atomic_op).in_out_rep.base, RegisterRepresentation::word64().base) {
                    match (*atomic_op).bin_op {
                        AtomicRMWOpBinOp::Add => {
                            Self::visit_word64_atomic_add(this, node);
                            return;
                        }
                        AtomicRMWOpBinOp::Sub => {
                            Self::visit_word64_atomic_sub(this, node);
                            return;
                        }
                        AtomicRMWOpBinOp::And => {
                            Self::visit_word64_atomic_and(this, node);
                            return;
                        }
                        AtomicRMWOpBinOp::Or => {
                            Self::visit_word64_atomic_or(this, node);
                            return;
                        }
                        AtomicRMWOpBinOp::Xor => {
                            Self::visit_word64_atomic_xor(this, node);
                            return;
                        }
                        AtomicRMWOpBinOp::Exchange => {
                            Self::visit_word64_atomic_exchange(this, node);
                            return;
                        }
                        AtomicRMWOpBinOp::CompareExchange => {
                            Self::visit_word64_atomic_compare_exchange(this, node);
                            return;
                        }
                    }
                } else {
                    let _cmp =
                        cmp_eq_impl_register_representation((*atomic_op).in_out_rep, RegisterRepresentation::tagged());
                    rt::check!(_cmp, v8_fatal, c"atomic_op.in_out_rep == Rep::Tagged()");
                    if matches!((*atomic_op).bin_op, AtomicRMWOpBinOp::Exchange) {
                        Self::visit_tagged_atomic_exchange(this, node);
                        return;
                    }
                    let _cmp = cmp_eq_impl_bin_op((*atomic_op).bin_op, AtomicRMWOpBinOp::CompareExchange);
                    rt::check!(_cmp, v8_fatal, c"atomic_op.bin_op == AtomicRMWOp::BinOp::kCompareExchange");
                    Self::visit_tagged_atomic_compare_exchange(this, node);
                    return;
                }
            }
            Opcode::MemoryBarrier => {
                Self::visit_memory_barrier(this, node);
            }
            Opcode::Pause => {
                Self::visit_pause(this, node);
            }
            Opcode::Comment => {
                Self::visit_comment(this, node);
            }
            Opcode::Simd128Constant => {
                let constant = Operation::cast::<Simd128ConstantOp>(op);
                Self::mark_as_simd128(this, node);
                if Simd128ConstantOp::is_zero(constant) {
                    Self::visit_s128_zero(this, node);
                    return;
                }
                Self::visit_s128_const(this, node);
            }
            Opcode::Simd128Unary => {
                let unary = Operation::cast::<Simd128UnaryOp>(op);
                Self::mark_as_simd128(this, node);
                match (*unary).kind {
                    Simd128UnaryOpKind::S128Not => {
                        Self::visit_s128_not(this, node);
                    }
                    Simd128UnaryOpKind::F32x4DemoteF64x2Zero => {
                        Self::visit_f32x4_demote_f64x2_zero(this, node);
                    }
                    Simd128UnaryOpKind::F64x2PromoteLowF32x4 => {
                        Self::visit_f64x2_promote_low_f32x4(this, node);
                    }
                    Simd128UnaryOpKind::I8x16Abs => {
                        Self::visit_i8x16_abs(this, node);
                    }
                    Simd128UnaryOpKind::I8x16Neg => {
                        Self::visit_i8x16_neg(this, node);
                    }
                    Simd128UnaryOpKind::I8x16Popcnt => {
                        Self::visit_i8x16_popcnt(this, node);
                    }
                    Simd128UnaryOpKind::I16x8ExtAddPairwiseI8x16S => {
                        Self::visit_i16x8_ext_add_pairwise_i8x16_s(this, node);
                    }
                    Simd128UnaryOpKind::I16x8ExtAddPairwiseI8x16U => {
                        Self::visit_i16x8_ext_add_pairwise_i8x16_u(this, node);
                    }
                    Simd128UnaryOpKind::I32x4ExtAddPairwiseI16x8S => {
                        Self::visit_i32x4_ext_add_pairwise_i16x8_s(this, node);
                    }
                    Simd128UnaryOpKind::I32x4ExtAddPairwiseI16x8U => {
                        Self::visit_i32x4_ext_add_pairwise_i16x8_u(this, node);
                    }
                    Simd128UnaryOpKind::I16x8Abs => {
                        Self::visit_i16x8_abs(this, node);
                    }
                    Simd128UnaryOpKind::I16x8Neg => {
                        Self::visit_i16x8_neg(this, node);
                    }
                    Simd128UnaryOpKind::I32x4Abs => {
                        Self::visit_i32x4_abs(this, node);
                    }
                    Simd128UnaryOpKind::I32x4Neg => {
                        Self::visit_i32x4_neg(this, node);
                    }
                    Simd128UnaryOpKind::I64x2Abs => {
                        Self::visit_i64x2_abs(this, node);
                    }
                    Simd128UnaryOpKind::I64x2Neg => {
                        Self::visit_i64x2_neg(this, node);
                    }
                    Simd128UnaryOpKind::F32x4Abs => {
                        Self::visit_f32x4_abs(this, node);
                    }
                    Simd128UnaryOpKind::F32x4Neg => {
                        Self::visit_f32x4_neg(this, node);
                    }
                    Simd128UnaryOpKind::F32x4Sqrt => {
                        Self::visit_f32x4_sqrt(this, node);
                    }
                    Simd128UnaryOpKind::F64x2Abs => {
                        Self::visit_f64x2_abs(this, node);
                    }
                    Simd128UnaryOpKind::F64x2Neg => {
                        Self::visit_f64x2_neg(this, node);
                    }
                    Simd128UnaryOpKind::F64x2Sqrt => {
                        Self::visit_f64x2_sqrt(this, node);
                    }
                    Simd128UnaryOpKind::I32x4SConvertF32x4 => {
                        Self::visit_i32x4_s_convert_f32x4(this, node);
                    }
                    Simd128UnaryOpKind::I32x4UConvertF32x4 => {
                        Self::visit_i32x4_u_convert_f32x4(this, node);
                    }
                    Simd128UnaryOpKind::F32x4SConvertI32x4 => {
                        Self::visit_f32x4_s_convert_i32x4(this, node);
                    }
                    Simd128UnaryOpKind::F32x4UConvertI32x4 => {
                        Self::visit_f32x4_u_convert_i32x4(this, node);
                    }
                    Simd128UnaryOpKind::I32x4TruncSatF64x2SZero => {
                        Self::visit_i32x4_trunc_sat_f64x2_s_zero(this, node);
                    }
                    Simd128UnaryOpKind::I32x4TruncSatF64x2UZero => {
                        Self::visit_i32x4_trunc_sat_f64x2_u_zero(this, node);
                    }
                    Simd128UnaryOpKind::F64x2ConvertLowI32x4S => {
                        Self::visit_f64x2_convert_low_i32x4_s(this, node);
                    }
                    Simd128UnaryOpKind::F64x2ConvertLowI32x4U => {
                        Self::visit_f64x2_convert_low_i32x4_u(this, node);
                    }
                    Simd128UnaryOpKind::I32x4RelaxedTruncF32x4S => {
                        Self::visit_i32x4_relaxed_trunc_f32x4_s(this, node);
                    }
                    Simd128UnaryOpKind::I32x4RelaxedTruncF32x4U => {
                        Self::visit_i32x4_relaxed_trunc_f32x4_u(this, node);
                    }
                    Simd128UnaryOpKind::I32x4RelaxedTruncF64x2SZero => {
                        Self::visit_i32x4_relaxed_trunc_f64x2_s_zero(this, node);
                    }
                    Simd128UnaryOpKind::I32x4RelaxedTruncF64x2UZero => {
                        Self::visit_i32x4_relaxed_trunc_f64x2_u_zero(this, node);
                    }
                    Simd128UnaryOpKind::I16x8SConvertI8x16Low => {
                        Self::visit_i16x8_s_convert_i8x16_low(this, node);
                    }
                    Simd128UnaryOpKind::I16x8SConvertI8x16High => {
                        Self::visit_i16x8_s_convert_i8x16_high(this, node);
                    }
                    Simd128UnaryOpKind::I16x8UConvertI8x16Low => {
                        Self::visit_i16x8_u_convert_i8x16_low(this, node);
                    }
                    Simd128UnaryOpKind::I16x8UConvertI8x16High => {
                        Self::visit_i16x8_u_convert_i8x16_high(this, node);
                    }
                    Simd128UnaryOpKind::I32x4SConvertI16x8Low => {
                        Self::visit_i32x4_s_convert_i16x8_low(this, node);
                    }
                    Simd128UnaryOpKind::I32x4SConvertI16x8High => {
                        Self::visit_i32x4_s_convert_i16x8_high(this, node);
                    }
                    Simd128UnaryOpKind::I32x4UConvertI16x8Low => {
                        Self::visit_i32x4_u_convert_i16x8_low(this, node);
                    }
                    Simd128UnaryOpKind::I32x4UConvertI16x8High => {
                        Self::visit_i32x4_u_convert_i16x8_high(this, node);
                    }
                    Simd128UnaryOpKind::I64x2SConvertI32x4Low => {
                        Self::visit_i64x2_s_convert_i32x4_low(this, node);
                    }
                    Simd128UnaryOpKind::I64x2SConvertI32x4High => {
                        Self::visit_i64x2_s_convert_i32x4_high(this, node);
                    }
                    Simd128UnaryOpKind::I64x2UConvertI32x4Low => {
                        Self::visit_i64x2_u_convert_i32x4_low(this, node);
                    }
                    Simd128UnaryOpKind::I64x2UConvertI32x4High => {
                        Self::visit_i64x2_u_convert_i32x4_high(this, node);
                    }
                    Simd128UnaryOpKind::F16x8Abs => {
                        Self::visit_f16x8_abs(this, node);
                    }
                    Simd128UnaryOpKind::F16x8Neg => {
                        Self::visit_f16x8_neg(this, node);
                    }
                    Simd128UnaryOpKind::F16x8Sqrt => {
                        Self::visit_f16x8_sqrt(this, node);
                    }
                    Simd128UnaryOpKind::F16x8Ceil => {
                        Self::visit_f16x8_ceil(this, node);
                    }
                    Simd128UnaryOpKind::F16x8Floor => {
                        Self::visit_f16x8_floor(this, node);
                    }
                    Simd128UnaryOpKind::F16x8Trunc => {
                        Self::visit_f16x8_trunc(this, node);
                    }
                    Simd128UnaryOpKind::F16x8NearestInt => {
                        Self::visit_f16x8_nearest_int(this, node);
                    }
                    Simd128UnaryOpKind::I16x8SConvertF16x8 => {
                        Self::visit_i16x8_s_convert_f16x8(this, node);
                    }
                    Simd128UnaryOpKind::I16x8UConvertF16x8 => {
                        Self::visit_i16x8_u_convert_f16x8(this, node);
                    }
                    Simd128UnaryOpKind::F16x8SConvertI16x8 => {
                        Self::visit_f16x8_s_convert_i16x8(this, node);
                    }
                    Simd128UnaryOpKind::F16x8UConvertI16x8 => {
                        Self::visit_f16x8_u_convert_i16x8(this, node);
                    }
                    Simd128UnaryOpKind::F16x8DemoteF32x4Zero => {
                        Self::visit_f16x8_demote_f32x4_zero(this, node);
                    }
                    Simd128UnaryOpKind::F16x8DemoteF64x2Zero => {
                        Self::visit_f16x8_demote_f64x2_zero(this, node);
                    }
                    Simd128UnaryOpKind::F32x4PromoteLowF16x8 => {
                        Self::visit_f32x4_promote_low_f16x8(this, node);
                    }
                    Simd128UnaryOpKind::F32x4Ceil => {
                        Self::visit_f32x4_ceil(this, node);
                    }
                    Simd128UnaryOpKind::F32x4Floor => {
                        Self::visit_f32x4_floor(this, node);
                    }
                    Simd128UnaryOpKind::F32x4Trunc => {
                        Self::visit_f32x4_trunc(this, node);
                    }
                    Simd128UnaryOpKind::F32x4NearestInt => {
                        Self::visit_f32x4_nearest_int(this, node);
                    }
                    Simd128UnaryOpKind::F64x2Ceil => {
                        Self::visit_f64x2_ceil(this, node);
                    }
                    Simd128UnaryOpKind::F64x2Floor => {
                        Self::visit_f64x2_floor(this, node);
                    }
                    Simd128UnaryOpKind::F64x2Trunc => {
                        Self::visit_f64x2_trunc(this, node);
                    }
                    Simd128UnaryOpKind::F64x2NearestInt => {
                        Self::visit_f64x2_nearest_int(this, node);
                    }
                    Simd128UnaryOpKind::Simd128ReverseBytes => {
                        Self::visit_simd128_reverse_bytes(this, node);
                    }
                }
            }
            Opcode::Simd128Reduce => {
                let reduce = Operation::cast::<Simd128ReduceOp>(op);
                Self::mark_as_simd128(this, node);
                match (*reduce).kind {
                    Simd128ReduceOpKind::I8x16AddReduce => {
                        Self::visit_i8x16_add_reduce(this, node);
                    }
                    Simd128ReduceOpKind::I16x8AddReduce => {
                        Self::visit_i16x8_add_reduce(this, node);
                    }
                    Simd128ReduceOpKind::I32x4AddReduce => {
                        Self::visit_i32x4_add_reduce(this, node);
                    }
                    Simd128ReduceOpKind::I64x2AddReduce => {
                        Self::visit_i64x2_add_reduce(this, node);
                    }
                    Simd128ReduceOpKind::F32x4AddReduce => {
                        Self::visit_f32x4_add_reduce(this, node);
                    }
                    Simd128ReduceOpKind::F64x2AddReduce => {
                        Self::visit_f64x2_add_reduce(this, node);
                    }
                }
            }
            Opcode::Simd128Binop => {
                let binop = Operation::cast::<Simd128BinopOp>(op);
                Self::mark_as_simd128(this, node);
                match (*binop).kind {
                    Simd128BinopOpKind::I8x16Eq => {
                        Self::visit_i8x16_eq(this, node);
                    }
                    Simd128BinopOpKind::I8x16Ne => {
                        Self::visit_i8x16_ne(this, node);
                    }
                    Simd128BinopOpKind::I8x16GtS => {
                        Self::visit_i8x16_gt_s(this, node);
                    }
                    Simd128BinopOpKind::I8x16GtU => {
                        Self::visit_i8x16_gt_u(this, node);
                    }
                    Simd128BinopOpKind::I8x16GeS => {
                        Self::visit_i8x16_ge_s(this, node);
                    }
                    Simd128BinopOpKind::I8x16GeU => {
                        Self::visit_i8x16_ge_u(this, node);
                    }
                    Simd128BinopOpKind::I16x8Eq => {
                        Self::visit_i16x8_eq(this, node);
                    }
                    Simd128BinopOpKind::I16x8Ne => {
                        Self::visit_i16x8_ne(this, node);
                    }
                    Simd128BinopOpKind::I16x8GtS => {
                        Self::visit_i16x8_gt_s(this, node);
                    }
                    Simd128BinopOpKind::I16x8GtU => {
                        Self::visit_i16x8_gt_u(this, node);
                    }
                    Simd128BinopOpKind::I16x8GeS => {
                        Self::visit_i16x8_ge_s(this, node);
                    }
                    Simd128BinopOpKind::I16x8GeU => {
                        Self::visit_i16x8_ge_u(this, node);
                    }
                    Simd128BinopOpKind::I32x4Eq => {
                        Self::visit_i32x4_eq(this, node);
                    }
                    Simd128BinopOpKind::I32x4Ne => {
                        Self::visit_i32x4_ne(this, node);
                    }
                    Simd128BinopOpKind::I32x4GtS => {
                        Self::visit_i32x4_gt_s(this, node);
                    }
                    Simd128BinopOpKind::I32x4GtU => {
                        Self::visit_i32x4_gt_u(this, node);
                    }
                    Simd128BinopOpKind::I32x4GeS => {
                        Self::visit_i32x4_ge_s(this, node);
                    }
                    Simd128BinopOpKind::I32x4GeU => {
                        Self::visit_i32x4_ge_u(this, node);
                    }
                    Simd128BinopOpKind::F32x4Eq => {
                        Self::visit_f32x4_eq(this, node);
                    }
                    Simd128BinopOpKind::F32x4Ne => {
                        Self::visit_f32x4_ne(this, node);
                    }
                    Simd128BinopOpKind::F32x4Lt => {
                        Self::visit_f32x4_lt(this, node);
                    }
                    Simd128BinopOpKind::F32x4Le => {
                        Self::visit_f32x4_le(this, node);
                    }
                    Simd128BinopOpKind::F64x2Eq => {
                        Self::visit_f64x2_eq(this, node);
                    }
                    Simd128BinopOpKind::F64x2Ne => {
                        Self::visit_f64x2_ne(this, node);
                    }
                    Simd128BinopOpKind::F64x2Lt => {
                        Self::visit_f64x2_lt(this, node);
                    }
                    Simd128BinopOpKind::F64x2Le => {
                        Self::visit_f64x2_le(this, node);
                    }
                    Simd128BinopOpKind::S128And => {
                        Self::visit_s128_and(this, node);
                    }
                    Simd128BinopOpKind::S128AndNot => {
                        Self::visit_s128_and_not(this, node);
                    }
                    Simd128BinopOpKind::S128Or => {
                        Self::visit_s128_or(this, node);
                    }
                    Simd128BinopOpKind::S128Xor => {
                        Self::visit_s128_xor(this, node);
                    }
                    Simd128BinopOpKind::I8x16SConvertI16x8 => {
                        Self::visit_i8x16_s_convert_i16x8(this, node);
                    }
                    Simd128BinopOpKind::I8x16UConvertI16x8 => {
                        Self::visit_i8x16_u_convert_i16x8(this, node);
                    }
                    Simd128BinopOpKind::I8x16Add => {
                        Self::visit_i8x16_add(this, node);
                    }
                    Simd128BinopOpKind::I8x16AddSatS => {
                        Self::visit_i8x16_add_sat_s(this, node);
                    }
                    Simd128BinopOpKind::I8x16AddSatU => {
                        Self::visit_i8x16_add_sat_u(this, node);
                    }
                    Simd128BinopOpKind::I8x16Sub => {
                        Self::visit_i8x16_sub(this, node);
                    }
                    Simd128BinopOpKind::I8x16SubSatS => {
                        Self::visit_i8x16_sub_sat_s(this, node);
                    }
                    Simd128BinopOpKind::I8x16SubSatU => {
                        Self::visit_i8x16_sub_sat_u(this, node);
                    }
                    Simd128BinopOpKind::I8x16MinS => {
                        Self::visit_i8x16_min_s(this, node);
                    }
                    Simd128BinopOpKind::I8x16MinU => {
                        Self::visit_i8x16_min_u(this, node);
                    }
                    Simd128BinopOpKind::I8x16MaxS => {
                        Self::visit_i8x16_max_s(this, node);
                    }
                    Simd128BinopOpKind::I8x16MaxU => {
                        Self::visit_i8x16_max_u(this, node);
                    }
                    Simd128BinopOpKind::I8x16RoundingAverageU => {
                        Self::visit_i8x16_rounding_average_u(this, node);
                    }
                    Simd128BinopOpKind::I16x8Q15MulRSatS => {
                        Self::visit_i16x8_q15_mul_r_sat_s(this, node);
                    }
                    Simd128BinopOpKind::I16x8SConvertI32x4 => {
                        Self::visit_i16x8_s_convert_i32x4(this, node);
                    }
                    Simd128BinopOpKind::I16x8UConvertI32x4 => {
                        Self::visit_i16x8_u_convert_i32x4(this, node);
                    }
                    Simd128BinopOpKind::I16x8Add => {
                        Self::visit_i16x8_add(this, node);
                    }
                    Simd128BinopOpKind::I16x8AddSatS => {
                        Self::visit_i16x8_add_sat_s(this, node);
                    }
                    Simd128BinopOpKind::I16x8AddSatU => {
                        Self::visit_i16x8_add_sat_u(this, node);
                    }
                    Simd128BinopOpKind::I16x8Sub => {
                        Self::visit_i16x8_sub(this, node);
                    }
                    Simd128BinopOpKind::I16x8SubSatS => {
                        Self::visit_i16x8_sub_sat_s(this, node);
                    }
                    Simd128BinopOpKind::I16x8SubSatU => {
                        Self::visit_i16x8_sub_sat_u(this, node);
                    }
                    Simd128BinopOpKind::I16x8Mul => {
                        Self::visit_i16x8_mul(this, node);
                    }
                    Simd128BinopOpKind::I16x8MinS => {
                        Self::visit_i16x8_min_s(this, node);
                    }
                    Simd128BinopOpKind::I16x8MinU => {
                        Self::visit_i16x8_min_u(this, node);
                    }
                    Simd128BinopOpKind::I16x8MaxS => {
                        Self::visit_i16x8_max_s(this, node);
                    }
                    Simd128BinopOpKind::I16x8MaxU => {
                        Self::visit_i16x8_max_u(this, node);
                    }
                    Simd128BinopOpKind::I16x8RoundingAverageU => {
                        Self::visit_i16x8_rounding_average_u(this, node);
                    }
                    Simd128BinopOpKind::I32x4Add => {
                        Self::visit_i32x4_add(this, node);
                    }
                    Simd128BinopOpKind::I32x4Sub => {
                        Self::visit_i32x4_sub(this, node);
                    }
                    Simd128BinopOpKind::I32x4Mul => {
                        Self::visit_i32x4_mul(this, node);
                    }
                    Simd128BinopOpKind::I32x4MinS => {
                        Self::visit_i32x4_min_s(this, node);
                    }
                    Simd128BinopOpKind::I32x4MinU => {
                        Self::visit_i32x4_min_u(this, node);
                    }
                    Simd128BinopOpKind::I32x4MaxS => {
                        Self::visit_i32x4_max_s(this, node);
                    }
                    Simd128BinopOpKind::I32x4MaxU => {
                        Self::visit_i32x4_max_u(this, node);
                    }
                    Simd128BinopOpKind::I32x4DotI16x8S => {
                        Self::visit_i32x4_dot_i16x8_s(this, node);
                    }
                    Simd128BinopOpKind::I64x2Add => {
                        Self::visit_i64x2_add(this, node);
                    }
                    Simd128BinopOpKind::I64x2Sub => {
                        Self::visit_i64x2_sub(this, node);
                    }
                    Simd128BinopOpKind::I64x2Mul => {
                        Self::visit_i64x2_mul(this, node);
                    }
                    Simd128BinopOpKind::I64x2Eq => {
                        Self::visit_i64x2_eq(this, node);
                    }
                    Simd128BinopOpKind::I64x2Ne => {
                        Self::visit_i64x2_ne(this, node);
                    }
                    Simd128BinopOpKind::I64x2GtS => {
                        Self::visit_i64x2_gt_s(this, node);
                    }
                    Simd128BinopOpKind::I64x2GeS => {
                        Self::visit_i64x2_ge_s(this, node);
                    }
                    Simd128BinopOpKind::F32x4Add => {
                        Self::visit_f32x4_add(this, node);
                    }
                    Simd128BinopOpKind::F32x4Sub => {
                        Self::visit_f32x4_sub(this, node);
                    }
                    Simd128BinopOpKind::F32x4Mul => {
                        Self::visit_f32x4_mul(this, node);
                    }
                    Simd128BinopOpKind::F32x4Div => {
                        Self::visit_f32x4_div(this, node);
                    }
                    Simd128BinopOpKind::F32x4Min => {
                        Self::visit_f32x4_min(this, node);
                    }
                    Simd128BinopOpKind::F32x4Max => {
                        Self::visit_f32x4_max(this, node);
                    }
                    Simd128BinopOpKind::F32x4Pmin => {
                        Self::visit_f32x4_pmin(this, node);
                    }
                    Simd128BinopOpKind::F32x4Pmax => {
                        Self::visit_f32x4_pmax(this, node);
                    }
                    Simd128BinopOpKind::F64x2Add => {
                        Self::visit_f64x2_add(this, node);
                    }
                    Simd128BinopOpKind::F64x2Sub => {
                        Self::visit_f64x2_sub(this, node);
                    }
                    Simd128BinopOpKind::F64x2Mul => {
                        Self::visit_f64x2_mul(this, node);
                    }
                    Simd128BinopOpKind::F64x2Div => {
                        Self::visit_f64x2_div(this, node);
                    }
                    Simd128BinopOpKind::F64x2Min => {
                        Self::visit_f64x2_min(this, node);
                    }
                    Simd128BinopOpKind::F64x2Max => {
                        Self::visit_f64x2_max(this, node);
                    }
                    Simd128BinopOpKind::F64x2Pmin => {
                        Self::visit_f64x2_pmin(this, node);
                    }
                    Simd128BinopOpKind::F64x2Pmax => {
                        Self::visit_f64x2_pmax(this, node);
                    }
                    Simd128BinopOpKind::F32x4RelaxedMin => {
                        Self::visit_f32x4_relaxed_min(this, node);
                    }
                    Simd128BinopOpKind::F32x4RelaxedMax => {
                        Self::visit_f32x4_relaxed_max(this, node);
                    }
                    Simd128BinopOpKind::F64x2RelaxedMin => {
                        Self::visit_f64x2_relaxed_min(this, node);
                    }
                    Simd128BinopOpKind::F64x2RelaxedMax => {
                        Self::visit_f64x2_relaxed_max(this, node);
                    }
                    Simd128BinopOpKind::I16x8RelaxedQ15MulRS => {
                        Self::visit_i16x8_relaxed_q15_mul_rs(this, node);
                    }
                    Simd128BinopOpKind::I16x8DotI8x16I7x16S => {
                        Self::visit_i16x8_dot_i8x16_i7x16_s(this, node);
                    }
                    Simd128BinopOpKind::I16x8ExtMulLowI8x16S => {
                        Self::visit_i16x8_ext_mul_low_i8x16_s(this, node);
                    }
                    Simd128BinopOpKind::I16x8ExtMulHighI8x16S => {
                        Self::visit_i16x8_ext_mul_high_i8x16_s(this, node);
                    }
                    Simd128BinopOpKind::I16x8ExtMulLowI8x16U => {
                        Self::visit_i16x8_ext_mul_low_i8x16_u(this, node);
                    }
                    Simd128BinopOpKind::I16x8ExtMulHighI8x16U => {
                        Self::visit_i16x8_ext_mul_high_i8x16_u(this, node);
                    }
                    Simd128BinopOpKind::I32x4ExtMulLowI16x8S => {
                        Self::visit_i32x4_ext_mul_low_i16x8_s(this, node);
                    }
                    Simd128BinopOpKind::I32x4ExtMulHighI16x8S => {
                        Self::visit_i32x4_ext_mul_high_i16x8_s(this, node);
                    }
                    Simd128BinopOpKind::I32x4ExtMulLowI16x8U => {
                        Self::visit_i32x4_ext_mul_low_i16x8_u(this, node);
                    }
                    Simd128BinopOpKind::I32x4ExtMulHighI16x8U => {
                        Self::visit_i32x4_ext_mul_high_i16x8_u(this, node);
                    }
                    Simd128BinopOpKind::I64x2ExtMulLowI32x4S => {
                        Self::visit_i64x2_ext_mul_low_i32x4_s(this, node);
                    }
                    Simd128BinopOpKind::I64x2ExtMulHighI32x4S => {
                        Self::visit_i64x2_ext_mul_high_i32x4_s(this, node);
                    }
                    Simd128BinopOpKind::I64x2ExtMulLowI32x4U => {
                        Self::visit_i64x2_ext_mul_low_i32x4_u(this, node);
                    }
                    Simd128BinopOpKind::I64x2ExtMulHighI32x4U => {
                        Self::visit_i64x2_ext_mul_high_i32x4_u(this, node);
                    }
                    Simd128BinopOpKind::I8x16Swizzle => {
                        Self::visit_i8x16_swizzle(this, node);
                    }
                    Simd128BinopOpKind::I8x16RelaxedSwizzle => {
                        Self::visit_i8x16_relaxed_swizzle(this, node);
                    }
                    Simd128BinopOpKind::F16x8Add => {
                        Self::visit_f16x8_add(this, node);
                    }
                    Simd128BinopOpKind::F16x8Sub => {
                        Self::visit_f16x8_sub(this, node);
                    }
                    Simd128BinopOpKind::F16x8Mul => {
                        Self::visit_f16x8_mul(this, node);
                    }
                    Simd128BinopOpKind::F16x8Div => {
                        Self::visit_f16x8_div(this, node);
                    }
                    Simd128BinopOpKind::F16x8Min => {
                        Self::visit_f16x8_min(this, node);
                    }
                    Simd128BinopOpKind::F16x8Max => {
                        Self::visit_f16x8_max(this, node);
                    }
                    Simd128BinopOpKind::F16x8Pmin => {
                        Self::visit_f16x8_pmin(this, node);
                    }
                    Simd128BinopOpKind::F16x8Pmax => {
                        Self::visit_f16x8_pmax(this, node);
                    }
                    Simd128BinopOpKind::F16x8Eq => {
                        Self::visit_f16x8_eq(this, node);
                    }
                    Simd128BinopOpKind::F16x8Ne => {
                        Self::visit_f16x8_ne(this, node);
                    }
                    Simd128BinopOpKind::F16x8Lt => {
                        Self::visit_f16x8_lt(this, node);
                    }
                    Simd128BinopOpKind::F16x8Le => {
                        Self::visit_f16x8_le(this, node);
                    }
                    Simd128BinopOpKind::I32x4AddPairwise => {
                        Self::visit_i32x4_add_pairwise(this, node);
                    }
                    Simd128BinopOpKind::I32x4DotI8x16S => {
                        Self::visit_i32x4_dot_i8x16_s(this, node);
                    }
                }
            }
            Opcode::Simd128Shift => {
                let shift = Operation::cast::<Simd128ShiftOp>(op);
                Self::mark_as_simd128(this, node);
                match (*shift).kind {
                    Simd128ShiftOpKind::I8x16Shl => {
                        Self::visit_i8x16_shl(this, node);
                    }
                    Simd128ShiftOpKind::I8x16ShrS => {
                        Self::visit_i8x16_shr_s(this, node);
                    }
                    Simd128ShiftOpKind::I8x16ShrU => {
                        Self::visit_i8x16_shr_u(this, node);
                    }
                    Simd128ShiftOpKind::I16x8Shl => {
                        Self::visit_i16x8_shl(this, node);
                    }
                    Simd128ShiftOpKind::I16x8ShrS => {
                        Self::visit_i16x8_shr_s(this, node);
                    }
                    Simd128ShiftOpKind::I16x8ShrU => {
                        Self::visit_i16x8_shr_u(this, node);
                    }
                    Simd128ShiftOpKind::I32x4Shl => {
                        Self::visit_i32x4_shl(this, node);
                    }
                    Simd128ShiftOpKind::I32x4ShrS => {
                        Self::visit_i32x4_shr_s(this, node);
                    }
                    Simd128ShiftOpKind::I32x4ShrU => {
                        Self::visit_i32x4_shr_u(this, node);
                    }
                    Simd128ShiftOpKind::I64x2Shl => {
                        Self::visit_i64x2_shl(this, node);
                    }
                    Simd128ShiftOpKind::I64x2ShrS => {
                        Self::visit_i64x2_shr_s(this, node);
                    }
                    Simd128ShiftOpKind::I64x2ShrU => {
                        Self::visit_i64x2_shr_u(this, node);
                    }
                }
            }
            Opcode::Simd128Test => {
                let test = Operation::cast::<Simd128TestOp>(op);
                Self::mark_as_word32(this, node);
                match (*test).kind {
                    Simd128TestOpKind::V128AnyTrue => {
                        Self::visit_v128_any_true(this, node);
                    }
                    Simd128TestOpKind::I8x16AllTrue => {
                        Self::visit_i8x16_all_true(this, node);
                    }
                    Simd128TestOpKind::I8x16BitMask => {
                        Self::visit_i8x16_bit_mask(this, node);
                    }
                    Simd128TestOpKind::I16x8AllTrue => {
                        Self::visit_i16x8_all_true(this, node);
                    }
                    Simd128TestOpKind::I16x8BitMask => {
                        Self::visit_i16x8_bit_mask(this, node);
                    }
                    Simd128TestOpKind::I32x4AllTrue => {
                        Self::visit_i32x4_all_true(this, node);
                    }
                    Simd128TestOpKind::I32x4BitMask => {
                        Self::visit_i32x4_bit_mask(this, node);
                    }
                    Simd128TestOpKind::I64x2AllTrue => {
                        Self::visit_i64x2_all_true(this, node);
                    }
                    Simd128TestOpKind::I64x2BitMask => {
                        Self::visit_i64x2_bit_mask(this, node);
                    }
                }
            }
            Opcode::Simd128Splat => {
                let splat = Operation::cast::<Simd128SplatOp>(op);
                Self::mark_as_simd128(this, node);
                match (*splat).kind {
                    Simd128SplatOpKind::I8x16 => {
                        Self::visit_i8x16_splat(this, node);
                    }
                    Simd128SplatOpKind::I16x8 => {
                        Self::visit_i16x8_splat(this, node);
                    }
                    Simd128SplatOpKind::I32x4 => {
                        Self::visit_i32x4_splat(this, node);
                    }
                    Simd128SplatOpKind::I64x2 => {
                        Self::visit_i64x2_splat(this, node);
                    }
                    Simd128SplatOpKind::F32x4 => {
                        Self::visit_f32x4_splat(this, node);
                    }
                    Simd128SplatOpKind::F64x2 => {
                        Self::visit_f64x2_splat(this, node);
                    }
                    Simd128SplatOpKind::F16x8 => {
                        Self::visit_f16x8_splat(this, node);
                    }
                }
            }
            Opcode::Simd128Shuffle => {
                Self::mark_as_simd128(this, node);
                let shuffle = Operation::cast::<Simd128ShuffleOp>(op);
                match (*shuffle).kind {
                    Simd128ShuffleOpKind::I8x1 => {
                        Self::visit_i8x1_shuffle(this, node);
                    }
                    Simd128ShuffleOpKind::I8x2 => {
                        Self::visit_i8x2_shuffle(this, node);
                    }
                    Simd128ShuffleOpKind::I8x4 => {
                        Self::visit_i8x4_shuffle(this, node);
                    }
                    Simd128ShuffleOpKind::I8x8 => {
                        Self::visit_i8x8_shuffle(this, node);
                    }
                    Simd128ShuffleOpKind::I8x16 => {
                        Self::visit_i8x16_shuffle(this, node);
                    }
                }
            }
            Opcode::Simd128ReplaceLane => {
                let replace = Operation::cast::<Simd128ReplaceLaneOp>(op);
                Self::mark_as_simd128(this, node);
                match (*replace).kind {
                    Simd128ReplaceLaneOpKind::I8x16 => {
                        Self::visit_i8x16_replace_lane(this, node);
                    }
                    Simd128ReplaceLaneOpKind::I16x8 => {
                        Self::visit_i16x8_replace_lane(this, node);
                    }
                    Simd128ReplaceLaneOpKind::I32x4 => {
                        Self::visit_i32x4_replace_lane(this, node);
                    }
                    Simd128ReplaceLaneOpKind::I64x2 => {
                        Self::visit_i64x2_replace_lane(this, node);
                    }
                    Simd128ReplaceLaneOpKind::F16x8 => {
                        Self::visit_f16x8_replace_lane(this, node);
                    }
                    Simd128ReplaceLaneOpKind::F32x4 => {
                        Self::visit_f32x4_replace_lane(this, node);
                    }
                    Simd128ReplaceLaneOpKind::F64x2 => {
                        Self::visit_f64x2_replace_lane(this, node);
                    }
                }
            }
            Opcode::Simd128MoveLane => {
                let move_ = Operation::cast::<Simd128MoveLaneOp>(op);
                Self::mark_as_simd128(this, node);
                match (*move_).kind {
                    Simd128ReplaceLaneOpKind::I8x16 => {
                        Self::visit_i8x16_move_lane(this, node);
                    }
                    Simd128ReplaceLaneOpKind::I16x8 => {
                        Self::visit_i16x8_move_lane(this, node);
                    }
                    Simd128ReplaceLaneOpKind::I32x4 => {
                        Self::visit_i32x4_move_lane(this, node);
                    }
                    Simd128ReplaceLaneOpKind::I64x2 => {
                        Self::visit_i64x2_move_lane(this, node);
                    }
                    Simd128ReplaceLaneOpKind::F16x8 => {
                        unimplemented!();
                    }
                    Simd128ReplaceLaneOpKind::F32x4 => {
                        Self::visit_f32x4_move_lane(this, node);
                    }
                    Simd128ReplaceLaneOpKind::F64x2 => {
                        Self::visit_f64x2_move_lane(this, node);
                    }
                }
            }
            Opcode::Simd128ExtractLane => {
                let extract = Operation::cast::<Simd128ExtractLaneOp>(op);
                match (*extract).kind {
                    Simd128ExtractLaneOpKind::I8x16S => {
                        Self::mark_as_word32(this, node);
                        Self::visit_i8x16_extract_lane_s(this, node);
                    }
                    Simd128ExtractLaneOpKind::I8x16U => {
                        Self::mark_as_word32(this, node);
                        Self::visit_i8x16_extract_lane_u(this, node);
                    }
                    Simd128ExtractLaneOpKind::I16x8S => {
                        Self::mark_as_word32(this, node);
                        Self::visit_i16x8_extract_lane_s(this, node);
                    }
                    Simd128ExtractLaneOpKind::I16x8U => {
                        Self::mark_as_word32(this, node);
                        Self::visit_i16x8_extract_lane_u(this, node);
                    }
                    Simd128ExtractLaneOpKind::I32x4 => {
                        Self::mark_as_word32(this, node);
                        Self::visit_i32x4_extract_lane(this, node);
                    }
                    Simd128ExtractLaneOpKind::I64x2 => {
                        Self::mark_as_word64(this, node);
                        Self::visit_i64x2_extract_lane(this, node);
                    }
                    Simd128ExtractLaneOpKind::F16x8 => {
                        Self::mark_as_float32(this, node);
                        Self::visit_f16x8_extract_lane(this, node);
                    }
                    Simd128ExtractLaneOpKind::F32x4 => {
                        Self::mark_as_float32(this, node);
                        Self::visit_f32x4_extract_lane(this, node);
                    }
                    Simd128ExtractLaneOpKind::F64x2 => {
                        Self::mark_as_float64(this, node);
                        Self::visit_f64x2_extract_lane(this, node);
                    }
                }
            }
            Opcode::Simd128LoadTransform => {
                Self::mark_as_simd128(this, node);
                Self::visit_load_transform(this, node);
            }
            Opcode::Simd128LaneMemory => {
                let memory = Operation::cast::<Simd128LaneMemoryOp>(op);
                Self::mark_as_simd128(this, node);
                rt::dcheck!((*memory).offset == 0);
                if matches!((*memory).mode, Simd128LaneMemoryOpMode::Load) {
                    Self::visit_load_lane(this, node);
                } else {
                    rt::dcheck!(matches!((*memory).mode, Simd128LaneMemoryOpMode::Store));
                    Self::visit_store_lane(this, node);
                }
            }
            Opcode::Simd128Ternary => {
                let ternary = Operation::cast::<Simd128TernaryOp>(op);
                Self::mark_as_simd128(this, node);
                match (*ternary).kind {
                    Simd128TernaryOpKind::S128Select => {
                        Self::visit_s128_select(this, node);
                    }
                    Simd128TernaryOpKind::I8x16RelaxedLaneSelect => {
                        Self::visit_i8x16_relaxed_lane_select(this, node);
                    }
                    Simd128TernaryOpKind::I16x8RelaxedLaneSelect => {
                        Self::visit_i16x8_relaxed_lane_select(this, node);
                    }
                    Simd128TernaryOpKind::I32x4RelaxedLaneSelect => {
                        Self::visit_i32x4_relaxed_lane_select(this, node);
                    }
                    Simd128TernaryOpKind::I64x2RelaxedLaneSelect => {
                        Self::visit_i64x2_relaxed_lane_select(this, node);
                    }
                    Simd128TernaryOpKind::F32x4Qfma => {
                        Self::visit_f32x4_qfma(this, node);
                    }
                    Simd128TernaryOpKind::F32x4Qfms => {
                        Self::visit_f32x4_qfms(this, node);
                    }
                    Simd128TernaryOpKind::F64x2Qfma => {
                        Self::visit_f64x2_qfma(this, node);
                    }
                    Simd128TernaryOpKind::F64x2Qfms => {
                        Self::visit_f64x2_qfms(this, node);
                    }
                    Simd128TernaryOpKind::I32x4DotI8x16I7x16AddS => {
                        Self::visit_i32x4_dot_i8x16_i7x16_add_s(this, node);
                    }
                    Simd128TernaryOpKind::F16x8Qfma => {
                        Self::visit_f16x8_qfma(this, node);
                    }
                    Simd128TernaryOpKind::F16x8Qfms => {
                        Self::visit_f16x8_qfms(this, node);
                    }
                }
            }
            Opcode::Simd128LoadPairDeinterleave => {
                let projection0 = Self::find_projection(this, node, 0);
                rt::dcheck!(projection0.base.valid());
                Self::mark_as_simd128(this, projection0.value());
                let projection1 = Self::find_projection(this, node, 1);
                rt::dcheck!(projection1.base.valid());
                Self::mark_as_simd128(this, projection1.value());
                Self::visit_simd128_load_pair_deinterleave(this, node);
            }
            // SIMD256
            Opcode::Simd256Constant => {
                let constant = Operation::cast::<Simd256ConstantOp>(op);
                Self::mark_as_simd256(this, node);
                if Simd256ConstantOp::is_zero(constant) {
                    Self::visit_s256_zero(this, node);
                    return;
                }
                Self::visit_s256_const(this, node);
            }
            Opcode::Simd256Extract128Lane => {
                Self::mark_as_simd128(this, node);
                Self::visit_extract_f128(this, node);
            }
            Opcode::Simd256LoadTransform => {
                Self::mark_as_simd256(this, node);
                Self::visit_simd256_load_transform(this, node);
            }
            Opcode::Simd256Unary => {
                let unary = Operation::cast::<Simd256UnaryOp>(op);
                Self::mark_as_simd256(this, node);
                match (*unary).kind {
                    Simd256UnaryOpKind::S256Not => {
                        Self::visit_s256_not(this, node);
                    }
                    Simd256UnaryOpKind::I8x32Abs => {
                        Self::visit_i8x32_abs(this, node);
                    }
                    Simd256UnaryOpKind::I8x32Neg => {
                        Self::visit_i8x32_neg(this, node);
                    }
                    Simd256UnaryOpKind::I16x16ExtAddPairwiseI8x32S => {
                        Self::visit_i16x16_ext_add_pairwise_i8x32_s(this, node);
                    }
                    Simd256UnaryOpKind::I16x16ExtAddPairwiseI8x32U => {
                        Self::visit_i16x16_ext_add_pairwise_i8x32_u(this, node);
                    }
                    Simd256UnaryOpKind::I32x8ExtAddPairwiseI16x16S => {
                        Self::visit_i32x8_ext_add_pairwise_i16x16_s(this, node);
                    }
                    Simd256UnaryOpKind::I32x8ExtAddPairwiseI16x16U => {
                        Self::visit_i32x8_ext_add_pairwise_i16x16_u(this, node);
                    }
                    Simd256UnaryOpKind::I16x16Abs => {
                        Self::visit_i16x16_abs(this, node);
                    }
                    Simd256UnaryOpKind::I16x16Neg => {
                        Self::visit_i16x16_neg(this, node);
                    }
                    Simd256UnaryOpKind::I32x8Abs => {
                        Self::visit_i32x8_abs(this, node);
                    }
                    Simd256UnaryOpKind::I32x8Neg => {
                        Self::visit_i32x8_neg(this, node);
                    }
                    Simd256UnaryOpKind::F32x8Abs => {
                        Self::visit_f32x8_abs(this, node);
                    }
                    Simd256UnaryOpKind::F32x8Neg => {
                        Self::visit_f32x8_neg(this, node);
                    }
                    Simd256UnaryOpKind::F32x8Sqrt => {
                        Self::visit_f32x8_sqrt(this, node);
                    }
                    Simd256UnaryOpKind::F64x4Abs => {
                        Self::visit_f64x4_abs(this, node);
                    }
                    Simd256UnaryOpKind::F64x4Neg => {
                        Self::visit_f64x4_neg(this, node);
                    }
                    Simd256UnaryOpKind::F64x4Sqrt => {
                        Self::visit_f64x4_sqrt(this, node);
                    }
                    Simd256UnaryOpKind::I32x8UConvertF32x8 => {
                        Self::visit_i32x8_u_convert_f32x8(this, node);
                    }
                    Simd256UnaryOpKind::I32x8SConvertF32x8 => {
                        Self::visit_i32x8_s_convert_f32x8(this, node);
                    }
                    Simd256UnaryOpKind::F32x8UConvertI32x8 => {
                        Self::visit_f32x8_u_convert_i32x8(this, node);
                    }
                    Simd256UnaryOpKind::F32x8SConvertI32x8 => {
                        Self::visit_f32x8_s_convert_i32x8(this, node);
                    }
                    Simd256UnaryOpKind::I32x8RelaxedTruncF32x8S => {
                        Self::visit_i32x8_relaxed_trunc_f32x8_s(this, node);
                    }
                    Simd256UnaryOpKind::I32x8RelaxedTruncF32x8U => {
                        Self::visit_i32x8_relaxed_trunc_f32x8_u(this, node);
                    }
                    Simd256UnaryOpKind::F32x8Ceil => {
                        Self::visit_f32x8_ceil(this, node);
                    }
                    Simd256UnaryOpKind::F32x8Floor => {
                        Self::visit_f32x8_floor(this, node);
                    }
                    Simd256UnaryOpKind::F32x8Trunc => {
                        Self::visit_f32x8_trunc(this, node);
                    }
                    Simd256UnaryOpKind::F32x8NearestInt => {
                        Self::visit_f32x8_nearest_int(this, node);
                    }
                    Simd256UnaryOpKind::I16x16SConvertI8x16 => {
                        Self::visit_i16x16_s_convert_i8x16(this, node);
                    }
                    Simd256UnaryOpKind::I16x16UConvertI8x16 => {
                        Self::visit_i16x16_u_convert_i8x16(this, node);
                    }
                    Simd256UnaryOpKind::I32x8SConvertI16x8 => {
                        Self::visit_i32x8_s_convert_i16x8(this, node);
                    }
                    Simd256UnaryOpKind::I32x8UConvertI16x8 => {
                        Self::visit_i32x8_u_convert_i16x8(this, node);
                    }
                    Simd256UnaryOpKind::I64x4SConvertI32x4 => {
                        Self::visit_i64x4_s_convert_i32x4(this, node);
                    }
                    Simd256UnaryOpKind::I64x4UConvertI32x4 => {
                        Self::visit_i64x4_u_convert_i32x4(this, node);
                    }
                }
            }
            Opcode::Simd256Binop => {
                let binop = Operation::cast::<Simd256BinopOp>(op);
                Self::mark_as_simd256(this, node);
                match (*binop).kind {
                    Simd256BinopOpKind::I8x32Eq => {
                        Self::visit_i8x32_eq(this, node);
                    }
                    Simd256BinopOpKind::I8x32Ne => {
                        Self::visit_i8x32_ne(this, node);
                    }
                    Simd256BinopOpKind::I8x32GtS => {
                        Self::visit_i8x32_gt_s(this, node);
                    }
                    Simd256BinopOpKind::I8x32GtU => {
                        Self::visit_i8x32_gt_u(this, node);
                    }
                    Simd256BinopOpKind::I8x32GeS => {
                        Self::visit_i8x32_ge_s(this, node);
                    }
                    Simd256BinopOpKind::I8x32GeU => {
                        Self::visit_i8x32_ge_u(this, node);
                    }
                    Simd256BinopOpKind::I16x16Eq => {
                        Self::visit_i16x16_eq(this, node);
                    }
                    Simd256BinopOpKind::I16x16Ne => {
                        Self::visit_i16x16_ne(this, node);
                    }
                    Simd256BinopOpKind::I16x16GtS => {
                        Self::visit_i16x16_gt_s(this, node);
                    }
                    Simd256BinopOpKind::I16x16GtU => {
                        Self::visit_i16x16_gt_u(this, node);
                    }
                    Simd256BinopOpKind::I16x16GeS => {
                        Self::visit_i16x16_ge_s(this, node);
                    }
                    Simd256BinopOpKind::I16x16GeU => {
                        Self::visit_i16x16_ge_u(this, node);
                    }
                    Simd256BinopOpKind::I32x8Eq => {
                        Self::visit_i32x8_eq(this, node);
                    }
                    Simd256BinopOpKind::I32x8Ne => {
                        Self::visit_i32x8_ne(this, node);
                    }
                    Simd256BinopOpKind::I32x8GtS => {
                        Self::visit_i32x8_gt_s(this, node);
                    }
                    Simd256BinopOpKind::I32x8GtU => {
                        Self::visit_i32x8_gt_u(this, node);
                    }
                    Simd256BinopOpKind::I32x8GeS => {
                        Self::visit_i32x8_ge_s(this, node);
                    }
                    Simd256BinopOpKind::I32x8GeU => {
                        Self::visit_i32x8_ge_u(this, node);
                    }
                    Simd256BinopOpKind::F32x8Eq => {
                        Self::visit_f32x8_eq(this, node);
                    }
                    Simd256BinopOpKind::F32x8Ne => {
                        Self::visit_f32x8_ne(this, node);
                    }
                    Simd256BinopOpKind::F32x8Lt => {
                        Self::visit_f32x8_lt(this, node);
                    }
                    Simd256BinopOpKind::F32x8Le => {
                        Self::visit_f32x8_le(this, node);
                    }
                    Simd256BinopOpKind::F64x4Eq => {
                        Self::visit_f64x4_eq(this, node);
                    }
                    Simd256BinopOpKind::F64x4Ne => {
                        Self::visit_f64x4_ne(this, node);
                    }
                    Simd256BinopOpKind::F64x4Lt => {
                        Self::visit_f64x4_lt(this, node);
                    }
                    Simd256BinopOpKind::F64x4Le => {
                        Self::visit_f64x4_le(this, node);
                    }
                    Simd256BinopOpKind::S256And => {
                        Self::visit_s256_and(this, node);
                    }
                    Simd256BinopOpKind::S256AndNot => {
                        Self::visit_s256_and_not(this, node);
                    }
                    Simd256BinopOpKind::S256Or => {
                        Self::visit_s256_or(this, node);
                    }
                    Simd256BinopOpKind::S256Xor => {
                        Self::visit_s256_xor(this, node);
                    }
                    Simd256BinopOpKind::I8x32SConvertI16x16 => {
                        Self::visit_i8x32_s_convert_i16x16(this, node);
                    }
                    Simd256BinopOpKind::I8x32UConvertI16x16 => {
                        Self::visit_i8x32_u_convert_i16x16(this, node);
                    }
                    Simd256BinopOpKind::I8x32Add => {
                        Self::visit_i8x32_add(this, node);
                    }
                    Simd256BinopOpKind::I8x32AddSatS => {
                        Self::visit_i8x32_add_sat_s(this, node);
                    }
                    Simd256BinopOpKind::I8x32AddSatU => {
                        Self::visit_i8x32_add_sat_u(this, node);
                    }
                    Simd256BinopOpKind::I8x32Sub => {
                        Self::visit_i8x32_sub(this, node);
                    }
                    Simd256BinopOpKind::I8x32SubSatS => {
                        Self::visit_i8x32_sub_sat_s(this, node);
                    }
                    Simd256BinopOpKind::I8x32SubSatU => {
                        Self::visit_i8x32_sub_sat_u(this, node);
                    }
                    Simd256BinopOpKind::I8x32MinS => {
                        Self::visit_i8x32_min_s(this, node);
                    }
                    Simd256BinopOpKind::I8x32MinU => {
                        Self::visit_i8x32_min_u(this, node);
                    }
                    Simd256BinopOpKind::I8x32MaxS => {
                        Self::visit_i8x32_max_s(this, node);
                    }
                    Simd256BinopOpKind::I8x32MaxU => {
                        Self::visit_i8x32_max_u(this, node);
                    }
                    Simd256BinopOpKind::I8x32RoundingAverageU => {
                        Self::visit_i8x32_rounding_average_u(this, node);
                    }
                    Simd256BinopOpKind::I16x16SConvertI32x8 => {
                        Self::visit_i16x16_s_convert_i32x8(this, node);
                    }
                    Simd256BinopOpKind::I16x16UConvertI32x8 => {
                        Self::visit_i16x16_u_convert_i32x8(this, node);
                    }
                    Simd256BinopOpKind::I16x16Add => {
                        Self::visit_i16x16_add(this, node);
                    }
                    Simd256BinopOpKind::I16x16AddSatS => {
                        Self::visit_i16x16_add_sat_s(this, node);
                    }
                    Simd256BinopOpKind::I16x16AddSatU => {
                        Self::visit_i16x16_add_sat_u(this, node);
                    }
                    Simd256BinopOpKind::I16x16Sub => {
                        Self::visit_i16x16_sub(this, node);
                    }
                    Simd256BinopOpKind::I16x16SubSatS => {
                        Self::visit_i16x16_sub_sat_s(this, node);
                    }
                    Simd256BinopOpKind::I16x16SubSatU => {
                        Self::visit_i16x16_sub_sat_u(this, node);
                    }
                    Simd256BinopOpKind::I16x16Mul => {
                        Self::visit_i16x16_mul(this, node);
                    }
                    Simd256BinopOpKind::I16x16MinS => {
                        Self::visit_i16x16_min_s(this, node);
                    }
                    Simd256BinopOpKind::I16x16MinU => {
                        Self::visit_i16x16_min_u(this, node);
                    }
                    Simd256BinopOpKind::I16x16MaxS => {
                        Self::visit_i16x16_max_s(this, node);
                    }
                    Simd256BinopOpKind::I16x16MaxU => {
                        Self::visit_i16x16_max_u(this, node);
                    }
                    Simd256BinopOpKind::I16x16RoundingAverageU => {
                        Self::visit_i16x16_rounding_average_u(this, node);
                    }
                    Simd256BinopOpKind::I32x8Add => {
                        Self::visit_i32x8_add(this, node);
                    }
                    Simd256BinopOpKind::I32x8Sub => {
                        Self::visit_i32x8_sub(this, node);
                    }
                    Simd256BinopOpKind::I32x8Mul => {
                        Self::visit_i32x8_mul(this, node);
                    }
                    Simd256BinopOpKind::I32x8MinS => {
                        Self::visit_i32x8_min_s(this, node);
                    }
                    Simd256BinopOpKind::I32x8MinU => {
                        Self::visit_i32x8_min_u(this, node);
                    }
                    Simd256BinopOpKind::I32x8MaxS => {
                        Self::visit_i32x8_max_s(this, node);
                    }
                    Simd256BinopOpKind::I32x8MaxU => {
                        Self::visit_i32x8_max_u(this, node);
                    }
                    Simd256BinopOpKind::I32x8DotI16x16S => {
                        Self::visit_i32x8_dot_i16x16_s(this, node);
                    }
                    Simd256BinopOpKind::I64x4Add => {
                        Self::visit_i64x4_add(this, node);
                    }
                    Simd256BinopOpKind::I64x4Sub => {
                        Self::visit_i64x4_sub(this, node);
                    }
                    Simd256BinopOpKind::I64x4Mul => {
                        Self::visit_i64x4_mul(this, node);
                    }
                    Simd256BinopOpKind::I64x4Eq => {
                        Self::visit_i64x4_eq(this, node);
                    }
                    Simd256BinopOpKind::I64x4Ne => {
                        Self::visit_i64x4_ne(this, node);
                    }
                    Simd256BinopOpKind::I64x4GtS => {
                        Self::visit_i64x4_gt_s(this, node);
                    }
                    Simd256BinopOpKind::I64x4GeS => {
                        Self::visit_i64x4_ge_s(this, node);
                    }
                    Simd256BinopOpKind::F32x8Add => {
                        Self::visit_f32x8_add(this, node);
                    }
                    Simd256BinopOpKind::F32x8Sub => {
                        Self::visit_f32x8_sub(this, node);
                    }
                    Simd256BinopOpKind::F32x8Mul => {
                        Self::visit_f32x8_mul(this, node);
                    }
                    Simd256BinopOpKind::F32x8Div => {
                        Self::visit_f32x8_div(this, node);
                    }
                    Simd256BinopOpKind::F32x8Min => {
                        Self::visit_f32x8_min(this, node);
                    }
                    Simd256BinopOpKind::F32x8Max => {
                        Self::visit_f32x8_max(this, node);
                    }
                    Simd256BinopOpKind::F32x8Pmin => {
                        Self::visit_f32x8_pmin(this, node);
                    }
                    Simd256BinopOpKind::F32x8Pmax => {
                        Self::visit_f32x8_pmax(this, node);
                    }
                    Simd256BinopOpKind::F64x4Add => {
                        Self::visit_f64x4_add(this, node);
                    }
                    Simd256BinopOpKind::F64x4Sub => {
                        Self::visit_f64x4_sub(this, node);
                    }
                    Simd256BinopOpKind::F64x4Mul => {
                        Self::visit_f64x4_mul(this, node);
                    }
                    Simd256BinopOpKind::F64x4Div => {
                        Self::visit_f64x4_div(this, node);
                    }
                    Simd256BinopOpKind::F64x4Min => {
                        Self::visit_f64x4_min(this, node);
                    }
                    Simd256BinopOpKind::F64x4Max => {
                        Self::visit_f64x4_max(this, node);
                    }
                    Simd256BinopOpKind::F64x4Pmin => {
                        Self::visit_f64x4_pmin(this, node);
                    }
                    Simd256BinopOpKind::F64x4Pmax => {
                        Self::visit_f64x4_pmax(this, node);
                    }
                    Simd256BinopOpKind::F32x8RelaxedMin => {
                        Self::visit_f32x8_relaxed_min(this, node);
                    }
                    Simd256BinopOpKind::F32x8RelaxedMax => {
                        Self::visit_f32x8_relaxed_max(this, node);
                    }
                    Simd256BinopOpKind::F64x4RelaxedMin => {
                        Self::visit_f64x4_relaxed_min(this, node);
                    }
                    Simd256BinopOpKind::F64x4RelaxedMax => {
                        Self::visit_f64x4_relaxed_max(this, node);
                    }
                    Simd256BinopOpKind::I16x16DotI8x32I7x32S => {
                        Self::visit_i16x16_dot_i8x32_i7x32_s(this, node);
                    }
                    Simd256BinopOpKind::I64x4ExtMulI32x4S => {
                        Self::visit_i64x4_ext_mul_i32x4_s(this, node);
                    }
                    Simd256BinopOpKind::I64x4ExtMulI32x4U => {
                        Self::visit_i64x4_ext_mul_i32x4_u(this, node);
                    }
                    Simd256BinopOpKind::I32x8ExtMulI16x8S => {
                        Self::visit_i32x8_ext_mul_i16x8_s(this, node);
                    }
                    Simd256BinopOpKind::I32x8ExtMulI16x8U => {
                        Self::visit_i32x8_ext_mul_i16x8_u(this, node);
                    }
                    Simd256BinopOpKind::I16x16ExtMulI8x16S => {
                        Self::visit_i16x16_ext_mul_i8x16_s(this, node);
                    }
                    Simd256BinopOpKind::I16x16ExtMulI8x16U => {
                        Self::visit_i16x16_ext_mul_i8x16_u(this, node);
                    }
                }
            }
            Opcode::Simd256Shift => {
                let shift = Operation::cast::<Simd256ShiftOp>(op);
                Self::mark_as_simd256(this, node);
                match (*shift).kind {
                    Simd256ShiftOpKind::I16x16Shl => {
                        Self::visit_i16x16_shl(this, node);
                    }
                    Simd256ShiftOpKind::I16x16ShrS => {
                        Self::visit_i16x16_shr_s(this, node);
                    }
                    Simd256ShiftOpKind::I16x16ShrU => {
                        Self::visit_i16x16_shr_u(this, node);
                    }
                    Simd256ShiftOpKind::I32x8Shl => {
                        Self::visit_i32x8_shl(this, node);
                    }
                    Simd256ShiftOpKind::I32x8ShrS => {
                        Self::visit_i32x8_shr_s(this, node);
                    }
                    Simd256ShiftOpKind::I32x8ShrU => {
                        Self::visit_i32x8_shr_u(this, node);
                    }
                    Simd256ShiftOpKind::I64x4Shl => {
                        Self::visit_i64x4_shl(this, node);
                    }
                    Simd256ShiftOpKind::I64x4ShrU => {
                        Self::visit_i64x4_shr_u(this, node);
                    }
                }
            }
            Opcode::Simd256Ternary => {
                let ternary = Operation::cast::<Simd256TernaryOp>(op);
                Self::mark_as_simd256(this, node);
                match (*ternary).kind {
                    Simd256TernaryOpKind::S256Select => {
                        Self::visit_s256_select(this, node);
                    }
                    Simd256TernaryOpKind::I8x32RelaxedLaneSelect => {
                        Self::visit_i8x32_relaxed_lane_select(this, node);
                    }
                    Simd256TernaryOpKind::I16x16RelaxedLaneSelect => {
                        Self::visit_i16x16_relaxed_lane_select(this, node);
                    }
                    Simd256TernaryOpKind::I32x8RelaxedLaneSelect => {
                        Self::visit_i32x8_relaxed_lane_select(this, node);
                    }
                    Simd256TernaryOpKind::I64x4RelaxedLaneSelect => {
                        Self::visit_i64x4_relaxed_lane_select(this, node);
                    }
                    Simd256TernaryOpKind::F32x8Qfma => {
                        Self::visit_f32x8_qfma(this, node);
                    }
                    Simd256TernaryOpKind::F32x8Qfms => {
                        Self::visit_f32x8_qfms(this, node);
                    }
                    Simd256TernaryOpKind::F64x4Qfma => {
                        Self::visit_f64x4_qfma(this, node);
                    }
                    Simd256TernaryOpKind::F64x4Qfms => {
                        Self::visit_f64x4_qfms(this, node);
                    }
                    Simd256TernaryOpKind::I32x8DotI8x32I7x32AddS => {
                        Self::visit_i32x8_dot_i8x32_i7x32_add_s(this, node);
                    }
                }
            }
            Opcode::Simd256Splat => {
                let splat = Operation::cast::<Simd256SplatOp>(op);
                Self::mark_as_simd256(this, node);
                match (*splat).kind {
                    Simd256SplatOpKind::I8x32 => {
                        Self::visit_i8x32_splat(this, node);
                    }
                    Simd256SplatOpKind::I16x16 => {
                        Self::visit_i16x16_splat(this, node);
                    }
                    Simd256SplatOpKind::I32x8 => {
                        Self::visit_i32x8_splat(this, node);
                    }
                    Simd256SplatOpKind::I64x4 => {
                        Self::visit_i64x4_splat(this, node);
                    }
                    Simd256SplatOpKind::F16x16 => {
                        Self::visit_f16x16_splat(this, node);
                    }
                    Simd256SplatOpKind::F32x8 => {
                        Self::visit_f32x8_splat(this, node);
                    }
                    Simd256SplatOpKind::F64x4 => {
                        Self::visit_f64x4_splat(this, node);
                    }
                }
            }
            Opcode::Simd256Shufd => {
                Self::mark_as_simd256(this, node);
                Self::visit_simd256_shufd(this, node);
            }
            Opcode::Simd256Shufps => {
                Self::mark_as_simd256(this, node);
                Self::visit_simd256_shufps(this, node);
            }
            Opcode::Simd256Unpack => {
                Self::mark_as_simd256(this, node);
                Self::visit_simd256_unpack(this, node);
            }
            Opcode::SimdPack128To256 => {
                Self::mark_as_simd256(this, node);
                Self::visit_simd_pack128_to256(this, node);
            }
            Opcode::LoadStackPointer => {
                Self::visit_load_stack_pointer(this, node);
            }
            Opcode::SetStackPointer => {
                Frame::set_invalidates_sp((*this).frame);
                Self::visit_set_stack_pointer(this, node);
            }
            Opcode::MemoryCopy => {
                Self::visit_memory_copy(this, node);
            }
            Opcode::MemoryFill => {
                Self::visit_memory_fill(this, node);
            }
            Opcode::GenericBinop
            | Opcode::GenericUnop
            | Opcode::StringLocaleCompareIntl
            | Opcode::StringToCaseIntl
            | Opcode::ToNumberOrNumeric
            | Opcode::LoadDictionaryField
            | Opcode::GetContinuationPreservedEmbedderData
            | Opcode::SetContinuationPreservedEmbedderData
            | Opcode::ArgumentsLength
            | Opcode::BigIntBinop
            | Opcode::BigIntComparison
            | Opcode::BigIntUnary
            | Opcode::CheckedClosure
            | Opcode::WordBinopDeoptOnOverflow
            | Opcode::CheckEqualsInternalizedString
            | Opcode::CheckHomomorphic
            | Opcode::CheckMaps
            | Opcode::CompareMaps
            | Opcode::FloatIs
            | Opcode::ObjectIs
            | Opcode::ObjectIsNumericValue
            | Opcode::Float64SameValue
            | Opcode::SameValue
            | Opcode::ChangeOrDeopt
            | Opcode::Convert
            | Opcode::ConvertJSPrimitiveToObject
            | Opcode::ConvertJSPrimitiveToUntagged
            | Opcode::ConvertJSPrimitiveToUntaggedOrDeopt
            | Opcode::ConvertUntaggedToJSPrimitive
            | Opcode::ConvertWordToSmiOrDeopt
            | Opcode::TruncateJSPrimitiveToUntagged
            | Opcode::TruncateJSPrimitiveToWord32OrDeopt
            | Opcode::DoubleArrayMinMax
            | Opcode::EnsureWritableFastElements
            | Opcode::FastApiCall
            | Opcode::FindOrderedHashEntry
            | Opcode::WeakCollectionGet
            | Opcode::LoadDataViewElement
            | Opcode::LoadFieldByIndex
            | Opcode::LoadMessage
            | Opcode::LoadStackArgument
            | Opcode::LoadTypedElement
            | Opcode::StoreDataViewElement
            | Opcode::StoreMessage
            | Opcode::StoreTypedElement
            | Opcode::MaybeGrowFastElements
            | Opcode::NewArgumentsElements
            | Opcode::NewArray
            | Opcode::RuntimeAbort
            | Opcode::StaticAssert
            | Opcode::StringAt
            | Opcode::StringComparison
            | Opcode::StringConcat
            | Opcode::StringFromCodePointAt
            | Opcode::StringIndexOf
            | Opcode::StringLength
            | Opcode::StringOrOddballStrictEqual
            | Opcode::TypedArrayLength
            | Opcode::StringSubstring
            | Opcode::StringSlice
            | Opcode::NewConsString
            | Opcode::TransitionAndStoreArrayElement
            | Opcode::TransitionElementsKind
            | Opcode::TransitionElementsKindOrCheckMap
            | Opcode::DebugPrint
            | Opcode::CheckTurboshaftTypeOf
            | Opcode::CheckMaglevType
            | Opcode::PrepareForLoop
            | Opcode::WasmStackCheck
            | Opcode::WasmIncCoverageCounter
            | Opcode::GlobalGet
            | Opcode::GlobalSet
            | Opcode::RootConstant
            | Opcode::IsRootConstant
            | Opcode::Null
            | Opcode::IsNull
            | Opcode::AssertNotNull
            | Opcode::RttCanon
            | Opcode::WasmTypeCheck
            | Opcode::WasmTypeCast
            | Opcode::AnyConvertExtern
            | Opcode::ExternConvertAny
            | Opcode::WasmTypeAnnotation
            | Opcode::StructGet
            | Opcode::StructSet
            | Opcode::StructAtomicRMW
            | Opcode::ArrayGet
            | Opcode::ArraySet
            | Opcode::ArrayAtomicRMW
            | Opcode::ArrayLength
            | Opcode::WasmAllocateArray
            | Opcode::WasmAllocateStruct
            | Opcode::WasmRefFunc
            | Opcode::StringAsWtf16
            | Opcode::StringPrepareForGetCodeUnit
            | Opcode::ProcessWasmArgument
            | Opcode::Allocate
            | Opcode::MajorGCForCompilerTesting
            | Opcode::JSStackCheck
            | Opcode::LoadExternalPointer
            | Opcode::PendingLoopPhi
            | Opcode::MakeTuple
            | Opcode::Dead => {
                unreachable!();
            }
        }
    }

    pub unsafe fn zero_extends_word32_to_word64(this: *mut Self, node: OpIndex, recursion_depth: i32) -> bool {
        // To compute whether a Node sets its upper 32 bits to zero, there are three
        // cases.
        // 1. Phi node, with a computed result already available in phi_states_:
        //    Read the value from phi_states.
        // 2. Phi node, with no result available in phi_states_ yet:
        //    Recursively check its inputs, and store the result in phi_states.
        // 3. Anything else:
        //    Call the architecture-specific zero_extends_word32_to_word64_no_phis.

        // Limit recursion depth to avoid the possibility of stack overflow on very
        // large functions.
        let max_recursion_depth: i32 = 100;
        let phi = (*this).base.try_cast::<PhiOp, { OperationT::<PhiOp>::OPCODE as u8 }>(V::from_op_index(node));
        if !phi.is_null() {
            if recursion_depth == 0 {
                if ZoneVector::empty(&raw const (*this).phi_states) {
                    // This vector is lazily allocated because the majority of compilations
                    // never use it.
                    ZoneVector::assign_move(
                        &raw mut (*this).phi_states,
                        &mut ZoneVector::with_size_and_def(
                            (*this).node_count,
                            Upper32BitsState::NotYetChecked,
                            Self::zone(this),
                        ),
                    );
                }
            }
            let current = *ZoneVector::index_mut(&raw mut (*this).phi_states, node.id() as usize);
            if !matches!(current, Upper32BitsState::NotYetChecked) {
                return matches!(current, Upper32BitsState::Zero);
            }
            // If further recursion is prevented, we can't make any assumptions about
            // the output of this phi node.
            if recursion_depth >= max_recursion_depth {
                return false;
            }
            // Optimistically mark the current node as zero-extended so that we skip it
            // if we recursively visit it again due to a cycle. If this optimistic guess
            // is wrong, it will be corrected in mark_node_as_not_zero_extended.
            *ZoneVector::index_mut(&raw mut (*this).phi_states, node.id() as usize) = Upper32BitsState::Zero;
            for i in 0..(*phi).base.base.input_count as i32 {
                let input = OperationT::input_usize_4(phi as *const OperationT<PhiOp>, i as usize).base;
                if !Self::zero_extends_word32_to_word64(this, input, recursion_depth + 1) {
                    Self::mark_node_as_not_zero_extended(this, node);
                    return false;
                }
            }
            return true;
        }
        Self::zero_extends_word32_to_word64_no_phis(this, node)
    }

    pub unsafe fn mark_node_as_not_zero_extended(this: *mut Self, mut node: OpIndex) {
        if matches!(
            *ZoneVector::index_mut(&raw mut (*this).phi_states, node.id() as usize),
            Upper32BitsState::MayBeNonZero
        ) {
            return;
        }
        *ZoneVector::index_mut(&raw mut (*this).phi_states, node.id() as usize) = Upper32BitsState::MayBeNonZero;
        let mut worklist = ZoneVector::<OpIndex>::new((*this).zone);
        ZoneVector::push_back_copy(&raw mut worklist, &raw const node);
        while !ZoneVector::empty(&raw const worklist) {
            node = *ZoneVector::back_mut(&raw mut worklist);
            ZoneVector::pop_back(&raw mut worklist);
            // We may have previously marked some uses of this node as zero-extended,
            // but that optimistic guess was proven incorrect.
            let range = Self::turboshaft_uses(this, node);
            for use_ in rt::values(range.begin(), range.end()) {
                if matches!(
                    *ZoneVector::index_mut(&raw mut (*this).phi_states, use_.id() as usize),
                    Upper32BitsState::Zero
                ) {
                    *ZoneVector::index_mut(&raw mut (*this).phi_states, use_.id() as usize) =
                        Upper32BitsState::MayBeNonZero;
                    ZoneVector::push_back_copy(&raw mut worklist, &raw const use_);
                }
            }
        }
    }
}

pub unsafe fn get_frame_state_descriptor_internal(
    zone: *mut Zone,
    graph: *mut Graph,
    state: *const FrameStateOp,
) -> *mut FrameStateDescriptor {
    let state_info = (*(*state).data).frame_state_info;
    let parameters = FrameStateInfo::parameter_count(state_info);
    let max_arguments = FrameStateInfo::max_arguments(state_info);
    let locals = FrameStateInfo::local_count(state_info);
    let stack = FrameStateInfo::stack_count(state_info);
    let mut outer_state: *mut FrameStateDescriptor = ptr::null_mut();
    if (*state).inlined {
        outer_state = get_frame_state_descriptor_internal(
            zone,
            graph,
            Operation::cast_mut::<FrameStateOp>(Graph::get_mut(graph, FrameStateOp::parent_frame_state(state).base)),
        );
    }
    if matches!(FrameStateInfo::type_(state_info), FrameStateType::JSToWasmBuiltinContinuation) {
        let function_info = FrameStateInfo::function_info(state_info) as *const JSToWasmFrameStateFunctionInfo;
        return Zone::make_js_to_wasm_frame_state_descriptor(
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
    Zone::make_frame_state_descriptor(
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
    pub unsafe fn get_frame_state_descriptor(this: *mut Self, node: OpIndex) -> *mut FrameStateDescriptor {
        let state = Operation::cast_mut::<FrameStateOp>(Graph::get_mut(Self::turboshaft_graph(this), node))
            as *const FrameStateOp;
        let desc =
            get_frame_state_descriptor_internal(Self::instruction_zone(this), Self::turboshaft_graph(this), state);
        // Include the maximum stack size needed by each parent frame in the deopt
        // chain, as a parent frame may have another call site with more outgoing
        // arguments than the inlined call site leading to this frame state.
        let mut iter = desc;
        while !iter.is_null() {
            *(*this).max_unoptimized_frame_height = (*(*this).max_unoptimized_frame_height).max(
                FrameStateDescriptor::total_conservative_frame_size_in_bytes(iter)
                    .wrapping_add((FrameStateDescriptor::max_arguments(iter) as i32 * SYSTEM_POINTER_SIZE) as usize),
            );
            iter = FrameStateDescriptor::outer_state(iter);
        }
        desc
    }

    /// Swaps the two first input operands of the node, to help match shuffles
    /// to specific architectural instructions.
    pub unsafe fn swap_shuffle_inputs(this: *mut Self, view: *mut SimdShuffleView) {
        SimdShuffleView::swap_inputs(view);
    }

    pub unsafe fn for_turboshaft(
        ret: *mut Self,
        zone: *mut Zone,
        node_count: usize,
        linkage: *mut Linkage,
        sequence: *mut InstructionSequence,
        graph: *mut Graph,
        frame: *mut Frame,
        enable_switch_jump_table: EnableSwitchJumpTable,
        tick_counter: *mut TickCounter,
        broker: *mut JSHeapBroker,
        max_unoptimized_frame_height: *mut usize,
        max_pushed_argument_count: *mut usize,
        source_position_mode: SourcePositionMode,
        features: CpuFeatureSet,
        enable_scheduling: EnableScheduling,
        enable_roots_relative_addressing: EnableRootsRelativeAddressing,
        trace_turbo: EnableTraceTurboJson,
        ensure_deterministic_nan: EnsureDeterministicNan,
    ) {
        Self::construct(
            ret,
            zone,
            node_count,
            linkage,
            sequence,
            graph,
            Graph::source_positions_mut(graph),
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
pub unsafe fn get_flags_condition(
    node: OpIndex,
    selector: *mut InstructionSelector,
    supports_float_cmp: bool,
) -> optional<FlagsCondition> {
    let comparison = Operation::try_cast::<ComparisonOp, { OperationT::<ComparisonOp>::OPCODE as u8 }>(
        (*selector).base.get(V::from_op_index(node)),
    );
    if !comparison.is_null() {
        if representations::eq((*comparison).rep.base, RegisterRepresentation::word32().base)
            || representations::eq((*comparison).rep.base, RegisterRepresentation::word64().base)
            || representations::eq((*comparison).rep.base, RegisterRepresentation::tagged().base)
        {
            match (*comparison).kind {
                ComparisonOpKind::Equal => return optional::from_value(FlagsCondition::Equal),
                ComparisonOpKind::SignedLessThan => return optional::from_value(FlagsCondition::SignedLessThan),
                ComparisonOpKind::SignedLessThanOrEqual => {
                    return optional::from_value(FlagsCondition::SignedLessThanOrEqual);
                }
                ComparisonOpKind::UnsignedLessThan => return optional::from_value(FlagsCondition::UnsignedLessThan),
                ComparisonOpKind::UnsignedLessThanOrEqual => {
                    return optional::from_value(FlagsCondition::UnsignedLessThanOrEqual);
                }
            }
        } else if supports_float_cmp
            && (representations::eq((*comparison).rep.base, RegisterRepresentation::float32().base)
                || representations::eq((*comparison).rep.base, RegisterRepresentation::float64().base))
        {
            match (*comparison).kind {
                ComparisonOpKind::Equal => return optional::from_value(FlagsCondition::Equal),
                ComparisonOpKind::SignedLessThan => return optional::from_value(FlagsCondition::FloatLessThan),
                ComparisonOpKind::SignedLessThanOrEqual => {
                    return optional::from_value(FlagsCondition::FloatLessThanOrEqual);
                }
                _ => {
                    unreachable!();
                }
            }
        }
    }
    optional::<FlagsCondition>::from_nullopt_t_flags_condition(NULLOPT)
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
pub unsafe fn find_compare_chain(
    user: OpIndex,
    node: OpIndex,
    selector: *mut InstructionSelector,
    zone: *mut Zone,
    nodes: *mut ZoneVector<*mut CompareChainNode>,
    supports_float_cmp: bool,
    supports_test_pattern: bool,
) -> optional<*mut CompareChainNode> {
    let op = (*selector).base.get(V::from_op_index(node));
    if Operation::is_op_mask_t::<
        { OP_MASK_T_MASK_281470681743615 },
        { OpMaskT::<WordBinopOp, 0xffff000000ff, 17179869248>::VALUE },
    >(op)
        || Operation::is_op_mask_t::<
            { OP_MASK_T_MASK_281470681743615 },
            { OpMaskT::<WordBinopOp, 0xffff000000ff, 21474836544>::VALUE },
        >(op)
    {
        let binop = Operation::cast::<WordBinopOp>(op);
        let mut maybe_lhs = find_compare_chain(
            node,
            WordBinopOp::left(binop).base,
            selector,
            zone,
            nodes,
            supports_float_cmp,
            supports_test_pattern,
        );
        let mut maybe_rhs = find_compare_chain(
            node,
            WordBinopOp::right(binop).base,
            selector,
            zone,
            nodes,
            supports_float_cmp,
            supports_test_pattern,
        );
        if maybe_lhs.base.base.base.base.base.has_value() && maybe_rhs.base.base.base.base.base.has_value() {
            let lhs = *optional::value_mut(&raw mut maybe_lhs);
            let rhs = *optional::value_mut(&raw mut maybe_rhs);
            // Ensure we don't try to combine a logic operation with two logic inputs.
            if CompareChainNode::is_flag_setting(lhs) || CompareChainNode::is_flag_setting(rhs) {
                ZoneVector::push_back(nodes, &mut Zone::make_compare_chain_node(zone, node, lhs, rhs));
                return optional::from_value_ref(*ZoneVector::back_mut(nodes));
            }
        }
        // Ensure we remove any valid sub-trees that now cannot be used.
        ZoneVector::clear(nodes);
        return optional::<*mut CompareChainNode>::from_nullopt_t_nullopt_t(NULLOPT);
    } else if user.valid() && InstructionSelector::can_cover(selector, user, node) {
        let mut user_condition = get_flags_condition(node, selector, supports_float_cmp);
        if !user_condition.base.base.base.base.base.has_value() {
            return optional::<*mut CompareChainNode>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        let comparison = (*selector).base.cast::<ComparisonOp>(V::from_op_index(node));
        if matches!((*comparison).kind, ComparisonOpKind::Equal)
            && (*selector).base.match_integral_zero(ComparisonOp::right::<Any>(comparison))
        {
            // Check if this is a TEST pattern: Equal(BitwiseAnd(x, mask), 0).
            // If so, create a TEST leaf node instead of recursing into the
            // BitwiseAnd (which would be treated as a logical combiner).
            // Only architectures with a TEST-style conditional compare (x64's ctest)
            // may do this; others fall through to the negation path below.
            let left_op = (*selector).base.get(V::from_v(ComparisonOp::left::<Any>(comparison)));
            if supports_test_pattern
                && Operation::is_op_mask_t::<
                    { OP_MASK_T_MASK_281470681743615 },
                    { OpMaskT::<WordBinopOp, 0xffff000000ff, 17179869248>::VALUE },
                >(left_op)
                && InstructionSelector::can_cover(selector, node, ComparisonOp::left::<Any>(comparison).base)
            {
                return optional::from_value(Zone::make(
                    zone,
                    CompareChainNode::new(node, FlagsCondition::Equal, /* is_test= */ true),
                ));
            }
            let mut maybe_negated = find_compare_chain(
                node,
                ComparisonOp::left::<Any>(comparison).base,
                selector,
                zone,
                nodes,
                supports_float_cmp,
                supports_test_pattern,
            );
            if maybe_negated.base.base.base.base.base.has_value() {
                let negated = *optional::value_mut(&raw mut maybe_negated);
                CompareChainNode::mark_requires_negation(negated);
                return optional::from_value(negated);
            }
        }
        return optional::from_value(Zone::make(
            zone,
            CompareChainNode::new(node, *optional::value_mut(&raw mut user_condition), false),
        ));
    }
    optional::<*mut CompareChainNode>::from_nullopt_t_nullopt_t(NULLOPT)
}

/// Extract the operands for a flag-setting node. For TEST nodes,
/// the operands come from the inner BitwiseAnd; for CMP nodes,
/// they come directly from the ComparisonOp.
pub unsafe fn get_flag_setting_operands(
    node: *const CompareChainNode,
    selector: *mut InstructionSelector,
    out_lhs: *mut OpIndex,
    out_rhs: *mut OpIndex,
    out_rep: *mut RegisterRepresentation,
) {
    let cmp = CompareChainNode::node(node);
    let cmp_op = (*selector).base.cast::<ComparisonOp>(V::from_op_index(cmp));
    if CompareChainNode::is_test(node) {
        // TEST pattern: Equal(BitwiseAnd(x, mask), 0)
        // Operands are the BitwiseAnd's inputs.
        let and_op = Operation::cast::<WordBinopOp>((*selector).base.get(V::from_v(ComparisonOp::left::<Any>(cmp_op))));
        *out_lhs = WordBinopOp::left(and_op).base;
        *out_rhs = WordBinopOp::right(and_op).base;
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
pub unsafe fn combine_flag_setting_ops(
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
    if !CompareSequence::has_compare(sequence) {
        // This is the beginning of the conditional compare chain.
        rt::dcheck!(CompareChainNode::is_flag_setting(lhs));
        rt::dcheck!(CompareChainNode::is_flag_setting(rhs));
        // Allow architecture to reorder the initial cmp/ccmp pair for better
        // immediate encoding (e.g., ARM64 ccmp has smaller immediate range).
        if adjust_initial_order.is_some() {
            rt::known(adjust_initial_order)(&raw mut lhs, &raw mut rhs, selector);
        }
        let mut lhs_l = OpIndex::new();
        let mut lhs_r = OpIndex::new();
        let mut lhs_rep = RegisterRepresentation::new();
        get_flag_setting_operands(lhs, selector, &raw mut lhs_l, &raw mut lhs_r, &raw mut lhs_rep);
        let opcode: u32 = rt::known(get_opcode)(rt::same_bytes(lhs_rep), CompareChainNode::is_test(lhs));
        CompareSequence::initial_compare(sequence, CompareChainNode::node(lhs), lhs_l, lhs_r, opcode);
    }
    let is_logical_or = Operation::is_op_mask_t::<
        { OP_MASK_T_MASK_281470681743615 },
        { OpMaskT::<WordBinopOp, 0xffff000000ff, 21474836544>::VALUE },
    >((*selector).base.get(V::from_op_index(CompareChainNode::node(logic_node))));
    let ccmp_condition: FlagsCondition = if is_logical_or {
        negate_flags_condition(CompareChainNode::user_condition(lhs))
    } else {
        CompareChainNode::user_condition(lhs)
    };
    let mut default_flags: FlagsCondition = if is_logical_or {
        CompareChainNode::user_condition(rhs)
    } else {
        negate_flags_condition(CompareChainNode::user_condition(rhs))
    };
    // We canonicalise the chain so that the rhs is always a cmp, whereas lhs
    // will either be the initial cmp or the previous logic, now ccmp, op and
    // only provides ccmp_condition.
    let mut user_condition = CompareChainNode::user_condition(rhs);
    let mut rhs_l = OpIndex::new();
    let mut rhs_r = OpIndex::new();
    let mut rhs_rep = RegisterRepresentation::new();
    get_flag_setting_operands(rhs, selector, &raw mut rhs_l, &raw mut rhs_r, &raw mut rhs_rep);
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
    let code: u32 = rt::known(get_opcode)(rt::same_bytes(rhs_rep), CompareChainNode::is_test(rhs));
    CompareSequence::add_conditional_compare(sequence, code, ccmp_condition, default_flags, rhs_l, rhs_r);
    // Ensure the user_condition is kept up-to-date for the next ccmp/cset.
    CompareChainNode::set_condition(logic_node, user_condition);
}

/// Build a conditional compare chain from the given node.
/// Finds the compare chain, validates it, runs combine_flag_setting_ops on all
/// logic nodes, and computes the final condition. The caller is responsible
/// for emitting the actual instructions via an arch-specific VisitCompareChain.
pub unsafe fn try_build_conditional_compare_chain(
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
    if !FlagsContinuation::is_branch(cont) && !FlagsContinuation::is_trap(cont) {
        return false;
    }
    rt::dcheck!(
        matches!(FlagsContinuation::condition(cont), FlagsCondition::NotEqual)
            || matches!(FlagsContinuation::condition(cont), FlagsCondition::Equal)
    );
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
    let root = find_compare_chain(
        OpIndex::invalid(),
        node,
        selector,
        zone,
        &raw mut logic_nodes,
        supports_float_cmp,
        supports_test_pattern,
    );
    if !root.base.base.base.base.base.has_value() {
        return false;
    }
    if ZoneVector::size(&raw const logic_nodes) > FlagsContinuation::MAX_COMPARE_CHAIN_SIZE {
        return false;
    }
    if !CompareChainNode::is_legal_first_combine(*ZoneVector::front_mut(&raw mut logic_nodes)) {
        return false;
    }
    for logic_node in rt::values(ZoneVector::begin_mut(&raw mut logic_nodes), ZoneVector::end_mut(&raw mut logic_nodes))
    {
        combine_flag_setting_ops(
            logic_node,
            selector,
            sequence,
            get_opcode,
            adjust_initial_order,
            adjust_ccmp_operands,
        );
    }
    // DCHECK_LE(sequence->num_ccmps(), FlagsContinuation::MAX_COMPARE_CHAIN_SIZE);
    let final_cond = CompareChainNode::user_condition(*ZoneVector::back_mut(&raw mut logic_nodes));
    *condition = if matches!(FlagsContinuation::condition(cont), FlagsCondition::NotEqual) {
        final_cond
    } else {
        negate_flags_condition(final_cond)
    };
    true
}
