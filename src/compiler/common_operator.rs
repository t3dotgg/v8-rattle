// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/common-operator.cc, src/compiler/common-operator.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::imports::strcmp;
use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::optional::optional_3;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::utility::pair;
use crate::src::base::flags;
use crate::src::base::flags::Flags;
use crate::src::base::hashing::{
    HashValueWithId, HashValueWithTransition, HashValueWithValue, hash_combine, hash_combine_i32_i32,
    hash_combine_with_2_args, hash_combine_with_2_args_2, hash_combine_with_3_args, hash_combine_with_3_args_2,
    hash_combine_with_4_args, hash_value_u32,
};
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::bit_cast;
use crate::src::codegen::machine_type;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, print_machine_representation};
use crate::src::codegen::reloc_info::RelocInfoMode;
use crate::src::common::globals::{BITS_PER_BYTE, BranchHint, CreateArgumentsType};
use crate::src::compiler::{feedback_source, turbofan_types};
use crate::src::compiler::feedback_source::{FeedbackSource, FeedbackSourceHash, print_feedback_source};
use crate::src::compiler::frame_states::{
    FrameStateFunctionInfo, FrameStateInfo, FrameStateType, JSToWasmFrameStateFunctionInfo, OutputFrameStateCombine,
};
use crate::src::compiler::linkage::{CallDescriptor, Linkage, print_call_descriptor};
use crate::src::compiler::node::{Node, NodeWrapper};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{
    OpEqualTo, OpEqualToF32, OpEqualToF64, OpEqualToHandle, OpHash, OpHashF32, OpHashF64, OpHashHandle, OpShl,
    Operator, Operator1, OperatorProperty, PrintVerbosity, bitor, op_parameter,
};
use crate::src::compiler::turbofan_types::{Type, print_type};
use crate::src::compiler::turboshaft::operations::EqWithLhs;
use crate::src::compiler::use_info::UseInfo;
use crate::src::copies::base::bits::{count_population_u32, count_trailing_zeros_u32};
use crate::src::copies::base::hashing::{hash_combine_i32, hash_range};
use crate::src::copies::lib::optional::eq_type;
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, print_deoptimize_reason};
use crate::src::handles::handles::Handle_2;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

/// The semantics of IrOpcode::Branch changes throughout the pipeline, and in
/// particular is not the same before SimplifiedLowering (JS semantics) and after
/// (machine branch semantics). Some passes are applied both before and after
/// SimplifiedLowering, and use the BranchSemantics enum to know how branches
/// should be treated.
/// TODO(nicohartmann@): Need to remove BranchSemantics::kUnspecified once all
/// branch uses have been updated.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BranchSemantics {
    JS,
    Machine,
    Unspecified,
}

#[inline]
pub unsafe fn negate_branch_hint(hint: BranchHint) -> BranchHint {
    match hint {
        BranchHint::None => hint,
        BranchHint::True => BranchHint::False,
        BranchHint::False => BranchHint::True,
    }
}

pub type TrapId = i32;
pub mod trap_id {
    pub const TRAP_UNREACHABLE: i32 = super::builtin::ThrowWasmTrapUnreachable;
    pub const TRAP_MEM_OUT_OF_BOUNDS: i32 = super::builtin::ThrowWasmTrapMemOutOfBounds;
    pub const TRAP_UNALIGNED_ACCESS: i32 = super::builtin::ThrowWasmTrapUnalignedAccess;
    pub const TRAP_DIV_BY_ZERO: i32 = super::builtin::ThrowWasmTrapDivByZero;
    pub const TRAP_DIV_UNREPRESENTABLE: i32 = super::builtin::ThrowWasmTrapDivUnrepresentable;
    pub const TRAP_REM_BY_ZERO: i32 = super::builtin::ThrowWasmTrapRemByZero;
    pub const TRAP_FLOAT_UNREPRESENTABLE: i32 = super::builtin::ThrowWasmTrapFloatUnrepresentable;
    pub const TRAP_NULL_FUNC: i32 = super::builtin::ThrowWasmTrapNullFunc;
    pub const TRAP_FUNC_SIG_MISMATCH: i32 = super::builtin::ThrowWasmTrapFuncSigMismatch;
    pub const TRAP_DATA_SEGMENT_OUT_OF_BOUNDS: i32 = super::builtin::ThrowWasmTrapDataSegmentOutOfBounds;
    pub const TRAP_ELEMENT_SEGMENT_OUT_OF_BOUNDS: i32 = super::builtin::ThrowWasmTrapElementSegmentOutOfBounds;
    pub const TRAP_TABLE_OUT_OF_BOUNDS: i32 = super::builtin::ThrowWasmTrapTableOutOfBounds;
    pub const TRAP_RETHROW_NULL: i32 = super::builtin::ThrowWasmTrapRethrowNull;
    pub const TRAP_NULL_DEREFERENCE: i32 = super::builtin::ThrowWasmTrapNullDereference;
    pub const TRAP_ILLEGAL_CAST: i32 = super::builtin::ThrowWasmTrapIllegalCast;
    pub const TRAP_ARRAY_OUT_OF_BOUNDS: i32 = super::builtin::ThrowWasmTrapArrayOutOfBounds;
    pub const TRAP_ARRAY_TOO_LARGE: i32 = super::builtin::ThrowWasmTrapArrayTooLarge;
    pub const TRAP_RESUME: i32 = super::builtin::ThrowWasmTrapResume;
    pub const TRAP_SUSPEND: i32 = super::builtin::ThrowWasmTrapSuspend;
    pub const TRAP_SWITCH: i32 = super::builtin::ThrowWasmTrapSwitch;
    pub const TRAP_STRING_OFFSET_OUT_OF_BOUNDS: i32 = super::builtin::ThrowWasmTrapStringOffsetOutOfBounds;
}

#[inline]
pub unsafe fn hash_value(id: TrapId) -> usize { id as u32 as usize }

