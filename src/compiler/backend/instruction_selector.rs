// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/instruction-selector.cc, src/compiler/backend/instruction-selector.h

use crate::copies::src::base::overflowing_math::negate_with_wraparound;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, is64};
use crate::include::v8_maybe::New;
use crate::lib::algorithm::{fill, find_2, reverse, rotate};
use crate::lib::array::array;
use crate::lib::iterator::ne;
use crate::lib::map::MapI32U32;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalBitVector, OptionalOpIndex, OptionalUseMap, __optional_destruct_base, __optional_storage_base,
    optional_2,
};
use crate::lib::string::string;
use crate::lib::tree::TreeNodeI32U32;
use crate::lib::tuple::{TupleVV, make_tuple_with_2_args, tuple_2};
use crate::lib::utility::{integer_sequence_2, make_pair_3, pair, swap_mut};
use crate::lib::vector::vector;
use crate::src::base::bit_field::{
    AccessModeField, ArchOpcodeField, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_25, BIT_FIELD_SHIFT_5,
    BitField, FlagsConditionField, FlagsModeField,
};
use crate::src::base::build_config::RETURN_ADDRESS_STACK_SLOT_COUNT;
use crate::src::base::container_utils::contains;
use crate::src::base::enum_set::CpuFeatureSet;
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::iterator::{iterator_range, reversed, reversed_iterator_range};
use crate::src::base::logging::{
    UNIMPLEMENTED_CODE_MESSAGE, check_ge, fatal, fatal_no_security_impact, unimplemented, unreachable, v8_fatal,
};
use crate::src::base::macros::arraysize;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::Vector;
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
    Constant, ExtendedPolicy, FrameStateDescriptor, Instruction, InstructionOperand, InstructionOperandKind,
    InstructionSequence, PhiInstruction, RpoNumber, StateValueList, StateValueListSlice, UnallocatedOperand,
    UnallocatedOperandLifetime, commute_flags_condition,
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
use crate::src::compiler::common_operator::TrapId;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::frame_states::{FrameStateType, JSToWasmFrameStateFunctionInfo};
use crate::src::compiler::globals::MemoryAccessKind;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, CallDescriptorKind, Linkage, bitnot};
use crate::src::compiler::machine_operator::StoreRepresentation;
use crate::src::compiler::turboshaft::{index, representations};
use crate::src::compiler::turboshaft::deopt_data::{FrameStateDataInstr, FrameStateDataIterator};
use crate::src::compiler::turboshaft::graph::{Block, Graph, OpIndexIterator};
use crate::src::compiler::turboshaft::index::{Any, AnyOrNone, EagerFrameState, OpIndex, V};
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    AtomicRMWOp, AtomicRMWOpBinOp, AtomicWord32PairOp, AtomicWord32PairOpKind, BranchOp, CallOp, ChangeOp,
    ChangeOpAssumption, ChangeOpKind, CheckExceptionOp, CommentOp, ComparisonOp, ComparisonOpKind, ConstantOp,
    ConstantOpKind, DeoptimizeIfOp, DeoptimizeOp, DidntThrowOp, EffectHandler, FloatBinopOp, FloatBinopOpKind,
    FloatUnaryOp, FloatUnaryOpKind, FrameConstantOp, FrameConstantOpKind, FrameStateOp, GotoOp, LoadOp, LoadOpKind,
    LoadTrustedPointerOp, OPERATION_T_OPCODE, OP_MASK_T_MASK_1095216660735, OP_MASK_T_MASK_281470681743615,
    OP_MASK_T_VALUE_4294967379, OP_MASK_T_VALUE_76, OP_MASK_T_VALUE_83, OpEffects, OpMaskT, Opcode, OperationT,
    OsrValueOp, OverflowCheckedBinopOp, OverflowCheckedBinopOpKind, OverflowCheckedUnaryOp, OverflowCheckedUnaryOpKind,
    ParameterOp, PhiOp, ProjectionOp, RetainOp, ReturnOp, SelectOp, ShiftOp, ShiftOpKind, Simd128BinopOp,
    Simd128BinopOpKind, Simd128ConstantOp, Simd128ExtractLaneOp, Simd128ExtractLaneOpKind, Simd128LaneMemoryOp,
    Simd128LaneMemoryOpMode, Simd128LoadPairDeinterleaveOp, Simd128LoadTransformOp, Simd128MoveLaneOp, Simd128ReduceOp,
    Simd128ReduceOpKind, Simd128ReplaceLaneOp, Simd128ReplaceLaneOpKind, Simd128ShiftOp, Simd128ShiftOpKind,
    Simd128ShuffleOp, Simd128ShuffleOpKind, Simd128SplatOp, Simd128SplatOpKind, Simd128TernaryOp, Simd128TernaryOpKind,
    Simd128TestOp, Simd128TestOpKind, Simd128UnaryOp, Simd128UnaryOpKind, Simd256BinopOp, Simd256BinopOpKind,
    Simd256ConstantOp, Simd256LoadTransformOp, Simd256ShiftOp, Simd256ShiftOpKind, Simd256SplatOp, Simd256SplatOpKind,
    Simd256TernaryOp, Simd256TernaryOpKind, Simd256UnaryOp, Simd256UnaryOpKind, StaticAssertOp, StoreOp, SwitchOp,
    TaggedBitcastOp, TaggedBitcastOpKind, TailCallOp, TrapIfOp, TryChangeOp, TryChangeOpKind, WasmTrapOp,
    Word32PairBinopOp, Word32PairBinopOpKind, Word64Add3Op, Word64AddSub128BinopOp, Word64AddSub128BinopOpKind,
    Word64MulWideOp, Word64MulWideOpKind, WordBinopOp, WordBinopOpKind, WordUnaryOp, WordUnaryOpKind, print_operation,
    should_skip_operation,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MAX_VALUE, MemoryRepresentation, MultiSwitch, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable;
use crate::src::compiler::turboshaft::utils::{
    MultiSwitchIntegral, any_of, eq, multi, multi_2, multi_bool, should_skip_optimization_step,
};
use crate::src::copies::base::logging::cmp_eq_impl_lhs_register_representation;
use crate::src::copies::base::overflowing_math::add_with_wraparound;
use crate::src::copies::lib::iterator::ne_op_index_iterator;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::numbers::conversions::is_smi_double;
use crate::src::objects::smi::Smi;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::printf;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    InstructionOperandVector, Instructions, IntVector, ZoneAbslFlatHashMapInstructionSelectorSum,
    ZoneAbslFlatHashMapU32U32, ZoneUnorderedMap, ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetInstructionSelectorSum, RawHashSetIteratorOpIndexFlatHashMapPolicyInstructionSelectorSum,
    RawHashSetU32U32FlatHashMapPolicy,
};
use rt::{Place as _, Ptr, Text as _};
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
    /// Only valid if mode == Flags_deoptimize*
    pub restored_input: OpIndex,
    /// Only valid if mode == Flags_branch*.
    pub true_block: Ptr<Block>,
    /// Only valid if mode == Flags_branch*.
    pub false_block: Ptr<Block>,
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
    pub unsafe fn construct(&self) {
        self.m().mode = FlagsMode::Flags_none;
        self.m().compares = array::<ConditionalCompare, 4>::new();
        self.m().feedback = FeedbackSource::new();
        self.m().frame_state_or_result = OpIndex::new();
        self.m().restored_input = OpIndex::new();
        self.m().true_value = OpIndex::new();
        self.m().false_value = OpIndex::new();
        self.m().hint = BranchHint::None;
    }

    #[inline]
    pub unsafe fn for_hinted_branch(
        condition: FlagsCondition,
        true_block: Ptr<Block>,
        false_block: Ptr<Block>,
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
    pub unsafe fn is_branch(&self) -> bool { matches!(self.mode, FlagsMode::Flags_branch) }

    #[inline]
    pub unsafe fn is_conditional_branch(&self) -> bool { matches!(self.mode, FlagsMode::Flags_conditional_branch) }

    #[inline]
    pub unsafe fn is_deoptimize(&self) -> bool { matches!(self.mode, FlagsMode::Flags_deoptimize) }

    #[inline]
    pub unsafe fn is_set(&self) -> bool { matches!(self.mode, FlagsMode::Flags_set) }

    #[inline]
    pub unsafe fn is_trap(&self) -> bool { matches!(self.mode, FlagsMode::Flags_trap) }

    #[inline]
    pub unsafe fn is_conditional_trap(&self) -> bool { matches!(self.mode, FlagsMode::Flags_conditional_trap) }

    #[inline]
    pub unsafe fn is_select(&self) -> bool { matches!(self.mode, FlagsMode::Flags_select) }

    #[inline]
    // DCHECK(!is_none());
    pub unsafe fn condition(&self) -> FlagsCondition { self.condition }

    #[inline]
    // DCHECK(is_deoptimize());
    pub unsafe fn reason(&self) -> DeoptimizeReason { self.reason }

    #[inline]
    // DCHECK(is_deoptimize());
    pub unsafe fn node_id(&self) -> u32 { self.node_id }

    #[inline]
    // DCHECK(is_deoptimize());
    pub unsafe fn feedback(&self) -> Ptr<FeedbackSource> { self.feedback.p() }

    #[inline]
    // DCHECK(is_deoptimize());
    pub unsafe fn frame_state(&self) -> OpIndex { self.frame_state_or_result }

    /// An input that the instruction overwrites with its output, and that the
    /// deoptimization exit restores. So the frame state doesn't need a copy of it.
    #[inline]
    // DCHECK(is_deoptimize());
    pub unsafe fn restored_input(&self) -> OpIndex { self.restored_input }

    #[inline]
    pub unsafe fn set_restored_input(&self, input: OpIndex) {
        rt::dcheck!(self.is_deoptimize());
        self.m().restored_input = input;
    }

    #[inline]
    // DCHECK(IsSet() || is_select());
    pub unsafe fn result(&self) -> OpIndex { self.frame_state_or_result }

    #[inline]
    // DCHECK(is_trap() || is_conditional_trap());
    pub unsafe fn trap_id(&self) -> TrapId { self.trap_id }

    #[inline]
    // DCHECK(is_branch() || is_conditional_branch());
    pub unsafe fn true_block(&self) -> Ptr<Block> { self.true_block }

    #[inline]
    // DCHECK(is_branch() || is_conditional_branch());
    pub unsafe fn false_block(&self) -> Ptr<Block> { self.false_block }

    #[inline]
    // DCHECK(is_select());
    pub unsafe fn true_value(&self) -> OpIndex { self.true_value }

    #[inline]
    // DCHECK(is_select());
    pub unsafe fn false_value(&self) -> OpIndex { self.false_value }

    #[inline]
    pub unsafe fn negate(&self) {
        // DCHECK(!is_none());
        rt::dcheck!(!self.is_conditional_trap() && !self.is_conditional_branch());
        self.m().condition = negate_flags_condition(self.condition);
    }

    #[inline]
    pub unsafe fn commute(&self) {
        // DCHECK(!is_none());
        rt::dcheck!(!self.is_conditional_trap() && !self.is_conditional_branch());
        self.m().condition = commute_flags_condition(self.condition);
    }

    #[inline]
    pub unsafe fn overwrite_and_negate_if_equal(&self, condition: FlagsCondition) {
        rt::dcheck!(matches!(self.condition, FlagsCondition::Equal | FlagsCondition::NotEqual));
        rt::dcheck!(!self.is_conditional_trap() && !self.is_conditional_branch());
        let negate = matches!(self.condition, FlagsCondition::Equal);
        self.m().condition = condition;
        if negate {
            self.negate();
        }
    }

    #[inline]
    pub unsafe fn overwrite_unsigned_if_signed(&self) {
        rt::dcheck!(!self.is_conditional_trap() && !self.is_conditional_branch());
        match self.condition {
            FlagsCondition::SignedLessThan => {
                self.m().condition = FlagsCondition::UnsignedLessThan;
            }
            FlagsCondition::SignedLessThanOrEqual => {
                self.m().condition = FlagsCondition::UnsignedLessThanOrEqual;
            }
            FlagsCondition::SignedGreaterThan => {
                self.m().condition = FlagsCondition::UnsignedGreaterThan;
            }
            FlagsCondition::SignedGreaterThanOrEqual => {
                self.m().condition = FlagsCondition::UnsignedGreaterThanOrEqual;
            }
            _ => {}
        }
    }

    /// Encodes this flags continuation into the given opcode.
    #[inline]
    pub unsafe fn encode(&self, mut opcode: u32) -> u32 {
        opcode |= FlagsModeField::encode(self.mode);
        if !matches!(self.mode, FlagsMode::Flags_none) {
            opcode |= FlagsConditionField::encode(self.condition);
        }
        opcode
    }

    #[inline]
    pub unsafe fn construct_with_mode(
        &self,
        mode: FlagsMode,
        condition: FlagsCondition,
        true_block: Ptr<Block>,
        false_block: Ptr<Block>,
        hint: BranchHint,
    ) {
        self.m().mode = mode;
        self.m().condition = condition;
        self.m().compares = array::<ConditionalCompare, 4>::new();
        self.m().feedback = FeedbackSource::new();
        self.m().frame_state_or_result = OpIndex::new();
        self.m().restored_input = OpIndex::new();
        self.m().true_block = true_block;
        self.m().false_block = false_block;
        self.m().true_value = OpIndex::new();
        self.m().false_value = OpIndex::new();
        self.m().hint = hint;
        rt::dcheck!(matches!(mode, FlagsMode::Flags_branch));
        rt::dcheck!(!true_block.is_null());
        rt::dcheck!(!false_block.is_null());
    }

    #[inline]
    pub unsafe fn construct_with_mode_and_reason(
        &self,
        mode: FlagsMode,
        condition: FlagsCondition,
        reason: DeoptimizeReason,
        node_id: u32,
        feedback: FeedbackSource,
        frame_state: OpIndex,
    ) {
        self.m().mode = mode;
        self.m().condition = condition;
        self.m().compares = array::<ConditionalCompare, 4>::new();
        self.m().reason = reason;
        self.m().node_id = node_id;
        self.m().feedback = feedback;
        self.m().frame_state_or_result = frame_state;
        self.m().restored_input = OpIndex::new();
        self.m().true_value = OpIndex::new();
        self.m().false_value = OpIndex::new();
        self.m().hint = BranchHint::None;
        rt::dcheck!(matches!(mode, FlagsMode::Flags_deoptimize));
        // NOTE: Tests might use this constructor with an invalid frame_state, which
        // is okay because it's never actually accessed.
    }

    #[inline]
    pub unsafe fn construct_with_condition(&self, condition: FlagsCondition, result: OpIndex) {
        self.m().mode = FlagsMode::Flags_set;
        self.m().condition = condition;
        self.m().compares = array::<ConditionalCompare, 4>::new();
        self.m().feedback = FeedbackSource::new();
        self.m().frame_state_or_result = result;
        self.m().restored_input = OpIndex::new();
        self.m().true_value = OpIndex::new();
        self.m().false_value = OpIndex::new();
        self.m().hint = BranchHint::None;
        rt::dcheck!(result.valid());
    }

    #[inline]
    pub unsafe fn construct_with_condition_and_trap_id(&self, condition: FlagsCondition, trap_id: TrapId) {
        self.m().mode = FlagsMode::Flags_trap;
        self.m().condition = condition;
        self.m().compares = array::<ConditionalCompare, 4>::new();
        self.m().feedback = FeedbackSource::new();
        self.m().frame_state_or_result = OpIndex::new();
        self.m().restored_input = OpIndex::new();
        self.m().trap_id = trap_id;
        self.m().true_value = OpIndex::new();
        self.m().false_value = OpIndex::new();
        self.m().hint = BranchHint::None;
    }

    #[inline]
    pub unsafe fn construct_with_condition_and_true_value(
        &self,
        condition: FlagsCondition,
        result: OpIndex,
        true_value: OpIndex,
        false_value: OpIndex,
    ) {
        self.m().mode = FlagsMode::Flags_select;
        self.m().condition = condition;
        self.m().compares = array::<ConditionalCompare, 4>::new();
        self.m().feedback = FeedbackSource::new();
        self.m().frame_state_or_result = result;
        self.m().restored_input = OpIndex::new();
        self.m().true_value = true_value;
        self.m().false_value = false_value;
        self.m().hint = BranchHint::None;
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
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().node = other.node;
        self.m().location = other.location;
        self.m().op = other.op;
        self.m().needs_decompression = other.needs_decompression;
        self.p()
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().node = other.node;
        self.m().location = other.location;
        self.m().op = other.op;
        self.m().needs_decompression = other.needs_decompression;
        self.p()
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
    pub zone: Ptr<Zone>,
    pub linkage: Ptr<Linkage>,
    pub sequence: Ptr<InstructionSequence>,
    pub source_positions: Ptr<GrowingOpIndexSidetable<SourcePosition>>,
    pub source_position_mode: SourcePositionMode,
    pub features: CpuFeatureSet,
    pub schedule: Ptr<Graph>,
    pub current_block: Ptr<Block>,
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
    pub scheduler: Ptr<InstructionScheduler>,
    pub enable_scheduling: EnableScheduling,
    pub enable_roots_relative_addressing: EnableRootsRelativeAddressing,
    pub enable_switch_jump_table: EnableSwitchJumpTable,
    pub state_values_cache:
        ZoneUnorderedMap<FrameStateInput, Ptr<CachedStateValues>, FrameStateInputHash, FrameStateInputEqual>,
    pub frame: Ptr<Frame>,
    pub instruction_selection_failed: bool,
    pub instr_origins: ZoneVector<pair<i32, i32>>,
    pub trace_turbo: EnableTraceTurboJson,
    pub ensure_deterministic_nan: EnsureDeterministicNan,
    pub tick_counter: Ptr<TickCounter>,
    /// The broker is only used for unparking the LocalHeap for diagnostic printing
    /// for failed StaticAsserts.
    pub broker: Ptr<JSHeapBroker>,
    /// Store the maximal unoptimized frame height and an maximal number of pushed
    /// arguments (for calls). Later used to apply an offset to stack checks.
    pub max_unoptimized_frame_height: Ptr<usize>,
    pub max_pushed_argument_count: Ptr<usize>,
    /// Turboshaft-adapter only.
    pub turboshaft_use_map: OptionalUseMap,
    /// Maps values to an addition of a constant to them. Computed for the first
    /// frame state that could use it.
    pub sums: OptionalOpIndex,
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

rt::derives!(InstructionSelector, base: OperationMatcher);

impl InstructionSelector {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.sums.destroy();
        self.turboshaft_use_map.destroy_2();
        self.state_values_cache.destroy();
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
    pub load: Ptr<LoadOp>,
    pub load_transform: Ptr<Simd128LoadTransformOp>,
    pub load_transform256: Ptr<Simd256LoadTransformOp>,
}

impl LoadView {
    #[inline]
    pub unsafe fn construct(&self, graph: Ptr<Graph>, node: OpIndex) {
        self.m().node = node;
        self.m().load = Ptr::null();
        self.m().load_transform = Ptr::null();
        self.m().load_transform256 = Ptr::null();
        match graph.get_mut(self.node).opcode {
            Opcode::Load => {
                self.m().load = (*graph.get_mut(self.node)).cast_mut::<LoadOp>();
            }
            Opcode::Simd128LoadTransform => {
                self.m().load_transform = (*graph.get_mut(self.node)).cast_mut::<Simd128LoadTransformOp>();
            }
            Opcode::Simd256LoadTransform => {
                self.m().load_transform256 = (*graph.get_mut(self.node)).cast_mut::<Simd256LoadTransformOp>();
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    // DCHECK_NOT_NULL(load);
    pub unsafe fn loaded_rep(&self) -> MachineType { self.load.machine_type() }

    #[inline]
    // DCHECK_NOT_NULL(load);
    pub unsafe fn ts_loaded_rep(&self) -> MemoryRepresentation { self.load.loaded_rep }

    #[inline]
    // DCHECK_NOT_NULL(load);
    pub unsafe fn ts_result_rep(&self) -> RegisterRepresentation { self.load.result_rep }

    #[inline]
    pub unsafe fn is_trapping(&self) -> bool {
        let t = self.kind();
        t.with_trap_handler()
    }

    #[inline]
    pub unsafe fn has_shared_base(&self) -> bool {
        let t = self.kind();
        t.shared_base_bit()
    }

    #[inline]
    pub unsafe fn kind(&self) -> LoadOpKind {
        if !self.load.is_null() {
            return self.load.kind;
        }
        if !self.load_transform.is_null() {
            return self.load_transform.load_kind;
        }
        if !self.load_transform256.is_null() {
            return self.load_transform256.load_kind;
        }
        unreachable!()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreView {
    pub node: OpIndex,
    pub op: Ptr<StoreOp>,
}

impl StoreView {
    #[inline]
    pub unsafe fn new(graph: Ptr<Graph>, node: OpIndex) -> Self {
        let mut this = Self { node, op: Ptr::null() };
        this.op = (*graph.get_mut(this.node)).cast_mut::<StoreOp>();
        this
    }

    #[inline]
    pub unsafe fn stored_rep(self) -> StoreRepresentation {
        StoreRepresentation::new(self.op.stored_rep.to_machine_type().representation(), self.op.write_barrier)
    }

    #[inline]
    pub unsafe fn ts_stored_rep(self) -> MemoryRepresentation { self.op.stored_rep }

    #[inline]
    pub unsafe fn memory_order(self) -> optional_2<u8> { self.op.memory_order() }

    #[inline]
    pub unsafe fn access_kind(self) -> MemoryAccessKind {
        if self.op.kind.with_trap_handler() { MemoryAccessKind::Trapping } else { MemoryAccessKind::Normal }
    }

    #[inline]
    pub unsafe fn is_atomic(self) -> bool { self.op.kind.is_atomic() }

    #[inline]
    pub unsafe fn base(self) -> OpIndex { self.op.base() }

    #[inline]
    pub unsafe fn index(self) -> index::OptionalOpIndex { self.op.index() }

    #[inline]
    pub unsafe fn value(self) -> OpIndex { self.op.value() }

    #[inline]
    pub unsafe fn trusted_pointer_tag(self) -> TrustedPointerTag { self.op.trusted_pointer_tag() }

    #[inline]
    pub unsafe fn displacement(self) -> i32 {
        let mut offset = self.op.offset;
        if self.op.kind.tagged_base_bit() {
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
    pub unsafe fn element_size_log2(self) -> u8 { self.op.element_size_log2 }

    #[inline]
    pub unsafe fn to_op_index(self) -> OpIndex { self.node }
}

/// TODO(391750831): Inline this.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimdShuffleView {
    pub node: OpIndex,
    pub inputs: array<OpIndex, 2>,
    pub shuffle: array<u8, 16>,
}

impl SimdShuffleView {
    #[inline]
    pub unsafe fn new(graph: Ptr<Graph>, node: OpIndex) -> Self {
        let mut this = Self { node, inputs: array::new(), shuffle: rt::room!(array<u8, 16>) };
        let op = (*graph.get(node)).cast::<Simd128ShuffleOp>();
        this.inputs = array::<OpIndex, 2> { __elems: [op.left().base, op.right().base] };
        this.shuffle = op.shuffle;
        this
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<u8> { self.shuffle.data() }

    #[inline]
    pub unsafe fn input(&self, index: i32) -> OpIndex { *self.inputs.index(index as usize) }

    #[inline]
    pub unsafe fn swap_inputs(&self) { swap_mut(self.inputs.index_mut(0), self.inputs.index_mut(1)); }

    #[inline]
    pub unsafe fn duplicate_first_input(&self) { *self.inputs.index_mut(1).m() = *self.inputs.index_mut(0); }

    /// Looks at another shuffle that gives the same result.
    #[inline]
    pub unsafe fn replace(&self, left: OpIndex, right: OpIndex, shuffle: Ptr<array<u8, 16>>) {
        self.m().inputs = array::<OpIndex, 2> { __elems: [left, right] };
        self.m().shuffle = *shuffle;
    }

    #[inline]
    pub unsafe fn to_op_index(&self) -> OpIndex { self.node }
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

/// The result of an addition of a constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelectorSum {
    pub index: OpIndex,
    pub constant: i32,
}

impl InstructionSelector {
    // ===========================================================================
    // ============== Architecture-independent CPU feature methods. ==============
    // ===========================================================================

    #[inline]
    pub unsafe fn is_supported(&self, f: CpuFeature) -> bool { self.features.contains(f) }

    /// Checks if {node} is currently live.
    #[inline]
    pub unsafe fn is_live(&self, node: OpIndex) -> bool { !self.is_defined(node) && self.is_used(node) }

    /// Checks if {node} is currently live, ignoring the is_required_when_unused
    /// effect.
    #[inline]
    pub unsafe fn is_really_live(&self, node: OpIndex) -> bool { !self.is_defined(node) && self.is_really_used(node) }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.sequence().isolate() }

    #[inline]
    pub unsafe fn inputs(&self, node: OpIndex) -> TupleVV<V<Any>> {
        let op = (*self).cast::<WordBinopOp>(V::from_op_index(node));
        self.inputs_impl(op, rt::zeroed!(integer_sequence_2<usize>))
    }

    #[inline]
    pub unsafe fn inputs_impl(&self, op: Ptr<WordBinopOp>, p2: integer_sequence_2<usize>) -> TupleVV<V<Any>> {
        make_tuple_with_2_args::<V<Any>, V<Any>, _, _, _>(op.input(0), op.input(1))
    }

    /// Records that this trapping_load node can be deleted if not used, even
    /// though it has a required_when_unused effect.
    #[inline]
    pub unsafe fn set_trapping_load_to_remove(&self, node: OpIndex) {
        rt::dcheck!(self.is_trapping_load(node));
        (*self.trapping_loads_to_remove.arrow_mut_2()).add(node.id() as i32);
    }

    /// Records that this node embeds a trapping_load as operand, and so it is
    /// itself a trapping instruction, for which we'll need to record the source
    /// position.
    #[inline]
    pub unsafe fn mark_as_trapping_instruction(&self, node: OpIndex) {
        (*self.additional_trapping_instructions.arrow_mut_2()).add(node.id() as i32);
    }

    #[inline]
    pub unsafe fn block_terminator(&self, block: Ptr<Block>) -> OpIndex { self.schedule.previous_index(block.end()) }

    /// TODO(nicohartmann): Maybe we should get rid of this.
    #[inline]
    pub unsafe fn turboshaft_graph(&self) -> Ptr<Graph> { self.schedule }

    #[inline]
    pub unsafe fn block(&self, schedule: Ptr<Graph>, node: OpIndex) -> Ptr<Block> {
        // TODO(nicohartmann@): This might be too slow and we should consider
        // precomputing.
        schedule.get_block_index_mut(schedule.block_of(node))
    }

    #[inline]
    pub unsafe fn rpo_number(&self, block: Ptr<Block>) -> RpoNumber { RpoNumber::from_int(block.index().id() as i32) }

    #[inline]
    pub unsafe fn rpo_order(&self, schedule: Ptr<Graph>) -> Ptr<ZoneVector<Ptr<Block>>> { schedule.blocks_vector() }

    #[inline]
    pub unsafe fn is_loop_header(&self, block: Ptr<Block>) -> bool { block.is_loop() }

    #[inline]
    pub unsafe fn predecessor_at(&self, block: Ptr<Block>, index: usize) -> Ptr<Block> {
        rt::object!(SmallVector<Ptr<Block>, 8>, t = block.predecessors());
        *t.index_mut(index)
    }

    #[inline]
    pub unsafe fn nodes(&self, block: Ptr<Block>) -> iterator_range<OpIndexIterator> {
        self.schedule.operation_indices(block)
    }

    #[inline]
    pub unsafe fn is_heap_constant(&self, node: OpIndex) -> bool {
        let constant = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::from_op_index(node));
        if constant.is_null() {
            return false;
        }
        matches!(constant.kind, ConstantOpKind::HeapObject)
    }

    #[inline]
    pub unsafe fn is_external_constant(&self, node: OpIndex) -> bool {
        let constant = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::from_op_index(node));
        if constant.is_null() {
            return false;
        }
        matches!(constant.kind, ConstantOpKind::External)
    }

    #[inline]
    pub unsafe fn is_relocatable_wasm_constant(&self, node: OpIndex) -> bool {
        let constant = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::from_op_index(node));
        if constant.is_null() {
            return false;
        }
        eq(
            constant.kind,
            any_of::<tuple_2<Ptr<ConstantOpKind>, Ptr<ConstantOpKind>>>::new(
                Ptr::to(&mut ConstantOpKind::RelocatableWasmCall),
                Ptr::to(&mut ConstantOpKind::RelocatableWasmStubCall),
            ),
        )
    }

    #[inline]
    pub unsafe fn is_load_or_load_immutable(&self, node: OpIndex) -> bool {
        matches!(self.get(V::from_op_index(node)).opcode, Opcode::Load)
    }

    #[inline]
    pub unsafe fn is_load(&self, node: OpIndex) -> bool {
        let op = self.get(V::from_op_index(node));
        op.is::<{ OperationT::<LoadOp>::OPCODE as u8 }>()
            || op.is::<{ OperationT::<Simd128LoadTransformOp>::OPCODE as u8 }>()
            || op.is::<{ OperationT::<Simd256LoadTransformOp>::OPCODE as u8 }>()
    }

    #[inline]
    pub unsafe fn load_view(&self, node: OpIndex) -> LoadView {
        rt::dcheck!(self.is_load(node));
        rt::local!(v = LoadView::construct(self.schedule, node));
        *v
    }

    #[inline]
    pub unsafe fn store_view(&self, node: OpIndex) -> StoreView { StoreView::new(self.schedule, node) }

    #[inline]
    pub unsafe fn simd_shuffle_view(&self, node: OpIndex) -> SimdShuffleView {
        SimdShuffleView::new(self.schedule, node)
    }

    #[inline]
    pub unsafe fn use_instruction_scheduling(&self) -> bool {
        !matches!(self.enable_scheduling, EnableScheduling::DisableScheduling)
            && InstructionScheduler::scheduler_supported()
    }

    #[inline]
    pub unsafe fn mark_as_representation(&self, rep: RegisterRepresentation, node: OpIndex) {
        self.mark_as_representation_machine_representation_op_index(rep.machine_representation(), node);
    }

    #[inline]
    pub unsafe fn mark_as_word32(&self, node: OpIndex) {
        self.mark_as_representation_machine_representation_op_index(MachineRepresentation::Word32, node);
    }

    #[inline]
    pub unsafe fn mark_as_word64(&self, node: OpIndex) {
        self.mark_as_representation_machine_representation_op_index(MachineRepresentation::Word64, node);
    }

    #[inline]
    pub unsafe fn mark_as_float32(&self, node: OpIndex) {
        self.mark_as_representation_machine_representation_op_index(MachineRepresentation::Float32, node);
    }

    #[inline]
    pub unsafe fn mark_as_float64(&self, node: OpIndex) {
        self.mark_as_representation_machine_representation_op_index(MachineRepresentation::Float64, node);
    }

    #[inline]
    pub unsafe fn mark_as_simd128(&self, node: OpIndex) {
        self.mark_as_representation_machine_representation_op_index(MachineRepresentation::Simd128, node);
    }

    #[inline]
    pub unsafe fn mark_as_simd256(&self, node: OpIndex) {
        self.mark_as_representation_machine_representation_op_index(MachineRepresentation::Simd256, node);
    }

    #[inline]
    pub unsafe fn mark_as_tagged(&self, node: OpIndex) {
        self.mark_as_representation_machine_representation_op_index(MachineRepresentation::Tagged, node);
    }

    #[inline]
    pub unsafe fn mark_as_compressed(&self, node: OpIndex) {
        self.mark_as_representation_machine_representation_op_index(MachineRepresentation::Compressed, node);
    }

    /// Canonicalize shuffles to make pattern matching simpler. Returns the shuffle
    /// indices, and a boolean indicating if the shuffle is a swizzle (one input).
    #[inline]
    pub unsafe fn canonicalize_shuffle(&self, view: Ptr<SimdShuffleView>, shuffle: Ptr<u8>, is_swizzle: Ptr<bool>) {
        // Get raw shuffle indices.
        // DCHECK(view.isSimd128());
        rt::memcpy_inline(shuffle.cast::<rt::c_void>(), view.data().cast::<rt::c_void>(), 16usize);
        let mut needs_swap = false;
        let inputs_equal = self.get_virtual_register(view.input(0)) == self.get_virtual_register(view.input(1));
        SimdShuffle::canonicalize_shuffle::<16>(inputs_equal, shuffle, needs_swap.p(), is_swizzle);
        if needs_swap {
            self.swap_shuffle_inputs(view);
        }
        // Duplicate the first input; for some shuffles on some architectures, it's
        // easiest to implement a swizzle as a shuffle so it might be used.
        if *is_swizzle {
            view.duplicate_first_input();
        }
    }

    // ===========================================================================

    #[inline]
    pub unsafe fn schedule(&self) -> Ptr<Graph> { self.schedule }

    #[inline]
    pub unsafe fn linkage(&self) -> Ptr<Linkage> { self.linkage }

    #[inline]
    pub unsafe fn sequence(&self) -> Ptr<InstructionSequence> { self.sequence }

    #[inline]
    // DCHECK(turboshaft_use_map.has_value());
    pub unsafe fn turboshaft_uses(&self, node: OpIndex) -> Vector<OpIndex> {
        self.turboshaft_use_map.arrow_2().uses(node)
    }

    #[inline]
    pub unsafe fn instruction_zone(&self) -> Ptr<Zone> { self.sequence().zone() }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn set_instruction_selection_failed(&self) { self.m().instruction_selection_failed = true; }

    #[inline]
    pub unsafe fn instruction_selection_failed(&self) -> bool { self.instruction_selection_failed }
}

impl InstructionSelectorSum {
    #[inline]
    pub unsafe fn new() -> Self { Self { index: OpIndex::new(), constant: 0 } }
}

impl rt::Destroy for InstructionSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstructionSelector) { InstructionSelector::destroy(&*this) }
}

rt::forward!(InstructionSelectorSum as New: new() -> Self = Self::new);

impl InstructionSelector {
    pub unsafe fn construct(
        &self,
        mut zone: Ptr<Zone>,
        node_count: usize,
        linkage: Ptr<Linkage>,
        sequence: Ptr<InstructionSequence>,
        schedule: Ptr<Graph>,
        source_positions: Ptr<GrowingOpIndexSidetable<SourcePosition>>,
        frame: Ptr<Frame>,
        enable_switch_jump_table: EnableSwitchJumpTable,
        tick_counter: Ptr<TickCounter>,
        broker: Ptr<JSHeapBroker>,
        max_unoptimized_frame_height: Ptr<usize>,
        max_pushed_argument_count: Ptr<usize>,
        source_position_mode: SourcePositionMode,
        features: CpuFeatureSet,
        enable_scheduling: EnableScheduling,
        enable_roots_relative_addressing: EnableRootsRelativeAddressing,
        trace_turbo: EnableTraceTurboJson,
        ensure_deterministic_nan: EnsureDeterministicNan,
    ) {
        *self.p().cast::<OperationMatcher>().m() = OperationMatcher::new(schedule);
        self.m().zone = zone;
        self.m().linkage = linkage;
        self.m().sequence = sequence;
        self.m().source_positions = source_positions;
        self.m().source_position_mode = source_position_mode;
        self.m().features = features;
        self.m().schedule = schedule;
        self.m().current_block = Ptr::null();
        self.m().instructions = Instructions::new(zone);
        self.m().continuation_inputs = InstructionOperandVector::new(sequence.zone());
        self.m().continuation_outputs = InstructionOperandVector::new(sequence.zone());
        self.m().continuation_temps = InstructionOperandVector::new(sequence.zone());
        self.defined.construct_with_length(node_count as i32, zone);
        self.used.construct_with_length(node_count as i32, zone);
        self.m().effect_level = IntVector::with_size_and_def(node_count, 0, zone);
        self.m().virtual_registers =
            IntVector::with_size_and_def(node_count, InstructionOperand::INVALID_VIRTUAL_REGISTER, zone);
        self.m().virtual_register_rename = IntVector::new(zone);
        self.m().scheduler = Ptr::null();
        self.m().enable_scheduling = enable_scheduling;
        self.m().enable_roots_relative_addressing = enable_roots_relative_addressing;
        self.m().enable_switch_jump_table = enable_switch_jump_table;
        self.state_values_cache.construct(zone, 0);
        self.m().frame = frame;
        self.m().instruction_selection_failed = false;
        self.m().instr_origins = ZoneVector::<pair<i32, i32>>::new(sequence.zone());
        self.m().trace_turbo = trace_turbo;
        self.m().ensure_deterministic_nan = ensure_deterministic_nan;
        self.m().tick_counter = tick_counter;
        self.m().broker = broker;
        self.m().max_unoptimized_frame_height = max_unoptimized_frame_height;
        self.m().max_pushed_argument_count = max_pushed_argument_count;
        self.m().turboshaft_use_map = OptionalUseMap::new();
        self.m().sums = OptionalOpIndex::new();
        self.m().trapping_loads_to_remove = OptionalBitVector::new();
        self.m().additional_trapping_instructions = OptionalBitVector::new();
        self.m().node_count = node_count;
        self.m().phi_states = ZoneVector::<Upper32BitsState>::new(zone);
        self.m().params_to_decompress = ZoneVector::<pair<OpIndex, i32>>::new(zone);
        self.m().param_instructions_start = -1;
        self.turboshaft_use_map.emplace(self.schedule, zone.p());
        self.trapping_loads_to_remove.emplace(Ptr::to(&mut (node_count as i32)), zone.p());
        self.additional_trapping_instructions.emplace(Ptr::to(&mut (node_count as i32)), zone.p());
        rt::dcheck!(*max_unoptimized_frame_height == 0); // Caller-initialized.
        self.instructions.reserve(node_count);
        self.continuation_inputs.reserve(5);
        self.continuation_outputs.reserve(2);
        if !matches!(self.trace_turbo, EnableTraceTurboJson::DisableTraceTurboJson) {
            self.instr_origins.assign(node_count, Ptr::to(&mut pair::<i32, i32>::with_u1(-1, 0)));
        }
    }

    /// Visit code for the entire graph with the included schedule.
    pub unsafe fn select_instructions(&self) -> optional_2<BailoutReason> {
        // Mark the inputs of all phis in loop headers as used.
        rt::local!(blocks = ZoneVector::<Ptr<Block>>::construct_copy(self.rpo_order(self.schedule())));
        for at_1 in rt::each(blocks.begin_mut(), blocks.end_mut()) {
            let block = *at_1;
            if !self.is_loop_header(block) {
                continue;
            }
            // DCHECK_LE(2u, predecessor_count(block));
            let range = self.nodes(block);
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                'next: {
                    let node = begin.deref();
                    let phi = self.try_cast::<PhiOp, { OperationT::<PhiOp>::OPCODE as u8 }>(V::from_op_index(node));
                    if phi.is_null() {
                        break 'next;
                    }
                    // Mark all inputs as used.
                    let range_2 = phi.inputs_phi_op();
                    for input in rt::values(range_2.begin(), range_2.end()) {
                        self.mark_as_used(input);
                    }
                }
                begin.inc();
            }
        }
        // Visit each basic block in post order.
        let range = reversed(blocks);
        let begin = range.begin_2();
        let end_2 = range.end_2();
        while ne(begin, end_2) {
            let block = *begin.deref();
            self.visit_block(block);
            if self.instruction_selection_failed() {
                return optional_2::from_value(BailoutReason::TurbofanCodeGenerationFailed);
            }
            begin.inc();
        }
        // Schedule the selected instructions.
        if self.use_instruction_scheduling() {
            self.m().scheduler = self.zone().make_instruction_scheduler(self.zone(), self.sequence());
        }
        for at_5 in rt::each(blocks.begin_mut(), blocks.end_mut()) {
            let block = *at_5;
            let instruction_block = self.sequence().instruction_block_at_mut(self.rpo_number(block));
            let mut i: usize = 0;
            while i < instruction_block.phis().size() {
                self.update_renames_in_phi(instruction_block.phi_at(i));
                i += 1;
            }
            let end = instruction_block.code_end() as usize;
            let mut start = instruction_block.code_start() as usize;
            rt::dcheck!(end <= start);
            self.start_block(self.rpo_number(block));
            if end != start {
                while {
                    let v = start;
                    start = v.wrapping_sub(1);
                    v
                } > end.wrapping_add(1)
                {
                    self.update_renames(*self.instructions.index_mut(start));
                    self.add_instruction(*self.instructions.index_mut(start));
                }
                self.update_renames(*self.instructions.index_mut(end));
            }
            let terminator = *self.instructions.index_mut(end);
            self.end_block(self.rpo_number(block), terminator);
        }
        optional_2::from_nullopt_t(NULLOPT)
    }

    pub unsafe fn find_sums(&self) {
        self.sums.emplace_with_arg_2::<Ptr<Zone>, Ptr<Zone>>(Ptr::to(&mut self.zone()));
        let range = self.schedule().all_operations_mut();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let op = begin.deref();
                let binop = op.try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>();
                let left: OpIndex;
                let right: OpIndex;
                let rep: WordRepresentation;
                let is_add: bool;
                if !binop.is_null() {
                    if !eq(
                        binop.kind,
                        any_of::<tuple_2<Ptr<WordBinopOpKind>, Ptr<WordBinopOpKind>>>::new(
                            Ptr::to(&mut WordBinopOpKind::Add),
                            Ptr::to(&mut WordBinopOpKind::Sub),
                        ),
                    ) {
                        break 'next;
                    }
                    left = binop.left().base;
                    right = binop.right().base;
                    rep = binop.rep;
                    is_add = matches!(binop.kind, WordBinopOpKind::Add);
                } else {
                    let projection = op.try_cast::<ProjectionOp, { OperationT::<ProjectionOp>::OPCODE as u8 }>();
                    if !projection.is_null() {
                        if projection.index != 0 {
                            break 'next;
                        }
                        let checked_binop = self
                            .get(V::<AnyOrNone>::from_v_any(projection.input()))
                            .try_cast::<OverflowCheckedBinopOp, { OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 }>(
                        );
                        if checked_binop.is_null()
                            || matches!(checked_binop.kind, OverflowCheckedBinopOpKind::SignedMul)
                        {
                            break 'next;
                        }
                        left = checked_binop.left().base;
                        right = checked_binop.right().base;
                        rep = checked_binop.rep;
                        is_add = matches!(checked_binop.kind, OverflowCheckedBinopOpKind::SignedAdd);
                    } else {
                        break 'next;
                    }
                }
                // The second condition excludes implicit truncations.
                if representations::ne(rep.base.base, WordRepresentation::word32().base.base)
                    || representations::ne(
                        self.get(V::from_op_index(left)).outputs_rep().index(0).base,
                        RegisterRepresentation::word32().base,
                    )
                {
                    break 'next;
                }
                let mut constant: i32 = 0;
                if !self.match_integral_word32_constant_i32(V::from_op_index(right), constant.p()) {
                    break 'next;
                }
                if !is_add {
                    constant = negate_with_wraparound(constant);
                }
                *raw_hash_map::<RawHashSetInstructionSelectorSum>::index_flat_hash_map_policy::<
                    OpIndex,
                    InstructionSelectorSum,
                    OpIndex,
                    RawHashSetIteratorOpIndexFlatHashMapPolicyInstructionSelectorSum,
                >(&*self.sums.deref_mut(), left.p())
                .m() = InstructionSelectorSum { index: self.schedule().index(op), constant };
            }
            begin.inc();
        }
    }

    /// If {value} isn't needed after the current instruction, but {value + c} is,
    /// and is already computed there, returns the latter and sets {offset} to -c.
    pub unsafe fn find_live_value_with_offset(&self, mut value: OpIndex, offset: Ptr<i32>) -> index::OptionalOpIndex {
        if self.is_live(value) {
            return index::OptionalOpIndex::nullopt();
        }
        if !__optional_storage_base::<
            ZoneAbslFlatHashMapInstructionSelectorSum,
            __optional_destruct_base<ZoneAbslFlatHashMapInstructionSelectorSum>,
        >::has_value(&self.sums.base)
        {
            self.find_sums();
        }
        // Loops that have been unrolled add a constant several times.
        let mut constant: i32 = 0;
        for _ in 0..MAX_ADDITIONS {
            let it = RawHashSetInstructionSelectorSum::find_mut::<
                OpIndex,
                map_slot_type<OpIndex, InstructionSelectorSum>,
                (),
            >(&*self.sums.arrow_mut_2(), value.p());
            if raw_hash_set::eq(
                it.p(),
                Ptr::to(
                    &mut RawHashSetInstructionSelectorSum::end_mut::<map_slot_type<OpIndex, InstructionSelectorSum>>(
                        &*self.sums.arrow_mut_2(),
                    ),
                ),
            ) {
                break;
            }
            value = it.arrow().second.index;
            constant = add_with_wraparound(constant, it.arrow().second.constant);
            // Instructions are selected backwards, so what is already defined comes
            // from the current instruction or from a later one.
            let projection = self
                .get(V::from_op_index(value))
                .try_cast::<ProjectionOp, { OperationT::<ProjectionOp>::OPCODE as u8 }>();
            if self.is_defined(if !projection.is_null() { projection.input().base } else { value }) {
                break;
            }
            // The addition has to be on every path to the current instruction. So it has
            // been done with the current {value}, in loops too.
            let block = self.schedule().get_block_index_mut(self.schedule().block_of(value));
            if self.current_block.get_common_dominator(block.cast()) != block {
                break;
            }
            // Translations can't encode the smallest integer.
            if self.is_live(value) && constant != i32::MIN {
                *offset.m() = negate_with_wraparound(constant);
                return index::OptionalOpIndex::from_op_index(value);
            }
        }
        index::OptionalOpIndex::nullopt()
    }
}

