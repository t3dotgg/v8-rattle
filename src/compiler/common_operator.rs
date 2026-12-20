// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/common-operator.cc, src/compiler/common-operator.h

use crate::builtin_definitions::builtin;
use crate::imports::strcmp;
use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::utility::pair;
use crate::src::base::flags;
use crate::src::base::flags::Flags;
use crate::src::base::hashing::{
    HashValueWithId, HashValueWithP, HashValueWithTransition, hash_combine, hash_combine_4, hash_combine_5,
    hash_combine_6, hash_combine_7, hash_combine_i32_2, hash_combine_i32_i32, hash_value_u32,
};
use crate::src::base::lazy_instance::{Construct_2, LeakyObject};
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
    OpEqualTo, OpEqualToF32, OpEqualToF64, OpEqualToHandle, OpHash, OpHashF32, OpHashF64, OpHashHandle, Operator,
    Operator1, OperatorProperty, PrintOpcode, PrintVerbosity, bitor, op_parameter,
};
use crate::src::compiler::turbofan_types::{Type, print_type};
use crate::src::compiler::use_info::UseInfo;
use crate::src::copies::base::bits::{count_population_u32, count_trailing_zeros_u32};
use crate::src::copies::base::hashing::{hash_combine_i32, hash_range};
use crate::src::copies::lib::optional::eq_type;
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, print_deoptimize_reason};
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::zone::zone::{ConstructWithCallDescriptor, ConstructWithZone, Zone, ZoneObject};
use crate::src::zone::zone_containers::ZoneVector;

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
    pub condition_string: *const i8,
    pub file: *const i8,
    pub line: i32,
}

impl AssertParameters {
    #[inline]
    pub unsafe fn new(semantics: BranchSemantics, condition_string: *const i8, file: *const i8, line: i32) -> Self {
        Self { semantics, condition_string, file, line }
    }

    #[inline]
    pub unsafe fn semantics(this: *const Self) -> BranchSemantics { (*this).semantics }

    #[inline]
    pub unsafe fn condition_string(this: *const Self) -> *const i8 { (*this).condition_string }

    #[inline]
    pub unsafe fn file(this: *const Self) -> *const i8 { (*this).file }

    #[inline]
    pub unsafe fn line(this: *const Self) -> i32 { (*this).line }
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
    pub unsafe fn reason(this: *const Self) -> DeoptimizeReason { (*this).reason }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback }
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
    pub debug_name: *const i8,
}

impl ParameterInfo {
    pub const MIN_INDEX: i32 = Linkage::JS_CALL_CLOSURE_PARAM_INDEX;

    #[inline]
    pub unsafe fn new(index: i32, debug_name: *const i8) -> Self { Self { index, debug_name } }

    #[inline]
    pub unsafe fn index(self) -> i32 { self.index }

    #[inline]
    pub unsafe fn debug_name(self) -> *const i8 { self.debug_name }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStateInfo {
    pub base: pair<u32, i32>,
}

impl ObjectStateInfo {
    #[inline]
    pub unsafe fn new(object_id: u32, size: i32) -> Self { Self { base: pair::<u32, i32>::with_u1(object_id, size) } }

    #[inline]
    pub unsafe fn object_id(self) -> u32 { self.base.first }

    #[inline]
    pub unsafe fn size(self) -> i32 { self.base.second }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedObjectStateInfo {
    pub base: pair<u32, *const ZoneVector<MachineType>>,
}

impl TypedObjectStateInfo {
    #[inline]
    pub unsafe fn new(object_id: u32, machine_types: *const ZoneVector<MachineType>) -> Self {
        Self { base: pair::<u32, *const ZoneVector<MachineType>>::with_u1(object_id, machine_types) }
    }

    #[inline]
    pub unsafe fn object_id(self) -> u32 { self.base.first }

    #[inline]
    pub unsafe fn machine_types(self) -> *const ZoneVector<MachineType> { self.base.second }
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
    pub parent: *mut Node,
    pub real_index: i32,
}

impl InputIterator {
    #[inline]
    pub unsafe fn parent(this: *const Self) -> *mut Node { (*this).parent }

    #[inline]
    pub unsafe fn real_index(this: *const Self) -> i32 { (*this).real_index }

    /// Get the current sparse input, returning either a real input node if
    /// the current sparse input is real, or the given {empty_value} if the
    /// current sparse input is empty.
    #[inline]
    pub unsafe fn get(this: *const Self, empty_value: *mut Node) -> *mut Node {
        if Self::is_real(this) { Self::get_real(this) } else { empty_value }
    }

    /// True if the current sparse input is an empty value.
    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { !Self::is_real(this) }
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
    pub machine_types: *const ZoneVector<MachineType>,
    pub sparse_input_mask: SparseInputMask,
}

impl TypedStateValueInfo {
    #[inline]
    pub unsafe fn new(machine_types: *const ZoneVector<MachineType>, sparse_input_mask: SparseInputMask) -> Self {
        Self { machine_types, sparse_input_mask }
    }

    #[inline]
    pub unsafe fn machine_types(self) -> *const ZoneVector<MachineType> { self.machine_types }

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
    pub semantics: *const Operator,
    pub override_output_type: optional<Type>,
}

impl SLVerifierHintParameters {
    #[inline]
    pub unsafe fn new(semantics: *const Operator, override_output_type: optional<Type>) -> Self {
        Self { semantics, override_output_type }
    }

    #[inline]
    pub unsafe fn semantics(this: *const Self) -> *const Operator { (*this).semantics }

    #[inline]
    pub unsafe fn override_output_type(this: *const Self) -> *const optional<Type> {
        &raw const (*this).override_output_type
    }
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
    pub unsafe fn output_type(this: *const Self) -> *const Type { &raw const (*this).output_type }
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
    pub cache: *const CommonOperatorGlobalCache,
    pub zone: *mut Zone,
}

impl CommonOperatorBuilder {
    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }
}

// Node wrappers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonNodeWrapperBase {
    pub base: NodeWrapper,
}

impl CommonNodeWrapperBase {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: NodeWrapper::new(node) } }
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

impl FrameState {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: CommonNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn frame_state_info(self) -> *const FrameStateInfo {
        frame_state_info_of(Node::op(self.base.base.node()))
    }

    pub const FRAME_STATE_PARAMETERS_INPUT: i32 = 0;

    pub const FRAME_STATE_LOCALS_INPUT: i32 = 1;

    pub const FRAME_STATE_STACK_INPUT: i32 = 2;

    pub const FRAME_STATE_CONTEXT_INPUT: i32 = 3;

    pub const FRAME_STATE_FUNCTION_INPUT: i32 = 4;

    pub const FRAME_STATE_OUTER_STATE_INPUT: i32 = 5;

    /// Note: The parameters should be accessed through StateValuesAccess.
    #[inline]
    pub unsafe fn parameters(self) -> *mut Node {
        let n = Node::input_at(self.base.base.node(), Self::FRAME_STATE_PARAMETERS_INPUT);
        n
    }

    #[inline]
    pub unsafe fn locals(self) -> *mut Node {
        let n = Node::input_at(self.base.base.node(), Self::FRAME_STATE_LOCALS_INPUT);
        n
    }

    /// TODO(jgruber): Consider renaming this to the more meaningful
    /// 'accumulator'.
    #[inline]
    pub unsafe fn stack(self) -> *mut Node { Node::input_at(self.base.base.node(), Self::FRAME_STATE_STACK_INPUT) }

    #[inline]
    pub unsafe fn context(self) -> *mut Node { Node::input_at(self.base.base.node(), Self::FRAME_STATE_CONTEXT_INPUT) }

    #[inline]
    pub unsafe fn function(self) -> *mut Node {
        Node::input_at(self.base.base.node(), Self::FRAME_STATE_FUNCTION_INPUT)
    }

    /// An outer frame state exists for inlined functions; otherwise it points at
    /// the start node. Could also be dead.
    #[inline]
    pub unsafe fn outer_frame_state(self) -> *mut Node {
        let result = Node::input_at(self.base.base.node(), Self::FRAME_STATE_OUTER_STATE_INPUT);
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartNode {
    pub base: CommonNodeWrapperBase,
}

impl StartNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: CommonNodeWrapperBase::new(node) } }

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
        argc.wrapping_add(closure)
            .wrapping_add(new_target)
            .wrapping_add(arg_count)
            .wrapping_add(dispatch_handle)
            .wrapping_add(context)
    }

    #[inline]
    pub unsafe fn formal_parameter_count(self) -> i32 {
        Operator::value_output_count(Node::op(self.base.base.node())).wrapping_sub(Self::EXTRA_OUTPUT_COUNT)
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
        Operator::value_output_count(Node::op(self.base.base.node())).wrapping_sub(2)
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

pub unsafe fn print_branch_hint(os: *mut ostream, hint: BranchHint) -> *mut ostream {
    match hint {
        BranchHint::None => print_str(os, c"None".as_ptr()),
        BranchHint::True => print_str(os, c"True".as_ptr()),
        BranchHint::False => print_str(os, c"False".as_ptr()),
    }
}

rt::forward!(*mut ostream as PrintOpcode<BranchHint>: print_opcode(os: Self, hint: BranchHint) -> Self = print_branch_hint);

pub unsafe fn print_branch_semantics(os: *mut ostream, semantics: BranchSemantics) -> *mut ostream {
    match semantics {
        BranchSemantics::JS => print_str(os, c"JS".as_ptr()),
        BranchSemantics::Machine => print_str(os, c"Machine".as_ptr()),
        BranchSemantics::Unspecified => print_str(os, c"Unspecified".as_ptr()),
    }
}

pub unsafe fn print_trap_id(os: *mut ostream, trap_id: TrapId) -> *mut ostream {
    match trap_id {
        trap_id::TRAP_UNREACHABLE => return print_str(os, c"TrapUnreachable".as_ptr()),
        trap_id::TRAP_MEM_OUT_OF_BOUNDS => return print_str(os, c"TrapMemOutOfBounds".as_ptr()),
        trap_id::TRAP_UNALIGNED_ACCESS => return print_str(os, c"TrapUnalignedAccess".as_ptr()),
        trap_id::TRAP_DIV_BY_ZERO => return print_str(os, c"TrapDivByZero".as_ptr()),
        trap_id::TRAP_DIV_UNREPRESENTABLE => return print_str(os, c"TrapDivUnrepresentable".as_ptr()),
        trap_id::TRAP_REM_BY_ZERO => return print_str(os, c"TrapRemByZero".as_ptr()),
        trap_id::TRAP_FLOAT_UNREPRESENTABLE => return print_str(os, c"TrapFloatUnrepresentable".as_ptr()),
        trap_id::TRAP_NULL_FUNC => return print_str(os, c"TrapNullFunc".as_ptr()),
        trap_id::TRAP_FUNC_SIG_MISMATCH => return print_str(os, c"TrapFuncSigMismatch".as_ptr()),
        trap_id::TRAP_DATA_SEGMENT_OUT_OF_BOUNDS => return print_str(os, c"TrapDataSegmentOutOfBounds".as_ptr()),
        trap_id::TRAP_ELEMENT_SEGMENT_OUT_OF_BOUNDS => return print_str(os, c"TrapElementSegmentOutOfBounds".as_ptr()),
        trap_id::TRAP_TABLE_OUT_OF_BOUNDS => return print_str(os, c"TrapTableOutOfBounds".as_ptr()),
        trap_id::TRAP_RETHROW_NULL => return print_str(os, c"TrapRethrowNull".as_ptr()),
        trap_id::TRAP_NULL_DEREFERENCE => return print_str(os, c"TrapNullDereference".as_ptr()),
        trap_id::TRAP_ILLEGAL_CAST => return print_str(os, c"TrapIllegalCast".as_ptr()),
        trap_id::TRAP_ARRAY_OUT_OF_BOUNDS => return print_str(os, c"TrapArrayOutOfBounds".as_ptr()),
        trap_id::TRAP_ARRAY_TOO_LARGE => return print_str(os, c"TrapArrayTooLarge".as_ptr()),
        trap_id::TRAP_RESUME => return print_str(os, c"TrapResume".as_ptr()),
        trap_id::TRAP_SUSPEND => return print_str(os, c"TrapSuspend".as_ptr()),
        trap_id::TRAP_SWITCH => return print_str(os, c"TrapSwitch".as_ptr()),
        trap_id::TRAP_STRING_OFFSET_OUT_OF_BOUNDS => return print_str(os, c"TrapStringOffsetOutOfBounds".as_ptr()),
        _ => {}
    }
    unreachable!()
}

rt::forward!(*mut ostream as PrintOpcode<TrapId>: print_opcode(os: Self, trap_id: TrapId) -> Self = print_trap_id);

pub unsafe fn trap_id_of(op: *const Operator) -> TrapId { *op_parameter::<TrapId, OpEqualTo<i32>, OpHash<i32>>(op) }

pub unsafe fn eq(lhs: *const BranchParameters, rhs: *const BranchParameters) -> bool {
    (*lhs).semantics() == (*rhs).semantics() && (*lhs).hint() == (*rhs).hint()
}

pub unsafe fn hash_value_branch_parameters(p: *const BranchParameters) -> usize {
    hash_combine_7::<BranchSemantics, BranchHint, BranchSemantics>((*p).semantics(), &(*p).hint())
}

rt::forward!(*const BranchParameters as HashValueWithP: hash_value(p: Self) -> usize = hash_value_branch_parameters);

pub unsafe fn print_branch_parameters(os: *mut ostream, p: *const BranchParameters) -> *mut ostream {
    print_branch_hint(print_str(print_branch_semantics(os, (*p).semantics()), c", ".as_ptr()), (*p).hint())
}

rt::forward!(*mut ostream as PrintOpcode<*const BranchParameters>: print_opcode(os: Self, p: *const BranchParameters) -> Self = print_branch_parameters);

pub unsafe fn branch_parameters_of(op: *const Operator) -> *const BranchParameters {
    op_parameter::<BranchParameters, OpEqualTo<BranchParameters>, OpHash<BranchParameters>>(op)
}

pub unsafe fn branch_hint_of(op: *const Operator) -> BranchHint {
    match IrOpcodeValue::try_from_raw(Operator::opcode(op) as u32) {
        Some(IrOpcodeValue::IfValue) => (*if_value_parameters_of(op)).hint(),
        Some(IrOpcodeValue::IfDefault) => *op_parameter::<BranchHint, OpEqualTo<BranchHint>, OpHash<BranchHint>>(op),
        // TODO(nicohartmann@): Should remove all uses of branch_hint_of for branches
        // and replace with branch_parameters_of.
        Some(IrOpcodeValue::Branch) => (*branch_parameters_of(op)).hint(),
        _ => unreachable!(),
    }
}

pub unsafe fn eq_assert_parameters(lhs: *const AssertParameters, rhs: *const AssertParameters) -> bool {
    AssertParameters::semantics(lhs) == AssertParameters::semantics(rhs)
        && strcmp(AssertParameters::condition_string(lhs), AssertParameters::condition_string(rhs)) == 0
        && strcmp(AssertParameters::file(lhs), AssertParameters::file(rhs)) == 0
        && AssertParameters::line(lhs) == AssertParameters::line(rhs)
}

pub unsafe fn hash_value_assert_parameters(p: *const AssertParameters) -> usize {
    hash_combine_4::<BranchSemantics, *const usize, *const usize, i32, usize, usize>(
        AssertParameters::semantics(p),
        &hash_range(
            AssertParameters::condition_string(p),
            AssertParameters::condition_string(p).add(rt::strlen(AssertParameters::condition_string(p))),
        ),
        &hash_range(AssertParameters::file(p), AssertParameters::file(p).add(rt::strlen(AssertParameters::file(p)))),
        &AssertParameters::line(p),
    )
}

rt::forward!(*const AssertParameters as HashValueWithP: hash_value(p: Self) -> usize = hash_value_assert_parameters);

pub unsafe fn print_assert_parameters(os: *mut ostream, p: *const AssertParameters) -> *mut ostream {
    ostream::shl_i32(
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(print_branch_semantics(os, AssertParameters::semantics(p)), c", ".as_ptr()),
                        AssertParameters::condition_string(p),
                    ),
                    c", ".as_ptr(),
                ),
                AssertParameters::file(p),
            ),
            c", ".as_ptr(),
        ),
        AssertParameters::line(p),
    )
}

rt::forward!(*mut ostream as PrintOpcode<*const AssertParameters>: print_opcode(os: Self, p: *const AssertParameters) -> Self = print_assert_parameters);

pub unsafe fn assert_parameters_of(op: *const Operator) -> *const AssertParameters {
    op_parameter::<AssertParameters, OpEqualTo<AssertParameters>, OpHash<AssertParameters>>(op)
}

/// Helper function for return nodes, because returns have a hidden value input.
pub unsafe fn value_input_count_of_return(op: *const Operator) -> i32 {
    // Return nodes have a hidden input at index 0 which we ignore in the value
    // input count.
    Operator::value_input_count(op).wrapping_sub(1)
}

pub unsafe fn eq_deoptimize_parameters(lhs: DeoptimizeParameters, rhs: DeoptimizeParameters) -> bool {
    DeoptimizeParameters::reason(&raw const lhs) == DeoptimizeParameters::reason(&raw const rhs)
        && feedback_source::eq(
            *DeoptimizeParameters::feedback(&raw const lhs),
            *DeoptimizeParameters::feedback(&raw const rhs),
        )
}

pub unsafe fn ne(lhs: DeoptimizeParameters, rhs: DeoptimizeParameters) -> bool { !eq_deoptimize_parameters(lhs, rhs) }

pub unsafe fn hash_value_deoptimize_parameters(p: DeoptimizeParameters) -> usize {
    let feedback_hash = rt::room!(FeedbackSourceHash);
    hash_combine_7::<DeoptimizeReason, usize, DeoptimizeReason>(
        DeoptimizeParameters::reason(&raw const p),
        &feedback_hash.call(DeoptimizeParameters::feedback(&raw const p)),
    )
}

rt::forward!(DeoptimizeParameters as HashValueWithTransition: hash_value(p: Self) -> usize = hash_value_deoptimize_parameters);

pub unsafe fn print_deoptimize_parameters(os: *mut ostream, p: DeoptimizeParameters) -> *mut ostream {
    print_feedback_source(
        print_str(print_deoptimize_reason(os, DeoptimizeParameters::reason(&raw const p)), c", ".as_ptr()),
        DeoptimizeParameters::feedback(&raw const p),
    )
}

rt::forward!(*mut ostream as PrintOpcode<DeoptimizeParameters>: print_opcode(os: Self, p: DeoptimizeParameters) -> Self = print_deoptimize_parameters);

pub unsafe fn deoptimize_parameters_of(op: *const Operator) -> *const DeoptimizeParameters {
    op_parameter::<DeoptimizeParameters, OpEqualTo<DeoptimizeParameters>, OpHash<DeoptimizeParameters>>(op)
}

pub unsafe fn eq_select_parameters(lhs: *const SelectParameters, rhs: *const SelectParameters) -> bool {
    (*lhs).representation() == (*rhs).representation()
        && (*lhs).hint() == (*rhs).hint()
        && (*lhs).semantics() == (*rhs).semantics()
}

pub unsafe fn ne_select_parameters(lhs: *const SelectParameters, rhs: *const SelectParameters) -> bool {
    !eq_select_parameters(lhs, rhs)
}

pub unsafe fn hash_value_select_parameters(p: *const SelectParameters) -> usize {
    hash_combine_6::<MachineRepresentation, BranchHint, BranchSemantics>(
        (*p).representation(),
        (*p).hint(),
        (*p).semantics(),
    )
}

rt::forward!(*const SelectParameters as HashValueWithP: hash_value(p: Self) -> usize = hash_value_select_parameters);

pub unsafe fn print_select_parameters(os: *mut ostream, p: *const SelectParameters) -> *mut ostream {
    print_branch_semantics(
        print_str(
            print_branch_hint(
                print_str(print_machine_representation(os, (*p).representation()), c", ".as_ptr()),
                (*p).hint(),
            ),
            c", ".as_ptr(),
        ),
        (*p).semantics(),
    )
}

rt::forward!(*mut ostream as PrintOpcode<*const SelectParameters>: print_opcode(os: Self, p: *const SelectParameters) -> Self = print_select_parameters);

pub unsafe fn select_parameters_of(op: *const Operator) -> *const SelectParameters {
    op_parameter::<SelectParameters, OpEqualTo<SelectParameters>, OpHash<SelectParameters>>(op)
}

pub unsafe fn call_descriptor_of(op: *const Operator) -> *const CallDescriptor {
    *op_parameter::<*const CallDescriptor, OpEqualTo<*const CallDescriptor>, OpHash<*const CallDescriptor>>(op)
}

pub unsafe fn projection_index_of(op: *const Operator) -> usize {
    *op_parameter::<usize, OpEqualTo<usize>, OpHash<usize>>(op)
}

pub unsafe fn phi_representation_of(op: *const Operator) -> MachineRepresentation {
    *op_parameter::<MachineRepresentation, OpEqualTo<MachineRepresentation>, OpHash<MachineRepresentation>>(op)
}

pub unsafe fn loop_exit_value_representation_of(op: *const Operator) -> MachineRepresentation {
    *op_parameter::<MachineRepresentation, OpEqualTo<MachineRepresentation>, OpHash<MachineRepresentation>>(op)
}

pub unsafe fn parameter_index_of(op: *const Operator) -> i32 {
    (*op_parameter::<ParameterInfo, OpEqualTo<ParameterInfo>, OpHash<ParameterInfo>>(op)).index()
}

pub unsafe fn parameter_info_of(op: *const Operator) -> *const ParameterInfo {
    op_parameter::<ParameterInfo, OpEqualTo<ParameterInfo>, OpHash<ParameterInfo>>(op)
}

pub unsafe fn eq_parameter_info(lhs: *const ParameterInfo, rhs: *const ParameterInfo) -> bool {
    (*lhs).index() == (*rhs).index()
}

pub unsafe fn ne_parameter_info(lhs: *const ParameterInfo, rhs: *const ParameterInfo) -> bool {
    !eq_parameter_info(lhs, rhs)
}

pub unsafe fn hash_value_parameter_info(p: *const ParameterInfo) -> usize { (*p).index() as usize }

rt::forward!(*const ParameterInfo as HashValueWithP: hash_value(p: Self) -> usize = hash_value_parameter_info);

pub unsafe fn print_parameter_info(os: *mut ostream, i: *const ParameterInfo) -> *mut ostream {
    ostream::shl_i32(os, (*i).index());
    if !(*i).debug_name().is_null() {
        print_str(print_str(os, c", debug name: ".as_ptr()), (*i).debug_name());
    }
    os
}

rt::forward!(*mut ostream as PrintOpcode<*const ParameterInfo>: print_opcode(os: Self, i: *const ParameterInfo) -> Self = print_parameter_info);

pub unsafe fn print_object_state_info(os: *mut ostream, i: *const ObjectStateInfo) -> *mut ostream {
    ostream::shl_i32(
        print_str(ostream::shl_u32(print_str(os, c"id:".as_ptr()), (*i).object_id()), c", size:".as_ptr()),
        (*i).size(),
    )
}

rt::forward!(*mut ostream as PrintOpcode<*const ObjectStateInfo>: print_opcode(os: Self, i: *const ObjectStateInfo) -> Self = print_object_state_info);

pub unsafe fn hash_value_object_state_info(p: *const ObjectStateInfo) -> usize {
    hash_combine_i32_2::<u32>((*p).object_id(), &(*p).size())
}

rt::forward!(*const ObjectStateInfo as HashValueWithP: hash_value(p: Self) -> usize = hash_value_object_state_info);

pub unsafe fn print_typed_object_state_info(os: *mut ostream, i: *const TypedObjectStateInfo) -> *mut ostream {
    print_machine_type(
        print_str(ostream::shl_u32(print_str(os, c"id:".as_ptr()), (*i).object_id()), c", ".as_ptr()),
        (*i).machine_types(),
    )
}

rt::forward!(*mut ostream as PrintOpcode<*const TypedObjectStateInfo>: print_opcode(os: Self, i: *const TypedObjectStateInfo) -> Self = print_typed_object_state_info);

pub unsafe fn hash_value_typed_object_state_info(p: *const TypedObjectStateInfo) -> usize {
    hash_combine_7::<u32, *const ZoneVector<MachineType>, u32>((*p).object_id(), &(*p).machine_types())
}

rt::forward!(*const TypedObjectStateInfo as HashValueWithP: hash_value(p: Self) -> usize = hash_value_typed_object_state_info);

pub unsafe fn eq_relocatable_ptr_constant_info(
    lhs: *const RelocatablePtrConstantInfo,
    rhs: *const RelocatablePtrConstantInfo,
) -> bool {
    (*lhs).rmode() == (*rhs).rmode() && (*lhs).value() == (*rhs).value() && (*lhs).type_() == (*rhs).type_()
}

pub unsafe fn ne_relocatable_ptr_constant_info(
    lhs: *const RelocatablePtrConstantInfo,
    rhs: *const RelocatablePtrConstantInfo,
) -> bool {
    !eq_relocatable_ptr_constant_info(lhs, rhs)
}

pub unsafe fn hash_value_relocatable_ptr_constant_info(p: *const RelocatablePtrConstantInfo) -> usize {
    hash_combine_5::<isize, i8, RelocatablePtrConstantInfoType>((*p).value(), &((*p).rmode() as i8), &(*p).type_())
}

rt::forward!(*const RelocatablePtrConstantInfo as HashValueWithP: hash_value(p: Self) -> usize = hash_value_relocatable_ptr_constant_info);

pub unsafe fn print_relocatable_ptr_constant_info(
    os: *mut ostream,
    p: *const RelocatablePtrConstantInfo,
) -> *mut ostream {
    ostream::shl_i32(
        print_str(
            ostream::shl_i32(print_str(ostream::shl_isize(os, (*p).value()), c", ".as_ptr()), (*p).rmode() as i32),
            c", ".as_ptr(),
        ),
        (*p).type_() as i32,
    )
}

rt::forward!(*mut ostream as PrintOpcode<*const RelocatablePtrConstantInfo>: print_opcode(os: Self, p: *const RelocatablePtrConstantInfo) -> Self = print_relocatable_ptr_constant_info);