rt::forward!(TrapId as HashValueWithId: hash_value(id: Self) -> usize = hash_value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchParameters {
    pub semantics: BranchSemantics,
    pub hint: BranchHint,
}

impl BranchParameters {
    #[inline]
    pub unsafe fn new(semantics: BranchSemantics, hint: BranchHint) -> Self { Self { semantics, hint } }

    #[inline]
    pub unsafe fn semantics(self) -> BranchSemantics { self.semantics }

    #[inline]
    pub unsafe fn hint(self) -> BranchHint { self.hint }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertParameters {
    pub semantics: BranchSemantics,
    pub condition_string: Ptr<i8>,
    pub file: Ptr<i8>,
    pub line: i32,
}

impl AssertParameters {
    #[inline]
    pub unsafe fn new(semantics: BranchSemantics, condition_string: Ptr<i8>, file: Ptr<i8>, line: i32) -> Self {
        Self { semantics, condition_string, file, line }
    }

    #[inline]
    pub unsafe fn semantics(&self) -> BranchSemantics { self.semantics }

    #[inline]
    pub unsafe fn condition_string(&self) -> Ptr<i8> { self.condition_string }

    #[inline]
    pub unsafe fn file(&self) -> Ptr<i8> { self.file }

    #[inline]
    pub unsafe fn line(&self) -> i32 { self.line }
}

/// Parameters for the {Deoptimize} operator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizeParameters {
    pub reason: DeoptimizeReason,
    pub feedback: FeedbackSource,
}

impl DeoptimizeParameters {
    #[inline]
    pub unsafe fn new(reason: DeoptimizeReason, feedback: FeedbackSource) -> Self { Self { reason, feedback } }

    #[inline]
    pub unsafe fn reason(&self) -> DeoptimizeReason { self.reason }

    #[inline]
    pub unsafe fn feedback(&self) -> Ptr<FeedbackSource> { self.feedback.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectParameters {
    pub representation: MachineRepresentation,
    pub hint: BranchHint,
    pub semantics: BranchSemantics,
}

impl SelectParameters {
    #[inline]
    pub unsafe fn new(representation: MachineRepresentation, hint: BranchHint, semantics: BranchSemantics) -> Self {
        Self { representation, hint, semantics }
    }

    #[inline]
    pub unsafe fn representation(self) -> MachineRepresentation { self.representation }

    #[inline]
    pub unsafe fn hint(self) -> BranchHint { self.hint }

    #[inline]
    pub unsafe fn semantics(self) -> BranchSemantics { self.semantics }
}

/// The {IrOpcode::Parameter} opcode represents an incoming parameter to the
/// function. This class bundles the index and a debug name for such operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterInfo {
    pub index: i32,
    pub debug_name: Ptr<i8>,
}

impl ParameterInfo {
    pub const MIN_INDEX: i32 = Linkage::JS_CALL_CLOSURE_PARAM_INDEX;

    #[inline]
    // DCHECK_LE(MIN_INDEX, index);
    pub unsafe fn new(index: i32, debug_name: Ptr<i8>) -> Self { Self { index, debug_name } }

    #[inline]
    pub unsafe fn index(self) -> i32 { self.index }

    #[inline]
    pub unsafe fn debug_name(self) -> Ptr<i8> { self.debug_name }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStateInfo {
    pub base: pair<u32, i32>,
}

rt::derives!(ObjectStateInfo, base: pair<u32, i32>);

impl ObjectStateInfo {
    #[inline]
    pub unsafe fn new(object_id: u32, size: i32) -> Self { Self { base: pair::with_u1(object_id, size) } }

    #[inline]
    pub unsafe fn object_id(self) -> u32 { self.first }

    #[inline]
    pub unsafe fn size(self) -> i32 { self.second }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedObjectStateInfo {
    pub base: pair<u32, Ptr<ZoneVector<MachineType>>>,
}

rt::derives!(TypedObjectStateInfo, base: pair<u32, Ptr<ZoneVector<MachineType>>>);

impl TypedObjectStateInfo {
    #[inline]
    pub unsafe fn new(object_id: u32, machine_types: Ptr<ZoneVector<MachineType>>) -> Self {
        Self { base: pair::with_u1(object_id, machine_types) }
    }

    #[inline]
    pub unsafe fn object_id(self) -> u32 { self.first }

    #[inline]
    pub unsafe fn machine_types(self) -> Ptr<ZoneVector<MachineType>> { self.second }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocatablePtrConstantInfo {
    pub value: isize,
    pub rmode: RelocInfoMode,
    pub type_: RelocatablePtrConstantInfoType,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RelocatablePtrConstantInfoType {
    Int32,
    Int64,
}

impl RelocatablePtrConstantInfo {
    #[inline]
    pub unsafe fn new(value: i32, rmode: RelocInfoMode) -> Self {
        Self { value: value as isize, rmode, type_: RelocatablePtrConstantInfoType::Int32 }
    }

    #[inline]
    pub unsafe fn new_isize(value: isize, rmode: RelocInfoMode) -> Self {
        Self { value, rmode, type_: RelocatablePtrConstantInfoType::Int64 }
    }

    #[inline]
    pub unsafe fn value(self) -> isize { self.value }

    #[inline]
    pub unsafe fn rmode(self) -> RelocInfoMode { self.rmode }

    #[inline]
    pub unsafe fn type_(self) -> RelocatablePtrConstantInfoType { self.type_ }
}

/// Used to define a sparse set of inputs. This can be used to efficiently encode
/// nodes that can have a lot of inputs, but where many inputs can have the same
/// value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseInputMask {
    ///
    /// The sparse input mask has a bitmask specifying if the node's inputs are
    /// represented sparsely. If the bitmask value is 0, then the inputs are dense;
    /// otherwise, they should be interpreted as follows:
    ///
    ///   * The bitmask represents which values are real, with 1 for real values
    ///     and 0 for empty values.
    ///   * The inputs to the node are the real values, in the order of the 1s from
    ///     least- to most-significant.
    ///   * The top bit of the bitmask is a guard indicating the end of the values,
    ///     whether real or empty (and is not representative of a real input
    ///     itself). This is used so that we don't have to additionally store a
    ///     value count.
    ///
    /// So, for N 1s in the bitmask, there are N - 1 inputs into the node.
    pub bit_mask: u32,
}

/// An iterator over a node's sparse inputs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputIterator {
    pub bit_mask: u32,
    pub parent: Ptr<Node>,
    pub real_index: i32,
}

impl InputIterator {
    #[inline]
    pub unsafe fn parent(&self) -> Ptr<Node> { self.parent }

    #[inline]
    pub unsafe fn real_index(&self) -> i32 { self.real_index }

    /// Get the current sparse input, returning either a real input node if
    /// the current sparse input is real, or the given {empty_value} if the
    /// current sparse input is empty.
    #[inline]
    pub unsafe fn get(&self, empty_value: Ptr<Node>) -> Ptr<Node> {
        if self.is_real() { self.get_real() } else { empty_value }
    }

    /// True if the current sparse input is an empty value.
    #[inline]
    pub unsafe fn is_empty(&self) -> bool { !self.is_real() }
}

impl SparseInputMask {
    /// The mask representing a dense input set.
    pub const DENSE_BIT_MASK: u32 = 0;

    /// The bits representing the end of a sparse input set.
    pub const END_MARKER: u32 = 1;

    /// The mask for accessing a sparse input entry in the bitmask.
    pub const ENTRY_MASK: u32 = 1;

    /// The number of bits in the mask, minus one for the end marker.
    pub const MAX_SPARSE_INPUTS: i32 = (size_of::<u32>() as i32).wrapping_mul(BITS_PER_BYTE).wrapping_sub(1);

    #[inline]
    pub unsafe fn new(bit_mask: u32) -> Self { Self { bit_mask } }

    /// Provides a SparseInputMask representing a dense input set.
    #[inline]
    pub unsafe fn dense() -> Self { Self::new(Self::DENSE_BIT_MASK) }

    #[inline]
    pub unsafe fn mask(self) -> u32 { self.bit_mask }

    #[inline]
    pub unsafe fn is_dense(self) -> bool { self.bit_mask == Self::DENSE_BIT_MASK }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedStateValueInfo {
    pub machine_types: Ptr<ZoneVector<MachineType>>,
    pub sparse_input_mask: SparseInputMask,
}

impl TypedStateValueInfo {
    #[inline]
    pub unsafe fn new(machine_types: Ptr<ZoneVector<MachineType>>, sparse_input_mask: SparseInputMask) -> Self {
        Self { machine_types, sparse_input_mask }
    }

    #[inline]
    pub unsafe fn machine_types(self) -> Ptr<ZoneVector<MachineType>> { self.machine_types }

    #[inline]
    pub unsafe fn sparse_input_mask(self) -> SparseInputMask { self.sparse_input_mask }
}

/// Used to mark a region (as identified by BeginRegion/FinishRegion) as either
/// JavaScript-observable or not (i.e. allocations are not JavaScript observable
/// themselves, but transitioning stores are).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RegionObservability {
    Observable,
    NotObservable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfValueParameters {
    pub value: i32,
    pub comparison_order: i32,
    pub hint: BranchHint,
}

impl IfValueParameters {
    #[inline]
    pub unsafe fn new(value: i32, comparison_order: i32, hint: BranchHint) -> Self {
        Self { value, comparison_order, hint }
    }

    #[inline]
    pub unsafe fn value(self) -> i32 { self.value }

    #[inline]
    pub unsafe fn comparison_order(self) -> i32 { self.comparison_order }

    #[inline]
    pub unsafe fn hint(self) -> BranchHint { self.hint }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SLVerifierHintParameters {
    pub semantics: Ptr<Operator>,
    pub override_output_type: optional_3<Type>,
}

impl SLVerifierHintParameters {
    #[inline]
    pub unsafe fn new(semantics: Ptr<Operator>, override_output_type: optional_3<Type>) -> Self {
        Self { semantics, override_output_type }
    }

    #[inline]
    pub unsafe fn semantics(&self) -> Ptr<Operator> { self.semantics }

    #[inline]
    pub unsafe fn override_output_type(&self) -> Ptr<optional_3<Type>> { self.override_output_type.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExitMachineGraphParameters {
    pub output_representation: MachineRepresentation,
    pub output_type: Type,
}

impl ExitMachineGraphParameters {
    #[inline]
    pub unsafe fn new(output_representation: MachineRepresentation, output_type: Type) -> Self {
        Self { output_representation, output_type }
    }

    #[inline]
    pub unsafe fn output_representation(self) -> MachineRepresentation { self.output_representation }

    #[inline]
    pub unsafe fn output_type(&self) -> Ptr<Type> { self.output_type.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadTrustedPointerParameters {
    pub offset: i32,
    pub tag: CppHeapPointerTagRange,
}

impl LoadTrustedPointerParameters {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.offset == other.offset && self.tag.eq(other.tag) }
}

/// Interface for building common operators that can be used at any level of IR,
/// including JavaScript, mid-level, and low-level.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorBuilder {
    pub cache: Ptr<CommonOperatorGlobalCache>,
    pub zone: Ptr<Zone>,
}

impl CommonOperatorBuilder {
    pub unsafe fn dead_plain(p0: *mut Self) -> *const Operator { (*p0).dead().raw() }

    pub unsafe fn if_true_plain(p0: *mut Self) -> *const Operator { (*p0).if_true().raw() }

    pub unsafe fn if_false_plain(p0: *mut Self) -> *const Operator { (*p0).if_false().raw() }

    pub unsafe fn if_success_plain(p0: *mut Self) -> *const Operator { (*p0).if_success().raw() }

    pub unsafe fn if_exception_plain(p0: *mut Self) -> *const Operator { (*p0).if_exception().raw() }

    pub unsafe fn throw_plain(p0: *mut Self) -> *const Operator { (*p0).throw().raw() }

    pub unsafe fn terminate_plain(p0: *mut Self) -> *const Operator { (*p0).terminate().raw() }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }
}

// Node wrappers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonNodeWrapperBase {
    pub base: NodeWrapper,
}

rt::derives!(CommonNodeWrapperBase, base: NodeWrapper);

impl CommonNodeWrapperBase {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: NodeWrapper::new(node) } }
}

/// TODO(jgruber): This class doesn't match the usual OpcodeNode naming
/// convention for historical reasons (it was originally a very basic typed node
/// wrapper similar to Effect and Control). Consider updating the name, with low
/// priority.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameState {
    pub base: CommonNodeWrapperBase,
}

rt::derives!(FrameState, base: CommonNodeWrapperBase);

impl FrameState {
    #[inline]
    // DCHECK_EQ(node->opcode(), IrOpcode::FrameState);
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: CommonNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn frame_state_info(self) -> Ptr<FrameStateInfo> { frame_state_info_of(self.node().op()) }

    pub const FRAME_STATE_PARAMETERS_INPUT: i32 = 0;

    pub const FRAME_STATE_LOCALS_INPUT: i32 = 1;

    pub const FRAME_STATE_STACK_INPUT: i32 = 2;

    pub const FRAME_STATE_CONTEXT_INPUT: i32 = 3;

    pub const FRAME_STATE_FUNCTION_INPUT: i32 = 4;

    pub const FRAME_STATE_OUTER_STATE_INPUT: i32 = 5;

    /// Note: The parameters should be accessed through StateValuesAccess.
    #[inline]
    pub unsafe fn parameters(self) -> Ptr<Node> {
        let n = self.node().input_at(Self::FRAME_STATE_PARAMETERS_INPUT);
        rt::dcheck!(
            matches!(n.opcode(), IrOpcodeValue::StateValues)
                || matches!(n.opcode(), IrOpcodeValue::TypedStateValues)
                || matches!(n.opcode(), IrOpcodeValue::DeadValue)
        );
        n
    }

    #[inline]
    pub unsafe fn locals(self) -> Ptr<Node> {
        let n = self.node().input_at(Self::FRAME_STATE_LOCALS_INPUT);
        rt::dcheck!(
            matches!(n.opcode(), IrOpcodeValue::StateValues)
                || matches!(n.opcode(), IrOpcodeValue::TypedStateValues)
                || matches!(n.opcode(), IrOpcodeValue::DeadValue)
        );
        n
    }

    /// TODO(jgruber): Consider renaming this to the more meaningful
    /// 'accumulator'.
    #[inline]
    pub unsafe fn stack(self) -> Ptr<Node> { self.node().input_at(Self::FRAME_STATE_STACK_INPUT) }

    #[inline]
    pub unsafe fn context(self) -> Ptr<Node> { self.node().input_at(Self::FRAME_STATE_CONTEXT_INPUT) }

    #[inline]
    pub unsafe fn function(self) -> Ptr<Node> { self.node().input_at(Self::FRAME_STATE_FUNCTION_INPUT) }

    /// An outer frame state exists for inlined functions; otherwise it points at
    /// the start node. Could also be dead.
    #[inline]
    pub unsafe fn outer_frame_state(self) -> Ptr<Node> {
        let result = self.node().input_at(Self::FRAME_STATE_OUTER_STATE_INPUT);
        rt::dcheck!(
            matches!(result.opcode(), IrOpcodeValue::FrameState)
                || matches!(result.opcode(), IrOpcodeValue::Start)
                || matches!(result.opcode(), IrOpcodeValue::DeadValue)
        );
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartNode {
    pub base: CommonNodeWrapperBase,
}

rt::derives!(StartNode, base: CommonNodeWrapperBase);

impl StartNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::Start, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: CommonNodeWrapperBase::new(node) } }

    /// These outputs are in addition to formal parameters.
    pub const EXTRA_OUTPUT_COUNT: i32 = 4 + true as i32;

    /// Takes the formal parameter count of the current function (including
    /// receiver) and returns the number of value outputs of the start node.
    #[inline]
    pub unsafe fn output_arity_for_formal_parameter_count(argc: i32) -> i32 {
        let closure: i32 = 1;
        let new_target: i32 = 1;
        let arg_count: i32 = 1;
        let dispatch_handle: i32 = 1;
        let context: i32 = 1;
        const { assert!(1 + 1 + 1 + 1 + 1 == Self::EXTRA_OUTPUT_COUNT) };
        // Checking related linkage methods here since they rely on Start node
        // layout.
        rt::dcheck!(-1 == Linkage::JS_CALL_CLOSURE_PARAM_INDEX);
        rt::dcheck!(argc == Linkage::get_js_call_new_target_param_index(argc));
        rt::dcheck!(argc.wrapping_add(1) == Linkage::get_js_call_arg_count_param_index(argc));
        rt::dcheck!(argc.wrapping_add(2) == Linkage::get_js_call_dispatch_handle_param_index(argc));
        rt::dcheck!(argc.wrapping_add(3) == Linkage::get_js_call_context_param_index(argc));
        argc.wrapping_add(closure)
            .wrapping_add(new_target)
            .wrapping_add(arg_count)
            .wrapping_add(dispatch_handle)
            .wrapping_add(context)
    }

    #[inline]
    // DCHECK_GE(node()->op()->value_output_count(), EXTRA_OUTPUT_COUNT + kReceiverOutputCount);
    pub unsafe fn formal_parameter_count(self) -> i32 {
        self.node().op().value_output_count().wrapping_sub(Self::EXTRA_OUTPUT_COUNT)
    }

    /// Note these functions don't return the index of the Start output; instead
    /// they return the index assigned to the Parameter node.
    /// TODO(jgruber): Consider unifying the two.
    #[inline]
    pub unsafe fn new_target_parameter_index(self) -> i32 {
        Linkage::get_js_call_new_target_param_index(self.formal_parameter_count())
    }

    #[inline]
    pub unsafe fn arg_count_parameter_index(self) -> i32 {
        Linkage::get_js_call_arg_count_param_index(self.formal_parameter_count())
    }

    #[inline]
    pub unsafe fn context_parameter_index(self) -> i32 {
        Linkage::get_js_call_context_param_index(self.formal_parameter_count())
    }

    /// TODO(jgruber): Remove this function and use
    /// Linkage::get_js_call_context_param_index instead. This currently doesn't work
    /// because tests don't create valid Start nodes - for example, they may add
    /// only two context outputs (and not the closure, new target, argc). Once
    /// tests are fixed, remove this function.
    #[inline]
    pub unsafe fn context_parameter_index_maybe_non_standard_layout(self) -> i32 {
        // The context is always the last parameter to a JavaScript function, and
        // {Parameter} indices start at -1, so value outputs of {Start} look like
        // this: closure, receiver, param0, ..., paramN, context.
        //
        // TODO(jgruber): This function is called from spots that operate on
        // CSA/Torque graphs; Start node layout appears to be different there.
        // These should be unified to avoid confusion. Once done, enable this
        // DCHECK: DCHECK_EQ(LastOutputIndex(), context_output_index());
        self.node().op().value_output_count().wrapping_sub(2)
    }

    #[inline]
    pub unsafe fn last_parameter_index_maybe_non_standard_layout(self) -> i32 {
        self.context_parameter_index_maybe_non_standard_layout()
    }

    /// Unlike context_parameter_index_maybe_non_standard_layout above, these return
    /// output indices (and not the index assigned to a Parameter).
    #[inline]
    pub unsafe fn new_target_output_index(self) -> i32 {
        // Indices assigned to parameters are off-by-one (Parameters indices start
        // at -1). TODO(jgruber): Consider starting at 0.
        Linkage::get_js_call_new_target_param_index(self.formal_parameter_count()).wrapping_add(1)
    }

    #[inline]
    pub unsafe fn arg_count_output_index(self) -> i32 {
        // Indices assigned to parameters are off-by-one (Parameters indices start
        // at -1). TODO(jgruber): Consider starting at 0.
        Linkage::get_js_call_arg_count_param_index(self.formal_parameter_count()).wrapping_add(1)
    }

    #[inline]
    pub unsafe fn context_output_index(self) -> i32 {
        // Indices assigned to parameters are off-by-one (Parameters indices start
        // at -1). TODO(jgruber): Consider starting at 0.
        Linkage::get_js_call_context_param_index(self.formal_parameter_count()).wrapping_add(1)
    }
}

pub unsafe fn print_branch_hint(os: Ptr<ostream>, hint: BranchHint) -> Ptr<ostream> {
    match hint {
        BranchHint::None => print_str(os, c"None".p()),
        BranchHint::True => print_str(os, c"True".p()),
        BranchHint::False => print_str(os, c"False".p()),
    }
}

rt::forward!(Ptr<ostream> as OpShl<BranchHint>: op_shl(os: Self, hint: BranchHint) -> Self = print_branch_hint);

pub unsafe fn print_branch_semantics(os: Ptr<ostream>, semantics: BranchSemantics) -> Ptr<ostream> {
    match semantics {
        BranchSemantics::JS => print_str(os, c"JS".p()),
        BranchSemantics::Machine => print_str(os, c"Machine".p()),
        BranchSemantics::Unspecified => print_str(os, c"Unspecified".p()),
    }
}

pub unsafe fn print_trap_id(os: Ptr<ostream>, trap_id: TrapId) -> Ptr<ostream> {
    match trap_id {
        trap_id::TRAP_UNREACHABLE => return print_str(os, c"TrapUnreachable".p()),
        trap_id::TRAP_MEM_OUT_OF_BOUNDS => return print_str(os, c"TrapMemOutOfBounds".p()),
        trap_id::TRAP_UNALIGNED_ACCESS => return print_str(os, c"TrapUnalignedAccess".p()),
        trap_id::TRAP_DIV_BY_ZERO => return print_str(os, c"TrapDivByZero".p()),
        trap_id::TRAP_DIV_UNREPRESENTABLE => return print_str(os, c"TrapDivUnrepresentable".p()),
        trap_id::TRAP_REM_BY_ZERO => return print_str(os, c"TrapRemByZero".p()),
        trap_id::TRAP_FLOAT_UNREPRESENTABLE => return print_str(os, c"TrapFloatUnrepresentable".p()),
        trap_id::TRAP_NULL_FUNC => return print_str(os, c"TrapNullFunc".p()),
        trap_id::TRAP_FUNC_SIG_MISMATCH => return print_str(os, c"TrapFuncSigMismatch".p()),
        trap_id::TRAP_DATA_SEGMENT_OUT_OF_BOUNDS => return print_str(os, c"TrapDataSegmentOutOfBounds".p()),
        trap_id::TRAP_ELEMENT_SEGMENT_OUT_OF_BOUNDS => return print_str(os, c"TrapElementSegmentOutOfBounds".p()),
        trap_id::TRAP_TABLE_OUT_OF_BOUNDS => return print_str(os, c"TrapTableOutOfBounds".p()),
        trap_id::TRAP_RETHROW_NULL => return print_str(os, c"TrapRethrowNull".p()),
        trap_id::TRAP_NULL_DEREFERENCE => return print_str(os, c"TrapNullDereference".p()),
        trap_id::TRAP_ILLEGAL_CAST => return print_str(os, c"TrapIllegalCast".p()),
        trap_id::TRAP_ARRAY_OUT_OF_BOUNDS => return print_str(os, c"TrapArrayOutOfBounds".p()),
        trap_id::TRAP_ARRAY_TOO_LARGE => return print_str(os, c"TrapArrayTooLarge".p()),
        trap_id::TRAP_RESUME => return print_str(os, c"TrapResume".p()),
        trap_id::TRAP_SUSPEND => return print_str(os, c"TrapSuspend".p()),
        trap_id::TRAP_SWITCH => return print_str(os, c"TrapSwitch".p()),
        trap_id::TRAP_STRING_OFFSET_OUT_OF_BOUNDS => return print_str(os, c"TrapStringOffsetOutOfBounds".p()),
        _ => {}
    }
    unreachable!()
}

rt::forward!(Ptr<ostream> as OpShl<TrapId>: op_shl(os: Self, trap_id: TrapId) -> Self = print_trap_id);

// DCHECK(op->opcode() == IrOpcode::TrapIf || op->opcode() == IrOpcode::TrapUnless);
pub unsafe fn trap_id_of(op: Ptr<Operator>) -> TrapId { *op_parameter::<TrapId, OpEqualTo<i32>, OpHash<i32>>(op) }

pub unsafe fn eq(lhs: Ptr<BranchParameters>, rhs: Ptr<BranchParameters>) -> bool {
    lhs.semantics() == rhs.semantics() && lhs.hint() == rhs.hint()
}

rt::forward!(Ptr<BranchParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq);

pub unsafe fn hash_value_branch_parameters(p: Ptr<BranchParameters>) -> usize {
    hash_combine_with_2_args(p.semantics(), Ptr::to(&mut p.hint()))
}

rt::forward!(Ptr<BranchParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_branch_parameters);

pub unsafe fn print_branch_parameters(os: Ptr<ostream>, p: Ptr<BranchParameters>) -> Ptr<ostream> {
    print_branch_hint(print_str(print_branch_semantics(os, p.semantics()), c", ".p()), p.hint())
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<BranchParameters>>: op_shl(os: Self, p: Ptr<BranchParameters>) -> Self = print_branch_parameters);

// DCHECK_EQ(op->opcode(), IrOpcode::Branch);
pub unsafe fn branch_parameters_of(op: Ptr<Operator>) -> Ptr<BranchParameters> {
    op_parameter::<BranchParameters, OpEqualTo<BranchParameters>, OpHash<BranchParameters>>(op)
}

pub unsafe fn branch_hint_of(op: Ptr<Operator>) -> BranchHint {
    match IrOpcodeValue::try_from_raw(op.opcode() as u32) {
        Some(IrOpcodeValue::IfValue) => if_value_parameters_of(op).hint(),
        Some(IrOpcodeValue::IfDefault) => *op_parameter::<BranchHint, OpEqualTo<BranchHint>, OpHash<BranchHint>>(op),
        // TODO(nicohartmann@): Should remove all uses of branch_hint_of for branches
        // and replace with branch_parameters_of.
        Some(IrOpcodeValue::Branch) => branch_parameters_of(op).hint(),
        _ => unreachable!(),
    }
}

pub unsafe fn eq_assert_parameters(lhs: Ptr<AssertParameters>, rhs: Ptr<AssertParameters>) -> bool {
    lhs.semantics() == rhs.semantics()
        && strcmp(lhs.condition_string().raw(), rhs.condition_string().raw()) == 0
        && strcmp(lhs.file().raw(), rhs.file().raw()) == 0
        && lhs.line() == rhs.line()
}

rt::forward!(Ptr<AssertParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_assert_parameters);

pub unsafe fn hash_value_assert_parameters(p: Ptr<AssertParameters>) -> usize {
    hash_combine_with_4_args::<_, _, _, _, Ptr<usize>, Ptr<usize>>(
        p.semantics(),
        Ptr::to(&mut hash_range(p.condition_string(), p.condition_string().add(rt::strlen(p.condition_string())))),
        Ptr::to(&mut hash_range(p.file(), p.file().add(rt::strlen(p.file())))),
        Ptr::to(&mut p.line()),
    )
}

rt::forward!(Ptr<AssertParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_assert_parameters);

pub unsafe fn print_assert_parameters(os: Ptr<ostream>, p: Ptr<AssertParameters>) -> Ptr<ostream> {
    print_str(
        print_str(
            print_str(
                print_str(print_str(print_branch_semantics(os, p.semantics()), c", ".p()), p.condition_string()),
                c", ".p(),
            ),
            p.file(),
        ),
        c", ".p(),
    )
    .shl_i32(p.line())
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<AssertParameters>>: op_shl(os: Self, p: Ptr<AssertParameters>) -> Self = print_assert_parameters);

// DCHECK_EQ(op->opcode(), IrOpcode::Assert);
pub unsafe fn assert_parameters_of(op: Ptr<Operator>) -> Ptr<AssertParameters> {
    op_parameter::<AssertParameters, OpEqualTo<AssertParameters>, OpHash<AssertParameters>>(op)
}

/// Helper function for return nodes, because returns have a hidden value input.
pub unsafe fn value_input_count_of_return(op: Ptr<Operator>) -> i32 {
    rt::dcheck!(IrOpcodeValue::Return as i32 == op.opcode() as i32);
    // Return nodes have a hidden input at index 0 which we ignore in the value
    // input count.
    op.value_input_count().wrapping_sub(1)
}

pub unsafe fn eq_deoptimize_parameters(lhs: DeoptimizeParameters, rhs: DeoptimizeParameters) -> bool {
    lhs.reason() == rhs.reason() && feedback_source::eq(*lhs.feedback(), *rhs.feedback())
}

rt::forward!(DeoptimizeParameters as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_deoptimize_parameters);

pub unsafe fn ne(lhs: DeoptimizeParameters, rhs: DeoptimizeParameters) -> bool { !eq_deoptimize_parameters(lhs, rhs) }

pub unsafe fn hash_value_deoptimize_parameters(p: DeoptimizeParameters) -> usize {
    let feedback_hash = rt::room!(FeedbackSourceHash);
    hash_combine_with_2_args(p.reason(), Ptr::to(&mut feedback_hash.call(p.feedback())))
}

rt::forward!(DeoptimizeParameters as HashValueWithTransition: hash_value(p: Self) -> usize = hash_value_deoptimize_parameters);

pub unsafe fn print_deoptimize_parameters(os: Ptr<ostream>, p: DeoptimizeParameters) -> Ptr<ostream> {
    print_feedback_source(print_str(print_deoptimize_reason(os, p.reason()), c", ".p()), p.feedback())
}

rt::forward!(Ptr<ostream> as OpShl<DeoptimizeParameters>: op_shl(os: Self, p: DeoptimizeParameters) -> Self = print_deoptimize_parameters);

// DCHECK(op->opcode() == IrOpcode::Deoptimize || op->opcode() == IrOpcode::DeoptimizeIf || op->opcode() ==
//     IrOpcode::DeoptimizeUnless);
pub unsafe fn deoptimize_parameters_of(op: Ptr<Operator>) -> Ptr<DeoptimizeParameters> {
    op_parameter::<DeoptimizeParameters, OpEqualTo<DeoptimizeParameters>, OpHash<DeoptimizeParameters>>(op)
}

pub unsafe fn eq_select_parameters(lhs: Ptr<SelectParameters>, rhs: Ptr<SelectParameters>) -> bool {
    lhs.representation() == rhs.representation() && lhs.hint() == rhs.hint() && lhs.semantics() == rhs.semantics()
}

rt::forward!(Ptr<SelectParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_select_parameters);

pub unsafe fn ne_select_parameters(lhs: Ptr<SelectParameters>, rhs: Ptr<SelectParameters>) -> bool {
    !eq_select_parameters(lhs, rhs)
}

pub unsafe fn hash_value_select_parameters(p: Ptr<SelectParameters>) -> usize {
    hash_combine_with_3_args_2(p.representation(), p.hint(), p.semantics())
}

rt::forward!(Ptr<SelectParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_select_parameters);

pub unsafe fn print_select_parameters(os: Ptr<ostream>, p: Ptr<SelectParameters>) -> Ptr<ostream> {
    print_branch_semantics(
        print_str(
            print_branch_hint(print_str(print_machine_representation(os, p.representation()), c", ".p()), p.hint()),
            c", ".p(),
        ),
        p.semantics(),
    )
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<SelectParameters>>: op_shl(os: Self, p: Ptr<SelectParameters>) -> Self = print_select_parameters);

// DCHECK_EQ(IrOpcode::Select, op->opcode());
pub unsafe fn select_parameters_of(op: Ptr<Operator>) -> Ptr<SelectParameters> {
    op_parameter::<SelectParameters, OpEqualTo<SelectParameters>, OpHash<SelectParameters>>(op)
}

// DCHECK(op->opcode() == IrOpcode::Call || op->opcode() == IrOpcode::TailCall);
pub unsafe fn call_descriptor_of(op: Ptr<Operator>) -> Ptr<CallDescriptor> {
    *op_parameter::<Ptr<CallDescriptor>, OpEqualTo<Ptr<CallDescriptor>>, OpHash<Ptr<CallDescriptor>>>(op)
}

// DCHECK_EQ(IrOpcode::Projection, op->opcode());
pub unsafe fn projection_index_of(op: Ptr<Operator>) -> usize {
    *op_parameter::<usize, OpEqualTo<usize>, OpHash<usize>>(op)
}

// DCHECK_EQ(IrOpcode::Phi, op->opcode());
pub unsafe fn phi_representation_of(op: Ptr<Operator>) -> MachineRepresentation {
    *op_parameter::<MachineRepresentation, OpEqualTo<MachineRepresentation>, OpHash<MachineRepresentation>>(op)
}

// DCHECK_EQ(IrOpcode::LoopExitValue, op->opcode());
pub unsafe fn loop_exit_value_representation_of(op: Ptr<Operator>) -> MachineRepresentation {
    *op_parameter::<MachineRepresentation, OpEqualTo<MachineRepresentation>, OpHash<MachineRepresentation>>(op)
}

// DCHECK_EQ(IrOpcode::Parameter, op->opcode());
pub unsafe fn parameter_index_of(op: Ptr<Operator>) -> i32 {
    op_parameter::<ParameterInfo, OpEqualTo<ParameterInfo>, OpHash<ParameterInfo>>(op).index()
}

// DCHECK_EQ(IrOpcode::Parameter, op->opcode());
pub unsafe fn parameter_info_of(op: Ptr<Operator>) -> Ptr<ParameterInfo> {
    op_parameter::<ParameterInfo, OpEqualTo<ParameterInfo>, OpHash<ParameterInfo>>(op)
}

pub unsafe fn eq_parameter_info(lhs: Ptr<ParameterInfo>, rhs: Ptr<ParameterInfo>) -> bool { lhs.index() == rhs.index() }

rt::forward!(Ptr<ParameterInfo> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_parameter_info);

pub unsafe fn ne_parameter_info(lhs: Ptr<ParameterInfo>, rhs: Ptr<ParameterInfo>) -> bool {
    !eq_parameter_info(lhs, rhs)
}

pub unsafe fn hash_value_parameter_info(p: Ptr<ParameterInfo>) -> usize { p.index() as usize }

rt::forward!(Ptr<ParameterInfo> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_parameter_info);

pub unsafe fn print_parameter_info(os: Ptr<ostream>, i: Ptr<ParameterInfo>) -> Ptr<ostream> {
    os.shl_i32(i.index());
    if !i.debug_name().is_null() {
        print_str(print_str(os, c", debug name: ".p()), i.debug_name());
    }
    os
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<ParameterInfo>>: op_shl(os: Self, i: Ptr<ParameterInfo>) -> Self = print_parameter_info);

pub unsafe fn print_object_state_info(os: Ptr<ostream>, i: Ptr<ObjectStateInfo>) -> Ptr<ostream> {
    print_str(print_str(os, c"id:".p()).shl_u32(i.object_id()), c", size:".p()).shl_i32(i.size())
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<ObjectStateInfo>>: op_shl(os: Self, i: Ptr<ObjectStateInfo>) -> Self = print_object_state_info);

pub unsafe fn hash_value_object_state_info(p: Ptr<ObjectStateInfo>) -> usize {
    hash_combine(p.object_id(), Ptr::to(&mut p.size()))
}

rt::forward!(Ptr<ObjectStateInfo> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_object_state_info);

pub unsafe fn print_typed_object_state_info(os: Ptr<ostream>, i: Ptr<TypedObjectStateInfo>) -> Ptr<ostream> {
    print_machine_type(print_str(print_str(os, c"id:".p()).shl_u32(i.object_id()), c", ".p()), i.machine_types())
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<TypedObjectStateInfo>>: op_shl(os: Self, i: Ptr<TypedObjectStateInfo>) -> Self = print_typed_object_state_info);

pub unsafe fn hash_value_typed_object_state_info(p: Ptr<TypedObjectStateInfo>) -> usize {
    hash_combine_with_2_args(p.object_id(), Ptr::to(&mut p.machine_types()))
}

rt::forward!(Ptr<TypedObjectStateInfo> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_typed_object_state_info);

pub unsafe fn eq_relocatable_ptr_constant_info(
    lhs: Ptr<RelocatablePtrConstantInfo>,
    rhs: Ptr<RelocatablePtrConstantInfo>,
) -> bool {
    lhs.rmode() == rhs.rmode() && lhs.value() == rhs.value() && lhs.type_() == rhs.type_()
}

rt::forward!(Ptr<RelocatablePtrConstantInfo> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_relocatable_ptr_constant_info);

pub unsafe fn ne_relocatable_ptr_constant_info(
    lhs: Ptr<RelocatablePtrConstantInfo>,
    rhs: Ptr<RelocatablePtrConstantInfo>,
) -> bool {
    !eq_relocatable_ptr_constant_info(lhs, rhs)
}

pub unsafe fn hash_value_relocatable_ptr_constant_info(p: Ptr<RelocatablePtrConstantInfo>) -> usize {
    hash_combine_with_3_args(p.value(), Ptr::to(&mut (p.rmode() as i8)), Ptr::to(&mut p.type_()))
}

rt::forward!(Ptr<RelocatablePtrConstantInfo> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_relocatable_ptr_constant_info);

pub unsafe fn print_relocatable_ptr_constant_info(
    os: Ptr<ostream>,
    p: Ptr<RelocatablePtrConstantInfo>,
) -> Ptr<ostream> {
    print_str(print_str(os.shl_isize(p.value()), c", ".p()).shl_i32(p.rmode() as i32), c", ".p())
        .shl_i32(p.type_() as i32)
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<RelocatablePtrConstantInfo>>: op_shl(os: Self, p: Ptr<RelocatablePtrConstantInfo>) -> Self = print_relocatable_ptr_constant_info);

impl InputIterator {
    pub unsafe fn construct(&self, bit_mask: u32, parent: Ptr<Node>) {
        self.m().bit_mask = bit_mask;
        self.m().parent = parent;
        self.m().real_index = 0;
    }

    /// Advance the iterator to the next sparse input. Only valid if the iterator
    /// has not reached the end.
    pub unsafe fn advance(&self) {
        rt::dcheck!(!self.is_end());
        if self.is_real() {
            self.m().real_index = self.real_index.wrapping_add(1);
        }
        self.m().bit_mask >>= 1;
    }

    /// Advance to the next real value or the end. Only valid if the iterator is
    /// not dense. Returns the number of empty values that were skipped. This can
    /// return 0 and in that case, it does not advance.
    pub unsafe fn advance_to_next_real_or_end(&self) -> usize {
        rt::dcheck!(self.bit_mask != SparseInputMask::DENSE_BIT_MASK);
        let count = count_trailing_zeros_u32(self.bit_mask) as usize;
        self.m().bit_mask = self.bit_mask.wrapping_shr(count as u32);
        rt::dcheck!(self.is_real() || self.is_end());
        count
    }

    /// Get the current sparse input's real node value. Only valid if the
    /// current sparse input is real.
    // DCHECK(is_real());
    pub unsafe fn get_real(&self) -> Ptr<Node> { self.parent.input_at(self.real_index) }

    /// True if the current sparse input is a real input node.
    pub unsafe fn is_real(&self) -> bool {
        self.bit_mask == SparseInputMask::DENSE_BIT_MASK || (self.bit_mask & SparseInputMask::ENTRY_MASK) != 0
    }

    /// True if the iterator has reached the end of the sparse inputs.
    pub unsafe fn is_end(&self) -> bool {
        self.bit_mask == SparseInputMask::END_MARKER
            || (self.bit_mask == SparseInputMask::DENSE_BIT_MASK && self.real_index >= self.parent.input_count())
    }
}

impl SparseInputMask {
    /// Counts how many real values are in the sparse array. Only valid for
    /// non-dense masks.
    // DCHECK(!is_dense());
    pub unsafe fn count_real(&self) -> i32 {
        count_population_u32(self.bit_mask).wrapping_sub(count_population_u32(Self::END_MARKER)) as i32
    }

    /// Returns an iterator over the sparse inputs of {node}.
    pub unsafe fn iterate_over_inputs(&self, node: Ptr<Node>) -> InputIterator {
        rt::dcheck!(self.is_dense() || self.count_real() == node.input_count());
        rt::local!(v = InputIterator::construct(self.bit_mask, node));
        *v
    }
}

pub unsafe fn eq_sparse_input_mask(lhs: Ptr<SparseInputMask>, rhs: Ptr<SparseInputMask>) -> bool {
    lhs.mask() == rhs.mask()
}

rt::forward!(Ptr<SparseInputMask> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_sparse_input_mask);

pub unsafe fn ne_sparse_input_mask(lhs: Ptr<SparseInputMask>, rhs: Ptr<SparseInputMask>) -> bool {
    !eq_sparse_input_mask(lhs, rhs)
}

pub unsafe fn hash_value_sparse_input_mask(p: Ptr<SparseInputMask>) -> usize { hash_value_u32(p.mask()) }

rt::forward!(Ptr<SparseInputMask> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_sparse_input_mask);

pub unsafe fn print_sparse_input_mask(os: Ptr<ostream>, p: Ptr<SparseInputMask>) -> Ptr<ostream> {
    if p.is_dense() {
        print_str(os, c"dense".p())
    } else {
        let mut mask = p.mask();
        rt::dcheck!(mask != SparseInputMask::DENSE_BIT_MASK);
        print_str(os, c"sparse:".p());
        while mask != SparseInputMask::END_MARKER {
            if (mask & SparseInputMask::ENTRY_MASK) != 0 {
                print_str(os, c"^".p());
            } else {
                print_str(os, c".".p());
            }
            mask >>= 1;
        }
        os
    }
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<SparseInputMask>>: op_shl(os: Self, p: Ptr<SparseInputMask>) -> Self = print_sparse_input_mask);

pub unsafe fn eq_typed_state_value_info(lhs: Ptr<TypedStateValueInfo>, rhs: Ptr<TypedStateValueInfo>) -> bool {
    lhs.machine_types() == rhs.machine_types()
        && eq_sparse_input_mask(Ptr::to(&mut lhs.sparse_input_mask()), Ptr::to(&mut rhs.sparse_input_mask()))
}

rt::forward!(Ptr<TypedStateValueInfo> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_typed_state_value_info);

pub unsafe fn ne_typed_state_value_info(lhs: Ptr<TypedStateValueInfo>, rhs: Ptr<TypedStateValueInfo>) -> bool {
    !eq_typed_state_value_info(lhs, rhs)
}

pub unsafe fn hash_value_typed_state_value_info(p: Ptr<TypedStateValueInfo>) -> usize {
    hash_combine_with_2_args_2::<_, SparseInputMask, _, Ptr<SparseInputMask>>(
        p.machine_types(),
        Ptr::to(&mut p.sparse_input_mask()),
    )
}

rt::forward!(Ptr<TypedStateValueInfo> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_typed_state_value_info);

pub unsafe fn print_typed_state_value_info(os: Ptr<ostream>, p: Ptr<TypedStateValueInfo>) -> Ptr<ostream> {
    print_sparse_input_mask(
        print_str(print_machine_type(os, p.machine_types()), c", ".p()),
        Ptr::to(&mut p.sparse_input_mask()),
    )
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<TypedStateValueInfo>>: op_shl(os: Self, p: Ptr<TypedStateValueInfo>) -> Self = print_typed_state_value_info);

pub unsafe fn hash_value_region_observability(observability: RegionObservability) -> usize { observability as usize }

rt::forward!(RegionObservability as HashValueWithId: hash_value(observability: Self) -> usize = hash_value_region_observability);

pub unsafe fn print_region_observability(os: Ptr<ostream>, observability: RegionObservability) -> Ptr<ostream> {
    match observability {
        RegionObservability::Observable => print_str(os, c"observable".p()),
        RegionObservability::NotObservable => print_str(os, c"not-observable".p()),
    }
}

rt::forward!(Ptr<ostream> as OpShl<RegionObservability>: op_shl(os: Self, observability: RegionObservability) -> Self = print_region_observability);

// DCHECK_EQ(IrOpcode::BeginRegion, op->opcode());
pub unsafe fn region_observability_of(op: Ptr<Operator>) -> RegionObservability {
    *op_parameter::<RegionObservability, OpEqualTo<RegionObservability>, OpHash<RegionObservability>>(op)
}

// DCHECK_EQ(IrOpcode::TypeGuard, op->opcode());
pub unsafe fn type_guard_type_of(op: Ptr<Operator>) -> Type { *op_parameter::<Type, OpEqualTo<Type>, OpHash<Type>>(op) }

pub unsafe fn print_machine_type(os: Ptr<ostream>, types: Ptr<ZoneVector<MachineType>>) -> Ptr<ostream> {
    // Print all the MachineTypes, separated by commas.
    let mut first = true;
    for elem in rt::values(types.begin(), types.end()) {
        if !first {
            print_str(os, c", ".p());
        }
        first = false;
        machine_type::print_machine_type(os, elem);
    }
    os
}

// DCHECK_EQ(IrOpcode::OsrValue, op->opcode());
pub unsafe fn osr_value_index_of(op: Ptr<Operator>) -> i32 { *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(op) }

pub unsafe fn sparse_input_mask_of(op: Ptr<Operator>) -> SparseInputMask {
    rt::dcheck!(
        op.opcode() as i32 == IrOpcodeValue::StateValues as i32
            || op.opcode() as i32 == IrOpcodeValue::TypedStateValues as i32
    );
    if op.opcode() as i32 == IrOpcodeValue::TypedStateValues as i32 {
        return op_parameter::<TypedStateValueInfo, OpEqualTo<TypedStateValueInfo>, OpHash<TypedStateValueInfo>>(op)
            .sparse_input_mask();
    }
    *op_parameter::<SparseInputMask, OpEqualTo<SparseInputMask>, OpHash<SparseInputMask>>(op)
}

pub unsafe fn machine_types_of(op: Ptr<Operator>) -> Ptr<ZoneVector<MachineType>> {
    rt::dcheck!(
        op.opcode() as i32 == IrOpcodeValue::TypedObjectState as i32
            || op.opcode() as i32 == IrOpcodeValue::TypedStateValues as i32
    );
    if op.opcode() as i32 == IrOpcodeValue::TypedStateValues as i32 {
        return op_parameter::<TypedStateValueInfo, OpEqualTo<TypedStateValueInfo>, OpHash<TypedStateValueInfo>>(op)
            .machine_types();
    }
    op_parameter::<TypedObjectStateInfo, OpEqualTo<TypedObjectStateInfo>, OpHash<TypedObjectStateInfo>>(op)
        .machine_types()
}

pub unsafe fn eq_if_value_parameters(l: Ptr<IfValueParameters>, r: Ptr<IfValueParameters>) -> bool {
    l.value() == r.value() && l.comparison_order() == r.comparison_order() && l.hint() == r.hint()
}

rt::forward!(Ptr<IfValueParameters> as EqWithLhs: eq(l: Self, r: Self) -> bool = eq_if_value_parameters);

pub unsafe fn hash_value_if_value_parameters(p: Ptr<IfValueParameters>) -> usize {
    hash_combine_i32(p.value(), Ptr::to(&mut p.comparison_order()), Ptr::to(&mut p.hint()))
}

rt::forward!(Ptr<IfValueParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_if_value_parameters);

pub unsafe fn print_if_value_parameters(out: Ptr<ostream>, p: Ptr<IfValueParameters>) -> Ptr<ostream> {
    print_str(
        print_branch_hint(
            print_str(print_str(out.shl_i32(p.value()), c" (order ".p()).shl_i32(p.comparison_order()), c", hint ".p()),
            p.hint(),
        ),
        c")".p(),
    );
    out
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<IfValueParameters>>: op_shl(out: Self, p: Ptr<IfValueParameters>) -> Self = print_if_value_parameters);

// DCHECK(op->opcode() == IrOpcode::IfValue);
pub unsafe fn if_value_parameters_of(op: Ptr<Operator>) -> Ptr<IfValueParameters> {
    op_parameter::<IfValueParameters, OpEqualTo<IfValueParameters>, OpHash<IfValueParameters>>(op)
}

pub unsafe fn eq_sl_verifier_hint_parameters(
    p1: Ptr<SLVerifierHintParameters>,
    p2: Ptr<SLVerifierHintParameters>,
) -> bool {
    p1.semantics() == p2.semantics() && eq_type(p1.override_output_type(), p2.override_output_type())
}

rt::forward!(Ptr<SLVerifierHintParameters> as EqWithLhs: eq(p1: Self, p2: Self) -> bool = eq_sl_verifier_hint_parameters);

pub unsafe fn hash_value_sl_verifier_hint_parameters(p: Ptr<SLVerifierHintParameters>) -> usize {
    hash_combine_with_2_args::<_, usize, _>(
        p.semantics(),
        Ptr::to(&mut if p.override_output_type().to_bool() {
            turbofan_types::hash_value(*(*p.override_output_type()).deref())
        } else {
            0
        }),
    )
}

rt::forward!(Ptr<SLVerifierHintParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_sl_verifier_hint_parameters);

pub unsafe fn print_sl_verifier_hint_parameters(out: Ptr<ostream>, p: Ptr<SLVerifierHintParameters>) -> Ptr<ostream> {
    if !p.semantics().is_null() {
        p.semantics().print_to(out, PrintVerbosity::Verbose);
    } else {
        print_str(out, c"nullptr".p());
    }
    let t = p.override_output_type();
    if t.to_bool() {
        print_str(out, c", ".p());
        t.print_to(out);
    } else {
        print_str(out, c", nullopt".p());
    }
    out
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<SLVerifierHintParameters>>: op_shl(out: Self, p: Ptr<SLVerifierHintParameters>) -> Self = print_sl_verifier_hint_parameters);

// DCHECK_EQ(op->opcode(), IrOpcode::SLVerifierHint);
pub unsafe fn sl_verifier_hint_parameters_of(op: Ptr<Operator>) -> Ptr<SLVerifierHintParameters> {
    op_parameter::<SLVerifierHintParameters, OpEqualTo<SLVerifierHintParameters>, OpHash<SLVerifierHintParameters>>(op)
}

pub unsafe fn eq_exit_machine_graph_parameters(
    lhs: Ptr<ExitMachineGraphParameters>,
    rhs: Ptr<ExitMachineGraphParameters>,
) -> bool {
    lhs.output_representation() == rhs.output_representation() && lhs.output_type().equals(*rhs.output_type())
}

rt::forward!(Ptr<ExitMachineGraphParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_exit_machine_graph_parameters);

pub unsafe fn hash_value_exit_machine_graph_parameters(p: Ptr<ExitMachineGraphParameters>) -> usize {
    hash_combine_with_2_args_2(p.output_representation(), *p.output_type())
}

rt::forward!(Ptr<ExitMachineGraphParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_exit_machine_graph_parameters);

pub unsafe fn print_exit_machine_graph_parameters(
    os: Ptr<ostream>,
    p: Ptr<ExitMachineGraphParameters>,
) -> Ptr<ostream> {
    print_type(print_str(print_machine_representation(os, p.output_representation()), c", ".p()), *p.output_type())
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<ExitMachineGraphParameters>>: op_shl(os: Self, p: Ptr<ExitMachineGraphParameters>) -> Self = print_exit_machine_graph_parameters);

// DCHECK_EQ(op->opcode(), IrOpcode::ExitMachineGraph);
pub unsafe fn exit_machine_graph_parameters_of(op: Ptr<Operator>) -> Ptr<ExitMachineGraphParameters> {
    op_parameter::<ExitMachineGraphParameters, OpEqualTo<ExitMachineGraphParameters>, OpHash<ExitMachineGraphParameters>>(
        op,
    )
}

pub unsafe fn hash_value_load_trusted_pointer_parameters(params: Ptr<LoadTrustedPointerParameters>) -> usize {
    hash_combine_i32_i32(params.offset, params.tag.p())
}

rt::forward!(Ptr<LoadTrustedPointerParameters> as HashValueWithValue: hash_value(params: Self) -> usize = hash_value_load_trusted_pointer_parameters);

pub unsafe fn print_load_trusted_pointer_parameters(
    os: Ptr<ostream>,
    params: LoadTrustedPointerParameters,
) -> Ptr<ostream> {
    print_str(
        print_str(print_str(os, c"offset=".p()).shl_i32(params.offset), c", tag.first=".p()).shl_u16(params.tag.first),
        c", tag.last=".p(),
    )
    .shl_u16(params.tag.last)
}

rt::forward!(Ptr<ostream> as OpShl<LoadTrustedPointerParameters>: op_shl(os: Self, params: LoadTrustedPointerParameters) -> Self = print_load_trusted_pointer_parameters);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadTrustedPointerOperator {
    pub base: Operator1<LoadTrustedPointerParameters>,
}

rt::derives!(LoadTrustedPointerOperator, base: Operator1<LoadTrustedPointerParameters>);

impl LoadTrustedPointerOperator {
    #[inline]
    pub unsafe fn destroy(&self) { <Operator1<LoadTrustedPointerParameters>>::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, offset: i32, tag: CppHeapPointerTagRange) {
        <Operator1<LoadTrustedPointerParameters>>::construct_load_trusted_pointer_parameters(
            self,
            IrOpcodeValue::LoadTrustedPointer as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            c"LoadTrustedPointer".p(),
            1,
            1,
            1,
            1,
            1,
            0,
            LoadTrustedPointerParameters { offset, tag },
        );
        self.m().vptr = Ptr::new(rt::table!(LOAD_TRUSTED_POINTER_OPERATOR_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadTrustedPointerOperatorVtable {
    pub destroy: unsafe fn(*mut LoadTrustedPointerOperator),
    pub delete: unsafe fn(*mut LoadTrustedPointerOperator),
    pub equals: unsafe fn(*const LoadTrustedPointerOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const LoadTrustedPointerOperator) -> usize,
    pub print_to_impl: unsafe fn(*const LoadTrustedPointerOperator, *mut ostream, i32),
    pub print_parameter: unsafe fn(*const LoadTrustedPointerOperator, *mut ostream, i32),
}

pub static LOAD_TRUSTED_POINTER_OPERATOR_VTABLE: rt::Const<(rt::VTable<LoadTrustedPointerOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoadTrustedPointerOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<LoadTrustedPointerOperator>());
            },
            equals: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Operator1<LoadTrustedPointerParameters>).equals(Ptr::new(p1))
            },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<LoadTrustedPointerParameters>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<LoadTrustedPointerParameters>)
                    .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<LoadTrustedPointerParameters>)
                    .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

impl CommonOperatorBuilder {
    pub unsafe fn load_trusted_pointer(&self, offset: i32, tag: CppHeapPointerTagRange) -> Ptr<Operator> {
        self.zone.make_load_trusted_pointer_operator(offset, tag).cast()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache {
    pub plug_operator: PlugOperator,
    pub dead_operator: DeadOperator,
    pub unreachable_operator: UnreachableOperator,
    pub if_true_operator: IfTrueOperator,
    pub if_false_operator: IfFalseOperator,
    pub if_success_operator: IfSuccessOperator,
    pub if_exception_operator: IfExceptionOperator,
    pub throw_operator: ThrowOperator,
    pub terminate_operator: TerminateOperator,
    pub loop_exit_operator: LoopExitOperator,
    pub loop_exit_effect_operator: LoopExitEffectOperator,
    pub checkpoint_operator: CheckpointOperator,
    pub finish_region_operator: FinishRegionOperator,
    pub retain_operator: RetainOperator,
    pub end1_operator: EndOperator<1>,
    pub end2_operator: EndOperator<2>,
    pub end3_operator: EndOperator<3>,
    pub end4_operator: EndOperator<4>,
    pub end5_operator: EndOperator<5>,
    pub end6_operator: EndOperator<6>,
    pub end7_operator: EndOperator<7>,
    pub end8_operator: EndOperator<8>,
    pub return1_operator: ReturnOperator<1>,
    pub return2_operator: ReturnOperator<2>,
    pub return3_operator: ReturnOperator<3>,
    pub return4_operator: ReturnOperator<4>,
    pub branch_js_none_operator: BranchOperator<{ BranchSemantics::JS as i32 }, { BranchHint::None as u8 }>,
    pub branch_js_true_operator: BranchOperator<{ BranchSemantics::JS as i32 }, { BranchHint::True as u8 }>,
    pub branch_js_false_operator: BranchOperator<{ BranchSemantics::JS as i32 }, { BranchHint::False as u8 }>,
    pub branch_machine_none_operator: BranchOperator<{ BranchSemantics::Machine as i32 }, { BranchHint::None as u8 }>,
    pub branch_machine_true_operator: BranchOperator<{ BranchSemantics::Machine as i32 }, { BranchHint::True as u8 }>,
    pub branch_machine_false_operator: BranchOperator<{ BranchSemantics::Machine as i32 }, { BranchHint::False as u8 }>,
    pub branch_unspecified_none_operator:
        BranchOperator<{ BranchSemantics::Unspecified as i32 }, { BranchHint::None as u8 }>,
    pub branch_unspecified_true_operator:
        BranchOperator<{ BranchSemantics::Unspecified as i32 }, { BranchHint::True as u8 }>,
    pub branch_unspecified_false_operator:
        BranchOperator<{ BranchSemantics::Unspecified as i32 }, { BranchHint::False as u8 }>,
    pub effect_phi1_operator: EffectPhiOperator<1>,
    pub effect_phi2_operator: EffectPhiOperator<2>,
    pub effect_phi3_operator: EffectPhiOperator<3>,
    pub effect_phi4_operator: EffectPhiOperator<4>,
    pub effect_phi5_operator: EffectPhiOperator<5>,
    pub effect_phi6_operator: EffectPhiOperator<6>,
    pub begin_region_observable_operator: BeginRegionOperator<{ RegionObservability::Observable as u8 }>,
    pub begin_region_not_observable_operator: BeginRegionOperator<{ RegionObservability::NotObservable as u8 }>,
    pub loop1_operator: LoopOperator<1>,
    pub loop2_operator: LoopOperator<2>,
    pub merge1_operator: MergeOperator<1>,
    pub merge2_operator: MergeOperator<2>,
    pub merge3_operator: MergeOperator<3>,
    pub merge4_operator: MergeOperator<4>,
    pub merge5_operator: MergeOperator<5>,
    pub merge6_operator: MergeOperator<6>,
    pub merge7_operator: MergeOperator<7>,
    pub merge8_operator: MergeOperator<8>,
    pub loop_exit_valuek_tagged_operator: LoopExitValueOperator,
    pub deoptimize_minus_zero_operator: DeoptimizeOperator<{ DeoptimizeReason::MinusZero as u8 }>,
    pub deoptimize_wrong_map_operator: DeoptimizeOperator<{ DeoptimizeReason::WrongMap as u8 }>,
    pub deoptimize_insufficient_type_feedback_for_generic_keyed_access_operator:
        DeoptimizeOperator<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess as u8 }>,
    pub deoptimize_insufficient_type_feedback_for_generic_named_access_operator:
        DeoptimizeOperator<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess as u8 }>,
    pub deoptimize_if_division_by_zero_operator: DeoptimizeIfOperator<{ DeoptimizeReason::DivisionByZero as u8 }>,
    pub deoptimize_if_hole_operator: DeoptimizeIfOperator<{ DeoptimizeReason::Hole as u8 }>,
    pub deoptimize_if_minus_zero_operator: DeoptimizeIfOperator<{ DeoptimizeReason::MinusZero as u8 }>,
    pub deoptimize_if_overflow_operator: DeoptimizeIfOperator<{ DeoptimizeReason::Overflow as u8 }>,
    pub deoptimize_if_smi_operator: DeoptimizeIfOperator<{ DeoptimizeReason::Smi as u8 }>,
    pub deoptimize_unless_lost_precision_operator: DeoptimizeUnlessOperator<{ DeoptimizeReason::LostPrecision as u8 }>,
    pub deoptimize_unless_lost_precision_or_nan_operator:
        DeoptimizeUnlessOperator<{ DeoptimizeReason::LostPrecisionOrNaN as u8 }>,
    pub deoptimize_unless_not_a_heap_number_operator:
        DeoptimizeUnlessOperator<{ DeoptimizeReason::NotAHeapNumber as u8 }>,
    pub deoptimize_unless_not_a_number_or_oddball_operator:
        DeoptimizeUnlessOperator<{ DeoptimizeReason::NotANumberOrOddball as u8 }>,
    pub deoptimize_unless_not_a_smi_operator: DeoptimizeUnlessOperator<{ DeoptimizeReason::NotASmi as u8 }>,
    pub deoptimize_unless_out_of_bounds_operator: DeoptimizeUnlessOperator<{ DeoptimizeReason::OutOfBounds as u8 }>,
    pub deoptimize_unless_wrong_instance_type_operator:
        DeoptimizeUnlessOperator<{ DeoptimizeReason::WrongInstanceType as u8 }>,
    pub deoptimize_unless_wrong_map_operator: DeoptimizeUnlessOperator<{ DeoptimizeReason::WrongMap as u8 }>,
    pub trap_if_trap_div_unrepresentable_operator_with_frame_state:
        TrapIfOperator<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true>,
    pub trap_if_trap_float_unrepresentable_operator_with_frame_state:
        TrapIfOperator<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true>,
    pub trap_if_trap_div_unrepresentable_operator_without_frame_state:
        TrapIfOperator<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false>,
    pub trap_if_trap_float_unrepresentable_operator_without_frame_state:
        TrapIfOperator<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false>,
    pub trap_unless_trap_unreachable_operator_with_frame_state: TrapUnlessOperator<{ trap_id::TRAP_UNREACHABLE }, true>,
    pub trap_unless_trap_mem_out_of_bounds_operator_with_frame_state:
        TrapUnlessOperator<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, true>,
    pub trap_unless_trap_div_by_zero_operator_with_frame_state: TrapUnlessOperator<{ trap_id::TRAP_DIV_BY_ZERO }, true>,
    pub trap_unless_trap_div_unrepresentable_operator_with_frame_state:
        TrapUnlessOperator<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true>,
    pub trap_unless_trap_rem_by_zero_operator_with_frame_state: TrapUnlessOperator<{ trap_id::TRAP_REM_BY_ZERO }, true>,
    pub trap_unless_trap_float_unrepresentable_operator_with_frame_state:
        TrapUnlessOperator<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true>,
    pub trap_unless_trap_table_out_of_bounds_operator_with_frame_state:
        TrapUnlessOperator<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, true>,
    pub trap_unless_trap_null_func_operator_with_frame_state: TrapUnlessOperator<{ trap_id::TRAP_NULL_FUNC }, true>,
    pub trap_unless_trap_func_sig_mismatch_operator_with_frame_state:
        TrapUnlessOperator<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, true>,
    pub trap_unless_trap_unreachable_operator_without_frame_state:
        TrapUnlessOperator<{ trap_id::TRAP_UNREACHABLE }, false>,
    pub trap_unless_trap_mem_out_of_bounds_operator_without_frame_state:
        TrapUnlessOperator<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, false>,
    pub trap_unless_trap_div_by_zero_operator_without_frame_state:
        TrapUnlessOperator<{ trap_id::TRAP_DIV_BY_ZERO }, false>,
    pub trap_unless_trap_div_unrepresentable_operator_without_frame_state:
        TrapUnlessOperator<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false>,
    pub trap_unless_trap_rem_by_zero_operator_without_frame_state:
        TrapUnlessOperator<{ trap_id::TRAP_REM_BY_ZERO }, false>,
    pub trap_unless_trap_float_unrepresentable_operator_without_frame_state:
        TrapUnlessOperator<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false>,
    pub trap_unless_trap_table_out_of_bounds_operator_without_frame_state:
        TrapUnlessOperator<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, false>,
    pub trap_unless_trap_null_func_operator_without_frame_state: TrapUnlessOperator<{ trap_id::TRAP_NULL_FUNC }, false>,
    pub trap_unless_trap_func_sig_mismatch_operator_without_frame_state:
        TrapUnlessOperator<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, false>,
    pub phik_tagged1_operator: PhiOperator<{ MachineRepresentation::Tagged as u8 }, 1>,
    pub phik_tagged2_operator: PhiOperator<{ MachineRepresentation::Tagged as u8 }, 2>,
    pub phik_tagged3_operator: PhiOperator<{ MachineRepresentation::Tagged as u8 }, 3>,
    pub phik_tagged4_operator: PhiOperator<{ MachineRepresentation::Tagged as u8 }, 4>,
    pub phik_tagged5_operator: PhiOperator<{ MachineRepresentation::Tagged as u8 }, 5>,
    pub phik_tagged6_operator: PhiOperator<{ MachineRepresentation::Tagged as u8 }, 6>,
    pub phik_bit2_operator: PhiOperator<{ MachineRepresentation::Bit as u8 }, 2>,
    pub phik_float642_operator: PhiOperator<{ MachineRepresentation::Float64 as u8 }, 2>,
    pub phik_word322_operator: PhiOperator<{ MachineRepresentation::Word32 as u8 }, 2>,
    pub induction_variable_phi4_operator: InductionVariablePhiOperator<4>,
    pub induction_variable_phi5_operator: InductionVariablePhiOperator<5>,
    pub induction_variable_phi6_operator: InductionVariablePhiOperator<6>,
    pub induction_variable_phi7_operator: InductionVariablePhiOperator<7>,
    pub parameter0_operator: ParameterOperator<0>,
    pub parameter1_operator: ParameterOperator<1>,
    pub parameter2_operator: ParameterOperator<2>,
    pub parameter3_operator: ParameterOperator<3>,
    pub parameter4_operator: ParameterOperator<4>,
    pub parameter5_operator: ParameterOperator<5>,
    pub parameter6_operator: ParameterOperator<6>,
    pub projection0_operator: ProjectionOperator<0>,
    pub projection1_operator: ProjectionOperator<1>,
    pub state_values0_operator: StateValuesOperator<0>,
    pub state_values1_operator: StateValuesOperator<1>,
    pub state_values2_operator: StateValuesOperator<2>,
    pub state_values3_operator: StateValuesOperator<3>,
    pub state_values4_operator: StateValuesOperator<4>,
    pub state_values5_operator: StateValuesOperator<5>,
    pub state_values6_operator: StateValuesOperator<6>,
    pub state_values7_operator: StateValuesOperator<7>,
    pub state_values8_operator: StateValuesOperator<8>,
    pub state_values10_operator: StateValuesOperator<10>,
    pub state_values11_operator: StateValuesOperator<11>,
    pub state_values12_operator: StateValuesOperator<12>,
    pub state_values13_operator: StateValuesOperator<13>,
    pub state_values14_operator: StateValuesOperator<14>,
}

impl CommonOperatorGlobalCache {
    #[inline]
    pub unsafe fn construct(&self) {
        self.plug_operator.construct();
        self.dead_operator.construct();
        self.unreachable_operator.construct();
        self.if_true_operator.construct();
        self.if_false_operator.construct();
        self.if_success_operator.construct();
        self.if_exception_operator.construct();
        self.throw_operator.construct();
        self.terminate_operator.construct();
        self.loop_exit_operator.construct();
        self.loop_exit_effect_operator.construct();
        self.checkpoint_operator.construct();
        self.finish_region_operator.construct();
        self.retain_operator.construct();
        self.end1_operator.construct();
        self.end2_operator.construct();
        self.end3_operator.construct();
        self.end4_operator.construct();
        self.end5_operator.construct();
        self.end6_operator.construct();
        self.end7_operator.construct();
        self.end8_operator.construct();
        self.return1_operator.construct();
        self.return2_operator.construct();
        self.return3_operator.construct();
        self.return4_operator.construct();
        self.branch_js_none_operator.construct_js_none();
        self.branch_js_true_operator.construct_js_true();
        self.branch_js_false_operator.construct_js_false();
        self.branch_machine_none_operator.construct_machine_none();
        self.branch_machine_true_operator.construct_machine_true();
        self.branch_machine_false_operator.construct_machine_false();
        self.branch_unspecified_none_operator.construct_unspecified_none();
        self.branch_unspecified_true_operator.construct_unspecified_true();
        self.branch_unspecified_false_operator.construct_unspecified_false();
        self.effect_phi1_operator.construct();
        self.effect_phi2_operator.construct();
        self.effect_phi3_operator.construct();
        self.effect_phi4_operator.construct();
        self.effect_phi5_operator.construct();
        self.effect_phi6_operator.construct();
        self.begin_region_observable_operator.construct_observable();
        self.begin_region_not_observable_operator.construct_not_observable();
        self.loop1_operator.construct();
        self.loop2_operator.construct();
        self.merge1_operator.construct();
        self.merge2_operator.construct();
        self.merge3_operator.construct();
        self.merge4_operator.construct();
        self.merge5_operator.construct();
        self.merge6_operator.construct();
        self.merge7_operator.construct();
        self.merge8_operator.construct();
        self.loop_exit_valuek_tagged_operator.construct();
        self.deoptimize_minus_zero_operator.construct_minus_zero();
        self.deoptimize_wrong_map_operator.construct_wrong_map();
        self.deoptimize_insufficient_type_feedback_for_generic_keyed_access_operator
            .construct_insufficient_type_feedback_for_generic_keyed_access();
        self.deoptimize_insufficient_type_feedback_for_generic_named_access_operator
            .construct_insufficient_type_feedback_for_generic_named_access();
        self.deoptimize_if_division_by_zero_operator.construct_division_by_zero();
        self.deoptimize_if_hole_operator.construct_hole();
        self.deoptimize_if_minus_zero_operator.construct_minus_zero();
        self.deoptimize_if_overflow_operator.construct_overflow();
        self.deoptimize_if_smi_operator.construct_smi();
        self.deoptimize_unless_lost_precision_operator.construct_lost_precision();
        self.deoptimize_unless_lost_precision_or_nan_operator.construct_lost_precision_or_nan();
        self.deoptimize_unless_not_a_heap_number_operator.construct_not_a_heap_number();
        self.deoptimize_unless_not_a_number_or_oddball_operator.construct_not_a_number_or_oddball();
        self.deoptimize_unless_not_a_smi_operator.construct_not_a_smi();
        self.deoptimize_unless_out_of_bounds_operator.construct_out_of_bounds();
        self.deoptimize_unless_wrong_instance_type_operator.construct_wrong_instance_type();
        self.deoptimize_unless_wrong_map_operator.construct_wrong_map();
        self.trap_if_trap_div_unrepresentable_operator_with_frame_state.construct_trap_div_unrepresentable();
        self.trap_if_trap_float_unrepresentable_operator_with_frame_state.construct_trap_float_unrepresentable();
        self.trap_if_trap_div_unrepresentable_operator_without_frame_state.construct_trap_div_unrepresentable();
        self.trap_if_trap_float_unrepresentable_operator_without_frame_state.construct_trap_float_unrepresentable();
        self.trap_unless_trap_unreachable_operator_with_frame_state.construct_trap_unreachable();
        self.trap_unless_trap_mem_out_of_bounds_operator_with_frame_state.construct_trap_mem_out_of_bounds();
        self.trap_unless_trap_div_by_zero_operator_with_frame_state.construct_trap_div_by_zero();
        self.trap_unless_trap_div_unrepresentable_operator_with_frame_state.construct_trap_div_unrepresentable();
        self.trap_unless_trap_rem_by_zero_operator_with_frame_state.construct_trap_rem_by_zero();
        self.trap_unless_trap_float_unrepresentable_operator_with_frame_state.construct_trap_float_unrepresentable();
        self.trap_unless_trap_table_out_of_bounds_operator_with_frame_state.construct_trap_table_out_of_bounds();
        self.trap_unless_trap_null_func_operator_with_frame_state.construct_trap_null_func();
        self.trap_unless_trap_func_sig_mismatch_operator_with_frame_state.construct_trap_func_sig_mismatch();
        self.trap_unless_trap_unreachable_operator_without_frame_state.construct_trap_unreachable();
        self.trap_unless_trap_mem_out_of_bounds_operator_without_frame_state.construct_trap_mem_out_of_bounds();
        self.trap_unless_trap_div_by_zero_operator_without_frame_state.construct_trap_div_by_zero();
        self.trap_unless_trap_div_unrepresentable_operator_without_frame_state.construct_trap_div_unrepresentable();
        self.trap_unless_trap_rem_by_zero_operator_without_frame_state.construct_trap_rem_by_zero();
        self.trap_unless_trap_float_unrepresentable_operator_without_frame_state.construct_trap_float_unrepresentable();
        self.trap_unless_trap_table_out_of_bounds_operator_without_frame_state.construct_trap_table_out_of_bounds();
        self.trap_unless_trap_null_func_operator_without_frame_state.construct_trap_null_func();
        self.trap_unless_trap_func_sig_mismatch_operator_without_frame_state.construct_trap_func_sig_mismatch();
        self.phik_tagged1_operator.construct_1();
        self.phik_tagged2_operator.construct_2_tagged();
        self.phik_tagged3_operator.construct_3();
        self.phik_tagged4_operator.construct_4();
        self.phik_tagged5_operator.construct_5();
        self.phik_tagged6_operator.construct_6();
        self.phik_bit2_operator.construct_2_bit();
        self.phik_float642_operator.construct_2_float64();
        self.phik_word322_operator.construct_2_word32();
        self.induction_variable_phi4_operator.construct();
        self.induction_variable_phi5_operator.construct();
        self.induction_variable_phi6_operator.construct();
        self.induction_variable_phi7_operator.construct();
        self.parameter0_operator.construct();
        self.parameter1_operator.construct();
        self.parameter2_operator.construct();
        self.parameter3_operator.construct();
        self.parameter4_operator.construct();
        self.parameter5_operator.construct();
        self.parameter6_operator.construct();
        self.projection0_operator.construct();
        self.projection1_operator.construct();
        self.state_values0_operator.construct();
        self.state_values1_operator.construct();
        self.state_values2_operator.construct();
        self.state_values3_operator.construct();
        self.state_values4_operator.construct();
        self.state_values5_operator.construct();
        self.state_values6_operator.construct();
        self.state_values7_operator.construct();
        self.state_values8_operator.construct();
        self.state_values10_operator.construct();
        self.state_values11_operator.construct();
        self.state_values12_operator.construct();
        self.state_values13_operator.construct();
        self.state_values14_operator.construct();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckpointOperator {
    pub base: Operator,
}

rt::derives!(CheckpointOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadOperator {
    pub base: Operator,
}

rt::derives!(DeadOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinishRegionOperator {
    pub base: Operator,
}

rt::derives!(FinishRegionOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfExceptionOperator {
    pub base: Operator,
}

rt::derives!(IfExceptionOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfFalseOperator {
    pub base: Operator,
}

rt::derives!(IfFalseOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfSuccessOperator {
    pub base: Operator,
}

rt::derives!(IfSuccessOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfTrueOperator {
    pub base: Operator,
}

rt::derives!(IfTrueOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopExitEffectOperator {
    pub base: Operator,
}

rt::derives!(LoopExitEffectOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopExitOperator {
    pub base: Operator,
}

rt::derives!(LoopExitOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlugOperator {
    pub base: Operator,
}

rt::derives!(PlugOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RetainOperator {
    pub base: Operator,
}

rt::derives!(RetainOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateOperator {
    pub base: Operator,
}

rt::derives!(TerminateOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowOperator {
    pub base: Operator,
}

rt::derives!(ThrowOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnreachableOperator {
    pub base: Operator,
}

rt::derives!(UnreachableOperator, base: Operator);

impl CheckpointOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::Checkpoint as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Kontrol),
            c"Checkpoint".p(),
            0,
            1,
            1,
            0,
            1,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(CHECKPOINT_OPERATOR_VTABLE));
    }
}

impl DeadOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::Dead as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
            c"Dead".p(),
            0,
            0,
            0,
            1,
            1,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(DEAD_OPERATOR_VTABLE));
    }
}

impl FinishRegionOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::FinishRegion as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Kontrol),
            c"FinishRegion".p(),
            1,
            1,
            0,
            1,
            1,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(FINISH_REGION_OPERATOR_VTABLE));
    }
}

impl IfExceptionOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::IfException as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Kontrol),
            c"IfException".p(),
            0,
            1,
            1,
            1,
            1,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(IF_EXCEPTION_OPERATOR_VTABLE));
    }
}

impl IfFalseOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::IfFalse as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Kontrol),
            c"IfFalse".p(),
            0,
            0,
            1,
            0,
            0,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(IF_FALSE_OPERATOR_VTABLE));
    }
}