/// Loops that have been unrolled add a constant several times.
pub const MAX_ADDITIONS: i32 = 8;

impl InstructionSelector {
    pub unsafe fn start_block(&self, rpo: RpoNumber) {
        if self.use_instruction_scheduling() {
            rt::dcheck!(!self.scheduler.is_null());
            self.scheduler.start_block(rpo);
        } else {
            self.sequence().start_block(rpo);
        }
    }

    pub unsafe fn end_block(&self, rpo: RpoNumber, terminator: Ptr<Instruction>) {
        if self.use_instruction_scheduling() {
            rt::dcheck!(!self.scheduler.is_null());
            self.scheduler.end_block(rpo, terminator);
        } else {
            self.sequence().end_block_with_terminator(rpo, terminator);
        }
    }

    pub unsafe fn add_instruction(&self, instr: Ptr<Instruction>) {
        if self.use_instruction_scheduling() {
            rt::dcheck!(!self.scheduler.is_null());
            self.scheduler.add_instruction(instr);
        } else {
            self.sequence().add_instruction(instr);
        }
    }

    // ===========================================================================
    // ============= Architecture-independent code emission methods. =============
    // ===========================================================================

    pub unsafe fn emit_u32(
        &self,
        opcode: u32,
        mut output: InstructionOperand,
        temp_count: usize,
        temps: Ptr<InstructionOperand>,
    ) -> Ptr<Instruction> {
        let output_count = if output.is_invalid() { 0i32 } else { 1i32 } as usize;
        self.emit_u32_usize(opcode, output_count, output.p(), 0, Ptr::null(), temp_count, temps)
    }

    pub unsafe fn emit_u32_instruction_operand(
        &self,
        opcode: u32,
        mut output: InstructionOperand,
        mut a: InstructionOperand,
        temp_count: usize,
        temps: Ptr<InstructionOperand>,
    ) -> Ptr<Instruction> {
        let output_count = if output.is_invalid() { 0i32 } else { 1i32 } as usize;
        self.emit_u32_usize(opcode, output_count, output.p(), 1, a.p(), temp_count, temps)
    }

    pub unsafe fn emit_u32_2_instruction_operands(
        &self,
        opcode: u32,
        mut output: InstructionOperand,
        a: InstructionOperand,
        b: InstructionOperand,
        temp_count: usize,
        temps: Ptr<InstructionOperand>,
    ) -> Ptr<Instruction> {
        let output_count = if output.is_invalid() { 0i32 } else { 1i32 } as usize;
        let mut inputs: [InstructionOperand; 2] = [a, b];
        let input_count: usize = arraysize!(inputs);
        self.emit_u32_usize(opcode, output_count, output.p(), input_count, inputs.p().cast(), temp_count, temps)
    }

    pub unsafe fn emit_u32_3_instruction_operands(
        &self,
        opcode: u32,
        mut output: InstructionOperand,
        a: InstructionOperand,
        b: InstructionOperand,
        c: InstructionOperand,
        temp_count: usize,
        temps: Ptr<InstructionOperand>,
    ) -> Ptr<Instruction> {
        let output_count = if output.is_invalid() { 0i32 } else { 1i32 } as usize;
        let mut inputs: [InstructionOperand; 3] = [a, b, c];
        let input_count: usize = arraysize!(inputs);
        self.emit_u32_usize(opcode, output_count, output.p(), input_count, inputs.p().cast(), temp_count, temps)
    }

    pub unsafe fn emit_u32_4_instruction_operands(
        &self,
        opcode: u32,
        mut output: InstructionOperand,
        a: InstructionOperand,
        b: InstructionOperand,
        c: InstructionOperand,
        d: InstructionOperand,
        temp_count: usize,
        temps: Ptr<InstructionOperand>,
    ) -> Ptr<Instruction> {
        let output_count = if output.is_invalid() { 0i32 } else { 1i32 } as usize;
        let mut inputs: [InstructionOperand; 4] = [a, b, c, d];
        let input_count: usize = arraysize!(inputs);
        self.emit_u32_usize(opcode, output_count, output.p(), input_count, inputs.p().cast(), temp_count, temps)
    }

    pub unsafe fn emit_u32_5_instruction_operands(
        &self,
        opcode: u32,
        mut output: InstructionOperand,
        a: InstructionOperand,
        b: InstructionOperand,
        c: InstructionOperand,
        d: InstructionOperand,
        e: InstructionOperand,
        temp_count: usize,
        temps: Ptr<InstructionOperand>,
    ) -> Ptr<Instruction> {
        let output_count = if output.is_invalid() { 0i32 } else { 1i32 } as usize;
        let mut inputs: [InstructionOperand; 5] = [a, b, c, d, e];
        let input_count: usize = arraysize!(inputs);
        self.emit_u32_usize(opcode, output_count, output.p(), input_count, inputs.p().cast(), temp_count, temps)
    }

    pub unsafe fn emit_u32_6_instruction_operands(
        &self,
        opcode: u32,
        mut output: InstructionOperand,
        a: InstructionOperand,
        b: InstructionOperand,
        c: InstructionOperand,
        d: InstructionOperand,
        e: InstructionOperand,
        f: InstructionOperand,
        temp_count: usize,
        temps: Ptr<InstructionOperand>,
    ) -> Ptr<Instruction> {
        let output_count = if output.is_invalid() { 0i32 } else { 1i32 } as usize;
        let mut inputs: [InstructionOperand; 6] = [a, b, c, d, e, f];
        let input_count: usize = arraysize!(inputs);
        self.emit_u32_usize(opcode, output_count, output.p(), input_count, inputs.p().cast(), temp_count, temps)
    }

    pub unsafe fn emit_u32_7_instruction_operands(
        &self,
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
        temps: Ptr<InstructionOperand>,
    ) -> Ptr<Instruction> {
        let output_count = if output.is_invalid() { 0i32 } else { 1i32 } as usize;
        let mut inputs: [InstructionOperand; 8] = [a, b, c, d, e, f, g, h];
        let input_count: usize = arraysize!(inputs);
        self.emit_u32_usize(opcode, output_count, output.p(), input_count, inputs.p().cast(), temp_count, temps)
    }

    pub unsafe fn emit_u32_usize(
        &self,
        opcode: u32,
        output_count: usize,
        outputs: Ptr<InstructionOperand>,
        input_count: usize,
        inputs: Ptr<InstructionOperand>,
        temp_count: usize,
        temps: Ptr<InstructionOperand>,
    ) -> Ptr<Instruction> {
        if output_count >= Instruction::MAX_OUTPUT_COUNT
            || input_count >= Instruction::MAX_INPUT_COUNT
            || temp_count >= Instruction::MAX_TEMP_COUNT
        {
            self.set_instruction_selection_failed();
            return Ptr::null();
        }
        let instr = Instruction::make_with_output_count(
            self.instruction_zone(),
            opcode,
            output_count,
            outputs,
            input_count,
            inputs,
            temp_count,
            temps,
        );
        self.emit(instr)
    }

    pub unsafe fn emit(&self, instr: Ptr<Instruction>) -> Ptr<Instruction> {
        self.instructions.push_back_copy(instr.p());
        instr
    }