impl InputIterator {
    pub unsafe fn construct(this: *mut Self, bit_mask: u32, parent: *mut Node) {
        (*this).bit_mask = bit_mask;
        (*this).parent = parent;
        (*this).real_index = 0;
    }

    /// Advance the iterator to the next sparse input. Only valid if the iterator
    /// has not reached the end.
    pub unsafe fn advance(this: *mut Self) {
        if Self::is_real(this) {
            (*this).real_index = (*this).real_index.wrapping_add(1);
        }
        (*this).bit_mask >>= 1;
    }

    /// Advance to the next real value or the end. Only valid if the iterator is
    /// not dense. Returns the number of empty values that were skipped. This can
    /// return 0 and in that case, it does not advance.
    pub unsafe fn advance_to_next_real_or_end(this: *mut Self) -> usize {
        let count = count_trailing_zeros_u32((*this).bit_mask) as usize;
        (*this).bit_mask = (*this).bit_mask.wrapping_shr(count as u32);
        count
    }

    /// Get the current sparse input's real node value. Only valid if the
    /// current sparse input is real.
    pub unsafe fn get_real(this: *const Self) -> *mut Node { Node::input_at((*this).parent, (*this).real_index) }

    /// True if the current sparse input is a real input node.
    pub unsafe fn is_real(this: *const Self) -> bool {
        (*this).bit_mask == SparseInputMask::DENSE_BIT_MASK || ((*this).bit_mask & SparseInputMask::ENTRY_MASK) != 0
    }

    /// True if the iterator has reached the end of the sparse inputs.
    pub unsafe fn is_end(this: *const Self) -> bool {
        (*this).bit_mask == SparseInputMask::END_MARKER
            || ((*this).bit_mask == SparseInputMask::DENSE_BIT_MASK
                && (*this).real_index >= Node::input_count((*this).parent))
    }
}

impl SparseInputMask {
    /// Counts how many real values are in the sparse array. Only valid for
    /// non-dense masks.
    pub unsafe fn count_real(this: *const Self) -> i32 {
        count_population_u32((*this).bit_mask).wrapping_sub(count_population_u32(Self::END_MARKER)) as i32
    }

    /// Returns an iterator over the sparse inputs of {node}.
    pub unsafe fn iterate_over_inputs(this: *mut Self, node: *mut Node) -> InputIterator {
        rt::local!(v = InputIterator::construct((*this).bit_mask, node));
        *v
    }
}

pub unsafe fn eq_sparse_input_mask(lhs: *const SparseInputMask, rhs: *const SparseInputMask) -> bool {
    (*lhs).mask() == (*rhs).mask()
}

pub unsafe fn ne_sparse_input_mask(lhs: *const SparseInputMask, rhs: *const SparseInputMask) -> bool {
    !eq_sparse_input_mask(lhs, rhs)
}

pub unsafe fn hash_value_sparse_input_mask(p: *const SparseInputMask) -> usize { hash_value_u32((*p).mask()) }

rt::forward!(*const SparseInputMask as HashValueWithP: hash_value(p: Self) -> usize = hash_value_sparse_input_mask);

pub unsafe fn print_sparse_input_mask(os: *mut ostream, p: *const SparseInputMask) -> *mut ostream {
    if (*p).is_dense() {
        print_str(os, c"dense".as_ptr())
    } else {
        let mut mask = (*p).mask();
        print_str(os, c"sparse:".as_ptr());
        while mask != SparseInputMask::END_MARKER {
            if (mask & SparseInputMask::ENTRY_MASK) != 0 {
                print_str(os, c"^".as_ptr());
            } else {
                print_str(os, c".".as_ptr());
            }
            mask >>= 1;
        }
        os
    }
}

rt::forward!(*mut ostream as PrintOpcode<*const SparseInputMask>: print_opcode(os: Self, p: *const SparseInputMask) -> Self = print_sparse_input_mask);

pub unsafe fn eq_typed_state_value_info(lhs: *const TypedStateValueInfo, rhs: *const TypedStateValueInfo) -> bool {
    (*lhs).machine_types() == (*rhs).machine_types()
        && eq_sparse_input_mask(&(*lhs).sparse_input_mask(), &(*rhs).sparse_input_mask())
}

pub unsafe fn ne_typed_state_value_info(lhs: *const TypedStateValueInfo, rhs: *const TypedStateValueInfo) -> bool {
    !eq_typed_state_value_info(lhs, rhs)
}

pub unsafe fn hash_value_typed_state_value_info(p: *const TypedStateValueInfo) -> usize {
    hash_combine::<
        *const ZoneVector<MachineType>,
        *const SparseInputMask,
        *const ZoneVector<MachineType>,
        SparseInputMask,
    >((*p).machine_types(), &(*p).sparse_input_mask())
}

rt::forward!(*const TypedStateValueInfo as HashValueWithP: hash_value(p: Self) -> usize = hash_value_typed_state_value_info);

pub unsafe fn print_typed_state_value_info(os: *mut ostream, p: *const TypedStateValueInfo) -> *mut ostream {
    print_sparse_input_mask(
        print_str(print_machine_type(os, (*p).machine_types()), c", ".as_ptr()),
        &(*p).sparse_input_mask(),
    )
}

rt::forward!(*mut ostream as PrintOpcode<*const TypedStateValueInfo>: print_opcode(os: Self, p: *const TypedStateValueInfo) -> Self = print_typed_state_value_info);

pub unsafe fn hash_value_region_observability(observability: RegionObservability) -> usize { observability as usize }

rt::forward!(RegionObservability as HashValueWithId: hash_value(observability: Self) -> usize = hash_value_region_observability);

pub unsafe fn print_region_observability(os: *mut ostream, observability: RegionObservability) -> *mut ostream {
    match observability {
        RegionObservability::Observable => print_str(os, c"observable".as_ptr()),
        RegionObservability::NotObservable => print_str(os, c"not-observable".as_ptr()),
    }
}

rt::forward!(*mut ostream as PrintOpcode<RegionObservability>: print_opcode(os: Self, observability: RegionObservability) -> Self = print_region_observability);

pub unsafe fn region_observability_of(op: *const Operator) -> RegionObservability {
    *op_parameter::<RegionObservability, OpEqualTo<RegionObservability>, OpHash<RegionObservability>>(op)
}

pub unsafe fn type_guard_type_of(op: *const Operator) -> Type {
    *op_parameter::<Type, OpEqualTo<Type>, OpHash<Type>>(op)
}

pub unsafe fn print_machine_type(os: *mut ostream, types: *const ZoneVector<MachineType>) -> *mut ostream {
    // Print all the MachineTypes, separated by commas.
    let mut first = true;
    for elem in rt::values(ZoneVector::<MachineType>::begin(types), ZoneVector::<MachineType>::end(types)) {
        if !first {
            print_str(os, c", ".as_ptr());
        }
        first = false;
        machine_type::print_machine_type(os, elem);
    }
    os
}

pub unsafe fn osr_value_index_of(op: *const Operator) -> i32 { *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(op) }

pub unsafe fn sparse_input_mask_of(op: *const Operator) -> SparseInputMask {
    if Operator::opcode(op) as i32 == IrOpcodeValue::TypedStateValues as i32 {
        return (*op_parameter::<TypedStateValueInfo, OpEqualTo<TypedStateValueInfo>, OpHash<TypedStateValueInfo>>(op))
            .sparse_input_mask();
    }
    *op_parameter::<SparseInputMask, OpEqualTo<SparseInputMask>, OpHash<SparseInputMask>>(op)
}

pub unsafe fn machine_types_of(op: *const Operator) -> *const ZoneVector<MachineType> {
    if Operator::opcode(op) as i32 == IrOpcodeValue::TypedStateValues as i32 {
        return (*op_parameter::<TypedStateValueInfo, OpEqualTo<TypedStateValueInfo>, OpHash<TypedStateValueInfo>>(op))
            .machine_types();
    }
    (*op_parameter::<TypedObjectStateInfo, OpEqualTo<TypedObjectStateInfo>, OpHash<TypedObjectStateInfo>>(op))
        .machine_types()
}

pub unsafe fn eq_if_value_parameters(l: *const IfValueParameters, r: *const IfValueParameters) -> bool {
    (*l).value() == (*r).value() && (*l).comparison_order() == (*r).comparison_order() && (*l).hint() == (*r).hint()
}

pub unsafe fn hash_value_if_value_parameters(p: *const IfValueParameters) -> usize {
    hash_combine_i32((*p).value(), &(*p).comparison_order(), &(*p).hint())
}

rt::forward!(*const IfValueParameters as HashValueWithP: hash_value(p: Self) -> usize = hash_value_if_value_parameters);

pub unsafe fn print_if_value_parameters(out: *mut ostream, p: *const IfValueParameters) -> *mut ostream {
    print_str(
        print_branch_hint(
            print_str(
                ostream::shl_i32(
                    print_str(ostream::shl_i32(out, (*p).value()), c" (order ".as_ptr()),
                    (*p).comparison_order(),
                ),
                c", hint ".as_ptr(),
            ),
            (*p).hint(),
        ),
        c")".as_ptr(),
    );
    out
}

rt::forward!(*mut ostream as PrintOpcode<*const IfValueParameters>: print_opcode(out: Self, p: *const IfValueParameters) -> Self = print_if_value_parameters);

pub unsafe fn if_value_parameters_of(op: *const Operator) -> *const IfValueParameters {
    op_parameter::<IfValueParameters, OpEqualTo<IfValueParameters>, OpHash<IfValueParameters>>(op)
}

pub unsafe fn eq_sl_verifier_hint_parameters(
    p1: *const SLVerifierHintParameters,
    p2: *const SLVerifierHintParameters,
) -> bool {
    SLVerifierHintParameters::semantics(p1) == SLVerifierHintParameters::semantics(p2)
        && eq_type(
            SLVerifierHintParameters::override_output_type(p1),
            SLVerifierHintParameters::override_output_type(p2),
        )
}

pub unsafe fn hash_value_sl_verifier_hint_parameters(p: *const SLVerifierHintParameters) -> usize {
    hash_combine_7::<*const Operator, usize, *const Operator>(
        SLVerifierHintParameters::semantics(p),
        &if (*SLVerifierHintParameters::override_output_type(p)).to_bool() {
            turbofan_types::hash_value(*optional::<Type>::deref(SLVerifierHintParameters::override_output_type(p)))
        } else {
            0
        },
    )
}

rt::forward!(*const SLVerifierHintParameters as HashValueWithP: hash_value(p: Self) -> usize = hash_value_sl_verifier_hint_parameters);

pub unsafe fn print_sl_verifier_hint_parameters(out: *mut ostream, p: *const SLVerifierHintParameters) -> *mut ostream {
    if !SLVerifierHintParameters::semantics(p).is_null() {
        Operator::print_to(SLVerifierHintParameters::semantics(p), out, PrintVerbosity::Verbose);
    } else {
        print_str(out, c"nullptr".as_ptr());
    }
    let t = SLVerifierHintParameters::override_output_type(p);
    if (*t).to_bool() {
        print_str(out, c", ".as_ptr());
        Type::print_to(optional::<Type>::arrow_2(t), out);
    } else {
        print_str(out, c", nullopt".as_ptr());
    }
    out
}

rt::forward!(*mut ostream as PrintOpcode<*const SLVerifierHintParameters>: print_opcode(out: Self, p: *const SLVerifierHintParameters) -> Self = print_sl_verifier_hint_parameters);

pub unsafe fn sl_verifier_hint_parameters_of(op: *const Operator) -> *const SLVerifierHintParameters {
    op_parameter::<SLVerifierHintParameters, OpEqualTo<SLVerifierHintParameters>, OpHash<SLVerifierHintParameters>>(op)
}

pub unsafe fn eq_exit_machine_graph_parameters(
    lhs: *const ExitMachineGraphParameters,
    rhs: *const ExitMachineGraphParameters,
) -> bool {
    (*lhs).output_representation() == (*rhs).output_representation()
        && Type::equals(ExitMachineGraphParameters::output_type(lhs), *ExitMachineGraphParameters::output_type(rhs))
}

pub unsafe fn hash_value_exit_machine_graph_parameters(p: *const ExitMachineGraphParameters) -> usize {
    hash_combine::<MachineRepresentation, Type, MachineRepresentation, Type>(
        (*p).output_representation(),
        *ExitMachineGraphParameters::output_type(p),
    )
}

rt::forward!(*const ExitMachineGraphParameters as HashValueWithP: hash_value(p: Self) -> usize = hash_value_exit_machine_graph_parameters);

pub unsafe fn print_exit_machine_graph_parameters(
    os: *mut ostream,
    p: *const ExitMachineGraphParameters,
) -> *mut ostream {
    print_type(
        print_str(print_machine_representation(os, (*p).output_representation()), c", ".as_ptr()),
        *ExitMachineGraphParameters::output_type(p),
    )
}

rt::forward!(*mut ostream as PrintOpcode<*const ExitMachineGraphParameters>: print_opcode(os: Self, p: *const ExitMachineGraphParameters) -> Self = print_exit_machine_graph_parameters);

pub unsafe fn exit_machine_graph_parameters_of(op: *const Operator) -> *const ExitMachineGraphParameters {
    op_parameter::<ExitMachineGraphParameters, OpEqualTo<ExitMachineGraphParameters>, OpHash<ExitMachineGraphParameters>>(
        op,
    )
}

pub unsafe fn hash_value_load_trusted_pointer_parameters(params: *const LoadTrustedPointerParameters) -> usize {
    hash_combine_i32_i32::<CppHeapPointerTagRange>((*params).offset, &raw const (*params).tag)
}

rt::forward!(*const LoadTrustedPointerParameters as HashValueWithP: hash_value(params: Self) -> usize = hash_value_load_trusted_pointer_parameters);

pub unsafe fn print_load_trusted_pointer_parameters(
    os: *mut ostream,
    params: LoadTrustedPointerParameters,
) -> *mut ostream {
    ostream::shl_u16(
        print_str(
            ostream::shl_u16(
                print_str(
                    ostream::shl_i32(print_str(os, c"offset=".as_ptr()), params.offset),
                    c", tag.first=".as_ptr(),
                ),
                params.tag.first,
            ),
            c", tag.last=".as_ptr(),
        ),
        params.tag.last,
    )
}

rt::forward!(*mut ostream as PrintOpcode<LoadTrustedPointerParameters>: print_opcode(os: Self, params: LoadTrustedPointerParameters) -> Self = print_load_trusted_pointer_parameters);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadTrustedPointerOperator {
    pub base: Operator1<LoadTrustedPointerParameters>,
}

impl LoadTrustedPointerOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<LoadTrustedPointerParameters>>::destroy_load_trusted_pointer_parameters(
            this as *mut Operator1<LoadTrustedPointerParameters>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, offset: i32, tag: CppHeapPointerTagRange) {
        <Operator1<LoadTrustedPointerParameters>>::construct_load_trusted_pointer_parameters(
            this as *mut Operator1<LoadTrustedPointerParameters>,
            IrOpcodeValue::LoadTrustedPointer as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            c"LoadTrustedPointer".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            0,
            LoadTrustedPointerParameters { offset, tag },
        );
        (*this).base.base.vptr = rt::table!(LOAD_TRUSTED_POINTER_OPERATOR_VTABLE);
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
        type_info: std::ptr::null(),
        slots: LoadTrustedPointerOperatorVtable {
            destroy: LoadTrustedPointerOperator::destroy,
            delete: |p0| unsafe {
                LoadTrustedPointerOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<LoadTrustedPointerOperator>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<LoadTrustedPointerParameters>>::equals_load_trusted_pointer_parameters(
                    p0 as *const Operator1<LoadTrustedPointerParameters>,
                    p1,
                )
            },
            hash_code: |p0| unsafe {
                <Operator1<LoadTrustedPointerParameters>>::hash_code_load_trusted_pointer_parameters(
                    p0 as *const Operator1<LoadTrustedPointerParameters>,
                )
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<LoadTrustedPointerParameters>>::print_to_impl(
                    p0 as *const Operator1<LoadTrustedPointerParameters>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<LoadTrustedPointerParameters>>::print_parameter(
                    p0 as *const Operator1<LoadTrustedPointerParameters>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

impl CommonOperatorBuilder {
    pub unsafe fn load_trusted_pointer(this: *mut Self, offset: i32, tag: CppHeapPointerTagRange) -> *const Operator {
        Zone::make_load_trusted_pointer_operator((*this).zone, offset, tag) as *const Operator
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
    pub unsafe fn construct(this: *mut Self) {
        PlugOperator::construct(&raw mut (*this).plug_operator);
        DeadOperator::construct(&raw mut (*this).dead_operator);
        UnreachableOperator::construct(&raw mut (*this).unreachable_operator);
        IfTrueOperator::construct(&raw mut (*this).if_true_operator);
        IfFalseOperator::construct(&raw mut (*this).if_false_operator);
        IfSuccessOperator::construct(&raw mut (*this).if_success_operator);
        IfExceptionOperator::construct(&raw mut (*this).if_exception_operator);
        ThrowOperator::construct(&raw mut (*this).throw_operator);
        TerminateOperator::construct(&raw mut (*this).terminate_operator);
        LoopExitOperator::construct(&raw mut (*this).loop_exit_operator);
        LoopExitEffectOperator::construct(&raw mut (*this).loop_exit_effect_operator);
        CheckpointOperator::construct(&raw mut (*this).checkpoint_operator);
        FinishRegionOperator::construct(&raw mut (*this).finish_region_operator);
        RetainOperator::construct(&raw mut (*this).retain_operator);
        EndOperator::<1>::construct(&raw mut (*this).end1_operator);
        EndOperator::<2>::construct(&raw mut (*this).end2_operator);
        EndOperator::<3>::construct(&raw mut (*this).end3_operator);
        EndOperator::<4>::construct(&raw mut (*this).end4_operator);
        EndOperator::<5>::construct(&raw mut (*this).end5_operator);
        EndOperator::<6>::construct(&raw mut (*this).end6_operator);
        EndOperator::<7>::construct(&raw mut (*this).end7_operator);
        EndOperator::<8>::construct(&raw mut (*this).end8_operator);
        ReturnOperator::<1>::construct(&raw mut (*this).return1_operator);
        ReturnOperator::<2>::construct(&raw mut (*this).return2_operator);
        ReturnOperator::<3>::construct(&raw mut (*this).return3_operator);
        ReturnOperator::<4>::construct(&raw mut (*this).return4_operator);
        BranchOperator::<{ BranchSemantics::JS as i32 }, { BranchHint::None as u8 }>::construct_js_none(
            &raw mut (*this).branch_js_none_operator,
        );
        BranchOperator::<{ BranchSemantics::JS as i32 }, { BranchHint::True as u8 }>::construct_js_true(
            &raw mut (*this).branch_js_true_operator,
        );
        BranchOperator::<{ BranchSemantics::JS as i32 }, { BranchHint::False as u8 }>::construct_js_false(
            &raw mut (*this).branch_js_false_operator,
        );
        BranchOperator::<{ BranchSemantics::Machine as i32 }, { BranchHint::None as u8 }>::construct_machine_none(
            &raw mut (*this).branch_machine_none_operator,
        );
        BranchOperator::<{ BranchSemantics::Machine as i32 }, { BranchHint::True as u8 }>::construct_machine_true(
            &raw mut (*this).branch_machine_true_operator,
        );
        BranchOperator::<{ BranchSemantics::Machine as i32 }, { BranchHint::False as u8 }>::construct_machine_false(
            &raw mut (*this).branch_machine_false_operator,
        );
        BranchOperator::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::None as u8 }>::construct_unspecified_none(&raw mut (*this).branch_unspecified_none_operator);
        BranchOperator::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::True as u8 }>::construct_unspecified_true(&raw mut (*this).branch_unspecified_true_operator);
        BranchOperator::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::False as u8 }>::construct_unspecified_false(&raw mut (*this).branch_unspecified_false_operator);
        EffectPhiOperator::<1>::construct(&raw mut (*this).effect_phi1_operator);
        EffectPhiOperator::<2>::construct(&raw mut (*this).effect_phi2_operator);
        EffectPhiOperator::<3>::construct(&raw mut (*this).effect_phi3_operator);
        EffectPhiOperator::<4>::construct(&raw mut (*this).effect_phi4_operator);
        EffectPhiOperator::<5>::construct(&raw mut (*this).effect_phi5_operator);
        EffectPhiOperator::<6>::construct(&raw mut (*this).effect_phi6_operator);
        BeginRegionOperator::<{ RegionObservability::Observable as u8 }>::construct_observable(
            &raw mut (*this).begin_region_observable_operator,
        );
        BeginRegionOperator::<{ RegionObservability::NotObservable as u8 }>::construct_not_observable(
            &raw mut (*this).begin_region_not_observable_operator,
        );
        LoopOperator::<1>::construct(&raw mut (*this).loop1_operator);
        LoopOperator::<2>::construct(&raw mut (*this).loop2_operator);
        MergeOperator::<1>::construct(&raw mut (*this).merge1_operator);
        MergeOperator::<2>::construct(&raw mut (*this).merge2_operator);
        MergeOperator::<3>::construct(&raw mut (*this).merge3_operator);
        MergeOperator::<4>::construct(&raw mut (*this).merge4_operator);
        MergeOperator::<5>::construct(&raw mut (*this).merge5_operator);
        MergeOperator::<6>::construct(&raw mut (*this).merge6_operator);
        MergeOperator::<7>::construct(&raw mut (*this).merge7_operator);
        MergeOperator::<8>::construct(&raw mut (*this).merge8_operator);
        LoopExitValueOperator::construct(&raw mut (*this).loop_exit_valuek_tagged_operator);
        DeoptimizeOperator::<{ DeoptimizeReason::MinusZero as u8 }>::construct_minus_zero(
            &raw mut (*this).deoptimize_minus_zero_operator,
        );
        DeoptimizeOperator::<{ DeoptimizeReason::WrongMap as u8 }>::construct_wrong_map(
            &raw mut (*this).deoptimize_wrong_map_operator,
        );
        DeoptimizeOperator::<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess as u8 }>::construct_insufficient_type_feedback_for_generic_keyed_access(&raw mut (*this).deoptimize_insufficient_type_feedback_for_generic_keyed_access_operator);
        DeoptimizeOperator::<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess as u8 }>::construct_insufficient_type_feedback_for_generic_named_access(&raw mut (*this).deoptimize_insufficient_type_feedback_for_generic_named_access_operator);
        DeoptimizeIfOperator::<{ DeoptimizeReason::DivisionByZero as u8 }>::construct_division_by_zero(
            &raw mut (*this).deoptimize_if_division_by_zero_operator,
        );
        DeoptimizeIfOperator::<{ DeoptimizeReason::Hole as u8 }>::construct_hole(
            &raw mut (*this).deoptimize_if_hole_operator,
        );
        DeoptimizeIfOperator::<{ DeoptimizeReason::MinusZero as u8 }>::construct_minus_zero(
            &raw mut (*this).deoptimize_if_minus_zero_operator,
        );
        DeoptimizeIfOperator::<{ DeoptimizeReason::Overflow as u8 }>::construct_overflow(
            &raw mut (*this).deoptimize_if_overflow_operator,
        );
        DeoptimizeIfOperator::<{ DeoptimizeReason::Smi as u8 }>::construct_smi(
            &raw mut (*this).deoptimize_if_smi_operator,
        );
        DeoptimizeUnlessOperator::<{ DeoptimizeReason::LostPrecision as u8 }>::construct_lost_precision(
            &raw mut (*this).deoptimize_unless_lost_precision_operator,
        );
        DeoptimizeUnlessOperator::<{ DeoptimizeReason::LostPrecisionOrNaN as u8 }>::construct_lost_precision_or_nan(
            &raw mut (*this).deoptimize_unless_lost_precision_or_nan_operator,
        );
        DeoptimizeUnlessOperator::<{ DeoptimizeReason::NotAHeapNumber as u8 }>::construct_not_a_heap_number(
            &raw mut (*this).deoptimize_unless_not_a_heap_number_operator,
        );
        DeoptimizeUnlessOperator::<{ DeoptimizeReason::NotANumberOrOddball as u8 }>::construct_not_a_number_or_oddball(
            &raw mut (*this).deoptimize_unless_not_a_number_or_oddball_operator,
        );
        DeoptimizeUnlessOperator::<{ DeoptimizeReason::NotASmi as u8 }>::construct_not_a_smi(
            &raw mut (*this).deoptimize_unless_not_a_smi_operator,
        );
        DeoptimizeUnlessOperator::<{ DeoptimizeReason::OutOfBounds as u8 }>::construct_out_of_bounds(
            &raw mut (*this).deoptimize_unless_out_of_bounds_operator,
        );
        DeoptimizeUnlessOperator::<{ DeoptimizeReason::WrongInstanceType as u8 }>::construct_wrong_instance_type(
            &raw mut (*this).deoptimize_unless_wrong_instance_type_operator,
        );
        DeoptimizeUnlessOperator::<{ DeoptimizeReason::WrongMap as u8 }>::construct_wrong_map(
            &raw mut (*this).deoptimize_unless_wrong_map_operator,
        );
        TrapIfOperator::<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true>::construct_trap_div_unrepresentable(
            &raw mut (*this).trap_if_trap_div_unrepresentable_operator_with_frame_state,
        );
        TrapIfOperator::<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true>::construct_trap_float_unrepresentable(
            &raw mut (*this).trap_if_trap_float_unrepresentable_operator_with_frame_state,
        );
        TrapIfOperator::<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false>::construct_trap_div_unrepresentable(
            &raw mut (*this).trap_if_trap_div_unrepresentable_operator_without_frame_state,
        );
        TrapIfOperator::<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false>::construct_trap_float_unrepresentable(
            &raw mut (*this).trap_if_trap_float_unrepresentable_operator_without_frame_state,
        );
        TrapUnlessOperator::<{ trap_id::TRAP_UNREACHABLE }, true>::construct_trap_unreachable(
            &raw mut (*this).trap_unless_trap_unreachable_operator_with_frame_state,
        );
        TrapUnlessOperator::<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, true>::construct_trap_mem_out_of_bounds(
            &raw mut (*this).trap_unless_trap_mem_out_of_bounds_operator_with_frame_state,
        );
        TrapUnlessOperator::<{ trap_id::TRAP_DIV_BY_ZERO }, true>::construct_trap_div_by_zero(
            &raw mut (*this).trap_unless_trap_div_by_zero_operator_with_frame_state,
        );
        TrapUnlessOperator::<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true>::construct_trap_div_unrepresentable(
            &raw mut (*this).trap_unless_trap_div_unrepresentable_operator_with_frame_state,
        );
        TrapUnlessOperator::<{ trap_id::TRAP_REM_BY_ZERO }, true>::construct_trap_rem_by_zero(
            &raw mut (*this).trap_unless_trap_rem_by_zero_operator_with_frame_state,
        );
        TrapUnlessOperator::<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true>::construct_trap_float_unrepresentable(
            &raw mut (*this).trap_unless_trap_float_unrepresentable_operator_with_frame_state,
        );
        TrapUnlessOperator::<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, true>::construct_trap_table_out_of_bounds(
            &raw mut (*this).trap_unless_trap_table_out_of_bounds_operator_with_frame_state,
        );
        TrapUnlessOperator::<{ trap_id::TRAP_NULL_FUNC }, true>::construct_trap_null_func(
            &raw mut (*this).trap_unless_trap_null_func_operator_with_frame_state,
        );
        TrapUnlessOperator::<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, true>::construct_trap_func_sig_mismatch(
            &raw mut (*this).trap_unless_trap_func_sig_mismatch_operator_with_frame_state,
        );
        TrapUnlessOperator::<{ trap_id::TRAP_UNREACHABLE }, false>::construct_trap_unreachable(
            &raw mut (*this).trap_unless_trap_unreachable_operator_without_frame_state,
        );
        TrapUnlessOperator::<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, false>::construct_trap_mem_out_of_bounds(
            &raw mut (*this).trap_unless_trap_mem_out_of_bounds_operator_without_frame_state,
        );
        TrapUnlessOperator::<{ trap_id::TRAP_DIV_BY_ZERO }, false>::construct_trap_div_by_zero(
            &raw mut (*this).trap_unless_trap_div_by_zero_operator_without_frame_state,
        );
        TrapUnlessOperator::<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false>::construct_trap_div_unrepresentable(
            &raw mut (*this).trap_unless_trap_div_unrepresentable_operator_without_frame_state,
        );
        TrapUnlessOperator::<{ trap_id::TRAP_REM_BY_ZERO }, false>::construct_trap_rem_by_zero(
            &raw mut (*this).trap_unless_trap_rem_by_zero_operator_without_frame_state,
        );
        TrapUnlessOperator::<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false>::construct_trap_float_unrepresentable(
            &raw mut (*this).trap_unless_trap_float_unrepresentable_operator_without_frame_state,
        );
        TrapUnlessOperator::<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, false>::construct_trap_table_out_of_bounds(
            &raw mut (*this).trap_unless_trap_table_out_of_bounds_operator_without_frame_state,
        );
        TrapUnlessOperator::<{ trap_id::TRAP_NULL_FUNC }, false>::construct_trap_null_func(
            &raw mut (*this).trap_unless_trap_null_func_operator_without_frame_state,
        );
        TrapUnlessOperator::<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, false>::construct_trap_func_sig_mismatch(
            &raw mut (*this).trap_unless_trap_func_sig_mismatch_operator_without_frame_state,
        );
        PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 1>::construct_1(&raw mut (*this).phik_tagged1_operator);
        PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 2>::construct_2_tagged(
            &raw mut (*this).phik_tagged2_operator,
        );
        PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 3>::construct_3(&raw mut (*this).phik_tagged3_operator);
        PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 4>::construct_4(&raw mut (*this).phik_tagged4_operator);
        PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 5>::construct_5(&raw mut (*this).phik_tagged5_operator);
        PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 6>::construct_6(&raw mut (*this).phik_tagged6_operator);
        PhiOperator::<{ MachineRepresentation::Bit as u8 }, 2>::construct_2_bit(&raw mut (*this).phik_bit2_operator);
        PhiOperator::<{ MachineRepresentation::Float64 as u8 }, 2>::construct_2_float64(
            &raw mut (*this).phik_float642_operator,
        );
        PhiOperator::<{ MachineRepresentation::Word32 as u8 }, 2>::construct_2_word32(
            &raw mut (*this).phik_word322_operator,
        );
        InductionVariablePhiOperator::<4>::construct(&raw mut (*this).induction_variable_phi4_operator);
        InductionVariablePhiOperator::<5>::construct(&raw mut (*this).induction_variable_phi5_operator);
        InductionVariablePhiOperator::<6>::construct(&raw mut (*this).induction_variable_phi6_operator);
        InductionVariablePhiOperator::<7>::construct(&raw mut (*this).induction_variable_phi7_operator);
        ParameterOperator::<0>::construct(&raw mut (*this).parameter0_operator);
        ParameterOperator::<1>::construct(&raw mut (*this).parameter1_operator);
        ParameterOperator::<2>::construct(&raw mut (*this).parameter2_operator);
        ParameterOperator::<3>::construct(&raw mut (*this).parameter3_operator);
        ParameterOperator::<4>::construct(&raw mut (*this).parameter4_operator);
        ParameterOperator::<5>::construct(&raw mut (*this).parameter5_operator);
        ParameterOperator::<6>::construct(&raw mut (*this).parameter6_operator);
        ProjectionOperator::<0>::construct(&raw mut (*this).projection0_operator);
        ProjectionOperator::<1>::construct(&raw mut (*this).projection1_operator);
        StateValuesOperator::<0>::construct(&raw mut (*this).state_values0_operator);
        StateValuesOperator::<1>::construct(&raw mut (*this).state_values1_operator);
        StateValuesOperator::<2>::construct(&raw mut (*this).state_values2_operator);
        StateValuesOperator::<3>::construct(&raw mut (*this).state_values3_operator);
        StateValuesOperator::<4>::construct(&raw mut (*this).state_values4_operator);
        StateValuesOperator::<5>::construct(&raw mut (*this).state_values5_operator);
        StateValuesOperator::<6>::construct(&raw mut (*this).state_values6_operator);
        StateValuesOperator::<7>::construct(&raw mut (*this).state_values7_operator);
        StateValuesOperator::<8>::construct(&raw mut (*this).state_values8_operator);
        StateValuesOperator::<10>::construct(&raw mut (*this).state_values10_operator);
        StateValuesOperator::<11>::construct(&raw mut (*this).state_values11_operator);
        StateValuesOperator::<12>::construct(&raw mut (*this).state_values12_operator);
        StateValuesOperator::<13>::construct(&raw mut (*this).state_values13_operator);
        StateValuesOperator::<14>::construct(&raw mut (*this).state_values14_operator);
    }
}

rt::forward!(CommonOperatorGlobalCache as Construct_2: construct(this: *mut Self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckpointOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinishRegionOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfExceptionOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfFalseOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfSuccessOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfTrueOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopExitEffectOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopExitOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlugOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RetainOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnreachableOperator {
    pub base: Operator,
}

impl CheckpointOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Checkpoint as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Kontrol),
            c"Checkpoint".as_ptr(),
            0,
            1,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr = rt::table!(CHECKPOINT_OPERATOR_VTABLE);
    }
}