impl IfSuccessOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::IfSuccess as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Kontrol),
            c"IfSuccess".p(),
            0,
            0,
            1,
            0,
            0,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(IF_SUCCESS_OPERATOR_VTABLE));
    }
}

impl IfTrueOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::IfTrue as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Kontrol),
            c"IfTrue".p(),
            0,
            0,
            1,
            0,
            0,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(IF_TRUE_OPERATOR_VTABLE));
    }
}

impl LoopExitEffectOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::LoopExitEffect as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            c"LoopExitEffect".p(),
            0,
            1,
            1,
            0,
            1,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(LOOP_EXIT_EFFECT_OPERATOR_VTABLE));
    }
}

impl LoopExitOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::LoopExit as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Kontrol),
            c"LoopExit".p(),
            0,
            0,
            2,
            0,
            0,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(LOOP_EXIT_OPERATOR_VTABLE));
    }
}

impl PlugOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::Plug as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"Plug".p(),
            0,
            0,
            0,
            1,
            0,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(PLUG_OPERATOR_VTABLE));
    }
}

impl RetainOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::Retain as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Kontrol),
            c"Retain".p(),
            1,
            1,
            0,
            0,
            1,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(RETAIN_OPERATOR_VTABLE));
    }
}

impl TerminateOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::Terminate as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Kontrol),
            c"Terminate".p(),
            0,
            1,
            1,
            0,
            0,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(TERMINATE_OPERATOR_VTABLE));
    }
}