    /// Checks that node is in the current schedule block.
    pub unsafe fn in_current_block(&self, node: OpIndex) -> bool {
        self.block(self.schedule(), node) == self.current_block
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
    pub unsafe fn can_cover(&self, user: OpIndex, node: OpIndex) -> bool {
        rt::dcheck!(user.valid());
        rt::dcheck!(node.valid());
        // 1. Both {user} and {node} must be in the same basic block.
        if !self.in_current_block(node) {
            return false;
        }
        // 2. {node} must have a single static use edge in the graph and must not
        // already be marked as used by a previously selected instruction (e.g. via
        // address reassociation peeking through an intermediate operation). Check
        // this even for pure nodes, since covering a pure node can in turn cover an
        // effectful input such as a load.
        let op = self.get(V::from_op_index(node));
        if !op.saturated_use_count.is(1) || self.is_really_used(node) {
            return false;
        }
        // 3. If {node} produces effects, its effect level must match {user}'s.
        if op.effects().produces.bits() != 0 && self.get_effect_level(node) != self.current_effect_level {
            return false;
        }
        // 4. {user} must hold that single use edge, either directly or through an
        // implicitly folded intermediate operation (e.g. truncate_word64_to_word32,
        // bitwise and) that {user} can also cover.
        let user_op = self.get(V::from_op_index(user));
        if contains(user_op.inputs(), node.p()) {
            return true;
        }
        let range = user_op.inputs();
        for input in rt::values(range.begin(), range.end()) {
            if contains(self.get(V::from_op_index(input)).inputs(), node.p()) {
                return self.can_cover(user, input);
            }
        }
        false
    }

    pub unsafe fn can_cover_trapping_load(&self, user: OpIndex, node: OpIndex) -> bool {
        rt::dcheck!(self.can_cover(user, node));
        let graph = self.turboshaft_graph();
        let mut next = graph.next_index(node);
        while next.valid() {
            if next.eq(user) {
                break;
            }
            let op = graph.get(next);
            let effects = op.effects();
            if effects.produces.control_flow() || effects.required_when_unused_bit() {
                return false;
            }
            next = graph.next_index(next);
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
    pub unsafe fn is_only_user_of_node_in_same_block(&self, user: OpIndex, node: OpIndex) -> bool {
        let bb_user = self.block(self.schedule(), user);
        let bb_node = self.block(self.schedule(), node);
        if bb_user != bb_node {
            return false;
        }
        let node_op = self.turboshaft_graph().get_mut(node);
        if node_op.saturated_use_count.is(1) {
            return true;
        }
        let range = self.turboshaft_uses(node);
        for use_ in rt::values(range.begin(), range.end()) {
            if use_.eq(user) {
                continue;
            }
            if self.block(self.schedule(), use_) == bb_user {
                return false;
            }
        }
        true
    }

    pub unsafe fn find_projection(&self, node: OpIndex, projection_index: usize) -> index::OptionalOpIndex {
        let graph = self.turboshaft_graph();
        // Projections are always emitted right after the operation.
        let mut next = graph.next_index(node);
        'outer: while next.valid() {
            'next: {
                let projection =
                    graph.get(next).try_cast::<ProjectionOp, { OperationT::<ProjectionOp>::OPCODE as u8 }>();
                if projection.is_null() {
                    break 'outer;
                }
                if projection.saturated_use_count.is(0) {
                    // DCHECK(turboshaft_uses(next).empty());
                    break 'next;
                }
                if projection.index as usize == projection_index {
                    return index::OptionalOpIndex::from_op_index(next);
                }
            }
            next = graph.next_index(next);
        }
        index::OptionalOpIndex::from_op_index(OpIndex::invalid())
    }

    pub unsafe fn update_renames(&self, instruction: Ptr<Instruction>) {
        let mut i: usize = 0;
        while i < instruction.input_count() {
            self.try_rename(instruction.input_at_mut(i));
            i += 1;
        }
    }

    pub unsafe fn update_renames_in_phi(&self, phi: Ptr<PhiInstruction>) {
        let mut i: usize = 0;
        while i < phi.operands().size() {
            let vreg = *phi.operands().index(i);
            let renamed = self.get_rename(vreg);
            if vreg != renamed {
                phi.rename_input(i, renamed);
            }
            i += 1;
        }
    }

    pub unsafe fn get_rename(&self, virtual_register: i32) -> i32 {
        let mut rename = virtual_register;
        loop {
            if rename as usize >= self.virtual_register_rename.size() {
                break;
            }
            let next = *self.virtual_register_rename.index_mut(rename as usize);
            if next == InstructionOperand::INVALID_VIRTUAL_REGISTER {
                break;
            }
            rename = next;
        }
        rename
    }

    pub unsafe fn try_rename(&self, op: Ptr<InstructionOperand>) {
        if !op.is_unallocated() {
            return;
        }
        let unalloc = UnallocatedOperand::cast_mut(op);
        let vreg = unalloc.virtual_register();
        let rename = self.get_rename(vreg);
        if rename != vreg {
            *unalloc.m() = UnallocatedOperand::with_other(*unalloc, rename);
        }
    }

    pub unsafe fn set_rename(&self, node: OpIndex, rename: OpIndex) {
        let vreg = self.get_virtual_register(node);
        if vreg as usize >= self.virtual_register_rename.size() {
            let invalid = InstructionOperand::INVALID_VIRTUAL_REGISTER;
            self.virtual_register_rename.resize_with_value(vreg.wrapping_add(1) as usize, invalid.p());
        }
        *self.virtual_register_rename.index_mut(vreg as usize).m() = self.get_virtual_register(rename);
    }

    pub unsafe fn get_virtual_register(&self, node: OpIndex) -> i32 {
        rt::dcheck!(node.valid());
        let id = node.id() as usize;
        // DCHECK_LT(id, virtual_registers.size());
        let mut virtual_register = *self.virtual_registers.index_mut(id);
        if virtual_register == InstructionOperand::INVALID_VIRTUAL_REGISTER {
            virtual_register = self.sequence().next_virtual_register();
            *self.virtual_registers.index_mut(id).m() = virtual_register;
        }
        virtual_register
    }

    pub unsafe fn get_virtual_registers_for_testing(&self, ret: Ptr<MapI32U32>) {
        ret.construct();
        let _virtual_registers = rt::guard(ret);
        let mut n: usize = 0;
        while n < self.virtual_registers.size() {
            if *self.virtual_registers.index(n) != InstructionOperand::INVALID_VIRTUAL_REGISTER {
                let id = n as u32;
                ret.insert_pair_pair::<TreeNodeI32U32, ()>(Ptr::to(&mut make_pair_3(
                    id,
                    *self.virtual_registers.index(n),
                )));
            }
            n += 1;
        }
        core::mem::forget(_virtual_registers);
    }

    /// Checks if {node} was already defined, and therefore code was already
    /// generated for it.
    // DCHECK(node.valid());
    pub unsafe fn is_defined(&self, node: OpIndex) -> bool { self.defined.contains(node.id() as i32) }

    /// Inform the instruction selection that {node} was just defined.
    pub unsafe fn mark_as_defined(&self, node: OpIndex) {
        rt::dcheck!(node.valid());
        self.defined.add(node.id() as i32);
    }

    /// Checks if {node} has any uses, and therefore code has to be generated for
    /// it. Always returns {true} if the node has effect IsRequiredWhenUnused.
    pub unsafe fn is_used(&self, node: OpIndex) -> bool {
        rt::dcheck!(node.valid());
        if !should_skip_optimization_step() && should_skip_operation(self.get(V::from_op_index(node))) {
            return false;
        }
        if self.get(V::from_op_index(node)).is_required_when_unused() {
            return true;
        }
        self.used.contains(node.id() as i32)
    }

    /// Checks if {node} has any uses, and therefore code has to be generated for
    /// it. Ignores the IsRequiredWhenUnused effect.
    pub unsafe fn is_really_used(&self, node: OpIndex) -> bool {
        rt::dcheck!(node.valid());
        if !should_skip_optimization_step() && should_skip_operation(self.get(V::from_op_index(node))) {
            return false;
        }
        self.used.contains(node.id() as i32)
    }

    /// Inform the instruction selection that {node} has at least one use and we
    /// will need to generate code for it.
    pub unsafe fn mark_as_used(&self, node: OpIndex) {
        rt::dcheck!(node.valid());
        self.used.add(node.id() as i32);
    }

    /// Gets the effect level of {node}.
    pub unsafe fn get_effect_level(&self, node: OpIndex) -> i32 {
        rt::dcheck!(node.valid());
        let id = node.id() as usize;
        // DCHECK_LT(id, effect_level.size());
        *self.effect_level.index(id)
    }

    /// Gets the effect level of {node}, appropriately adjusted based on
    /// continuation flags if the node is a branch.
    pub unsafe fn get_effect_level_with_cont(&self, node: OpIndex, cont: Ptr<FlagsContinuation>) -> i32 {
        if cont.is_branch() {
            self.get_effect_level(self.block_terminator(self.predecessor_at(cont.true_block(), 0)))
        } else {
            self.get_effect_level(node)
        }
    }

    /// Sets the effect level of {node}.
    pub unsafe fn set_effect_level(&self, node: OpIndex, effect_level: i32) {
        rt::dcheck!(node.valid());
        let id = node.id() as usize;
        // DCHECK_LT(id, effect_level.size());
        *self.effect_level.index_mut(id).m() = effect_level;
    }

    /// Check if we can generate loads and stores of ExternalConstants relative
    /// to the roots register.
    pub unsafe fn can_address_relative_to_roots_register(&self, reference: Ptr<ExternalReference>) -> bool {
        // There are two things to consider here:
        // 1. enable_roots_relative_addressing_: Can we address everything on the heap
        //    through the root register, i.e. are root-relative addresses to arbitrary
        //    addresses guaranteed not to change between code generation and
        //    execution?
        if !matches!(
            self.enable_roots_relative_addressing,
            EnableRootsRelativeAddressing::DisableRootsRelativeAddressing
        ) {
            return true;
        }
        // 2. IsAddressableThroughRootRegister: Is the target address guaranteed to
        //    have a fixed root-relative offset? If so, we can ignore 1.
        let this_root_relative_offset_is_constant =
            MacroAssemblerBase::is_addressable_through_root_register(self.isolate(), reference);
        this_root_relative_offset_is_constant
    }

    /// Inform the register allocation of the representation of the unallocated
    /// operand {op}.
    pub unsafe fn mark_as_representation_machine_representation(
        &self,
        rep: MachineRepresentation,
        op: Ptr<InstructionOperand>,
    ) {
        let unalloc = UnallocatedOperand::cast_instruction_operand(op);
        self.sequence().mark_as_representation(rep, unalloc.virtual_register());
    }

    /// Inform the register allocation of the representation of the value produced
    /// by {node}.
    pub unsafe fn mark_as_representation_machine_representation_op_index(
        &self,
        rep: MachineRepresentation,
        node: OpIndex,
    ) {
        self.sequence().mark_as_representation(rep, self.get_virtual_register(node));
    }
}

pub unsafe fn operand_for_deopt(
    isolate: Ptr<Isolate>,
    g: Ptr<OperandGenerator>,
    input: OpIndex,
    kind: FrameStateInputKind,
    rep: MachineRepresentation,
) -> InstructionOperand {
    if matches!(rep, MachineRepresentation::None) {
        return g.temp_immediate(FrameStateDescriptor::IMPOSSIBLE_VALUE);
    }
    let op = g.turboshaft_graph().get_mut(input);
    let constant = op.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
    if !constant.is_null() {
        match constant.kind {
            ConstantOpKind::Word32
            | ConstantOpKind::Word64
            | ConstantOpKind::Smi
            | ConstantOpKind::Float32
            | ConstantOpKind::Float64 => return g.use_immediate_op_index(input),
            ConstantOpKind::Number => {
                if matches!(rep, MachineRepresentation::Word32) {
                    let d = constant.number().get_scalar();
                    let smi = Smi::from_int(rt::f64_to_i32(d));
                    let _cmp = smi.value() as f64 == d;
                    rt::check!(_cmp, v8_fatal, c"smi.value() == d");
                    return g.use_immediate(smi.ptr() as i32);
                }
                return g.use_immediate_op_index(input);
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
                let object = constant.handle();
                let mut root_index = RootIndex::UndefinedValue;
                if isolate.roots_table().is_root_handle(object, root_index.p())
                    && matches!(root_index, RootIndex::OptimizedOut)
                {
                    // For an optimized-out object we return an invalid instruction
                    // operand, so that we take the fast path for optimized-out values.
                    return InstructionOperand::new();
                }
                return g.use_immediate_op_index(input);
            }
            _ => {
                unimplemented!();
            }
        }
    } else {
        let bitcast = op.try_cast_op_mask_t::<TaggedBitcastOp, { OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<TaggedBitcastOp, 0xff000000ff, 80>::VALUE }>();
        if !bitcast.is_null() {
            let bitcast_input = g.get(V::from_op_index(bitcast.input()));
            let cst = bitcast_input
                .try_cast_op_mask_t::<ConstantOp, { OP_MASK_T_MASK_1095216660735 }, { OP_MASK_T_VALUE_83 }>();
            if !cst.is_null() {
                rt::dcheck!(!is64());
                return g.use_immediate(cst.word32() as i32);
            } else if is64()
                && bitcast_input.is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OP_MASK_T_VALUE_4294967379 }>()
            {
                if matches!(rep, MachineRepresentation::Word32) {
                    return g.use_immediate((*bitcast_input).cast::<ConstantOp>().word32() as i32);
                } else {
                    return g.use_immediate64((*bitcast_input).cast::<ConstantOp>().word64() as isize);
                }
            }
        }
    }
    match kind {
        FrameStateInputKind::StackSlot => g.use_unique_slot(input),
        FrameStateInputKind::Any => {
            // Currently deopts "wrap" other operations, so the deopt's inputs
            // are potentially needed until the end of the deoptimising code.
            g.use_any_at_end(input)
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
    pub unsafe fn destroy(&self) {
        self.string_ids_mapping.destroy_2();
        self.objects_ids_mapping.destroy_2();
    }

    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().next_id = 0;
        self.objects_ids_mapping.construct_zone(zone, 0);
        self.string_ids_mapping.construct_zone(zone, 0);
    }

    pub const NOT_DUPLICATED: usize = usize::MAX;

    #[inline]
    pub unsafe fn get_object_id(&self, old_id: u32, type_: ObjectType) -> usize {
        let ids_map = self.get_map_for_type(type_);
        let it = RawHashSetU32U32FlatHashMapPolicy::find_mut::<u32, map_slot_type<u32, u32>, ()>(&*ids_map, old_id.p());
        if raw_hash_set::eq(
            it.p(),
            Ptr::to(&mut RawHashSetU32U32FlatHashMapPolicy::end_mut::<map_slot_type<u32, u32>>(&*ids_map)),
        ) {
            return Self::NOT_DUPLICATED;
        }
        it.arrow().second as usize
    }

    #[inline]
    pub unsafe fn insert_object(&self, old_id: u32, type_: ObjectType) -> usize {
        let ids_map = self.get_map_for_type(type_);
        let new_id = self.next_id;
        self.m().next_id = new_id.wrapping_add(1);
        RawHashSetU32U32FlatHashMapPolicy::insert_move::<map_slot_type<u32, u32>>(
            &*ids_map,
            Ptr::to(&mut pair::with_u1(old_id, new_id)),
        );
        new_id as usize
    }

    #[inline]
    pub unsafe fn insert_dummy_for_arguments_elements(&self) { self.m().next_id = self.next_id.wrapping_add(1); }

    #[inline]
    pub unsafe fn get_map_for_type(&self, type_: ObjectType) -> Ptr<ZoneAbslFlatHashMapU32U32> {
        match type_ {
            ObjectType::RegularObject => self.objects_ids_mapping.p(),
            ObjectType::StringConcat => self.string_ids_mapping.p(),
        }
    }
}

impl rt::Destroy for TurboshaftStateObjectDeduplicator {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurboshaftStateObjectDeduplicator) {
        TurboshaftStateObjectDeduplicator::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachedStateValues {
    pub inputs: InstructionOperandVector,
    pub values: StateValueListSlice,
}

pub unsafe fn add_operand_to_state_value_descriptor(
    selector: Ptr<InstructionSelector>,
    values: Ptr<StateValueList>,
    inputs: Ptr<InstructionOperandVector>,
    g: Ptr<OperandGenerator>,
    deduplicator: Ptr<TurboshaftStateObjectDeduplicator>,
    it: Ptr<FrameStateDataIterator>,
    kind: FrameStateInputKind,
    zone: Ptr<Zone>,
) -> usize {
    match it.current_instr() {
        FrameStateDataInstr::UnusedRegister => {
            it.consume_unused_register();
            values.push_optimized_out(1);
            0
        }
        FrameStateDataInstr::Input => {
            let mut type_ = MachineType::new();
            let mut input = OpIndex::new();
            it.consume_input(type_.p(), input.p());
            let op = selector.get(V::from_op_index(input));
            if representations::eq(op.outputs_rep().index(0).base, RegisterRepresentation::word64().base)
                && matches!(type_.representation(), MachineRepresentation::Word32)
            {
                // 64 to 32-bit conversion is implicit in turboshaft.
                // TODO(nicohartmann@): Fix this once we have explicit truncations.
                unimplemented!();
            }
            if type_.eq(MachineType::Int32()) {
                // Don't keep a variable's old value only for deoptimizations, when the
                // new one is the old one plus a constant.
                let mut offset: i32 = 0;
                let live = selector.find_live_value_with_offset(input, offset.p());
                if live.valid() {
                    inputs.push_back(Ptr::to(&mut operand_for_deopt(
                        selector.isolate(),
                        g,
                        live.value(),
                        kind,
                        type_.representation(),
                    )));
                    values.push_plain_with_offset(type_, offset);
                    return 1;
                }
            }
            let instr_op = operand_for_deopt(selector.isolate(), g, input, kind, type_.representation());
            if matches!(instr_op.kind(), InstructionOperandKind::INVALID) {
                // Invalid operand means the value is impossible or optimized-out.
                values.push_optimized_out(1);
                0
            } else {
                inputs.push_back_copy(instr_op.p());
                values.push_plain(type_);
                1
            }
        }
        FrameStateDataInstr::DematerializedObject => {
            let mut obj_id: u32 = 0;
            let mut field_count: u32 = 0;
            it.consume_dematerialized_object(obj_id.p(), field_count.p());
            let mut id = deduplicator.get_object_id(obj_id, ObjectType::RegularObject);
            if id == TurboshaftStateObjectDeduplicator::NOT_DUPLICATED {
                id = deduplicator.insert_object(obj_id, ObjectType::RegularObject);
                let mut entries: usize = 0;
                let nested = values.push_recursive_field(zone, id);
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
                deduplicator.insert_object(obj_id, ObjectType::RegularObject);
                values.push_duplicate(id);
                0
            }
        }
        FrameStateDataInstr::DematerializedObjectReference => {
            let mut obj_id: u32 = 0;
            it.consume_dematerialized_object_reference(obj_id.p());
            let mut id = deduplicator.get_object_id(obj_id, ObjectType::RegularObject);
            rt::dcheck!(id != TurboshaftStateObjectDeduplicator::NOT_DUPLICATED);
            // Deoptimizer counts duplicate objects for the running id, so we have
            // to push the input again.
            deduplicator.insert_object(obj_id, ObjectType::RegularObject);
            values.push_duplicate(id);
            0
        }
        FrameStateDataInstr::DematerializedStringConcat => {
            // DCHECK(v8_flags.turboshaft_string_concat_escape_analysis);
            let mut obj_id: u32 = 0;
            it.consume_dematerialized_string_concat(obj_id.p());
            let mut id = deduplicator.get_object_id(obj_id, ObjectType::StringConcat);
            if id == TurboshaftStateObjectDeduplicator::NOT_DUPLICATED {
                id = deduplicator.insert_object(obj_id, ObjectType::StringConcat);
                let nested = values.push_string_concat(zone, id);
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
                deduplicator.insert_object(obj_id, ObjectType::StringConcat);
                values.push_duplicate(id);
                0
            }
        }
        FrameStateDataInstr::DematerializedStringConcatReference => {
            // DCHECK(v8_flags.turboshaft_string_concat_escape_analysis);
            let mut obj_id: u32 = 0;
            it.consume_dematerialized_string_concat_reference(obj_id.p());
            let mut id = deduplicator.get_object_id(obj_id, ObjectType::StringConcat);
            rt::dcheck!(id != TurboshaftStateObjectDeduplicator::NOT_DUPLICATED);
            // Deoptimizer counts duplicate objects for the running id, so we have
            // to push the input again.
            deduplicator.insert_object(obj_id, ObjectType::StringConcat);
            values.push_duplicate(id);
            0
        }
        FrameStateDataInstr::ArgumentsElements => {
            let mut type_ = CreateArgumentsType::MappedArguments;
            it.consume_arguments_elements(type_.p());
            values.push_arguments_elements(type_);
            // The elements backing store of an arguments object participates in the
            // duplicate object counting, but can itself never appear duplicated.
            deduplicator.insert_dummy_for_arguments_elements();
            0
        }
        FrameStateDataInstr::ArgumentsLength => {
            it.consume_arguments_length();
            values.push_arguments_length();
            0
        }
        FrameStateDataInstr::RestLength => {
            it.consume_rest_length();
            values.push_rest_length();
            0
        }
    }
}

pub const INPUT_COUNT: i32 = 1 + 1;

impl InstructionSelector {
    /// Returns the number of instruction operands added to inputs.
    pub unsafe fn add_inputs_to_frame_state_descriptor(
        &self,
        descriptor: Ptr<FrameStateDescriptor>,
        state_node: OpIndex,
        g: Ptr<OperandGenerator>,
        deduplicator: Ptr<TurboshaftStateObjectDeduplicator>,
        inputs: Ptr<InstructionOperandVector>,
        kind: FrameStateInputKind,
        zone: Ptr<Zone>,
    ) -> usize {
        let state = (*self.schedule().get_mut(state_node)).cast_mut::<FrameStateOp>();
        let mut it = state.data.iterator(state.state_values());
        let mut entries: usize = 0;
        // initial_size is only used for debug.
        if !descriptor.outer_state().is_null() {
            entries = entries.wrapping_add(self.add_inputs_to_frame_state_descriptor(
                descriptor.outer_state(),
                state.parent_frame_state().base,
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
        let values_descriptor = descriptor.get_state_value_descriptors();
        rt::dcheck!(values_descriptor.size() == 0);
        values_descriptor.reserve_size(descriptor.get_size());
        // Function
        if descriptor.has_closure() {
            entries = entries.wrapping_add(add_operand_to_state_value_descriptor(
                self.p(),
                values_descriptor,
                inputs,
                g,
                deduplicator,
                it.p(),
                FrameStateInputKind::StackSlot,
                zone,
            ));
        } else {
            // Advance the iterator either way.
            let mut unused_type = MachineType::new();
            let mut unused_input = OpIndex::new();
            it.consume_input(unused_type.p(), unused_input.p());
        }
        // Parameters
        let mut i: usize = 0;
        while i < descriptor.parameters_count() as usize {
            entries = entries.wrapping_add(add_operand_to_state_value_descriptor(
                self.p(),
                values_descriptor,
                inputs,
                g,
                deduplicator,
                it.p(),
                kind,
                zone,
            ));
            i += 1;
        }
        // Context
        if descriptor.has_context() {
            entries = entries.wrapping_add(add_operand_to_state_value_descriptor(
                self.p(),
                values_descriptor,
                inputs,
                g,
                deduplicator,
                it.p(),
                FrameStateInputKind::StackSlot,
                zone,
            ));
        } else {
            // Advance the iterator either way.
            let mut unused_type = MachineType::new();
            let mut unused_input = OpIndex::new();
            it.consume_input(unused_type.p(), unused_input.p());
        }
        // Locals
        let mut i: usize = 0;
        while i < descriptor.locals_count() {
            entries = entries.wrapping_add(add_operand_to_state_value_descriptor(
                self.p(),
                values_descriptor,
                inputs,
                g,
                deduplicator,
                it.p(),
                kind,
                zone,
            ));
            i += 1;
        }
        // Stack
        let mut i: usize = 0;
        while i < descriptor.stack_count() {
            entries = entries.wrapping_add(add_operand_to_state_value_descriptor(
                self.p(),
                values_descriptor,
                inputs,
                g,
                deduplicator,
                it.p(),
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
    pub unsafe fn emit_with_continuation(&self, opcode: u32, cont: Ptr<FlagsContinuation>) -> Ptr<Instruction> {
        self.emit_with_continuation_usize(opcode, 0, Ptr::null(), 0, Ptr::null(), cont)
    }

    pub unsafe fn emit_with_continuation_instruction_operand(
        &self,
        opcode: u32,
        mut a: InstructionOperand,
        cont: Ptr<FlagsContinuation>,
    ) -> Ptr<Instruction> {
        self.emit_with_continuation_usize(opcode, 0, Ptr::null(), 1, a.p(), cont)
    }

    pub unsafe fn emit_with_continuation_2_instruction_operands(
        &self,
        opcode: u32,
        a: InstructionOperand,
        b: InstructionOperand,
        cont: Ptr<FlagsContinuation>,
    ) -> Ptr<Instruction> {
        let mut inputs: [InstructionOperand; 2] = [a, b];
        self.emit_with_continuation_usize(opcode, 0, Ptr::null(), arraysize!(inputs), inputs.p().cast(), cont)
    }

    pub unsafe fn emit_with_continuation_3_instruction_operands(
        &self,
        opcode: u32,
        a: InstructionOperand,
        b: InstructionOperand,
        c: InstructionOperand,
        cont: Ptr<FlagsContinuation>,
    ) -> Ptr<Instruction> {
        let mut inputs: [InstructionOperand; 3] = [a, b, c];
        self.emit_with_continuation_usize(opcode, 0, Ptr::null(), arraysize!(inputs), inputs.p().cast(), cont)
    }

    pub unsafe fn emit_with_continuation_usize(
        &self,
        opcode: u32,
        output_count: usize,
        outputs: Ptr<InstructionOperand>,
        input_count: usize,
        inputs: Ptr<InstructionOperand>,
        cont: Ptr<FlagsContinuation>,
    ) -> Ptr<Instruction> {
        self.emit_with_continuation_usize_usize(
            opcode,
            output_count,
            outputs,
            input_count,
            inputs,
            0,
            Ptr::null(),
            cont,
        )
    }

    pub unsafe fn emit_with_continuation_usize_usize(
        &self,
        mut opcode: u32,
        output_count: usize,
        outputs: Ptr<InstructionOperand>,
        input_count: usize,
        inputs: Ptr<InstructionOperand>,
        temp_count: usize,
        temps: Ptr<InstructionOperand>,
        cont: Ptr<FlagsContinuation>,
    ) -> Ptr<Instruction> {
        let mut g = OperandGenerator::new(self.p());
        opcode = cont.encode(opcode);
        self.continuation_inputs.resize(0);
        for i in 0..input_count {
            self.continuation_inputs.push_back_copy(inputs.add(i));
        }
        self.continuation_outputs.resize(0);
        for i in 0..output_count {
            self.continuation_outputs.push_back_copy(outputs.add(i));
        }
        self.continuation_temps.resize(0);
        for i in 0..temp_count {
            self.continuation_temps.push_back_copy(temps.add(i));
        }
        if cont.is_branch() || cont.is_conditional_branch() {
            self.continuation_inputs.push_back(Ptr::to(&mut g.label(cont.true_block())));
            self.continuation_inputs.push_back(Ptr::to(&mut g.label(cont.false_block())));
        } else if cont.is_deoptimize() {
            let immediate_args_count: i32 = 0;
            rt::dcheck!(input_count <= <BitField<i32, 25, 7>>::MAX as usize);
            opcode |= <BitField<i32, 23, 2>>::encode::<{ <BitField<i32, 23, 2>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                immediate_args_count,
            ) | <BitField<i32, 25, 7>>::encode::<{ <BitField<i32, 25, 7>>::MAX }, { BIT_FIELD_SHIFT_25 }>(
                input_count as i32,
            );
            self.append_deoptimize_arguments(
                self.continuation_inputs.p(),
                cont.reason(),
                cont.node_id(),
                cont.feedback(),
                cont.frame_state(),
                DeoptimizeKind::Eager,
            );
            if cont.restored_input().valid() {
                // The frame state doesn't need this input after the instruction, but
                // takes what the deoptimization exit restores in its place (see
                // `ConstraintBuilder::meet_constraints_before`).
                let vreg = self.get_virtual_register(cont.restored_input());
                let mut i = input_count;
                while i < self.continuation_inputs.size() {
                    let input = self.continuation_inputs.index_mut(i);
                    if input.is_unallocated()
                        && UnallocatedOperand::cast_instruction_operand(input).virtual_register() == vreg
                    {
                        *input.m() = UnallocatedOperand::with_policy_and_lifetime(
                            ExtendedPolicy::REGISTER_OR_SLOT,
                            UnallocatedOperandLifetime::USED_AT_START,
                            vreg,
                        )
                        .base;
                    }
                    i += 1;
                }
            }
        } else if cont.is_set() {
            self.continuation_outputs.push_back(Ptr::to(&mut g.define_as_register(cont.result())));
        } else if cont.is_select() {
            // The {Select} should put one of two values into the output register,
            // depending on the result of the condition. The two result values are in
            // the last two input slots, the {false_value} in {input_count - 2}, and the
            // true_value in {input_count - 1}. The other inputs are used for the
            // condition.
            self.add_output_to_select_continuation(g.p(), (input_count as i32).wrapping_sub(2), cont.result());
        } else if cont.is_trap() || cont.is_conditional_trap() {
            let trap_id = cont.trap_id();
            self.continuation_inputs.push_back(Ptr::to(&mut g.use_immediate(trap_id)));
            // DCHECK(cont->is_none());
        }
        let emit_inputs_size = self.continuation_inputs.size();
        let emit_inputs: Ptr<InstructionOperand> =
            if emit_inputs_size != 0 { self.continuation_inputs.front_mut() } else { Ptr::null() };
        let emit_outputs_size = self.continuation_outputs.size();
        let emit_outputs: Ptr<InstructionOperand> =
            if emit_outputs_size != 0 { self.continuation_outputs.front_mut() } else { Ptr::null() };
        let emit_temps_size = self.continuation_temps.size();
        let emit_temps: Ptr<InstructionOperand> =
            if emit_temps_size != 0 { self.continuation_temps.front_mut() } else { Ptr::null() };
        self.emit_u32_usize(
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
    pub unsafe fn is_trapping_load(&self, node: OpIndex) -> bool {
        if matches!(self.get(V::from_op_index(node)).opcode, Opcode::Simd128LoadTransform) {
            return true;
        }
        if matches!(self.get(V::from_op_index(node)).opcode, Opcode::Simd256LoadTransform) {
            return true;
        }
        if !self.is_load_or_load_immutable(node) {
            return false;
        }
        rt::local!(t = LoadView::construct(self.schedule, node));
        t.is_trapping()
    }

    pub unsafe fn append_deoptimize_arguments(
        &self,
        args: Ptr<InstructionOperandVector>,
        reason: DeoptimizeReason,
        node_id: u32,
        feedback: Ptr<FeedbackSource>,
        frame_state: OpIndex,
        kind: DeoptimizeKind,
    ) {
        let mut g = OperandGenerator::new(self.p());
        let descriptor = self.get_frame_state_descriptor(frame_state);
        let state_id = self.sequence().add_deoptimization_entry(descriptor, kind, reason, node_id, feedback);
        args.push_back(Ptr::to(&mut g.temp_immediate(state_id)));
        rt::object!(deduplicator = TurboshaftStateObjectDeduplicator::construct(self.instruction_zone()));
        self.add_inputs_to_frame_state_descriptor(
            descriptor,
            frame_state,
            g.p(),
            deduplicator,
            args,
            FrameStateInputKind::Any,
            self.instruction_zone(),
        );
    }
}

/// An internal helper class for generating the operands to calls.
/// TODO(bmeurer): Get rid of the CallBuffer business and make
/// InstructionSelector::visit_call platform independent instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuffer {
    pub descriptor: Ptr<CallDescriptor>,
    pub frame_state_descriptor: Ptr<FrameStateDescriptor>,
    pub output_nodes: ZoneVector<PushParameter>,
    pub outputs: InstructionOperandVector,
    pub instruction_args: InstructionOperandVector,
    pub pushed_nodes: ZoneVector<PushParameter>,
}

impl CallBuffer {
    #[inline]
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        call_descriptor: Ptr<CallDescriptor>,
        frame_state: Ptr<FrameStateDescriptor>,
    ) {
        self.m().descriptor = call_descriptor;
        self.m().frame_state_descriptor = frame_state;
        self.m().output_nodes = ZoneVector::<PushParameter>::new(zone);
        self.m().outputs = InstructionOperandVector::new(zone);
        self.m().instruction_args = InstructionOperandVector::new(zone);
        self.m().pushed_nodes = ZoneVector::<PushParameter>::new(zone);
        self.output_nodes.reserve(call_descriptor.return_count());
        self.outputs.reserve(call_descriptor.return_count());
        self.pushed_nodes.reserve(self.input_count());
        self.instruction_args.reserve(self.input_count().wrapping_add(self.frame_state_value_count()));
    }

    #[inline]
    pub unsafe fn input_count(&self) -> usize { self.descriptor.input_count() }

    #[inline]
    pub unsafe fn frame_state_value_count(&self) -> usize {
        // Include deopt id.
        if self.frame_state_descriptor.is_null() {
            0
        } else {
            self.frame_state_descriptor.get_total_size().wrapping_add(1)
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
        &self,
        node: OpIndex,
        buffer: Ptr<CallBuffer>,
        flags: Flags<u32, u32, u32>,
        callee: OpIndex,
        frame_state_opt: index::OptionalOpIndex,
        arguments: Vector<OpIndex>,
        return_count: i32,
        stack_param_delta: i32,
    ) {
        let mut g = OperandGenerator::new(self.p());
        let ret_count = buffer.descriptor.return_count();
        let is_tail_call = bitand_4(flags, Self::CALL_TAIL).to_mask_type() != 0;
        rt::dcheck!(return_count as i128 <= ret_count as i128);
        if ret_count > 0 {
            // Collect the projections that represent multiple outputs from this call.
            if ret_count == 1 {
                let result = PushParameter::new(node, buffer.descriptor.get_return_location(0));
                buffer.output_nodes.push_back_copy(result.p());
            } else {
                buffer.output_nodes.resize_push_parameter(ret_count);
                for i in 0..ret_count {
                    let mut location = buffer.descriptor.get_return_location(i);
                    buffer
                        .output_nodes
                        .index_mut(i)
                        .assign_move(Ptr::to(&mut PushParameter::new(OpIndex::new(), location)));
                }
                let range = self.turboshaft_uses(node);
                for call_use in rt::values(range.begin(), range.end()) {
                    let use_op = self.get(V::from_op_index(call_use));
                    if use_op.is::<{ OperationT::<DidntThrowOp>::OPCODE as u8 }>() {
                        let range_2 = self.turboshaft_uses(call_use);
                        for use_ in rt::values(range_2.begin(), range_2.end()) {
                            let projection = (*self).cast::<ProjectionOp>(V::from_op_index(use_));
                            let mut index = projection.index as usize;
                            // DCHECK_LT(index, buffer->output_nodes.size());
                            // DCHECK(!buffer->output_nodes[index].node.valid());
                            buffer.output_nodes.index_mut(index).m().node = use_;
                        }
                        // DCHECK(use_op.Is<CheckExceptionOp>());
                    }
                }
                self.frame.ensure_return_slots(buffer.descriptor.return_slot_count() as i32);
            }
            // Filter out the outputs that aren't live because no projection uses them.
            let outputs_needed_by_framestate: usize = if buffer.frame_state_descriptor.is_null() {
                0
            } else {
                buffer.frame_state_descriptor.state_combine().consumed_output_count()
            };
            let mut i: usize = 0;
            while i < buffer.output_nodes.size() {
                'next: {
                    let output_is_live =
                        buffer.output_nodes.index_mut(i).node.valid() || i < outputs_needed_by_framestate;
                    if output_is_live {
                        let mut location = buffer.output_nodes.index_mut(i).location;
                        let mut rep = location.get_type().representation();
                        let output = buffer.output_nodes.index_mut(i).node;
                        let mut is_wasm_tagged_return = false;
                        if !is_tail_call
                            && buffer.descriptor.is_any_wasm_function_call()
                            && location.get_type().eq(MachineType::AnyTagged())
                            && output.valid()
                        {
                            let mut out_rep = RegisterRepresentation::new();
                            if buffer.output_nodes.size() == 1 {
                                let range = self.turboshaft_uses(output);
                                for call_use in rt::values(range.begin(), range.end()) {
                                    let didnt_throw = self
                                        .get(V::from_op_index(call_use))
                                        .try_cast::<DidntThrowOp, { OperationT::<DidntThrowOp>::OPCODE as u8 }>();
                                    if !didnt_throw.is_null() {
                                        if self.is_really_used(call_use) {
                                            is_wasm_tagged_return = true;
                                            out_rep = *didnt_throw.outputs_rep().index(0);
                                        }
                                        break;
                                    }
                                }
                            } else if self.is_really_used(output) {
                                is_wasm_tagged_return = true;
                                out_rep = (*self).cast::<ProjectionOp>(V::from_op_index(output)).rep;
                            }
                            if is_wasm_tagged_return {
                                if representations::eq(out_rep.base, RegisterRepresentation::compressed().base) {
                                    rep = MachineRepresentation::Compressed;
                                } else {
                                    rt::dcheck!(representations::eq(
                                        out_rep.base,
                                        RegisterRepresentation::tagged().base
                                    ));
                                    buffer.output_nodes.index_mut(i).m().needs_decompression = true;
                                }
                            }
                        }
                        let mut op: InstructionOperand = if !output.valid() {
                            g.temp_location(location)
                        } else {
                            g.define_as_location(output, location)
                        };
                        self.mark_as_representation_machine_representation(rep, op.p());
                        // Caller frame slots are defined later via Peek in visit_call.
                        if !UnallocatedOperand::cast_instruction_operand(op.p()).has_fixed_slot_policy() {
                            if is_wasm_tagged_return {
                                let temp_op = g.temp_location(location);
                                self.mark_as_representation_machine_representation(
                                    location.get_type().representation(),
                                    temp_op.p(),
                                );
                                buffer.outputs.push_back_copy(temp_op.p());
                                buffer.output_nodes.index_mut(i).m().op = if location.is_register() {
                                    g.use_register_for_vreg(
                                        UnallocatedOperand::cast_instruction_operand(temp_op.p()).virtual_register(),
                                    )
                                } else {
                                    temp_op
                                };
                                break 'next;
                            }
                            buffer.outputs.push_back_copy(op.p());
                            buffer.output_nodes.index_mut(i).m().node = OpIndex::new();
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
        match buffer.descriptor.kind() {
            CallDescriptorKind::CallCodeObject => {
                buffer.instruction_args.push_back(Ptr::to(
                    &mut if call_code_immediate && self.is_heap_constant(callee) {
                        g.use_immediate_op_index(callee)
                    } else if call_use_fixed_target_reg {
                        g.use_fixed(callee, JAVA_SCRIPT_CALL_CODE_START_REGISTER)
                    } else {
                        g.use_register(callee)
                    },
                ));
            }
            CallDescriptorKind::CallAddress => {
                // TODO(ahaas): Rename LazyAfterFastCall and similarly called fields on
                // the isolate to reflect that they are used for every direct call to C++
                // and not just for fast API calls.
                deopt_kind = DeoptimizeKind::LazyAfterFastCall;
                buffer.instruction_args.push_back(Ptr::to(&mut if call_address_immediate
                    && self.is_external_constant(callee)
                {
                    g.use_immediate_op_index(callee)
                } else if call_use_fixed_target_reg {
                    g.use_fixed(callee, JAVA_SCRIPT_CALL_CODE_START_REGISTER)
                } else {
                    g.use_register(callee)
                }));
            }
            CallDescriptorKind::CallWasmCapiFunction
            | CallDescriptorKind::CallWasmFunction
            | CallDescriptorKind::CallWasmFunctionIndirect
            | CallDescriptorKind::CallWasmImportWrapper => {
                buffer.instruction_args.push_back(Ptr::to(&mut if call_address_immediate
                    && self.is_relocatable_wasm_constant(callee)
                {
                    g.use_immediate_op_index(callee)
                } else if call_use_fixed_target_reg {
                    g.use_fixed(callee, JAVA_SCRIPT_CALL_CODE_START_REGISTER)
                } else {
                    g.use_register(callee)
                }));
            }
            CallDescriptorKind::ResumeWasmContinuation => {
                rt::dcheck!(!call_use_fixed_target_reg);
                buffer.instruction_args.push_back(Ptr::to(&mut g.use_register(callee)));
            }
            CallDescriptorKind::CallBuiltinPointer => {
                // The common case for builtin pointers is to have the target in a
                // register. If we have a constant, we use a register anyway to simplify
                // related code.
                let mut location = buffer.descriptor.get_input_location(0);
                let location_is_fixed_register = location.is_register() && !location.is_any_register();
                // If earlier phases specified a particular register, don't override
                // their choice.
                let mut op: InstructionOperand = if location_is_fixed_register {
                    g.use_location(callee, location)
                } else if call_use_fixed_target_reg {
                    g.use_fixed(callee, JAVA_SCRIPT_CALL_CODE_START_REGISTER)
                } else {
                    g.use_register(callee)
                };
                buffer.instruction_args.push_back_copy(op.p());
            }
            CallDescriptorKind::CallJSFunction => 'switch: {
                if self.is_heap_constant(callee) {
                    buffer.instruction_args.push_back(Ptr::to(&mut g.use_immediate_op_index(callee)));
                    break 'switch;
                }
                buffer
                    .instruction_args
                    .push_back(Ptr::to(&mut g.use_location(callee, buffer.descriptor.get_input_location(0))));
            }
        }
        // DCHECK_EQ(1u, buffer->instruction_args.size());
        // If the call needs a frame state, we insert the state information as
        // follows (n is the number of value inputs to the frame state):
        // arg 1               : deoptimization id.
        // arg 2 - arg (n + 2) : value inputs to the frame state.
        let mut frame_state_entries: usize = 0;
        // frame_state_entries is only used for debug.
        if !buffer.frame_state_descriptor.is_null() {
            let mut frame_state = frame_state_opt.value();
            // If it was a syntactic tail call we need to drop the current frame and
            // all the frames on top of it that are either inlined extra arguments
            // or a tail caller frame.
            if is_tail_call {
                frame_state = (*self).cast::<FrameStateOp>(V::from_op_index(frame_state)).parent_frame_state().base;
                buffer.m().frame_state_descriptor = buffer.frame_state_descriptor.outer_state();
                while !buffer.frame_state_descriptor.is_null()
                    && matches!(buffer.frame_state_descriptor.type_(), FrameStateType::InlinedExtraArguments)
                {
                    frame_state = (*self).cast::<FrameStateOp>(V::from_op_index(frame_state)).parent_frame_state().base;
                    buffer.m().frame_state_descriptor = buffer.frame_state_descriptor.outer_state();
                }
            }
            let state_id = self.sequence().add_deoptimization_entry(
                buffer.frame_state_descriptor,
                deopt_kind,
                DeoptimizeReason::Unknown,
                node.id(),
                Ptr::to(&mut FeedbackSource::new()),
            );
            buffer.instruction_args.push_back(Ptr::to(&mut g.temp_immediate(state_id)));
            rt::object!(deduplicator = TurboshaftStateObjectDeduplicator::construct(self.instruction_zone()));
            frame_state_entries = 1usize.wrapping_add(self.add_inputs_to_frame_state_descriptor(
                buffer.frame_state_descriptor,
                frame_state,
                g.p(),
                deduplicator,
                buffer.instruction_args.p(),
                FrameStateInputKind::StackSlot,
                self.instruction_zone(),
            ));
            // DCHECK_EQ(1 + frame_state_entries, buffer->instruction_args.size());
        }
        let input_count = buffer.input_count();
        // Split the arguments into pushed_nodes and instruction_args. Pushed
        // arguments require an explicit push instruction before the call and do
        // not appear as arguments to the call. Everything else ends up
        // as an InstructionOperand argument to the call.
        let mut iter = arguments.begin();
        let mut pushed_count: usize = 0;
        let mut skipped_count: usize = 0;
        let dispatch_handle_index = if buffer.descriptor.is_js_function_call() {
            1i32.wrapping_add(Linkage::get_js_call_dispatch_handle_param_index(
                buffer.descriptor.js_parameter_count() as i32
            ))
        } else {
            0i32
        } as usize;
        let mut index: usize = 1;
        while index < input_count {
            'next: {
                // DCHECK_NE(iter, arguments.end());
                if index == dispatch_handle_index {
                    // The graph only has a placeholder for the dispatch handle: the code for
                    // ArchCallJSFunction loads the handle itself, and JavaScript builtins,
                    // which are called directly, don't use it.
                    rt::dcheck!(!is_tail_call);
                    skipped_count = skipped_count.wrapping_add(1);
                    break 'next;
                }
                let mut location = buffer.descriptor.get_input_location(index);
                if is_tail_call {
                    location = LinkageLocation::convert_to_tail_caller_location(location, stack_param_delta);
                }
                let mut op = g.use_location(*iter, location);
                let unallocated = UnallocatedOperand::cast_instruction_operand(op.p());
                if unallocated.has_fixed_slot_policy() && !is_tail_call {
                    let stack_index = unallocated.fixed_slot_index().wrapping_neg().wrapping_sub(1);
                    // This can insert empty slots before stack_index and will insert enough
                    // slots after stack_index to store the parameter.
                    if stack_index as usize >= buffer.pushed_nodes.size() {
                        let num_slots = location.get_size_in_pointers();
                        buffer.pushed_nodes.resize_push_parameter(stack_index.wrapping_add(num_slots) as usize);
                    }
                    let param = PushParameter::new(*iter, location);
                    buffer.pushed_nodes.index_mut(stack_index as usize).assign(param.p());
                    pushed_count = pushed_count.wrapping_add(1);
                } else {
                    if location.is_null_register() {
                        self.emit_move_fpr_to_param(op.p(), location);
                    }
                    buffer.instruction_args.push_back_copy(op.p());
                }
            }
            iter = iter.add(1);
            index += 1;
        }
        // DCHECK_EQ(input_count, buffer->instruction_args.size() + pushed_count + skipped_count - frame_state_entries);
        if is_tail_call && stack_param_delta != 0 {
            // For tail calls that change the size of their parameter list and keep
            // their return address on the stack, move the return address to just above
            // the parameters.
            let saved_return_location = LinkageLocation::for_saved_caller_return_address();
            let return_address = g.use_pointer_location(
                LinkageLocation::convert_to_tail_caller_location(saved_return_location, stack_param_delta),
                saved_return_location,
            );
            buffer.instruction_args.push_back_copy(return_address.p());
        }
    }

    pub unsafe fn update_source_position(&self, instruction: Ptr<Instruction>, node: OpIndex) {
        self.sequence().set_source_position(instruction, *self.source_positions.index_mut(node));
    }

    pub unsafe fn is_source_position_used(&self, node: OpIndex) -> bool {
        if matches!(self.source_position_mode, SourcePositionMode::AllSourcePositions) {
            return true;
        }
        let operation = self.get(V::from_op_index(node));
        // DidntThrow is where the actual call is generated.
        if operation.is::<{ OperationT::<DidntThrowOp>::OPCODE as u8 }>() {
            return true;
        }
        let load = operation.try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>();
        if !load.is_null() {
            return load.kind.with_trap_handler();
        }
        let load = operation.try_cast::<LoadTrustedPointerOp, { OperationT::<LoadTrustedPointerOp>::OPCODE as u8 }>();
        if !load.is_null() {
            return load.kind.with_trap_handler();
        }
        let store = operation.try_cast::<StoreOp, { OperationT::<StoreOp>::OPCODE as u8 }>();
        if !store.is_null() {
            return store.kind.with_trap_handler();
        }
        if operation.is::<{ OperationT::<TrapIfOp>::OPCODE as u8 }>() {
            return true;
        }
        if operation.is::<{ OperationT::<WasmTrapOp>::OPCODE as u8 }>() {
            return true;
        }
        let rmw = operation.try_cast::<AtomicRMWOp, { OperationT::<AtomicRMWOp>::OPCODE as u8 }>();
        if !rmw.is_null() {
            return matches!(rmw.memory_access_kind, MemoryAccessKind::Trapping);
        }
        let lt = operation.try_cast::<Simd128LoadTransformOp, { OperationT::<Simd128LoadTransformOp>::OPCODE as u8 }>();
        if !lt.is_null() {
            return lt.load_kind.with_trap_handler();
        }
        let lt = operation.try_cast::<Simd256LoadTransformOp, { OperationT::<Simd256LoadTransformOp>::OPCODE as u8 }>();
        if !lt.is_null() {
            return lt.load_kind.with_trap_handler();
        }
        let lm = operation.try_cast::<Simd128LaneMemoryOp, { OperationT::<Simd128LaneMemoryOp>::OPCODE as u8 }>();
        if !lm.is_null() {
            return lm.kind.with_trap_handler();
        }
        let dl = operation
            .try_cast::<Simd128LoadPairDeinterleaveOp, { OperationT::<Simd128LoadPairDeinterleaveOp>::OPCODE as u8 }>();
        if !dl.is_null() {
            return dl.load_kind.with_trap_handler();
        }
        if self.additional_trapping_instructions.arrow_mut_2().contains(node.id() as i32) {
            return true;
        }
        false
    }

    pub unsafe fn is_commutative(&self, node: OpIndex) -> bool {
        let op = self.get(V::from_op_index(node));
        let word_binop = op.try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>();
        if !word_binop.is_null() {
            return WordBinopOp::is_commutative_with_kind(word_binop.kind);
        } else {
            let overflow_binop =
                op.try_cast::<OverflowCheckedBinopOp, { OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 }>();
            if !overflow_binop.is_null() {
                return OverflowCheckedBinopOp::is_commutative(overflow_binop.kind);
            } else {
                let float_binop = op.try_cast::<FloatBinopOp, { OperationT::<FloatBinopOp>::OPCODE as u8 }>();
                if !float_binop.is_null() {
                    return matches!(self.ensure_deterministic_nan, EnsureDeterministicNan::NoDeterministicNan)
                        && FloatBinopOp::is_commutative(float_binop.kind);
                } else {
                    let comparison = op.try_cast::<ComparisonOp, { OperationT::<ComparisonOp>::OPCODE as u8 }>();
                    if !comparison.is_null() {
                        return ComparisonOp::is_commutative(comparison.kind);
                    }
                }
            }
        }
        false
    }
}

pub unsafe fn increment_effect_level_for_node(selector: Ptr<InstructionSelector>, node: OpIndex) -> bool {
    // We need to increment the effect level if the operation consumes any of the
    // dimensions of the {kTurboshaftEffectLevelMask}.
    let op = selector.get(V::from_op_index(node));
    if op.is::<{ OperationT::<RetainOp>::OPCODE as u8 }>() {
        // Retain has CanWrite effect so that it's not reordered before the last
        // read it protects, but it shouldn't increment the effect level, since
        // doing a load(x) after a Retain(x) is safe as long as there is not call
        // (or something that can trigger GC) in between Retain(x) and load(x), and
        // if there were, then this call would increment the effect level, which
        // would prevent covering in the ISEL.
        return false;
    }
    let mut t = rt::room!(OpEffects);
    op.effects().can_write() || {
        t = op.effects();
        t.can_allocate_bit()
    }
}

impl InstructionSelector {
    // ===========================================================================
    // ============= Architecture-specific graph covering methods. ===============
    // ===========================================================================

    /// Visit nodes in the given block and generate code.
    pub unsafe fn visit_block(&self, block: Ptr<Block>) {
        rt::dcheck!(self.current_block.is_null());
        self.m().current_block = block;
        // DCHECK_GE(MAX_INT, instructions.size());
        let current_num_instructions = move || self.instructions.size() as i32;
        let current_block_end: i32 = current_num_instructions();
        let mut effect_level: i32 = 0;
        let range = self.nodes(block);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let mut node = begin.deref();
            self.set_effect_level(node, effect_level);
            if increment_effect_level_for_node(self.p(), node) {
                effect_level = effect_level.wrapping_add(1);
            }
            begin.inc();
        }
        // We visit the control first, then the nodes in the block, so the block's
        // control input should be on the same effect level as the last node.
        let terminator = self.block_terminator(block);
        if terminator.valid() {
            self.set_effect_level(terminator, effect_level);
            self.m().current_effect_level = effect_level;
        }
        let finish_emitted_instructions = move |mut node: OpIndex, instruction_start: i32| -> bool {
            if self.instruction_selection_failed() {
                return false;
            }
            if current_num_instructions() == instruction_start {
                return true;
            }
            reverse(self.instructions.begin_mut().offset(instruction_start as isize), self.instructions.end_mut());
            if !node.valid() {
                return true;
            }
            if self.source_positions.is_null() {
                return true;
            }
            let mut source_position = SourcePosition::new(NO_SOURCE_POSITION, SourcePosition::NOT_INLINED);
            let op = self.try_cast_op_mask_t::<Simd128UnaryOp, { OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<Simd128UnaryOp, 0xff000000ff, 8589934631>::VALUE }>(V::from_op_index(node));
            if !op.is_null() {
                // On x64 there exists an optimization that folds
                // `F64x2PromoteLowF32x4` and `S128Load64Zero` together into a single
                // instruction. If the instruction causes an out-of-bounds memory
                // access exception, then the stack trace has to show the source
                // position of the `S128Load64Zero` and not of the
                // `F64x2PromoteLowF32x4`.
                if self.can_optimize_f64x2_promote_low_f32x4(node) {
                    node = op.input().base;
                }
            }
            source_position = *self.source_positions.index_mut(node);
            if source_position.is_known() && self.is_source_position_used(node) {
                self.sequence().set_source_position(*self.instructions.back_mut(), source_position);
            }
            true
        };
        // Generate code for the block control "top down", but schedule the code
        // "bottom up".
        self.visit_control(block);
        if !finish_emitted_instructions(self.block_terminator(block), current_block_end) {
            return;
        }
        // Visit code in reverse control flow order, because architecture-specific
        // matching may cover more than one node at a time.
        let range_2 =
            reversed_iterator_range::<_, Ptr<iterator_range<OpIndexIterator>>>(Ptr::to(&mut self.nodes(block)));
        let begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while ne_op_index_iterator(begin_2, end_2) {
            let mut node = begin_2.deref();
            let current_node_end: i32 = current_num_instructions();
            if self.trapping_loads_to_remove.arrow_mut_2().contains(node.id() as i32) && !self.is_really_used(node) {
                self.mark_as_defined(node);
            }
            if !self.is_used(node) {
                // Skip nodes that are unused, while marking them as Defined so that it's
                // clear that these unused nodes have been visited and will not be Defined
                // later.
                self.mark_as_defined(node);
            } else if !self.is_defined(node) {
                // Generate code for this node "top down", but schedule the code "bottom
                // up".
                self.m().current_effect_level = self.get_effect_level(node);
                self.visit_node(node);
                // Nodes that don't produce a value won't be marked as Defined by
                // visit_node (simply because nodes are marked as defined when instruction
                // selectors do something like `DefinedAsRegister(node)`, which isn't done
                // for non-value nodes like Store). So, we mark every visitted nodes as
                // Defined here, so that it's clear when processing the next nodes (which
                // are earlier in the graph), that this use has already been processed
                // (which is useful for instance when trying to cover inputs, like in
                // `try_prepare_schedule_first_projection`).
                self.mark_as_defined(node);
                if !finish_emitted_instructions(node, current_node_end) {
                    return;
                }
            }
            if !matches!(self.trace_turbo, EnableTraceTurboJson::DisableTraceTurboJson) {
                self.instr_origins
                    .index_mut(node.id() as usize)
                    .assign_move(Ptr::to(&mut pair::<i32, i32>::with_u1(current_num_instructions(), current_node_end)));
            }
            begin_2.inc();
        }
        if !self.params_to_decompress.empty() {
            rt::dcheck!(self.param_instructions_start != -1);
            let g = OperandGenerator::new(self.p());
            let decompress_ops = ZoneVector::<pair<OpIndex, InstructionOperand>>::new(self.zone());
            decompress_ops.reserve(self.params_to_decompress.size());
            for at_3 in rt::each(self.params_to_decompress.begin_mut(), self.params_to_decompress.end_mut()) {
                let pair { first: mut node, second: index } = *at_3;
                let location = self.linkage().get_parameter_location(index);
                let temp_op = g.temp_location(location);
                self.emit_u32(ArchOpcode::ArchNop as u32, temp_op, 0, Ptr::null());
                let use_op: InstructionOperand = if location.is_register() {
                    g.use_register_for_vreg(
                        UnallocatedOperand::cast_instruction_operand(temp_op.p()).virtual_register(),
                    )
                } else {
                    temp_op
                };
                decompress_ops.push_back(Ptr::to(&mut pair::with_u1(node, use_op)));
            }
            let nop_instructions_end: i32 = current_num_instructions();
            for at_4 in rt::each(decompress_ops.begin_mut(), decompress_ops.end_mut()) {
                let pair { first: mut node, second: use_op } = *at_4;
                self.emit_decompress_tagged_param(node, use_op);
            }
            // `instructions` is stored in reverse execution order (higher indices are
            // executed earlier in the block). Rotate so that all `ArchNop` parameter
            // definitions are at the highest indices (executed first on function
            // entry), followed by all `emit_decompress_tagged_param` instructions, before
            // any physical parameter register can be reused as an output.
            rotate(
                self.instructions.begin_mut().offset(self.param_instructions_start as isize),
                self.instructions.begin_mut().offset(nop_instructions_end as isize),
                self.instructions.end_mut(),
            );
            self.params_to_decompress.clear();
        }
        self.m().param_instructions_start = -1;
        // We're done with the block.
        let instruction_block = self.sequence().instruction_block_at_mut(self.rpo_number(block));
        if current_num_instructions() == current_block_end {
            // Avoid empty block: insert a {ArchNop} instruction.
            self.emit(Instruction::make(self.sequence().zone(), ArchOpcode::ArchNop as u32));
        }
        instruction_block.set_code_start(current_num_instructions());
        instruction_block.set_code_end(current_block_end);
        self.m().current_block = Ptr::null();
    }

    pub unsafe fn get_comparison_flag_condition(&self, op: Ptr<ComparisonOp>) -> FlagsCondition {
        match op.kind {
            ComparisonOpKind::Equal => FlagsCondition::Equal,
            ComparisonOpKind::SignedLessThan => FlagsCondition::SignedLessThan,
            ComparisonOpKind::SignedLessThanOrEqual => FlagsCondition::SignedLessThanOrEqual,
            ComparisonOpKind::UnsignedLessThan => FlagsCondition::UnsignedLessThan,
            ComparisonOpKind::UnsignedLessThanOrEqual => FlagsCondition::UnsignedLessThanOrEqual,
        }
    }

    pub unsafe fn mark_pair_projections_as_word32(&self, node: OpIndex) {
        let projection0 = self.find_projection(node, 0);
        if projection0.valid() {
            self.mark_as_word32(projection0.value());
        }
        let projection1 = self.find_projection(node, 1);
        if projection1.valid() {
            self.mark_as_word32(projection1.value());
        }
    }

    pub unsafe fn mark_pair_projections_as_word64(&self, node: OpIndex) {
        let projection0 = self.find_projection(node, 0);
        if projection0.valid() {
            self.mark_as_word64(projection0.value());
        }
        let projection1 = self.find_projection(node, 1);
        if projection1.valid() {
            self.mark_as_word64(projection1.value());
        }
    }

    pub unsafe fn consume_equal_zero(&self, user: Ptr<OpIndex>, value: Ptr<OpIndex>, cont: Ptr<FlagsContinuation>) {
        // Try to combine with comparisons against 0 by simply inverting the branch.
        loop {
            let equal = self
                .try_cast_op_mask_t::<ComparisonOp, { OP_MASK_T_MASK_1095216660735 }, { OP_MASK_T_VALUE_76 }>(
                    V::from_op_index(*value),
                );
            if equal.is_null() {
                break;
            }
            if representations::eq(equal.rep.base, RegisterRepresentation::word32().base) {
                if !self.match_integral_zero(equal.right::<Any>()) {
                    return;
                }
            } else if representations::eq(equal.rep.base, RegisterRepresentation::tagged().base) {
                if !self.match_smi_zero(equal.right::<Any>()) {
                    return;
                }
            } else {
                return;
            }
            if !self.can_cover(*user, *value) {
                return;
            }
            *user.m() = *value;
            *value.m() = equal.left::<Any>().base;
            cont.negate();
        }
    }

    /// ===========================================================================
    /// ============= Vector instruction (SIMD) helper fns. =======================
    /// ===========================================================================
    pub unsafe fn visit_i8x16_relaxed_swizzle(&self, node: OpIndex) { self.visit_i8x16_swizzle(node); }

    pub unsafe fn visit_stack_pointer_greater_than(&self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(STACK_POINTER_GREATER_THAN_CONDITION, node);
        self.visit_stack_pointer_greater_than_with_cont(node, cont.p());
    }

    pub unsafe fn visit_load_stack_check_offset(&self, node: OpIndex) {
        let g = OperandGenerator::new(self.p());
        self.emit_u32(ArchOpcode::ArchStackCheckOffset as u32, g.define_as_register(node), 0, Ptr::null());
    }

    pub unsafe fn visit_load_frame_pointer(&self, node: OpIndex) {
        let g = OperandGenerator::new(self.p());
        self.emit_u32(ArchOpcode::ArchFramePointer as u32, g.define_as_register(node), 0, Ptr::null());
    }

    pub unsafe fn visit_load_stack_pointer(&self, node: OpIndex) {
        let g = OperandGenerator::new(self.p());
        self.emit_u32(ArchOpcode::ArchStackPointer as u32, g.define_as_register(node), 0, Ptr::null());
    }

    pub unsafe fn visit_wasm_fx_arg_buffer(&self, node: OpIndex) {
        let g = OperandGenerator::new(self.p());
        let arg_buffer = LinkageLocation::for_register(
            StaticCallInterfaceDescriptor::<WasmFXSuspendDescriptor>::get_register_parameter_i32_4(2).code() as i32,
            MachineType::None_(),
        );
        self.emit_u32(ArchOpcode::ArchNop as u32, g.define_as_location(node, arg_buffer), 0, Ptr::null());
    }

    pub unsafe fn visit_load_parent_frame_pointer(&self, node: OpIndex) {
        let g = OperandGenerator::new(self.p());
        self.emit_u32(ArchOpcode::ArchParentFramePointer as u32, g.define_as_register(node), 0, Ptr::null());
    }

    pub unsafe fn visit_load_root_register(&self, node: OpIndex) {
        let g = OperandGenerator::new(self.p());
        self.emit_u32(ArchOpcode::ArchRootPointer as u32, g.define_as_register(node), 0, Ptr::null());
    }

    pub unsafe fn visit_float64_acos(&self, node: OpIndex) {
        self.visit_float64_ieee754_unop(node, ArchOpcode::Ieee754Float64Acos as u32);
    }

    pub unsafe fn visit_float64_acosh(&self, node: OpIndex) {
        self.visit_float64_ieee754_unop(node, ArchOpcode::Ieee754Float64Acosh as u32);
    }

    pub unsafe fn visit_float64_asin(&self, node: OpIndex) {
        self.visit_float64_ieee754_unop(node, ArchOpcode::Ieee754Float64Asin as u32);
    }

    pub unsafe fn visit_float64_asinh(&self, node: OpIndex) {
        self.visit_float64_ieee754_unop(node, ArchOpcode::Ieee754Float64Asinh as u32);
    }

    pub unsafe fn visit_float64_atan(&self, node: OpIndex) {
        self.visit_float64_ieee754_unop(node, ArchOpcode::Ieee754Float64Atan as u32);
    }

    pub unsafe fn visit_float64_atanh(&self, node: OpIndex) {
        self.visit_float64_ieee754_unop(node, ArchOpcode::Ieee754Float64Atanh as u32);
    }

    pub unsafe fn visit_float64_atan2(&self, node: OpIndex) {
        self.visit_float64_ieee754_binop(node, ArchOpcode::Ieee754Float64Atan2 as u32);
    }

    pub unsafe fn visit_float64_cbrt(&self, node: OpIndex) {
        self.visit_float64_ieee754_unop(node, ArchOpcode::Ieee754Float64Cbrt as u32);
    }

    pub unsafe fn visit_float64_cos(&self, node: OpIndex) {
        self.visit_float64_ieee754_unop(node, ArchOpcode::Ieee754Float64Cos as u32);
    }

    pub unsafe fn visit_float64_cosh(&self, node: OpIndex) {
        self.visit_float64_ieee754_unop(node, ArchOpcode::Ieee754Float64Cosh as u32);
    }

    pub unsafe fn visit_float64_exp(&self, node: OpIndex) {
        self.visit_float64_ieee754_unop(node, ArchOpcode::Ieee754Float64Exp as u32);
    }

    pub unsafe fn visit_float64_expm1(&self, node: OpIndex) {
        self.visit_float64_ieee754_unop(node, ArchOpcode::Ieee754Float64Expm1 as u32);
    }

    pub unsafe fn visit_float64_log(&self, node: OpIndex) {
        self.visit_float64_ieee754_unop(node, ArchOpcode::Ieee754Float64Log as u32);
    }

    pub unsafe fn visit_float64_log1p(&self, node: OpIndex) {
        self.visit_float64_ieee754_unop(node, ArchOpcode::Ieee754Float64Log1p as u32);
    }

    pub unsafe fn visit_float64_log2(&self, node: OpIndex) {
        self.visit_float64_ieee754_unop(node, ArchOpcode::Ieee754Float64Log2 as u32);
    }

    pub unsafe fn visit_float64_log10(&self, node: OpIndex) {
        self.visit_float64_ieee754_unop(node, ArchOpcode::Ieee754Float64Log10 as u32);
    }

    pub unsafe fn visit_float64_pow(&self, node: OpIndex) {
        self.visit_float64_ieee754_binop(node, ArchOpcode::Ieee754Float64Pow as u32);
    }

    pub unsafe fn visit_float64_sin(&self, node: OpIndex) {
        self.visit_float64_ieee754_unop(node, ArchOpcode::Ieee754Float64Sin as u32);
    }

    pub unsafe fn visit_float64_sinh(&self, node: OpIndex) {
        self.visit_float64_ieee754_unop(node, ArchOpcode::Ieee754Float64Sinh as u32);
    }

    pub unsafe fn visit_float64_tan(&self, node: OpIndex) {
        self.visit_float64_ieee754_unop(node, ArchOpcode::Ieee754Float64Tan as u32);
    }

    pub unsafe fn visit_float64_tanh(&self, node: OpIndex) {
        self.visit_float64_ieee754_unop(node, ArchOpcode::Ieee754Float64Tanh as u32);
    }

    pub unsafe fn visit_load_trusted_pointer(&self, node: OpIndex) {
        let op = (*self.get(V::from_op_index(node))).cast::<LoadTrustedPointerOp>();
        let g = OperandGenerator::new(self.p());
        let mut access_mode = MemoryAccessMode::MemoryAccessDirect;
        if op.kind.with_trap_handler() {
            access_mode = MemoryAccessMode::MemoryAccessTrapping;
        }
        let code = ArchOpcodeField::encode(ArchOpcode::ArchLoadTrustedPointer) | AccessModeField::encode(access_mode);
        rt::dcheck!(op.kind.tagged_base_bit());
        let mut inputs: [InstructionOperand; 5] = [
            g.use_unique_register(op.base().base),
            g.use_immediate(op.offset.wrapping_sub(HEAP_OBJECT_TAG)),
            g.use_unique_register(op.table().base),
            g.use_immediate(op.tag_range.first as i32),
            g.use_immediate(op.tag_range.last as i32),
        ];
        let mut outputs: [InstructionOperand; 1] = [g.define_as_register(node)];
        let mut temps: [InstructionOperand; 1] = [g.temp_register()];
        self.emit_u32_usize(code, 1, outputs.p().cast(), arraysize!(inputs), inputs.p().cast(), 1, temps.p().cast());
    }

    pub unsafe fn mark_as_table_switch_target(&self, block: Ptr<Block>) {
        self.sequence().instruction_block_at_mut(self.rpo_number(block)).set_table_switch_target(true);
    }

    pub unsafe fn emit_table_switch(&self, sw: Ptr<SwitchInfo>, index_operand: Ptr<InstructionOperand>) {
        let g = OperandGenerator::new(self.p());
        let input_count: usize = 2usize.wrapping_add(sw.value_range());
        rt::dcheck!(sw.value_range() <= usize::MAX - 2);
        let inputs = self.zone().allocate_array::<InstructionOperand>(input_count);
        *inputs.add(0).m() = *index_operand;
        let default_operand = g.label(sw.default_branch());
        fill(inputs.add(1), inputs.add(input_count), default_operand.p());
        let range = sw.cases_unsorted();
        for c in rt::each(range.begin(), range.end()) {
            let value = c.value.wrapping_sub(sw.min_value()) as usize;
            rt::dcheck!(0 <= value);
            rt::dcheck!(value.wrapping_add(2) < input_count);
            *inputs.add(value.wrapping_add(2)).m() = g.label(c.branch);
            self.mark_as_table_switch_target(c.branch);
        }
        // If the default operand still exists in the cases, to fill gaps, then we
        // need to mark the default block as table switch target.
        if find_2(inputs.add(2), inputs.add(input_count), default_operand.p()) != inputs.add(input_count) {
            self.mark_as_table_switch_target(sw.default_branch());
        }
        self.emit_u32_usize(ArchOpcode::ArchTableSwitch as u32, 0, Ptr::null(), input_count, inputs, 0, Ptr::null());
    }

    pub unsafe fn emit_binary_search_switch(&self, sw: Ptr<SwitchInfo>, value_operand: Ptr<InstructionOperand>) {
        let g = OperandGenerator::new(self.p());
        let input_count: usize = 2usize.wrapping_add(sw.case_count().wrapping_mul(2));
        rt::dcheck!(sw.case_count() <= (usize::MAX - 2) / 2);
        let inputs = self.zone().allocate_array::<InstructionOperand>(input_count);
        *inputs.add(0).m() = *value_operand;
        *inputs.add(1).m() = g.label(sw.default_branch());
        rt::object!(vector<CaseInfo, allocator<CaseInfo>>, mut cases = sw.cases_sorted_by_value());
        let mut index: usize = 0;
        while index < cases.size() {
            let c = cases.index_mut(index);
            *inputs.add(index.wrapping_mul(2).wrapping_add(2)).m() = g.temp_immediate(c.value);
            *inputs.add(index.wrapping_mul(2).wrapping_add(2).wrapping_add(1)).m() = g.label(c.branch);
            index += 1;
        }
        self.emit_u32_usize(
            ArchOpcode::ArchBinarySearchSwitch as u32,
            0,
            Ptr::null(),
            input_count,
            inputs,
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_bitcast_tagged_to_word(&self, node: OpIndex) { self.emit_identity(node); }

    pub unsafe fn visit_bitcast_word_to_tagged(&self, node: OpIndex) {
        let g = OperandGenerator::new(self.p());
        self.emit_u32_instruction_operand(
            ArchOpcode::ArchNop as u32,
            g.define_same_as_first(node),
            g.use_((*self.get(V::from_op_index(node))).cast::<TaggedBitcastOp>().input()),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_bitcast_smi_to_word(&self, node: OpIndex) { self.emit_identity(node); }

    // 64 bit targets do not implement the following instructions.

    pub unsafe fn visit_int32_pair_add(&self, p1: OpIndex) {
        // 64 bit targets do not implement the following instructions.

        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_int32_pair_sub(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_int32_pair_mul(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_word32_pair_shl(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_word32_pair_shr(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_word32_pair_sar(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_word32_atomic_pair_load(&self, node: OpIndex) { unimplemented!() }

    pub unsafe fn visit_word32_atomic_pair_store(&self, node: OpIndex) { unimplemented!() }

    pub unsafe fn visit_word32_atomic_pair_add(&self, node: OpIndex) { unimplemented!() }

    pub unsafe fn visit_word32_atomic_pair_sub(&self, node: OpIndex) { unimplemented!() }

    pub unsafe fn visit_word32_atomic_pair_and(&self, node: OpIndex) { unimplemented!() }

    pub unsafe fn visit_word32_atomic_pair_or(&self, node: OpIndex) { unimplemented!() }

    pub unsafe fn visit_word32_atomic_pair_xor(&self, node: OpIndex) { unimplemented!() }

    pub unsafe fn visit_word32_atomic_pair_exchange(&self, node: OpIndex) { unimplemented!() }

    pub unsafe fn visit_word32_atomic_pair_compare_exchange(&self, node: OpIndex) { unimplemented!() }

    pub unsafe fn visit_i64x2_splat_i32_pair(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i64x2_replace_lane_i32_pair(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_simd128_load_pair_deinterleave(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i8x16_add_reduce(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i16x8_add_reduce(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i32x4_add_reduce(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i64x2_add_reduce(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_f32x4_add_reduce(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_f64x2_add_reduce(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i8x1_shuffle(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i8x2_shuffle(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i8x4_shuffle(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i8x8_shuffle(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_memory_copy(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_memory_fill(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i32x4_add_pairwise(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i32x4_dot_i8x16_s(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i8x16_move_lane(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i16x8_move_lane(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i32x4_move_lane(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_i64x2_move_lane(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_f32x4_move_lane(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_f64x2_move_lane(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_f16x8_move_lane(&self, p1: OpIndex) {
        fatal_no_security_impact(*UNIMPLEMENTED_CODE_MESSAGE.p(), rt::va!())
    }

    pub unsafe fn visit_parameter(&self, node: OpIndex) {
        let parameter = (*self).cast::<ParameterOp>(V::from_op_index(node));
        let index = parameter.parameter_index;
        let g = OperandGenerator::new(self.p());
        if self.param_instructions_start == -1 {
            // ParameterOps are only present at the beginning of the entry block (and
            // thus visited last during the reverse iteration in `visit_block`).
            rt::dcheck!(self.current_block.index().id() == 0);
            self.m().param_instructions_start = self.instructions.size() as i32;
        }
        if self.linkage().get_parameter_location(index).is_null_register() {
            self.emit_move_param_to_fpr(node, index);
        } else {
            // Parameter 0 is the Wasm instance data (or import data) in trusted space,
            // which uses a different cage base and must not be decompressed.
            let incoming = self.linkage().get_incoming_descriptor();
            if (incoming.is_any_wasm_function_call()
                || incoming.is_wasm_import_wrapper()
                || incoming.is_wasm_capi_function())
                && index > 0
                && (representations::eq(parameter.rep.base, RegisterRepresentation::tagged().base)
                    || representations::eq(parameter.rep.base, RegisterRepresentation::compressed().base))
            {
                self.params_to_decompress.push_back(Ptr::to(&mut pair::with_u1(node, index)));
                return;
            }
            let op: InstructionOperand = if self.linkage().parameter_has_secondary_location(index) {
                g.define_as_dual_location(
                    node,
                    self.linkage().get_parameter_location(index),
                    self.linkage().get_parameter_secondary_location(index),
                )
            } else {
                g.define_as_location(node, self.linkage().get_parameter_location(index))
            };
            self.emit_u32(ArchOpcode::ArchNop as u32, op, 0, Ptr::null());
        }
    }
}

pub unsafe fn exception_location() -> LinkageLocation {
    LinkageLocation::for_register(RETURN_REGISTER0.code() as i32, MachineType::TaggedPointer())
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
    pub unsafe fn visit_if_exception(&self, node: OpIndex) {
        let g = OperandGenerator::new(self.p());
        self.emit_u32(ArchOpcode::ArchNop as u32, g.define_as_location(node, exception_location()), 0, Ptr::null());
    }

    pub unsafe fn visit_osr_value(&self, node: OpIndex) {
        let osr_value = (*self).cast::<OsrValueOp>(V::from_op_index(node));
        let g = OperandGenerator::new(self.p());
        self.emit_u32(
            ArchOpcode::ArchNop as u32,
            g.define_as_location(node, self.linkage().get_osr_value_location(osr_value.index)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_phi(&self, node: OpIndex) {
        let op = self.get(V::from_op_index(node));
        // DCHECK_EQ(op.input_count, predecessor_count(current_block));
        if op.input_count == 1 {
            self.emit_identity(node);
            return;
        }
        let phi = self.instruction_zone().make_phi_instruction(
            self.instruction_zone(),
            self.get_virtual_register(node),
            op.input_count as usize,
        );
        self.sequence().instruction_block_at_mut(self.rpo_number(self.current_block)).add_phi(phi);
        for i in 0..op.input_count as usize {
            let input = op.input(i);
            self.mark_as_used(input);
            phi.set_input(i, self.get_virtual_register(input));
        }
    }

    pub unsafe fn visit_projection(&self, node: OpIndex) {
        let projection = (*self.get(V::from_op_index(node))).cast::<ProjectionOp>();
        let value_op = self.get(V::<AnyOrNone>::from_v_any(projection.input()));
        if value_op.is::<{ OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 }>()
            || value_op.is::<{ OperationT::<OverflowCheckedUnaryOp>::OPCODE as u8 }>()
            || value_op.is::<{ OperationT::<TryChangeOp>::OPCODE as u8 }>()
            || value_op.is::<{ OperationT::<Word32PairBinopOp>::OPCODE as u8 }>()
        {
            if projection.index == 0 {
                self.emit_identity(node);
            } else {
                rt::dcheck!(1 == projection.index);
                self.mark_as_used(projection.input().base);
            }
        } else if value_op.is::<{ OperationT::<Word64AddSub128BinopOp>::OPCODE as u8 }>()
            || value_op.is::<{ OperationT::<Word64MulWideOp>::OPCODE as u8 }>()
            || value_op.is::<{ OperationT::<Word64Add3Op>::OPCODE as u8 }>()
        {
            self.mark_as_used(projection.input().base);
        } else if value_op.is::<{ OperationT::<DidntThrowOp>::OPCODE as u8 }>() {
            // Nothing to do here?
        } else if value_op.is::<{ OperationT::<CallOp>::OPCODE as u8 }>() {
            // Call projections need to be behind the call's DidntThrow.
            unreachable!();
        } else if value_op.is::<{ OperationT::<AtomicWord32PairOp>::OPCODE as u8 }>() {
            // Nothing to do here.
        } else if value_op.is::<{ OperationT::<Simd128LoadPairDeinterleaveOp>::OPCODE as u8 }>() {
            self.mark_as_used(projection.input().base);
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
    pub unsafe fn can_do_branch_if_overflow_fusion(&self, binop: OpIndex) -> bool {
        let graph = self.turboshaft_graph();
        // DCHECK(graph->Get(binop).template Is<OverflowCheckedBinopOp>() || graph->Get(binop).template
        //     Is<OverflowCheckedUnaryOp>());
        // Getting the 1st projection. Projections are always emitted right after the
        // operation, in ascending order.
        let projection0_index = graph.next_index(binop);
        let projection0 = (*graph.get(projection0_index)).cast::<ProjectionOp>();
        rt::dcheck!(projection0.index == 0);
        if self.is_defined(projection0_index) {
            // In Turboshaft, this can only happen if {projection0_index} has already
            // been eagerly scheduled somewhere else, like in
            // try_prepare_schedule_first_projection.
            return true;
        }
        if projection0.saturated_use_count.is(0) {
            // DCHECK(turboshaft_uses(projection0_index).empty());
            return true;
        }
        if !self.in_current_block(binop) {
            // {binop} is not supposed to be defined in the current block, so let's not
            // pull it in this block (the checks would need to be stronger, and it's
            // unlikely that it's doable because of effect levels and all).
            return false;
        }
        // We now need to make sure that all uses of {projection0} are already
        // defined, which will imply that it's fine to define {projection0} and
        // {binop} now.
        let range = self.turboshaft_uses(projection0_index);
        for use_ in rt::values(range.begin(), range.end()) {
            // DCHECK(!Is<MakeTupleOp>(use));
            if self.is_defined(use_) {
                continue;
            }
            if !self.in_current_block(use_) {
                continue;
            }
            if self.get(V::from_op_index(use_)).is::<{ OperationT::<PhiOp>::OPCODE as u8 }>() {
                rt::dcheck!(self.in_current_block(use_));
                // If {projection0} is used by a Phi in the current block, then it has to
                // be a loop phi, and {projection0} has to be its backedge value. This
                // doesn't prevent scheduling {projection0} now, since anyways it
                // necessarily needs to be scheduled after the Phi.
                rt::dcheck!(self.current_block.is_loop());
                continue;
            }
            // {use} is not defined yet (and is not a special case), which means that
            // {projection0} has a use that comes before {binop}, and we thus can't fuse
            // binop with a branch to do a branch-if-overflow.
            return false;
        }
        self.visit_projection(projection0_index);
        true
    }

    pub unsafe fn visit_constant(&self, node: OpIndex) {
        // We must emit a NOP here because every live range needs a defining
        // instruction in the register allocator.
        let g = OperandGenerator::new(self.p());
        self.emit_u32(ArchOpcode::ArchNop as u32, g.define_as_constant(node), 0, Ptr::null());
    }

    pub unsafe fn update_max_pushed_argument_count(&self, count: usize) {
        *self.max_pushed_argument_count.m() = count.max(*self.max_pushed_argument_count);
    }

    pub unsafe fn visit_call(
        &self,
        node: OpIndex,
        exception_handler: Ptr<Block>,
        effect_handlers: Vector<EffectHandler>,
    ) {
        let g = OperandGenerator::new(self.p());
        let call_op = (*self).cast::<CallOp>(V::from_op_index(node));
        let call_descriptor = call_op.descriptor.descriptor;
        let mode: SaveFPRegsMode = if call_descriptor.needs_caller_saved_fp_registers() {
            SaveFPRegsMode::Save
        } else {
            SaveFPRegsMode::Ignore
        };
        if call_descriptor.needs_caller_saved_registers() {
            self.emit_u32(
                ArchOpcode::ArchSaveCallerRegisters as u32
                    | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                        mode as i32,
                    ),
                g.no_output(),
                0,
                Ptr::null(),
            );
        }
        let mut frame_state_descriptor: Ptr<FrameStateDescriptor> = Ptr::null();
        if call_descriptor.needs_frame_state() {
            frame_state_descriptor = self.get_frame_state_descriptor(call_op.frame_state().value().base);
        }
        rt::local!(buffer = CallBuffer::construct(self.zone(), call_descriptor, frame_state_descriptor));
        let flags = call_descriptor.flags();
        // Compute InstructionOperands for inputs and outputs.
        // TODO(turbofan): on some architectures it's probably better to use
        // the code object in a register if there are multiple uses of it.
        // Improve constant pool and the heuristics in the register allocator
        // for where to emit constants.
        let call_buffer_flags =
            Flags::<u32, u32, u32>::with_mask(Self::CALL_CODE_IMMEDIATE | Self::CALL_ADDRESS_IMMEDIATE);
        if bitand_4(flags, CallDescriptorFlag::FixedTargetRegister).to_mask_type() != 0 {
            call_buffer_flags.bitor_assign(Self::CALL_FIXED_TARGET_REGISTER);
        }
        self.initialize_call_buffer(
            node,
            buffer,
            call_buffer_flags,
            call_op.callee().base,
            call_op.frame_state().base,
            call_op.arguments(),
            call_op.results_rep().size() as i32,
            0,
        );
        self.emit_prepare_arguments(buffer.pushed_nodes.p(), call_descriptor, node);
        self.update_max_pushed_argument_count(buffer.pushed_nodes.size());
        if call_descriptor.is_indirect_wasm_function_call() {
            buffer
                .instruction_args
                .push_back(Ptr::to(&mut g.use_immediate64(call_descriptor.signature_hash() as isize)));
        }
        if call_descriptor.requires_entrypoint_tag_for_call() {
            rt::dcheck!(!call_descriptor.is_js_function_call());
            buffer.instruction_args.push_back(Ptr::to(&mut g.temp_immediate(call_descriptor.shifted_tag() as i32)));
        } else if call_descriptor.is_js_function_call() {
            // For JSFunctions we need to know the function's formal parameter count
            // used during code generation.
            let expected_parameter_count = call_descriptor.expected_parameter_count() as u32;
            buffer.instruction_args.push_back(Ptr::to(&mut g.temp_immediate(expected_parameter_count as i32)));
        }
        // Pass label of exception handler block.
        let lazy_deopt_on_throw = *call_op.descriptor.lazy_deopt_on_throw.value();
        if !exception_handler.is_null() {
            flags.bitor_assign(CallDescriptorFlag::HasExceptionHandler);
            buffer.instruction_args.push_back(Ptr::to(&mut g.label(exception_handler)));
        } else if lazy_deopt_on_throw {
            flags.bitor_assign(CallDescriptorFlag::HasExceptionHandler);
            buffer.instruction_args.push_back(Ptr::to(&mut g.use_immediate(LAZY_DEOPT_ON_THROW_SENTINEL)));
        }
        if !effect_handlers.empty() {
            flags.bitor_assign(CallDescriptorFlag::HAS_EFFECT_HANDLER);
            for handler in rt::each(effect_handlers.begin(), effect_handlers.end()) {
                if !handler.is_switch() {
                    buffer.instruction_args.push_back(Ptr::to(&mut g.label(handler.block)));
                    buffer.instruction_args.push_back(Ptr::to(&mut g.use_immediate(handler.sig.index as i32)));
                } else {
                    buffer.instruction_args.push_back(Ptr::to(&mut g.use_immediate(0)));
                    buffer.instruction_args.push_back(Ptr::to(&mut g.use_immediate(0)));
                }
                buffer
                    .instruction_args
                    .push_back(Ptr::to(&mut g.use_immediate(handler.tag_and_kind.raw_value() as i32)));
            }
            buffer.instruction_args.push_back(Ptr::to(&mut g.use_immediate(effect_handlers.size() as i32)));
        } else {
            // This bit had a different meaning before isel, so ensure that it is
            // cleared:
            flags.bitand_assign_flags(bitnot(CallDescriptorFlag::HAS_EFFECT_HANDLER));
        }
        // Select the appropriate opcode based on the call type.
        let opcode: u32 = match call_descriptor.kind() {
            CallDescriptorKind::CallAddress => {
                let gp_param_count = call_descriptor.gp_parameter_count() as i32;
                let fp_param_count = call_descriptor.fp_parameter_count() as i32;
                // We store the param counts as a separate input because they need too
                // many bits to be encoded in the opcode.
                buffer.instruction_args.push_back(Ptr::to(&mut g.use_immediate(
                    (<BitField<i32, 0, 5>>::encode::<{ <BitField<i32, 0, 5>>::MAX }, { BIT_FIELD_SHIFT_0 }>(
                        gp_param_count,
                    ) | <BitField<i32, 5, 5>>::encode::<{ <BitField<i32, 5, 5>>::MAX }, { BIT_FIELD_SHIFT_5 }>(
                        fp_param_count,
                    )) as i32,
                )));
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
        let output_count = buffer.outputs.size();
        let outputs: Ptr<InstructionOperand> = if output_count != 0 { buffer.outputs.front_mut() } else { Ptr::null() };
        let call_instr = self.emit_u32_usize(
            opcode,
            output_count,
            outputs,
            buffer.instruction_args.size(),
            buffer.instruction_args.front_mut(),
            0,
            Ptr::null(),
        );
        if self.instruction_selection_failed() {
            return;
        }
        call_instr.mark_as_call();
        self.emit_prepare_results(buffer.output_nodes.p(), call_descriptor, node);
        if call_descriptor.needs_caller_saved_registers() {
            self.emit_u32(
                ArchOpcode::ArchRestoreCallerRegisters as u32
                    | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                        mode as i32,
                    ),
                g.no_output(),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_tail_call(&self, node: OpIndex) {
        let g = OperandGenerator::new(self.p());
        let call_op = (*self).cast::<TailCallOp>(V::from_op_index(node));
        let caller = self.linkage().get_incoming_descriptor();
        let callee = call_op.descriptor.descriptor;
        rt::dcheck!(caller.can_tail_call(callee));
        let stack_param_delta = callee.get_stack_parameter_delta(caller);
        rt::local!(buffer = CallBuffer::construct(self.zone(), callee, Ptr::null()));
        // Compute InstructionOperands for inputs and outputs.
        let flags = Flags::<u32, u32, u32>::with_mask(Self::CALL_CODE_IMMEDIATE | Self::CALL_TAIL);
        if self.is_tail_call_address_immediate() {
            flags.bitor_assign(Self::CALL_ADDRESS_IMMEDIATE);
        }
        if bitand_4(callee.flags(), CallDescriptorFlag::FixedTargetRegister).to_mask_type() != 0 {
            flags.bitor_assign(Self::CALL_FIXED_TARGET_REGISTER);
        }
        self.initialize_call_buffer(
            node,
            buffer,
            flags,
            call_op.callee(),
            index::OptionalOpIndex::nullopt(),
            call_op.arguments(),
            call_op.outputs_rep().size() as i32,
            stack_param_delta,
        );
        if stack_param_delta > 0 {
            self.update_max_pushed_argument_count(stack_param_delta as usize);
        }
        // Select the appropriate opcode based on the call type.
        let temps = InstructionOperandVector::new(self.zone());
        let mut opcode: u32 = match callee.kind() {
            CallDescriptorKind::CallCodeObject => ArchOpcode::ArchTailCallCodeObject as u32,
            CallDescriptorKind::CallAddress => ArchOpcode::ArchTailCallAddress as u32,
            CallDescriptorKind::CallWasmFunction => ArchOpcode::ArchTailCallWasm as u32,
            CallDescriptorKind::CallWasmFunctionIndirect => ArchOpcode::ArchTailCallWasmIndirect as u32,
            _ => unreachable!(),
        };
        opcode = encode_call_descriptor_flags(opcode, callee.flags());
        self.emit_u32(ArchOpcode::ArchPrepareTailCall as u32, g.no_output(), 0, Ptr::null());
        if callee.is_indirect_wasm_function_call() {
            buffer.instruction_args.push_back(Ptr::to(&mut g.use_immediate64(callee.signature_hash() as isize)));
        }
        if callee.requires_entrypoint_tag_for_call() {
            buffer.instruction_args.push_back(Ptr::to(&mut g.temp_immediate(callee.shifted_tag() as i32)));
        }
        // Add an immediate operand carrying the callee's unpadded stack parameter
        // slot count. Backends that pad odd stack argument areas use this both to
        // check whether a padding slot is present and to zero that slot above the
        // parameters (and above any return address on the stack).
        let unpadded_stack_param_slots = callee.get_offset_to_first_unused_stack_slot().wrapping_sub(1);
        buffer.instruction_args.push_back(Ptr::to(&mut g.temp_immediate(unpadded_stack_param_slots)));
        let first_unused_slot_offset = RETURN_ADDRESS_STACK_SLOT_COUNT.wrapping_add(stack_param_delta);
        buffer.instruction_args.push_back(Ptr::to(&mut g.temp_immediate(first_unused_slot_offset)));
        // Emit the tailcall instruction.
        self.emit_u32_usize(
            opcode,
            0,
            Ptr::null(),
            buffer.instruction_args.size(),
            buffer.instruction_args.front_mut(),
            temps.size(),
            if temps.empty() { Ptr::null() } else { temps.front_mut() },
        );
    }

    pub unsafe fn visit_goto(&self, target: Ptr<Block>) {
        // jump to the next block.
        let g = OperandGenerator::new(self.p());
        self.emit_u32_instruction_operand(ArchOpcode::ArchJmp as u32, g.no_output(), g.label(target), 0, Ptr::null());
    }

    pub unsafe fn visit_return(&self, node: OpIndex) {
        let ret_ = (*self.schedule().get_mut(node)).cast_mut::<ReturnOp>();
        let g = OperandGenerator::new(self.p());
        let return_count = self.linkage().get_incoming_descriptor().return_count();
        let input_count: i32 =
            if return_count == 0 { 1 } else { 1i32.wrapping_add(ret_.return_values().size() as i32) };
        rt::dcheck!(input_count >= 1);
        let value_locations = self.zone().allocate_array::<InstructionOperand>(input_count as usize);
        let pop_count = self.schedule().get_mut(ret_.pop_count().base);
        if pop_count.is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OP_MASK_T_VALUE_83 }>()
            || pop_count.is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OP_MASK_T_VALUE_4294967379 }>()
        {
            *value_locations.add(0).m() = g.use_immediate_op_index(ret_.pop_count().base);
        } else {
            *value_locations.add(0).m() = g.use_register(ret_.pop_count().base);
        }
        for i in 0..return_count {
            let loc = self.linkage().get_return_location(i);
            *value_locations.add(i + 1).m() = g.use_location(*ret_.return_values().index(i), loc);
        }
        self.emit_u32_usize(
            ArchOpcode::ArchRet as u32,
            0,
            Ptr::null(),
            input_count as usize,
            value_locations,
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_branch(&self, branch_node: OpIndex, tbranch: Ptr<Block>, fbranch: Ptr<Block>) {
        let branch = (*self).cast::<BranchOp>(V::from_op_index(branch_node));
        self.try_prepare_schedule_first_projection(branch.condition().base);
        let mut cont = FlagsContinuation::for_hinted_branch(FlagsCondition::NotEqual, tbranch, fbranch, branch.hint);
        self.visit_word_compare_zero(branch_node, branch.condition().base, cont.p());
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
    pub unsafe fn try_prepare_schedule_first_projection(&self, maybe_projection: OpIndex) {
        // The DeoptimizeIf/Branch condition is not a projection.
        let projection = self
            .try_cast::<ProjectionOp, { OperationT::<ProjectionOp>::OPCODE as u8 }>(V::from_op_index(maybe_projection));
        if projection.is_null() {
            return;
        }
        if projection.index != 1 {
            // The DeoptimizeIf/Branch isn't on the Projection[1]
            // (ie, not on the overflow bit of a BinopOverflow).
            return;
        }
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let node = projection.input().base;
        if !self.in_current_block(node) {
            // The projection input is not in the current block, so it shouldn't be
            // emitted now, so we don't need to eagerly schedule its Projection[0].
            return;
        }
        let binop = self.try_cast::<OverflowCheckedBinopOp, { OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 }>(
            V::from_op_index(node),
        );
        let unop = self.try_cast::<OverflowCheckedUnaryOp, { OperationT::<OverflowCheckedUnaryOp>::OPCODE as u8 }>(
            V::from_op_index(node),
        );
        if binop.is_null() && unop.is_null() {
            return;
        }
        // DCHECK(binop->kind == OverflowCheckedBinopOp::Kind::SignedAdd || binop->kind ==
        //     OverflowCheckedBinopOp::Kind::SignedSub || binop->kind == OverflowCheckedBinopOp::Kind::SignedMul);
        // DCHECK_EQ(unop->kind, OverflowCheckedUnaryOp::Kind::Abs);
        if !binop.is_null() {}
        let result = self.find_projection(node, 0);
        if !result.valid() || self.is_defined(result.value()) {
            // No Projection(0), or it's already defined.
            return;
        }
        if !self.in_current_block(result.value()) {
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
        let range = self.turboshaft_uses(result.value());
        for use_ in rt::values(range.begin(), range.end()) {
            // DCHECK(!Is<MakeTupleOp>(use));
            if !self.is_defined(use_)
                && self.in_current_block(use_)
                && !self.is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(V::from_op_index(use_))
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
        self.visit_projection(result.value());
    }

    pub unsafe fn visit_deoptimize_if(&self, node: OpIndex) {
        let deopt = (*self).cast::<DeoptimizeIfOp>(V::from_op_index(node));
        self.try_prepare_schedule_first_projection(deopt.condition().base);
        let mut cont = FlagsContinuation::for_deoptimize(
            if deopt.negated { FlagsCondition::Equal } else { FlagsCondition::NotEqual },
            deopt.parameters.reason(),
            node.id(),
            *deopt.parameters.feedback(),
            deopt.frame_state(),
        );
        self.visit_word_compare_zero(node, deopt.condition().base, cont.p());
    }

    pub unsafe fn visit_select(&self, node: OpIndex) {
        let select = (*self).cast::<SelectOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_3 == 3);
        let mut cont =
            FlagsContinuation::for_select(FlagsCondition::NotEqual, node, select.vtrue().base, select.vfalse().base);
        self.visit_word_compare_zero(node, select.cond().base, cont.p());
    }

    pub unsafe fn visit_wasm_trap(&self, node: OpIndex) {
        let trap = (*self).cast::<WasmTrapOp>(V::from_op_index(node));
        let g = OperandGenerator::new(self.p());
        let mut input = g.temp_immediate(trap.trap_id);
        self.emit_u32_usize(ArchOpcode::ArchTrap as u32, 0, Ptr::null(), 1, input.p(), 0, Ptr::null());
    }

    pub unsafe fn visit_trap_if(&self, node: OpIndex) {
        let trap_if = (*self).cast::<TrapIfOp>(V::from_op_index(node));
        // FrameStates are only used for wasm traps inlined in JS. In that case the
        // trap node will be lowered (replaced) before instruction selection.
        // Therefore any trap_if node has only one input.
        rt::dcheck!(trap_if.input_count == 1);
        let mut cont = FlagsContinuation::for_trap(
            if trap_if.negated { FlagsCondition::Equal } else { FlagsCondition::NotEqual },
            trap_if.trap_id,
        );
        self.visit_word_compare_zero(node, trap_if.condition().base, cont.p());
    }

    pub unsafe fn emit_identity(&self, node: OpIndex) {
        self.emit_identity_with_input(node, self.get(V::from_op_index(node)).input(0));
    }

    pub unsafe fn emit_identity_with_input(&self, node: OpIndex, input: OpIndex) {
        self.mark_as_used(input);
        self.mark_as_defined(node);
        self.set_rename(node, input);
    }

    pub unsafe fn visit_deoptimize(
        &self,
        reason: DeoptimizeReason,
        node_id: u32,
        feedback: Ptr<FeedbackSource>,
        frame_state: OpIndex,
    ) {
        let mut args = InstructionOperandVector::new(self.instruction_zone());
        self.append_deoptimize_arguments(args.p(), reason, node_id, feedback, frame_state, DeoptimizeKind::Eager);
        self.emit_u32_usize(
            ArchOpcode::ArchDeoptimize as u32,
            0,
            Ptr::null(),
            args.size(),
            args.front_mut(),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_debug_break(&self, node: OpIndex) {
        let g = OperandGenerator::new(self.p());
        self.emit_u32(ArchOpcode::ArchDebugBreak as u32, g.no_output(), 0, Ptr::null());
    }

    pub unsafe fn visit_unreachable(&self, node: OpIndex) {
        let g = OperandGenerator::new(self.p());
        self.emit_u32(ArchOpcode::ArchDebugBreak as u32, g.no_output(), 0, Ptr::null());
    }

    pub unsafe fn visit_static_assert(&self, node: OpIndex) {
        let op = (*self).cast::<StaticAssertOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let asserted = op.condition().base;
        rt::object!(scope = UnparkedScopeIfNeeded::construct(self.broker, true));
        rt::object!(os = StdoutStream::construct());
        print_operation(os.cast(), self.get(V::from_op_index(asserted)));
        fatal!(c"Expected Turbofan static assert to hold, but got non-true input:\n  %s".p(), op.source)
    }

    pub unsafe fn visit_comment(&self, node: OpIndex) {
        let comment = (*self.turboshaft_graph().get_mut(node)).cast_mut::<CommentOp>();
        let mut operand =
            self.sequence().add_immediate(Ptr::to(&mut Constant::new(comment.message.raw() as usize as isize))).base;
        self.emit_u32_usize(ArchOpcode::ArchComment as u32, 0, Ptr::null(), 1, operand.p(), 0, Ptr::null());
    }

    pub unsafe fn visit_pause(&self, node: OpIndex) {
        self.emit_u32_usize(ArchOpcode::ArchPause as u32, 0, Ptr::null(), 0, Ptr::null(), 0, Ptr::null());
    }

    pub unsafe fn visit_retain(&self, node: OpIndex) {
        let retain = (*self).cast::<RetainOp>(V::from_op_index(node));
        let g = OperandGenerator::new(self.p());
        rt::dcheck!(INPUT_COUNT_1 == 1);
        if self.is_heap_constant(retain.retained().base) && !self.isolate().is_generating_embedded_builtins() {
            // The code keeps its constants alive (or is deoptimized when they die), so
            // it's enough that it refers to the object. No register has to hold it.
            self.emit_u32_instruction_operand(
                ArchOpcode::ArchNop as u32,
                g.no_output(),
                g.use_immediate_op_index(retain.retained().base),
                0,
                Ptr::null(),
            );
            return;
        }
        self.emit_u32_instruction_operand(
            ArchOpcode::ArchNop as u32,
            g.no_output(),
            g.use_any(retain.retained().base),
            0,
            Ptr::null(),
        );
    }

    /// Visit the node for the control flow at the end of the block, generating
    /// code if necessary.
    pub unsafe fn visit_control(&self, block: Ptr<Block>) {
        let op = block.last_operation_mut(self.schedule());
        let node = self.schedule().index(op);
        let instruction_end = self.instructions.size() as i32;
        match op.opcode {
            Opcode::Goto => {
                self.visit_goto((*op).cast::<GotoOp>().destination);
            }
            Opcode::Return => {
                self.visit_return(node);
            }
            Opcode::TailCall => {
                self.visit_tail_call(node);
            }
            Opcode::Deoptimize => {
                let deoptimize = (*op).cast::<DeoptimizeOp>();
                self.visit_deoptimize(
                    deoptimize.parameters.reason(),
                    node.id(),
                    deoptimize.parameters.feedback(),
                    deoptimize.frame_state().base,
                );
            }
            Opcode::Branch => {
                let branch = (*op).cast::<BranchOp>();
                let tbranch = branch.if_true;
                let fbranch = branch.if_false;
                if tbranch == fbranch {
                    self.visit_goto(tbranch);
                    // Cascade CCMP handled the branch.
                } else {
                    self.visit_branch(node, tbranch, fbranch);
                }
            }
            Opcode::Switch => {
                let swtch = (*op).cast::<SwitchOp>();
                let mut min_value: i32 = i32::MAX;
                let mut max_value: i32 = i32::MIN;
                let cases = ZoneVector::<CaseInfo>::with_size_usize_zone_2(swtch.cases.size(), self.zone());
                let mut i: usize = 0;
                while i < swtch.cases.size() {
                    let c = swtch.cases.index(i);
                    *cases.index_mut(i).m() = CaseInfo { value: c.value, order: 0, branch: c.destination };
                    if min_value > c.value {
                        min_value = c.value;
                    }
                    if max_value < c.value {
                        max_value = c.value;
                    }
                    i += 1;
                }
                let sw = SwitchInfo::new(cases.p(), min_value, max_value, swtch.default_case);
                self.visit_switch(node, sw.p());
                return;
            }
            Opcode::CheckException => {
                let check = (*op).cast::<CheckExceptionOp>();
                self.visit_call(check.throwing_operation().base, check.catch_block, check.effect_handlers);
                self.visit_goto(check.didnt_throw_block);
                return;
            }
            Opcode::Unreachable => {
                self.visit_unreachable(node);
                return;
            }
            Opcode::StaticAssert => {
                self.visit_static_assert(node);
                return;
            }
            Opcode::WasmTrap => {
                self.visit_wasm_trap(node);
                return;
            }
            _ => {
                rt::object!(string, op_string = op.to_string());
                printf(c"\x1b[31mNo ISEL support for: %s\x1b[m\n".p(), rt::va!(op_string.c_str()));
                v8_fatal(c"Unexpected operation #%d:%s".p(), rt::va!(node.id(), op_string.c_str()));
            }
        }
        if !matches!(self.trace_turbo, EnableTraceTurboJson::DisableTraceTurboJson) {
            rt::dcheck!(node.valid());
            let instruction_start = self.instructions.size() as i32;
            self.instr_origins
                .index_mut(node.id() as usize)
                .assign_move(Ptr::to(&mut pair::with_u1(instruction_start, instruction_end)));
        }
    }

    /// Visit the node and generate code, if any.
    pub unsafe fn visit_node(&self, node: OpIndex) {
        self.tick_counter.tick_and_maybe_enter_safepoint();
        let op = self.get(V::from_op_index(node));
        match op.opcode {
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
                rt::dcheck!(op.is_block_terminator());
            }
            Opcode::Parameter => {
                // Parameters should always be scheduled to the first block.
                rt::dcheck!(self.rpo_number(self.block(self.schedule(), node)).to_int() == 0);
                let type_ = self.linkage().get_parameter_type((*op).cast::<ParameterOp>().parameter_index);
                let mut rep = type_.representation();
                if representations::eq((*op).cast::<ParameterOp>().rep.base, RegisterRepresentation::compressed().base)
                {
                    rep = MachineRepresentation::Compressed;
                }
                self.mark_as_representation_machine_representation_op_index(rep, node);
                self.visit_parameter(node);
            }
            Opcode::Change => {
                let change = (*op).cast::<ChangeOp>();
                self.mark_as_representation_machine_representation_op_index(change.to.machine_representation(), node);
                match change.kind {
                    ChangeOpKind::FloatConversion => {
                        if representations::eq(change.from.base, RegisterRepresentation::float64().base) {
                            rt::dcheck!(representations::eq(change.to.base, RegisterRepresentation::float32().base));
                            self.visit_truncate_float64_to_float32(node);
                        } else {
                            rt::dcheck!(representations::eq(change.from.base, RegisterRepresentation::float32().base));
                            rt::dcheck!(representations::eq(change.to.base, RegisterRepresentation::float64().base));
                            self.visit_change_float32_to_float64(node);
                        }
                    }
                    ChangeOpKind::SignedFloatTruncateOverflowToMin
                    | ChangeOpKind::UnsignedFloatTruncateOverflowToMin => {
                        let is_signed = matches!(change.kind, ChangeOpKind::SignedFloatTruncateOverflowToMin);
                        match multi_bool(change.from, change.to, is_signed, change.assumption) {
                            194 | 66 => {
                                self.visit_truncate_float32_to_int32(node);
                            }
                            130 | 2 => {
                                self.visit_truncate_float32_to_uint32(node);
                            }
                            323 => {
                                self.visit_change_float64_to_int32(node);
                            }
                            259 => {
                                self.visit_change_float64_to_uint32(node);
                            }
                            195 => {
                                self.visit_round_float64_to_int32(node);
                            }
                            3 | 131 => {
                                self.visit_truncate_float64_to_uint32(node);
                            }
                            331 => {
                                self.visit_change_float64_to_int64(node);
                            }
                            267 => {
                                self.visit_change_float64_to_uint64(node);
                            }
                            203 | 75 => {
                                self.visit_truncate_float64_to_int64(node);
                            }
                            139 | 11 => {
                                self.visit_change_float64_to_uint64(node);
                            }
                            _ => {
                                // Invalid combination.
                                unreachable!();
                            }
                        }
                    }
                    ChangeOpKind::JSFloatTruncate => {
                        rt::dcheck!(representations::eq(change.from.base, RegisterRepresentation::float64().base));
                        rt::dcheck!(representations::eq(change.to.base, RegisterRepresentation::word32().base));
                        self.visit_truncate_float64_to_word32(node);
                    }
                    ChangeOpKind::JSFloat16TruncateWithBitcast => {
                        rt::dcheck!(representations::eq(RegisterRepresentation::float64().base, change.from.base));
                        rt::dcheck!(representations::eq(RegisterRepresentation::word32().base, change.to.base));
                        self.visit_truncate_float64_to_float16_raw_bits(node);
                    }
                    ChangeOpKind::JSFloat16ChangeWithBitcast => {
                        rt::dcheck!(representations::eq(RegisterRepresentation::word32().base, change.from.base));
                        rt::dcheck!(representations::eq(RegisterRepresentation::float64().base, change.to.base));
                        self.visit_change_float16_raw_bits_to_float64(node);
                    }
                    ChangeOpKind::SignedToFloat => {
                        if representations::eq(change.from.base, RegisterRepresentation::word32().base) {
                            if representations::eq(change.to.base, RegisterRepresentation::float32().base) {
                                self.visit_round_int32_to_float32(node);
                            } else {
                                rt::dcheck!(representations::eq(
                                    change.to.base,
                                    RegisterRepresentation::float64().base
                                ));
                                rt::dcheck!(matches!(change.assumption, ChangeOpAssumption::NoAssumption));
                                self.visit_change_int32_to_float64(node);
                            }
                        } else if representations::eq(change.to.base, RegisterRepresentation::float32().base) {
                            self.visit_round_int64_to_float32(node);
                            return;
                        } else if matches!(change.assumption, ChangeOpAssumption::Reversible) {
                            self.visit_change_int64_to_float64(node);
                            return;
                        } else {
                            self.visit_round_int64_to_float64(node);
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
                        >(change.from, change.to)
                        {
                            16 => {
                                self.visit_round_uint32_to_float32(node);
                            }
                            24 => {
                                self.visit_change_uint32_to_float64(node);
                            }
                            17 => {
                                self.visit_round_uint64_to_float32(node);
                            }
                            25 => {
                                self.visit_round_uint64_to_float64(node);
                            }
                            _ => {
                                unreachable!();
                            }
                        }
                    }
                    ChangeOpKind::ExtractHighHalf => {
                        rt::dcheck!(representations::eq(change.from.base, RegisterRepresentation::float64().base));
                        rt::dcheck!(representations::eq(change.to.base, RegisterRepresentation::word32().base));
                        self.visit_float64_extract_high_word32(node);
                    }
                    ChangeOpKind::ExtractLowHalf => {
                        rt::dcheck!(representations::eq(change.from.base, RegisterRepresentation::float64().base));
                        rt::dcheck!(representations::eq(change.to.base, RegisterRepresentation::word32().base));
                        self.visit_float64_extract_low_word32(node);
                    }
                    ChangeOpKind::ZeroExtend => {
                        rt::dcheck!(representations::eq(change.from.base, RegisterRepresentation::word32().base));
                        rt::dcheck!(representations::eq(change.to.base, RegisterRepresentation::word64().base));
                        self.visit_change_uint32_to_uint64(node);
                    }
                    ChangeOpKind::SignExtend => {
                        rt::dcheck!(representations::eq(change.from.base, RegisterRepresentation::word32().base));
                        rt::dcheck!(representations::eq(change.to.base, RegisterRepresentation::word64().base));
                        self.visit_change_int32_to_int64(node);
                    }
                    ChangeOpKind::Truncate => {
                        rt::dcheck!(representations::eq(change.from.base, RegisterRepresentation::word64().base));
                        rt::dcheck!(representations::eq(change.to.base, RegisterRepresentation::word32().base));
                        self.mark_as_word32(node);
                        self.visit_truncate_int64_to_int32(node);
                    }
                    ChangeOpKind::Bitcast => {
                        match multi::<
                            _,
                            _,
                            MultiSwitch<RegisterRepresentation>,
                            { MAX_VALUE },
                            MultiSwitch<RegisterRepresentation>,
                        >(change.from, change.to)
                        {
                            16 => {
                                self.visit_bitcast_int32_to_float32(node);
                            }
                            25 => {
                                self.visit_bitcast_int64_to_float64(node);
                            }
                            2 => {
                                self.visit_bitcast_float32_to_int32(node);
                            }
                            11 => {
                                self.visit_bitcast_float64_to_int64(node);
                            }
                            _ => {
                                unreachable!();
                            }
                        }
                    }
                }
            }
            Opcode::TryChange => {
                let try_change = (*op).cast::<TryChangeOp>();
                self.mark_as_representation_machine_representation_op_index(
                    try_change.to.machine_representation(),
                    node,
                );
                rt::dcheck!(matches!(
                    try_change.kind,
                    TryChangeOpKind::SignedFloatTruncateOverflowUndefined
                        | TryChangeOpKind::UnsignedFloatTruncateOverflowUndefined
                ));
                let is_signed = matches!(try_change.kind, TryChangeOpKind::SignedFloatTruncateOverflowUndefined);
                match multi_2::<_, _, _, MultiSwitchIntegral<bool, 2>, { MAX_VALUE }, MultiSwitch<FloatRepresentation>>(
                    try_change.from,
                    try_change.to,
                    is_signed,
                ) {
                    75 => {
                        self.visit_try_truncate_float64_to_int64(node);
                    }
                    11 => {
                        self.visit_try_truncate_float64_to_uint64(node);
                    }
                    67 => {
                        self.visit_try_truncate_float64_to_int32(node);
                    }
                    3 => {
                        self.visit_try_truncate_float64_to_uint32(node);
                    }
                    74 => {
                        self.visit_try_truncate_float32_to_int64(node);
                    }
                    10 => {
                        self.visit_try_truncate_float32_to_uint64(node);
                    }
                    _ => {
                        unreachable!();
                    }
                }
            }
            Opcode::Constant => {
                let constant = (*op).cast::<ConstantOp>();
                match constant.kind {
                    ConstantOpKind::Word32
                    | ConstantOpKind::Word64
                    | ConstantOpKind::Smi
                    | ConstantOpKind::TaggedIndex
                    | ConstantOpKind::External => {}
                    ConstantOpKind::Float32 => {
                        self.mark_as_float32(node);
                    }
                    ConstantOpKind::Float64 => {
                        self.mark_as_float64(node);
                    }
                    ConstantOpKind::HeapObject | ConstantOpKind::TrustedHeapObject => {
                        self.mark_as_tagged(node);
                    }
                    ConstantOpKind::CompressedHeapObject => {
                        self.mark_as_compressed(node);
                    }
                    ConstantOpKind::Number => {
                        if !is_smi_double(constant.number().get_scalar()) {
                            self.mark_as_tagged(node);
                        }
                    }
                    ConstantOpKind::RelocatableWasmCall
                    | ConstantOpKind::RelocatableWasmStubCall
                    | ConstantOpKind::RelocatableWasmCanonicalSignatureId
                    | ConstantOpKind::RelocatableWasmIndirectCallTarget
                    | ConstantOpKind::RelocatableWasmCodePointer => {}
                }
                self.visit_constant(node);
            }
            Opcode::WordUnary => {
                let unop = (*op).cast::<WordUnaryOp>();
                if representations::eq(unop.rep.base.base, WordRepresentation::word32().base.base) {
                    self.mark_as_word32(node);
                    match unop.kind {
                        WordUnaryOpKind::ReverseBytes => {
                            self.visit_word32_reverse_bytes(node);
                        }
                        WordUnaryOpKind::CountLeadingZeros => {
                            self.visit_word32_clz(node);
                        }
                        WordUnaryOpKind::CountTrailingZeros => {
                            self.visit_word32_ctz(node);
                        }
                        WordUnaryOpKind::PopCount => {
                            self.visit_word32_popcnt(node);
                        }
                        WordUnaryOpKind::SignExtend8 => {
                            self.visit_sign_extend_word8_to_int32(node);
                        }
                        WordUnaryOpKind::SignExtend16 => {
                            self.visit_sign_extend_word16_to_int32(node);
                        }
                    }
                } else {
                    rt::dcheck!(representations::eq(unop.rep.base.base, WordRepresentation::word64().base.base));
                    self.mark_as_word64(node);
                    match unop.kind {
                        WordUnaryOpKind::ReverseBytes => {
                            self.visit_word64_reverse_bytes(node);
                        }
                        WordUnaryOpKind::CountLeadingZeros => {
                            self.visit_word64_clz(node);
                        }
                        WordUnaryOpKind::CountTrailingZeros => {
                            self.visit_word64_ctz(node);
                        }
                        WordUnaryOpKind::PopCount => {
                            self.visit_word64_popcnt(node);
                        }
                        WordUnaryOpKind::SignExtend8 => {
                            self.visit_sign_extend_word8_to_int64(node);
                        }
                        WordUnaryOpKind::SignExtend16 => {
                            self.visit_sign_extend_word16_to_int64(node);
                        }
                    }
                }
            }
            Opcode::WordBinop => {
                let binop = (*op).cast::<WordBinopOp>();
                if representations::eq(binop.rep.base.base, WordRepresentation::word32().base.base) {
                    self.mark_as_word32(node);
                    match binop.kind {
                        WordBinopOpKind::Add => {
                            self.visit_int32_add(node);
                        }
                        WordBinopOpKind::Mul => {
                            self.visit_int32_mul(node);
                        }
                        WordBinopOpKind::SignedMulOverflownBits => {
                            self.visit_int32_mul_high(node);
                        }
                        WordBinopOpKind::UnsignedMulOverflownBits => {
                            self.visit_uint32_mul_high(node);
                        }
                        WordBinopOpKind::BitwiseAnd => {
                            self.visit_word32_and(node);
                        }
                        WordBinopOpKind::BitwiseOr => {
                            self.visit_word32_or(node);
                        }
                        WordBinopOpKind::BitwiseXor => {
                            self.visit_word32_xor(node);
                        }
                        WordBinopOpKind::Sub => {
                            self.visit_int32_sub(node);
                        }
                        WordBinopOpKind::SignedDiv => {
                            self.visit_int32_div(node);
                        }
                        WordBinopOpKind::UnsignedDiv => {
                            self.visit_uint32_div(node);
                        }
                        WordBinopOpKind::SignedMod => {
                            self.visit_int32_mod(node);
                        }
                        WordBinopOpKind::UnsignedMod => {
                            self.visit_uint32_mod(node);
                        }
                    }
                } else {
                    rt::dcheck!(representations::eq(binop.rep.base.base, WordRepresentation::word64().base.base));
                    self.mark_as_word64(node);
                    match binop.kind {
                        WordBinopOpKind::Add => {
                            self.visit_int64_add(node);
                        }
                        WordBinopOpKind::Mul => {
                            self.visit_int64_mul(node);
                        }
                        WordBinopOpKind::SignedMulOverflownBits => {
                            self.visit_int64_mul_high(node);
                        }
                        WordBinopOpKind::UnsignedMulOverflownBits => {
                            self.visit_uint64_mul_high(node);
                        }
                        WordBinopOpKind::BitwiseAnd => {
                            self.visit_word64_and(node);
                        }
                        WordBinopOpKind::BitwiseOr => {
                            self.visit_word64_or(node);
                        }
                        WordBinopOpKind::BitwiseXor => {
                            self.visit_word64_xor(node);
                        }
                        WordBinopOpKind::Sub => {
                            self.visit_int64_sub(node);
                        }
                        WordBinopOpKind::SignedDiv => {
                            self.visit_int64_div(node);
                        }
                        WordBinopOpKind::UnsignedDiv => {
                            self.visit_uint64_div(node);
                        }
                        WordBinopOpKind::SignedMod => {
                            self.visit_int64_mod(node);
                        }
                        WordBinopOpKind::UnsignedMod => {
                            self.visit_uint64_mod(node);
                        }
                    }
                }
            }
            Opcode::FloatUnary => {
                let unop = (*op).cast::<FloatUnaryOp>();
                if representations::eq(unop.rep.base.base, RegisterRepresentation::float32().base) {
                    self.mark_as_float32(node);
                    match unop.kind {
                        FloatUnaryOpKind::Abs => {
                            self.visit_float32_abs(node);
                        }
                        FloatUnaryOpKind::Negate => {
                            self.visit_float32_neg(node);
                        }
                        FloatUnaryOpKind::RoundDown => {
                            self.visit_float32_round_down(node);
                        }
                        FloatUnaryOpKind::RoundUp => {
                            self.visit_float32_round_up(node);
                        }
                        FloatUnaryOpKind::RoundToZero => {
                            self.visit_float32_round_truncate(node);
                        }
                        FloatUnaryOpKind::RoundTiesEven => {
                            self.visit_float32_round_ties_even(node);
                        }
                        FloatUnaryOpKind::Sqrt => {
                            self.visit_float32_sqrt(node);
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
                    rt::dcheck!(representations::eq(unop.rep.base.base, RegisterRepresentation::float64().base));
                    self.mark_as_float64(node);
                    match unop.kind {
                        FloatUnaryOpKind::Abs => {
                            self.visit_float64_abs(node);
                        }
                        FloatUnaryOpKind::Negate => {
                            self.visit_float64_neg(node);
                        }
                        FloatUnaryOpKind::SilenceNaN => {
                            self.visit_float64_silence_nan(node);
                        }
                        FloatUnaryOpKind::RoundDown => {
                            self.visit_float64_round_down(node);
                        }
                        FloatUnaryOpKind::RoundUp => {
                            self.visit_float64_round_up(node);
                        }
                        FloatUnaryOpKind::RoundToZero => {
                            self.visit_float64_round_truncate(node);
                        }
                        FloatUnaryOpKind::RoundTiesEven => {
                            self.visit_float64_round_ties_even(node);
                        }
                        FloatUnaryOpKind::Log => {
                            self.visit_float64_log(node);
                        }
                        FloatUnaryOpKind::Log2 => {
                            self.visit_float64_log2(node);
                        }
                        FloatUnaryOpKind::Log10 => {
                            self.visit_float64_log10(node);
                        }
                        FloatUnaryOpKind::Log1p => {
                            self.visit_float64_log1p(node);
                        }
                        FloatUnaryOpKind::Sqrt => {
                            self.visit_float64_sqrt(node);
                        }
                        FloatUnaryOpKind::Cbrt => {
                            self.visit_float64_cbrt(node);
                        }
                        FloatUnaryOpKind::Exp => {
                            self.visit_float64_exp(node);
                        }
                        FloatUnaryOpKind::Expm1 => {
                            self.visit_float64_expm1(node);
                        }
                        FloatUnaryOpKind::Sin => {
                            self.visit_float64_sin(node);
                        }
                        FloatUnaryOpKind::Cos => {
                            self.visit_float64_cos(node);
                        }
                        FloatUnaryOpKind::Sinh => {
                            self.visit_float64_sinh(node);
                        }
                        FloatUnaryOpKind::Cosh => {
                            self.visit_float64_cosh(node);
                        }
                        FloatUnaryOpKind::Acos => {
                            self.visit_float64_acos(node);
                        }
                        FloatUnaryOpKind::Asin => {
                            self.visit_float64_asin(node);
                        }
                        FloatUnaryOpKind::Asinh => {
                            self.visit_float64_asinh(node);
                        }
                        FloatUnaryOpKind::Acosh => {
                            self.visit_float64_acosh(node);
                        }
                        FloatUnaryOpKind::Tan => {
                            self.visit_float64_tan(node);
                        }
                        FloatUnaryOpKind::Tanh => {
                            self.visit_float64_tanh(node);
                        }
                        FloatUnaryOpKind::Atan => {
                            self.visit_float64_atan(node);
                        }
                        FloatUnaryOpKind::Atanh => {
                            self.visit_float64_atanh(node);
                        }
                    }
                }
            }
            Opcode::FloatBinop => {
                let binop = (*op).cast::<FloatBinopOp>();
                if representations::eq(binop.rep.base.base, RegisterRepresentation::float32().base) {
                    self.mark_as_float32(node);
                    match binop.kind {
                        FloatBinopOpKind::Add => {
                            self.visit_float32_add(node);
                        }
                        FloatBinopOpKind::Sub => {
                            self.visit_float32_sub(node);
                        }
                        FloatBinopOpKind::Mul => {
                            self.visit_float32_mul(node);
                        }
                        FloatBinopOpKind::Div => {
                            self.visit_float32_div(node);
                        }
                        FloatBinopOpKind::Min => {
                            self.visit_float32_min(node);
                        }
                        FloatBinopOpKind::Max => {
                            self.visit_float32_max(node);
                        }
                        FloatBinopOpKind::Mod | FloatBinopOpKind::Power | FloatBinopOpKind::Atan2 => {
                            unreachable!();
                        }
                    }
                } else {
                    rt::dcheck!(representations::eq(binop.rep.base.base, RegisterRepresentation::float64().base));
                    self.mark_as_float64(node);
                    match binop.kind {
                        FloatBinopOpKind::Add => {
                            self.visit_float64_add(node);
                        }
                        FloatBinopOpKind::Sub => {
                            self.visit_float64_sub(node);
                        }
                        FloatBinopOpKind::Mul => {
                            self.visit_float64_mul(node);
                        }
                        FloatBinopOpKind::Div => {
                            self.visit_float64_div(node);
                        }
                        FloatBinopOpKind::Mod => {
                            self.visit_float64_mod(node);
                        }
                        FloatBinopOpKind::Min => {
                            self.visit_float64_min(node);
                        }
                        FloatBinopOpKind::Max => {
                            self.visit_float64_max(node);
                        }
                        FloatBinopOpKind::Power => {
                            self.visit_float64_pow(node);
                        }
                        FloatBinopOpKind::Atan2 => {
                            self.visit_float64_atan2(node);
                        }
                    }
                }
            }
            Opcode::Word64AddSub128Binop => {
                let wideop = (*op).cast::<Word64AddSub128BinopOp>();
                self.mark_pair_projections_as_word64(node);
                match wideop.kind {
                    Word64AddSub128BinopOpKind::Add => {
                        self.visit_uint64_add128(node);
                    }
                    Word64AddSub128BinopOpKind::Sub => {
                        self.visit_uint64_sub128(node);
                    }
                }
            }
            Opcode::Word64Add3 => {
                self.mark_pair_projections_as_word64(node);
                self.visit_uint64_add3_with_carry(node);
            }
            Opcode::Word64MulWide => {
                let wideop = (*op).cast::<Word64MulWideOp>();
                self.mark_pair_projections_as_word64(node);
                match wideop.kind {
                    Word64MulWideOpKind::Signed => {
                        self.visit_word64_mul_wide(node, true);
                    }
                    Word64MulWideOpKind::Unsigned => {
                        self.visit_word64_mul_wide(node, false);
                    }
                }
            }
            Opcode::OverflowCheckedBinop => {
                let binop = (*op).cast::<OverflowCheckedBinopOp>();
                if representations::eq(binop.rep.base.base, WordRepresentation::word32().base.base) {
                    self.mark_as_word32(node);
                    match binop.kind {
                        OverflowCheckedBinopOpKind::SignedAdd => {
                            self.visit_int32_add_with_overflow(node);
                        }
                        OverflowCheckedBinopOpKind::SignedMul => {
                            self.visit_int32_mul_with_overflow(node);
                        }
                        OverflowCheckedBinopOpKind::SignedSub => {
                            self.visit_int32_sub_with_overflow(node);
                        }
                    }
                } else {
                    rt::dcheck!(representations::eq(binop.rep.base.base, WordRepresentation::word64().base.base));
                    self.mark_as_word64(node);
                    match binop.kind {
                        OverflowCheckedBinopOpKind::SignedAdd => {
                            self.visit_int64_add_with_overflow(node);
                        }
                        OverflowCheckedBinopOpKind::SignedMul => {
                            self.visit_int64_mul_with_overflow(node);
                        }
                        OverflowCheckedBinopOpKind::SignedSub => {
                            self.visit_int64_sub_with_overflow(node);
                        }
                    }
                }
            }
            Opcode::OverflowCheckedUnary => {
                let unop = (*op).cast::<OverflowCheckedUnaryOp>();
                if representations::eq(unop.rep.base.base, WordRepresentation::word32().base.base) {
                    self.mark_as_word32(node);
                    match unop.kind {
                        OverflowCheckedUnaryOpKind::Abs => {
                            self.visit_int32_abs_with_overflow(node);
                        }
                    }
                } else {
                    rt::dcheck!(representations::eq(unop.rep.base.base, WordRepresentation::word64().base.base));
                    self.mark_as_word64(node);
                    match unop.kind {
                        OverflowCheckedUnaryOpKind::Abs => {
                            self.visit_int64_abs_with_overflow(node);
                        }
                    }
                }
            }
            Opcode::Shift => {
                let shift = (*op).cast::<ShiftOp>();
                if representations::eq(shift.rep.base.base, RegisterRepresentation::word32().base) {
                    self.mark_as_word32(node);
                    match shift.kind {
                        ShiftOpKind::ShiftRightArithmeticShiftOutZeros | ShiftOpKind::ShiftRightArithmetic => {
                            self.visit_word32_sar(node);
                        }
                        ShiftOpKind::ShiftRightLogical => {
                            self.visit_word32_shr(node);
                        }
                        ShiftOpKind::ShiftLeft => {
                            self.visit_word32_shl(node);
                        }
                        ShiftOpKind::RotateRight => {
                            self.visit_word32_ror(node);
                        }
                        ShiftOpKind::RotateLeft => {
                            self.visit_word32_rol(node);
                        }
                    }
                } else {
                    rt::dcheck!(representations::eq(shift.rep.base.base, RegisterRepresentation::word64().base));
                    self.mark_as_word64(node);
                    match shift.kind {
                        ShiftOpKind::ShiftRightArithmeticShiftOutZeros | ShiftOpKind::ShiftRightArithmetic => {
                            self.visit_word64_sar(node);
                        }
                        ShiftOpKind::ShiftRightLogical => {
                            self.visit_word64_shr(node);
                        }
                        ShiftOpKind::ShiftLeft => {
                            self.visit_word64_shl(node);
                        }
                        ShiftOpKind::RotateRight => {
                            self.visit_word64_ror(node);
                        }
                        ShiftOpKind::RotateLeft => {
                            self.visit_word64_rol(node);
                        }
                    }
                }
            }
            Opcode::Call => {
                // Process the call at `DidntThrow`, when we know if exceptions are caught
                // or not.
            }
            Opcode::DidntThrow => {
                if self.current_block.begin().eq(node) {
                    rt::dcheck!(self.current_block.predecessor_count() == 1);
                // DCHECK(current_block->last_predecessor() ->last_operation(*this->turboshaft_graph()) .Is<CheckExceptionOp>());
                // In this case, the Call has been generated at the `CheckException`
                // already.
                } else {
                    self.visit_call((*op).cast::<DidntThrowOp>().throwing_operation(), Ptr::null(), Vector::new());
                }
                self.emit_identity(node);
            }
            Opcode::FrameConstant => {
                let constant = (*op).cast::<FrameConstantOp>();
                let g = OperandGenerator::new(self.p());
                match constant.kind {
                    FrameConstantOpKind::StackCheckOffset => {
                        self.emit_u32(
                            ArchOpcode::ArchStackCheckOffset as u32,
                            g.define_as_register(node),
                            0,
                            Ptr::null(),
                        );
                    }
                    FrameConstantOpKind::FramePointer => {
                        self.emit_u32(ArchOpcode::ArchFramePointer as u32, g.define_as_register(node), 0, Ptr::null());
                    }
                    FrameConstantOpKind::ParentFramePointer => {
                        self.emit_u32(
                            ArchOpcode::ArchParentFramePointer as u32,
                            g.define_as_register(node),
                            0,
                            Ptr::null(),
                        );
                    }
                }
            }
            Opcode::StackPointerGreaterThan => {
                self.visit_stack_pointer_greater_than(node);
            }
            Opcode::Comparison => {
                let comparison = (*op).cast::<ComparisonOp>();
                match multi::<
                    _,
                    _,
                    MultiSwitch<RegisterRepresentation>,
                    { MultiSwitchIntegral::<ComparisonOpKind, 8>::MAX_VALUE },
                    MultiSwitchIntegral<ComparisonOpKind, 8>,
                >(comparison.kind, comparison.rep)
                {
                    0 => {
                        self.visit_word32_equal(node);
                    }
                    8 => {
                        self.visit_word64_equal(node);
                    }
                    16 => {
                        self.visit_float32_equal(node);
                    }
                    24 => {
                        self.visit_float64_equal(node);
                    }
                    32 => {
                        self.visit_word32_equal(node);
                    }
                    1 => {
                        self.visit_int32_less_than(node);
                    }
                    9 => {
                        self.visit_int64_less_than(node);
                    }
                    17 => {
                        self.visit_float32_less_than(node);
                    }
                    25 => {
                        self.visit_float64_less_than(node);
                    }
                    2 => {
                        self.visit_int32_less_than_or_equal(node);
                    }
                    10 => {
                        self.visit_int64_less_than_or_equal(node);
                    }
                    18 => {
                        self.visit_float32_less_than_or_equal(node);
                    }
                    26 => {
                        self.visit_float64_less_than_or_equal(node);
                    }
                    3 => {
                        self.visit_uint32_less_than(node);
                    }
                    11 => {
                        self.visit_uint64_less_than(node);
                    }
                    4 => {
                        self.visit_uint32_less_than_or_equal(node);
                    }
                    12 => {
                        self.visit_uint64_less_than_or_equal(node);
                    }
                    _ => {
                        unreachable!();
                    }
                }
            }
            Opcode::Load => {
                let load = (*op).cast::<LoadOp>();
                let loaded_type = load.machine_type();
                self.mark_as_representation_machine_representation_op_index(loaded_type.representation(), node);
                if load.kind.maybe_unaligned_bit() {
                    rt::dcheck!(!load.kind.with_trap_handler());
                    rt::dcheck!(!load.kind.is_atomic());
                    if matches!(loaded_type.representation(), MachineRepresentation::Word8)
                        || Self::alignment_requirements().is_unaligned_load_supported(loaded_type.representation())
                    {
                        self.visit_load(node);
                        return;
                    } else {
                        self.visit_unaligned_load(node);
                        return;
                    }
                } else if load.kind.is_atomic() {
                    if representations::eq(load.result_rep.base, RegisterRepresentation::word32().base) {
                        self.visit_word32_atomic_load(node);
                        return;
                    } else if representations::eq(load.result_rep.base, RegisterRepresentation::word64().base) {
                        self.visit_word64_atomic_load(node);
                        return;
                    } else if representations::eq(load.result_rep.base, RegisterRepresentation::tagged().base)
                        || representations::eq(load.result_rep.base, RegisterRepresentation::compressed().base)
                    {
                        if TAGGED_SIZE == 4 {
                            self.visit_word32_atomic_load(node);
                        } else {
                            self.visit_word64_atomic_load(node);
                        }
                        return;
                    }
                } else if load.kind.with_trap_handler() {
                    rt::dcheck!(!load.kind.maybe_unaligned_bit());
                    self.visit_trapping_load(node);
                    return;
                } else {
                    self.visit_load(node);
                    return;
                }
                unreachable!();
            }
            Opcode::LoadTrustedPointer => {
                self.mark_as_tagged(node);
                self.visit_load_trusted_pointer(node);
            }
            Opcode::Store => {
                let store = (*op).cast::<StoreOp>();
                let mut rep = store.stored_rep.to_machine_type().representation();
                if store.kind.maybe_unaligned_bit() {
                    rt::dcheck!(!store.kind.with_trap_handler());
                    rt::dcheck!(matches!(store.write_barrier, WriteBarrierKind::NoWriteBarrier));
                    if matches!(rep, MachineRepresentation::Word8)
                        || Self::alignment_requirements().is_unaligned_store_supported(rep)
                    {
                        self.visit_store(node);
                    } else {
                        self.visit_unaligned_store(node);
                    }
                } else if store.kind.is_atomic() {
                    if store.stored_rep.size_in_bytes() == 8 {
                        self.visit_word64_atomic_store(node);
                        return;
                    } else {
                        rt::dcheck!(store.stored_rep.size_in_bytes() <= 4);
                        self.visit_word32_atomic_store(node);
                        return;
                    }
                } else if store.kind.with_trap_handler() {
                    rt::dcheck!(!store.kind.maybe_unaligned_bit());
                    self.visit_trapping_store(node);
                    return;
                } else {
                    self.visit_store(node);
                    return;
                }
            }
            Opcode::TaggedBitcast => {
                let cast = (*op).cast::<TaggedBitcastOp>();
                match multi::<
                    _,
                    _,
                    MultiSwitch<RegisterRepresentation>,
                    { MAX_VALUE },
                    MultiSwitch<RegisterRepresentation>,
                >(cast.from, cast.to)
                {
                    4 => {
                        self.mark_as_word32(node);
                        rt::dcheck!(matches!(cast.kind, TaggedBitcastOpKind::Smi));
                        rt::dcheck!(smi_values_are31_bits());
                        self.visit_bitcast_smi_to_word(node);
                    }
                    12 => {
                        self.mark_as_word64(node);
                        self.visit_bitcast_tagged_to_word(node);
                    }
                    32 | 33 => {
                        if matches!(cast.kind, TaggedBitcastOpKind::Smi) {
                            rt::dcheck!(representations::eq(cast.from.base, RegisterRepresentation::word_ptr().base));
                            self.mark_as_representation_machine_representation_op_index(
                                MachineRepresentation::TaggedSigned,
                                node,
                            );
                            self.emit_identity(node);
                        } else {
                            self.mark_as_tagged(node);
                            self.visit_bitcast_word_to_tagged(node);
                        }
                    }
                    5 => {
                        self.mark_as_word32(node);
                        if matches!(cast.kind, TaggedBitcastOpKind::Smi) {
                            self.visit_bitcast_smi_to_word(node);
                        } else {
                            self.visit_bitcast_tagged_to_word(node);
                        }
                    }
                    _ => {
                        unimplemented!();
                    }
                }
            }
            Opcode::Phi => {
                self.mark_as_representation((*op).cast::<PhiOp>().rep, node);
                self.visit_phi(node);
            }
            Opcode::Projection => {
                self.visit_projection(node);
            }
            Opcode::DeoptimizeIf => {
                self.visit_deoptimize_if(node);
            }
            Opcode::TrapIf => {
                self.visit_trap_if(node);
            }
            Opcode::WasmFXArgBuffer => {
                self.visit_wasm_fx_arg_buffer(node);
            }
            Opcode::CatchBlockBegin => {
                self.mark_as_tagged(node);
                self.visit_if_exception(node);
            }
            Opcode::Retain => {
                self.visit_retain(node);
            }
            Opcode::OsrValue => {
                self.mark_as_tagged(node);
                self.visit_osr_value(node);
            }
            Opcode::StackSlot => {
                self.visit_stack_slot(node);
            }
            Opcode::FrameState => {
                // FrameState is covered as part of calls.
                unreachable!();
            }
            Opcode::LoadRootRegister => {
                self.visit_load_root_register(node);
            }
            Opcode::AssumeMap => {
                // AssumeMap is used as a hint for optimization phases but does not
                // produce any code.
            }
            Opcode::DebugBreak => {
                self.visit_debug_break(node);
            }
            Opcode::AbortCSADcheck => {
                self.visit_abort_csa_dcheck(node);
            }
            Opcode::Select => {
                let select = (*op).cast::<SelectOp>();
                // If there is a Select, then it should only be one that is supported by
                // the machine, and it should be meant to be implementation with cmove.
                rt::dcheck!(matches!(select.implem, SelectOpImplementation::ForceCMove));
                self.mark_as_representation(select.rep, node);
                self.visit_select(node);
            }
            Opcode::Word32PairBinop => {
                let binop = (*op).cast::<Word32PairBinopOp>();
                self.mark_pair_projections_as_word32(node);
                match binop.kind {
                    Word32PairBinopOpKind::Add => {
                        self.visit_int32_pair_add(node);
                    }
                    Word32PairBinopOpKind::Sub => {
                        self.visit_int32_pair_sub(node);
                    }
                    Word32PairBinopOpKind::Mul => {
                        self.visit_int32_pair_mul(node);
                    }
                    Word32PairBinopOpKind::ShiftLeft => {
                        self.visit_word32_pair_shl(node);
                    }
                    Word32PairBinopOpKind::ShiftRightLogical => {
                        self.visit_word32_pair_shr(node);
                    }
                    Word32PairBinopOpKind::ShiftRightArithmetic => {
                        self.visit_word32_pair_sar(node);
                    }
                }
            }
            Opcode::AtomicWord32Pair => {
                let atomic_op = (*op).cast::<AtomicWord32PairOp>();
                if !matches!(atomic_op.kind, AtomicWord32PairOpKind::Store) {
                    self.mark_pair_projections_as_word32(node);
                }
                match atomic_op.kind {
                    AtomicWord32PairOpKind::Add => {
                        self.visit_word32_atomic_pair_add(node);
                    }
                    AtomicWord32PairOpKind::And => {
                        self.visit_word32_atomic_pair_and(node);
                    }
                    AtomicWord32PairOpKind::CompareExchange => {
                        self.visit_word32_atomic_pair_compare_exchange(node);
                    }
                    AtomicWord32PairOpKind::Exchange => {
                        self.visit_word32_atomic_pair_exchange(node);
                    }
                    AtomicWord32PairOpKind::Load => {
                        self.visit_word32_atomic_pair_load(node);
                    }
                    AtomicWord32PairOpKind::Or => {
                        self.visit_word32_atomic_pair_or(node);
                    }
                    AtomicWord32PairOpKind::Sub => {
                        self.visit_word32_atomic_pair_sub(node);
                    }
                    AtomicWord32PairOpKind::Xor => {
                        self.visit_word32_atomic_pair_xor(node);
                    }
                    AtomicWord32PairOpKind::Store => {
                        self.visit_word32_atomic_pair_store(node);
                    }
                }
            }
            Opcode::BitcastWord32PairToFloat64 => {
                self.mark_as_float64(node);
                self.visit_bitcast_word32_pair_to_float64(node);
            }
            Opcode::AtomicRMW => {
                let atomic_op = (*op).cast::<AtomicRMWOp>();
                self.mark_as_representation(atomic_op.memory_rep.to_register_representation(), node);
                if representations::eq(atomic_op.in_out_rep.base, RegisterRepresentation::word32().base) {
                    match atomic_op.bin_op {
                        AtomicRMWOpBinOp::Add => {
                            self.visit_word32_atomic_add(node);
                        }
                        AtomicRMWOpBinOp::Sub => {
                            self.visit_word32_atomic_sub(node);
                        }
                        AtomicRMWOpBinOp::And => {
                            self.visit_word32_atomic_and(node);
                        }
                        AtomicRMWOpBinOp::Or => {
                            self.visit_word32_atomic_or(node);
                        }
                        AtomicRMWOpBinOp::Xor => {
                            self.visit_word32_atomic_xor(node);
                        }
                        AtomicRMWOpBinOp::Exchange => {
                            self.visit_word32_atomic_exchange(node);
                        }
                        AtomicRMWOpBinOp::CompareExchange => {
                            self.visit_word32_atomic_compare_exchange(node);
                        }
                    }
                } else if representations::eq(atomic_op.in_out_rep.base, RegisterRepresentation::word64().base) {
                    match atomic_op.bin_op {
                        AtomicRMWOpBinOp::Add => {
                            self.visit_word64_atomic_add(node);
                            return;
                        }
                        AtomicRMWOpBinOp::Sub => {
                            self.visit_word64_atomic_sub(node);
                            return;
                        }
                        AtomicRMWOpBinOp::And => {
                            self.visit_word64_atomic_and(node);
                            return;
                        }
                        AtomicRMWOpBinOp::Or => {
                            self.visit_word64_atomic_or(node);
                            return;
                        }
                        AtomicRMWOpBinOp::Xor => {
                            self.visit_word64_atomic_xor(node);
                            return;
                        }
                        AtomicRMWOpBinOp::Exchange => {
                            self.visit_word64_atomic_exchange(node);
                            return;
                        }
                        AtomicRMWOpBinOp::CompareExchange => {
                            self.visit_word64_atomic_compare_exchange(node);
                            return;
                        }
                    }
                } else {
                    let _cmp =
                        cmp_eq_impl_lhs_register_representation(atomic_op.in_out_rep, RegisterRepresentation::tagged());
                    rt::check!(_cmp, v8_fatal, c"atomic_op.in_out_rep == Rep::Tagged()");
                    if matches!(atomic_op.bin_op, AtomicRMWOpBinOp::Exchange) {
                        self.visit_tagged_atomic_exchange(node);
                        return;
                    }
                    let _cmp = matches!(atomic_op.bin_op, AtomicRMWOpBinOp::CompareExchange);
                    rt::check!(_cmp, v8_fatal, c"atomic_op.bin_op == AtomicRMWOp::BinOp::kCompareExchange");
                    self.visit_tagged_atomic_compare_exchange(node);
                    return;
                }
            }
            Opcode::MemoryBarrier => {
                self.visit_memory_barrier(node);
            }
            Opcode::Pause => {
                self.visit_pause(node);
            }
            Opcode::Comment => {
                self.visit_comment(node);
            }
            Opcode::Simd128Constant => {
                let constant = (*op).cast::<Simd128ConstantOp>();
                self.mark_as_simd128(node);
                if constant.is_zero() {
                    self.visit_s128_zero(node);
                    return;
                }
                self.visit_s128_const(node);
            }
            Opcode::Simd128Unary => {
                let unary = (*op).cast::<Simd128UnaryOp>();
                self.mark_as_simd128(node);
                match unary.kind {
                    Simd128UnaryOpKind::S128Not => {
                        self.visit_s128_not(node);
                    }
                    Simd128UnaryOpKind::F32x4DemoteF64x2Zero => {
                        self.visit_f32x4_demote_f64x2_zero(node);
                    }
                    Simd128UnaryOpKind::F64x2PromoteLowF32x4 => {
                        self.visit_f64x2_promote_low_f32x4(node);
                    }
                    Simd128UnaryOpKind::I8x16Abs => {
                        self.visit_i8x16_abs(node);
                    }
                    Simd128UnaryOpKind::I8x16Neg => {
                        self.visit_i8x16_neg(node);
                    }
                    Simd128UnaryOpKind::I8x16Popcnt => {
                        self.visit_i8x16_popcnt(node);
                    }
                    Simd128UnaryOpKind::I16x8ExtAddPairwiseI8x16S => {
                        self.visit_i16x8_ext_add_pairwise_i8x16_s(node);
                    }
                    Simd128UnaryOpKind::I16x8ExtAddPairwiseI8x16U => {
                        self.visit_i16x8_ext_add_pairwise_i8x16_u(node);
                    }
                    Simd128UnaryOpKind::I32x4ExtAddPairwiseI16x8S => {
                        self.visit_i32x4_ext_add_pairwise_i16x8_s(node);
                    }
                    Simd128UnaryOpKind::I32x4ExtAddPairwiseI16x8U => {
                        self.visit_i32x4_ext_add_pairwise_i16x8_u(node);
                    }
                    Simd128UnaryOpKind::I16x8Abs => {
                        self.visit_i16x8_abs(node);
                    }
                    Simd128UnaryOpKind::I16x8Neg => {
                        self.visit_i16x8_neg(node);
                    }
                    Simd128UnaryOpKind::I32x4Abs => {
                        self.visit_i32x4_abs(node);
                    }
                    Simd128UnaryOpKind::I32x4Neg => {
                        self.visit_i32x4_neg(node);
                    }
                    Simd128UnaryOpKind::I64x2Abs => {
                        self.visit_i64x2_abs(node);
                    }
                    Simd128UnaryOpKind::I64x2Neg => {
                        self.visit_i64x2_neg(node);
                    }
                    Simd128UnaryOpKind::F32x4Abs => {
                        self.visit_f32x4_abs(node);
                    }
                    Simd128UnaryOpKind::F32x4Neg => {
                        self.visit_f32x4_neg(node);
                    }
                    Simd128UnaryOpKind::F32x4Sqrt => {
                        self.visit_f32x4_sqrt(node);
                    }
                    Simd128UnaryOpKind::F64x2Abs => {
                        self.visit_f64x2_abs(node);
                    }
                    Simd128UnaryOpKind::F64x2Neg => {
                        self.visit_f64x2_neg(node);
                    }
                    Simd128UnaryOpKind::F64x2Sqrt => {
                        self.visit_f64x2_sqrt(node);
                    }
                    Simd128UnaryOpKind::I32x4SConvertF32x4 => {
                        self.visit_i32x4_s_convert_f32x4(node);
                    }
                    Simd128UnaryOpKind::I32x4UConvertF32x4 => {
                        self.visit_i32x4_u_convert_f32x4(node);
                    }
                    Simd128UnaryOpKind::F32x4SConvertI32x4 => {
                        self.visit_f32x4_s_convert_i32x4(node);
                    }
                    Simd128UnaryOpKind::F32x4UConvertI32x4 => {
                        self.visit_f32x4_u_convert_i32x4(node);
                    }
                    Simd128UnaryOpKind::I32x4TruncSatF64x2SZero => {
                        self.visit_i32x4_trunc_sat_f64x2_s_zero(node);
                    }
                    Simd128UnaryOpKind::I32x4TruncSatF64x2UZero => {
                        self.visit_i32x4_trunc_sat_f64x2_u_zero(node);
                    }
                    Simd128UnaryOpKind::F64x2ConvertLowI32x4S => {
                        self.visit_f64x2_convert_low_i32x4_s(node);
                    }
                    Simd128UnaryOpKind::F64x2ConvertLowI32x4U => {
                        self.visit_f64x2_convert_low_i32x4_u(node);
                    }
                    Simd128UnaryOpKind::I32x4RelaxedTruncF32x4S => {
                        self.visit_i32x4_relaxed_trunc_f32x4_s(node);
                    }
                    Simd128UnaryOpKind::I32x4RelaxedTruncF32x4U => {
                        self.visit_i32x4_relaxed_trunc_f32x4_u(node);
                    }
                    Simd128UnaryOpKind::I32x4RelaxedTruncF64x2SZero => {
                        self.visit_i32x4_relaxed_trunc_f64x2_s_zero(node);
                    }
                    Simd128UnaryOpKind::I32x4RelaxedTruncF64x2UZero => {
                        self.visit_i32x4_relaxed_trunc_f64x2_u_zero(node);
                    }
                    Simd128UnaryOpKind::I16x8SConvertI8x16Low => {
                        self.visit_i16x8_s_convert_i8x16_low(node);
                    }
                    Simd128UnaryOpKind::I16x8SConvertI8x16High => {
                        self.visit_i16x8_s_convert_i8x16_high(node);
                    }
                    Simd128UnaryOpKind::I16x8UConvertI8x16Low => {
                        self.visit_i16x8_u_convert_i8x16_low(node);
                    }
                    Simd128UnaryOpKind::I16x8UConvertI8x16High => {
                        self.visit_i16x8_u_convert_i8x16_high(node);
                    }
                    Simd128UnaryOpKind::I32x4SConvertI16x8Low => {
                        self.visit_i32x4_s_convert_i16x8_low(node);
                    }
                    Simd128UnaryOpKind::I32x4SConvertI16x8High => {
                        self.visit_i32x4_s_convert_i16x8_high(node);
                    }
                    Simd128UnaryOpKind::I32x4UConvertI16x8Low => {
                        self.visit_i32x4_u_convert_i16x8_low(node);
                    }
                    Simd128UnaryOpKind::I32x4UConvertI16x8High => {
                        self.visit_i32x4_u_convert_i16x8_high(node);
                    }
                    Simd128UnaryOpKind::I64x2SConvertI32x4Low => {
                        self.visit_i64x2_s_convert_i32x4_low(node);
                    }
                    Simd128UnaryOpKind::I64x2SConvertI32x4High => {
                        self.visit_i64x2_s_convert_i32x4_high(node);
                    }
                    Simd128UnaryOpKind::I64x2UConvertI32x4Low => {
                        self.visit_i64x2_u_convert_i32x4_low(node);
                    }
                    Simd128UnaryOpKind::I64x2UConvertI32x4High => {
                        self.visit_i64x2_u_convert_i32x4_high(node);
                    }
                    Simd128UnaryOpKind::F16x8Abs => {
                        self.visit_f16x8_abs(node);
                    }
                    Simd128UnaryOpKind::F16x8Neg => {
                        self.visit_f16x8_neg(node);
                    }
                    Simd128UnaryOpKind::F16x8Sqrt => {
                        self.visit_f16x8_sqrt(node);
                    }
                    Simd128UnaryOpKind::F16x8Ceil => {
                        self.visit_f16x8_ceil(node);
                    }
                    Simd128UnaryOpKind::F16x8Floor => {
                        self.visit_f16x8_floor(node);
                    }
                    Simd128UnaryOpKind::F16x8Trunc => {
                        self.visit_f16x8_trunc(node);
                    }
                    Simd128UnaryOpKind::F16x8NearestInt => {
                        self.visit_f16x8_nearest_int(node);
                    }
                    Simd128UnaryOpKind::I16x8SConvertF16x8 => {
                        self.visit_i16x8_s_convert_f16x8(node);
                    }
                    Simd128UnaryOpKind::I16x8UConvertF16x8 => {
                        self.visit_i16x8_u_convert_f16x8(node);
                    }
                    Simd128UnaryOpKind::F16x8SConvertI16x8 => {
                        self.visit_f16x8_s_convert_i16x8(node);
                    }
                    Simd128UnaryOpKind::F16x8UConvertI16x8 => {
                        self.visit_f16x8_u_convert_i16x8(node);
                    }
                    Simd128UnaryOpKind::F16x8DemoteF32x4Zero => {
                        self.visit_f16x8_demote_f32x4_zero(node);
                    }
                    Simd128UnaryOpKind::F16x8DemoteF64x2Zero => {
                        self.visit_f16x8_demote_f64x2_zero(node);
                    }
                    Simd128UnaryOpKind::F32x4PromoteLowF16x8 => {
                        self.visit_f32x4_promote_low_f16x8(node);
                    }
                    Simd128UnaryOpKind::F32x4Ceil => {
                        self.visit_f32x4_ceil(node);
                    }
                    Simd128UnaryOpKind::F32x4Floor => {
                        self.visit_f32x4_floor(node);
                    }
                    Simd128UnaryOpKind::F32x4Trunc => {
                        self.visit_f32x4_trunc(node);
                    }
                    Simd128UnaryOpKind::F32x4NearestInt => {
                        self.visit_f32x4_nearest_int(node);
                    }
                    Simd128UnaryOpKind::F64x2Ceil => {
                        self.visit_f64x2_ceil(node);
                    }
                    Simd128UnaryOpKind::F64x2Floor => {
                        self.visit_f64x2_floor(node);
                    }
                    Simd128UnaryOpKind::F64x2Trunc => {
                        self.visit_f64x2_trunc(node);
                    }
                    Simd128UnaryOpKind::F64x2NearestInt => {
                        self.visit_f64x2_nearest_int(node);
                    }
                    Simd128UnaryOpKind::Simd128ReverseBytes => {
                        self.visit_simd128_reverse_bytes(node);
                    }
                }
            }
            Opcode::Simd128Reduce => {
                let reduce = (*op).cast::<Simd128ReduceOp>();
                self.mark_as_simd128(node);
                match reduce.kind {
                    Simd128ReduceOpKind::I8x16AddReduce => {
                        self.visit_i8x16_add_reduce(node);
                    }
                    Simd128ReduceOpKind::I16x8AddReduce => {
                        self.visit_i16x8_add_reduce(node);
                    }
                    Simd128ReduceOpKind::I32x4AddReduce => {
                        self.visit_i32x4_add_reduce(node);
                    }
                    Simd128ReduceOpKind::I64x2AddReduce => {
                        self.visit_i64x2_add_reduce(node);
                    }
                    Simd128ReduceOpKind::F32x4AddReduce => {
                        self.visit_f32x4_add_reduce(node);
                    }
                    Simd128ReduceOpKind::F64x2AddReduce => {
                        self.visit_f64x2_add_reduce(node);
                    }
                }
            }
            Opcode::Simd128Binop => {
                let binop = (*op).cast::<Simd128BinopOp>();
                self.mark_as_simd128(node);
                match binop.kind {
                    Simd128BinopOpKind::I8x16Eq => {
                        self.visit_i8x16_eq(node);
                    }
                    Simd128BinopOpKind::I8x16Ne => {
                        self.visit_i8x16_ne(node);
                    }
                    Simd128BinopOpKind::I8x16GtS => {
                        self.visit_i8x16_gt_s(node);
                    }
                    Simd128BinopOpKind::I8x16GtU => {
                        self.visit_i8x16_gt_u(node);
                    }
                    Simd128BinopOpKind::I8x16GeS => {
                        self.visit_i8x16_ge_s(node);
                    }
                    Simd128BinopOpKind::I8x16GeU => {
                        self.visit_i8x16_ge_u(node);
                    }
                    Simd128BinopOpKind::I16x8Eq => {
                        self.visit_i16x8_eq(node);
                    }
                    Simd128BinopOpKind::I16x8Ne => {
                        self.visit_i16x8_ne(node);
                    }
                    Simd128BinopOpKind::I16x8GtS => {
                        self.visit_i16x8_gt_s(node);
                    }
                    Simd128BinopOpKind::I16x8GtU => {
                        self.visit_i16x8_gt_u(node);
                    }
                    Simd128BinopOpKind::I16x8GeS => {
                        self.visit_i16x8_ge_s(node);
                    }
                    Simd128BinopOpKind::I16x8GeU => {
                        self.visit_i16x8_ge_u(node);
                    }
                    Simd128BinopOpKind::I32x4Eq => {
                        self.visit_i32x4_eq(node);
                    }
                    Simd128BinopOpKind::I32x4Ne => {
                        self.visit_i32x4_ne(node);
                    }
                    Simd128BinopOpKind::I32x4GtS => {
                        self.visit_i32x4_gt_s(node);
                    }
                    Simd128BinopOpKind::I32x4GtU => {
                        self.visit_i32x4_gt_u(node);
                    }
                    Simd128BinopOpKind::I32x4GeS => {
                        self.visit_i32x4_ge_s(node);
                    }
                    Simd128BinopOpKind::I32x4GeU => {
                        self.visit_i32x4_ge_u(node);
                    }
                    Simd128BinopOpKind::F32x4Eq => {
                        self.visit_f32x4_eq(node);
                    }
                    Simd128BinopOpKind::F32x4Ne => {
                        self.visit_f32x4_ne(node);
                    }
                    Simd128BinopOpKind::F32x4Lt => {
                        self.visit_f32x4_lt(node);
                    }
                    Simd128BinopOpKind::F32x4Le => {
                        self.visit_f32x4_le(node);
                    }
                    Simd128BinopOpKind::F64x2Eq => {
                        self.visit_f64x2_eq(node);
                    }
                    Simd128BinopOpKind::F64x2Ne => {
                        self.visit_f64x2_ne(node);
                    }
                    Simd128BinopOpKind::F64x2Lt => {
                        self.visit_f64x2_lt(node);
                    }
                    Simd128BinopOpKind::F64x2Le => {
                        self.visit_f64x2_le(node);
                    }
                    Simd128BinopOpKind::S128And => {
                        self.visit_s128_and(node);
                    }
                    Simd128BinopOpKind::S128AndNot => {
                        self.visit_s128_and_not(node);
                    }
                    Simd128BinopOpKind::S128Or => {
                        self.visit_s128_or(node);
                    }
                    Simd128BinopOpKind::S128Xor => {
                        self.visit_s128_xor(node);
                    }
                    Simd128BinopOpKind::I8x16SConvertI16x8 => {
                        self.visit_i8x16_s_convert_i16x8(node);
                    }
                    Simd128BinopOpKind::I8x16UConvertI16x8 => {
                        self.visit_i8x16_u_convert_i16x8(node);
                    }
                    Simd128BinopOpKind::I8x16Add => {
                        self.visit_i8x16_add(node);
                    }
                    Simd128BinopOpKind::I8x16AddSatS => {
                        self.visit_i8x16_add_sat_s(node);
                    }
                    Simd128BinopOpKind::I8x16AddSatU => {
                        self.visit_i8x16_add_sat_u(node);
                    }
                    Simd128BinopOpKind::I8x16Sub => {
                        self.visit_i8x16_sub(node);
                    }
                    Simd128BinopOpKind::I8x16SubSatS => {
                        self.visit_i8x16_sub_sat_s(node);
                    }
                    Simd128BinopOpKind::I8x16SubSatU => {
                        self.visit_i8x16_sub_sat_u(node);
                    }
                    Simd128BinopOpKind::I8x16MinS => {
                        self.visit_i8x16_min_s(node);
                    }
                    Simd128BinopOpKind::I8x16MinU => {
                        self.visit_i8x16_min_u(node);
                    }
                    Simd128BinopOpKind::I8x16MaxS => {
                        self.visit_i8x16_max_s(node);
                    }
                    Simd128BinopOpKind::I8x16MaxU => {
                        self.visit_i8x16_max_u(node);
                    }
                    Simd128BinopOpKind::I8x16RoundingAverageU => {
                        self.visit_i8x16_rounding_average_u(node);
                    }
                    Simd128BinopOpKind::I16x8Q15MulRSatS => {
                        self.visit_i16x8_q15_mul_r_sat_s(node);
                    }
                    Simd128BinopOpKind::I16x8SConvertI32x4 => {
                        self.visit_i16x8_s_convert_i32x4(node);
                    }
                    Simd128BinopOpKind::I16x8UConvertI32x4 => {
                        self.visit_i16x8_u_convert_i32x4(node);
                    }
                    Simd128BinopOpKind::I16x8Add => {
                        self.visit_i16x8_add(node);
                    }
                    Simd128BinopOpKind::I16x8AddSatS => {
                        self.visit_i16x8_add_sat_s(node);
                    }
                    Simd128BinopOpKind::I16x8AddSatU => {
                        self.visit_i16x8_add_sat_u(node);
                    }
                    Simd128BinopOpKind::I16x8Sub => {
                        self.visit_i16x8_sub(node);
                    }
                    Simd128BinopOpKind::I16x8SubSatS => {
                        self.visit_i16x8_sub_sat_s(node);
                    }
                    Simd128BinopOpKind::I16x8SubSatU => {
                        self.visit_i16x8_sub_sat_u(node);
                    }
                    Simd128BinopOpKind::I16x8Mul => {
                        self.visit_i16x8_mul(node);
                    }
                    Simd128BinopOpKind::I16x8MinS => {
                        self.visit_i16x8_min_s(node);
                    }
                    Simd128BinopOpKind::I16x8MinU => {
                        self.visit_i16x8_min_u(node);
                    }
                    Simd128BinopOpKind::I16x8MaxS => {
                        self.visit_i16x8_max_s(node);
                    }
                    Simd128BinopOpKind::I16x8MaxU => {
                        self.visit_i16x8_max_u(node);
                    }
                    Simd128BinopOpKind::I16x8RoundingAverageU => {
                        self.visit_i16x8_rounding_average_u(node);
                    }
                    Simd128BinopOpKind::I32x4Add => {
                        self.visit_i32x4_add(node);
                    }
                    Simd128BinopOpKind::I32x4Sub => {
                        self.visit_i32x4_sub(node);
                    }
                    Simd128BinopOpKind::I32x4Mul => {
                        self.visit_i32x4_mul(node);
                    }
                    Simd128BinopOpKind::I32x4MinS => {
                        self.visit_i32x4_min_s(node);
                    }
                    Simd128BinopOpKind::I32x4MinU => {
                        self.visit_i32x4_min_u(node);
                    }
                    Simd128BinopOpKind::I32x4MaxS => {
                        self.visit_i32x4_max_s(node);
                    }
                    Simd128BinopOpKind::I32x4MaxU => {
                        self.visit_i32x4_max_u(node);
                    }
                    Simd128BinopOpKind::I32x4DotI16x8S => {
                        self.visit_i32x4_dot_i16x8_s(node);
                    }
                    Simd128BinopOpKind::I64x2Add => {
                        self.visit_i64x2_add(node);
                    }
                    Simd128BinopOpKind::I64x2Sub => {
                        self.visit_i64x2_sub(node);
                    }
                    Simd128BinopOpKind::I64x2Mul => {
                        self.visit_i64x2_mul(node);
                    }
                    Simd128BinopOpKind::I64x2Eq => {
                        self.visit_i64x2_eq(node);
                    }
                    Simd128BinopOpKind::I64x2Ne => {
                        self.visit_i64x2_ne(node);
                    }
                    Simd128BinopOpKind::I64x2GtS => {
                        self.visit_i64x2_gt_s(node);
                    }
                    Simd128BinopOpKind::I64x2GeS => {
                        self.visit_i64x2_ge_s(node);
                    }
                    Simd128BinopOpKind::F32x4Add => {
                        self.visit_f32x4_add(node);
                    }
                    Simd128BinopOpKind::F32x4Sub => {
                        self.visit_f32x4_sub(node);
                    }
                    Simd128BinopOpKind::F32x4Mul => {
                        self.visit_f32x4_mul(node);
                    }
                    Simd128BinopOpKind::F32x4Div => {
                        self.visit_f32x4_div(node);
                    }
                    Simd128BinopOpKind::F32x4Min => {
                        self.visit_f32x4_min(node);
                    }
                    Simd128BinopOpKind::F32x4Max => {
                        self.visit_f32x4_max(node);
                    }
                    Simd128BinopOpKind::F32x4Pmin => {
                        self.visit_f32x4_pmin(node);
                    }
                    Simd128BinopOpKind::F32x4Pmax => {
                        self.visit_f32x4_pmax(node);
                    }
                    Simd128BinopOpKind::F64x2Add => {
                        self.visit_f64x2_add(node);
                    }
                    Simd128BinopOpKind::F64x2Sub => {
                        self.visit_f64x2_sub(node);
                    }
                    Simd128BinopOpKind::F64x2Mul => {
                        self.visit_f64x2_mul(node);
                    }
                    Simd128BinopOpKind::F64x2Div => {
                        self.visit_f64x2_div(node);
                    }
                    Simd128BinopOpKind::F64x2Min => {
                        self.visit_f64x2_min(node);
                    }
                    Simd128BinopOpKind::F64x2Max => {
                        self.visit_f64x2_max(node);
                    }
                    Simd128BinopOpKind::F64x2Pmin => {
                        self.visit_f64x2_pmin(node);
                    }
                    Simd128BinopOpKind::F64x2Pmax => {
                        self.visit_f64x2_pmax(node);
                    }
                    Simd128BinopOpKind::F32x4RelaxedMin => {
                        self.visit_f32x4_relaxed_min(node);
                    }
                    Simd128BinopOpKind::F32x4RelaxedMax => {
                        self.visit_f32x4_relaxed_max(node);
                    }
                    Simd128BinopOpKind::F64x2RelaxedMin => {
                        self.visit_f64x2_relaxed_min(node);
                    }
                    Simd128BinopOpKind::F64x2RelaxedMax => {
                        self.visit_f64x2_relaxed_max(node);
                    }
                    Simd128BinopOpKind::I16x8RelaxedQ15MulRS => {
                        self.visit_i16x8_relaxed_q15_mul_rs(node);
                    }
                    Simd128BinopOpKind::I16x8DotI8x16I7x16S => {
                        self.visit_i16x8_dot_i8x16_i7x16_s(node);
                    }
                    Simd128BinopOpKind::I16x8ExtMulLowI8x16S => {
                        self.visit_i16x8_ext_mul_low_i8x16_s(node);
                    }
                    Simd128BinopOpKind::I16x8ExtMulHighI8x16S => {
                        self.visit_i16x8_ext_mul_high_i8x16_s(node);
                    }
                    Simd128BinopOpKind::I16x8ExtMulLowI8x16U => {
                        self.visit_i16x8_ext_mul_low_i8x16_u(node);
                    }
                    Simd128BinopOpKind::I16x8ExtMulHighI8x16U => {
                        self.visit_i16x8_ext_mul_high_i8x16_u(node);
                    }
                    Simd128BinopOpKind::I32x4ExtMulLowI16x8S => {
                        self.visit_i32x4_ext_mul_low_i16x8_s(node);
                    }
                    Simd128BinopOpKind::I32x4ExtMulHighI16x8S => {
                        self.visit_i32x4_ext_mul_high_i16x8_s(node);
                    }
                    Simd128BinopOpKind::I32x4ExtMulLowI16x8U => {
                        self.visit_i32x4_ext_mul_low_i16x8_u(node);
                    }
                    Simd128BinopOpKind::I32x4ExtMulHighI16x8U => {
                        self.visit_i32x4_ext_mul_high_i16x8_u(node);
                    }
                    Simd128BinopOpKind::I64x2ExtMulLowI32x4S => {
                        self.visit_i64x2_ext_mul_low_i32x4_s(node);
                    }
                    Simd128BinopOpKind::I64x2ExtMulHighI32x4S => {
                        self.visit_i64x2_ext_mul_high_i32x4_s(node);
                    }
                    Simd128BinopOpKind::I64x2ExtMulLowI32x4U => {
                        self.visit_i64x2_ext_mul_low_i32x4_u(node);
                    }
                    Simd128BinopOpKind::I64x2ExtMulHighI32x4U => {
                        self.visit_i64x2_ext_mul_high_i32x4_u(node);
                    }
                    Simd128BinopOpKind::I8x16Swizzle => {
                        self.visit_i8x16_swizzle(node);
                    }
                    Simd128BinopOpKind::I8x16RelaxedSwizzle => {
                        self.visit_i8x16_relaxed_swizzle(node);
                    }
                    Simd128BinopOpKind::F16x8Add => {
                        self.visit_f16x8_add(node);
                    }
                    Simd128BinopOpKind::F16x8Sub => {
                        self.visit_f16x8_sub(node);
                    }
                    Simd128BinopOpKind::F16x8Mul => {
                        self.visit_f16x8_mul(node);
                    }
                    Simd128BinopOpKind::F16x8Div => {
                        self.visit_f16x8_div(node);
                    }
                    Simd128BinopOpKind::F16x8Min => {
                        self.visit_f16x8_min(node);
                    }
                    Simd128BinopOpKind::F16x8Max => {
                        self.visit_f16x8_max(node);
                    }
                    Simd128BinopOpKind::F16x8Pmin => {
                        self.visit_f16x8_pmin(node);
                    }
                    Simd128BinopOpKind::F16x8Pmax => {
                        self.visit_f16x8_pmax(node);
                    }
                    Simd128BinopOpKind::F16x8Eq => {
                        self.visit_f16x8_eq(node);
                    }
                    Simd128BinopOpKind::F16x8Ne => {
                        self.visit_f16x8_ne(node);
                    }
                    Simd128BinopOpKind::F16x8Lt => {
                        self.visit_f16x8_lt(node);
                    }
                    Simd128BinopOpKind::F16x8Le => {
                        self.visit_f16x8_le(node);
                    }
                    Simd128BinopOpKind::I32x4AddPairwise => {
                        self.visit_i32x4_add_pairwise(node);
                    }
                    Simd128BinopOpKind::I32x4DotI8x16S => {
                        self.visit_i32x4_dot_i8x16_s(node);
                    }
                }
            }
            Opcode::Simd128Shift => {
                let shift = (*op).cast::<Simd128ShiftOp>();
                self.mark_as_simd128(node);
                match shift.kind {
                    Simd128ShiftOpKind::I8x16Shl => {
                        self.visit_i8x16_shl(node);
                    }
                    Simd128ShiftOpKind::I8x16ShrS => {
                        self.visit_i8x16_shr_s(node);
                    }
                    Simd128ShiftOpKind::I8x16ShrU => {
                        self.visit_i8x16_shr_u(node);
                    }
                    Simd128ShiftOpKind::I16x8Shl => {
                        self.visit_i16x8_shl(node);
                    }
                    Simd128ShiftOpKind::I16x8ShrS => {
                        self.visit_i16x8_shr_s(node);
                    }
                    Simd128ShiftOpKind::I16x8ShrU => {
                        self.visit_i16x8_shr_u(node);
                    }
                    Simd128ShiftOpKind::I32x4Shl => {
                        self.visit_i32x4_shl(node);
                    }
                    Simd128ShiftOpKind::I32x4ShrS => {
                        self.visit_i32x4_shr_s(node);
                    }
                    Simd128ShiftOpKind::I32x4ShrU => {
                        self.visit_i32x4_shr_u(node);
                    }
                    Simd128ShiftOpKind::I64x2Shl => {
                        self.visit_i64x2_shl(node);
                    }
                    Simd128ShiftOpKind::I64x2ShrS => {
                        self.visit_i64x2_shr_s(node);
                    }
                    Simd128ShiftOpKind::I64x2ShrU => {
                        self.visit_i64x2_shr_u(node);
                    }
                }
            }
            Opcode::Simd128Test => {
                let test = (*op).cast::<Simd128TestOp>();
                self.mark_as_word32(node);
                match test.kind {
                    Simd128TestOpKind::V128AnyTrue => {
                        self.visit_v128_any_true(node);
                    }
                    Simd128TestOpKind::I8x16AllTrue => {
                        self.visit_i8x16_all_true(node);
                    }
                    Simd128TestOpKind::I8x16BitMask => {
                        self.visit_i8x16_bit_mask(node);
                    }
                    Simd128TestOpKind::I16x8AllTrue => {
                        self.visit_i16x8_all_true(node);
                    }
                    Simd128TestOpKind::I16x8BitMask => {
                        self.visit_i16x8_bit_mask(node);
                    }
                    Simd128TestOpKind::I32x4AllTrue => {
                        self.visit_i32x4_all_true(node);
                    }
                    Simd128TestOpKind::I32x4BitMask => {
                        self.visit_i32x4_bit_mask(node);
                    }
                    Simd128TestOpKind::I64x2AllTrue => {
                        self.visit_i64x2_all_true(node);
                    }
                    Simd128TestOpKind::I64x2BitMask => {
                        self.visit_i64x2_bit_mask(node);
                    }
                }
            }
            Opcode::Simd128Splat => {
                let splat = (*op).cast::<Simd128SplatOp>();
                self.mark_as_simd128(node);
                match splat.kind {
                    Simd128SplatOpKind::I8x16 => {
                        self.visit_i8x16_splat(node);
                    }
                    Simd128SplatOpKind::I16x8 => {
                        self.visit_i16x8_splat(node);
                    }
                    Simd128SplatOpKind::I32x4 => {
                        self.visit_i32x4_splat(node);
                    }
                    Simd128SplatOpKind::I64x2 => {
                        self.visit_i64x2_splat(node);
                    }
                    Simd128SplatOpKind::F32x4 => {
                        self.visit_f32x4_splat(node);
                    }
                    Simd128SplatOpKind::F64x2 => {
                        self.visit_f64x2_splat(node);
                    }
                    Simd128SplatOpKind::F16x8 => {
                        self.visit_f16x8_splat(node);
                    }
                }
            }
            Opcode::Simd128Shuffle => {
                self.mark_as_simd128(node);
                let shuffle = (*op).cast::<Simd128ShuffleOp>();
                match shuffle.kind {
                    Simd128ShuffleOpKind::I8x1 => {
                        self.visit_i8x1_shuffle(node);
                    }
                    Simd128ShuffleOpKind::I8x2 => {
                        self.visit_i8x2_shuffle(node);
                    }
                    Simd128ShuffleOpKind::I8x4 => {
                        self.visit_i8x4_shuffle(node);
                    }
                    Simd128ShuffleOpKind::I8x8 => {
                        self.visit_i8x8_shuffle(node);
                    }
                    Simd128ShuffleOpKind::I8x16 => {
                        self.visit_i8x16_shuffle(node);
                    }
                }
            }
            Opcode::Simd128ReplaceLane => {
                let replace = (*op).cast::<Simd128ReplaceLaneOp>();
                self.mark_as_simd128(node);
                match replace.kind {
                    Simd128ReplaceLaneOpKind::I8x16 => {
                        self.visit_i8x16_replace_lane(node);
                    }
                    Simd128ReplaceLaneOpKind::I16x8 => {
                        self.visit_i16x8_replace_lane(node);
                    }
                    Simd128ReplaceLaneOpKind::I32x4 => {
                        self.visit_i32x4_replace_lane(node);
                    }
                    Simd128ReplaceLaneOpKind::I64x2 => {
                        self.visit_i64x2_replace_lane(node);
                    }
                    Simd128ReplaceLaneOpKind::F16x8 => {
                        self.visit_f16x8_replace_lane(node);
                    }
                    Simd128ReplaceLaneOpKind::F32x4 => {
                        self.visit_f32x4_replace_lane(node);
                    }
                    Simd128ReplaceLaneOpKind::F64x2 => {
                        self.visit_f64x2_replace_lane(node);
                    }
                }
            }
            Opcode::Simd128MoveLane => {
                let move_ = (*op).cast::<Simd128MoveLaneOp>();
                self.mark_as_simd128(node);
                match move_.kind {
                    Simd128ReplaceLaneOpKind::I8x16 => {
                        self.visit_i8x16_move_lane(node);
                    }
                    Simd128ReplaceLaneOpKind::I16x8 => {
                        self.visit_i16x8_move_lane(node);
                    }
                    Simd128ReplaceLaneOpKind::I32x4 => {
                        self.visit_i32x4_move_lane(node);
                    }
                    Simd128ReplaceLaneOpKind::I64x2 => {
                        self.visit_i64x2_move_lane(node);
                    }
                    Simd128ReplaceLaneOpKind::F16x8 => {
                        unimplemented!();
                    }
                    Simd128ReplaceLaneOpKind::F32x4 => {
                        self.visit_f32x4_move_lane(node);
                    }
                    Simd128ReplaceLaneOpKind::F64x2 => {
                        self.visit_f64x2_move_lane(node);
                    }
                }
            }
            Opcode::Simd128ExtractLane => {
                let extract = (*op).cast::<Simd128ExtractLaneOp>();
                match extract.kind {
                    Simd128ExtractLaneOpKind::I8x16S => {
                        self.mark_as_word32(node);
                        self.visit_i8x16_extract_lane_s(node);
                    }
                    Simd128ExtractLaneOpKind::I8x16U => {
                        self.mark_as_word32(node);
                        self.visit_i8x16_extract_lane_u(node);
                    }
                    Simd128ExtractLaneOpKind::I16x8S => {
                        self.mark_as_word32(node);
                        self.visit_i16x8_extract_lane_s(node);
                    }
                    Simd128ExtractLaneOpKind::I16x8U => {
                        self.mark_as_word32(node);
                        self.visit_i16x8_extract_lane_u(node);
                    }
                    Simd128ExtractLaneOpKind::I32x4 => {
                        self.mark_as_word32(node);
                        self.visit_i32x4_extract_lane(node);
                    }
                    Simd128ExtractLaneOpKind::I64x2 => {
                        self.mark_as_word64(node);
                        self.visit_i64x2_extract_lane(node);
                    }
                    Simd128ExtractLaneOpKind::F16x8 => {
                        self.mark_as_float32(node);
                        self.visit_f16x8_extract_lane(node);
                    }
                    Simd128ExtractLaneOpKind::F32x4 => {
                        self.mark_as_float32(node);
                        self.visit_f32x4_extract_lane(node);
                    }
                    Simd128ExtractLaneOpKind::F64x2 => {
                        self.mark_as_float64(node);
                        self.visit_f64x2_extract_lane(node);
                    }
                }
            }
            Opcode::Simd128LoadTransform => {
                self.mark_as_simd128(node);
                self.visit_load_transform(node);
            }
            Opcode::Simd128LaneMemory => {
                let memory = (*op).cast::<Simd128LaneMemoryOp>();
                self.mark_as_simd128(node);
                rt::dcheck!(memory.offset == 0);
                if matches!(memory.mode, Simd128LaneMemoryOpMode::Load) {
                    self.visit_load_lane(node);
                } else {
                    rt::dcheck!(matches!(memory.mode, Simd128LaneMemoryOpMode::Store));
                    self.visit_store_lane(node);
                }
            }
            Opcode::Simd128Ternary => {
                let ternary = (*op).cast::<Simd128TernaryOp>();
                self.mark_as_simd128(node);
                match ternary.kind {
                    Simd128TernaryOpKind::S128Select => {
                        self.visit_s128_select(node);
                    }
                    Simd128TernaryOpKind::I8x16RelaxedLaneSelect => {
                        self.visit_i8x16_relaxed_lane_select(node);
                    }
                    Simd128TernaryOpKind::I16x8RelaxedLaneSelect => {
                        self.visit_i16x8_relaxed_lane_select(node);
                    }
                    Simd128TernaryOpKind::I32x4RelaxedLaneSelect => {
                        self.visit_i32x4_relaxed_lane_select(node);
                    }
                    Simd128TernaryOpKind::I64x2RelaxedLaneSelect => {
                        self.visit_i64x2_relaxed_lane_select(node);
                    }
                    Simd128TernaryOpKind::F32x4Qfma => {
                        self.visit_f32x4_qfma(node);
                    }
                    Simd128TernaryOpKind::F32x4Qfms => {
                        self.visit_f32x4_qfms(node);
                    }
                    Simd128TernaryOpKind::F64x2Qfma => {
                        self.visit_f64x2_qfma(node);
                    }
                    Simd128TernaryOpKind::F64x2Qfms => {
                        self.visit_f64x2_qfms(node);
                    }
                    Simd128TernaryOpKind::I32x4DotI8x16I7x16AddS => {
                        self.visit_i32x4_dot_i8x16_i7x16_add_s(node);
                    }
                    Simd128TernaryOpKind::F16x8Qfma => {
                        self.visit_f16x8_qfma(node);
                    }
                    Simd128TernaryOpKind::F16x8Qfms => {
                        self.visit_f16x8_qfms(node);
                    }
                }
            }
            Opcode::Simd128LoadPairDeinterleave => {
                let projection0 = self.find_projection(node, 0);
                rt::dcheck!(projection0.base.valid());
                self.mark_as_simd128(projection0.value());
                let projection1 = self.find_projection(node, 1);
                rt::dcheck!(projection1.base.valid());
                self.mark_as_simd128(projection1.value());
                self.visit_simd128_load_pair_deinterleave(node);
            }
            // SIMD256
            Opcode::Simd256Constant => {
                let constant = (*op).cast::<Simd256ConstantOp>();
                self.mark_as_simd256(node);
                if constant.is_zero() {
                    self.visit_s256_zero(node);
                    return;
                }
                self.visit_s256_const(node);
            }
            Opcode::Simd256Extract128Lane => {
                self.mark_as_simd128(node);
                self.visit_extract_f128(node);
            }
            Opcode::Simd256LoadTransform => {
                self.mark_as_simd256(node);
                self.visit_simd256_load_transform(node);
            }
            Opcode::Simd256Unary => {
                let unary = (*op).cast::<Simd256UnaryOp>();
                self.mark_as_simd256(node);
                match unary.kind {
                    Simd256UnaryOpKind::S256Not => {
                        self.visit_s256_not(node);
                    }
                    Simd256UnaryOpKind::I8x32Abs => {
                        self.visit_i8x32_abs(node);
                    }
                    Simd256UnaryOpKind::I8x32Neg => {
                        self.visit_i8x32_neg(node);
                    }
                    Simd256UnaryOpKind::I16x16ExtAddPairwiseI8x32S => {
                        self.visit_i16x16_ext_add_pairwise_i8x32_s(node);
                    }
                    Simd256UnaryOpKind::I16x16ExtAddPairwiseI8x32U => {
                        self.visit_i16x16_ext_add_pairwise_i8x32_u(node);
                    }
                    Simd256UnaryOpKind::I32x8ExtAddPairwiseI16x16S => {
                        self.visit_i32x8_ext_add_pairwise_i16x16_s(node);
                    }
                    Simd256UnaryOpKind::I32x8ExtAddPairwiseI16x16U => {
                        self.visit_i32x8_ext_add_pairwise_i16x16_u(node);
                    }
                    Simd256UnaryOpKind::I16x16Abs => {
                        self.visit_i16x16_abs(node);
                    }
                    Simd256UnaryOpKind::I16x16Neg => {
                        self.visit_i16x16_neg(node);
                    }
                    Simd256UnaryOpKind::I32x8Abs => {
                        self.visit_i32x8_abs(node);
                    }
                    Simd256UnaryOpKind::I32x8Neg => {
                        self.visit_i32x8_neg(node);
                    }
                    Simd256UnaryOpKind::F32x8Abs => {
                        self.visit_f32x8_abs(node);
                    }
                    Simd256UnaryOpKind::F32x8Neg => {
                        self.visit_f32x8_neg(node);
                    }
                    Simd256UnaryOpKind::F32x8Sqrt => {
                        self.visit_f32x8_sqrt(node);
                    }
                    Simd256UnaryOpKind::F64x4Abs => {
                        self.visit_f64x4_abs(node);
                    }
                    Simd256UnaryOpKind::F64x4Neg => {
                        self.visit_f64x4_neg(node);
                    }
                    Simd256UnaryOpKind::F64x4Sqrt => {
                        self.visit_f64x4_sqrt(node);
                    }
                    Simd256UnaryOpKind::I32x8UConvertF32x8 => {
                        self.visit_i32x8_u_convert_f32x8(node);
                    }
                    Simd256UnaryOpKind::I32x8SConvertF32x8 => {
                        self.visit_i32x8_s_convert_f32x8(node);
                    }
                    Simd256UnaryOpKind::F32x8UConvertI32x8 => {
                        self.visit_f32x8_u_convert_i32x8(node);
                    }
                    Simd256UnaryOpKind::F32x8SConvertI32x8 => {
                        self.visit_f32x8_s_convert_i32x8(node);
                    }
                    Simd256UnaryOpKind::I32x8RelaxedTruncF32x8S => {
                        self.visit_i32x8_relaxed_trunc_f32x8_s(node);
                    }
                    Simd256UnaryOpKind::I32x8RelaxedTruncF32x8U => {
                        self.visit_i32x8_relaxed_trunc_f32x8_u(node);
                    }
                    Simd256UnaryOpKind::F32x8Ceil => {
                        self.visit_f32x8_ceil(node);
                    }
                    Simd256UnaryOpKind::F32x8Floor => {
                        self.visit_f32x8_floor(node);
                    }
                    Simd256UnaryOpKind::F32x8Trunc => {
                        self.visit_f32x8_trunc(node);
                    }
                    Simd256UnaryOpKind::F32x8NearestInt => {
                        self.visit_f32x8_nearest_int(node);
                    }
                    Simd256UnaryOpKind::I16x16SConvertI8x16 => {
                        self.visit_i16x16_s_convert_i8x16(node);
                    }
                    Simd256UnaryOpKind::I16x16UConvertI8x16 => {
                        self.visit_i16x16_u_convert_i8x16(node);
                    }
                    Simd256UnaryOpKind::I32x8SConvertI16x8 => {
                        self.visit_i32x8_s_convert_i16x8(node);
                    }
                    Simd256UnaryOpKind::I32x8UConvertI16x8 => {
                        self.visit_i32x8_u_convert_i16x8(node);
                    }
                    Simd256UnaryOpKind::I64x4SConvertI32x4 => {
                        self.visit_i64x4_s_convert_i32x4(node);
                    }
                    Simd256UnaryOpKind::I64x4UConvertI32x4 => {
                        self.visit_i64x4_u_convert_i32x4(node);
                    }
                }
            }
            Opcode::Simd256Binop => {
                let binop = (*op).cast::<Simd256BinopOp>();
                self.mark_as_simd256(node);
                match binop.kind {
                    Simd256BinopOpKind::I8x32Eq => {
                        self.visit_i8x32_eq(node);
                    }
                    Simd256BinopOpKind::I8x32Ne => {
                        self.visit_i8x32_ne(node);
                    }
                    Simd256BinopOpKind::I8x32GtS => {
                        self.visit_i8x32_gt_s(node);
                    }
                    Simd256BinopOpKind::I8x32GtU => {
                        self.visit_i8x32_gt_u(node);
                    }
                    Simd256BinopOpKind::I8x32GeS => {
                        self.visit_i8x32_ge_s(node);
                    }
                    Simd256BinopOpKind::I8x32GeU => {
                        self.visit_i8x32_ge_u(node);
                    }
                    Simd256BinopOpKind::I16x16Eq => {
                        self.visit_i16x16_eq(node);
                    }
                    Simd256BinopOpKind::I16x16Ne => {
                        self.visit_i16x16_ne(node);
                    }
                    Simd256BinopOpKind::I16x16GtS => {
                        self.visit_i16x16_gt_s(node);
                    }
                    Simd256BinopOpKind::I16x16GtU => {
                        self.visit_i16x16_gt_u(node);
                    }
                    Simd256BinopOpKind::I16x16GeS => {
                        self.visit_i16x16_ge_s(node);
                    }
                    Simd256BinopOpKind::I16x16GeU => {
                        self.visit_i16x16_ge_u(node);
                    }
                    Simd256BinopOpKind::I32x8Eq => {
                        self.visit_i32x8_eq(node);
                    }
                    Simd256BinopOpKind::I32x8Ne => {
                        self.visit_i32x8_ne(node);
                    }
                    Simd256BinopOpKind::I32x8GtS => {
                        self.visit_i32x8_gt_s(node);
                    }
                    Simd256BinopOpKind::I32x8GtU => {
                        self.visit_i32x8_gt_u(node);
                    }
                    Simd256BinopOpKind::I32x8GeS => {
                        self.visit_i32x8_ge_s(node);
                    }
                    Simd256BinopOpKind::I32x8GeU => {
                        self.visit_i32x8_ge_u(node);
                    }
                    Simd256BinopOpKind::F32x8Eq => {
                        self.visit_f32x8_eq(node);
                    }
                    Simd256BinopOpKind::F32x8Ne => {
                        self.visit_f32x8_ne(node);
                    }
                    Simd256BinopOpKind::F32x8Lt => {
                        self.visit_f32x8_lt(node);
                    }
                    Simd256BinopOpKind::F32x8Le => {
                        self.visit_f32x8_le(node);
                    }
                    Simd256BinopOpKind::F64x4Eq => {
                        self.visit_f64x4_eq(node);
                    }
                    Simd256BinopOpKind::F64x4Ne => {
                        self.visit_f64x4_ne(node);
                    }
                    Simd256BinopOpKind::F64x4Lt => {
                        self.visit_f64x4_lt(node);
                    }
                    Simd256BinopOpKind::F64x4Le => {
                        self.visit_f64x4_le(node);
                    }
                    Simd256BinopOpKind::S256And => {
                        self.visit_s256_and(node);
                    }
                    Simd256BinopOpKind::S256AndNot => {
                        self.visit_s256_and_not(node);
                    }
                    Simd256BinopOpKind::S256Or => {
                        self.visit_s256_or(node);
                    }
                    Simd256BinopOpKind::S256Xor => {
                        self.visit_s256_xor(node);
                    }
                    Simd256BinopOpKind::I8x32SConvertI16x16 => {
                        self.visit_i8x32_s_convert_i16x16(node);
                    }
                    Simd256BinopOpKind::I8x32UConvertI16x16 => {
                        self.visit_i8x32_u_convert_i16x16(node);
                    }
                    Simd256BinopOpKind::I8x32Add => {
                        self.visit_i8x32_add(node);
                    }
                    Simd256BinopOpKind::I8x32AddSatS => {
                        self.visit_i8x32_add_sat_s(node);
                    }
                    Simd256BinopOpKind::I8x32AddSatU => {
                        self.visit_i8x32_add_sat_u(node);
                    }
                    Simd256BinopOpKind::I8x32Sub => {
                        self.visit_i8x32_sub(node);
                    }
                    Simd256BinopOpKind::I8x32SubSatS => {
                        self.visit_i8x32_sub_sat_s(node);
                    }
                    Simd256BinopOpKind::I8x32SubSatU => {
                        self.visit_i8x32_sub_sat_u(node);
                    }
                    Simd256BinopOpKind::I8x32MinS => {
                        self.visit_i8x32_min_s(node);
                    }
                    Simd256BinopOpKind::I8x32MinU => {
                        self.visit_i8x32_min_u(node);
                    }
                    Simd256BinopOpKind::I8x32MaxS => {
                        self.visit_i8x32_max_s(node);
                    }
                    Simd256BinopOpKind::I8x32MaxU => {
                        self.visit_i8x32_max_u(node);
                    }
                    Simd256BinopOpKind::I8x32RoundingAverageU => {
                        self.visit_i8x32_rounding_average_u(node);
                    }
                    Simd256BinopOpKind::I16x16SConvertI32x8 => {
                        self.visit_i16x16_s_convert_i32x8(node);
                    }
                    Simd256BinopOpKind::I16x16UConvertI32x8 => {
                        self.visit_i16x16_u_convert_i32x8(node);
                    }
                    Simd256BinopOpKind::I16x16Add => {
                        self.visit_i16x16_add(node);
                    }
                    Simd256BinopOpKind::I16x16AddSatS => {
                        self.visit_i16x16_add_sat_s(node);
                    }
                    Simd256BinopOpKind::I16x16AddSatU => {
                        self.visit_i16x16_add_sat_u(node);
                    }
                    Simd256BinopOpKind::I16x16Sub => {
                        self.visit_i16x16_sub(node);
                    }
                    Simd256BinopOpKind::I16x16SubSatS => {
                        self.visit_i16x16_sub_sat_s(node);
                    }
                    Simd256BinopOpKind::I16x16SubSatU => {
                        self.visit_i16x16_sub_sat_u(node);
                    }
                    Simd256BinopOpKind::I16x16Mul => {
                        self.visit_i16x16_mul(node);
                    }
                    Simd256BinopOpKind::I16x16MinS => {
                        self.visit_i16x16_min_s(node);
                    }
                    Simd256BinopOpKind::I16x16MinU => {
                        self.visit_i16x16_min_u(node);
                    }
                    Simd256BinopOpKind::I16x16MaxS => {
                        self.visit_i16x16_max_s(node);
                    }
                    Simd256BinopOpKind::I16x16MaxU => {
                        self.visit_i16x16_max_u(node);
                    }
                    Simd256BinopOpKind::I16x16RoundingAverageU => {
                        self.visit_i16x16_rounding_average_u(node);
                    }
                    Simd256BinopOpKind::I32x8Add => {
                        self.visit_i32x8_add(node);
                    }
                    Simd256BinopOpKind::I32x8Sub => {
                        self.visit_i32x8_sub(node);
                    }
                    Simd256BinopOpKind::I32x8Mul => {
                        self.visit_i32x8_mul(node);
                    }
                    Simd256BinopOpKind::I32x8MinS => {
                        self.visit_i32x8_min_s(node);
                    }
                    Simd256BinopOpKind::I32x8MinU => {
                        self.visit_i32x8_min_u(node);
                    }
                    Simd256BinopOpKind::I32x8MaxS => {
                        self.visit_i32x8_max_s(node);
                    }
                    Simd256BinopOpKind::I32x8MaxU => {
                        self.visit_i32x8_max_u(node);
                    }
                    Simd256BinopOpKind::I32x8DotI16x16S => {
                        self.visit_i32x8_dot_i16x16_s(node);
                    }
                    Simd256BinopOpKind::I64x4Add => {
                        self.visit_i64x4_add(node);
                    }
                    Simd256BinopOpKind::I64x4Sub => {
                        self.visit_i64x4_sub(node);
                    }
                    Simd256BinopOpKind::I64x4Mul => {
                        self.visit_i64x4_mul(node);
                    }
                    Simd256BinopOpKind::I64x4Eq => {
                        self.visit_i64x4_eq(node);
                    }
                    Simd256BinopOpKind::I64x4Ne => {
                        self.visit_i64x4_ne(node);
                    }
                    Simd256BinopOpKind::I64x4GtS => {
                        self.visit_i64x4_gt_s(node);
                    }
                    Simd256BinopOpKind::I64x4GeS => {
                        self.visit_i64x4_ge_s(node);
                    }
                    Simd256BinopOpKind::I64x4MulEvenI32x8S => {
                        self.visit_i64x4_mul_even_i32x8_s(node);
                    }
                    Simd256BinopOpKind::I64x4MulEvenI32x8U => {
                        self.visit_i64x4_mul_even_i32x8_u(node);
                    }
                    Simd256BinopOpKind::F32x8Add => {
                        self.visit_f32x8_add(node);
                    }
                    Simd256BinopOpKind::F32x8Sub => {
                        self.visit_f32x8_sub(node);
                    }
                    Simd256BinopOpKind::F32x8Mul => {
                        self.visit_f32x8_mul(node);
                    }
                    Simd256BinopOpKind::F32x8Div => {
                        self.visit_f32x8_div(node);
                    }
                    Simd256BinopOpKind::F32x8Min => {
                        self.visit_f32x8_min(node);
                    }
                    Simd256BinopOpKind::F32x8Max => {
                        self.visit_f32x8_max(node);
                    }
                    Simd256BinopOpKind::F32x8Pmin => {
                        self.visit_f32x8_pmin(node);
                    }
                    Simd256BinopOpKind::F32x8Pmax => {
                        self.visit_f32x8_pmax(node);
                    }
                    Simd256BinopOpKind::F64x4Add => {
                        self.visit_f64x4_add(node);
                    }
                    Simd256BinopOpKind::F64x4Sub => {
                        self.visit_f64x4_sub(node);
                    }
                    Simd256BinopOpKind::F64x4Mul => {
                        self.visit_f64x4_mul(node);
                    }
                    Simd256BinopOpKind::F64x4Div => {
                        self.visit_f64x4_div(node);
                    }
                    Simd256BinopOpKind::F64x4Min => {
                        self.visit_f64x4_min(node);
                    }
                    Simd256BinopOpKind::F64x4Max => {
                        self.visit_f64x4_max(node);
                    }
                    Simd256BinopOpKind::F64x4Pmin => {
                        self.visit_f64x4_pmin(node);
                    }
                    Simd256BinopOpKind::F64x4Pmax => {
                        self.visit_f64x4_pmax(node);
                    }
                    Simd256BinopOpKind::F32x8RelaxedMin => {
                        self.visit_f32x8_relaxed_min(node);
                    }
                    Simd256BinopOpKind::F32x8RelaxedMax => {
                        self.visit_f32x8_relaxed_max(node);
                    }
                    Simd256BinopOpKind::F64x4RelaxedMin => {
                        self.visit_f64x4_relaxed_min(node);
                    }
                    Simd256BinopOpKind::F64x4RelaxedMax => {
                        self.visit_f64x4_relaxed_max(node);
                    }
                    Simd256BinopOpKind::I16x16DotI8x32I7x32S => {
                        self.visit_i16x16_dot_i8x32_i7x32_s(node);
                    }
                    Simd256BinopOpKind::I64x4ExtMulI32x4S => {
                        self.visit_i64x4_ext_mul_i32x4_s(node);
                    }
                    Simd256BinopOpKind::I64x4ExtMulI32x4U => {
                        self.visit_i64x4_ext_mul_i32x4_u(node);
                    }
                    Simd256BinopOpKind::I32x8ExtMulI16x8S => {
                        self.visit_i32x8_ext_mul_i16x8_s(node);
                    }
                    Simd256BinopOpKind::I32x8ExtMulI16x8U => {
                        self.visit_i32x8_ext_mul_i16x8_u(node);
                    }
                    Simd256BinopOpKind::I16x16ExtMulI8x16S => {
                        self.visit_i16x16_ext_mul_i8x16_s(node);
                    }
                    Simd256BinopOpKind::I16x16ExtMulI8x16U => {
                        self.visit_i16x16_ext_mul_i8x16_u(node);
                    }
                }
            }
            Opcode::Simd256Shift => {
                let shift = (*op).cast::<Simd256ShiftOp>();
                self.mark_as_simd256(node);
                match shift.kind {
                    Simd256ShiftOpKind::I16x16Shl => {
                        self.visit_i16x16_shl(node);
                    }
                    Simd256ShiftOpKind::I16x16ShrS => {
                        self.visit_i16x16_shr_s(node);
                    }
                    Simd256ShiftOpKind::I16x16ShrU => {
                        self.visit_i16x16_shr_u(node);
                    }
                    Simd256ShiftOpKind::I32x8Shl => {
                        self.visit_i32x8_shl(node);
                    }
                    Simd256ShiftOpKind::I32x8ShrS => {
                        self.visit_i32x8_shr_s(node);
                    }
                    Simd256ShiftOpKind::I32x8ShrU => {
                        self.visit_i32x8_shr_u(node);
                    }
                    Simd256ShiftOpKind::I64x4Shl => {
                        self.visit_i64x4_shl(node);
                    }
                    Simd256ShiftOpKind::I64x4ShrU => {
                        self.visit_i64x4_shr_u(node);
                    }
                }
            }
            Opcode::Simd256Ternary => {
                let ternary = (*op).cast::<Simd256TernaryOp>();
                self.mark_as_simd256(node);
                match ternary.kind {
                    Simd256TernaryOpKind::S256Select => {
                        self.visit_s256_select(node);
                    }
                    Simd256TernaryOpKind::I8x32RelaxedLaneSelect => {
                        self.visit_i8x32_relaxed_lane_select(node);
                    }
                    Simd256TernaryOpKind::I16x16RelaxedLaneSelect => {
                        self.visit_i16x16_relaxed_lane_select(node);
                    }
                    Simd256TernaryOpKind::I32x8RelaxedLaneSelect => {
                        self.visit_i32x8_relaxed_lane_select(node);
                    }
                    Simd256TernaryOpKind::I64x4RelaxedLaneSelect => {
                        self.visit_i64x4_relaxed_lane_select(node);
                    }
                    Simd256TernaryOpKind::F32x8Qfma => {
                        self.visit_f32x8_qfma(node);
                    }
                    Simd256TernaryOpKind::F32x8Qfms => {
                        self.visit_f32x8_qfms(node);
                    }
                    Simd256TernaryOpKind::F64x4Qfma => {
                        self.visit_f64x4_qfma(node);
                    }
                    Simd256TernaryOpKind::F64x4Qfms => {
                        self.visit_f64x4_qfms(node);
                    }
                    Simd256TernaryOpKind::I32x8DotI8x32I7x32AddS => {
                        self.visit_i32x8_dot_i8x32_i7x32_add_s(node);
                    }
                }
            }
            Opcode::Simd256Splat => {
                let splat = (*op).cast::<Simd256SplatOp>();
                self.mark_as_simd256(node);
                match splat.kind {
                    Simd256SplatOpKind::I8x32 => {
                        self.visit_i8x32_splat(node);
                    }
                    Simd256SplatOpKind::I16x16 => {
                        self.visit_i16x16_splat(node);
                    }
                    Simd256SplatOpKind::I32x8 => {
                        self.visit_i32x8_splat(node);
                    }
                    Simd256SplatOpKind::I64x4 => {
                        self.visit_i64x4_splat(node);
                    }
                    Simd256SplatOpKind::F16x16 => {
                        self.visit_f16x16_splat(node);
                    }
                    Simd256SplatOpKind::F32x8 => {
                        self.visit_f32x8_splat(node);
                    }
                    Simd256SplatOpKind::F64x4 => {
                        self.visit_f64x4_splat(node);
                    }
                }
            }
            Opcode::Simd256Shufd => {
                self.mark_as_simd256(node);
                self.visit_simd256_shufd(node);
            }
            Opcode::Simd256Permq => {
                self.mark_as_simd256(node);
                self.visit_simd256_permq(node);
            }
            Opcode::Simd256Shufps => {
                self.mark_as_simd256(node);
                self.visit_simd256_shufps(node);
            }
            Opcode::Simd256Unpack => {
                self.mark_as_simd256(node);
                self.visit_simd256_unpack(node);
            }
            Opcode::SimdPack128To256 => {
                self.mark_as_simd256(node);
                self.visit_simd_pack128_to256(node);
            }
            Opcode::LoadStackPointer => {
                self.visit_load_stack_pointer(node);
            }
            Opcode::SetStackPointer => {
                self.frame.set_invalidates_sp();
                self.visit_set_stack_pointer(node);
            }
            Opcode::MemoryCopy => {
                self.visit_memory_copy(node);
            }
            Opcode::MemoryFill => {
                self.visit_memory_fill(node);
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

    pub unsafe fn zero_extends_word32_to_word64(&self, node: OpIndex, recursion_depth: i32) -> bool {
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
        let phi = self.try_cast::<PhiOp, { OperationT::<PhiOp>::OPCODE as u8 }>(V::from_op_index(node));
        if !phi.is_null() {
            if recursion_depth == 0 {
                if self.phi_states.empty() {
                    // This vector is lazily allocated because the majority of compilations
                    // never use it.
                    self.phi_states.assign_move(Ptr::to(&mut ZoneVector::with_size_and_def(
                        self.node_count,
                        Upper32BitsState::NotYetChecked,
                        self.zone(),
                    )));
                }
            }
            let current = *self.phi_states.index_mut(node.id() as usize);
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
            *self.phi_states.index_mut(node.id() as usize).m() = Upper32BitsState::Zero;
            for i in 0..phi.input_count as i32 {
                let input = phi.input(i as usize).base;
                if !self.zero_extends_word32_to_word64(input, recursion_depth + 1) {
                    self.mark_node_as_not_zero_extended(node);
                    return false;
                }
            }
            return true;
        }
        self.zero_extends_word32_to_word64_no_phis(node)
    }

    pub unsafe fn mark_node_as_not_zero_extended(&self, mut node: OpIndex) {
        if matches!(*self.phi_states.index_mut(node.id() as usize), Upper32BitsState::MayBeNonZero) {
            return;
        }
        *self.phi_states.index_mut(node.id() as usize).m() = Upper32BitsState::MayBeNonZero;
        let worklist = ZoneVector::<OpIndex>::new(self.zone);
        worklist.push_back_copy(node.p());
        while !worklist.empty() {
            node = *worklist.back_mut();
            worklist.pop_back();
            // We may have previously marked some uses of this node as zero-extended,
            // but that optimistic guess was proven incorrect.
            let range = self.turboshaft_uses(node);
            for use_ in rt::values(range.begin(), range.end()) {
                if matches!(*self.phi_states.index_mut(use_.id() as usize), Upper32BitsState::Zero) {
                    *self.phi_states.index_mut(use_.id() as usize).m() = Upper32BitsState::MayBeNonZero;
                    worklist.push_back_copy(use_.p());
                }
            }
        }
    }
}

pub unsafe fn get_frame_state_descriptor_internal(
    zone: Ptr<Zone>,
    graph: Ptr<Graph>,
    state: Ptr<FrameStateOp>,
) -> Ptr<FrameStateDescriptor> {
    let state_info = state.data.frame_state_info;
    let parameters = state_info.parameter_count();
    let max_arguments = state_info.max_arguments();
    let locals = state_info.local_count();
    let stack = state_info.stack_count();
    let mut outer_state: Ptr<FrameStateDescriptor> = Ptr::null();
    if state.inlined {
        outer_state = get_frame_state_descriptor_internal(
            zone,
            graph,
            (*graph.get_mut(state.parent_frame_state().base)).cast_mut::<FrameStateOp>(),
        );
    }
    if matches!(state_info.type_(), FrameStateType::JSToWasmBuiltinContinuation) {
        let function_info = state_info.function_info().cast::<JSToWasmFrameStateFunctionInfo>();
        return zone
            .make_js_to_wasm_frame_state_descriptor(
                zone,
                state_info.type_(),
                state_info.bailout_id(),
                state_info.state_combine(),
                parameters,
                locals as usize,
                stack as usize,
                state_info.shared_info(),
                outer_state,
                function_info.signature(),
            )
            .cast();
    }
    zone.make_frame_state_descriptor(
        zone,
        state_info.type_(),
        state_info.bailout_id(),
        state_info.state_combine(),
        parameters,
        max_arguments,
        locals as usize,
        stack as usize,
        state_info.shared_info(),
        state_info.bytecode_array(),
        outer_state,
        state_info.function_info().wasm_liftoff_frame_size(),
        state_info.function_info().wasm_function_index(),
    )
}

impl InstructionSelector {
    pub unsafe fn get_frame_state_descriptor(&self, node: OpIndex) -> Ptr<FrameStateDescriptor> {
        let state = (*self.turboshaft_graph().get_mut(node)).cast_mut::<FrameStateOp>();
        let desc = get_frame_state_descriptor_internal(self.instruction_zone(), self.turboshaft_graph(), state);
        // Include the maximum stack size needed by each parent frame in the deopt
        // chain, as a parent frame may have another call site with more outgoing
        // arguments than the inlined call site leading to this frame state.
        let mut iter = desc;
        while !iter.is_null() {
            *self.max_unoptimized_frame_height.m() = (*self.max_unoptimized_frame_height).max(
                iter.total_conservative_frame_size_in_bytes()
                    .wrapping_add((iter.max_arguments() as i32 * SYSTEM_POINTER_SIZE) as usize),
            );
            iter = iter.outer_state();
        }
        desc
    }

    /// Swaps the two first input operands of the node, to help match shuffles
    /// to specific architectural instructions.
    pub unsafe fn swap_shuffle_inputs(&self, view: Ptr<SimdShuffleView>) { view.swap_inputs(); }

    pub unsafe fn for_turboshaft(
        ret: Ptr<Self>,
        zone: Ptr<Zone>,
        node_count: usize,
        linkage: Ptr<Linkage>,
        sequence: Ptr<InstructionSequence>,
        graph: Ptr<Graph>,
        frame: Ptr<Frame>,
        enable_switch_jump_table: EnableSwitchJumpTable,
        tick_counter: Ptr<TickCounter>,
        broker: Ptr<JSHeapBroker>,
        max_unoptimized_frame_height: Ptr<usize>,
        max_pushed_argument_count: Ptr<usize>,
        source_position_mode: SourcePositionMode,
        features: CpuFeatureSet,
        enable_scheduling: EnableScheduling,
        enable_roots_relative_addressing: EnableRootsRelativeAddressing,
        trace_turbo: EnableTraceTurboJson,
        ensure_deterministic_nan: EnsureDeterministicNan,
    ) {
        ret.construct(
            zone,
            node_count,
            linkage,
            sequence,
            graph,
            graph.source_positions_mut(),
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
    selector: Ptr<InstructionSelector>,
    supports_float_cmp: bool,
) -> optional_2<FlagsCondition> {
    let comparison =
        selector.get(V::from_op_index(node)).try_cast::<ComparisonOp, { OperationT::<ComparisonOp>::OPCODE as u8 }>();
    if !comparison.is_null() {
        if representations::eq(comparison.rep.base, RegisterRepresentation::word32().base)
            || representations::eq(comparison.rep.base, RegisterRepresentation::word64().base)
            || representations::eq(comparison.rep.base, RegisterRepresentation::tagged().base)
        {
            match comparison.kind {
                ComparisonOpKind::Equal => return optional_2::from_value(FlagsCondition::Equal),
                ComparisonOpKind::SignedLessThan => return optional_2::from_value(FlagsCondition::SignedLessThan),
                ComparisonOpKind::SignedLessThanOrEqual => {
                    return optional_2::from_value(FlagsCondition::SignedLessThanOrEqual);
                }
                ComparisonOpKind::UnsignedLessThan => return optional_2::from_value(FlagsCondition::UnsignedLessThan),
                ComparisonOpKind::UnsignedLessThanOrEqual => {
                    return optional_2::from_value(FlagsCondition::UnsignedLessThanOrEqual);
                }
            }
        } else if supports_float_cmp
            && (representations::eq(comparison.rep.base, RegisterRepresentation::float32().base)
                || representations::eq(comparison.rep.base, RegisterRepresentation::float64().base))
        {
            match comparison.kind {
                ComparisonOpKind::Equal => return optional_2::from_value(FlagsCondition::Equal),
                ComparisonOpKind::SignedLessThan => return optional_2::from_value(FlagsCondition::FloatLessThan),
                ComparisonOpKind::SignedLessThanOrEqual => {
                    return optional_2::from_value(FlagsCondition::FloatLessThanOrEqual);
                }
                _ => {
                    unreachable!();
                }
            }
        }
    }
    optional_2::from_nullopt_t(NULLOPT)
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
    selector: Ptr<InstructionSelector>,
    zone: Ptr<Zone>,
    nodes: Ptr<ZoneVector<Ptr<CompareChainNode>>>,
    supports_float_cmp: bool,
    supports_test_pattern: bool,
) -> optional_2<Ptr<CompareChainNode>> {
    let op = selector.get(V::from_op_index(node));
    if op.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 17179869249>::VALUE }>() || op.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 21474836545>::VALUE }>() {
        let binop = (*op).cast::<WordBinopOp>();
        let maybe_lhs = find_compare_chain(node, binop.left().base, selector, zone, nodes, supports_float_cmp, supports_test_pattern);
        let maybe_rhs = find_compare_chain(node, binop.right().base, selector, zone, nodes, supports_float_cmp, supports_test_pattern);
        if maybe_lhs.has_value() && maybe_rhs.has_value() {
            let lhs = *maybe_lhs.value_mut();
            let rhs = *maybe_rhs.value_mut();
            // Ensure we don't try to combine a logic operation with two logic inputs.
            if lhs.is_flag_setting() || rhs.is_flag_setting() {
                nodes.push_back(Ptr::to(&mut zone.make_compare_chain_node(node, lhs, rhs)));
                return optional_2::from_value_2(*nodes.back_mut());
            }
        }
        // Ensure we remove any valid sub-trees that now cannot be used.
        nodes.clear();
        return optional_2::from_nullopt_t(NULLOPT);
    } else if user.valid() && selector.can_cover(user, node) {
        let user_condition = get_flags_condition(node, selector, supports_float_cmp);
        if !user_condition.has_value() {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        let comparison = (*selector).cast::<ComparisonOp>(V::from_op_index(node));
        if matches!(comparison.kind, ComparisonOpKind::Equal) && selector.match_integral_zero(comparison.right::<Any>()) {
            // Check if this is a TEST pattern: Equal(BitwiseAnd(x, mask), 0).
            // If so, create a TEST leaf node instead of recursing into the
            // BitwiseAnd (which would be treated as a logical combiner).
            // Only architectures with a TEST-style conditional compare (x64's ctest)
            // may do this; others fall through to the negation path below.
            let left_op = selector.get(V::<AnyOrNone>::from_v_any(comparison.left::<Any>()));
            if supports_test_pattern && left_op.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 17179869249>::VALUE }>() && selector.can_cover(node, comparison.left::<Any>().base) {
                return optional_2::from_value(zone.make(CompareChainNode::new(node, FlagsCondition::Equal, /* is_test= */ true)));
            }
            let maybe_negated = find_compare_chain(node, comparison.left::<Any>().base, selector, zone, nodes, supports_float_cmp, supports_test_pattern);
            if maybe_negated.has_value() {
                let negated = *maybe_negated.value_mut();
                negated.mark_requires_negation();
                return optional_2::from_value(negated);
            }
        }
        return optional_2::from_value(zone.make(CompareChainNode::new(node, *user_condition.value_mut(), false)));
    }
    optional_2::from_nullopt_t(NULLOPT)
}

/// Extract the operands for a flag-setting node. For TEST nodes,
/// the operands come from the inner BitwiseAnd; for CMP nodes,
/// they come directly from the ComparisonOp.
pub unsafe fn get_flag_setting_operands(
    node: Ptr<CompareChainNode>,
    selector: Ptr<InstructionSelector>,
    out_lhs: Ptr<OpIndex>,
    out_rhs: Ptr<OpIndex>,
    out_rep: Ptr<RegisterRepresentation>,
) {
    let cmp = node.node();
    let cmp_op = (*selector).cast::<ComparisonOp>(V::from_op_index(cmp));
    if node.is_test() {
        // TEST pattern: Equal(BitwiseAnd(x, mask), 0)
        // Operands are the BitwiseAnd's inputs.
        let and_op = (*selector.get(V::<AnyOrNone>::from_v_any(cmp_op.left::<Any>()))).cast::<WordBinopOp>();
        *out_lhs.m() = and_op.left().base;
        *out_rhs.m() = and_op.right().base;
        *out_rep.m() = cmp_op.rep;
    } else {
        *out_lhs.m() = cmp_op.left::<Any>().base;
        *out_rhs.m() = cmp_op.right::<Any>().base;
        *out_rep.m() = cmp_op.rep;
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
    logic_node: Ptr<CompareChainNode>,
    selector: Ptr<InstructionSelector>,
    sequence: Ptr<CompareSequence>,
    get_opcode: Option<unsafe fn(u8, bool) -> u32>,
    adjust_initial_order: Option<
        unsafe fn(*mut Ptr<CompareChainNode>, *mut Ptr<CompareChainNode>, *mut InstructionSelector),
    >,
    adjust_ccmp_operands: Option<
        unsafe fn(*mut OpIndex, *mut OpIndex, *mut FlagsCondition, *mut FlagsCondition, *mut InstructionSelector),
    >,
) {
    let mut lhs = logic_node.lhs();
    let mut rhs = logic_node.rhs();
    if !sequence.has_compare() {
        // This is the beginning of the conditional compare chain.
        rt::dcheck!(lhs.is_flag_setting());
        rt::dcheck!(rhs.is_flag_setting());
        // Allow architecture to reorder the initial cmp/ccmp pair for better
        // immediate encoding (e.g., ARM64 ccmp has smaller immediate range).
        if adjust_initial_order.is_some() {
            rt::known(adjust_initial_order)(lhs.p().raw(), rhs.p().raw(), selector.raw());
        }
        let mut lhs_l = OpIndex::new();
        let mut lhs_r = OpIndex::new();
        let mut lhs_rep = RegisterRepresentation::new();
        get_flag_setting_operands(lhs, selector, lhs_l.p(), lhs_r.p(), lhs_rep.p());
        let opcode: u32 = rt::known(get_opcode)(rt::same_bytes(lhs_rep), lhs.is_test());
        sequence.initial_compare(lhs.node(), lhs_l, lhs_r, opcode);
    }
    let is_logical_or = selector.get(V::from_op_index(logic_node.node())).is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 21474836545>::VALUE }>();
    let ccmp_condition: FlagsCondition =
        if is_logical_or { negate_flags_condition(lhs.user_condition()) } else { lhs.user_condition() };
    let mut default_flags: FlagsCondition =
        if is_logical_or { rhs.user_condition() } else { negate_flags_condition(rhs.user_condition()) };
    // We canonicalise the chain so that the rhs is always a cmp, whereas lhs
    // will either be the initial cmp or the previous logic, now ccmp, op and
    // only provides ccmp_condition.
    let mut user_condition = rhs.user_condition();
    let mut rhs_l = OpIndex::new();
    let mut rhs_r = OpIndex::new();
    let mut rhs_rep = RegisterRepresentation::new();
    get_flag_setting_operands(rhs, selector, rhs_l.p(), rhs_r.p(), rhs_rep.p());
    // Allow architecture to adjust ccmp operands (e.g., ARM64 swaps lhs/rhs
    // if lhs is a small immediate to use the immediate encoding).
    if adjust_ccmp_operands.is_some() {
        rt::known(adjust_ccmp_operands)(
            rhs_l.p().raw(),
            rhs_r.p().raw(),
            user_condition.p().raw(),
            default_flags.p().raw(),
            selector.raw(),
        );
    }
    let code: u32 = rt::known(get_opcode)(rt::same_bytes(rhs_rep), rhs.is_test());
    sequence.add_conditional_compare(code, ccmp_condition, default_flags, rhs_l, rhs_r);
    // Ensure the user_condition is kept up-to-date for the next ccmp/cset.
    logic_node.set_condition(user_condition);
}

/// Build a conditional compare chain from the given node.
/// Finds the compare chain, validates it, runs combine_flag_setting_ops on all
/// logic nodes, and computes the final condition. The caller is responsible
/// for emitting the actual instructions via an arch-specific VisitCompareChain.
pub unsafe fn try_build_conditional_compare_chain(
    selector: Ptr<InstructionSelector>,
    zone: Ptr<Zone>,
    node: OpIndex,
    cont: Ptr<FlagsContinuation>,
    sequence: Ptr<CompareSequence>,
    condition: Ptr<FlagsCondition>,
    get_opcode: Option<unsafe fn(u8, bool) -> u32>,
    supports_float_cmp: bool,
    supports_test_pattern: bool,
    adjust_initial_order: Option<
        unsafe fn(*mut Ptr<CompareChainNode>, *mut Ptr<CompareChainNode>, *mut InstructionSelector),
    >,
    adjust_ccmp_operands: Option<
        unsafe fn(*mut OpIndex, *mut OpIndex, *mut FlagsCondition, *mut FlagsCondition, *mut InstructionSelector),
    >,
) -> bool {
    if !cont.is_branch() && !cont.is_trap() {
        return false;
    }
    rt::dcheck!(
        matches!(cont.condition(), FlagsCondition::NotEqual) || matches!(cont.condition(), FlagsCondition::Equal)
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
    let mut logic_nodes = ZoneVector::<Ptr<CompareChainNode>>::new(zone);
    let root = find_compare_chain(
        OpIndex::invalid(),
        node,
        selector,
        zone,
        logic_nodes.p(),
        supports_float_cmp,
        supports_test_pattern,
    );
    if !root.has_value() {
        return false;
    }
    if logic_nodes.size() > FlagsContinuation::MAX_COMPARE_CHAIN_SIZE {
        return false;
    }
    if !(*logic_nodes.front_mut()).is_legal_first_combine() {
        return false;
    }
    for logic_node in rt::values(logic_nodes.begin_mut(), logic_nodes.end_mut()) {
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
    let final_cond = (*logic_nodes.back_mut()).user_condition();
    *condition.m() = if matches!(cont.condition(), FlagsCondition::NotEqual) {
        final_cond
    } else {
        negate_flags_condition(final_cond)
    };
    true
}