impl DeadOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Dead as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
            c"Dead".as_ptr(),
            0,
            0,
            0,
            1,
            1,
            1,
        );
        (*this).base.vptr = rt::table!(DEAD_OPERATOR_VTABLE);
    }
}

impl FinishRegionOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::FinishRegion as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Kontrol),
            c"FinishRegion".as_ptr(),
            1,
            1,
            0,
            1,
            1,
            0,
        );
        (*this).base.vptr = rt::table!(FINISH_REGION_OPERATOR_VTABLE);
    }
}

impl IfExceptionOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::IfException as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Kontrol),
            c"IfException".as_ptr(),
            0,
            1,
            1,
            1,
            1,
            1,
        );
        (*this).base.vptr = rt::table!(IF_EXCEPTION_OPERATOR_VTABLE);
    }
}

impl IfFalseOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::IfFalse as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Kontrol),
            c"IfFalse".as_ptr(),
            0,
            0,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = rt::table!(IF_FALSE_OPERATOR_VTABLE);
    }
}

impl IfSuccessOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::IfSuccess as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Kontrol),
            c"IfSuccess".as_ptr(),
            0,
            0,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = rt::table!(IF_SUCCESS_OPERATOR_VTABLE);
    }
}

impl IfTrueOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::IfTrue as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Kontrol),
            c"IfTrue".as_ptr(),
            0,
            0,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = rt::table!(IF_TRUE_OPERATOR_VTABLE);
    }
}

impl LoopExitEffectOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::LoopExitEffect as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            c"LoopExitEffect".as_ptr(),
            0,
            1,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr = rt::table!(LOOP_EXIT_EFFECT_OPERATOR_VTABLE);
    }
}

impl LoopExitOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::LoopExit as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Kontrol),
            c"LoopExit".as_ptr(),
            0,
            0,
            2,
            0,
            0,
            1,
        );
        (*this).base.vptr = rt::table!(LOOP_EXIT_OPERATOR_VTABLE);
    }
}

impl PlugOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Plug as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"Plug".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
        );
        (*this).base.vptr = rt::table!(PLUG_OPERATOR_VTABLE);
    }
}

impl RetainOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Retain as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Kontrol),
            c"Retain".as_ptr(),
            1,
            1,
            0,
            0,
            1,
            0,
        );
        (*this).base.vptr = rt::table!(RETAIN_OPERATOR_VTABLE);
    }
}

impl TerminateOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Terminate as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Kontrol),
            c"Terminate".as_ptr(),
            0,
            1,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = rt::table!(TERMINATE_OPERATOR_VTABLE);
    }
}

impl ThrowOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Throw as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Kontrol),
            c"Throw".as_ptr(),
            0,
            1,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = rt::table!(THROW_OPERATOR_VTABLE);
    }
}

impl UnreachableOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Unreachable as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
            c"Unreachable".as_ptr(),
            0,
            1,
            1,
            1,
            1,
            0,
        );
        (*this).base.vptr = rt::table!(UNREACHABLE_OPERATOR_VTABLE);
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