impl ThrowOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::Throw as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Kontrol),
            c"Throw".p(),
            0,
            1,
            1,
            0,
            0,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(THROW_OPERATOR_VTABLE));
    }
}

impl UnreachableOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::Unreachable as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
            c"Unreachable".p(),
            0,
            1,
            1,
            1,
            1,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(UNREACHABLE_OPERATOR_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckpointOperatorVtable {
    pub destroy: unsafe fn(*mut CheckpointOperator),
    pub delete: unsafe fn(*mut CheckpointOperator),
    pub equals: unsafe fn(*const CheckpointOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const CheckpointOperator) -> usize,
    pub print_to_impl: unsafe fn(*const CheckpointOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadOperatorVtable {
    pub destroy: unsafe fn(*mut DeadOperator),
    pub delete: unsafe fn(*mut DeadOperator),
    pub equals: unsafe fn(*const DeadOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const DeadOperator) -> usize,
    pub print_to_impl: unsafe fn(*const DeadOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinishRegionOperatorVtable {
    pub destroy: unsafe fn(*mut FinishRegionOperator),
    pub delete: unsafe fn(*mut FinishRegionOperator),
    pub equals: unsafe fn(*const FinishRegionOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const FinishRegionOperator) -> usize,
    pub print_to_impl: unsafe fn(*const FinishRegionOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfExceptionOperatorVtable {
    pub destroy: unsafe fn(*mut IfExceptionOperator),
    pub delete: unsafe fn(*mut IfExceptionOperator),
    pub equals: unsafe fn(*const IfExceptionOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const IfExceptionOperator) -> usize,
    pub print_to_impl: unsafe fn(*const IfExceptionOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfFalseOperatorVtable {
    pub destroy: unsafe fn(*mut IfFalseOperator),
    pub delete: unsafe fn(*mut IfFalseOperator),
    pub equals: unsafe fn(*const IfFalseOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const IfFalseOperator) -> usize,
    pub print_to_impl: unsafe fn(*const IfFalseOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfSuccessOperatorVtable {
    pub destroy: unsafe fn(*mut IfSuccessOperator),
    pub delete: unsafe fn(*mut IfSuccessOperator),
    pub equals: unsafe fn(*const IfSuccessOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const IfSuccessOperator) -> usize,
    pub print_to_impl: unsafe fn(*const IfSuccessOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfTrueOperatorVtable {
    pub destroy: unsafe fn(*mut IfTrueOperator),
    pub delete: unsafe fn(*mut IfTrueOperator),
    pub equals: unsafe fn(*const IfTrueOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const IfTrueOperator) -> usize,
    pub print_to_impl: unsafe fn(*const IfTrueOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopExitEffectOperatorVtable {
    pub destroy: unsafe fn(*mut LoopExitEffectOperator),
    pub delete: unsafe fn(*mut LoopExitEffectOperator),
    pub equals: unsafe fn(*const LoopExitEffectOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const LoopExitEffectOperator) -> usize,
    pub print_to_impl: unsafe fn(*const LoopExitEffectOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopExitOperatorVtable {
    pub destroy: unsafe fn(*mut LoopExitOperator),
    pub delete: unsafe fn(*mut LoopExitOperator),
    pub equals: unsafe fn(*const LoopExitOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const LoopExitOperator) -> usize,
    pub print_to_impl: unsafe fn(*const LoopExitOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlugOperatorVtable {
    pub destroy: unsafe fn(*mut PlugOperator),
    pub delete: unsafe fn(*mut PlugOperator),
    pub equals: unsafe fn(*const PlugOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const PlugOperator) -> usize,
    pub print_to_impl: unsafe fn(*const PlugOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RetainOperatorVtable {
    pub destroy: unsafe fn(*mut RetainOperator),
    pub delete: unsafe fn(*mut RetainOperator),
    pub equals: unsafe fn(*const RetainOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const RetainOperator) -> usize,
    pub print_to_impl: unsafe fn(*const RetainOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateOperatorVtable {
    pub destroy: unsafe fn(*mut TerminateOperator),
    pub delete: unsafe fn(*mut TerminateOperator),
    pub equals: unsafe fn(*const TerminateOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const TerminateOperator) -> usize,
    pub print_to_impl: unsafe fn(*const TerminateOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowOperatorVtable {
    pub destroy: unsafe fn(*mut ThrowOperator),
    pub delete: unsafe fn(*mut ThrowOperator),
    pub equals: unsafe fn(*const ThrowOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const ThrowOperator) -> usize,
    pub print_to_impl: unsafe fn(*const ThrowOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnreachableOperatorVtable {
    pub destroy: unsafe fn(*mut UnreachableOperator),
    pub delete: unsafe fn(*mut UnreachableOperator),
    pub equals: unsafe fn(*const UnreachableOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const UnreachableOperator) -> usize,
    pub print_to_impl: unsafe fn(*const UnreachableOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EndOperator<const INPUT_COUNT: usize> {
    pub base: Operator,
}

rt::derives!([const INPUT_COUNT: usize] EndOperator<INPUT_COUNT>, base: Operator);

impl EndOperator<1> {
    /// counts
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".p(),
            0,
            0,
            1,
            0,
            0,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(END_OPERATOR_1_VTABLE));
    }
}

impl EndOperator<2> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".p(),
            0,
            0,
            2,
            0,
            0,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(END_OPERATOR_2_VTABLE));
    }
}

impl EndOperator<3> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".p(),
            0,
            0,
            3,
            0,
            0,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(END_OPERATOR_3_VTABLE));
    }
}

impl EndOperator<4> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".p(),
            0,
            0,
            4,
            0,
            0,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(END_OPERATOR_4_VTABLE));
    }
}

impl EndOperator<5> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".p(),
            0,
            0,
            5,
            0,
            0,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(END_OPERATOR_5_VTABLE));
    }
}

impl EndOperator<6> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".p(),
            0,
            0,
            6,
            0,
            0,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(END_OPERATOR_6_VTABLE));
    }
}

impl EndOperator<7> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".p(),
            0,
            0,
            7,
            0,
            0,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(END_OPERATOR_7_VTABLE));
    }
}

impl EndOperator<8> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".p(),
            0,
            0,
            8,
            0,
            0,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(END_OPERATOR_8_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EndOperatorVtable<const INPUT_COUNT: usize> {
    pub destroy: unsafe fn(*mut EndOperator<INPUT_COUNT>),
    pub delete: unsafe fn(*mut EndOperator<INPUT_COUNT>),
    pub equals: unsafe fn(*const EndOperator<INPUT_COUNT>, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const EndOperator<INPUT_COUNT>) -> usize,
    pub print_to_impl: unsafe fn(*const EndOperator<INPUT_COUNT>, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnOperator<const VALUE_INPUT_COUNT: usize> {
    pub base: Operator,
}

rt::derives!([const VALUE_INPUT_COUNT: usize] ReturnOperator<VALUE_INPUT_COUNT>, base: Operator);

impl ReturnOperator<1> {
    /// counts
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::Return as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
            /* name */ c"Return".p(),
            1 + 1,
            1,
            1,
            0,
            0,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(RETURN_OPERATOR_1_VTABLE));
    }
}

impl ReturnOperator<2> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::Return as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
            /* name */ c"Return".p(),
            2 + 1,
            1,
            1,
            0,
            0,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(RETURN_OPERATOR_2_VTABLE));
    }
}

impl ReturnOperator<3> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::Return as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
            /* name */ c"Return".p(),
            3 + 1,
            1,
            1,
            0,
            0,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(RETURN_OPERATOR_3_VTABLE));
    }
}

impl ReturnOperator<4> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::Return as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
            /* name */ c"Return".p(),
            4 + 1,
            1,
            1,
            0,
            0,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(RETURN_OPERATOR_4_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnOperatorVtable<const VALUE_INPUT_COUNT: usize> {
    pub destroy: unsafe fn(*mut ReturnOperator<VALUE_INPUT_COUNT>),
    pub delete: unsafe fn(*mut ReturnOperator<VALUE_INPUT_COUNT>),
    pub equals: unsafe fn(*const ReturnOperator<VALUE_INPUT_COUNT>, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const ReturnOperator<VALUE_INPUT_COUNT>) -> usize,
    pub print_to_impl: unsafe fn(*const ReturnOperator<VALUE_INPUT_COUNT>, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchOperator<const SEMANTICS: i32, const HINT: u8> {
    pub base: Operator1<BranchParameters>,
}

rt::derives!([const SEMANTICS: i32, const HINT: u8] BranchOperator<SEMANTICS, HINT>, base: Operator1<BranchParameters>);

impl BranchOperator<{ BranchSemantics::JS as i32 }, { BranchHint::False as u8 }> {
    /// parameter
    #[inline]
    pub unsafe fn construct_js_false(&self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            self,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".p(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::JS, BranchHint::False),
        );
        self.m().vptr = Ptr::new(rt::table!(BRANCH_OPERATOR_JS_FALSE_VTABLE));
    }
}

impl BranchOperator<{ BranchSemantics::JS as i32 }, { BranchHint::None as u8 }> {
    #[inline]
    pub unsafe fn construct_js_none(&self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            self,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".p(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::JS, BranchHint::None),
        );
        self.m().vptr = Ptr::new(rt::table!(BRANCH_OPERATOR_JS_NONE_VTABLE));
    }
}

impl BranchOperator<{ BranchSemantics::JS as i32 }, { BranchHint::True as u8 }> {
    #[inline]
    pub unsafe fn construct_js_true(&self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            self,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".p(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::JS, BranchHint::True),
        );
        self.m().vptr = Ptr::new(rt::table!(BRANCH_OPERATOR_JS_TRUE_VTABLE));
    }
}

impl BranchOperator<{ BranchSemantics::Machine as i32 }, { BranchHint::False as u8 }> {
    #[inline]
    pub unsafe fn construct_machine_false(&self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            self,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".p(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::Machine, BranchHint::False),
        );
        self.m().vptr = Ptr::new(rt::table!(BRANCH_OPERATOR_MACHINE_FALSE_VTABLE));
    }
}

impl BranchOperator<{ BranchSemantics::Machine as i32 }, { BranchHint::None as u8 }> {
    #[inline]
    pub unsafe fn construct_machine_none(&self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            self,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".p(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::Machine, BranchHint::None),
        );
        self.m().vptr = Ptr::new(rt::table!(BRANCH_OPERATOR_MACHINE_NONE_VTABLE));
    }
}

impl BranchOperator<{ BranchSemantics::Machine as i32 }, { BranchHint::True as u8 }> {
    #[inline]
    pub unsafe fn construct_machine_true(&self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            self,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".p(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::Machine, BranchHint::True),
        );
        self.m().vptr = Ptr::new(rt::table!(BRANCH_OPERATOR_MACHINE_TRUE_VTABLE));
    }
}

impl BranchOperator<{ BranchSemantics::Unspecified as i32 }, { BranchHint::False as u8 }> {
    #[inline]
    pub unsafe fn construct_unspecified_false(&self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            self,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".p(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::Unspecified, BranchHint::False),
        );
        self.m().vptr = Ptr::new(rt::table!(BRANCH_OPERATOR_UNSPECIFIED_FALSE_VTABLE));
    }
}

impl BranchOperator<{ BranchSemantics::Unspecified as i32 }, { BranchHint::None as u8 }> {
    #[inline]
    pub unsafe fn construct_unspecified_none(&self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            self,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".p(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::Unspecified, BranchHint::None),
        );
        self.m().vptr = Ptr::new(rt::table!(BRANCH_OPERATOR_UNSPECIFIED_NONE_VTABLE));
    }
}

impl BranchOperator<{ BranchSemantics::Unspecified as i32 }, { BranchHint::True as u8 }> {
    #[inline]
    pub unsafe fn construct_unspecified_true(&self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            self,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".p(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::Unspecified, BranchHint::True),
        );
        self.m().vptr = Ptr::new(rt::table!(BRANCH_OPERATOR_UNSPECIFIED_TRUE_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchOperatorVtable<const SEMANTICS: i32, const HINT: u8> {
    pub destroy: unsafe fn(*mut BranchOperator<SEMANTICS, HINT>),
    pub delete: unsafe fn(*mut BranchOperator<SEMANTICS, HINT>),
    pub equals: unsafe fn(*const BranchOperator<SEMANTICS, HINT>, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const BranchOperator<SEMANTICS, HINT>) -> usize,
    pub print_to_impl: unsafe fn(*const BranchOperator<SEMANTICS, HINT>, *mut ostream, i32),
    pub print_parameter: unsafe fn(*const BranchOperator<SEMANTICS, HINT>, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EffectPhiOperator<const EFFECT_INPUT_COUNT: i32> {
    pub base: Operator,
}

rt::derives!([const EFFECT_INPUT_COUNT: i32] EffectPhiOperator<EFFECT_INPUT_COUNT>, base: Operator);

impl EffectPhiOperator<1> {
    /// counts
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::EffectPhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"EffectPhi".p(),
            0,
            1,
            1,
            0,
            1,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(EFFECT_PHI_OPERATOR_1_VTABLE));
    }
}

impl EffectPhiOperator<2> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::EffectPhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"EffectPhi".p(),
            0,
            2,
            1,
            0,
            1,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(EFFECT_PHI_OPERATOR_2_VTABLE));
    }
}

impl EffectPhiOperator<3> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::EffectPhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"EffectPhi".p(),
            0,
            3,
            1,
            0,
            1,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(EFFECT_PHI_OPERATOR_3_VTABLE));
    }
}

impl EffectPhiOperator<4> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::EffectPhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"EffectPhi".p(),
            0,
            4,
            1,
            0,
            1,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(EFFECT_PHI_OPERATOR_4_VTABLE));
    }
}

impl EffectPhiOperator<5> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::EffectPhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"EffectPhi".p(),
            0,
            5,
            1,
            0,
            1,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(EFFECT_PHI_OPERATOR_5_VTABLE));
    }
}

impl EffectPhiOperator<6> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::EffectPhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"EffectPhi".p(),
            0,
            6,
            1,
            0,
            1,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(EFFECT_PHI_OPERATOR_6_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EffectPhiOperatorVtable<const EFFECT_INPUT_COUNT: i32> {
    pub destroy: unsafe fn(*mut EffectPhiOperator<EFFECT_INPUT_COUNT>),
    pub delete: unsafe fn(*mut EffectPhiOperator<EFFECT_INPUT_COUNT>),
    pub equals: unsafe fn(*const EffectPhiOperator<EFFECT_INPUT_COUNT>, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const EffectPhiOperator<EFFECT_INPUT_COUNT>) -> usize,
    pub print_to_impl: unsafe fn(*const EffectPhiOperator<EFFECT_INPUT_COUNT>, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BeginRegionOperator<const REGION_OBSERVABILITY: u8> {
    pub base: Operator1<RegionObservability>,
}

rt::derives!([const REGION_OBSERVABILITY: u8] BeginRegionOperator<REGION_OBSERVABILITY>, base: Operator1<RegionObservability>);

impl BeginRegionOperator<{ RegionObservability::NotObservable as u8 }> {
    /// parameter
    #[inline]
    pub unsafe fn construct_not_observable(&self) {
        <Operator1<RegionObservability>>::construct_region_observability(
            self,
            IrOpcodeValue::BeginRegion as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"BeginRegion".p(),
            0,
            1,
            0,
            0,
            1,
            /* counts */ 0,
            RegionObservability::NotObservable,
        );
        self.m().vptr = Ptr::new(rt::table!(BEGIN_REGION_OPERATOR_NOT_OBSERVABLE_VTABLE));
    }
}

impl BeginRegionOperator<{ RegionObservability::Observable as u8 }> {
    #[inline]
    pub unsafe fn construct_observable(&self) {
        <Operator1<RegionObservability>>::construct_region_observability(
            self,
            IrOpcodeValue::BeginRegion as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"BeginRegion".p(),
            0,
            1,
            0,
            0,
            1,
            /* counts */ 0,
            RegionObservability::Observable,
        );
        self.m().vptr = Ptr::new(rt::table!(BEGIN_REGION_OPERATOR_OBSERVABLE_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BeginRegionOperatorVtable<const REGION_OBSERVABILITY: u8> {
    pub destroy: unsafe fn(*mut BeginRegionOperator<REGION_OBSERVABILITY>),
    pub delete: unsafe fn(*mut BeginRegionOperator<REGION_OBSERVABILITY>),
    pub equals: unsafe fn(*const BeginRegionOperator<REGION_OBSERVABILITY>, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const BeginRegionOperator<REGION_OBSERVABILITY>) -> usize,
    pub print_to_impl: unsafe fn(*const BeginRegionOperator<REGION_OBSERVABILITY>, *mut ostream, i32),
    pub print_parameter: unsafe fn(*const BeginRegionOperator<REGION_OBSERVABILITY>, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopOperator<const INPUT_COUNT: usize> {
    pub base: Operator1<FeedbackSource>,
}

rt::derives!([const INPUT_COUNT: usize] LoopOperator<INPUT_COUNT>, base: Operator1<FeedbackSource>);

impl LoopOperator<1> {
    /// counts
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<FeedbackSource>>::construct_feedback_source(
            self,
            IrOpcodeValue::Loop as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Loop".p(),
            0,
            0,
            1,
            0,
            0,
            1,
            FeedbackSource::new(),
        );
        self.m().vptr = Ptr::new(rt::table!(LOOP_OPERATOR_1_VTABLE));
    }
}

impl LoopOperator<2> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<FeedbackSource>>::construct_feedback_source(
            self,
            IrOpcodeValue::Loop as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Loop".p(),
            0,
            0,
            2,
            0,
            0,
            1,
            FeedbackSource::new(),
        );
        self.m().vptr = Ptr::new(rt::table!(LOOP_OPERATOR_2_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopOperatorVtable<const INPUT_COUNT: usize> {
    pub destroy: unsafe fn(*mut LoopOperator<INPUT_COUNT>),
    pub delete: unsafe fn(*mut LoopOperator<INPUT_COUNT>),
    pub equals: unsafe fn(*const LoopOperator<INPUT_COUNT>, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const LoopOperator<INPUT_COUNT>) -> usize,
    pub print_to_impl: unsafe fn(*const LoopOperator<INPUT_COUNT>, *mut ostream, i32),
    pub print_parameter: unsafe fn(*const LoopOperator<INPUT_COUNT>, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeOperator<const INPUT_COUNT: usize> {
    pub base: Operator,
}

rt::derives!([const INPUT_COUNT: usize] MergeOperator<INPUT_COUNT>, base: Operator);

impl MergeOperator<1> {
    /// counts
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".p(),
            0,
            0,
            1,
            0,
            0,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(MERGE_OPERATOR_1_VTABLE));
    }
}

impl MergeOperator<2> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".p(),
            0,
            0,
            2,
            0,
            0,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(MERGE_OPERATOR_2_VTABLE));
    }
}

impl MergeOperator<3> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".p(),
            0,
            0,
            3,
            0,
            0,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(MERGE_OPERATOR_3_VTABLE));
    }
}

impl MergeOperator<4> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".p(),
            0,
            0,
            4,
            0,
            0,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(MERGE_OPERATOR_4_VTABLE));
    }
}

impl MergeOperator<5> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".p(),
            0,
            0,
            5,
            0,
            0,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(MERGE_OPERATOR_5_VTABLE));
    }
}

impl MergeOperator<6> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".p(),
            0,
            0,
            6,
            0,
            0,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(MERGE_OPERATOR_6_VTABLE));
    }
}

impl MergeOperator<7> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".p(),
            0,
            0,
            7,
            0,
            0,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(MERGE_OPERATOR_7_VTABLE));
    }
}

impl MergeOperator<8> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".p(),
            0,
            0,
            8,
            0,
            0,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(MERGE_OPERATOR_8_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeOperatorVtable<const INPUT_COUNT: usize> {
    pub destroy: unsafe fn(*mut MergeOperator<INPUT_COUNT>),
    pub delete: unsafe fn(*mut MergeOperator<INPUT_COUNT>),
    pub equals: unsafe fn(*const MergeOperator<INPUT_COUNT>, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const MergeOperator<INPUT_COUNT>) -> usize,
    pub print_to_impl: unsafe fn(*const MergeOperator<INPUT_COUNT>, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopExitValueOperator {
    pub base: Operator1<MachineRepresentation>,
}

rt::derives!(LoopExitValueOperator, base: Operator1<MachineRepresentation>);

impl LoopExitValueOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            self,
            IrOpcodeValue::LoopExitValue as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Pure),
            c"LoopExitValue".p(),
            1,
            0,
            1,
            1,
            0,
            0,
            MachineRepresentation::Tagged,
        );
        self.m().vptr = Ptr::new(rt::table!(LOOP_EXIT_VALUE_OPERATOR_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { <Operator1<MachineRepresentation>>::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopExitValueOperatorVtable {
    pub destroy: unsafe fn(*mut LoopExitValueOperator),
    pub delete: unsafe fn(*mut LoopExitValueOperator),
    pub equals: unsafe fn(*const LoopExitValueOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const LoopExitValueOperator) -> usize,
    pub print_to_impl: unsafe fn(*const LoopExitValueOperator, *mut ostream, i32),
    pub print_parameter: unsafe fn(*const LoopExitValueOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizeOperator<const REASON: u8> {
    pub base: Operator1<DeoptimizeParameters>,
}

rt::derives!([const REASON: u8] DeoptimizeOperator<REASON>, base: Operator1<DeoptimizeParameters>);

impl DeoptimizeOperator<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess as u8 }> {
    #[inline]
    pub unsafe fn construct_insufficient_type_feedback_for_generic_keyed_access(&self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            self,
            /* opcode */ IrOpcodeValue::Deoptimize as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"Deoptimize".p(),
            1,
            1,
            1,
            0,
            0,
            /* counts */ 1,
            DeoptimizeParameters::new(
                DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess,
                FeedbackSource::new(),
            ),
        );
        self.m().vptr =
            Ptr::new(rt::table!(DEOPTIMIZE_OPERATOR_INSUFFICIENT_TYPE_FEEDBACK_FOR_GENERIC_KEYED_ACCESS_VTABLE));
    }
}

impl DeoptimizeOperator<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess as u8 }> {
    #[inline]
    pub unsafe fn construct_insufficient_type_feedback_for_generic_named_access(&self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            self,
            /* opcode */ IrOpcodeValue::Deoptimize as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"Deoptimize".p(),
            1,
            1,
            1,
            0,
            0,
            /* counts */ 1,
            DeoptimizeParameters::new(
                DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess,
                FeedbackSource::new(),
            ),
        );
        self.m().vptr =
            Ptr::new(rt::table!(DEOPTIMIZE_OPERATOR_INSUFFICIENT_TYPE_FEEDBACK_FOR_GENERIC_NAMED_ACCESS_VTABLE));
    }
}

impl DeoptimizeOperator<{ DeoptimizeReason::MinusZero as u8 }> {
    #[inline]
    pub unsafe fn construct_minus_zero(&self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            self,
            /* opcode */ IrOpcodeValue::Deoptimize as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"Deoptimize".p(),
            1,
            1,
            1,
            0,
            0,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::MinusZero, FeedbackSource::new()),
        );
        self.m().vptr = Ptr::new(rt::table!(DEOPTIMIZE_OPERATOR_MINUS_ZERO_VTABLE));
    }
}

impl DeoptimizeOperator<{ DeoptimizeReason::WrongMap as u8 }> {
    #[inline]
    pub unsafe fn construct_wrong_map(&self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            self,
            /* opcode */ IrOpcodeValue::Deoptimize as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"Deoptimize".p(),
            1,
            1,
            1,
            0,
            0,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::WrongMap, FeedbackSource::new()),
        );
        self.m().vptr = Ptr::new(rt::table!(DEOPTIMIZE_OPERATOR_WRONG_MAP_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizeOperatorVtable<const REASON: u8> {
    pub destroy: unsafe fn(*mut DeoptimizeOperator<REASON>),
    pub delete: unsafe fn(*mut DeoptimizeOperator<REASON>),
    pub equals: unsafe fn(*const DeoptimizeOperator<REASON>, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const DeoptimizeOperator<REASON>) -> usize,
    pub print_to_impl: unsafe fn(*const DeoptimizeOperator<REASON>, *mut ostream, i32),
    pub print_parameter: unsafe fn(*const DeoptimizeOperator<REASON>, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizeIfOperator<const REASON: u8> {
    pub base: Operator1<DeoptimizeParameters>,
}

rt::derives!([const REASON: u8] DeoptimizeIfOperator<REASON>, base: Operator1<DeoptimizeParameters>);

impl DeoptimizeIfOperator<{ DeoptimizeReason::DivisionByZero as u8 }> {
    #[inline]
    pub unsafe fn construct_division_by_zero(&self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            self,
            /* opcode */ IrOpcodeValue::DeoptimizeIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeIf".p(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::DivisionByZero, FeedbackSource::new()),
        );
        self.m().vptr = Ptr::new(rt::table!(DEOPTIMIZE_IF_OPERATOR_DIVISION_BY_ZERO_VTABLE));
    }
}

impl DeoptimizeIfOperator<{ DeoptimizeReason::Hole as u8 }> {
    #[inline]
    pub unsafe fn construct_hole(&self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            self,
            /* opcode */ IrOpcodeValue::DeoptimizeIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeIf".p(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::Hole, FeedbackSource::new()),
        );
        self.m().vptr = Ptr::new(rt::table!(DEOPTIMIZE_IF_OPERATOR_HOLE_VTABLE));
    }
}

impl DeoptimizeIfOperator<{ DeoptimizeReason::MinusZero as u8 }> {
    #[inline]
    pub unsafe fn construct_minus_zero(&self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            self,
            /* opcode */ IrOpcodeValue::DeoptimizeIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeIf".p(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::MinusZero, FeedbackSource::new()),
        );
        self.m().vptr = Ptr::new(rt::table!(DEOPTIMIZE_IF_OPERATOR_MINUS_ZERO_VTABLE));
    }
}

impl DeoptimizeIfOperator<{ DeoptimizeReason::Overflow as u8 }> {
    #[inline]
    pub unsafe fn construct_overflow(&self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            self,
            /* opcode */ IrOpcodeValue::DeoptimizeIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeIf".p(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::Overflow, FeedbackSource::new()),
        );
        self.m().vptr = Ptr::new(rt::table!(DEOPTIMIZE_IF_OPERATOR_OVERFLOW_VTABLE));
    }
}