impl EndOperator<1> {
    /// counts
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            1,
            0,
            0,
            0,
        );
        (*this).base.vptr = rt::table!(END_OPERATOR_1_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EndOperator<2> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            2,
            0,
            0,
            0,
        );
        (*this).base.vptr = rt::table!(END_OPERATOR_2_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EndOperator<3> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            3,
            0,
            0,
            0,
        );
        (*this).base.vptr = rt::table!(END_OPERATOR_3_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EndOperator<4> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            4,
            0,
            0,
            0,
        );
        (*this).base.vptr = rt::table!(END_OPERATOR_4_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EndOperator<5> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            5,
            0,
            0,
            0,
        );
        (*this).base.vptr = rt::table!(END_OPERATOR_5_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EndOperator<6> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            6,
            0,
            0,
            0,
        );
        (*this).base.vptr = rt::table!(END_OPERATOR_6_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EndOperator<7> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            7,
            0,
            0,
            0,
        );
        (*this).base.vptr = rt::table!(END_OPERATOR_7_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EndOperator<8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            8,
            0,
            0,
            0,
        );
        (*this).base.vptr = rt::table!(END_OPERATOR_8_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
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

impl ReturnOperator<1> {
    /// counts
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Return as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
            /* name */ c"Return".as_ptr(),
            1 + 1,
            1,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = rt::table!(RETURN_OPERATOR_1_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ReturnOperator<2> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Return as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
            /* name */ c"Return".as_ptr(),
            2 + 1,
            1,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = rt::table!(RETURN_OPERATOR_2_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ReturnOperator<3> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Return as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
            /* name */ c"Return".as_ptr(),
            3 + 1,
            1,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = rt::table!(RETURN_OPERATOR_3_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ReturnOperator<4> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Return as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
            /* name */ c"Return".as_ptr(),
            4 + 1,
            1,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = rt::table!(RETURN_OPERATOR_4_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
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

impl BranchOperator<{ BranchSemantics::JS as i32 }, { BranchHint::False as u8 }> {
    /// parameter
    #[inline]
    pub unsafe fn construct_js_false(this: *mut Self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            this as *mut Operator1<BranchParameters>,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::JS, BranchHint::False),
        );
        (*this).base.base.vptr = rt::table!(BRANCH_OPERATOR_JS_FALSE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_js_false(this: *mut Self) {
        <Operator1<BranchParameters>>::destroy_branch_parameters(this as *mut Operator1<BranchParameters>);
    }
}

impl BranchOperator<{ BranchSemantics::JS as i32 }, { BranchHint::None as u8 }> {
    #[inline]
    pub unsafe fn construct_js_none(this: *mut Self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            this as *mut Operator1<BranchParameters>,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::JS, BranchHint::None),
        );
        (*this).base.base.vptr = rt::table!(BRANCH_OPERATOR_JS_NONE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_js_none(this: *mut Self) {
        <Operator1<BranchParameters>>::destroy_branch_parameters(this as *mut Operator1<BranchParameters>);
    }
}

impl BranchOperator<{ BranchSemantics::JS as i32 }, { BranchHint::True as u8 }> {
    #[inline]
    pub unsafe fn construct_js_true(this: *mut Self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            this as *mut Operator1<BranchParameters>,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::JS, BranchHint::True),
        );
        (*this).base.base.vptr = rt::table!(BRANCH_OPERATOR_JS_TRUE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_js_true(this: *mut Self) {
        <Operator1<BranchParameters>>::destroy_branch_parameters(this as *mut Operator1<BranchParameters>);
    }
}

impl BranchOperator<{ BranchSemantics::Machine as i32 }, { BranchHint::False as u8 }> {
    #[inline]
    pub unsafe fn construct_machine_false(this: *mut Self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            this as *mut Operator1<BranchParameters>,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::Machine, BranchHint::False),
        );
        (*this).base.base.vptr = rt::table!(BRANCH_OPERATOR_MACHINE_FALSE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_machine_false(this: *mut Self) {
        <Operator1<BranchParameters>>::destroy_branch_parameters(this as *mut Operator1<BranchParameters>);
    }
}

impl BranchOperator<{ BranchSemantics::Machine as i32 }, { BranchHint::None as u8 }> {
    #[inline]
    pub unsafe fn construct_machine_none(this: *mut Self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            this as *mut Operator1<BranchParameters>,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::Machine, BranchHint::None),
        );
        (*this).base.base.vptr = rt::table!(BRANCH_OPERATOR_MACHINE_NONE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_machine_none(this: *mut Self) {
        <Operator1<BranchParameters>>::destroy_branch_parameters(this as *mut Operator1<BranchParameters>);
    }
}

impl BranchOperator<{ BranchSemantics::Machine as i32 }, { BranchHint::True as u8 }> {
    #[inline]
    pub unsafe fn construct_machine_true(this: *mut Self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            this as *mut Operator1<BranchParameters>,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::Machine, BranchHint::True),
        );
        (*this).base.base.vptr = rt::table!(BRANCH_OPERATOR_MACHINE_TRUE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_machine_true(this: *mut Self) {
        <Operator1<BranchParameters>>::destroy_branch_parameters(this as *mut Operator1<BranchParameters>);
    }
}

impl BranchOperator<{ BranchSemantics::Unspecified as i32 }, { BranchHint::False as u8 }> {
    #[inline]
    pub unsafe fn construct_unspecified_false(this: *mut Self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            this as *mut Operator1<BranchParameters>,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::Unspecified, BranchHint::False),
        );
        (*this).base.base.vptr = rt::table!(BRANCH_OPERATOR_UNSPECIFIED_FALSE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_unspecified_false(this: *mut Self) {
        <Operator1<BranchParameters>>::destroy_branch_parameters(this as *mut Operator1<BranchParameters>);
    }
}

impl BranchOperator<{ BranchSemantics::Unspecified as i32 }, { BranchHint::None as u8 }> {
    #[inline]
    pub unsafe fn construct_unspecified_none(this: *mut Self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            this as *mut Operator1<BranchParameters>,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::Unspecified, BranchHint::None),
        );
        (*this).base.base.vptr = rt::table!(BRANCH_OPERATOR_UNSPECIFIED_NONE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_unspecified_none(this: *mut Self) {
        <Operator1<BranchParameters>>::destroy_branch_parameters(this as *mut Operator1<BranchParameters>);
    }
}

impl BranchOperator<{ BranchSemantics::Unspecified as i32 }, { BranchHint::True as u8 }> {
    #[inline]
    pub unsafe fn construct_unspecified_true(this: *mut Self) {
        <Operator1<BranchParameters>>::construct_branch_parameters(
            this as *mut Operator1<BranchParameters>,
            IrOpcodeValue::Branch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(BranchSemantics::Unspecified, BranchHint::True),
        );
        (*this).base.base.vptr = rt::table!(BRANCH_OPERATOR_UNSPECIFIED_TRUE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_unspecified_true(this: *mut Self) {
        <Operator1<BranchParameters>>::destroy_branch_parameters(this as *mut Operator1<BranchParameters>);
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

impl EffectPhiOperator<1> {
    /// counts
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::EffectPhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"EffectPhi".as_ptr(),
            0,
            1,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr = rt::table!(EFFECT_PHI_OPERATOR_1_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EffectPhiOperator<2> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::EffectPhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"EffectPhi".as_ptr(),
            0,
            2,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr = rt::table!(EFFECT_PHI_OPERATOR_2_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EffectPhiOperator<3> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::EffectPhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"EffectPhi".as_ptr(),
            0,
            3,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr = rt::table!(EFFECT_PHI_OPERATOR_3_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EffectPhiOperator<4> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::EffectPhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"EffectPhi".as_ptr(),
            0,
            4,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr = rt::table!(EFFECT_PHI_OPERATOR_4_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EffectPhiOperator<5> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::EffectPhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"EffectPhi".as_ptr(),
            0,
            5,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr = rt::table!(EFFECT_PHI_OPERATOR_5_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl EffectPhiOperator<6> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::EffectPhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"EffectPhi".as_ptr(),
            0,
            6,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr = rt::table!(EFFECT_PHI_OPERATOR_6_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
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

impl BeginRegionOperator<{ RegionObservability::NotObservable as u8 }> {
    /// parameter
    #[inline]
    pub unsafe fn construct_not_observable(this: *mut Self) {
        <Operator1<RegionObservability>>::construct_region_observability(
            this as *mut Operator1<RegionObservability>,
            IrOpcodeValue::BeginRegion as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"BeginRegion".as_ptr(),
            0,
            1,
            0,
            0,
            1,
            /* counts */ 0,
            RegionObservability::NotObservable,
        );
        (*this).base.base.vptr = rt::table!(BEGIN_REGION_OPERATOR_NOT_OBSERVABLE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_not_observable(this: *mut Self) {
        <Operator1<RegionObservability>>::destroy_region_observability(this as *mut Operator1<RegionObservability>);
    }
}

impl BeginRegionOperator<{ RegionObservability::Observable as u8 }> {
    #[inline]
    pub unsafe fn construct_observable(this: *mut Self) {
        <Operator1<RegionObservability>>::construct_region_observability(
            this as *mut Operator1<RegionObservability>,
            IrOpcodeValue::BeginRegion as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"BeginRegion".as_ptr(),
            0,
            1,
            0,
            0,
            1,
            /* counts */ 0,
            RegionObservability::Observable,
        );
        (*this).base.base.vptr = rt::table!(BEGIN_REGION_OPERATOR_OBSERVABLE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_observable(this: *mut Self) {
        <Operator1<RegionObservability>>::destroy_region_observability(this as *mut Operator1<RegionObservability>);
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

impl LoopOperator<1> {
    /// counts
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<FeedbackSource>>::construct_feedback_source(
            this as *mut Operator1<FeedbackSource>,
            IrOpcodeValue::Loop as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Loop".as_ptr(),
            0,
            0,
            1,
            0,
            0,
            1,
            FeedbackSource::new(),
        );
        (*this).base.base.vptr = rt::table!(LOOP_OPERATOR_1_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<FeedbackSource>>::destroy_feedback_source(this as *mut Operator1<FeedbackSource>);
    }
}

impl LoopOperator<2> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<FeedbackSource>>::construct_feedback_source(
            this as *mut Operator1<FeedbackSource>,
            IrOpcodeValue::Loop as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Loop".as_ptr(),
            0,
            0,
            2,
            0,
            0,
            1,
            FeedbackSource::new(),
        );
        (*this).base.base.vptr = rt::table!(LOOP_OPERATOR_2_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<FeedbackSource>>::destroy_feedback_source(this as *mut Operator1<FeedbackSource>);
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

impl MergeOperator<1> {
    /// counts
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = rt::table!(MERGE_OPERATOR_1_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl MergeOperator<2> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            2,
            0,
            0,
            1,
        );
        (*this).base.vptr = rt::table!(MERGE_OPERATOR_2_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl MergeOperator<3> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            3,
            0,
            0,
            1,
        );
        (*this).base.vptr = rt::table!(MERGE_OPERATOR_3_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl MergeOperator<4> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            4,
            0,
            0,
            1,
        );
        (*this).base.vptr = rt::table!(MERGE_OPERATOR_4_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl MergeOperator<5> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            5,
            0,
            0,
            1,
        );
        (*this).base.vptr = rt::table!(MERGE_OPERATOR_5_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl MergeOperator<6> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            6,
            0,
            0,
            1,
        );
        (*this).base.vptr = rt::table!(MERGE_OPERATOR_6_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl MergeOperator<7> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            7,
            0,
            0,
            1,
        );
        (*this).base.vptr = rt::table!(MERGE_OPERATOR_7_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl MergeOperator<8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            8,
            0,
            0,
            1,
        );
        (*this).base.vptr = rt::table!(MERGE_OPERATOR_8_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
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

impl LoopExitValueOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
            IrOpcodeValue::LoopExitValue as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Pure),
            c"LoopExitValue".as_ptr(),
            1,
            0,
            1,
            1,
            0,
            0,
            MachineRepresentation::Tagged,
        );
        (*this).base.base.vptr = rt::table!(LOOP_EXIT_VALUE_OPERATOR_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<MachineRepresentation>>::destroy_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
        );
    }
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

impl DeoptimizeOperator<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess as u8 }> {
    #[inline]
    pub unsafe fn construct_insufficient_type_feedback_for_generic_keyed_access(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::Deoptimize as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"Deoptimize".as_ptr(),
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
        (*this).base.base.vptr =
            rt::table!(DEOPTIMIZE_OPERATOR_INSUFFICIENT_TYPE_FEEDBACK_FOR_GENERIC_KEYED_ACCESS_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_insufficient_type_feedback_for_generic_keyed_access(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeOperator<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess as u8 }> {
    #[inline]
    pub unsafe fn construct_insufficient_type_feedback_for_generic_named_access(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::Deoptimize as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"Deoptimize".as_ptr(),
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
        (*this).base.base.vptr =
            rt::table!(DEOPTIMIZE_OPERATOR_INSUFFICIENT_TYPE_FEEDBACK_FOR_GENERIC_NAMED_ACCESS_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_insufficient_type_feedback_for_generic_named_access(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeOperator<{ DeoptimizeReason::MinusZero as u8 }> {
    #[inline]
    pub unsafe fn construct_minus_zero(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::Deoptimize as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"Deoptimize".as_ptr(),
            1,
            1,
            1,
            0,
            0,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::MinusZero, FeedbackSource::new()),
        );
        (*this).base.base.vptr = rt::table!(DEOPTIMIZE_OPERATOR_MINUS_ZERO_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_minus_zero(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeOperator<{ DeoptimizeReason::WrongMap as u8 }> {
    #[inline]
    pub unsafe fn construct_wrong_map(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::Deoptimize as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"Deoptimize".as_ptr(),
            1,
            1,
            1,
            0,
            0,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::WrongMap, FeedbackSource::new()),
        );
        (*this).base.base.vptr = rt::table!(DEOPTIMIZE_OPERATOR_WRONG_MAP_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_wrong_map(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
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

impl DeoptimizeIfOperator<{ DeoptimizeReason::DivisionByZero as u8 }> {
    #[inline]
    pub unsafe fn construct_division_by_zero(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::DivisionByZero, FeedbackSource::new()),
        );
        (*this).base.base.vptr = rt::table!(DEOPTIMIZE_IF_OPERATOR_DIVISION_BY_ZERO_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_division_by_zero(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeIfOperator<{ DeoptimizeReason::Hole as u8 }> {
    #[inline]
    pub unsafe fn construct_hole(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::Hole, FeedbackSource::new()),
        );
        (*this).base.base.vptr = rt::table!(DEOPTIMIZE_IF_OPERATOR_HOLE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_hole(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeIfOperator<{ DeoptimizeReason::MinusZero as u8 }> {
    #[inline]
    pub unsafe fn construct_minus_zero(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::MinusZero, FeedbackSource::new()),
        );
        (*this).base.base.vptr = rt::table!(DEOPTIMIZE_IF_OPERATOR_MINUS_ZERO_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_minus_zero(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeIfOperator<{ DeoptimizeReason::Overflow as u8 }> {
    #[inline]
    pub unsafe fn construct_overflow(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::Overflow, FeedbackSource::new()),
        );
        (*this).base.base.vptr = rt::table!(DEOPTIMIZE_IF_OPERATOR_OVERFLOW_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_overflow(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeIfOperator<{ DeoptimizeReason::Smi as u8 }> {
    #[inline]
    pub unsafe fn construct_smi(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::Smi, FeedbackSource::new()),
        );
        (*this).base.base.vptr = rt::table!(DEOPTIMIZE_IF_OPERATOR_SMI_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_smi(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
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

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::LostPrecision as u8 }> {
    #[inline]
    pub unsafe fn construct_lost_precision(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::LostPrecision, FeedbackSource::new()),
        );
        (*this).base.base.vptr = rt::table!(DEOPTIMIZE_UNLESS_OPERATOR_LOST_PRECISION_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_lost_precision(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::LostPrecisionOrNaN as u8 }> {
    #[inline]
    pub unsafe fn construct_lost_precision_or_nan(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::LostPrecisionOrNaN, FeedbackSource::new()),
        );
        (*this).base.base.vptr = rt::table!(DEOPTIMIZE_UNLESS_OPERATOR_LOST_PRECISION_OR_NAN_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_lost_precision_or_nan(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::NotAHeapNumber as u8 }> {
    #[inline]
    pub unsafe fn construct_not_a_heap_number(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::NotAHeapNumber, FeedbackSource::new()),
        );
        (*this).base.base.vptr = rt::table!(DEOPTIMIZE_UNLESS_OPERATOR_NOT_A_HEAP_NUMBER_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_not_a_heap_number(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::NotANumberOrOddball as u8 }> {
    #[inline]
    pub unsafe fn construct_not_a_number_or_oddball(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::NotANumberOrOddball, FeedbackSource::new()),
        );
        (*this).base.base.vptr = rt::table!(DEOPTIMIZE_UNLESS_OPERATOR_NOT_A_NUMBER_OR_ODDBALL_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_not_a_number_or_oddball(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::NotASmi as u8 }> {
    #[inline]
    pub unsafe fn construct_not_a_smi(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::NotASmi, FeedbackSource::new()),
        );
        (*this).base.base.vptr = rt::table!(DEOPTIMIZE_UNLESS_OPERATOR_NOT_A_SMI_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_not_a_smi(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::OutOfBounds as u8 }> {
    #[inline]
    pub unsafe fn construct_out_of_bounds(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::OutOfBounds, FeedbackSource::new()),
        );
        (*this).base.base.vptr = rt::table!(DEOPTIMIZE_UNLESS_OPERATOR_OUT_OF_BOUNDS_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_out_of_bounds(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::WrongInstanceType as u8 }> {
    #[inline]
    pub unsafe fn construct_wrong_instance_type(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::WrongInstanceType, FeedbackSource::new()),
        );
        (*this).base.base.vptr = rt::table!(DEOPTIMIZE_UNLESS_OPERATOR_WRONG_INSTANCE_TYPE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_wrong_instance_type(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
    }
}

impl DeoptimizeUnlessOperator<{ DeoptimizeReason::WrongMap as u8 }> {
    #[inline]
    pub unsafe fn construct_wrong_map(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::construct_deoptimize_parameters(
            this as *mut Operator1<DeoptimizeParameters>,
            /* opcode */ IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(DeoptimizeReason::WrongMap, FeedbackSource::new()),
        );
        (*this).base.base.vptr = rt::table!(DEOPTIMIZE_UNLESS_OPERATOR_WRONG_MAP_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_wrong_map(this: *mut Self) {
        <Operator1<DeoptimizeParameters>>::destroy_deoptimize_parameters(this as *mut Operator1<DeoptimizeParameters>);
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

impl TrapIfOperator<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false> {
    /// parameter
    #[inline]
    pub unsafe fn construct_trap_div_unrepresentable(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapIf".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_DIV_UNREPRESENTABLE,
        );
        (*this).base.base.vptr = rt::table!(TRAP_IF_OPERATOR_TRAP_DIV_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_div_unrepresentable(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
    }
}

impl TrapIfOperator<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true> {
    #[inline]
    pub unsafe fn construct_trap_div_unrepresentable(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapIf".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_DIV_UNREPRESENTABLE,
        );
        (*this).base.base.vptr = rt::table!(TRAP_IF_OPERATOR_TRAP_DIV_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_div_unrepresentable(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
    }
}

impl TrapIfOperator<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false> {
    #[inline]
    pub unsafe fn construct_trap_float_unrepresentable(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapIf".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_FLOAT_UNREPRESENTABLE,
        );
        (*this).base.base.vptr = rt::table!(TRAP_IF_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_float_unrepresentable(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
    }
}

impl TrapIfOperator<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true> {
    #[inline]
    pub unsafe fn construct_trap_float_unrepresentable(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapIf".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_FLOAT_UNREPRESENTABLE,
        );
        (*this).base.base.vptr = rt::table!(TRAP_IF_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_float_unrepresentable(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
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

impl TrapUnlessOperator<{ trap_id::TRAP_DIV_BY_ZERO }, false> {
    /// parameter
    #[inline]
    pub unsafe fn construct_trap_div_by_zero(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_DIV_BY_ZERO,
        );
        (*this).base.base.vptr = rt::table!(TRAP_UNLESS_OPERATOR_TRAP_DIV_BY_ZERO_NO_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_div_by_zero(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_DIV_BY_ZERO }, true> {
    #[inline]
    pub unsafe fn construct_trap_div_by_zero(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_DIV_BY_ZERO,
        );
        (*this).base.base.vptr = rt::table!(TRAP_UNLESS_OPERATOR_TRAP_DIV_BY_ZERO_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_div_by_zero(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false> {
    #[inline]
    pub unsafe fn construct_trap_div_unrepresentable(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_DIV_UNREPRESENTABLE,
        );
        (*this).base.base.vptr = rt::table!(TRAP_UNLESS_OPERATOR_TRAP_DIV_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_div_unrepresentable(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true> {
    #[inline]
    pub unsafe fn construct_trap_div_unrepresentable(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_DIV_UNREPRESENTABLE,
        );
        (*this).base.base.vptr = rt::table!(TRAP_UNLESS_OPERATOR_TRAP_DIV_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_div_unrepresentable(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false> {
    #[inline]
    pub unsafe fn construct_trap_float_unrepresentable(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_FLOAT_UNREPRESENTABLE,
        );
        (*this).base.base.vptr = rt::table!(TRAP_UNLESS_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_float_unrepresentable(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true> {
    #[inline]
    pub unsafe fn construct_trap_float_unrepresentable(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_FLOAT_UNREPRESENTABLE,
        );
        (*this).base.base.vptr = rt::table!(TRAP_UNLESS_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_float_unrepresentable(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, false> {
    #[inline]
    pub unsafe fn construct_trap_func_sig_mismatch(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_FUNC_SIG_MISMATCH,
        );
        (*this).base.base.vptr = rt::table!(TRAP_UNLESS_OPERATOR_TRAP_FUNC_SIG_MISMATCH_NO_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_func_sig_mismatch(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, true> {
    #[inline]
    pub unsafe fn construct_trap_func_sig_mismatch(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_FUNC_SIG_MISMATCH,
        );
        (*this).base.base.vptr = rt::table!(TRAP_UNLESS_OPERATOR_TRAP_FUNC_SIG_MISMATCH_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_func_sig_mismatch(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, false> {
    #[inline]
    pub unsafe fn construct_trap_mem_out_of_bounds(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_MEM_OUT_OF_BOUNDS,
        );
        (*this).base.base.vptr = rt::table!(TRAP_UNLESS_OPERATOR_TRAP_MEM_OUT_OF_BOUNDS_NO_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_mem_out_of_bounds(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, true> {
    #[inline]
    pub unsafe fn construct_trap_mem_out_of_bounds(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_MEM_OUT_OF_BOUNDS,
        );
        (*this).base.base.vptr = rt::table!(TRAP_UNLESS_OPERATOR_TRAP_MEM_OUT_OF_BOUNDS_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_mem_out_of_bounds(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_NULL_FUNC }, false> {
    #[inline]
    pub unsafe fn construct_trap_null_func(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_NULL_FUNC,
        );
        (*this).base.base.vptr = rt::table!(TRAP_UNLESS_OPERATOR_TRAP_NULL_FUNC_NO_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_null_func(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_NULL_FUNC }, true> {
    #[inline]
    pub unsafe fn construct_trap_null_func(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_NULL_FUNC,
        );
        (*this).base.base.vptr = rt::table!(TRAP_UNLESS_OPERATOR_TRAP_NULL_FUNC_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_null_func(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_REM_BY_ZERO }, false> {
    #[inline]
    pub unsafe fn construct_trap_rem_by_zero(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_REM_BY_ZERO,
        );
        (*this).base.base.vptr = rt::table!(TRAP_UNLESS_OPERATOR_TRAP_REM_BY_ZERO_NO_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_rem_by_zero(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_REM_BY_ZERO }, true> {
    #[inline]
    pub unsafe fn construct_trap_rem_by_zero(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_REM_BY_ZERO,
        );
        (*this).base.base.vptr = rt::table!(TRAP_UNLESS_OPERATOR_TRAP_REM_BY_ZERO_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_rem_by_zero(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, false> {
    #[inline]
    pub unsafe fn construct_trap_table_out_of_bounds(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_TABLE_OUT_OF_BOUNDS,
        );
        (*this).base.base.vptr = rt::table!(TRAP_UNLESS_OPERATOR_TRAP_TABLE_OUT_OF_BOUNDS_NO_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_table_out_of_bounds(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, true> {
    #[inline]
    pub unsafe fn construct_trap_table_out_of_bounds(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_TABLE_OUT_OF_BOUNDS,
        );
        (*this).base.base.vptr = rt::table!(TRAP_UNLESS_OPERATOR_TRAP_TABLE_OUT_OF_BOUNDS_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_table_out_of_bounds(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_UNREACHABLE }, false> {
    #[inline]
    pub unsafe fn construct_trap_unreachable(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_UNREACHABLE,
        );
        (*this).base.base.vptr = rt::table!(TRAP_UNLESS_OPERATOR_TRAP_UNREACHABLE_NO_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_unreachable(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
    }
}

impl TrapUnlessOperator<{ trap_id::TRAP_UNREACHABLE }, true> {
    #[inline]
    pub unsafe fn construct_trap_unreachable(this: *mut Self) {
        <Operator1<i32>>::construct_trap_id(
            this as *mut Operator1<i32>,
            /* opcode */ IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            trap_id::TRAP_UNREACHABLE,
        );
        (*this).base.base.vptr = rt::table!(TRAP_UNLESS_OPERATOR_TRAP_UNREACHABLE_HAS_FRAME_STATE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_trap_unreachable(this: *mut Self) {
        <Operator1<i32>>::destroy_trap_id(this as *mut Operator1<i32>);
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

impl PhiOperator<{ MachineRepresentation::Bit as u8 }, 2> {
    /// parameter
    #[inline]
    pub unsafe fn construct_2_bit(this: *mut Self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".as_ptr(),
            2,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Bit,
        );
        (*this).base.base.vptr = rt::table!(PHI_OPERATOR_2_BIT_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_2_bit(this: *mut Self) {
        <Operator1<MachineRepresentation>>::destroy_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
        );
    }
}

impl PhiOperator<{ MachineRepresentation::Float64 as u8 }, 2> {
    #[inline]
    pub unsafe fn construct_2_float64(this: *mut Self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".as_ptr(),
            2,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Float64,
        );
        (*this).base.base.vptr = rt::table!(PHI_OPERATOR_2_FLOAT64_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_2_float64(this: *mut Self) {
        <Operator1<MachineRepresentation>>::destroy_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
        );
    }
}

impl PhiOperator<{ MachineRepresentation::Tagged as u8 }, 1> {
    #[inline]
    pub unsafe fn construct_1(this: *mut Self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".as_ptr(),
            1,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Tagged,
        );
        (*this).base.base.vptr = rt::table!(PHI_OPERATOR_1_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_1(this: *mut Self) {
        <Operator1<MachineRepresentation>>::destroy_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
        );
    }
}

impl PhiOperator<{ MachineRepresentation::Tagged as u8 }, 2> {
    #[inline]
    pub unsafe fn construct_2_tagged(this: *mut Self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".as_ptr(),
            2,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Tagged,
        );
        (*this).base.base.vptr = rt::table!(PHI_OPERATOR_2_TAGGED_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_2_tagged(this: *mut Self) {
        <Operator1<MachineRepresentation>>::destroy_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
        );
    }
}

impl PhiOperator<{ MachineRepresentation::Tagged as u8 }, 3> {
    #[inline]
    pub unsafe fn construct_3(this: *mut Self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".as_ptr(),
            3,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Tagged,
        );
        (*this).base.base.vptr = rt::table!(PHI_OPERATOR_3_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        <Operator1<MachineRepresentation>>::destroy_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
        );
    }
}

impl PhiOperator<{ MachineRepresentation::Tagged as u8 }, 4> {
    #[inline]
    pub unsafe fn construct_4(this: *mut Self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".as_ptr(),
            4,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Tagged,
        );
        (*this).base.base.vptr = rt::table!(PHI_OPERATOR_4_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        <Operator1<MachineRepresentation>>::destroy_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
        );
    }
}

impl PhiOperator<{ MachineRepresentation::Tagged as u8 }, 5> {
    #[inline]
    pub unsafe fn construct_5(this: *mut Self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".as_ptr(),
            5,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Tagged,
        );
        (*this).base.base.vptr = rt::table!(PHI_OPERATOR_5_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_5(this: *mut Self) {
        <Operator1<MachineRepresentation>>::destroy_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
        );
    }
}

impl PhiOperator<{ MachineRepresentation::Tagged as u8 }, 6> {
    #[inline]
    pub unsafe fn construct_6(this: *mut Self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".as_ptr(),
            6,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Tagged,
        );
        (*this).base.base.vptr = rt::table!(PHI_OPERATOR_6_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_6(this: *mut Self) {
        <Operator1<MachineRepresentation>>::destroy_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
        );
    }
}

impl PhiOperator<{ MachineRepresentation::Word32 as u8 }, 2> {
    #[inline]
    pub unsafe fn construct_2_word32(this: *mut Self) {
        <Operator1<MachineRepresentation>>::construct_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Phi".as_ptr(),
            2,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            MachineRepresentation::Word32,
        );
        (*this).base.base.vptr = rt::table!(PHI_OPERATOR_2_WORD32_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy_2_word32(this: *mut Self) {
        <Operator1<MachineRepresentation>>::destroy_machine_representation(
            this as *mut Operator1<MachineRepresentation>,
        );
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

impl InductionVariablePhiOperator<4> {
    /// counts
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::InductionVariablePhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"InductionVariablePhi".as_ptr(),
            4,
            0,
            1,
            1,
            0,
            0,
        );
        (*this).base.vptr = rt::table!(INDUCTION_VARIABLE_PHI_OPERATOR_4_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl InductionVariablePhiOperator<5> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::InductionVariablePhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"InductionVariablePhi".as_ptr(),
            5,
            0,
            1,
            1,
            0,
            0,
        );
        (*this).base.vptr = rt::table!(INDUCTION_VARIABLE_PHI_OPERATOR_5_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl InductionVariablePhiOperator<6> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::InductionVariablePhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"InductionVariablePhi".as_ptr(),
            6,
            0,
            1,
            1,
            0,
            0,
        );
        (*this).base.vptr = rt::table!(INDUCTION_VARIABLE_PHI_OPERATOR_6_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl InductionVariablePhiOperator<7> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::InductionVariablePhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"InductionVariablePhi".as_ptr(),
            7,
            0,
            1,
            1,
            0,
            0,
        );
        (*this).base.vptr = rt::table!(INDUCTION_VARIABLE_PHI_OPERATOR_7_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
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

impl ParameterOperator<0> {
    /// parameter and name
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            this as *mut Operator1<ParameterInfo>,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(0, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr = rt::table!(PARAMETER_OPERATOR_0_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<ParameterInfo>>::destroy_parameter_info(this as *mut Operator1<ParameterInfo>);
    }
}

impl ParameterOperator<1> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            this as *mut Operator1<ParameterInfo>,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(1, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr = rt::table!(PARAMETER_OPERATOR_1_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<ParameterInfo>>::destroy_parameter_info(this as *mut Operator1<ParameterInfo>);
    }
}

impl ParameterOperator<2> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            this as *mut Operator1<ParameterInfo>,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(2, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr = rt::table!(PARAMETER_OPERATOR_2_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<ParameterInfo>>::destroy_parameter_info(this as *mut Operator1<ParameterInfo>);
    }
}

impl ParameterOperator<3> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            this as *mut Operator1<ParameterInfo>,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(3, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr = rt::table!(PARAMETER_OPERATOR_3_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<ParameterInfo>>::destroy_parameter_info(this as *mut Operator1<ParameterInfo>);
    }
}

impl ParameterOperator<4> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            this as *mut Operator1<ParameterInfo>,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(4, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr = rt::table!(PARAMETER_OPERATOR_4_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<ParameterInfo>>::destroy_parameter_info(this as *mut Operator1<ParameterInfo>);
    }
}

impl ParameterOperator<5> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            this as *mut Operator1<ParameterInfo>,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(5, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr = rt::table!(PARAMETER_OPERATOR_5_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<ParameterInfo>>::destroy_parameter_info(this as *mut Operator1<ParameterInfo>);
    }
}

impl ParameterOperator<6> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<ParameterInfo>>::construct_parameter_info(
            this as *mut Operator1<ParameterInfo>,
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(6, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr = rt::table!(PARAMETER_OPERATOR_6_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<ParameterInfo>>::destroy_parameter_info(this as *mut Operator1<ParameterInfo>);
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

impl ProjectionOperator<0> {
    /// parameter
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<usize>>::construct_usize(
            this as *mut Operator1<usize>,
            /* opcode */ IrOpcodeValue::Projection as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"Projection".as_ptr(),
            1,
            0,
            1,
            1,
            0,
            /* counts, */ 0,
            0,
        );
        (*this).base.base.vptr = rt::table!(PROJECTION_OPERATOR_0_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<usize>>::destroy_usize(this as *mut Operator1<usize>); }
}

impl ProjectionOperator<1> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<usize>>::construct_usize(
            this as *mut Operator1<usize>,
            /* opcode */ IrOpcodeValue::Projection as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"Projection".as_ptr(),
            1,
            0,
            1,
            1,
            0,
            /* counts, */ 0,
            1,
        );
        (*this).base.base.vptr = rt::table!(PROJECTION_OPERATOR_1_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <Operator1<usize>>::destroy_usize(this as *mut Operator1<usize>); }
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

impl StateValuesOperator<0> {
    /// parameter
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = rt::table!(STATE_VALUES_OPERATOR_0_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperator<10> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            10,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = rt::table!(STATE_VALUES_OPERATOR_10_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperator<11> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            11,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = rt::table!(STATE_VALUES_OPERATOR_11_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperator<12> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            12,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = rt::table!(STATE_VALUES_OPERATOR_12_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperator<13> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            13,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = rt::table!(STATE_VALUES_OPERATOR_13_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperator<14> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            14,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = rt::table!(STATE_VALUES_OPERATOR_14_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperator<1> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = rt::table!(STATE_VALUES_OPERATOR_1_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperator<2> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            2,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = rt::table!(STATE_VALUES_OPERATOR_2_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperator<3> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            3,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = rt::table!(STATE_VALUES_OPERATOR_3_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperator<4> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            4,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = rt::table!(STATE_VALUES_OPERATOR_4_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperator<5> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            5,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = rt::table!(STATE_VALUES_OPERATOR_5_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperator<6> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            6,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = rt::table!(STATE_VALUES_OPERATOR_6_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperator<7> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            7,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = rt::table!(STATE_VALUES_OPERATOR_7_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
    }
}

impl StateValuesOperator<8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <Operator1<SparseInputMask>>::construct_sparse_input_mask(
            this as *mut Operator1<SparseInputMask>,
            /* opcode */ IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            /* name */ c"StateValues".as_ptr(),
            8,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::dense(),
        );
        (*this).base.base.vptr = rt::table!(STATE_VALUES_OPERATOR_8_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<SparseInputMask>>::destroy_sparse_input_mask(this as *mut Operator1<SparseInputMask>);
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
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl DeadOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl FinishRegionOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl IfExceptionOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl IfFalseOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl IfSuccessOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl IfTrueOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl LoopExitEffectOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl LoopExitOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl PlugOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl RetainOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl TerminateOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ThrowOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl UnreachableOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

pub static CHECKPOINT_OPERATOR_VTABLE: rt::Const<(rt::VTable<CheckpointOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CheckpointOperatorVtable {
            destroy: CheckpointOperator::destroy,
            delete: |p0| unsafe {
                CheckpointOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<CheckpointOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static DEAD_OPERATOR_VTABLE: rt::Const<(rt::VTable<DeadOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeadOperatorVtable {
        destroy: DeadOperator::destroy,
        delete: |p0| unsafe {
            DeadOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<DeadOperator>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static FINISH_REGION_OPERATOR_VTABLE: rt::Const<(rt::VTable<FinishRegionOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FinishRegionOperatorVtable {
            destroy: FinishRegionOperator::destroy,
            delete: |p0| unsafe {
                FinishRegionOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<FinishRegionOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static IF_EXCEPTION_OPERATOR_VTABLE: rt::Const<(rt::VTable<IfExceptionOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IfExceptionOperatorVtable {
            destroy: IfExceptionOperator::destroy,
            delete: |p0| unsafe {
                IfExceptionOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<IfExceptionOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static IF_FALSE_OPERATOR_VTABLE: rt::Const<(rt::VTable<IfFalseOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IfFalseOperatorVtable {
        destroy: IfFalseOperator::destroy,
        delete: |p0| unsafe {
            IfFalseOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<IfFalseOperator>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static IF_SUCCESS_OPERATOR_VTABLE: rt::Const<(rt::VTable<IfSuccessOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IfSuccessOperatorVtable {
            destroy: IfSuccessOperator::destroy,
            delete: |p0| unsafe {
                IfSuccessOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<IfSuccessOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static IF_TRUE_OPERATOR_VTABLE: rt::Const<(rt::VTable<IfTrueOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IfTrueOperatorVtable {
        destroy: IfTrueOperator::destroy,
        delete: |p0| unsafe {
            IfTrueOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<IfTrueOperator>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static LOOP_EXIT_EFFECT_OPERATOR_VTABLE: rt::Const<(rt::VTable<LoopExitEffectOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopExitEffectOperatorVtable {
            destroy: LoopExitEffectOperator::destroy,
            delete: |p0| unsafe {
                LoopExitEffectOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<LoopExitEffectOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static LOOP_EXIT_OPERATOR_VTABLE: rt::Const<(rt::VTable<LoopExitOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopExitOperatorVtable {
        destroy: LoopExitOperator::destroy,
        delete: |p0| unsafe {
            LoopExitOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<LoopExitOperator>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static PLUG_OPERATOR_VTABLE: rt::Const<(rt::VTable<PlugOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PlugOperatorVtable {
        destroy: PlugOperator::destroy,
        delete: |p0| unsafe {
            PlugOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<PlugOperator>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static RETAIN_OPERATOR_VTABLE: rt::Const<(rt::VTable<RetainOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RetainOperatorVtable {
        destroy: RetainOperator::destroy,
        delete: |p0| unsafe {
            RetainOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<RetainOperator>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TERMINATE_OPERATOR_VTABLE: rt::Const<(rt::VTable<TerminateOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TerminateOperatorVtable {
            destroy: TerminateOperator::destroy,
            delete: |p0| unsafe {
                TerminateOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TerminateOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static THROW_OPERATOR_VTABLE: rt::Const<(rt::VTable<ThrowOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThrowOperatorVtable {
        destroy: ThrowOperator::destroy,
        delete: |p0| unsafe {
            ThrowOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ThrowOperator>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static UNREACHABLE_OPERATOR_VTABLE: rt::Const<(rt::VTable<UnreachableOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnreachableOperatorVtable {
            destroy: UnreachableOperator::destroy,
            delete: |p0| unsafe {
                UnreachableOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<UnreachableOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static END_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<EndOperatorVtable<1>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EndOperatorVtable::<1> {
        destroy: EndOperator::<1>::destroy,
        delete: |p0| unsafe {
            EndOperator::<1>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EndOperator<1>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static END_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<EndOperatorVtable<2>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EndOperatorVtable::<2> {
        destroy: EndOperator::<2>::destroy,
        delete: |p0| unsafe {
            EndOperator::<2>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EndOperator<2>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static END_OPERATOR_3_VTABLE: rt::Const<(rt::VTable<EndOperatorVtable<3>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EndOperatorVtable::<3> {
        destroy: EndOperator::<3>::destroy,
        delete: |p0| unsafe {
            EndOperator::<3>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EndOperator<3>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static END_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<EndOperatorVtable<4>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EndOperatorVtable::<4> {
        destroy: EndOperator::<4>::destroy,
        delete: |p0| unsafe {
            EndOperator::<4>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EndOperator<4>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static END_OPERATOR_5_VTABLE: rt::Const<(rt::VTable<EndOperatorVtable<5>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EndOperatorVtable::<5> {
        destroy: EndOperator::<5>::destroy,
        delete: |p0| unsafe {
            EndOperator::<5>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EndOperator<5>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static END_OPERATOR_6_VTABLE: rt::Const<(rt::VTable<EndOperatorVtable<6>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EndOperatorVtable::<6> {
        destroy: EndOperator::<6>::destroy,
        delete: |p0| unsafe {
            EndOperator::<6>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EndOperator<6>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static END_OPERATOR_7_VTABLE: rt::Const<(rt::VTable<EndOperatorVtable<7>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EndOperatorVtable::<7> {
        destroy: EndOperator::<7>::destroy,
        delete: |p0| unsafe {
            EndOperator::<7>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EndOperator<7>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static END_OPERATOR_8_VTABLE: rt::Const<(rt::VTable<EndOperatorVtable<8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EndOperatorVtable::<8> {
        destroy: EndOperator::<8>::destroy,
        delete: |p0| unsafe {
            EndOperator::<8>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EndOperator<8>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static RETURN_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<ReturnOperatorVtable<1>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ReturnOperatorVtable::<1> {
        destroy: ReturnOperator::<1>::destroy,
        delete: |p0| unsafe {
            ReturnOperator::<1>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ReturnOperator<1>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static RETURN_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<ReturnOperatorVtable<2>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ReturnOperatorVtable::<2> {
        destroy: ReturnOperator::<2>::destroy,
        delete: |p0| unsafe {
            ReturnOperator::<2>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ReturnOperator<2>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static RETURN_OPERATOR_3_VTABLE: rt::Const<(rt::VTable<ReturnOperatorVtable<3>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ReturnOperatorVtable::<3> {
        destroy: ReturnOperator::<3>::destroy,
        delete: |p0| unsafe {
            ReturnOperator::<3>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ReturnOperator<3>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static RETURN_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<ReturnOperatorVtable<4>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ReturnOperatorVtable::<4> {
        destroy: ReturnOperator::<4>::destroy,
        delete: |p0| unsafe {
            ReturnOperator::<4>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ReturnOperator<4>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static BRANCH_OPERATOR_JS_FALSE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable<{ BranchSemantics::JS as i32 }, { BranchHint::False as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchOperatorVtable::<{ BranchSemantics::JS as i32 }, { BranchHint::False as u8 }> {
        destroy: BranchOperator::<{ BranchSemantics::JS as i32 }, { BranchHint::False as u8 }>::destroy_js_false,
        delete: |p0| unsafe {
            BranchOperator::<{ BranchSemantics::JS as i32 }, { BranchHint::False as u8 }>::destroy_js_false(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<BranchOperator<{ BranchSemantics::JS as i32 }, { BranchHint::False as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<BranchParameters>>::equals_branch_parameters(p0 as *const Operator1<BranchParameters>, p1)
        },
        hash_code: |p0| unsafe {
            <Operator1<BranchParameters>>::hash_code_branch_parameters(p0 as *const Operator1<BranchParameters>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_to_impl_ostream(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_parameter_ostream(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static BRANCH_OPERATOR_JS_NONE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable<{ BranchSemantics::JS as i32 }, { BranchHint::None as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchOperatorVtable::<{ BranchSemantics::JS as i32 }, { BranchHint::None as u8 }> {
        destroy: BranchOperator::<{ BranchSemantics::JS as i32 }, { BranchHint::None as u8 }>::destroy_js_none,
        delete: |p0| unsafe {
            BranchOperator::<{ BranchSemantics::JS as i32 }, { BranchHint::None as u8 }>::destroy_js_none(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<BranchOperator<{ BranchSemantics::JS as i32 }, { BranchHint::None as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<BranchParameters>>::equals_branch_parameters(p0 as *const Operator1<BranchParameters>, p1)
        },
        hash_code: |p0| unsafe {
            <Operator1<BranchParameters>>::hash_code_branch_parameters(p0 as *const Operator1<BranchParameters>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_to_impl_ostream(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_parameter_ostream(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static BRANCH_OPERATOR_JS_TRUE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable<{ BranchSemantics::JS as i32 }, { BranchHint::True as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchOperatorVtable::<{ BranchSemantics::JS as i32 }, { BranchHint::True as u8 }> {
        destroy: BranchOperator::<{ BranchSemantics::JS as i32 }, { BranchHint::True as u8 }>::destroy_js_true,
        delete: |p0| unsafe {
            BranchOperator::<{ BranchSemantics::JS as i32 }, { BranchHint::True as u8 }>::destroy_js_true(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<BranchOperator<{ BranchSemantics::JS as i32 }, { BranchHint::True as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<BranchParameters>>::equals_branch_parameters(p0 as *const Operator1<BranchParameters>, p1)
        },
        hash_code: |p0| unsafe {
            <Operator1<BranchParameters>>::hash_code_branch_parameters(p0 as *const Operator1<BranchParameters>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_to_impl_ostream(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_parameter_ostream(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static BRANCH_OPERATOR_MACHINE_FALSE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable<{ BranchSemantics::Machine as i32 }, { BranchHint::False as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchOperatorVtable::<{ BranchSemantics::Machine as i32 }, { BranchHint::False as u8 }> {
        destroy:
            BranchOperator::<{ BranchSemantics::Machine as i32 }, { BranchHint::False as u8 }>::destroy_machine_false,
        delete: |p0| unsafe {
            BranchOperator::<{ BranchSemantics::Machine as i32 }, { BranchHint::False as u8 }>::destroy_machine_false(
                p0,
            );
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<BranchOperator<{ BranchSemantics::Machine as i32 }, { BranchHint::False as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<BranchParameters>>::equals_branch_parameters(p0 as *const Operator1<BranchParameters>, p1)
        },
        hash_code: |p0| unsafe {
            <Operator1<BranchParameters>>::hash_code_branch_parameters(p0 as *const Operator1<BranchParameters>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_to_impl_ostream(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_parameter_ostream(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static BRANCH_OPERATOR_MACHINE_NONE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable<{ BranchSemantics::Machine as i32 }, { BranchHint::None as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchOperatorVtable::<{ BranchSemantics::Machine as i32 }, { BranchHint::None as u8 }> {
        destroy:
            BranchOperator::<{ BranchSemantics::Machine as i32 }, { BranchHint::None as u8 }>::destroy_machine_none,
        delete: |p0| unsafe {
            BranchOperator::<{ BranchSemantics::Machine as i32 }, { BranchHint::None as u8 }>::destroy_machine_none(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<BranchOperator<{ BranchSemantics::Machine as i32 }, { BranchHint::None as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<BranchParameters>>::equals_branch_parameters(p0 as *const Operator1<BranchParameters>, p1)
        },
        hash_code: |p0| unsafe {
            <Operator1<BranchParameters>>::hash_code_branch_parameters(p0 as *const Operator1<BranchParameters>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_to_impl_ostream(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_parameter_ostream(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static BRANCH_OPERATOR_MACHINE_TRUE_VTABLE: rt::Const<(
    rt::VTable<BranchOperatorVtable<{ BranchSemantics::Machine as i32 }, { BranchHint::True as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BranchOperatorVtable::<{ BranchSemantics::Machine as i32 }, { BranchHint::True as u8 }> {
        destroy:
            BranchOperator::<{ BranchSemantics::Machine as i32 }, { BranchHint::True as u8 }>::destroy_machine_true,
        delete: |p0| unsafe {
            BranchOperator::<{ BranchSemantics::Machine as i32 }, { BranchHint::True as u8 }>::destroy_machine_true(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<BranchOperator<{ BranchSemantics::Machine as i32 }, { BranchHint::True as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<BranchParameters>>::equals_branch_parameters(p0 as *const Operator1<BranchParameters>, p1)
        },
        hash_code: |p0| unsafe {
            <Operator1<BranchParameters>>::hash_code_branch_parameters(p0 as *const Operator1<BranchParameters>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_to_impl_ostream(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<BranchParameters>>::print_parameter_ostream(
                p0 as *const Operator1<BranchParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static BRANCH_OPERATOR_UNSPECIFIED_FALSE_VTABLE: rt::Const<(rt::VTable<BranchOperatorVtable<{ BranchSemantics::Unspecified as i32 }, { BranchHint::False as u8 }>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: BranchOperatorVtable::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::False as u8 }> { destroy: BranchOperator::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::False as u8 }>::destroy_unspecified_false, delete: |p0| unsafe {
        BranchOperator::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::False as u8 }>::destroy_unspecified_false(p0);
        ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<BranchOperator<{ BranchSemantics::Unspecified as i32 }, { BranchHint::False as u8 }>>());
    }, equals: |p0, p1| unsafe { <Operator1<BranchParameters>>::equals_branch_parameters(p0 as *const Operator1<BranchParameters>, p1) }, hash_code: |p0| unsafe { <Operator1<BranchParameters>>::hash_code_branch_parameters(p0 as *const Operator1<BranchParameters>) }, print_to_impl: |p0, p1, p2| unsafe { <Operator1<BranchParameters>>::print_to_impl_ostream(p0 as *const Operator1<BranchParameters>, p1, PrintVerbosity::from_raw(p2)) }, print_parameter: |p0, p1, p2| unsafe { <Operator1<BranchParameters>>::print_parameter_ostream(p0 as *const Operator1<BranchParameters>, p1, PrintVerbosity::from_raw(p2)) } } },
));

pub static BRANCH_OPERATOR_UNSPECIFIED_NONE_VTABLE: rt::Const<(rt::VTable<BranchOperatorVtable<{ BranchSemantics::Unspecified as i32 }, { BranchHint::None as u8 }>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: BranchOperatorVtable::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::None as u8 }> { destroy: BranchOperator::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::None as u8 }>::destroy_unspecified_none, delete: |p0| unsafe {
        BranchOperator::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::None as u8 }>::destroy_unspecified_none(p0);
        ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<BranchOperator<{ BranchSemantics::Unspecified as i32 }, { BranchHint::None as u8 }>>());
    }, equals: |p0, p1| unsafe { <Operator1<BranchParameters>>::equals_branch_parameters(p0 as *const Operator1<BranchParameters>, p1) }, hash_code: |p0| unsafe { <Operator1<BranchParameters>>::hash_code_branch_parameters(p0 as *const Operator1<BranchParameters>) }, print_to_impl: |p0, p1, p2| unsafe { <Operator1<BranchParameters>>::print_to_impl_ostream(p0 as *const Operator1<BranchParameters>, p1, PrintVerbosity::from_raw(p2)) }, print_parameter: |p0, p1, p2| unsafe { <Operator1<BranchParameters>>::print_parameter_ostream(p0 as *const Operator1<BranchParameters>, p1, PrintVerbosity::from_raw(p2)) } } },
));

pub static BRANCH_OPERATOR_UNSPECIFIED_TRUE_VTABLE: rt::Const<(rt::VTable<BranchOperatorVtable<{ BranchSemantics::Unspecified as i32 }, { BranchHint::True as u8 }>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: BranchOperatorVtable::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::True as u8 }> { destroy: BranchOperator::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::True as u8 }>::destroy_unspecified_true, delete: |p0| unsafe {
        BranchOperator::<{ BranchSemantics::Unspecified as i32 }, { BranchHint::True as u8 }>::destroy_unspecified_true(p0);
        ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<BranchOperator<{ BranchSemantics::Unspecified as i32 }, { BranchHint::True as u8 }>>());
    }, equals: |p0, p1| unsafe { <Operator1<BranchParameters>>::equals_branch_parameters(p0 as *const Operator1<BranchParameters>, p1) }, hash_code: |p0| unsafe { <Operator1<BranchParameters>>::hash_code_branch_parameters(p0 as *const Operator1<BranchParameters>) }, print_to_impl: |p0, p1, p2| unsafe { <Operator1<BranchParameters>>::print_to_impl_ostream(p0 as *const Operator1<BranchParameters>, p1, PrintVerbosity::from_raw(p2)) }, print_parameter: |p0, p1, p2| unsafe { <Operator1<BranchParameters>>::print_parameter_ostream(p0 as *const Operator1<BranchParameters>, p1, PrintVerbosity::from_raw(p2)) } } },
));

pub static EFFECT_PHI_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<EffectPhiOperatorVtable<1>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EffectPhiOperatorVtable::<1> {
            destroy: EffectPhiOperator::<1>::destroy,
            delete: |p0| unsafe {
                EffectPhiOperator::<1>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EffectPhiOperator<1>>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static EFFECT_PHI_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<EffectPhiOperatorVtable<2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EffectPhiOperatorVtable::<2> {
            destroy: EffectPhiOperator::<2>::destroy,
            delete: |p0| unsafe {
                EffectPhiOperator::<2>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EffectPhiOperator<2>>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static EFFECT_PHI_OPERATOR_3_VTABLE: rt::Const<(rt::VTable<EffectPhiOperatorVtable<3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EffectPhiOperatorVtable::<3> {
            destroy: EffectPhiOperator::<3>::destroy,
            delete: |p0| unsafe {
                EffectPhiOperator::<3>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EffectPhiOperator<3>>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static EFFECT_PHI_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<EffectPhiOperatorVtable<4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EffectPhiOperatorVtable::<4> {
            destroy: EffectPhiOperator::<4>::destroy,
            delete: |p0| unsafe {
                EffectPhiOperator::<4>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EffectPhiOperator<4>>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static EFFECT_PHI_OPERATOR_5_VTABLE: rt::Const<(rt::VTable<EffectPhiOperatorVtable<5>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EffectPhiOperatorVtable::<5> {
            destroy: EffectPhiOperator::<5>::destroy,
            delete: |p0| unsafe {
                EffectPhiOperator::<5>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EffectPhiOperator<5>>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static EFFECT_PHI_OPERATOR_6_VTABLE: rt::Const<(rt::VTable<EffectPhiOperatorVtable<6>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EffectPhiOperatorVtable::<6> {
            destroy: EffectPhiOperator::<6>::destroy,
            delete: |p0| unsafe {
                EffectPhiOperator::<6>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<EffectPhiOperator<6>>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static BEGIN_REGION_OPERATOR_NOT_OBSERVABLE_VTABLE: rt::Const<(
    rt::VTable<BeginRegionOperatorVtable<{ RegionObservability::NotObservable as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BeginRegionOperatorVtable::<{ RegionObservability::NotObservable as u8 }> {
        destroy: BeginRegionOperator::<{ RegionObservability::NotObservable as u8 }>::destroy_not_observable,
        delete: |p0| unsafe {
            BeginRegionOperator::<{ RegionObservability::NotObservable as u8 }>::destroy_not_observable(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<BeginRegionOperator<{ RegionObservability::NotObservable as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<RegionObservability>>::equals_region_observability(
                p0 as *const Operator1<RegionObservability>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<RegionObservability>>::hash_code_region_observability(
                p0 as *const Operator1<RegionObservability>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<RegionObservability>>::print_to_impl(
                p0 as *const Operator1<RegionObservability>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<RegionObservability>>::print_parameter(
                p0 as *const Operator1<RegionObservability>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static BEGIN_REGION_OPERATOR_OBSERVABLE_VTABLE: rt::Const<(
    rt::VTable<BeginRegionOperatorVtable<{ RegionObservability::Observable as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BeginRegionOperatorVtable::<{ RegionObservability::Observable as u8 }> {
        destroy: BeginRegionOperator::<{ RegionObservability::Observable as u8 }>::destroy_observable,
        delete: |p0| unsafe {
            BeginRegionOperator::<{ RegionObservability::Observable as u8 }>::destroy_observable(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<BeginRegionOperator<{ RegionObservability::Observable as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<RegionObservability>>::equals_region_observability(
                p0 as *const Operator1<RegionObservability>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<RegionObservability>>::hash_code_region_observability(
                p0 as *const Operator1<RegionObservability>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<RegionObservability>>::print_to_impl(
                p0 as *const Operator1<RegionObservability>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<RegionObservability>>::print_parameter(
                p0 as *const Operator1<RegionObservability>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static LOOP_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<LoopOperatorVtable<1>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopOperatorVtable::<1> {
        destroy: LoopOperator::<1>::destroy,
        delete: |p0| unsafe {
            LoopOperator::<1>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<LoopOperator<1>>());
        },
        equals: |p0, p1| unsafe {
            <Operator1<FeedbackSource>>::equals_feedback_source(p0 as *const Operator1<FeedbackSource>, p1)
        },
        hash_code: |p0| unsafe {
            <Operator1<FeedbackSource>>::hash_code_feedback_source(p0 as *const Operator1<FeedbackSource>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<FeedbackSource>>::print_to_impl_ostream(
                p0 as *const Operator1<FeedbackSource>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<FeedbackSource>>::print_parameter_ostream(
                p0 as *const Operator1<FeedbackSource>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static LOOP_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<LoopOperatorVtable<2>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopOperatorVtable::<2> {
        destroy: LoopOperator::<2>::destroy,
        delete: |p0| unsafe {
            LoopOperator::<2>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<LoopOperator<2>>());
        },
        equals: |p0, p1| unsafe {
            <Operator1<FeedbackSource>>::equals_feedback_source(p0 as *const Operator1<FeedbackSource>, p1)
        },
        hash_code: |p0| unsafe {
            <Operator1<FeedbackSource>>::hash_code_feedback_source(p0 as *const Operator1<FeedbackSource>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<FeedbackSource>>::print_to_impl_ostream(
                p0 as *const Operator1<FeedbackSource>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<FeedbackSource>>::print_parameter_ostream(
                p0 as *const Operator1<FeedbackSource>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static MERGE_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<MergeOperatorVtable<1>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeOperatorVtable::<1> {
        destroy: MergeOperator::<1>::destroy,
        delete: |p0| unsafe {
            MergeOperator::<1>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<MergeOperator<1>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static MERGE_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<MergeOperatorVtable<2>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeOperatorVtable::<2> {
        destroy: MergeOperator::<2>::destroy,
        delete: |p0| unsafe {
            MergeOperator::<2>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<MergeOperator<2>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static MERGE_OPERATOR_3_VTABLE: rt::Const<(rt::VTable<MergeOperatorVtable<3>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeOperatorVtable::<3> {
        destroy: MergeOperator::<3>::destroy,
        delete: |p0| unsafe {
            MergeOperator::<3>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<MergeOperator<3>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static MERGE_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<MergeOperatorVtable<4>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeOperatorVtable::<4> {
        destroy: MergeOperator::<4>::destroy,
        delete: |p0| unsafe {
            MergeOperator::<4>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<MergeOperator<4>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static MERGE_OPERATOR_5_VTABLE: rt::Const<(rt::VTable<MergeOperatorVtable<5>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeOperatorVtable::<5> {
        destroy: MergeOperator::<5>::destroy,
        delete: |p0| unsafe {
            MergeOperator::<5>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<MergeOperator<5>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static MERGE_OPERATOR_6_VTABLE: rt::Const<(rt::VTable<MergeOperatorVtable<6>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeOperatorVtable::<6> {
        destroy: MergeOperator::<6>::destroy,
        delete: |p0| unsafe {
            MergeOperator::<6>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<MergeOperator<6>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static MERGE_OPERATOR_7_VTABLE: rt::Const<(rt::VTable<MergeOperatorVtable<7>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeOperatorVtable::<7> {
        destroy: MergeOperator::<7>::destroy,
        delete: |p0| unsafe {
            MergeOperator::<7>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<MergeOperator<7>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static MERGE_OPERATOR_8_VTABLE: rt::Const<(rt::VTable<MergeOperatorVtable<8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeOperatorVtable::<8> {
        destroy: MergeOperator::<8>::destroy,
        delete: |p0| unsafe {
            MergeOperator::<8>::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<MergeOperator<8>>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static LOOP_EXIT_VALUE_OPERATOR_VTABLE: rt::Const<(rt::VTable<LoopExitValueOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopExitValueOperatorVtable {
            destroy: LoopExitValueOperator::destroy,
            delete: |p0| unsafe {
                LoopExitValueOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<LoopExitValueOperator>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<MachineRepresentation>>::equals_machine_representation(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                )
            },
            hash_code: |p0| unsafe {
                <Operator1<MachineRepresentation>>::hash_code_machine_representation(
                    p0 as *const Operator1<MachineRepresentation>,
                )
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<MachineRepresentation>>::print_to_impl(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<MachineRepresentation>>::print_parameter(
                    p0 as *const Operator1<MachineRepresentation>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static DEOPTIMIZE_OPERATOR_INSUFFICIENT_TYPE_FEEDBACK_FOR_GENERIC_KEYED_ACCESS_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeOperatorVtable<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess as u8 }>>,
)> = rt::Const::new(
    (
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots:
                DeoptimizeOperatorVtable::<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess as u8 }> {
                    destroy: DeoptimizeOperator::<
                        { DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess as u8 },
                    >::destroy_insufficient_type_feedback_for_generic_keyed_access,
                    delete: |p0| unsafe {
                        DeoptimizeOperator::<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess as u8 }>::destroy_insufficient_type_feedback_for_generic_keyed_access(p0);
                        ZoneObject::operator_delete(
                            p0 as *mut rt::c_void,
                            size_of::<
                                DeoptimizeOperator<
                                    { DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess as u8 },
                                >,
                            >(),
                        );
                    },
                    equals: |p0, p1| unsafe {
                        <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                            p0 as *const Operator1<DeoptimizeParameters>,
                            p1,
                        )
                    },
                    hash_code: |p0| unsafe {
                        <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                            p0 as *const Operator1<DeoptimizeParameters>,
                        )
                    },
                    print_to_impl: |p0, p1, p2| unsafe {
                        <Operator1<DeoptimizeParameters>>::print_to_impl(
                            p0 as *const Operator1<DeoptimizeParameters>,
                            p1,
                            PrintVerbosity::from_raw(p2),
                        )
                    },
                    print_parameter: |p0, p1, p2| unsafe {
                        <Operator1<DeoptimizeParameters>>::print_parameter(
                            p0 as *const Operator1<DeoptimizeParameters>,
                            p1,
                            PrintVerbosity::from_raw(p2),
                        )
                    },
                },
        },
    ),
);

pub static DEOPTIMIZE_OPERATOR_INSUFFICIENT_TYPE_FEEDBACK_FOR_GENERIC_NAMED_ACCESS_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeOperatorVtable<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess as u8 }>>,
)> = rt::Const::new(
    (
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots:
                DeoptimizeOperatorVtable::<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess as u8 }> {
                    destroy: DeoptimizeOperator::<
                        { DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess as u8 },
                    >::destroy_insufficient_type_feedback_for_generic_named_access,
                    delete: |p0| unsafe {
                        DeoptimizeOperator::<{ DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess as u8 }>::destroy_insufficient_type_feedback_for_generic_named_access(p0);
                        ZoneObject::operator_delete(
                            p0 as *mut rt::c_void,
                            size_of::<
                                DeoptimizeOperator<
                                    { DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess as u8 },
                                >,
                            >(),
                        );
                    },
                    equals: |p0, p1| unsafe {
                        <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                            p0 as *const Operator1<DeoptimizeParameters>,
                            p1,
                        )
                    },
                    hash_code: |p0| unsafe {
                        <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                            p0 as *const Operator1<DeoptimizeParameters>,
                        )
                    },
                    print_to_impl: |p0, p1, p2| unsafe {
                        <Operator1<DeoptimizeParameters>>::print_to_impl(
                            p0 as *const Operator1<DeoptimizeParameters>,
                            p1,
                            PrintVerbosity::from_raw(p2),
                        )
                    },
                    print_parameter: |p0, p1, p2| unsafe {
                        <Operator1<DeoptimizeParameters>>::print_parameter(
                            p0 as *const Operator1<DeoptimizeParameters>,
                            p1,
                            PrintVerbosity::from_raw(p2),
                        )
                    },
                },
        },
    ),
);

pub static DEOPTIMIZE_OPERATOR_MINUS_ZERO_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeOperatorVtable<{ DeoptimizeReason::MinusZero as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeOperatorVtable::<{ DeoptimizeReason::MinusZero as u8 }> {
        destroy: DeoptimizeOperator::<{ DeoptimizeReason::MinusZero as u8 }>::destroy_minus_zero,
        delete: |p0| unsafe {
            DeoptimizeOperator::<{ DeoptimizeReason::MinusZero as u8 }>::destroy_minus_zero(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeOperator<{ DeoptimizeReason::MinusZero as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_OPERATOR_WRONG_MAP_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeOperatorVtable<{ DeoptimizeReason::WrongMap as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeOperatorVtable::<{ DeoptimizeReason::WrongMap as u8 }> {
        destroy: DeoptimizeOperator::<{ DeoptimizeReason::WrongMap as u8 }>::destroy_wrong_map,
        delete: |p0| unsafe {
            DeoptimizeOperator::<{ DeoptimizeReason::WrongMap as u8 }>::destroy_wrong_map(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeOperator<{ DeoptimizeReason::WrongMap as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_IF_OPERATOR_DIVISION_BY_ZERO_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeIfOperatorVtable<{ DeoptimizeReason::DivisionByZero as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeIfOperatorVtable::<{ DeoptimizeReason::DivisionByZero as u8 }> {
        destroy: DeoptimizeIfOperator::<{ DeoptimizeReason::DivisionByZero as u8 }>::destroy_division_by_zero,
        delete: |p0| unsafe {
            DeoptimizeIfOperator::<{ DeoptimizeReason::DivisionByZero as u8 }>::destroy_division_by_zero(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeIfOperator<{ DeoptimizeReason::DivisionByZero as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_IF_OPERATOR_HOLE_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeIfOperatorVtable<{ DeoptimizeReason::Hole as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeIfOperatorVtable::<{ DeoptimizeReason::Hole as u8 }> {
        destroy: DeoptimizeIfOperator::<{ DeoptimizeReason::Hole as u8 }>::destroy_hole,
        delete: |p0| unsafe {
            DeoptimizeIfOperator::<{ DeoptimizeReason::Hole as u8 }>::destroy_hole(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeIfOperator<{ DeoptimizeReason::Hole as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_IF_OPERATOR_MINUS_ZERO_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeIfOperatorVtable<{ DeoptimizeReason::MinusZero as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeIfOperatorVtable::<{ DeoptimizeReason::MinusZero as u8 }> {
        destroy: DeoptimizeIfOperator::<{ DeoptimizeReason::MinusZero as u8 }>::destroy_minus_zero,
        delete: |p0| unsafe {
            DeoptimizeIfOperator::<{ DeoptimizeReason::MinusZero as u8 }>::destroy_minus_zero(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeIfOperator<{ DeoptimizeReason::MinusZero as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_IF_OPERATOR_OVERFLOW_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeIfOperatorVtable<{ DeoptimizeReason::Overflow as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeIfOperatorVtable::<{ DeoptimizeReason::Overflow as u8 }> {
        destroy: DeoptimizeIfOperator::<{ DeoptimizeReason::Overflow as u8 }>::destroy_overflow,
        delete: |p0| unsafe {
            DeoptimizeIfOperator::<{ DeoptimizeReason::Overflow as u8 }>::destroy_overflow(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeIfOperator<{ DeoptimizeReason::Overflow as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_IF_OPERATOR_SMI_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeIfOperatorVtable<{ DeoptimizeReason::Smi as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeIfOperatorVtable::<{ DeoptimizeReason::Smi as u8 }> {
        destroy: DeoptimizeIfOperator::<{ DeoptimizeReason::Smi as u8 }>::destroy_smi,
        delete: |p0| unsafe {
            DeoptimizeIfOperator::<{ DeoptimizeReason::Smi as u8 }>::destroy_smi(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeIfOperator<{ DeoptimizeReason::Smi as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_LOST_PRECISION_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperatorVtable<{ DeoptimizeReason::LostPrecision as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeUnlessOperatorVtable::<{ DeoptimizeReason::LostPrecision as u8 }> {
        destroy: DeoptimizeUnlessOperator::<{ DeoptimizeReason::LostPrecision as u8 }>::destroy_lost_precision,
        delete: |p0| unsafe {
            DeoptimizeUnlessOperator::<{ DeoptimizeReason::LostPrecision as u8 }>::destroy_lost_precision(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::LostPrecision as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_LOST_PRECISION_OR_NAN_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperatorVtable<{ DeoptimizeReason::LostPrecisionOrNaN as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeUnlessOperatorVtable::<{ DeoptimizeReason::LostPrecisionOrNaN as u8 }> {
        destroy:
            DeoptimizeUnlessOperator::<{ DeoptimizeReason::LostPrecisionOrNaN as u8 }>::destroy_lost_precision_or_nan,
        delete: |p0| unsafe {
            DeoptimizeUnlessOperator::<{ DeoptimizeReason::LostPrecisionOrNaN as u8 }>::destroy_lost_precision_or_nan(
                p0,
            );
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::LostPrecisionOrNaN as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_NOT_A_HEAP_NUMBER_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperatorVtable<{ DeoptimizeReason::NotAHeapNumber as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeUnlessOperatorVtable::<{ DeoptimizeReason::NotAHeapNumber as u8 }> {
        destroy: DeoptimizeUnlessOperator::<{ DeoptimizeReason::NotAHeapNumber as u8 }>::destroy_not_a_heap_number,
        delete: |p0| unsafe {
            DeoptimizeUnlessOperator::<{ DeoptimizeReason::NotAHeapNumber as u8 }>::destroy_not_a_heap_number(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::NotAHeapNumber as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_NOT_A_NUMBER_OR_ODDBALL_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperatorVtable<{ DeoptimizeReason::NotANumberOrOddball as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeUnlessOperatorVtable::<{ DeoptimizeReason::NotANumberOrOddball as u8 }> {
        destroy:
            DeoptimizeUnlessOperator::<{ DeoptimizeReason::NotANumberOrOddball as u8 }>::destroy_not_a_number_or_oddball,
        delete: |p0| unsafe {
            DeoptimizeUnlessOperator::<{ DeoptimizeReason::NotANumberOrOddball as u8 }>::destroy_not_a_number_or_oddball(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::NotANumberOrOddball as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_NOT_A_SMI_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperatorVtable<{ DeoptimizeReason::NotASmi as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeUnlessOperatorVtable::<{ DeoptimizeReason::NotASmi as u8 }> {
        destroy: DeoptimizeUnlessOperator::<{ DeoptimizeReason::NotASmi as u8 }>::destroy_not_a_smi,
        delete: |p0| unsafe {
            DeoptimizeUnlessOperator::<{ DeoptimizeReason::NotASmi as u8 }>::destroy_not_a_smi(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::NotASmi as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_OUT_OF_BOUNDS_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperatorVtable<{ DeoptimizeReason::OutOfBounds as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeUnlessOperatorVtable::<{ DeoptimizeReason::OutOfBounds as u8 }> {
        destroy: DeoptimizeUnlessOperator::<{ DeoptimizeReason::OutOfBounds as u8 }>::destroy_out_of_bounds,
        delete: |p0| unsafe {
            DeoptimizeUnlessOperator::<{ DeoptimizeReason::OutOfBounds as u8 }>::destroy_out_of_bounds(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::OutOfBounds as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_WRONG_INSTANCE_TYPE_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperatorVtable<{ DeoptimizeReason::WrongInstanceType as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeUnlessOperatorVtable::<{ DeoptimizeReason::WrongInstanceType as u8 }> {
        destroy: DeoptimizeUnlessOperator::<{ DeoptimizeReason::WrongInstanceType as u8 }>::destroy_wrong_instance_type,
        delete: |p0| unsafe {
            DeoptimizeUnlessOperator::<{ DeoptimizeReason::WrongInstanceType as u8 }>::destroy_wrong_instance_type(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::WrongInstanceType as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static DEOPTIMIZE_UNLESS_OPERATOR_WRONG_MAP_VTABLE: rt::Const<(
    rt::VTable<DeoptimizeUnlessOperatorVtable<{ DeoptimizeReason::WrongMap as u8 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizeUnlessOperatorVtable::<{ DeoptimizeReason::WrongMap as u8 }> {
        destroy: DeoptimizeUnlessOperator::<{ DeoptimizeReason::WrongMap as u8 }>::destroy_wrong_map,
        delete: |p0| unsafe {
            DeoptimizeUnlessOperator::<{ DeoptimizeReason::WrongMap as u8 }>::destroy_wrong_map(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<DeoptimizeUnlessOperator<{ DeoptimizeReason::WrongMap as u8 }>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<DeoptimizeParameters>>::equals_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<DeoptimizeParameters>>::hash_code_deoptimize_parameters(
                p0 as *const Operator1<DeoptimizeParameters>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_to_impl(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<DeoptimizeParameters>>::print_parameter(
                p0 as *const Operator1<DeoptimizeParameters>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static TRAP_IF_OPERATOR_TRAP_DIV_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapIfOperatorVtable<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapIfOperatorVtable::<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false> {
        destroy: TrapIfOperator::<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false>::destroy_trap_div_unrepresentable,
        delete: |p0| unsafe {
            TrapIfOperator::<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false>::destroy_trap_div_unrepresentable(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapIfOperator<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_IF_OPERATOR_TRAP_DIV_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapIfOperatorVtable<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapIfOperatorVtable::<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true> {
        destroy: TrapIfOperator::<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true>::destroy_trap_div_unrepresentable,
        delete: |p0| unsafe {
            TrapIfOperator::<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true>::destroy_trap_div_unrepresentable(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapIfOperator<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_IF_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapIfOperatorVtable<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapIfOperatorVtable::<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false> {
        destroy: TrapIfOperator::<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false>::destroy_trap_float_unrepresentable,
        delete: |p0| unsafe {
            TrapIfOperator::<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false>::destroy_trap_float_unrepresentable(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapIfOperator<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_IF_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapIfOperatorVtable<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapIfOperatorVtable::<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true> {
        destroy: TrapIfOperator::<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true>::destroy_trap_float_unrepresentable,
        delete: |p0| unsafe {
            TrapIfOperator::<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true>::destroy_trap_float_unrepresentable(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapIfOperator<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_DIV_BY_ZERO_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_DIV_BY_ZERO }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_DIV_BY_ZERO }, false> {
        destroy: TrapUnlessOperator::<{ trap_id::TRAP_DIV_BY_ZERO }, false>::destroy_trap_div_by_zero,
        delete: |p0| unsafe {
            TrapUnlessOperator::<{ trap_id::TRAP_DIV_BY_ZERO }, false>::destroy_trap_div_by_zero(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_DIV_BY_ZERO }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_DIV_BY_ZERO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_DIV_BY_ZERO }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_DIV_BY_ZERO }, true> {
        destroy: TrapUnlessOperator::<{ trap_id::TRAP_DIV_BY_ZERO }, true>::destroy_trap_div_by_zero,
        delete: |p0| unsafe {
            TrapUnlessOperator::<{ trap_id::TRAP_DIV_BY_ZERO }, true>::destroy_trap_div_by_zero(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_DIV_BY_ZERO }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_DIV_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false> {
        destroy: TrapUnlessOperator::<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false>::destroy_trap_div_unrepresentable,
        delete: |p0| unsafe {
            TrapUnlessOperator::<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false>::destroy_trap_div_unrepresentable(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_DIV_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true> {
        destroy: TrapUnlessOperator::<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true>::destroy_trap_div_unrepresentable,
        delete: |p0| unsafe {
            TrapUnlessOperator::<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true>::destroy_trap_div_unrepresentable(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_DIV_UNREPRESENTABLE }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false> {
        destroy:
            TrapUnlessOperator::<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false>::destroy_trap_float_unrepresentable,
        delete: |p0| unsafe {
            TrapUnlessOperator::<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false>::destroy_trap_float_unrepresentable(
                p0,
            );
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_FLOAT_UNREPRESENTABLE_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true> {
        destroy:
            TrapUnlessOperator::<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true>::destroy_trap_float_unrepresentable,
        delete: |p0| unsafe {
            TrapUnlessOperator::<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true>::destroy_trap_float_unrepresentable(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_FLOAT_UNREPRESENTABLE }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_FUNC_SIG_MISMATCH_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, false> {
        destroy: TrapUnlessOperator::<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, false>::destroy_trap_func_sig_mismatch,
        delete: |p0| unsafe {
            TrapUnlessOperator::<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, false>::destroy_trap_func_sig_mismatch(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_FUNC_SIG_MISMATCH_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, true> {
        destroy: TrapUnlessOperator::<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, true>::destroy_trap_func_sig_mismatch,
        delete: |p0| unsafe {
            TrapUnlessOperator::<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, true>::destroy_trap_func_sig_mismatch(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_FUNC_SIG_MISMATCH }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_MEM_OUT_OF_BOUNDS_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, false> {
        destroy: TrapUnlessOperator::<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, false>::destroy_trap_mem_out_of_bounds,
        delete: |p0| unsafe {
            TrapUnlessOperator::<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, false>::destroy_trap_mem_out_of_bounds(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_MEM_OUT_OF_BOUNDS_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, true> {
        destroy: TrapUnlessOperator::<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, true>::destroy_trap_mem_out_of_bounds,
        delete: |p0| unsafe {
            TrapUnlessOperator::<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, true>::destroy_trap_mem_out_of_bounds(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_MEM_OUT_OF_BOUNDS }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_NULL_FUNC_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_NULL_FUNC }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_NULL_FUNC }, false> {
        destroy: TrapUnlessOperator::<{ trap_id::TRAP_NULL_FUNC }, false>::destroy_trap_null_func,
        delete: |p0| unsafe {
            TrapUnlessOperator::<{ trap_id::TRAP_NULL_FUNC }, false>::destroy_trap_null_func(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_NULL_FUNC }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_NULL_FUNC_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_NULL_FUNC }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_NULL_FUNC }, true> {
        destroy: TrapUnlessOperator::<{ trap_id::TRAP_NULL_FUNC }, true>::destroy_trap_null_func,
        delete: |p0| unsafe {
            TrapUnlessOperator::<{ trap_id::TRAP_NULL_FUNC }, true>::destroy_trap_null_func(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_NULL_FUNC }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_REM_BY_ZERO_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_REM_BY_ZERO }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_REM_BY_ZERO }, false> {
        destroy: TrapUnlessOperator::<{ trap_id::TRAP_REM_BY_ZERO }, false>::destroy_trap_rem_by_zero,
        delete: |p0| unsafe {
            TrapUnlessOperator::<{ trap_id::TRAP_REM_BY_ZERO }, false>::destroy_trap_rem_by_zero(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_REM_BY_ZERO }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_REM_BY_ZERO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_REM_BY_ZERO }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_REM_BY_ZERO }, true> {
        destroy: TrapUnlessOperator::<{ trap_id::TRAP_REM_BY_ZERO }, true>::destroy_trap_rem_by_zero,
        delete: |p0| unsafe {
            TrapUnlessOperator::<{ trap_id::TRAP_REM_BY_ZERO }, true>::destroy_trap_rem_by_zero(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_REM_BY_ZERO }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_TABLE_OUT_OF_BOUNDS_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, false> {
        destroy: TrapUnlessOperator::<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, false>::destroy_trap_table_out_of_bounds,
        delete: |p0| unsafe {
            TrapUnlessOperator::<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, false>::destroy_trap_table_out_of_bounds(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_TABLE_OUT_OF_BOUNDS_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, true> {
        destroy: TrapUnlessOperator::<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, true>::destroy_trap_table_out_of_bounds,
        delete: |p0| unsafe {
            TrapUnlessOperator::<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, true>::destroy_trap_table_out_of_bounds(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_TABLE_OUT_OF_BOUNDS }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_UNREACHABLE_NO_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_UNREACHABLE }, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_UNREACHABLE }, false> {
        destroy: TrapUnlessOperator::<{ trap_id::TRAP_UNREACHABLE }, false>::destroy_trap_unreachable,
        delete: |p0| unsafe {
            TrapUnlessOperator::<{ trap_id::TRAP_UNREACHABLE }, false>::destroy_trap_unreachable(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_UNREACHABLE }, false>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TRAP_UNLESS_OPERATOR_TRAP_UNREACHABLE_HAS_FRAME_STATE_VTABLE: rt::Const<(
    rt::VTable<TrapUnlessOperatorVtable<{ trap_id::TRAP_UNREACHABLE }, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrapUnlessOperatorVtable::<{ trap_id::TRAP_UNREACHABLE }, true> {
        destroy: TrapUnlessOperator::<{ trap_id::TRAP_UNREACHABLE }, true>::destroy_trap_unreachable,
        delete: |p0| unsafe {
            TrapUnlessOperator::<{ trap_id::TRAP_UNREACHABLE }, true>::destroy_trap_unreachable(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<TrapUnlessOperator<{ trap_id::TRAP_UNREACHABLE }, true>>(),
            );
        },
        equals: |p0, p1| unsafe { <Operator1<i32>>::equals_trap_id(p0 as *const Operator1<i32>, p1) },
        hash_code: |p0| unsafe { <Operator1<i32>>::hash_code_trap_id(p0 as *const Operator1<i32>) },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_to_impl(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<i32>>::print_parameter(p0 as *const Operator1<i32>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static PHI_OPERATOR_2_BIT_VTABLE: rt::Const<(
    rt::VTable<PhiOperatorVtable<{ MachineRepresentation::Bit as u8 }, 2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PhiOperatorVtable::<{ MachineRepresentation::Bit as u8 }, 2> {
        destroy: PhiOperator::<{ MachineRepresentation::Bit as u8 }, 2>::destroy_2_bit,
        delete: |p0| unsafe {
            PhiOperator::<{ MachineRepresentation::Bit as u8 }, 2>::destroy_2_bit(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<PhiOperator<{ MachineRepresentation::Bit as u8 }, 2>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<MachineRepresentation>>::equals_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<MachineRepresentation>>::hash_code_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_to_impl(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_parameter(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static PHI_OPERATOR_2_FLOAT64_VTABLE: rt::Const<(
    rt::VTable<PhiOperatorVtable<{ MachineRepresentation::Float64 as u8 }, 2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PhiOperatorVtable::<{ MachineRepresentation::Float64 as u8 }, 2> {
        destroy: PhiOperator::<{ MachineRepresentation::Float64 as u8 }, 2>::destroy_2_float64,
        delete: |p0| unsafe {
            PhiOperator::<{ MachineRepresentation::Float64 as u8 }, 2>::destroy_2_float64(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<PhiOperator<{ MachineRepresentation::Float64 as u8 }, 2>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<MachineRepresentation>>::equals_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<MachineRepresentation>>::hash_code_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_to_impl(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_parameter(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static PHI_OPERATOR_1_VTABLE: rt::Const<(
    rt::VTable<PhiOperatorVtable<{ MachineRepresentation::Tagged as u8 }, 1>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PhiOperatorVtable::<{ MachineRepresentation::Tagged as u8 }, 1> {
        destroy: PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 1>::destroy_1,
        delete: |p0| unsafe {
            PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 1>::destroy_1(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<PhiOperator<{ MachineRepresentation::Tagged as u8 }, 1>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<MachineRepresentation>>::equals_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<MachineRepresentation>>::hash_code_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_to_impl(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_parameter(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static PHI_OPERATOR_2_TAGGED_VTABLE: rt::Const<(
    rt::VTable<PhiOperatorVtable<{ MachineRepresentation::Tagged as u8 }, 2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PhiOperatorVtable::<{ MachineRepresentation::Tagged as u8 }, 2> {
        destroy: PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 2>::destroy_2_tagged,
        delete: |p0| unsafe {
            PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 2>::destroy_2_tagged(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<PhiOperator<{ MachineRepresentation::Tagged as u8 }, 2>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<MachineRepresentation>>::equals_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<MachineRepresentation>>::hash_code_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_to_impl(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_parameter(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static PHI_OPERATOR_3_VTABLE: rt::Const<(
    rt::VTable<PhiOperatorVtable<{ MachineRepresentation::Tagged as u8 }, 3>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PhiOperatorVtable::<{ MachineRepresentation::Tagged as u8 }, 3> {
        destroy: PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 3>::destroy_3,
        delete: |p0| unsafe {
            PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 3>::destroy_3(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<PhiOperator<{ MachineRepresentation::Tagged as u8 }, 3>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<MachineRepresentation>>::equals_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<MachineRepresentation>>::hash_code_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_to_impl(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_parameter(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static PHI_OPERATOR_4_VTABLE: rt::Const<(
    rt::VTable<PhiOperatorVtable<{ MachineRepresentation::Tagged as u8 }, 4>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PhiOperatorVtable::<{ MachineRepresentation::Tagged as u8 }, 4> {
        destroy: PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 4>::destroy_4,
        delete: |p0| unsafe {
            PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 4>::destroy_4(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<PhiOperator<{ MachineRepresentation::Tagged as u8 }, 4>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<MachineRepresentation>>::equals_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<MachineRepresentation>>::hash_code_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_to_impl(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_parameter(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static PHI_OPERATOR_5_VTABLE: rt::Const<(
    rt::VTable<PhiOperatorVtable<{ MachineRepresentation::Tagged as u8 }, 5>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PhiOperatorVtable::<{ MachineRepresentation::Tagged as u8 }, 5> {
        destroy: PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 5>::destroy_5,
        delete: |p0| unsafe {
            PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 5>::destroy_5(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<PhiOperator<{ MachineRepresentation::Tagged as u8 }, 5>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<MachineRepresentation>>::equals_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<MachineRepresentation>>::hash_code_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_to_impl(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_parameter(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static PHI_OPERATOR_6_VTABLE: rt::Const<(
    rt::VTable<PhiOperatorVtable<{ MachineRepresentation::Tagged as u8 }, 6>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PhiOperatorVtable::<{ MachineRepresentation::Tagged as u8 }, 6> {
        destroy: PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 6>::destroy_6,
        delete: |p0| unsafe {
            PhiOperator::<{ MachineRepresentation::Tagged as u8 }, 6>::destroy_6(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<PhiOperator<{ MachineRepresentation::Tagged as u8 }, 6>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<MachineRepresentation>>::equals_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<MachineRepresentation>>::hash_code_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_to_impl(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_parameter(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static PHI_OPERATOR_2_WORD32_VTABLE: rt::Const<(
    rt::VTable<PhiOperatorVtable<{ MachineRepresentation::Word32 as u8 }, 2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PhiOperatorVtable::<{ MachineRepresentation::Word32 as u8 }, 2> {
        destroy: PhiOperator::<{ MachineRepresentation::Word32 as u8 }, 2>::destroy_2_word32,
        delete: |p0| unsafe {
            PhiOperator::<{ MachineRepresentation::Word32 as u8 }, 2>::destroy_2_word32(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<PhiOperator<{ MachineRepresentation::Word32 as u8 }, 2>>(),
            );
        },
        equals: |p0, p1| unsafe {
            <Operator1<MachineRepresentation>>::equals_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<MachineRepresentation>>::hash_code_machine_representation(
                p0 as *const Operator1<MachineRepresentation>,
            )
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_to_impl(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            <Operator1<MachineRepresentation>>::print_parameter(
                p0 as *const Operator1<MachineRepresentation>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
    },
},));

pub static INDUCTION_VARIABLE_PHI_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<InductionVariablePhiOperatorVtable<4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InductionVariablePhiOperatorVtable::<4> {
            destroy: InductionVariablePhiOperator::<4>::destroy,
            delete: |p0| unsafe {
                InductionVariablePhiOperator::<4>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<InductionVariablePhiOperator<4>>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static INDUCTION_VARIABLE_PHI_OPERATOR_5_VTABLE: rt::Const<(rt::VTable<InductionVariablePhiOperatorVtable<5>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InductionVariablePhiOperatorVtable::<5> {
            destroy: InductionVariablePhiOperator::<5>::destroy,
            delete: |p0| unsafe {
                InductionVariablePhiOperator::<5>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<InductionVariablePhiOperator<5>>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static INDUCTION_VARIABLE_PHI_OPERATOR_6_VTABLE: rt::Const<(rt::VTable<InductionVariablePhiOperatorVtable<6>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InductionVariablePhiOperatorVtable::<6> {
            destroy: InductionVariablePhiOperator::<6>::destroy,
            delete: |p0| unsafe {
                InductionVariablePhiOperator::<6>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<InductionVariablePhiOperator<6>>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static INDUCTION_VARIABLE_PHI_OPERATOR_7_VTABLE: rt::Const<(rt::VTable<InductionVariablePhiOperatorVtable<7>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InductionVariablePhiOperatorVtable::<7> {
            destroy: InductionVariablePhiOperator::<7>::destroy,
            delete: |p0| unsafe {
                InductionVariablePhiOperator::<7>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<InductionVariablePhiOperator<7>>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static PARAMETER_OPERATOR_0_VTABLE: rt::Const<(rt::VTable<ParameterOperatorVtable<0>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterOperatorVtable::<0> {
            destroy: ParameterOperator::<0>::destroy,
            delete: |p0| unsafe {
                ParameterOperator::<0>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ParameterOperator<0>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<ParameterInfo>>::equals_parameter_info(p0 as *const Operator1<ParameterInfo>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<ParameterInfo>>::hash_code_parameter_info(p0 as *const Operator1<ParameterInfo>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_to_impl_ostream(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_parameter_ostream(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static PARAMETER_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<ParameterOperatorVtable<1>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterOperatorVtable::<1> {
            destroy: ParameterOperator::<1>::destroy,
            delete: |p0| unsafe {
                ParameterOperator::<1>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ParameterOperator<1>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<ParameterInfo>>::equals_parameter_info(p0 as *const Operator1<ParameterInfo>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<ParameterInfo>>::hash_code_parameter_info(p0 as *const Operator1<ParameterInfo>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_to_impl_ostream(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_parameter_ostream(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static PARAMETER_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<ParameterOperatorVtable<2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterOperatorVtable::<2> {
            destroy: ParameterOperator::<2>::destroy,
            delete: |p0| unsafe {
                ParameterOperator::<2>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ParameterOperator<2>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<ParameterInfo>>::equals_parameter_info(p0 as *const Operator1<ParameterInfo>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<ParameterInfo>>::hash_code_parameter_info(p0 as *const Operator1<ParameterInfo>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_to_impl_ostream(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_parameter_ostream(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static PARAMETER_OPERATOR_3_VTABLE: rt::Const<(rt::VTable<ParameterOperatorVtable<3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterOperatorVtable::<3> {
            destroy: ParameterOperator::<3>::destroy,
            delete: |p0| unsafe {
                ParameterOperator::<3>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ParameterOperator<3>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<ParameterInfo>>::equals_parameter_info(p0 as *const Operator1<ParameterInfo>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<ParameterInfo>>::hash_code_parameter_info(p0 as *const Operator1<ParameterInfo>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_to_impl_ostream(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_parameter_ostream(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static PARAMETER_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<ParameterOperatorVtable<4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterOperatorVtable::<4> {
            destroy: ParameterOperator::<4>::destroy,
            delete: |p0| unsafe {
                ParameterOperator::<4>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ParameterOperator<4>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<ParameterInfo>>::equals_parameter_info(p0 as *const Operator1<ParameterInfo>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<ParameterInfo>>::hash_code_parameter_info(p0 as *const Operator1<ParameterInfo>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_to_impl_ostream(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_parameter_ostream(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static PARAMETER_OPERATOR_5_VTABLE: rt::Const<(rt::VTable<ParameterOperatorVtable<5>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterOperatorVtable::<5> {
            destroy: ParameterOperator::<5>::destroy,
            delete: |p0| unsafe {
                ParameterOperator::<5>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ParameterOperator<5>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<ParameterInfo>>::equals_parameter_info(p0 as *const Operator1<ParameterInfo>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<ParameterInfo>>::hash_code_parameter_info(p0 as *const Operator1<ParameterInfo>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_to_impl_ostream(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_parameter_ostream(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static PARAMETER_OPERATOR_6_VTABLE: rt::Const<(rt::VTable<ParameterOperatorVtable<6>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterOperatorVtable::<6> {
            destroy: ParameterOperator::<6>::destroy,
            delete: |p0| unsafe {
                ParameterOperator::<6>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ParameterOperator<6>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<ParameterInfo>>::equals_parameter_info(p0 as *const Operator1<ParameterInfo>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<ParameterInfo>>::hash_code_parameter_info(p0 as *const Operator1<ParameterInfo>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_to_impl_ostream(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<ParameterInfo>>::print_parameter_ostream(
                    p0 as *const Operator1<ParameterInfo>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static PROJECTION_OPERATOR_0_VTABLE: rt::Const<(rt::VTable<ProjectionOperatorVtable<0>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProjectionOperatorVtable::<0> {
            destroy: ProjectionOperator::<0>::destroy,
            delete: |p0| unsafe {
                ProjectionOperator::<0>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ProjectionOperator<0>>());
            },
            equals: |p0, p1| unsafe { <Operator1<usize>>::equals_usize(p0 as *const Operator1<usize>, p1) },
            hash_code: |p0| unsafe { <Operator1<usize>>::hash_code_usize(p0 as *const Operator1<usize>) },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<usize>>::print_to_impl_ostream_2(
                    p0 as *const Operator1<usize>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<usize>>::print_parameter_ostream_2(
                    p0 as *const Operator1<usize>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static PROJECTION_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<ProjectionOperatorVtable<1>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProjectionOperatorVtable::<1> {
            destroy: ProjectionOperator::<1>::destroy,
            delete: |p0| unsafe {
                ProjectionOperator::<1>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ProjectionOperator<1>>());
            },
            equals: |p0, p1| unsafe { <Operator1<usize>>::equals_usize(p0 as *const Operator1<usize>, p1) },
            hash_code: |p0| unsafe { <Operator1<usize>>::hash_code_usize(p0 as *const Operator1<usize>) },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<usize>>::print_to_impl_ostream_2(
                    p0 as *const Operator1<usize>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<usize>>::print_parameter_ostream_2(
                    p0 as *const Operator1<usize>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_0_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<0>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable::<0> {
            destroy: StateValuesOperator::<0>::destroy,
            delete: |p0| unsafe {
                StateValuesOperator::<0>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperator<0>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_10_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<10>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable::<10> {
            destroy: StateValuesOperator::<10>::destroy,
            delete: |p0| unsafe {
                StateValuesOperator::<10>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperator<10>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_11_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<11>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable::<11> {
            destroy: StateValuesOperator::<11>::destroy,
            delete: |p0| unsafe {
                StateValuesOperator::<11>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperator<11>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_12_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<12>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable::<12> {
            destroy: StateValuesOperator::<12>::destroy,
            delete: |p0| unsafe {
                StateValuesOperator::<12>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperator<12>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_13_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<13>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable::<13> {
            destroy: StateValuesOperator::<13>::destroy,
            delete: |p0| unsafe {
                StateValuesOperator::<13>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperator<13>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_14_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<14>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable::<14> {
            destroy: StateValuesOperator::<14>::destroy,
            delete: |p0| unsafe {
                StateValuesOperator::<14>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperator<14>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_1_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<1>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable::<1> {
            destroy: StateValuesOperator::<1>::destroy,
            delete: |p0| unsafe {
                StateValuesOperator::<1>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperator<1>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_2_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable::<2> {
            destroy: StateValuesOperator::<2>::destroy,
            delete: |p0| unsafe {
                StateValuesOperator::<2>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperator<2>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_3_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable::<3> {
            destroy: StateValuesOperator::<3>::destroy,
            delete: |p0| unsafe {
                StateValuesOperator::<3>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperator<3>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_4_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable::<4> {
            destroy: StateValuesOperator::<4>::destroy,
            delete: |p0| unsafe {
                StateValuesOperator::<4>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperator<4>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_5_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<5>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable::<5> {
            destroy: StateValuesOperator::<5>::destroy,
            delete: |p0| unsafe {
                StateValuesOperator::<5>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperator<5>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_6_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<6>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable::<6> {
            destroy: StateValuesOperator::<6>::destroy,
            delete: |p0| unsafe {
                StateValuesOperator::<6>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperator<6>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_7_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<7>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable::<7> {
            destroy: StateValuesOperator::<7>::destroy,
            delete: |p0| unsafe {
                StateValuesOperator::<7>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperator<7>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub static STATE_VALUES_OPERATOR_8_VTABLE: rt::Const<(rt::VTable<StateValuesOperatorVtable<8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesOperatorVtable::<8> {
            destroy: StateValuesOperator::<8>::destroy,
            delete: |p0| unsafe {
                StateValuesOperator::<8>::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StateValuesOperator<8>>());
            },
            equals: |p0, p1| unsafe {
                <Operator1<SparseInputMask>>::equals_sparse_input_mask(p0 as *const Operator1<SparseInputMask>, p1)
            },
            hash_code: |p0| unsafe {
                <Operator1<SparseInputMask>>::hash_code_sparse_input_mask(p0 as *const Operator1<SparseInputMask>)
            },
            print_to_impl: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_to_impl_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
            print_parameter: |p0, p1, p2| unsafe {
                <Operator1<SparseInputMask>>::print_parameter_ostream(
                    p0 as *const Operator1<SparseInputMask>,
                    p1,
                    PrintVerbosity::from_raw(p2),
                )
            },
        },
    },));

pub unsafe fn get_common_operator_global_cache() -> *mut CommonOperatorGlobalCache {
    if GET_COMMON_OPERATOR_GLOBAL_CACHE_OBJECT_GUARD.begin() {
        LeakyObject::<CommonOperatorGlobalCache>::construct(GET_COMMON_OPERATOR_GLOBAL_CACHE_OBJECT.p());
        GET_COMMON_OPERATOR_GLOBAL_CACHE_OBJECT_GUARD.end();
    }
    LeakyObject::<CommonOperatorGlobalCache>::get(GET_COMMON_OPERATOR_GLOBAL_CACHE_OBJECT.p())
}

pub static GET_COMMON_OPERATOR_GLOBAL_CACHE_OBJECT: rt::Global<LeakyObject<CommonOperatorGlobalCache>> =
    rt::Global::zeroed();

pub static GET_COMMON_OPERATOR_GLOBAL_CACHE_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CommonOperatorBuilder {
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).cache = get_common_operator_global_cache();
        (*this).zone = zone;
    }
}

rt::forward!(CommonOperatorBuilder as ConstructWithZone: construct(this: *mut Self, zone: *mut Zone) = Self::construct);

impl CommonOperatorBuilder {
    pub unsafe fn checkpoint(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).checkpoint_operator as *const Operator
    }

    pub unsafe fn dead(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).dead_operator as *const Operator
    }

    pub unsafe fn finish_region(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).finish_region_operator as *const Operator
    }

    pub unsafe fn if_exception(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).if_exception_operator as *const Operator
    }

    pub unsafe fn if_false(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).if_false_operator as *const Operator
    }

    pub unsafe fn if_success(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).if_success_operator as *const Operator
    }

    pub unsafe fn if_true(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).if_true_operator as *const Operator
    }

    pub unsafe fn loop_exit(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).loop_exit_operator as *const Operator
    }

    pub unsafe fn loop_exit_effect(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).loop_exit_effect_operator as *const Operator
    }

    /// A dummy value node temporarily used as input when the actual value doesn't
    /// matter. This operator is inserted only in SimplifiedLowering and is
    /// expected to not survive dead code elimination.
    pub unsafe fn plug(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).plug_operator as *const Operator
    }

    pub unsafe fn retain(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).retain_operator as *const Operator
    }

    pub unsafe fn terminate(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).terminate_operator as *const Operator
    }

    pub unsafe fn throw(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).throw_operator as *const Operator
    }

    pub unsafe fn unreachable(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).unreachable_operator as *const Operator
    }

    pub unsafe fn end(this: *mut Self, control_input_count: usize) -> *const Operator {
        match control_input_count {
            1 => return &raw const (*(*this).cache).end1_operator as *const Operator,
            2 => return &raw const (*(*this).cache).end2_operator as *const Operator,
            3 => return &raw const (*(*this).cache).end3_operator as *const Operator,
            4 => return &raw const (*(*this).cache).end4_operator as *const Operator,
            5 => return &raw const (*(*this).cache).end5_operator as *const Operator,
            6 => return &raw const (*(*this).cache).end6_operator as *const Operator,
            7 => return &raw const (*(*this).cache).end7_operator as *const Operator,
            8 => return &raw const (*(*this).cache).end8_operator as *const Operator,
            _ => {}
        }
        // Uncached.
        // --
        // name
        // counts
        Zone::make_operator(
            Self::zone(this),
            IrOpcodeValue::End as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            c"End".as_ptr(),
            0,
            0,
            control_input_count,
            0,
            0,
            0,
        )
    }

    pub unsafe fn return_(this: *mut Self, value_input_count: i32) -> *const Operator {
        match value_input_count {
            1 => return &raw const (*(*this).cache).return1_operator as *const Operator,
            2 => return &raw const (*(*this).cache).return2_operator as *const Operator,
            3 => return &raw const (*(*this).cache).return3_operator as *const Operator,
            4 => return &raw const (*(*this).cache).return4_operator as *const Operator,
            _ => {}
        }
        // Uncached.
        // --
        // name
        // counts
        Zone::make_operator(
            Self::zone(this),
            IrOpcodeValue::Return as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
            c"Return".as_ptr(),
            value_input_count.wrapping_add(1) as usize,
            1,
            1,
            0,
            0,
            1,
        )
    }

    pub unsafe fn major_gc_for_compiler_testing(this: *mut Self) -> *const Operator {
        // We put MajorGCForCompilerTesting on both the effect and the control chain
        // so that it doesn't get hoisted out of (or pushed in) branches or move
        // before/after various loads/stores.
        Zone::make_operator(
            Self::zone(this),
            IrOpcodeValue::MajorGCForCompilerTesting as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
            c"MajorGCForCompilerTesting".as_ptr(),
            0,
            1,
            1,
            0,
            1,
            1,
        )
    }

    pub unsafe fn static_assert(this: *mut Self, source: *const i8) -> *const Operator {
        Zone::make_operator1::<*const i8, OpEqualTo<*const i8>, OpHash<*const i8>>(
            Self::zone(this),
            IrOpcodeValue::StaticAssert as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
            c"StaticAssert".as_ptr(),
            1,
            1,
            0,
            0,
            1,
            0,
            source,
        ) as *const Operator
    }

    /// sl_verifier_hint is used only during SimplifiedLowering. It may be introduced
    /// during lowering to provide additional hints for the verifier. These nodes
    /// are removed at the end of SimplifiedLowering after verification.
    pub unsafe fn sl_verifier_hint(
        this: *mut Self,
        semantics: *const Operator,
        override_output_type: *const optional<Type>,
    ) -> *const Operator {
        Zone::make_operator1::<
            SLVerifierHintParameters,
            OpEqualTo<SLVerifierHintParameters>,
            OpHash<SLVerifierHintParameters>,
        >(
            Self::zone(this),
            IrOpcodeValue::SLVerifierHint as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"SLVerifierHint".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            0,
            SLVerifierHintParameters::new(semantics, *override_output_type),
        ) as *const Operator
    }

    /// TODO(nicohartmann@): Remove the default argument for {semantics} once all
    /// uses are updated.
    pub unsafe fn branch(this: *mut Self, hint: BranchHint, semantics: BranchSemantics) -> *const Operator {
        if matches!(semantics, BranchSemantics::JS) && matches!(hint, BranchHint::None) {
            return &raw const (*(*this).cache).branch_js_none_operator.base.base;
        }
        if matches!(semantics, BranchSemantics::JS) && matches!(hint, BranchHint::True) {
            return &raw const (*(*this).cache).branch_js_true_operator.base.base;
        }
        if matches!(semantics, BranchSemantics::JS) && matches!(hint, BranchHint::False) {
            return &raw const (*(*this).cache).branch_js_false_operator.base.base;
        }
        if matches!(semantics, BranchSemantics::Machine) && matches!(hint, BranchHint::None) {
            return &raw const (*(*this).cache).branch_machine_none_operator.base.base;
        }
        if matches!(semantics, BranchSemantics::Machine) && matches!(hint, BranchHint::True) {
            return &raw const (*(*this).cache).branch_machine_true_operator.base.base;
        }
        if matches!(semantics, BranchSemantics::Machine) && matches!(hint, BranchHint::False) {
            return &raw const (*(*this).cache).branch_machine_false_operator.base.base;
        }
        if matches!(semantics, BranchSemantics::Unspecified) && matches!(hint, BranchHint::None) {
            return &raw const (*(*this).cache).branch_unspecified_none_operator.base.base;
        }
        if matches!(semantics, BranchSemantics::Unspecified) && matches!(hint, BranchHint::True) {
            return &raw const (*(*this).cache).branch_unspecified_true_operator.base.base;
        }
        if matches!(semantics, BranchSemantics::Unspecified) && matches!(hint, BranchHint::False) {
            return &raw const (*(*this).cache).branch_unspecified_false_operator.base.base;
        }
        unreachable!()
    }

    pub unsafe fn deoptimize(
        this: *mut Self,
        reason: DeoptimizeReason,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        if matches!(reason, DeoptimizeReason::MinusZero) && !(*feedback).is_valid() {
            return &raw const (*(*this).cache).deoptimize_minus_zero_operator.base.base;
        }
        if matches!(reason, DeoptimizeReason::WrongMap) && !(*feedback).is_valid() {
            return &raw const (*(*this).cache).deoptimize_wrong_map_operator.base.base;
        }
        if matches!(reason, DeoptimizeReason::InsufficientTypeFeedbackForGenericKeyedAccess) && !(*feedback).is_valid()
        {
            return &raw const (*(*this).cache)
                .deoptimize_insufficient_type_feedback_for_generic_keyed_access_operator
                .base
                .base;
        }
        if matches!(reason, DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess) && !(*feedback).is_valid()
        {
            return &raw const (*(*this).cache)
                .deoptimize_insufficient_type_feedback_for_generic_named_access_operator
                .base
                .base;
        }
        // Uncached
        let parameter = DeoptimizeParameters::new(reason, *feedback);
        // --
        // opcodes
        // name
        // counts
        // parameter
        Zone::make_operator1::<DeoptimizeParameters, OpEqualTo<DeoptimizeParameters>, OpHash<DeoptimizeParameters>>(
            Self::zone(this),
            IrOpcodeValue::Deoptimize as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            c"Deoptimize".as_ptr(),
            1,
            1,
            1,
            0,
            0,
            1,
            parameter,
        ) as *const Operator
    }

    pub unsafe fn deoptimize_if(
        this: *mut Self,
        reason: DeoptimizeReason,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        if matches!(reason, DeoptimizeReason::DivisionByZero) && !(*feedback).is_valid() {
            return &raw const (*(*this).cache).deoptimize_if_division_by_zero_operator.base.base;
        }
        if matches!(reason, DeoptimizeReason::Hole) && !(*feedback).is_valid() {
            return &raw const (*(*this).cache).deoptimize_if_hole_operator.base.base;
        }
        if matches!(reason, DeoptimizeReason::MinusZero) && !(*feedback).is_valid() {
            return &raw const (*(*this).cache).deoptimize_if_minus_zero_operator.base.base;
        }
        if matches!(reason, DeoptimizeReason::Overflow) && !(*feedback).is_valid() {
            return &raw const (*(*this).cache).deoptimize_if_overflow_operator.base.base;
        }
        if matches!(reason, DeoptimizeReason::Smi) && !(*feedback).is_valid() {
            return &raw const (*(*this).cache).deoptimize_if_smi_operator.base.base;
        }
        // Uncached
        let parameter = DeoptimizeParameters::new(reason, *feedback);
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<DeoptimizeParameters, OpEqualTo<DeoptimizeParameters>, OpHash<DeoptimizeParameters>>(
            Self::zone(this),
            IrOpcodeValue::DeoptimizeIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            1,
            parameter,
        ) as *const Operator
    }

    pub unsafe fn deoptimize_unless(
        this: *mut Self,
        reason: DeoptimizeReason,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        if matches!(reason, DeoptimizeReason::LostPrecision) && !(*feedback).is_valid() {
            return &raw const (*(*this).cache).deoptimize_unless_lost_precision_operator.base.base;
        }
        if matches!(reason, DeoptimizeReason::LostPrecisionOrNaN) && !(*feedback).is_valid() {
            return &raw const (*(*this).cache).deoptimize_unless_lost_precision_or_nan_operator.base.base;
        }
        if matches!(reason, DeoptimizeReason::NotAHeapNumber) && !(*feedback).is_valid() {
            return &raw const (*(*this).cache).deoptimize_unless_not_a_heap_number_operator.base.base;
        }
        if matches!(reason, DeoptimizeReason::NotANumberOrOddball) && !(*feedback).is_valid() {
            return &raw const (*(*this).cache).deoptimize_unless_not_a_number_or_oddball_operator.base.base;
        }
        if matches!(reason, DeoptimizeReason::NotASmi) && !(*feedback).is_valid() {
            return &raw const (*(*this).cache).deoptimize_unless_not_a_smi_operator.base.base;
        }
        if matches!(reason, DeoptimizeReason::OutOfBounds) && !(*feedback).is_valid() {
            return &raw const (*(*this).cache).deoptimize_unless_out_of_bounds_operator.base.base;
        }
        if matches!(reason, DeoptimizeReason::WrongInstanceType) && !(*feedback).is_valid() {
            return &raw const (*(*this).cache).deoptimize_unless_wrong_instance_type_operator.base.base;
        }
        if matches!(reason, DeoptimizeReason::WrongMap) && !(*feedback).is_valid() {
            return &raw const (*(*this).cache).deoptimize_unless_wrong_map_operator.base.base;
        }
        // Uncached
        let parameter = DeoptimizeParameters::new(reason, *feedback);
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<DeoptimizeParameters, OpEqualTo<DeoptimizeParameters>, OpHash<DeoptimizeParameters>>(
            Self::zone(this),
            IrOpcodeValue::DeoptimizeUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            1,
            parameter,
        ) as *const Operator
    }

    pub unsafe fn assert(
        this: *mut Self,
        semantics: BranchSemantics,
        condition_string: *const i8,
        file: *const i8,
        line: i32,
    ) -> *const Operator {
        let parameter = AssertParameters::new(semantics, condition_string, file, line);
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<AssertParameters, OpEqualTo<AssertParameters>, OpHash<AssertParameters>>(
            Self::zone(this),
            IrOpcodeValue::Assert as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            c"Assert".as_ptr(),
            1,
            1,
            1,
            0,
            1,
            0,
            parameter,
        ) as *const Operator
    }

    pub unsafe fn trap_if(this: *mut Self, trap_id: TrapId, has_frame_state: bool) -> *const Operator {
        match trap_id {
            trap_id::TRAP_DIV_UNREPRESENTABLE => {
                return if has_frame_state {
                    &raw const (*(*this).cache).trap_if_trap_div_unrepresentable_operator_with_frame_state.base.base
                } else {
                    &raw const (*(*this).cache).trap_if_trap_div_unrepresentable_operator_without_frame_state.base.base
                };
            }
            trap_id::TRAP_FLOAT_UNREPRESENTABLE => {
                return if has_frame_state {
                    &raw const (*(*this).cache).trap_if_trap_float_unrepresentable_operator_with_frame_state.base.base
                } else {
                    &raw const (*(*this).cache)
                        .trap_if_trap_float_unrepresentable_operator_without_frame_state
                        .base
                        .base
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
        Zone::make_trap_id(
            Self::zone(this),
            IrOpcodeValue::TrapIf as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            c"TrapIf".as_ptr(),
            (1 + has_frame_state as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            trap_id,
        ) as *const Operator
    }

    pub unsafe fn trap_unless(this: *mut Self, trap_id: TrapId, has_frame_state: bool) -> *const Operator {
        match trap_id {
            trap_id::TRAP_UNREACHABLE => {
                return if has_frame_state {
                    &raw const (*(*this).cache).trap_unless_trap_unreachable_operator_with_frame_state.base.base
                } else {
                    &raw const (*(*this).cache).trap_unless_trap_unreachable_operator_without_frame_state.base.base
                };
            }
            trap_id::TRAP_MEM_OUT_OF_BOUNDS => {
                return if has_frame_state {
                    &raw const (*(*this).cache).trap_unless_trap_mem_out_of_bounds_operator_with_frame_state.base.base
                } else {
                    &raw const (*(*this).cache)
                        .trap_unless_trap_mem_out_of_bounds_operator_without_frame_state
                        .base
                        .base
                };
            }
            trap_id::TRAP_DIV_BY_ZERO => {
                return if has_frame_state {
                    &raw const (*(*this).cache).trap_unless_trap_div_by_zero_operator_with_frame_state.base.base
                } else {
                    &raw const (*(*this).cache).trap_unless_trap_div_by_zero_operator_without_frame_state.base.base
                };
            }
            trap_id::TRAP_DIV_UNREPRESENTABLE => {
                return if has_frame_state {
                    &raw const (*(*this).cache).trap_unless_trap_div_unrepresentable_operator_with_frame_state.base.base
                } else {
                    &raw const (*(*this).cache)
                        .trap_unless_trap_div_unrepresentable_operator_without_frame_state
                        .base
                        .base
                };
            }
            trap_id::TRAP_REM_BY_ZERO => {
                return if has_frame_state {
                    &raw const (*(*this).cache).trap_unless_trap_rem_by_zero_operator_with_frame_state.base.base
                } else {
                    &raw const (*(*this).cache).trap_unless_trap_rem_by_zero_operator_without_frame_state.base.base
                };
            }
            trap_id::TRAP_FLOAT_UNREPRESENTABLE => {
                return if has_frame_state {
                    &raw const (*(*this).cache)
                        .trap_unless_trap_float_unrepresentable_operator_with_frame_state
                        .base
                        .base
                } else {
                    &raw const (*(*this).cache)
                        .trap_unless_trap_float_unrepresentable_operator_without_frame_state
                        .base
                        .base
                };
            }
            trap_id::TRAP_TABLE_OUT_OF_BOUNDS => {
                return if has_frame_state {
                    &raw const (*(*this).cache).trap_unless_trap_table_out_of_bounds_operator_with_frame_state.base.base
                } else {
                    &raw const (*(*this).cache)
                        .trap_unless_trap_table_out_of_bounds_operator_without_frame_state
                        .base
                        .base
                };
            }
            trap_id::TRAP_NULL_FUNC => {
                return if has_frame_state {
                    &raw const (*(*this).cache).trap_unless_trap_null_func_operator_with_frame_state.base.base
                } else {
                    &raw const (*(*this).cache).trap_unless_trap_null_func_operator_without_frame_state.base.base
                };
            }
            trap_id::TRAP_FUNC_SIG_MISMATCH => {
                return if has_frame_state {
                    &raw const (*(*this).cache).trap_unless_trap_func_sig_mismatch_operator_with_frame_state.base.base
                } else {
                    &raw const (*(*this).cache)
                        .trap_unless_trap_func_sig_mismatch_operator_without_frame_state
                        .base
                        .base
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
        Zone::make_trap_id(
            Self::zone(this),
            IrOpcodeValue::TrapUnless as u16,
            bitor(OperatorProperty::Foldable, /* properties */ OperatorProperty::NoThrow),
            c"TrapUnless".as_ptr(),
            (1 + has_frame_state as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            trap_id,
        ) as *const Operator
    }

    pub unsafe fn switch(this: *mut Self, control_output_count: usize) -> *const Operator {
        // --
        // name
        // counts
        Zone::make_operator(
            Self::zone(this),
            IrOpcodeValue::Switch as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            c"Switch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            control_output_count,
        )
    }

    pub unsafe fn if_value(this: *mut Self, index: i32, comparison_order: i32, hint: BranchHint) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<IfValueParameters, OpEqualTo<IfValueParameters>, OpHash<IfValueParameters>>(
            Self::zone(this),
            IrOpcodeValue::IfValue as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            c"IfValue".as_ptr(),
            0,
            0,
            1,
            0,
            0,
            1,
            IfValueParameters::new(index, comparison_order, hint),
        ) as *const Operator
    }

    pub unsafe fn if_default(this: *mut Self, hint: BranchHint) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<BranchHint, OpEqualTo<BranchHint>, OpHash<BranchHint>>(
            Self::zone(this),
            IrOpcodeValue::IfDefault as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            c"IfDefault".as_ptr(),
            0,
            0,
            1,
            0,
            0,
            1,
            hint,
        ) as *const Operator
    }

    pub unsafe fn start(this: *mut Self, value_output_count: i32) -> *const Operator {
        // --
        // name
        // counts
        Zone::make_operator(
            Self::zone(this),
            IrOpcodeValue::Start as u16,
            bitor(OperatorProperty::Foldable, /* opcode */ OperatorProperty::NoThrow),
            c"Start".as_ptr(),
            0,
            0,
            0,
            value_output_count as usize,
            1,
            1,
        )
    }

    pub unsafe fn loop_(this: *mut Self, control_input_count: i32, feedback: *const FeedbackSource) -> *const Operator {
        if !(*feedback).is_valid() {
            match control_input_count {
                1 => return &raw const (*(*this).cache).loop1_operator.base.base,
                2 => return &raw const (*(*this).cache).loop2_operator.base.base,
                _ => {}
            }
        }
        // Uncached.
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<FeedbackSource, OpEqualTo<FeedbackSource>, OpHash<FeedbackSource>>(
            Self::zone(this),
            IrOpcodeValue::Loop as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            c"Loop".as_ptr(),
            0,
            0,
            control_input_count as usize,
            0,
            0,
            1,
            *feedback,
        ) as *const Operator
    }

    pub unsafe fn merge(this: *mut Self, control_input_count: i32) -> *const Operator {
        match control_input_count {
            1 => return &raw const (*(*this).cache).merge1_operator as *const Operator,
            2 => return &raw const (*(*this).cache).merge2_operator as *const Operator,
            3 => return &raw const (*(*this).cache).merge3_operator as *const Operator,
            4 => return &raw const (*(*this).cache).merge4_operator as *const Operator,
            5 => return &raw const (*(*this).cache).merge5_operator as *const Operator,
            6 => return &raw const (*(*this).cache).merge6_operator as *const Operator,
            7 => return &raw const (*(*this).cache).merge7_operator as *const Operator,
            8 => return &raw const (*(*this).cache).merge8_operator as *const Operator,
            _ => {}
        }
        // Uncached.
        // --
        // name
        // counts
        Zone::make_operator(
            Self::zone(this),
            IrOpcodeValue::Merge as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            c"Merge".as_ptr(),
            0,
            0,
            control_input_count as usize,
            0,
            0,
            1,
        )
    }

    pub unsafe fn loop_exit_value(this: *mut Self, rep: MachineRepresentation) -> *const Operator {
        match rep {
            MachineRepresentation::Tagged => &raw const (*(*this).cache).loop_exit_valuek_tagged_operator.base.base,
            _ => {
                // Uncached.
                // --
                // name
                // counts
                // parameter
                Zone::make_operator1::<
                    MachineRepresentation,
                    OpEqualTo<MachineRepresentation>,
                    OpHash<MachineRepresentation>,
                >(
                    Self::zone(this),
                    IrOpcodeValue::LoopExitValue as u16,
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                        /* opcode */ OperatorProperty::Pure,
                    ),
                    c"LoopExitValue".as_ptr(),
                    1,
                    0,
                    1,
                    1,
                    0,
                    0,
                    rep,
                ) as *const Operator
            }
        }
    }

    pub unsafe fn parameter(this: *mut Self, index: i32, debug_name: *const i8) -> *const Operator {
        if debug_name.is_null() {
            match index {
                0 => return &raw const (*(*this).cache).parameter0_operator.base.base,
                1 => return &raw const (*(*this).cache).parameter1_operator.base.base,
                2 => return &raw const (*(*this).cache).parameter2_operator.base.base,
                3 => return &raw const (*(*this).cache).parameter3_operator.base.base,
                4 => return &raw const (*(*this).cache).parameter4_operator.base.base,
                5 => return &raw const (*(*this).cache).parameter5_operator.base.base,
                6 => return &raw const (*(*this).cache).parameter6_operator.base.base,
                _ => {}
            }
        }
        // Uncached.
        // --
        // name
        // counts
        // parameter info
        Zone::make_operator1::<ParameterInfo, OpEqualTo<ParameterInfo>, OpHash<ParameterInfo>>(
            Self::zone(this),
            IrOpcodeValue::Parameter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            0,
            ParameterInfo::new(index, debug_name),
        ) as *const Operator
    }

    pub unsafe fn osr_value(this: *mut Self, index: i32) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<i32, OpEqualTo<i32>, OpHash<i32>>(
            Self::zone(this),
            IrOpcodeValue::OsrValue as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"OsrValue".as_ptr(),
            0,
            0,
            1,
            1,
            0,
            0,
            index,
        ) as *const Operator
    }

    pub unsafe fn int32_constant(this: *mut Self, value: i32) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<i32, OpEqualTo<i32>, OpHash<i32>>(
            Self::zone(this),
            IrOpcodeValue::Int32Constant as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"Int32Constant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            value,
        ) as *const Operator
    }

    pub unsafe fn int64_constant(this: *mut Self, value: isize) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<isize, OpEqualTo<isize>, OpHash<isize>>(
            Self::zone(this),
            IrOpcodeValue::Int64Constant as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"Int64Constant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            value,
        ) as *const Operator
    }

    pub unsafe fn tagged_index_constant(this: *mut Self, value: i32) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<i32, OpEqualTo<i32>, OpHash<i32>>(
            Self::zone(this),
            IrOpcodeValue::TaggedIndexConstant as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"TaggedIndexConstant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            value,
        ) as *const Operator
    }

    pub unsafe fn float32_constant(this: *mut Self, value: f32) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<f32, OpEqualToF32, OpHashF32>(
            Self::zone(this),
            IrOpcodeValue::Float32Constant as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"Float32Constant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            value,
        ) as *const Operator
    }

    pub unsafe fn float64_constant(this: *mut Self, value: f64) -> *const Operator {
        Self::float64_constant_float64(this, Float64::from_bits(bit_cast::<f64, usize>(&raw const value)))
    }

    pub unsafe fn float64_constant_float64(this: *mut Self, value: Float64) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<Float64, OpEqualTo<Float64>, OpHash<Float64>>(
            Self::zone(this),
            IrOpcodeValue::Float64Constant as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"Float64Constant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            value,
        ) as *const Operator
    }

    pub unsafe fn external_constant(this: *mut Self, value: *const ExternalReference) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<ExternalReference, OpEqualTo<ExternalReference>, OpHash<ExternalReference>>(
            Self::zone(this),
            IrOpcodeValue::ExternalConstant as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"ExternalConstant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            *value,
        ) as *const Operator
    }

    pub unsafe fn number_constant(this: *mut Self, value: f64) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<f64, OpEqualToF64, OpHashF64>(
            Self::zone(this),
            IrOpcodeValue::NumberConstant as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"NumberConstant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            value,
        ) as *const Operator
    }

    pub unsafe fn pointer_constant(this: *mut Self, value: isize) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<isize, OpEqualTo<isize>, OpHash<isize>>(
            Self::zone(this),
            IrOpcodeValue::PointerConstant as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"PointerConstant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            value,
        ) as *const Operator
    }

    pub unsafe fn heap_constant(this: *mut Self, value: *const Handle<HeapObject>) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<Handle<HeapObject>, OpEqualToHandle<Handle<HeapObject>>, OpHashHandle<Handle<HeapObject>>>(
            Self::zone(this),
            IrOpcodeValue::HeapConstant as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"HeapConstant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            *value,
        ) as *const Operator
    }

    pub unsafe fn compressed_heap_constant(this: *mut Self, value: *const Handle<HeapObject>) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<Handle<HeapObject>, OpEqualToHandle<Handle<HeapObject>>, OpHashHandle<Handle<HeapObject>>>(
            Self::zone(this),
            IrOpcodeValue::CompressedHeapConstant as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"CompressedHeapConstant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            *value,
        ) as *const Operator
    }

    pub unsafe fn trusted_heap_constant(this: *mut Self, value: *const Handle<HeapObject>) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<Handle<HeapObject>, OpEqualToHandle<Handle<HeapObject>>, OpHashHandle<Handle<HeapObject>>>(
            Self::zone(this),
            IrOpcodeValue::TrustedHeapConstant as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"TrustedHeapConstant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            *value,
        ) as *const Operator
    }
}

pub unsafe fn heap_constant_of(op: *const Operator) -> Handle<HeapObject> {
    *op_parameter::<Handle<HeapObject>, OpEqualToHandle<Handle<HeapObject>>, OpHashHandle<Handle<HeapObject>>>(op)
}

pub unsafe fn static_assert_source_of(op: *const Operator) -> *const i8 {
    *op_parameter::<*const i8, OpEqualTo<*const i8>, OpHash<*const i8>>(op)
}

impl CommonOperatorBuilder {
    pub unsafe fn relocatable_int32_constant(this: *mut Self, value: i32, rmode: RelocInfoMode) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<
            RelocatablePtrConstantInfo,
            OpEqualTo<RelocatablePtrConstantInfo>,
            OpHash<RelocatablePtrConstantInfo>,
        >(
            Self::zone(this),
            IrOpcodeValue::RelocatableInt32Constant as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"RelocatableInt32Constant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            RelocatablePtrConstantInfo::new(value, rmode),
        ) as *const Operator
    }

    pub unsafe fn relocatable_int64_constant(this: *mut Self, value: isize, rmode: RelocInfoMode) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<
            RelocatablePtrConstantInfo,
            OpEqualTo<RelocatablePtrConstantInfo>,
            OpHash<RelocatablePtrConstantInfo>,
        >(
            Self::zone(this),
            IrOpcodeValue::RelocatableInt64Constant as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"RelocatableInt64Constant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            RelocatablePtrConstantInfo::new_isize(value, rmode),
        ) as *const Operator
    }

    pub unsafe fn object_id(this: *mut Self, object_id: u32) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<u32, OpEqualTo<u32>, OpHash<u32>>(
            Self::zone(this),
            IrOpcodeValue::ObjectId as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"ObjectId".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            object_id,
        ) as *const Operator
    }

    pub unsafe fn select(
        this: *mut Self,
        rep: MachineRepresentation,
        hint: BranchHint,
        semantics: BranchSemantics,
    ) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<SelectParameters, OpEqualTo<SelectParameters>, OpHash<SelectParameters>>(
            Self::zone(this),
            IrOpcodeValue::Select as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"Select".as_ptr(),
            3,
            0,
            0,
            1,
            0,
            0,
            SelectParameters::new(rep, hint, semantics),
        ) as *const Operator
    }

    pub unsafe fn phi(this: *mut Self, rep: MachineRepresentation, value_input_count: i32) -> *const Operator {
        if matches!(rep, MachineRepresentation::Tagged) && 1 == value_input_count {
            return &raw const (*(*this).cache).phik_tagged1_operator.base.base;
        }
        if matches!(rep, MachineRepresentation::Tagged) && 2 == value_input_count {
            return &raw const (*(*this).cache).phik_tagged2_operator.base.base;
        }
        if matches!(rep, MachineRepresentation::Tagged) && 3 == value_input_count {
            return &raw const (*(*this).cache).phik_tagged3_operator.base.base;
        }
        if matches!(rep, MachineRepresentation::Tagged) && 4 == value_input_count {
            return &raw const (*(*this).cache).phik_tagged4_operator.base.base;
        }
        if matches!(rep, MachineRepresentation::Tagged) && 5 == value_input_count {
            return &raw const (*(*this).cache).phik_tagged5_operator.base.base;
        }
        if matches!(rep, MachineRepresentation::Tagged) && 6 == value_input_count {
            return &raw const (*(*this).cache).phik_tagged6_operator.base.base;
        }
        if matches!(rep, MachineRepresentation::Bit) && 2 == value_input_count {
            return &raw const (*(*this).cache).phik_bit2_operator.base.base;
        }
        if matches!(rep, MachineRepresentation::Float64) && 2 == value_input_count {
            return &raw const (*(*this).cache).phik_float642_operator.base.base;
        }
        if matches!(rep, MachineRepresentation::Word32) && 2 == value_input_count {
            return &raw const (*(*this).cache).phik_word322_operator.base.base;
        }
        // Uncached.
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<MachineRepresentation, OpEqualTo<MachineRepresentation>, OpHash<MachineRepresentation>>(
            Self::zone(this),
            IrOpcodeValue::Phi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"Phi".as_ptr(),
            value_input_count as usize,
            0,
            1,
            1,
            0,
            0,
            rep,
        ) as *const Operator
    }

    pub unsafe fn type_guard(this: *mut Self, type_: Type) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<Type, OpEqualTo<Type>, OpHash<Type>>(
            Self::zone(this),
            IrOpcodeValue::TypeGuard as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"TypeGuard".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            0,
            type_,
        ) as *const Operator
    }

    pub unsafe fn enter_machine_graph(this: *mut Self, use_info: UseInfo) -> *const Operator {
        Zone::make_operator1::<UseInfo, OpEqualTo<UseInfo>, OpHash<UseInfo>>(
            Self::zone(this),
            IrOpcodeValue::EnterMachineGraph as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Pure),
            c"EnterMachineGraph".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            0,
            use_info,
        ) as *const Operator
    }

    pub unsafe fn exit_machine_graph(
        this: *mut Self,
        output_representation: MachineRepresentation,
        output_type: Type,
    ) -> *const Operator {
        Zone::make_operator1::<
            ExitMachineGraphParameters,
            OpEqualTo<ExitMachineGraphParameters>,
            OpHash<ExitMachineGraphParameters>,
        >(
            Self::zone(this),
            IrOpcodeValue::ExitMachineGraph as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Pure),
            c"ExitMachineGraph".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            0,
            ExitMachineGraphParameters::new(output_representation, output_type),
        ) as *const Operator
    }

    pub unsafe fn effect_phi(this: *mut Self, effect_input_count: i32) -> *const Operator {
        match effect_input_count {
            1 => return &raw const (*(*this).cache).effect_phi1_operator as *const Operator,
            2 => return &raw const (*(*this).cache).effect_phi2_operator as *const Operator,
            3 => return &raw const (*(*this).cache).effect_phi3_operator as *const Operator,
            4 => return &raw const (*(*this).cache).effect_phi4_operator as *const Operator,
            5 => return &raw const (*(*this).cache).effect_phi5_operator as *const Operator,
            6 => return &raw const (*(*this).cache).effect_phi6_operator as *const Operator,
            _ => {}
        }
        // Uncached.
        // --
        // name
        // counts
        Zone::make_operator(
            Self::zone(this),
            IrOpcodeValue::EffectPhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Kontrol),
            c"EffectPhi".as_ptr(),
            0,
            effect_input_count as usize,
            1,
            0,
            1,
            0,
        )
    }

    pub unsafe fn induction_variable_phi(this: *mut Self, input_count: i32) -> *const Operator {
        match input_count {
            4 => return &raw const (*(*this).cache).induction_variable_phi4_operator as *const Operator,
            5 => return &raw const (*(*this).cache).induction_variable_phi5_operator as *const Operator,
            6 => return &raw const (*(*this).cache).induction_variable_phi6_operator as *const Operator,
            7 => return &raw const (*(*this).cache).induction_variable_phi7_operator as *const Operator,
            _ => {}
        }
        // Uncached.
        // --
        // name
        // counts
        Zone::make_operator(
            Self::zone(this),
            IrOpcodeValue::InductionVariablePhi as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"InductionVariablePhi".as_ptr(),
            input_count as usize,
            0,
            1,
            1,
            0,
            0,
        )
    }

    pub unsafe fn begin_region(this: *mut Self, region_observability: RegionObservability) -> *const Operator {
        match region_observability {
            RegionObservability::Observable => &raw const (*(*this).cache).begin_region_observable_operator.base.base,
            RegionObservability::NotObservable => {
                &raw const (*(*this).cache).begin_region_not_observable_operator.base.base
            }
        }
    }

    pub unsafe fn state_values(this: *mut Self, arguments: i32, bitmask: SparseInputMask) -> *const Operator {
        if bitmask.is_dense() {
            match arguments {
                0 => return &raw const (*(*this).cache).state_values0_operator.base.base,
                1 => return &raw const (*(*this).cache).state_values1_operator.base.base,
                2 => return &raw const (*(*this).cache).state_values2_operator.base.base,
                3 => return &raw const (*(*this).cache).state_values3_operator.base.base,
                4 => return &raw const (*(*this).cache).state_values4_operator.base.base,
                5 => return &raw const (*(*this).cache).state_values5_operator.base.base,
                6 => return &raw const (*(*this).cache).state_values6_operator.base.base,
                7 => return &raw const (*(*this).cache).state_values7_operator.base.base,
                8 => return &raw const (*(*this).cache).state_values8_operator.base.base,
                10 => return &raw const (*(*this).cache).state_values10_operator.base.base,
                11 => return &raw const (*(*this).cache).state_values11_operator.base.base,
                12 => return &raw const (*(*this).cache).state_values12_operator.base.base,
                13 => return &raw const (*(*this).cache).state_values13_operator.base.base,
                14 => return &raw const (*(*this).cache).state_values14_operator.base.base,
                _ => {}
            }
        }
        // Uncached.
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<SparseInputMask, OpEqualTo<SparseInputMask>, OpHash<SparseInputMask>>(
            Self::zone(this),
            IrOpcodeValue::StateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"StateValues".as_ptr(),
            arguments as usize,
            0,
            0,
            1,
            0,
            0,
            bitmask,
        ) as *const Operator
    }

    pub unsafe fn typed_state_values(
        this: *mut Self,
        types: *const ZoneVector<MachineType>,
        bitmask: SparseInputMask,
    ) -> *const Operator {
        // --
        // name
        // counts
        // parameters
        Zone::make_operator1::<TypedStateValueInfo, OpEqualTo<TypedStateValueInfo>, OpHash<TypedStateValueInfo>>(
            Self::zone(this),
            IrOpcodeValue::TypedStateValues as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"TypedStateValues".as_ptr(),
            ZoneVector::<MachineType>::size(types) as i32 as usize,
            0,
            0,
            1,
            0,
            0,
            TypedStateValueInfo::new(types, bitmask),
        ) as *const Operator
    }

    pub unsafe fn arguments_elements_state(this: *mut Self, type_: CreateArgumentsType) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<CreateArgumentsType, OpEqualTo<CreateArgumentsType>, OpHash<CreateArgumentsType>>(
            Self::zone(this),
            IrOpcodeValue::ArgumentsElementsState as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"ArgumentsElementsState".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            type_,
        ) as *const Operator
    }

    pub unsafe fn arguments_length_state(this: *mut Self) -> *const Operator {
        // --
        // name
        // counts
        Zone::make_operator(
            Self::zone(this),
            IrOpcodeValue::ArgumentsLengthState as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"ArgumentsLengthState".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
        )
    }
}

pub unsafe fn arguments_state_type_of(op: *const Operator) -> CreateArgumentsType {
    *op_parameter::<CreateArgumentsType, OpEqualTo<CreateArgumentsType>, OpHash<CreateArgumentsType>>(op)
}

impl CommonOperatorBuilder {
    pub unsafe fn object_state(this: *mut Self, object_id: u32, pointer_slots: i32) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<ObjectStateInfo, OpEqualTo<ObjectStateInfo>, OpHash<ObjectStateInfo>>(
            Self::zone(this),
            IrOpcodeValue::ObjectState as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"ObjectState".as_ptr(),
            pointer_slots as usize,
            0,
            0,
            1,
            0,
            0,
            ObjectStateInfo::new(object_id, pointer_slots),
        ) as *const Operator
    }

    pub unsafe fn typed_object_state(
        this: *mut Self,
        object_id: u32,
        types: *const ZoneVector<MachineType>,
    ) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<TypedObjectStateInfo, OpEqualTo<TypedObjectStateInfo>, OpHash<TypedObjectStateInfo>>(
            Self::zone(this),
            IrOpcodeValue::TypedObjectState as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"TypedObjectState".as_ptr(),
            ZoneVector::<MachineType>::size(types) as i32 as usize,
            0,
            0,
            1,
            0,
            0,
            TypedObjectStateInfo::new(object_id, types),
        ) as *const Operator
    }
}

pub unsafe fn object_id_of(op: *const Operator) -> u32 {
    match IrOpcodeValue::try_from_raw(Operator::opcode(op) as u32) {
        Some(IrOpcodeValue::ObjectState) => {
            (*op_parameter::<ObjectStateInfo, OpEqualTo<ObjectStateInfo>, OpHash<ObjectStateInfo>>(op)).object_id()
        }
        Some(IrOpcodeValue::TypedObjectState) => {
            (*op_parameter::<TypedObjectStateInfo, OpEqualTo<TypedObjectStateInfo>, OpHash<TypedObjectStateInfo>>(op))
                .object_id()
        }
        Some(IrOpcodeValue::ObjectId) => *op_parameter::<u32, OpEqualTo<u32>, OpHash<u32>>(op),
        _ => unreachable!(),
    }
}

pub unsafe fn dead_value_representation_of(op: *const Operator) -> MachineRepresentation {
    *op_parameter::<MachineRepresentation, OpEqualTo<MachineRepresentation>, OpHash<MachineRepresentation>>(op)
}

impl CommonOperatorBuilder {
    pub unsafe fn frame_state(
        this: *mut Self,
        bailout_id: BytecodeOffset,
        state_combine: OutputFrameStateCombine,
        function_info: *const FrameStateFunctionInfo,
    ) -> *const Operator {
        let state_info = FrameStateInfo::new(bailout_id, state_combine, function_info);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<FrameStateInfo, OpEqualTo<FrameStateInfo>, OpHash<FrameStateInfo>>(
            Self::zone(this),
            IrOpcodeValue::FrameState as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"FrameState".as_ptr(),
            5,
            0,
            0,
            1,
            0,
            0,
            state_info,
        ) as *const Operator
    }

    pub unsafe fn call(this: *mut Self, call_descriptor: *const CallDescriptor) -> *const Operator {
        Zone::make_call_descriptor::<CallOperator>(Self::zone(this), call_descriptor) as *const Operator
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOperator {
    pub base: Operator1<*const CallDescriptor>,
}

impl CallOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<*const CallDescriptor>>::destroy_call_descriptor(this as *mut Operator1<*const CallDescriptor>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, call_descriptor: *const CallDescriptor) {
        <Operator1<*const CallDescriptor>>::construct_call_descriptor(
            this as *mut Operator1<*const CallDescriptor>,
            IrOpcodeValue::Call as u16,
            CallDescriptor::properties(call_descriptor),
            c"Call".as_ptr(),
            CallDescriptor::input_count(call_descriptor)
                .wrapping_add(CallDescriptor::frame_state_count(call_descriptor)),
            Operator::zero_if_pure(CallDescriptor::properties(call_descriptor)),
            Operator::zero_if_eliminatable(CallDescriptor::properties(call_descriptor)),
            CallDescriptor::return_count(call_descriptor),
            Operator::zero_if_pure(CallDescriptor::properties(call_descriptor)),
            Operator::zero_if_no_throw(CallDescriptor::properties(call_descriptor)),
            call_descriptor,
        );
        (*this).base.base.vptr = rt::table!(CALL_OPERATOR_VTABLE);
    }

    #[inline]
    pub unsafe fn print_parameter(this: *const Self, os: *mut ostream, verbose: PrintVerbosity) {
        print_str(
            print_call_descriptor(
                print_str(os, c"[".as_ptr()),
                *<Operator1<*const CallDescriptor>>::parameter(this as *const Operator1<*const CallDescriptor>),
            ),
            c"]".as_ptr(),
        );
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
    type_info: std::ptr::null(),
    slots: CallOperatorVtable {
        destroy: CallOperator::destroy,
        delete: |p0| unsafe {
            CallOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<CallOperator>());
        },
        equals: |p0, p1| unsafe {
            <Operator1<*const CallDescriptor>>::equals_call_descriptor(
                p0 as *const Operator1<*const CallDescriptor>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<*const CallDescriptor>>::hash_code_call_descriptor(p0 as *const Operator1<*const CallDescriptor>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<*const CallDescriptor>>::print_to_impl_call_descriptor(
                p0 as *const Operator1<*const CallDescriptor>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe { CallOperator::print_parameter(p0, p1, PrintVerbosity::from_raw(p2)) },
    },
},));

rt::forward!(CallOperator as ConstructWithCallDescriptor: construct(this: *mut Self, call_descriptor: *const CallDescriptor) = Self::construct);

impl CommonOperatorBuilder {
    pub unsafe fn tail_call(this: *mut Self, call_descriptor: *const CallDescriptor) -> *const Operator {
        Zone::make_call_descriptor::<TailCallOperator>(Self::zone(this), call_descriptor) as *const Operator
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TailCallOperator {
    pub base: Operator1<*const CallDescriptor>,
}

impl TailCallOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<*const CallDescriptor>>::destroy_call_descriptor(this as *mut Operator1<*const CallDescriptor>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, call_descriptor: *const CallDescriptor) {
        <Operator1<*const CallDescriptor>>::construct_call_descriptor(
            this as *mut Operator1<*const CallDescriptor>,
            IrOpcodeValue::TailCall as u16,
            flags::bitor::<OperatorProperty, u8>(
                CallDescriptor::properties(call_descriptor),
                OperatorProperty::NoThrow,
            ),
            c"TailCall".as_ptr(),
            CallDescriptor::input_count(call_descriptor)
                .wrapping_add(CallDescriptor::frame_state_count(call_descriptor)),
            1,
            1,
            0,
            0,
            1,
            call_descriptor,
        );
        (*this).base.base.vptr = rt::table!(TAIL_CALL_OPERATOR_VTABLE);
    }

    #[inline]
    pub unsafe fn print_parameter(this: *const Self, os: *mut ostream, verbose: PrintVerbosity) {
        print_str(
            print_call_descriptor(
                print_str(os, c"[".as_ptr()),
                *<Operator1<*const CallDescriptor>>::parameter(this as *const Operator1<*const CallDescriptor>),
            ),
            c"]".as_ptr(),
        );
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
    type_info: std::ptr::null(),
    slots: TailCallOperatorVtable {
        destroy: TailCallOperator::destroy,
        delete: |p0| unsafe {
            TailCallOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TailCallOperator>());
        },
        equals: |p0, p1| unsafe {
            <Operator1<*const CallDescriptor>>::equals_call_descriptor(
                p0 as *const Operator1<*const CallDescriptor>,
                p1,
            )
        },
        hash_code: |p0| unsafe {
            <Operator1<*const CallDescriptor>>::hash_code_call_descriptor(p0 as *const Operator1<*const CallDescriptor>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            <Operator1<*const CallDescriptor>>::print_to_impl_call_descriptor(
                p0 as *const Operator1<*const CallDescriptor>,
                p1,
                PrintVerbosity::from_raw(p2),
            )
        },
        print_parameter: |p0, p1, p2| unsafe {
            TailCallOperator::print_parameter(p0, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

rt::forward!(TailCallOperator as ConstructWithCallDescriptor: construct(this: *mut Self, call_descriptor: *const CallDescriptor) = Self::construct);

impl CommonOperatorBuilder {
    pub unsafe fn projection(this: *mut Self, index: usize) -> *const Operator {
        match index {
            0 => return &raw const (*(*this).cache).projection0_operator.base.base,
            1 => return &raw const (*(*this).cache).projection1_operator.base.base,
            _ => {}
        }
        // Uncached.
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<usize, OpEqualTo<usize>, OpHash<usize>>(
            Self::zone(this),
            IrOpcodeValue::Projection as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Pure),
            c"Projection".as_ptr(),
            1,
            0,
            1,
            1,
            0,
            0,
            index,
        ) as *const Operator
    }

    /// Constructs a new merge or phi operator with the same opcode as {op}, but
    /// with {size} inputs.
    pub unsafe fn resize_merge_or_phi(this: *mut Self, op: *const Operator, size: i32) -> *const Operator {
        if Operator::opcode(op) as i32 == IrOpcodeValue::Phi as i32 {
            Self::phi(this, phi_representation_of(op), size)
        } else if Operator::opcode(op) as i32 == IrOpcodeValue::EffectPhi as i32 {
            Self::effect_phi(this, size)
        } else if Operator::opcode(op) as i32 == IrOpcodeValue::Merge as i32 {
            Self::merge(this, size)
        } else if Operator::opcode(op) as i32 == IrOpcodeValue::Loop as i32 {
            Self::loop_(this, size, &FeedbackSource::new())
        } else {
            unreachable!()
        }
    }

    /// Constructs function info for frame state construction.
    pub unsafe fn create_frame_state_function_info(
        this: *mut Self,
        type_: FrameStateType,
        parameter_count: u16,
        max_arguments: u16,
        local_count: i32,
        shared_info: Handle<SharedFunctionInfo>,
        bytecode_array: Handle<BytecodeArray>,
    ) -> *const FrameStateFunctionInfo {
        Zone::make::<FrameStateFunctionInfo>(
            Self::zone(this),
            FrameStateFunctionInfo::new(
                type_,
                parameter_count,
                max_arguments,
                local_count,
                shared_info,
                MaybeHandle::<BytecodeArray>::from_handle::<BytecodeArray>(bytecode_array),
                0,
                u32::MAX,
            ),
        )
    }

    pub unsafe fn create_js_to_wasm_frame_state_function_info(
        this: *mut Self,
        type_: FrameStateType,
        parameter_count: u16,
        local_count: i32,
        shared_info: Handle<SharedFunctionInfo>,
        signature: *const CanonicalSig,
    ) -> *const FrameStateFunctionInfo {
        Zone::make::<JSToWasmFrameStateFunctionInfo>(
            Self::zone(this),
            JSToWasmFrameStateFunctionInfo::new(type_, parameter_count, local_count, shared_info, signature),
        ) as *const FrameStateFunctionInfo
    }

    pub unsafe fn dead_value(this: *mut Self, rep: MachineRepresentation, value_input_count: i32) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<MachineRepresentation, OpEqualTo<MachineRepresentation>, OpHash<MachineRepresentation>>(
            Self::zone(this),
            IrOpcodeValue::DeadValue as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::Pure),
            c"DeadValue".as_ptr(),
            value_input_count as usize,
            0,
            0,
            1,
            0,
            0,
            rep,
        ) as *const Operator
    }
}

pub unsafe fn frame_state_info_of(op: *const Operator) -> *const FrameStateInfo {
    op_parameter::<FrameStateInfo, OpEqualTo<FrameStateInfo>, OpHash<FrameStateInfo>>(op)
}