impl DeoptimizeIfOperator<{ DeoptimizeReason::Smi as u8 }> {
    #[inline]
    pub unsafe fn construct_smi(&self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            self,
            /* opcode */ IrOpcodeValue::DeoptimizeIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeIf".p(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::Smi, FeedbackSource::new()),
        );
        self.m().vptr = Ptr::new(rt::table!(DEOPTIMIZE_IF_OPERATOR_SMI_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizeIfOperatorVtable<const REASON: u8> {
    pub destroy: unsafe fn(*mut DeoptimizeIfOperator<REASON>),
    pub delete: unsafe fn(*mut DeoptimizeIfOperator<REASON>),
    pub equals: unsafe fn(*const DeoptimizeIfOperator<REASON>, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const DeoptimizeIfOperator<REASON>) -> usize,
    pub print_to_impl: unsafe fn(*const DeoptimizeIfOperator<REASON>, *mut ostream, i32),
    pub print_parameter: unsafe fn(*const DeoptimizeIfOperator<REASON>, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizeUnlessOperator<const REASON: u8> {
    pub base: Operator1<DeoptimizeParameters>,
}

rt::derives!([const REASON: u8] DeoptimizeUnlessOperator<REASON>, base: Operator1<DeoptimizeParameters>);

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::LostPrecision as u8 }> {
    #[inline]
    pub unsafe fn construct_lost_precision(&self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            self,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".p(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::LostPrecision, FeedbackSource::new()),
        );
        self.m().vptr = Ptr::new(rt::table!(DEOPTIMIZE_UNLESS_OPERATOR_LOST_PRECISION_VTABLE));
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::LostPrecisionOrNaN as u8 }> {
    #[inline]
    pub unsafe fn construct_lost_precision_or_nan(&self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            self,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".p(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::LostPrecisionOrNaN, FeedbackSource::new()),
        );
        self.m().vptr = Ptr::new(rt::table!(DEOPTIMIZE_UNLESS_OPERATOR_LOST_PRECISION_OR_NAN_VTABLE));
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::NotAHeapNumber as u8 }> {
    #[inline]
    pub unsafe fn construct_not_a_heap_number(&self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            self,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".p(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::NotAHeapNumber, FeedbackSource::new()),
        );
        self.m().vptr = Ptr::new(rt::table!(DEOPTIMIZE_UNLESS_OPERATOR_NOT_A_HEAP_NUMBER_VTABLE));
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::NotANumberOrOddball as u8 }> {
    #[inline]
    pub unsafe fn construct_not_a_number_or_oddball(&self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            self,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".p(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::NotANumberOrOddball, FeedbackSource::new()),
        );
        self.m().vptr = Ptr::new(rt::table!(DEOPTIMIZE_UNLESS_OPERATOR_NOT_A_NUMBER_OR_ODDBALL_VTABLE));
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::NotASmi as u8 }> {
    #[inline]
    pub unsafe fn construct_not_a_smi(&self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            self,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".p(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::NotASmi, FeedbackSource::new()),
        );
        self.m().vptr = Ptr::new(rt::table!(DEOPTIMIZE_UNLESS_OPERATOR_NOT_A_SMI_VTABLE));
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::OutOfBounds as u8 }> {
    #[inline]
    pub unsafe fn construct_out_of_bounds(&self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            self,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".p(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::OutOfBounds, FeedbackSource::new()),
        );
        self.m().vptr = Ptr::new(rt::table!(DEOPTIMIZE_UNLESS_OPERATOR_OUT_OF_BOUNDS_VTABLE));
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::WrongInstanceType as u8 }> {
    #[inline]
    pub unsafe fn construct_wrong_instance_type(&self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            self,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".p(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::WrongInstanceType, FeedbackSource::new()),
        );
        self.m().vptr = Ptr::new(rt::table!(DEOPTIMIZE_UNLESS_OPERATOR_WRONG_INSTANCE_TYPE_VTABLE));
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::WrongMap as u8 }> {
    #[inline]
    pub unsafe fn construct_wrong_map(&self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            self,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".p(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::WrongMap, FeedbackSource::new()),
        );
        self.m().vptr = Ptr::new(rt::table!(DEOPTIMIZE_UNLESS_OPERATOR_WRONG_MAP_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizeUnlessOperatorVtable<const REASON: u8> {
    pub destroy: unsafe fn(*mut DeoptimizeUnlessOperator<REASON>),
    pub delete: unsafe fn(*mut DeoptimizeUnlessOperator<REASON>),
    pub equals: unsafe fn(*const DeoptimizeUnlessOperator<REASON>, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const DeoptimizeUnlessOperator<REASON>) -> usize,
    pub print_to_impl: unsafe fn(*const DeoptimizeUnlessOperator<REASON>, *mut ostream, i32),
    pub print_parameter: unsafe fn(*const DeoptimizeUnlessOperator<REASON>, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapIfOperator<const TRAP_ID: i32, const HAS_FRAME_STATE: bool> {
    pub base: Operator1<i32>,
}

rt::derives!([const TRAP_ID: i32, const HAS_FRAME_STATE: bool] TrapIfOperator<TRAP_ID, HAS_FRAME_STATE>, base: Operator1<i32>);

impl TrapIfOperator<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false> {
    /// parameter
    #[inline]
    pub unsafe fn construct_trap_div_unrepresentable(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapIf".p(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_DIV_UNREPRESENTABLE,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_IF_OPERATOR_TRAP_DIV_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE));
    }
}

impl TrapIfOperator<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true> {
    #[inline]
    pub unsafe fn construct_trap_div_unrepresentable(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapIf".p(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_DIV_UNREPRESENTABLE,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_IF_OPERATOR_TRAP_DIV_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE));
    }
}

impl TrapIfOperator<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false> {
    #[inline]
    pub unsafe fn construct_trap_float_unrepresentable(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapIf".p(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_FLOAT_UNREPRESENTABLE,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_IF_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE));
    }
}

impl TrapIfOperator<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true> {
    #[inline]
    pub unsafe fn construct_trap_float_unrepresentable(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapIf".p(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_FLOAT_UNREPRESENTABLE,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_IF_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapIfOperatorVtable<const TRAP_ID: i32, const HAS_FRAME_STATE: bool> {
    pub destroy: unsafe fn(*mut TrapIfOperator<TRAP_ID, HAS_FRAME_STATE>),
    pub delete: unsafe fn(*mut TrapIfOperator<TRAP_ID, HAS_FRAME_STATE>),
    pub equals: unsafe fn(*const TrapIfOperator<TRAP_ID, HAS_FRAME_STATE>, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const TrapIfOperator<TRAP_ID, HAS_FRAME_STATE>) -> usize,
    pub print_to_impl: unsafe fn(*const TrapIfOperator<TRAP_ID, HAS_FRAME_STATE>, *mut ostream, i32),
    pub print_parameter: unsafe fn(*const TrapIfOperator<TRAP_ID, HAS_FRAME_STATE>, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapUnlessOperator<const TRAP_ID: i32, const HAS_FRAME_STATE: bool> {
    pub base: Operator1<i32>,
}

rt::derives!([const TRAP_ID: i32, const HAS_FRAME_STATE: bool] TrapUnlessOperator<TRAP_ID, HAS_FRAME_STATE>, base: Operator1<i32>);

impl TrapUnlessOperator<{ trap_id::TRAP_DIV_BY_ZERO }, false> {
    /// parameter
    #[inline]
    pub unsafe fn construct_trap_div_by_zero(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".p(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_DIV_BY_ZERO,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_UNLESS_OPERATOR_TRAP_DIV_BY_ZERO_NO_HAS_FRAME_STATE_VTABLE));
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_DIV_BY_ZERO }, true> {
    #[inline]
    pub unsafe fn construct_trap_div_by_zero(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".p(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_DIV_BY_ZERO,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_UNLESS_OPERATOR_TRAP_DIV_BY_ZERO_HAS_FRAME_STATE_VTABLE));
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false> {
    #[inline]
    pub unsafe fn construct_trap_div_unrepresentable(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".p(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_DIV_UNREPRESENTABLE,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_UNLESS_OPERATOR_TRAP_DIV_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE));
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true> {
    #[inline]
    pub unsafe fn construct_trap_div_unrepresentable(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".p(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_DIV_UNREPRESENTABLE,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_UNLESS_OPERATOR_TRAP_DIV_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE));
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false> {
    #[inline]
    pub unsafe fn construct_trap_float_unrepresentable(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".p(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_FLOAT_UNREPRESENTABLE,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_UNLESS_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE));
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true> {
    #[inline]
    pub unsafe fn construct_trap_float_unrepresentable(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".p(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_FLOAT_UNREPRESENTABLE,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_UNLESS_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE));
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, false> {
    #[inline]
    pub unsafe fn construct_trap_func_sig_mismatch(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".p(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_FUNC_SIG_MISMATCH,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_UNLESS_OPERATOR_TRAP_FUNC_SIG_MISMATCH_NO_HAS_FRAME_STATE_VTABLE));
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, true> {
    #[inline]
    pub unsafe fn construct_trap_func_sig_mismatch(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".p(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_FUNC_SIG_MISMATCH,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_UNLESS_OPERATOR_TRAP_FUNC_SIG_MISMATCH_HAS_FRAME_STATE_VTABLE));
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, false> {
    #[inline]
    pub unsafe fn construct_trap_mem_out_of_bounds(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".p(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_MEM_OUT_OF_BOUNDS,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_UNLESS_OPERATOR_TRAP_MEM_OUT_OF_BOUNDS_NO_HAS_FRAME_STATE_VTABLE));
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, true> {
    #[inline]
    pub unsafe fn construct_trap_mem_out_of_bounds(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".p(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_MEM_OUT_OF_BOUNDS,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_UNLESS_OPERATOR_TRAP_MEM_OUT_OF_BOUNDS_HAS_FRAME_STATE_VTABLE));
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_NULL_FUNC }, false> {
    #[inline]
    pub unsafe fn construct_trap_null_func(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".p(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_NULL_FUNC,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_UNLESS_OPERATOR_TRAP_NULL_FUNC_NO_HAS_FRAME_STATE_VTABLE));
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_NULL_FUNC }, true> {
    #[inline]
    pub unsafe fn construct_trap_null_func(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".p(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_NULL_FUNC,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_UNLESS_OPERATOR_TRAP_NULL_FUNC_HAS_FRAME_STATE_VTABLE));
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_REM_BY_ZERO }, false> {
    #[inline]
    pub unsafe fn construct_trap_rem_by_zero(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".p(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_REM_BY_ZERO,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_UNLESS_OPERATOR_TRAP_REM_BY_ZERO_NO_HAS_FRAME_STATE_VTABLE));
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_REM_BY_ZERO }, true> {
    #[inline]
    pub unsafe fn construct_trap_rem_by_zero(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".p(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_REM_BY_ZERO,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_UNLESS_OPERATOR_TRAP_REM_BY_ZERO_HAS_FRAME_STATE_VTABLE));
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, false> {
    #[inline]
    pub unsafe fn construct_trap_table_out_of_bounds(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".p(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_TABLE_OUT_OF_BOUNDS,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_UNLESS_OPERATOR_TRAP_TABLE_OUT_OF_BOUNDS_NO_HAS_FRAME_STATE_VTABLE));
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, true> {
    #[inline]
    pub unsafe fn construct_trap_table_out_of_bounds(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".p(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_TABLE_OUT_OF_BOUNDS,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_UNLESS_OPERATOR_TRAP_TABLE_OUT_OF_BOUNDS_HAS_FRAME_STATE_VTABLE));
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_UNREACHABLE }, false> {
    #[inline]
    pub unsafe fn construct_trap_unreachable(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".p(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_UNREACHABLE,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_UNLESS_OPERATOR_TRAP_UNREACHABLE_NO_HAS_FRAME_STATE_VTABLE));
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_UNREACHABLE }, true> {
    #[inline]
    pub unsafe fn construct_trap_unreachable(&self) {
        <Operator1<i32>>::construct_trap_id(
            self,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".p(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_UNREACHABLE,
        );
        self.m().vptr = Ptr::new(rt::table!(TRAP_UNLESS_OPERATOR_TRAP_UNREACHABLE_HAS_FRAME_STATE_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapUnlessOperatorVtable<const TRAP_ID: i32, const HAS_FRAME_STATE: bool> {
    pub destroy: unsafe fn(*mut TrapUnlessOperator<TRAP_ID, HAS_FRAME_STATE>),
    pub delete: unsafe fn(*mut TrapUnlessOperator<TRAP_ID, HAS_FRAME_STATE>),
    pub equals: unsafe fn(*const TrapUnlessOperator<TRAP_ID, HAS_FRAME_STATE>, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const TrapUnlessOperator<TRAP_ID, HAS_FRAME_STATE>) -> usize,
    pub print_to_impl: unsafe fn(*const TrapUnlessOperator<TRAP_ID, HAS_FRAME_STATE>, *mut ostream, i32),
    pub print_parameter: unsafe fn(*const TrapUnlessOperator<TRAP_ID, HAS_FRAME_STATE>, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhiOperator<const REP: u8, const INPUT_COUNT: i32> {
    pub base: Operator1<MachineRepresentation>,
}

rt::derives!([const REP: u8, const INPUT_COUNT: i32] PhiOperator<REP, INPUT_COUNT>, base: Operator1<MachineRepresentation>);

impl PhiOperator<{ MachineRepresentation::Bit as u8 }, 2> {
    /// parameter
    #[inline]
    pub unsafe fn construct_2_bit(&self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            self,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".p(),
            2,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Bit,
        );
        self.m().vptr = Ptr::new(rt::table!(PHI_OPERATOR_2_BIT_VTABLE));
    }
}

impl PhiOperator<{ MachineRepresentation::Float64 as u8 }, 2> {
    #[inline]
    pub unsafe fn construct_2_float64(&self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            self,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".p(),
            2,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Float64,
        );
        self.m().vptr = Ptr::new(rt::table!(PHI_OPERATOR_2_FLOAT64_VTABLE));
    }
}

impl PhiOperator<{ MachineRepresentation::Tagged as u8 }, 1> {
    #[inline]
    pub unsafe fn construct_1(&self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            self,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".p(),
            1,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Tagged,
        );
        self.m().vptr = Ptr::new(rt::table!(PHI_OPERATOR_1_VTABLE));
    }
}

impl PhiOperator<{ MachineRepresentation::Tagged as u8 }, 2> {
    #[inline]
    pub unsafe fn construct_2_tagged(&self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            self,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".p(),
            2,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Tagged,
        );
        self.m().vptr = Ptr::new(rt::table!(PHI_OPERATOR_2_TAGGED_VTABLE));
    }
}

impl PhiOperator<{ MachineRepresentation::Tagged as u8 }, 3> {
    #[inline]
    pub unsafe fn construct_3(&self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            self,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".p(),
            3,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Tagged,
        );
        self.m().vptr = Ptr::new(rt::table!(PHI_OPERATOR_3_VTABLE));
    }
}

impl PhiOperator<{ MachineRepresentation::Tagged as u8 }, 4> {
    #[inline]
    pub unsafe fn construct_4(&self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            self,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".p(),
            4,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Tagged,
        );
        self.m().vptr = Ptr::new(rt::table!(PHI_OPERATOR_4_VTABLE));
    }
}

impl PhiOperator<{ MachineRepresentation::Tagged as u8 }, 5> {
    #[inline]
    pub unsafe fn construct_5(&self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            self,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".p(),
            5,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Tagged,
        );
        self.m().vptr = Ptr::new(rt::table!(PHI_OPERATOR_5_VTABLE));
    }
}

impl PhiOperator<{ MachineRepresentation::Tagged as u8 }, 6> {
    #[inline]
    pub unsafe fn construct_6(&self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            self,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".p(),
            6,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Tagged,
        );
        self.m().vptr = Ptr::new(rt::table!(PHI_OPERATOR_6_VTABLE));
    }
}

impl PhiOperator<{ MachineRepresentation::Word32 as u8 }, 2> {
    #[inline]
    pub unsafe fn construct_2_word32(&self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            self,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".p(),
            2,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Word32,
        );
        self.m().vptr = Ptr::new(rt::table!(PHI_OPERATOR_2_WORD32_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhiOperatorVtable<const REP: u8, const INPUT_COUNT: i32> {
    pub destroy: unsafe fn(*mut PhiOperator<REP, INPUT_COUNT>),
    pub delete: unsafe fn(*mut PhiOperator<REP, INPUT_COUNT>),
    pub equals: unsafe fn(*const PhiOperator<REP, INPUT_COUNT>, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const PhiOperator<REP, INPUT_COUNT>) -> usize,
    pub print_to_impl: unsafe fn(*const PhiOperator<REP, INPUT_COUNT>, *mut ostream, i32),
    pub print_parameter: unsafe fn(*const PhiOperator<REP, INPUT_COUNT>, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InductionVariablePhiOperator<const INPUT_COUNT: i32> {
    pub base: Operator,
}

rt::derives!([const INPUT_COUNT: i32] InductionVariablePhiOperator<INPUT_COUNT>, base: Operator);

impl InductionVariablePhiOperator<4> {
    /// counts
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::InductionVariablePhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"InductionVariablePhi".p(),
            4,
            0,
            1,
            1,
            0,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(INDUCTION_VARIABLE_PHI_OPERATOR_4_VTABLE));
    }
}

impl InductionVariablePhiOperator<5> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::InductionVariablePhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"InductionVariablePhi".p(),
            5,
            0,
            1,
            1,
            0,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(INDUCTION_VARIABLE_PHI_OPERATOR_5_VTABLE));
    }
}

impl InductionVariablePhiOperator<6> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::InductionVariablePhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"InductionVariablePhi".p(),
            6,
            0,
            1,
            1,
            0,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(INDUCTION_VARIABLE_PHI_OPERATOR_6_VTABLE));
    }
}

impl InductionVariablePhiOperator<7> {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::InductionVariablePhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"InductionVariablePhi".p(),
            7,
            0,
            1,
            1,
            0,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(INDUCTION_VARIABLE_PHI_OPERATOR_7_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InductionVariablePhiOperatorVtable<const INPUT_COUNT: i32> {
    pub destroy: unsafe fn(*mut InductionVariablePhiOperator<INPUT_COUNT>),
    pub delete: unsafe fn(*mut InductionVariablePhiOperator<INPUT_COUNT>),
    pub equals: unsafe fn(*const InductionVariablePhiOperator<INPUT_COUNT>, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const InductionVariablePhiOperator<INPUT_COUNT>) -> usize,
    pub print_to_impl: unsafe fn(*const InductionVariablePhiOperator<INPUT_COUNT>, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterOperator<const INDEX: i32> {
    pub base: Operator1<ParameterInfo>,
}

rt::derives!([const INDEX: i32] ParameterOperator<INDEX>, base: Operator1<ParameterInfo>);

impl ParameterOperator<0> {
    /// parameter and name
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            self,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".p(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(0, Ptr::null()),
        );
        self.m().vptr = Ptr::new(rt::table!(PARAMETER_OPERATOR_0_VTABLE));
    }
}

impl ParameterOperator<1> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            self,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".p(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(1, Ptr::null()),
        );
        self.m().vptr = Ptr::new(rt::table!(PARAMETER_OPERATOR_1_VTABLE));
    }
}

impl ParameterOperator<2> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            self,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".p(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(2, Ptr::null()),
        );
        self.m().vptr = Ptr::new(rt::table!(PARAMETER_OPERATOR_2_VTABLE));
    }
}

impl ParameterOperator<3> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            self,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".p(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(3, Ptr::null()),
        );
        self.m().vptr = Ptr::new(rt::table!(PARAMETER_OPERATOR_3_VTABLE));
    }
}

impl ParameterOperator<4> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            self,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".p(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(4, Ptr::null()),
        );
        self.m().vptr = Ptr::new(rt::table!(PARAMETER_OPERATOR_4_VTABLE));
    }
}

impl ParameterOperator<5> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            self,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".p(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(5, Ptr::null()),
        );
        self.m().vptr = Ptr::new(rt::table!(PARAMETER_OPERATOR_5_VTABLE));
    }
}

impl ParameterOperator<6> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            self,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".p(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(6, Ptr::null()),
        );
        self.m().vptr = Ptr::new(rt::table!(PARAMETER_OPERATOR_6_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterOperatorVtable<const INDEX: i32> {
    pub destroy: unsafe fn(*mut ParameterOperator<INDEX>),
    pub delete: unsafe fn(*mut ParameterOperator<INDEX>),
    pub equals: unsafe fn(*const ParameterOperator<INDEX>, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const ParameterOperator<INDEX>) -> usize,
    pub print_to_impl: unsafe fn(*const ParameterOperator<INDEX>, *mut ostream, i32),
    pub print_parameter: unsafe fn(*const ParameterOperator<INDEX>, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProjectionOperator<const INDEX: usize> {
    pub base: Operator1<usize>,
}

rt::derives!([const INDEX: usize] ProjectionOperator<INDEX>, base: Operator1<usize>);

impl ProjectionOperator<0> {
    /// parameter
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<usize>>::construct_usize(
            self,
            /* opcode */ IrOpcodeValue::Projection as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"Projection".p(),
            1,
            0,
            1,
            1,
            0,
            /* counts, */ 0,
            0,
        );
        self.m().vptr = Ptr::new(rt::table!(PROJECTION_OPERATOR_0_VTABLE));
    }
}

impl ProjectionOperator<1> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<usize>>::construct_usize(
            self,
            /* opcode */ IrOpcodeValue::Projection as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"Projection".p(),
            1,
            0,
            1,
            1,
            0,
            /* counts, */ 0,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(PROJECTION_OPERATOR_1_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProjectionOperatorVtable<const INDEX: usize> {
    pub destroy: unsafe fn(*mut ProjectionOperator<INDEX>),
    pub delete: unsafe fn(*mut ProjectionOperator<INDEX>),
    pub equals: unsafe fn(*const ProjectionOperator<INDEX>, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const ProjectionOperator<INDEX>) -> usize,
    pub print_to_impl: unsafe fn(*const ProjectionOperator<INDEX>, *mut ostream, i32),
    pub print_parameter: unsafe fn(*const ProjectionOperator<INDEX>, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesOperator<const INPUT_COUNT: i32> {
    pub base: Operator1<SparseInputMask>,
}

rt::derives!([const INPUT_COUNT: i32] StateValuesOperator<INPUT_COUNT>, base: Operator1<SparseInputMask>);

impl StateValuesOperator<0> {
    /// parameter
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            self,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".p(),
            0,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        self.m().vptr = Ptr::new(rt::table!(STATE_VALUES_OPERATOR_0_VTABLE));
    }
}

impl StateValuesOperator<10> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            self,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".p(),
            10,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        self.m().vptr = Ptr::new(rt::table!(STATE_VALUES_OPERATOR_10_VTABLE));
    }
}

impl StateValuesOperator<11> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            self,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".p(),
            11,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        self.m().vptr = Ptr::new(rt::table!(STATE_VALUES_OPERATOR_11_VTABLE));
    }
}

impl StateValuesOperator<12> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            self,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".p(),
            12,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        self.m().vptr = Ptr::new(rt::table!(STATE_VALUES_OPERATOR_12_VTABLE));
    }
}

impl StateValuesOperator<13> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            self,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".p(),
            13,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        self.m().vptr = Ptr::new(rt::table!(STATE_VALUES_OPERATOR_13_VTABLE));
    }
}

impl StateValuesOperator<14> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            self,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".p(),
            14,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        self.m().vptr = Ptr::new(rt::table!(STATE_VALUES_OPERATOR_14_VTABLE));
    }
}

impl StateValuesOperator<1> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            self,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".p(),
            1,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        self.m().vptr = Ptr::new(rt::table!(STATE_VALUES_OPERATOR_1_VTABLE));
    }
}

impl StateValuesOperator<2> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            self,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".p(),
            2,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        self.m().vptr = Ptr::new(rt::table!(STATE_VALUES_OPERATOR_2_VTABLE));
    }
}

impl StateValuesOperator<3> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            self,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".p(),
            3,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        self.m().vptr = Ptr::new(rt::table!(STATE_VALUES_OPERATOR_3_VTABLE));
    }
}

impl StateValuesOperator<4> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            self,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".p(),
            4,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        self.m().vptr = Ptr::new(rt::table!(STATE_VALUES_OPERATOR_4_VTABLE));
    }
}

impl StateValuesOperator<5> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            self,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".p(),
            5,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        self.m().vptr = Ptr::new(rt::table!(STATE_VALUES_OPERATOR_5_VTABLE));
    }
}

impl StateValuesOperator<6> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            self,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".p(),
            6,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        self.m().vptr = Ptr::new(rt::table!(STATE_VALUES_OPERATOR_6_VTABLE));
    }
}

impl StateValuesOperator<7> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            self,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".p(),
            7,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        self.m().vptr = Ptr::new(rt::table!(STATE_VALUES_OPERATOR_7_VTABLE));
    }
}

impl StateValuesOperator<8> {
    #[inline]
    pub unsafe fn construct(&self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            self,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".p(),
            8,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        self.m().vptr = Ptr::new(rt::table!(STATE_VALUES_OPERATOR_8_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesOperatorVtable<const INPUT_COUNT: i32> {
    pub destroy: unsafe fn(*mut StateValuesOperator<INPUT_COUNT>),
    pub delete: unsafe fn(*mut StateValuesOperator<INPUT_COUNT>),
    pub equals: unsafe fn(*const StateValuesOperator<INPUT_COUNT>, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const StateValuesOperator<INPUT_COUNT>) -> usize,
    pub print_to_impl: unsafe fn(*const StateValuesOperator<INPUT_COUNT>, *mut ostream, i32),
    pub print_parameter: unsafe fn(*const StateValuesOperator<INPUT_COUNT>, *mut ostream, i32),
}

impl CheckpointOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl DeadOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl FinishRegionOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl IfExceptionOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl IfFalseOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl IfSuccessOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl IfTrueOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl LoopExitEffectOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl LoopExitOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl PlugOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl RetainOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl TerminateOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl ThrowOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl UnreachableOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

pub static CHECKPOINT_OPERATOR_VTABLE: rt::Const<(rt::VTable<CheckpointOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CheckpointOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<CheckpointOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static DEAD_OPERATOR_VTABLE: rt::Const<(rt::VTable<DeadOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeadOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<DeadOperator>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static FINISH_REGION_OPERATOR_VTABLE: rt::Const<(rt::VTable<FinishRegionOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FinishRegionOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<FinishRegionOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static IF_EXCEPTION_OPERATOR_VTABLE: rt::Const<(rt::VTable<IfExceptionOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IfExceptionOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<IfExceptionOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static IF_FALSE_OPERATOR_VTABLE: rt::Const<(rt::VTable<IfFalseOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IfFalseOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<IfFalseOperator>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static IF_SUCCESS_OPERATOR_VTABLE: rt::Const<(rt::VTable<IfSuccessOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IfSuccessOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<IfSuccessOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static IF_TRUE_OPERATOR_VTABLE: rt::Const<(rt::VTable<IfTrueOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IfTrueOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<IfTrueOperator>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static LOOP_EXIT_EFFECT_OPERATOR_VTABLE: rt::Const<(rt::VTable<LoopExitEffectOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoopExitEffectOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<LoopExitEffectOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static LOOP_EXIT_OPERATOR_VTABLE: rt::Const<(rt::VTable<LoopExitOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopExitOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<LoopExitOperator>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static PLUG_OPERATOR_VTABLE: rt::Const<(rt::VTable<PlugOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PlugOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<PlugOperator>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static RETAIN_OPERATOR_VTABLE: rt::Const<(rt::VTable<RetainOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RetainOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<RetainOperator>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TERMINATE_OPERATOR_VTABLE: rt::Const<(rt::VTable<TerminateOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TerminateOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<TerminateOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static THROW_OPERATOR_VTABLE: rt::Const<(rt::VTable<ThrowOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThrowOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ThrowOperator>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static UNREACHABLE_OPERATOR_VTABLE: rt::Const<(rt::VTable<UnreachableOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UnreachableOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<UnreachableOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

impl<const INPUT_COUNT: usize> EndOperator<INPUT_COUNT> {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

pub static END_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<EndOperatorVtable<1>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EndOperatorVtable::<1> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<EndOperator<1>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static END_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<EndOperatorVtable<2>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EndOperatorVtable::<2> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<EndOperator<2>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static END_OPERATOR_3_VTABLE: rt::Const<(rt::VTable<EndOperatorVtable<3>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EndOperatorVtable::<3> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<EndOperator<3>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static END_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<EndOperatorVtable<4>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EndOperatorVtable::<4> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<EndOperator<4>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static END_OPERATOR_5_VTABLE: rt::Const<(rt::VTable<EndOperatorVtable<5>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EndOperatorVtable::<5> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<EndOperator<5>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static END_OPERATOR_6_VTABLE: rt::Const<(rt::VTable<EndOperatorVtable<6>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EndOperatorVtable::<6> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<EndOperator<6>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static END_OPERATOR_7_VTABLE: rt::Const<(rt::VTable<EndOperatorVtable<7>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EndOperatorVtable::<7> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<EndOperator<7>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static END_OPERATOR_8_VTABLE: rt::Const<(rt::VTable<EndOperatorVtable<8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EndOperatorVtable::<8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<EndOperator<8>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

impl<const VALUE_INPUT_COUNT: usize> ReturnOperator<VALUE_INPUT_COUNT> {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

pub static RETURN_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<ReturnOperatorVtable<1>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ReturnOperatorVtable::<1> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ReturnOperator<1>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static RETURN_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<ReturnOperatorVtable<2>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ReturnOperatorVtable::<2> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ReturnOperator<2>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static RETURN_OPERATOR_3_VTABLE: rt::Const<(rt::VTable<ReturnOperatorVtable<3>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ReturnOperatorVtable::<3> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ReturnOperator<3>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static RETURN_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<ReturnOperatorVtable<4>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ReturnOperatorVtable::<4> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ReturnOperator<4>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

impl<const SEMANTICS: i32, const HINT: u8> BranchOperator<SEMANTICS, HINT> {
    #[inline]
    pub unsafe fn destroy(&self) { <Operator1<BranchParameters>>::destroy(self); }
}

pub static BRANCH_OPERATOR_JS_FALSE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable<{ BranchSemantics::JS as i32 }, { BranchHint::False as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BranchOperatorVtable::<{ BranchSemantics::JS as i32 }, { BranchHint::False as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<BranchOperator<{ BranchSemantics::JS as i32 }, { BranchHint::False as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<BranchParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<BranchParameters>).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<BranchParameters>)
                .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<BranchParameters>)
                .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static BRANCH_OPERATOR_JS_NONE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable<{ BranchSemantics::JS as i32 }, { BranchHint::None as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BranchOperatorVtable::<{ BranchSemantics::JS as i32 }, { BranchHint::None as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<BranchOperator<{ BranchSemantics::JS as i32 }, { BranchHint::None as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<BranchParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<BranchParameters>).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<BranchParameters>)
                .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<BranchParameters>)
                .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static BRANCH_OPERATOR_JS_TRUE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable<{ BranchSemantics::JS as i32 }, { BranchHint::True as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BranchOperatorVtable::<{ BranchSemantics::JS as i32 }, { BranchHint::True as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<BranchOperator<{ BranchSemantics::JS as i32 }, { BranchHint::True as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<BranchParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<BranchParameters>).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<BranchParameters>)
                .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<BranchParameters>)
                .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static BRANCH_OPERATOR_MACHINE_FALSE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable<{ BranchSemantics::Machine as i32 }, { BranchHint::False as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BranchOperatorVtable::<{ BranchSemantics::Machine as i32 }, { BranchHint::False as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<BranchOperator<{ BranchSemantics::Machine as i32 }, { BranchHint::False as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<BranchParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<BranchParameters>).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<BranchParameters>)
                .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<BranchParameters>)
                .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static BRANCH_OPERATOR_MACHINE_NONE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable<{ BranchSemantics::Machine as i32 }, { BranchHint::None as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BranchOperatorVtable::<{ BranchSemantics::Machine as i32 }, { BranchHint::None as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<BranchOperator<{ BranchSemantics::Machine as i32 }, { BranchHint::None as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<BranchParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<BranchParameters>).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<BranchParameters>)
                .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<BranchParameters>)
                .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static BRANCH_OPERATOR_MACHINE_TRUE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable<{ BranchSemantics::Machine as i32 }, { BranchHint::True as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BranchOperatorVtable::<{ BranchSemantics::Machine as i32 }, { BranchHint::True as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<BranchOperator<{ BranchSemantics::Machine as i32 }, { BranchHint::True as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<BranchParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<BranchParameters>).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<BranchParameters>)
                .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<BranchParameters>)
                .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static BRANCH_OPERATOR_UNSPECIFIED_FALSE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable<{ BranchSemantics::Unspecified as i32 }, { BranchHint::False as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BranchOperatorVtable::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::False as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<BranchOperator<{ BranchSemantics::Unspecified as i32 }, { BranchHint::False as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<BranchParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<BranchParameters>).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<BranchParameters>)
                .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<BranchParameters>)
                .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static BRANCH_OPERATOR_UNSPECIFIED_NONE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable<{ BranchSemantics::Unspecified as i32 }, { BranchHint::None as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BranchOperatorVtable::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::None as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<BranchOperator<{ BranchSemantics::Unspecified as i32 }, { BranchHint::None as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<BranchParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<BranchParameters>).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<BranchParameters>)
                .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<BranchParameters>)
                .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static BRANCH_OPERATOR_UNSPECIFIED_TRUE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable<{ BranchSemantics::Unspecified as i32 }, { BranchHint::True as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BranchOperatorVtable::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::True as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<BranchOperator<{ BranchSemantics::Unspecified as i32 }, { BranchHint::True as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<BranchParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<BranchParameters>).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<BranchParameters>)
                .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<BranchParameters>)
                .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

impl<const EFFECT_INPUT_COUNT: i32> EffectPhiOperator<EFFECT_INPUT_COUNT> {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

pub static EFFECT_PHI_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<EffectPhiOperatorVtable<1>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EffectPhiOperatorVtable::<1> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<EffectPhiOperator<1>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static EFFECT_PHI_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<EffectPhiOperatorVtable<2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EffectPhiOperatorVtable::<2> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<EffectPhiOperator<2>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static EFFECT_PHI_OPERATOR_3_VTABLE: rt::Const<(rt::VTable<EffectPhiOperatorVtable<3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EffectPhiOperatorVtable::<3> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<EffectPhiOperator<3>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static EFFECT_PHI_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<EffectPhiOperatorVtable<4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EffectPhiOperatorVtable::<4> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<EffectPhiOperator<4>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static EFFECT_PHI_OPERATOR_5_VTABLE: rt::Const<(rt::VTable<EffectPhiOperatorVtable<5>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EffectPhiOperatorVtable::<5> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<EffectPhiOperator<5>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static EFFECT_PHI_OPERATOR_6_VTABLE: rt::Const<(rt::VTable<EffectPhiOperatorVtable<6>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EffectPhiOperatorVtable::<6> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<EffectPhiOperator<6>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

impl<const REGION_OBSERVABILITY: u8> BeginRegionOperator<REGION_OBSERVABILITY> {
    #[inline]
    pub unsafe fn destroy(&self) { <Operator1<RegionObservability>>::destroy(self); }
}

pub static BEGIN_REGION_OPERATOR_NOT_OBSERVABLE_VTABLE: rt::Const<(
    rt::VTable<BeginRegionOperatorVtable<{ RegionObservability::NotObservable as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BeginRegionOperatorVtable::<{ RegionObservability::NotObservable as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<BeginRegionOperator<{ RegionObservability::NotObservable as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<RegionObservability>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<RegionObservability>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<RegionObservability>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<RegionObservability>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static BEGIN_REGION_OPERATOR_OBSERVABLE_VTABLE: rt::Const<(
    rt::VTable<BeginRegionOperatorVtable<{ RegionObservability::Observable as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BeginRegionOperatorVtable::<{ RegionObservability::Observable as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<BeginRegionOperator<{ RegionObservability::Observable as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<RegionObservability>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<RegionObservability>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<RegionObservability>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<RegionObservability>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

impl<const INPUT_COUNT: usize> LoopOperator<INPUT_COUNT> {
    #[inline]
    pub unsafe fn destroy(&self) { <Operator1<FeedbackSource>>::destroy(self); }
}

pub static LOOP_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<LoopOperatorVtable<1>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopOperatorVtable::<1> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<LoopOperator<1>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<FeedbackSource>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<FeedbackSource>).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<FeedbackSource>)
                .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<FeedbackSource>)
                .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static LOOP_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<LoopOperatorVtable<2>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoopOperatorVtable::<2> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<LoopOperator<2>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<FeedbackSource>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<FeedbackSource>).hash_code_2() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<FeedbackSource>)
                .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<FeedbackSource>)
                .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

impl<const INPUT_COUNT: usize> MergeOperator<INPUT_COUNT> {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

pub static MERGE_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<MergeOperatorVtable<1>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeOperatorVtable::<1> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<MergeOperator<1>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static MERGE_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<MergeOperatorVtable<2>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeOperatorVtable::<2> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<MergeOperator<2>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static MERGE_OPERATOR_3_VTABLE: rt::Const<(rt::VTable<MergeOperatorVtable<3>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeOperatorVtable::<3> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<MergeOperator<3>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static MERGE_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<MergeOperatorVtable<4>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeOperatorVtable::<4> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<MergeOperator<4>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static MERGE_OPERATOR_5_VTABLE: rt::Const<(rt::VTable<MergeOperatorVtable<5>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeOperatorVtable::<5> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<MergeOperator<5>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static MERGE_OPERATOR_6_VTABLE: rt::Const<(rt::VTable<MergeOperatorVtable<6>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeOperatorVtable::<6> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<MergeOperator<6>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static MERGE_OPERATOR_7_VTABLE: rt::Const<(rt::VTable<MergeOperatorVtable<7>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeOperatorVtable::<7> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<MergeOperator<7>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static MERGE_OPERATOR_8_VTABLE: rt::Const<(rt::VTable<MergeOperatorVtable<8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MergeOperatorVtable::<8> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<MergeOperator<8>>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static LOOP_EXIT_VALUE_OPERATOR_VTABLE: rt::Const<(rt::VTable<LoopExitValueOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoopExitValueOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<LoopExitValueOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<MachineRepresentation>).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<MachineRepresentation>).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<MachineRepresentation>)
                    .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<MachineRepresentation>)
                    .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

impl<const REASON: u8> DeoptimizeOperator<REASON> {
    #[inline]
    pub unsafe fn destroy(&self) { <Operator1<DeoptimizeParameters>>::destroy(self); }
}

pub static DEOPTIMIZE_OPERATOR_INSUFFICIENT_TYPE_FEEDBACK_FOR_GENERIC_KEYED_ACCESS_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeOperatorVtable<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizeOperatorVtable::<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<DeoptimizeOperator<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess as u8 }>>(
                ),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).hash_code_3() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static DEOPTIMIZE_OPERATOR_INSUFFICIENT_TYPE_FEEDBACK_FOR_GENERIC_NAMED_ACCESS_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeOperatorVtable<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizeOperatorVtable::<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<DeoptimizeOperator<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess as u8 }>>(
                ),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).hash_code_3() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static DEOPTIMIZE_OPERATOR_MINUS_ZERO_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeOperatorVtable<{ DeoptimizeReason::MinusZero as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizeOperatorVtable::<{ DeoptimizeReason::MinusZero as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<DeoptimizeOperator<{ DeoptimizeReason::MinusZero as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).hash_code_3() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static DEOPTIMIZE_OPERATOR_WRONG_MAP_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeOperatorVtable<{ DeoptimizeReason::WrongMap as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizeOperatorVtable::<{ DeoptimizeReason::WrongMap as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<DeoptimizeOperator<{ DeoptimizeReason::WrongMap as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).hash_code_3() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

impl<const REASON: u8> DeoptimizeIfOperator<REASON> {
    #[inline]
    pub unsafe fn destroy(&self) { <Operator1<DeoptimizeParameters>>::destroy(self); }
}

pub static DEOPTIMIZE_IF_OPERATOR_DIVISION_BY_ZERO_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeIfOperatorVtable<{ DeoptimizeReason::DivisionByZero as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizeIfOperatorVtable::<{ DeoptimizeReason::DivisionByZero as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<DeoptimizeIfOperator<{ DeoptimizeReason::DivisionByZero as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).hash_code_3() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static DEOPTIMIZE_IF_OPERATOR_HOLE_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeIfOperatorVtable<{ DeoptimizeReason::Hole as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizeIfOperatorVtable::<{ DeoptimizeReason::Hole as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<DeoptimizeIfOperator<{ DeoptimizeReason::Hole as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).hash_code_3() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static DEOPTIMIZE_IF_OPERATOR_MINUS_ZERO_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeIfOperatorVtable<{ DeoptimizeReason::MinusZero as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizeIfOperatorVtable::<{ DeoptimizeReason::MinusZero as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<DeoptimizeIfOperator<{ DeoptimizeReason::MinusZero as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).hash_code_3() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static DEOPTIMIZE_IF_OPERATOR_OVERFLOW_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeIfOperatorVtable<{ DeoptimizeReason::Overflow as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizeIfOperatorVtable::<{ DeoptimizeReason::Overflow as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<DeoptimizeIfOperator<{ DeoptimizeReason::Overflow as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).hash_code_3() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static DEOPTIMIZE_IF_OPERATOR_SMI_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeIfOperatorVtable<{ DeoptimizeReason::Smi as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizeIfOperatorVtable::<{ DeoptimizeReason::Smi as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<DeoptimizeIfOperator<{ DeoptimizeReason::Smi as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).hash_code_3() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

impl<const REASON: u8> DeoptimizeUnlessOperator<REASON> {
    #[inline]
    pub unsafe fn destroy(&self) { <Operator1<DeoptimizeParameters>>::destroy(self); }
}

pub static DEOPTIMIZE_UNLESS_OPERATOR_LOST_PRECISION_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperatorVtable<{ DeoptimizeReason::LostPrecision as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizeUnlessOperatorVtable::<{ DeoptimizeReason::LostPrecision as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::LostPrecision as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).hash_code_3() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_LOST_PRECISION_OR_NAN_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperatorVtable<{ DeoptimizeReason::LostPrecisionOrNaN as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizeUnlessOperatorVtable::<{ DeoptimizeReason::LostPrecisionOrNaN as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::LostPrecisionOrNaN as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).hash_code_3() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_NOT_A_HEAP_NUMBER_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperatorVtable<{ DeoptimizeReason::NotAHeapNumber as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizeUnlessOperatorVtable::<{ DeoptimizeReason::NotAHeapNumber as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::NotAHeapNumber as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).hash_code_3() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_NOT_A_NUMBER_OR_ODDBALL_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperatorVtable<{ DeoptimizeReason::NotANumberOrOddball as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizeUnlessOperatorVtable::<{ DeoptimizeReason::NotANumberOrOddball as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::NotANumberOrOddball as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).hash_code_3() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_NOT_A_SMI_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperatorVtable<{ DeoptimizeReason::NotASmi as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizeUnlessOperatorVtable::<{ DeoptimizeReason::NotASmi as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::NotASmi as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).hash_code_3() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_OUT_OF_BOUNDS_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperatorVtable<{ DeoptimizeReason::OutOfBounds as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizeUnlessOperatorVtable::<{ DeoptimizeReason::OutOfBounds as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::OutOfBounds as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).hash_code_3() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_WRONG_INSTANCE_TYPE_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperatorVtable<{ DeoptimizeReason::WrongInstanceType as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizeUnlessOperatorVtable::<{ DeoptimizeReason::WrongInstanceType as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::WrongInstanceType as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).hash_code_3() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_WRONG_MAP_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperatorVtable<{ DeoptimizeReason::WrongMap as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizeUnlessOperatorVtable::<{ DeoptimizeReason::WrongMap as u8 }> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::WrongMap as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).equals_2(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>).hash_code_3() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<DeoptimizeParameters>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

impl<const TRAP_ID: i32, const HAS_FRAME_STATE: bool> TrapIfOperator<TRAP_ID, HAS_FRAME_STATE> {
    #[inline]
    pub unsafe fn destroy(&self) { <Operator1<i32>>::destroy(self); }
}

pub static TRAP_IF_OPERATOR_TRAP_DIV_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapIfOperatorVtable<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapIfOperatorVtable::<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapIfOperator<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_IF_OPERATOR_TRAP_DIV_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapIfOperatorVtable<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapIfOperatorVtable::<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapIfOperator<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_IF_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapIfOperatorVtable<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapIfOperatorVtable::<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapIfOperator<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_IF_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapIfOperatorVtable<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapIfOperatorVtable::<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapIfOperator<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

impl<const TRAP_ID: i32, const HAS_FRAME_STATE: bool> TrapUnlessOperator<TRAP_ID, HAS_FRAME_STATE> {
    #[inline]
    pub unsafe fn destroy(&self) { <Operator1<i32>>::destroy(self); }
}

pub static TRAP_UNLESS_OPERATOR_TRAP_DIV_BY_ZERO_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_DIV_BY_ZERO }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_DIV_BY_ZERO }, false> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_DIV_BY_ZERO }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_DIV_BY_ZERO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_DIV_BY_ZERO }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_DIV_BY_ZERO }, true> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_DIV_BY_ZERO }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_DIV_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_DIV_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_FUNC_SIG_MISMATCH_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, false> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_FUNC_SIG_MISMATCH_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, true> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_MEM_OUT_OF_BOUNDS_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, false> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_MEM_OUT_OF_BOUNDS_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, true> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_NULL_FUNC_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_NULL_FUNC }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_NULL_FUNC }, false> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_NULL_FUNC }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_NULL_FUNC_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_NULL_FUNC }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_NULL_FUNC }, true> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_NULL_FUNC }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_REM_BY_ZERO_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_REM_BY_ZERO }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_REM_BY_ZERO }, false> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_REM_BY_ZERO }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_REM_BY_ZERO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_REM_BY_ZERO }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_REM_BY_ZERO }, true> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_REM_BY_ZERO }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_TABLE_OUT_OF_BOUNDS_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, false> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_TABLE_OUT_OF_BOUNDS_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, true> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_UNREACHABLE_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_UNREACHABLE }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_UNREACHABLE }, false> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_UNREACHABLE }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_UNREACHABLE_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_UNREACHABLE }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_UNREACHABLE }, true> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_UNREACHABLE }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<i32>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<i32>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<i32>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

impl<const REP: u8, const INPUT_COUNT: i32> PhiOperator<REP, INPUT_COUNT> {
    #[inline]
    pub unsafe fn destroy(&self) { <Operator1<MachineRepresentation>>::destroy(self); }
}

pub static PHI_OPERATOR_2_BIT_VTABLE: rt::Const<(
    rt::VTable<PhiOperatorVtable<{ MachineRepresentation::Bit as u8 }, 2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PhiOperatorVtable::<{ MachineRepresentation::Bit as u8 }, 2> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<PhiOperator<{ MachineRepresentation::Bit as u8 }, 2>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<MachineRepresentation>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<MachineRepresentation>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<MachineRepresentation>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<MachineRepresentation>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static PHI_OPERATOR_2_FLOAT64_VTABLE: rt::Const<(
    rt::VTable<PhiOperatorVtable<{ MachineRepresentation::Float64 as u8 }, 2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PhiOperatorVtable::<{ MachineRepresentation::Float64 as u8 }, 2> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<PhiOperator<{ MachineRepresentation::Float64 as u8 }, 2>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<MachineRepresentation>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<MachineRepresentation>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<MachineRepresentation>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<MachineRepresentation>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static PHI_OPERATOR_1_VTABLE: rt::Const<(
    rt::VTable<PhiOperatorVtable<{ MachineRepresentation::Tagged as u8 }, 1>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PhiOperatorVtable::<{ MachineRepresentation::Tagged as u8 }, 1> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<PhiOperator<{ MachineRepresentation::Tagged as u8 }, 1>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<MachineRepresentation>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<MachineRepresentation>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<MachineRepresentation>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<MachineRepresentation>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static PHI_OPERATOR_2_TAGGED_VTABLE: rt::Const<(
    rt::VTable<PhiOperatorVtable<{ MachineRepresentation::Tagged as u8 }, 2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PhiOperatorVtable::<{ MachineRepresentation::Tagged as u8 }, 2> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<PhiOperator<{ MachineRepresentation::Tagged as u8 }, 2>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<MachineRepresentation>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<MachineRepresentation>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<MachineRepresentation>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<MachineRepresentation>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static PHI_OPERATOR_3_VTABLE: rt::Const<(
    rt::VTable<PhiOperatorVtable<{ MachineRepresentation::Tagged as u8 }, 3>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PhiOperatorVtable::<{ MachineRepresentation::Tagged as u8 }, 3> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<PhiOperator<{ MachineRepresentation::Tagged as u8 }, 3>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<MachineRepresentation>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<MachineRepresentation>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<MachineRepresentation>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<MachineRepresentation>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static PHI_OPERATOR_4_VTABLE: rt::Const<(
    rt::VTable<PhiOperatorVtable<{ MachineRepresentation::Tagged as u8 }, 4>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PhiOperatorVtable::<{ MachineRepresentation::Tagged as u8 }, 4> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<PhiOperator<{ MachineRepresentation::Tagged as u8 }, 4>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<MachineRepresentation>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<MachineRepresentation>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<MachineRepresentation>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<MachineRepresentation>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static PHI_OPERATOR_5_VTABLE: rt::Const<(
    rt::VTable<PhiOperatorVtable<{ MachineRepresentation::Tagged as u8 }, 5>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PhiOperatorVtable::<{ MachineRepresentation::Tagged as u8 }, 5> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<PhiOperator<{ MachineRepresentation::Tagged as u8 }, 5>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<MachineRepresentation>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<MachineRepresentation>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<MachineRepresentation>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<MachineRepresentation>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static PHI_OPERATOR_6_VTABLE: rt::Const<(
    rt::VTable<PhiOperatorVtable<{ MachineRepresentation::Tagged as u8 }, 6>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PhiOperatorVtable::<{ MachineRepresentation::Tagged as u8 }, 6> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<PhiOperator<{ MachineRepresentation::Tagged as u8 }, 6>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<MachineRepresentation>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<MachineRepresentation>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<MachineRepresentation>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<MachineRepresentation>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static PHI_OPERATOR_2_WORD32_VTABLE: rt::Const<(
    rt::VTable<PhiOperatorVtable<{ MachineRepresentation::Word32 as u8 }, 2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PhiOperatorVtable::<{ MachineRepresentation::Word32 as u8 }, 2> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<PhiOperator<{ MachineRepresentation::Word32 as u8 }, 2>>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<MachineRepresentation>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<MachineRepresentation>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<MachineRepresentation>)
                .print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<MachineRepresentation>)
                .print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

impl<const INPUT_COUNT: i32> InductionVariablePhiOperator<INPUT_COUNT> {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

pub static INDUCTION_VARIABLE_PHI_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<InductionVariablePhiOperatorVtable<4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InductionVariablePhiOperatorVtable::<4> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<InductionVariablePhiOperator<4>>(),
                );
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static INDUCTION_VARIABLE_PHI_OPERATOR_5_VTABLE: rt::Const<(rt::VTable<InductionVariablePhiOperatorVtable<5>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InductionVariablePhiOperatorVtable::<5> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<InductionVariablePhiOperator<5>>(),
                );
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static INDUCTION_VARIABLE_PHI_OPERATOR_6_VTABLE: rt::Const<(rt::VTable<InductionVariablePhiOperatorVtable<6>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InductionVariablePhiOperatorVtable::<6> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<InductionVariablePhiOperator<6>>(),
                );
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static INDUCTION_VARIABLE_PHI_OPERATOR_7_VTABLE: rt::Const<(rt::VTable<InductionVariablePhiOperatorVtable<7>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InductionVariablePhiOperatorVtable::<7> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<InductionVariablePhiOperator<7>>(),
                );
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

impl<const INDEX: i32> ParameterOperator<INDEX> {
    #[inline]
    pub unsafe fn destroy(&self) { <Operator1<ParameterInfo>>::destroy(self); }
}

pub static PARAMETER_OPERATOR_0_VTABLE: rt::Const<(rt::VTable<ParameterOperatorVtable<0>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParameterOperatorVtable::<0> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ParameterOperator<0>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<ParameterInfo>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<ParameterInfo>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<ParameterInfo>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<ParameterInfo>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static PARAMETER_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<ParameterOperatorVtable<1>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParameterOperatorVtable::<1> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ParameterOperator<1>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<ParameterInfo>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<ParameterInfo>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<ParameterInfo>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<ParameterInfo>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static PARAMETER_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<ParameterOperatorVtable<2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParameterOperatorVtable::<2> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ParameterOperator<2>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<ParameterInfo>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<ParameterInfo>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<ParameterInfo>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<ParameterInfo>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static PARAMETER_OPERATOR_3_VTABLE: rt::Const<(rt::VTable<ParameterOperatorVtable<3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParameterOperatorVtable::<3> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ParameterOperator<3>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<ParameterInfo>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<ParameterInfo>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<ParameterInfo>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<ParameterInfo>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static PARAMETER_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<ParameterOperatorVtable<4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParameterOperatorVtable::<4> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ParameterOperator<4>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<ParameterInfo>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<ParameterInfo>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<ParameterInfo>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<ParameterInfo>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static PARAMETER_OPERATOR_5_VTABLE: rt::Const<(rt::VTable<ParameterOperatorVtable<5>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParameterOperatorVtable::<5> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ParameterOperator<5>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<ParameterInfo>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<ParameterInfo>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<ParameterInfo>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<ParameterInfo>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static PARAMETER_OPERATOR_6_VTABLE: rt::Const<(rt::VTable<ParameterOperatorVtable<6>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ParameterOperatorVtable::<6> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ParameterOperator<6>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<ParameterInfo>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<ParameterInfo>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<ParameterInfo>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<ParameterInfo>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

impl<const INDEX: usize> ProjectionOperator<INDEX> {
    #[inline]
    pub unsafe fn destroy(&self) { <Operator1<usize>>::destroy(self); }
}

pub static PROJECTION_OPERATOR_0_VTABLE: rt::Const<(rt::VTable<ProjectionOperatorVtable<0>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProjectionOperatorVtable::<0> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ProjectionOperator<0>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<usize>).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<usize>).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<usize>)
                    .print_to_impl_ostream_2(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<usize>)
                    .print_parameter_ostream_2(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static PROJECTION_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<ProjectionOperatorVtable<1>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProjectionOperatorVtable::<1> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ProjectionOperator<1>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<usize>).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<usize>).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<usize>)
                    .print_to_impl_ostream_2(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<usize>)
                    .print_parameter_ostream_2(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

impl<const INPUT_COUNT: i32> StateValuesOperator<INPUT_COUNT> {
    #[inline]
    pub unsafe fn destroy(&self) { <Operator1<SparseInputMask>>::destroy(self); }
}

pub static STATE_VALUES_OPERATOR_0_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<0>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StateValuesOperatorVtable::<0> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<StateValuesOperator<0>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_10_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<10>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StateValuesOperatorVtable::<10> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<StateValuesOperator<10>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_11_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<11>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StateValuesOperatorVtable::<11> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<StateValuesOperator<11>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_12_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<12>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StateValuesOperatorVtable::<12> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<StateValuesOperator<12>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_13_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<13>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StateValuesOperatorVtable::<13> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<StateValuesOperator<13>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_14_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<14>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StateValuesOperatorVtable::<14> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<StateValuesOperator<14>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<1>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StateValuesOperatorVtable::<1> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<StateValuesOperator<1>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StateValuesOperatorVtable::<2> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<StateValuesOperator<2>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_3_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StateValuesOperatorVtable::<3> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<StateValuesOperator<3>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StateValuesOperatorVtable::<4> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<StateValuesOperator<4>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_5_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<5>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StateValuesOperatorVtable::<5> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<StateValuesOperator<5>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_6_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<6>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StateValuesOperatorVtable::<6> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<StateValuesOperator<6>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_7_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<7>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StateValuesOperatorVtable::<7> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<StateValuesOperator<7>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_8_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StateValuesOperatorVtable::<8> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<StateValuesOperator<8>>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).equals_2(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<SparseInputMask>).hash_code_2() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_to_impl_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
            print_parameter: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator1<SparseInputMask>)
                    .print_parameter_ostream(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub unsafe fn get_common_operator_global_cache() -> Ptr<CommonOperatorGlobalCache> {
    if GET_COMMON_OPERATOR_GLOBAL_CACHE_OBJECT_GUARD.begin() {
        GET_COMMON_OPERATOR_GLOBAL_CACHE_OBJECT.p().construct_common_operator_global_cache();
        GET_COMMON_OPERATOR_GLOBAL_CACHE_OBJECT_GUARD.end();
    }
    GET_COMMON_OPERATOR_GLOBAL_CACHE_OBJECT.p().get()
}

pub static GET_COMMON_OPERATOR_GLOBAL_CACHE_OBJECT: rt::Global<LeakyObject<CommonOperatorGlobalCache>> =
    rt::Global::zeroed();

pub static GET_COMMON_OPERATOR_GLOBAL_CACHE_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CommonOperatorBuilder {
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().cache = get_common_operator_global_cache();
        self.m().zone = zone;
    }

    pub unsafe fn checkpoint(&self) -> Ptr<Operator> { self.cache.checkpoint_operator.p().cast() }

    pub unsafe fn dead(&self) -> Ptr<Operator> { self.cache.dead_operator.p().cast() }

    pub unsafe fn finish_region(&self) -> Ptr<Operator> { self.cache.finish_region_operator.p().cast() }

    pub unsafe fn if_exception(&self) -> Ptr<Operator> { self.cache.if_exception_operator.p().cast() }

    pub unsafe fn if_false(&self) -> Ptr<Operator> { self.cache.if_false_operator.p().cast() }

    pub unsafe fn if_success(&self) -> Ptr<Operator> { self.cache.if_success_operator.p().cast() }

    pub unsafe fn if_true(&self) -> Ptr<Operator> { self.cache.if_true_operator.p().cast() }

    pub unsafe fn loop_exit(&self) -> Ptr<Operator> { self.cache.loop_exit_operator.p().cast() }

    pub unsafe fn loop_exit_effect(&self) -> Ptr<Operator> { self.cache.loop_exit_effect_operator.p().cast() }

    /// A dummy value node temporarily used as input when the actual value doesn't
    /// matter. This operator is inserted only in SimplifiedLowering and is
    /// expected to not survive dead code elimination.
    pub unsafe fn plug(&self) -> Ptr<Operator> { self.cache.plug_operator.p().cast() }

    pub unsafe fn retain(&self) -> Ptr<Operator> { self.cache.retain_operator.p().cast() }

    pub unsafe fn terminate(&self) -> Ptr<Operator> { self.cache.terminate_operator.p().cast() }

    pub unsafe fn throw(&self) -> Ptr<Operator> { self.cache.throw_operator.p().cast() }

    pub unsafe fn unreachable(&self) -> Ptr<Operator> { self.cache.unreachable_operator.p().cast() }

    pub unsafe fn end(&self, control_input_count: usize) -> Ptr<Operator> {
        match control_input_count {
            1 => return self.cache.end1_operator.p().cast(),
            2 => return self.cache.end2_operator.p().cast(),
            3 => return self.cache.end3_operator.p().cast(),
            4 => return self.cache.end4_operator.p().cast(),
            5 => return self.cache.end5_operator.p().cast(),
            6 => return self.cache.end6_operator.p().cast(),
            7 => return self.cache.end7_operator.p().cast(),
            8 => return self.cache.end8_operator.p().cast(),
            _ => {}
        }
        // Uncached.
        // --
        // name
        // counts
        self.zone().make_operator(
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            c"End".p(),
            0,
            0,
            control_input_count,
            0,
            0,
            0,
        )
    }

    pub unsafe fn return_(&self, value_input_count: i32) -> Ptr<Operator> {
        match value_input_count {
            1 => return self.cache.return1_operator.p().cast(),
            2 => return self.cache.return2_operator.p().cast(),
            3 => return self.cache.return3_operator.p().cast(),
            4 => return self.cache.return4_operator.p().cast(),
            _ => {}
        }
        // Uncached.
        // --
        // name
        // counts
        self.zone().make_operator(
            IrOpcodeValue::Return as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
            c"Return".p(),
            value_input_count.wrapping_add(1) as usize,
            1,
            1,
            0,
            0,
            1,
        )
    }

    pub unsafe fn major_gc_for_compiler_testing(&self) -> Ptr<Operator> {
        // We put MajorGCForCompilerTesting on both the effect and the control chain
        // so that it doesn't get hoisted out of (or pushed in) branches or move
        // before/after various loads/stores.
        self.zone().make_operator(
            IrOpcodeValue::MajorGCForCompilerTesting as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
            c"MajorGCForCompilerTesting".p(),
            0,
            1,
            1,
            0,
            1,
            1,
        )
    }

    pub unsafe fn static_assert(&self, source: Ptr<i8>) -> Ptr<Operator> {
        self.zone()
            .make_operator1::<_, OpEqualTo<Ptr<i8>>, OpHash<Ptr<i8>>>(
                IrOpcodeValue::StaticAssert as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
                c"StaticAssert".p(),
                1,
                1,
                0,
                0,
                1,
                0,
                source,
            )
            .cast()
    }

    /// sl_verifier_hint is used only during SimplifiedLowering. It may be introduced
    /// during lowering to provide additional hints for the verifier. These nodes
    /// are removed at the end of SimplifiedLowering after verification.
    pub unsafe fn sl_verifier_hint(
        &self,
        semantics: Ptr<Operator>,
        override_output_type: Ptr<optional_3<Type>>,
    ) -> Ptr<Operator> {
        self.zone()
            .make_operator1::<_, OpEqualTo<SLVerifierHintParameters>, OpHash<SLVerifierHintParameters>>(
                IrOpcodeValue::SLVerifierHint as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"SLVerifierHint".p(),
                1,
                0,
                0,
                1,
                0,
                0,
                SLVerifierHintParameters::new(semantics, *override_output_type),
            )
            .cast()
    }

    /// TODO(nicohartmann@): Remove the default argument for {semantics} once all
    /// uses are updated.
    pub unsafe fn branch(&self, hint: BranchHint, semantics: BranchSemantics) -> Ptr<Operator> {
        if matches!(semantics, BranchSemantics::JS) && matches!(hint, BranchHint::None) {
            return self.cache.branch_js_none_operator.base.base.p();
        }
        if matches!(semantics, BranchSemantics::JS) && matches!(hint, BranchHint::True) {
            return self.cache.branch_js_true_operator.base.base.p();
        }
        if matches!(semantics, BranchSemantics::JS) && matches!(hint, BranchHint::False) {
            return self.cache.branch_js_false_operator.base.base.p();
        }
        if matches!(semantics, BranchSemantics::Machine) && matches!(hint, BranchHint::None) {
            return self.cache.branch_machine_none_operator.base.base.p();
        }
        if matches!(semantics, BranchSemantics::Machine) && matches!(hint, BranchHint::True) {
            return self.cache.branch_machine_true_operator.base.base.p();
        }
        if matches!(semantics, BranchSemantics::Machine) && matches!(hint, BranchHint::False) {
            return self.cache.branch_machine_false_operator.base.base.p();
        }
        if matches!(semantics, BranchSemantics::Unspecified) && matches!(hint, BranchHint::None) {
            return self.cache.branch_unspecified_none_operator.base.base.p();
        }
        if matches!(semantics, BranchSemantics::Unspecified) && matches!(hint, BranchHint::True) {
            return self.cache.branch_unspecified_true_operator.base.base.p();
        }
        if matches!(semantics, BranchSemantics::Unspecified) && matches!(hint, BranchHint::False) {
            return self.cache.branch_unspecified_false_operator.base.base.p();
        }
        unreachable!()
    }

    pub unsafe fn deoptimize(&self, reason: DeoptimizeReason, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        if matches!(reason, DeoptimizeReason::MinusZero) && !feedback.is_valid() {
            return self.cache.deoptimize_minus_zero_operator.base.base.p();
        }
        if matches!(reason, DeoptimizeReason::WrongMap) && !feedback.is_valid() {
            return self.cache.deoptimize_wrong_map_operator.base.base.p();
        }
        if matches!(reason, DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess) && !feedback.is_valid() {
            return self.cache.deoptimize_insufficient_type_feedback_for_generic_keyed_access_operator.base.base.p();
        }
        if matches!(reason, DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess) && !feedback.is_valid() {
            return self.cache.deoptimize_insufficient_type_feedback_for_generic_named_access_operator.base.base.p();
        }
        // Uncached
        let parameter = DeoptimizeParameters::new(reason, *feedback);
        // --
        // opcodes
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<DeoptimizeParameters>, OpHash<DeoptimizeParameters>>(
                IrOpcodeValue::Deoptimize as u16,
                bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
                c"Deoptimize".p(),
                1,
                1,
                1,
                0,
                0,
                1,
                parameter,
            )
            .cast()
    }

    pub unsafe fn deoptimize_if(&self, reason: DeoptimizeReason, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        if matches!(reason, DeoptimizeReason::DivisionByZero) && !feedback.is_valid() {
            return self.cache.deoptimize_if_division_by_zero_operator.base.base.p();
        }
        if matches!(reason, DeoptimizeReason::Hole) && !feedback.is_valid() {
            return self.cache.deoptimize_if_hole_operator.base.base.p();
        }
        if matches!(reason, DeoptimizeReason::MinusZero) && !feedback.is_valid() {
            return self.cache.deoptimize_if_minus_zero_operator.base.base.p();
        }
        if matches!(reason, DeoptimizeReason::Overflow) && !feedback.is_valid() {
            return self.cache.deoptimize_if_overflow_operator.base.base.p();
        }
        if matches!(reason, DeoptimizeReason::Smi) && !feedback.is_valid() {
            return self.cache.deoptimize_if_smi_operator.base.base.p();
        }
        // Uncached
        let parameter = DeoptimizeParameters::new(reason, *feedback);
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<DeoptimizeParameters>, OpHash<DeoptimizeParameters>>(
                IrOpcodeValue::DeoptimizeIf as u16,
                bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
                c"DeoptimizeIf".p(),
                2,
                1,
                1,
                0,
                1,
                1,
                parameter,
            )
            .cast()
    }

    pub unsafe fn deoptimize_unless(&self, reason: DeoptimizeReason, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        if matches!(reason, DeoptimizeReason::LostPrecision) && !feedback.is_valid() {
            return self.cache.deoptimize_unless_lost_precision_operator.base.base.p();
        }
        if matches!(reason, DeoptimizeReason::LostPrecisionOrNaN) && !feedback.is_valid() {
            return self.cache.deoptimize_unless_lost_precision_or_nan_operator.base.base.p();
        }
        if matches!(reason, DeoptimizeReason::NotAHeapNumber) && !feedback.is_valid() {
            return self.cache.deoptimize_unless_not_a_heap_number_operator.base.base.p();
        }
        if matches!(reason, DeoptimizeReason::NotANumberOrOddball) && !feedback.is_valid() {
            return self.cache.deoptimize_unless_not_a_number_or_oddball_operator.base.base.p();
        }
        if matches!(reason, DeoptimizeReason::NotASmi) && !feedback.is_valid() {
            return self.cache.deoptimize_unless_not_a_smi_operator.base.base.p();
        }
        if matches!(reason, DeoptimizeReason::OutOfBounds) && !feedback.is_valid() {
            return self.cache.deoptimize_unless_out_of_bounds_operator.base.base.p();
        }
        if matches!(reason, DeoptimizeReason::WrongInstanceType) && !feedback.is_valid() {
            return self.cache.deoptimize_unless_wrong_instance_type_operator.base.base.p();
        }
        if matches!(reason, DeoptimizeReason::WrongMap) && !feedback.is_valid() {
            return self.cache.deoptimize_unless_wrong_map_operator.base.base.p();
        }
        // Uncached
        let parameter = DeoptimizeParameters::new(reason, *feedback);
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<DeoptimizeParameters>, OpHash<DeoptimizeParameters>>(
                IrOpcodeValue::DeoptimizeUnless as u16,
                bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
                c"DeoptimizeUnless".p(),
                2,
                1,
                1,
                0,
                1,
                1,
                parameter,
            )
            .cast()
    }

    pub unsafe fn assert(
        &self,
        semantics: BranchSemantics,
        condition_string: Ptr<i8>,
        file: Ptr<i8>,
        line: i32,
    ) -> Ptr<Operator> {
        let parameter = AssertParameters::new(semantics, condition_string, file, line);
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<AssertParameters>, OpHash<AssertParameters>>(
                IrOpcodeValue::Assert as u16,
                bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
                c"Assert".p(),
                1,
                1,
                1,
                0,
                1,
                0,
                parameter,
            )
            .cast()
    }

    pub unsafe fn trap_if(&self, trap_id: TrapId, has_frame_state: bool) -> Ptr<Operator> {
        match trap_id {
            trap_id::TRAP_DIV_UNREPRESENTABLE => {
                return if has_frame_state {
                    self.cache.trap_if_trap_div_unrepresentable_operator_with_frame_state.base.base.p()
                } else {
                    self.cache.trap_if_trap_div_unrepresentable_operator_without_frame_state.base.base.p()
                };
            }
            trap_id::TRAP_FLOAT_UNREPRESENTABLE => {
                return if has_frame_state {
                    self.cache.trap_if_trap_float_unrepresentable_operator_with_frame_state.base.base.p()
                } else {
                    self.cache.trap_if_trap_float_unrepresentable_operator_without_frame_state.base.base.p()
                };
            }
            _ => {}
        }
        // Uncached
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_trap_id(
                IrOpcodeValue::TrapIf as u16,
                bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
                c"TrapIf".p(),
                (1 + has_frame_state as i32) as usize,
                1,
                1,
                0,
                1,
                1,
                trap_id,
            )
            .cast()
    }

    pub unsafe fn trap_unless(&self, trap_id: TrapId, has_frame_state: bool) -> Ptr<Operator> {
        match trap_id {
            trap_id::TRAP_UNREACHABLE => {
                return if has_frame_state {
                    self.cache.trap_unless_trap_unreachable_operator_with_frame_state.base.base.p()
                } else {
                    self.cache.trap_unless_trap_unreachable_operator_without_frame_state.base.base.p()
                };
            }
            trap_id::TRAP_MEM_OUT_OF_BOUNDS => {
                return if has_frame_state {
                    self.cache.trap_unless_trap_mem_out_of_bounds_operator_with_frame_state.base.base.p()
                } else {
                    self.cache.trap_unless_trap_mem_out_of_bounds_operator_without_frame_state.base.base.p()
                };
            }
            trap_id::TRAP_DIV_BY_ZERO => {
                return if has_frame_state {
                    self.cache.trap_unless_trap_div_by_zero_operator_with_frame_state.base.base.p()
                } else {
                    self.cache.trap_unless_trap_div_by_zero_operator_without_frame_state.base.base.p()
                };
            }
            trap_id::TRAP_DIV_UNREPRESENTABLE => {
                return if has_frame_state {
                    self.cache.trap_unless_trap_div_unrepresentable_operator_with_frame_state.base.base.p()
                } else {
                    self.cache.trap_unless_trap_div_unrepresentable_operator_without_frame_state.base.base.p()
                };
            }
            trap_id::TRAP_REM_BY_ZERO => {
                return if has_frame_state {
                    self.cache.trap_unless_trap_rem_by_zero_operator_with_frame_state.base.base.p()
                } else {
                    self.cache.trap_unless_trap_rem_by_zero_operator_without_frame_state.base.base.p()
                };
            }
            trap_id::TRAP_FLOAT_UNREPRESENTABLE => {
                return if has_frame_state {
                    self.cache.trap_unless_trap_float_unrepresentable_operator_with_frame_state.base.base.p()
                } else {
                    self.cache.trap_unless_trap_float_unrepresentable_operator_without_frame_state.base.base.p()
                };
            }
            trap_id::TRAP_TABLE_OUT_OF_BOUNDS => {
                return if has_frame_state {
                    self.cache.trap_unless_trap_table_out_of_bounds_operator_with_frame_state.base.base.p()
                } else {
                    self.cache.trap_unless_trap_table_out_of_bounds_operator_without_frame_state.base.base.p()
                };
            }
            trap_id::TRAP_NULL_FUNC => {
                return if has_frame_state {
                    self.cache.trap_unless_trap_null_func_operator_with_frame_state.base.base.p()
                } else {
                    self.cache.trap_unless_trap_null_func_operator_without_frame_state.base.base.p()
                };
            }
            trap_id::TRAP_FUNC_SIG_MISMATCH => {
                return if has_frame_state {
                    self.cache.trap_unless_trap_func_sig_mismatch_operator_with_frame_state.base.base.p()
                } else {
                    self.cache.trap_unless_trap_func_sig_mismatch_operator_without_frame_state.base.base.p()
                };
            }
            _ => {}
        }
        // Uncached
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_trap_id(
                IrOpcodeValue::TrapUnless as u16,
                bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
                c"TrapUnless".p(),
                (1 + has_frame_state as i32) as usize,
                1,
                1,
                0,
                1,
                1,
                trap_id,
            )
            .cast()
    }

    pub unsafe fn switch(&self, control_output_count: usize) -> Ptr<Operator> {
        // --
        // name
        // counts
        self.zone().make_operator(
            IrOpcodeValue::Switch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            c"Switch".p(),
            1,
            0,
            1,
            0,
            0,
            control_output_count,
        )
    }

    pub unsafe fn if_value(&self, index: i32, comparison_order: i32, hint: BranchHint) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<IfValueParameters>, OpHash<IfValueParameters>>(
                IrOpcodeValue::IfValue as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
                c"IfValue".p(),
                0,
                0,
                1,
                0,
                0,
                1,
                IfValueParameters::new(index, comparison_order, hint),
            )
            .cast()
    }

    pub unsafe fn if_default(&self, hint: BranchHint) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<BranchHint>, OpHash<BranchHint>>(
                IrOpcodeValue::IfDefault as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
                c"IfDefault".p(),
                0,
                0,
                1,
                0,
                0,
                1,
                hint,
            )
            .cast()
    }

    pub unsafe fn start(&self, value_output_count: i32) -> Ptr<Operator> {
        // --
        // name
        // counts
        self.zone().make_operator(
            IrOpcodeValue::Start as u16,
            bitor(OperatorProperty::Foldable, /* opcode */ OperatorProperty::NoThrow),
            c"Start".p(),
            0,
            0,
            0,
            value_output_count as usize,
            1,
            1,
        )
    }

    pub unsafe fn loop_(&self, control_input_count: i32, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        if !feedback.is_valid() {
            match control_input_count {
                1 => return self.cache.loop1_operator.base.base.p(),
                2 => return self.cache.loop2_operator.base.base.p(),
                _ => {}
            }
        }
        // Uncached.
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<FeedbackSource>, OpHash<FeedbackSource>>(
                IrOpcodeValue::Loop as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
                c"Loop".p(),
                0,
                0,
                control_input_count as usize,
                0,
                0,
                1,
                *feedback,
            )
            .cast()
    }

    pub unsafe fn merge(&self, control_input_count: i32) -> Ptr<Operator> {
        match control_input_count {
            1 => return self.cache.merge1_operator.p().cast(),
            2 => return self.cache.merge2_operator.p().cast(),
            3 => return self.cache.merge3_operator.p().cast(),
            4 => return self.cache.merge4_operator.p().cast(),
            5 => return self.cache.merge5_operator.p().cast(),
            6 => return self.cache.merge6_operator.p().cast(),
            7 => return self.cache.merge7_operator.p().cast(),
            8 => return self.cache.merge8_operator.p().cast(),
            _ => {}
        }
        // Uncached.
        // --
        // name
        // counts
        self.zone().make_operator(
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            c"Merge".p(),
            0,
            0,
            control_input_count as usize,
            0,
            0,
            1,
        )
    }

    pub unsafe fn loop_exit_value(&self, rep: MachineRepresentation) -> Ptr<Operator> {
        match rep {
            MachineRepresentation::Tagged => self.cache.loop_exit_valuek_tagged_operator.base.base.p(),
            _ => {
                // Uncached.
                // --
                // name
                // counts
                // parameter
                self.zone()
                    .make_operator1::<_, OpEqualTo<MachineRepresentation>, OpHash<MachineRepresentation>>(
                        IrOpcodeValue::LoopExitValue as u16,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                            /* opcode */ OperatorProperty::Pure,
                        ),
                        c"LoopExitValue".p(),
                        1,
                        0,
                        1,
                        1,
                        0,
                        0,
                        rep,
                    )
                    .cast()
            }
        }
    }

    pub unsafe fn parameter(&self, index: i32, debug_name: Ptr<i8>) -> Ptr<Operator> {
        if debug_name.is_null() {
            match index {
                0 => return self.cache.parameter0_operator.base.base.p(),
                1 => return self.cache.parameter1_operator.base.base.p(),
                2 => return self.cache.parameter2_operator.base.base.p(),
                3 => return self.cache.parameter3_operator.base.base.p(),
                4 => return self.cache.parameter4_operator.base.base.p(),
                5 => return self.cache.parameter5_operator.base.base.p(),
                6 => return self.cache.parameter6_operator.base.base.p(),
                _ => {}
            }
        }
        // Uncached.
        // --
        // name
        // counts
        // parameter info
        self.zone()
            .make_operator1::<_, OpEqualTo<ParameterInfo>, OpHash<ParameterInfo>>(
                IrOpcodeValue::Parameter as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"Parameter".p(),
                1,
                0,
                0,
                1,
                0,
                0,
                ParameterInfo::new(index, debug_name),
            )
            .cast()
    }

    pub unsafe fn osr_value(&self, index: i32) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<i32>, OpHash<i32>>(
                IrOpcodeValue::OsrValue as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"OsrValue".p(),
                0,
                0,
                1,
                1,
                0,
                0,
                index,
            )
            .cast()
    }

    pub unsafe fn int32_constant(&self, value: i32) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<i32>, OpHash<i32>>(
                IrOpcodeValue::Int32Constant as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"Int32Constant".p(),
                0,
                0,
                0,
                1,
                0,
                0,
                value,
            )
            .cast()
    }

    pub unsafe fn int64_constant(&self, value: isize) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<isize>, OpHash<isize>>(
                IrOpcodeValue::Int64Constant as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"Int64Constant".p(),
                0,
                0,
                0,
                1,
                0,
                0,
                value,
            )
            .cast()
    }

    pub unsafe fn tagged_index_constant(&self, value: i32) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<i32>, OpHash<i32>>(
                IrOpcodeValue::TaggedIndexConstant as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"TaggedIndexConstant".p(),
                0,
                0,
                0,
                1,
                0,
                0,
                value,
            )
            .cast()
    }

    pub unsafe fn float32_constant(&self, value: f32) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualToF32, OpHashF32>(
                IrOpcodeValue::Float32Constant as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"Float32Constant".p(),
                0,
                0,
                0,
                1,
                0,
                0,
                value,
            )
            .cast()
    }

    pub unsafe fn float64_constant(&self, value: f64) -> Ptr<Operator> {
        self.float64_constant_float64(Float64::from_bits(bit_cast::<usize, _>(value.p())))
    }

    pub unsafe fn float64_constant_float64(&self, value: Float64) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<Float64>, OpHash<Float64>>(
                IrOpcodeValue::Float64Constant as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"Float64Constant".p(),
                0,
                0,
                0,
                1,
                0,
                0,
                value,
            )
            .cast()
    }

    pub unsafe fn external_constant(&self, value: Ptr<ExternalReference>) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<ExternalReference>, OpHash<ExternalReference>>(
                IrOpcodeValue::ExternalConstant as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"ExternalConstant".p(),
                0,
                0,
                0,
                1,
                0,
                0,
                *value,
            )
            .cast()
    }

    pub unsafe fn number_constant(&self, value: f64) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualToF64, OpHashF64>(
                IrOpcodeValue::NumberConstant as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"NumberConstant".p(),
                0,
                0,
                0,
                1,
                0,
                0,
                value,
            )
            .cast()
    }

    pub unsafe fn pointer_constant(&self, value: isize) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<isize>, OpHash<isize>>(
                IrOpcodeValue::PointerConstant as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"PointerConstant".p(),
                0,
                0,
                0,
                1,
                0,
                0,
                value,
            )
            .cast()
    }

    pub unsafe fn heap_constant(&self, value: Ptr<Handle_2<HeapObject>>) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualToHandle<Handle_2<HeapObject>>, OpHashHandle<Handle_2<HeapObject>>>(
                IrOpcodeValue::HeapConstant as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"HeapConstant".p(),
                0,
                0,
                0,
                1,
                0,
                0,
                *value,
            )
            .cast()
    }

    pub unsafe fn compressed_heap_constant(&self, value: Ptr<Handle_2<HeapObject>>) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualToHandle<Handle_2<HeapObject>>, OpHashHandle<Handle_2<HeapObject>>>(
                IrOpcodeValue::CompressedHeapConstant as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"CompressedHeapConstant".p(),
                0,
                0,
                0,
                1,
                0,
                0,
                *value,
            )
            .cast()
    }

    pub unsafe fn trusted_heap_constant(&self, value: Ptr<Handle_2<HeapObject>>) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualToHandle<Handle_2<HeapObject>>, OpHashHandle<Handle_2<HeapObject>>>(
                IrOpcodeValue::TrustedHeapConstant as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"TrustedHeapConstant".p(),
                0,
                0,
                0,
                1,
                0,
                0,
                *value,
            )
            .cast()
    }
}

// DCHECK(IrOpcode::HeapConstant == op->opcode() || IrOpcode::CompressedHeapConstant == op->opcode() ||
//     IrOpcode::TrustedHeapConstant == op->opcode());
pub unsafe fn heap_constant_of(op: Ptr<Operator>) -> Handle_2<HeapObject> {
    *op_parameter::<Handle_2<HeapObject>, OpEqualToHandle<Handle_2<HeapObject>>, OpHashHandle<Handle_2<HeapObject>>>(op)
}

// DCHECK_EQ(IrOpcode::StaticAssert, op->opcode());
pub unsafe fn static_assert_source_of(op: Ptr<Operator>) -> Ptr<i8> {
    *op_parameter::<Ptr<i8>, OpEqualTo<Ptr<i8>>, OpHash<Ptr<i8>>>(op)
}

impl CommonOperatorBuilder {
    pub unsafe fn relocatable_int32_constant(&self, value: i32, rmode: RelocInfoMode) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<RelocatablePtrConstantInfo>, OpHash<RelocatablePtrConstantInfo>>(
                IrOpcodeValue::RelocatableInt32Constant as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"RelocatableInt32Constant".p(),
                0,
                0,
                0,
                1,
                0,
                0,
                RelocatablePtrConstantInfo::new(value, rmode),
            )
            .cast()
    }

    pub unsafe fn relocatable_int64_constant(&self, value: isize, rmode: RelocInfoMode) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<RelocatablePtrConstantInfo>, OpHash<RelocatablePtrConstantInfo>>(
                IrOpcodeValue::RelocatableInt64Constant as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"RelocatableInt64Constant".p(),
                0,
                0,
                0,
                1,
                0,
                0,
                RelocatablePtrConstantInfo::new_isize(value, rmode),
            )
            .cast()
    }

    pub unsafe fn object_id(&self, object_id: u32) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<u32>, OpHash<u32>>(
                IrOpcodeValue::ObjectId as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"ObjectId".p(),
                0,
                0,
                0,
                1,
                0,
                0,
                object_id,
            )
            .cast()
    }

    pub unsafe fn select(
        &self,
        rep: MachineRepresentation,
        hint: BranchHint,
        semantics: BranchSemantics,
    ) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<SelectParameters>, OpHash<SelectParameters>>(
                IrOpcodeValue::Select as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"Select".p(),
                3,
                0,
                0,
                1,
                0,
                0,
                SelectParameters::new(rep, hint, semantics),
            )
            .cast()
    }

    pub unsafe fn phi(&self, rep: MachineRepresentation, value_input_count: i32) -> Ptr<Operator> {
        rt::dcheck!(0 < value_input_count); // Disallow empty phis.
        if matches!(rep, MachineRepresentation::Tagged) && 1 == value_input_count {
            return self.cache.phik_tagged1_operator.base.base.p();
        }
        if matches!(rep, MachineRepresentation::Tagged) && 2 == value_input_count {
            return self.cache.phik_tagged2_operator.base.base.p();
        }
        if matches!(rep, MachineRepresentation::Tagged) && 3 == value_input_count {
            return self.cache.phik_tagged3_operator.base.base.p();
        }
        if matches!(rep, MachineRepresentation::Tagged) && 4 == value_input_count {
            return self.cache.phik_tagged4_operator.base.base.p();
        }
        if matches!(rep, MachineRepresentation::Tagged) && 5 == value_input_count {
            return self.cache.phik_tagged5_operator.base.base.p();
        }
        if matches!(rep, MachineRepresentation::Tagged) && 6 == value_input_count {
            return self.cache.phik_tagged6_operator.base.base.p();
        }
        if matches!(rep, MachineRepresentation::Bit) && 2 == value_input_count {
            return self.cache.phik_bit2_operator.base.base.p();
        }
        if matches!(rep, MachineRepresentation::Float64) && 2 == value_input_count {
            return self.cache.phik_float642_operator.base.base.p();
        }
        if matches!(rep, MachineRepresentation::Word32) && 2 == value_input_count {
            return self.cache.phik_word322_operator.base.base.p();
        }
        // Uncached.
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<MachineRepresentation>, OpHash<MachineRepresentation>>(
                IrOpcodeValue::Phi as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"Phi".p(),
                value_input_count as usize,
                0,
                1,
                1,
                0,
                0,
                rep,
            )
            .cast()
    }

    pub unsafe fn type_guard(&self, type_: Type) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<Type>, OpHash<Type>>(
                IrOpcodeValue::TypeGuard as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"TypeGuard".p(),
                1,
                1,
                1,
                1,
                1,
                0,
                type_,
            )
            .cast()
    }

    pub unsafe fn enter_machine_graph(&self, use_info: UseInfo) -> Ptr<Operator> {
        self.zone()
            .make_operator1::<_, OpEqualTo<UseInfo>, OpHash<UseInfo>>(
                IrOpcodeValue::EnterMachineGraph as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Pure),
                c"EnterMachineGraph".p(),
                1,
                0,
                0,
                1,
                0,
                0,
                use_info,
            )
            .cast()
    }

    pub unsafe fn exit_machine_graph(
        &self,
        output_representation: MachineRepresentation,
        output_type: Type,
    ) -> Ptr<Operator> {
        self.zone()
            .make_operator1::<_, OpEqualTo<ExitMachineGraphParameters>, OpHash<ExitMachineGraphParameters>>(
                IrOpcodeValue::ExitMachineGraph as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Pure),
                c"ExitMachineGraph".p(),
                1,
                0,
                0,
                1,
                0,
                0,
                ExitMachineGraphParameters::new(output_representation, output_type),
            )
            .cast()
    }

    pub unsafe fn effect_phi(&self, effect_input_count: i32) -> Ptr<Operator> {
        rt::dcheck!(0 < effect_input_count); // Disallow empty effect phis.
        match effect_input_count {
            1 => return self.cache.effect_phi1_operator.p().cast(),
            2 => return self.cache.effect_phi2_operator.p().cast(),
            3 => return self.cache.effect_phi3_operator.p().cast(),
            4 => return self.cache.effect_phi4_operator.p().cast(),
            5 => return self.cache.effect_phi5_operator.p().cast(),
            6 => return self.cache.effect_phi6_operator.p().cast(),
            _ => {}
        }
        // Uncached.
        // --
        // name
        // counts
        self.zone().make_operator(
            IrOpcodeValue::EffectPhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            c"EffectPhi".p(),
            0,
            effect_input_count as usize,
            1,
            0,
            1,
            0,
        )
    }

    pub unsafe fn induction_variable_phi(&self, input_count: i32) -> Ptr<Operator> {
        // There must be always the entry, backedge,
        // increment and at least one bound.
        rt::dcheck!(4 <= input_count);
        match input_count {
            4 => return self.cache.induction_variable_phi4_operator.p().cast(),
            5 => return self.cache.induction_variable_phi5_operator.p().cast(),
            6 => return self.cache.induction_variable_phi6_operator.p().cast(),
            7 => return self.cache.induction_variable_phi7_operator.p().cast(),
            _ => {}
        }
        // Uncached.
        // --
        // name
        // counts
        self.zone().make_operator(
            IrOpcodeValue::InductionVariablePhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"InductionVariablePhi".p(),
            input_count as usize,
            0,
            1,
            1,
            0,
            0,
        )
    }

    pub unsafe fn begin_region(&self, region_observability: RegionObservability) -> Ptr<Operator> {
        match region_observability {
            RegionObservability::Observable => self.cache.begin_region_observable_operator.base.base.p(),
            RegionObservability::NotObservable => self.cache.begin_region_not_observable_operator.base.base.p(),
        }
    }

    pub unsafe fn state_values(&self, arguments: i32, bitmask: SparseInputMask) -> Ptr<Operator> {
        if bitmask.is_dense() {
            match arguments {
                0 => return self.cache.state_values0_operator.base.base.p(),
                1 => return self.cache.state_values1_operator.base.base.p(),
                2 => return self.cache.state_values2_operator.base.base.p(),
                3 => return self.cache.state_values3_operator.base.base.p(),
                4 => return self.cache.state_values4_operator.base.base.p(),
                5 => return self.cache.state_values5_operator.base.base.p(),
                6 => return self.cache.state_values6_operator.base.base.p(),
                7 => return self.cache.state_values7_operator.base.base.p(),
                8 => return self.cache.state_values8_operator.base.base.p(),
                10 => return self.cache.state_values10_operator.base.base.p(),
                11 => return self.cache.state_values11_operator.base.base.p(),
                12 => return self.cache.state_values12_operator.base.base.p(),
                13 => return self.cache.state_values13_operator.base.base.p(),
                14 => return self.cache.state_values14_operator.base.base.p(),
                _ => {}
            }
        }
        // Uncached.
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<SparseInputMask>, OpHash<SparseInputMask>>(
                IrOpcodeValue::StateValues as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"StateValues".p(),
                arguments as usize,
                0,
                0,
                1,
                0,
                0,
                bitmask,
            )
            .cast()
    }

    pub unsafe fn typed_state_values(
        &self,
        types: Ptr<ZoneVector<MachineType>>,
        bitmask: SparseInputMask,
    ) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameters
        self.zone()
            .make_operator1::<_, OpEqualTo<TypedStateValueInfo>, OpHash<TypedStateValueInfo>>(
                IrOpcodeValue::TypedStateValues as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"TypedStateValues".p(),
                types.size() as i32 as usize,
                0,
                0,
                1,
                0,
                0,
                TypedStateValueInfo::new(types, bitmask),
            )
            .cast()
    }

    pub unsafe fn arguments_elements_state(&self, type_: CreateArgumentsType) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<CreateArgumentsType>, OpHash<CreateArgumentsType>>(
                IrOpcodeValue::ArgumentsElementsState as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"ArgumentsElementsState".p(),
                0,
                0,
                0,
                1,
                0,
                0,
                type_,
            )
            .cast()
    }

    pub unsafe fn arguments_length_state(&self) -> Ptr<Operator> {
        // --
        // name
        // counts
        self.zone().make_operator(
            IrOpcodeValue::ArgumentsLengthState as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"ArgumentsLengthState".p(),
            0,
            0,
            0,
            1,
            0,
            0,
        )
    }
}

// DCHECK(op->opcode() == IrOpcode::ArgumentsElementsState);
pub unsafe fn arguments_state_type_of(op: Ptr<Operator>) -> CreateArgumentsType {
    *op_parameter::<CreateArgumentsType, OpEqualTo<CreateArgumentsType>, OpHash<CreateArgumentsType>>(op)
}

impl CommonOperatorBuilder {
    pub unsafe fn object_state(&self, object_id: u32, pointer_slots: i32) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<ObjectStateInfo>, OpHash<ObjectStateInfo>>(
                IrOpcodeValue::ObjectState as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"ObjectState".p(),
                pointer_slots as usize,
                0,
                0,
                1,
                0,
                0,
                ObjectStateInfo::new(object_id, pointer_slots),
            )
            .cast()
    }

    pub unsafe fn typed_object_state(&self, object_id: u32, types: Ptr<ZoneVector<MachineType>>) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<TypedObjectStateInfo>, OpHash<TypedObjectStateInfo>>(
                IrOpcodeValue::TypedObjectState as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"TypedObjectState".p(),
                types.size() as i32 as usize,
                0,
                0,
                1,
                0,
                0,
                TypedObjectStateInfo::new(object_id, types),
            )
            .cast()
    }
}

pub unsafe fn object_id_of(op: Ptr<Operator>) -> u32 {
    match IrOpcodeValue::try_from_raw(op.opcode() as u32) {
        Some(IrOpcodeValue::ObjectState) => {
            op_parameter::<ObjectStateInfo, OpEqualTo<ObjectStateInfo>, OpHash<ObjectStateInfo>>(op).object_id()
        }
        Some(IrOpcodeValue::TypedObjectState) => {
            op_parameter::<TypedObjectStateInfo, OpEqualTo<TypedObjectStateInfo>, OpHash<TypedObjectStateInfo>>(op)
                .object_id()
        }
        Some(IrOpcodeValue::ObjectId) => *op_parameter::<u32, OpEqualTo<u32>, OpHash<u32>>(op),
        _ => unreachable!(),
    }
}

// DCHECK_EQ(IrOpcode::DeadValue, op->opcode());
pub unsafe fn dead_value_representation_of(op: Ptr<Operator>) -> MachineRepresentation {
    *op_parameter::<MachineRepresentation, OpEqualTo<MachineRepresentation>, OpHash<MachineRepresentation>>(op)
}

impl CommonOperatorBuilder {
    pub unsafe fn frame_state(
        &self,
        bailout_id: BytecodeOffset,
        state_combine: OutputFrameStateCombine,
        function_info: Ptr<FrameStateFunctionInfo>,
    ) -> Ptr<Operator> {
        let state_info = FrameStateInfo::new(bailout_id, state_combine, function_info);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<FrameStateInfo>, OpHash<FrameStateInfo>>(
                IrOpcodeValue::FrameState as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"FrameState".p(),
                5,
                0,
                0,
                1,
                0,
                0,
                state_info,
            )
            .cast()
    }

    pub unsafe fn call(&self, call_descriptor: Ptr<CallDescriptor>) -> Ptr<Operator> {
        self.zone().make_call_operator(call_descriptor).cast()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOperator {
    pub base: Operator1<Ptr<CallDescriptor>>,
}

rt::derives!(CallOperator, base: Operator1<Ptr<CallDescriptor>>);

impl CallOperator {
    #[inline]
    pub unsafe fn destroy(&self) { <Operator1<Ptr<CallDescriptor>>>::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, call_descriptor: Ptr<CallDescriptor>) {
        <Operator1<Ptr<CallDescriptor>>>::construct_call_descriptor(
            self,
            IrOpcodeValue::Call as u16,
            call_descriptor.properties(),
            c"Call".p(),
            call_descriptor.input_count().wrapping_add(call_descriptor.frame_state_count()),
            Operator::zero_if_pure(call_descriptor.properties()),
            Operator::zero_if_eliminatable(call_descriptor.properties()),
            call_descriptor.return_count(),
            Operator::zero_if_pure(call_descriptor.properties()),
            Operator::zero_if_no_throw(call_descriptor.properties()),
            call_descriptor,
        );
        self.m().vptr = Ptr::new(rt::table!(CALL_OPERATOR_VTABLE));
    }

    #[inline]
    pub unsafe fn print_parameter(&self, os: Ptr<ostream>, verbose: PrintVerbosity) {
        print_str(print_call_descriptor(print_str(os, c"[".p()), *self.parameter()), c"]".p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOperatorVtable {
    pub destroy: unsafe fn(*mut CallOperator),
    pub delete: unsafe fn(*mut CallOperator),
    pub equals: unsafe fn(*const CallOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const CallOperator) -> usize,
    pub print_to_impl: unsafe fn(*const CallOperator, *mut ostream, i32),
    pub print_parameter: unsafe fn(*const CallOperator, *mut ostream, i32),
}

pub static CALL_OPERATOR_VTABLE: rt::Const<(rt::VTable<CallOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CallOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<CallOperator>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<Ptr<CallDescriptor>>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<Ptr<CallDescriptor>>).hash_code_4::<CallDescriptor>() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<Ptr<CallDescriptor>>)
                .print_to_impl_call_descriptor(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
    },
},));

impl CommonOperatorBuilder {
    pub unsafe fn tail_call(&self, call_descriptor: Ptr<CallDescriptor>) -> Ptr<Operator> {
        self.zone().make_tail_call_operator(call_descriptor).cast()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TailCallOperator {
    pub base: Operator1<Ptr<CallDescriptor>>,
}

rt::derives!(TailCallOperator, base: Operator1<Ptr<CallDescriptor>>);

impl TailCallOperator {
    #[inline]
    pub unsafe fn destroy(&self) { <Operator1<Ptr<CallDescriptor>>>::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, call_descriptor: Ptr<CallDescriptor>) {
        <Operator1<Ptr<CallDescriptor>>>::construct_call_descriptor(
            self,
            IrOpcodeValue::TailCall as u16,
            flags::bitor(call_descriptor.properties(), OperatorProperty::NoThrow),
            c"TailCall".p(),
            call_descriptor.input_count().wrapping_add(call_descriptor.frame_state_count()),
            1,
            1,
            0,
            0,
            1,
            call_descriptor,
        );
        self.m().vptr = Ptr::new(rt::table!(TAIL_CALL_OPERATOR_VTABLE));
    }

    #[inline]
    pub unsafe fn print_parameter(&self, os: Ptr<ostream>, verbose: PrintVerbosity) {
        print_str(print_call_descriptor(print_str(os, c"[".p()), *self.parameter()), c"]".p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TailCallOperatorVtable {
    pub destroy: unsafe fn(*mut TailCallOperator),
    pub delete: unsafe fn(*mut TailCallOperator),
    pub equals: unsafe fn(*const TailCallOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const TailCallOperator) -> usize,
    pub print_to_impl: unsafe fn(*const TailCallOperator, *mut ostream, i32),
    pub print_parameter: unsafe fn(*const TailCallOperator, *mut ostream, i32),
}

pub static TAIL_CALL_OPERATOR_VTABLE: rt::Const<(rt::VTable<TailCallOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TailCallOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<TailCallOperator>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<Ptr<CallDescriptor>>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<Ptr<CallDescriptor>>).hash_code_4::<CallDescriptor>() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<Ptr<CallDescriptor>>)
                .print_to_impl_call_descriptor(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe { (*p0).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2)) },
    },
},));

impl CommonOperatorBuilder {
    pub unsafe fn projection(&self, index: usize) -> Ptr<Operator> {
        match index {
            0 => return self.cache.projection0_operator.base.base.p(),
            1 => return self.cache.projection1_operator.base.base.p(),
            _ => {}
        }
        // Uncached.
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<usize>, OpHash<usize>>(
                IrOpcodeValue::Projection as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
                c"Projection".p(),
                1,
                0,
                1,
                1,
                0,
                0,
                index,
            )
            .cast()
    }

    /// Constructs a new merge or phi operator with the same opcode as {op}, but
    /// with {size} inputs.
    pub unsafe fn resize_merge_or_phi(&self, op: Ptr<Operator>, size: i32) -> Ptr<Operator> {
        if op.opcode() as i32 == IrOpcodeValue::Phi as i32 {
            self.phi(phi_representation_of(op), size)
        } else if op.opcode() as i32 == IrOpcodeValue::EffectPhi as i32 {
            self.effect_phi(size)
        } else if op.opcode() as i32 == IrOpcodeValue::Merge as i32 {
            self.merge(size)
        } else if op.opcode() as i32 == IrOpcodeValue::Loop as i32 {
            self.loop_(size, Ptr::to(&mut FeedbackSource::new()))
        } else {
            unreachable!()
        }
    }

    /// Constructs function info for frame state construction.
    pub unsafe fn create_frame_state_function_info(
        &self,
        type_: FrameStateType,
        parameter_count: u16,
        max_arguments: u16,
        local_count: i32,
        shared_info: Handle_2<SharedFunctionInfo>,
        bytecode_array: Handle_2<BytecodeArray>,
    ) -> Ptr<FrameStateFunctionInfo> {
        self.zone().make(FrameStateFunctionInfo::new(
            type_,
            parameter_count,
            max_arguments,
            local_count,
            shared_info,
            MaybeHandle::from_handle(bytecode_array),
            0,
            u32::MAX,
        ))
    }

    // DCHECK_EQ(type, FrameStateType::JSToWasmBuiltinContinuation);
    // DCHECK_NOT_NULL(signature);
    pub unsafe fn create_js_to_wasm_frame_state_function_info(
        &self,
        type_: FrameStateType,
        parameter_count: u16,
        local_count: i32,
        shared_info: Handle_2<SharedFunctionInfo>,
        signature: Ptr<CanonicalSig>,
    ) -> Ptr<FrameStateFunctionInfo> {
        self.zone()
            .make(JSToWasmFrameStateFunctionInfo::new(type_, parameter_count, local_count, shared_info, signature))
            .cast()
    }

    pub unsafe fn dead_value(&self, rep: MachineRepresentation, value_input_count: i32) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<MachineRepresentation>, OpHash<MachineRepresentation>>(
                IrOpcodeValue::DeadValue as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
                c"DeadValue".p(),
                value_input_count as usize,
                0,
                0,
                1,
                0,
                0,
                rep,
            )
            .cast()
    }
}

// DCHECK_EQ(IrOpcode::FrameState, op->opcode());
pub unsafe fn frame_state_info_of(op: Ptr<Operator>) -> Ptr<FrameStateInfo> {
    op_parameter::<FrameStateInfo, OpEqualTo<FrameStateInfo>, OpHash<FrameStateInfo>>(op)
}
