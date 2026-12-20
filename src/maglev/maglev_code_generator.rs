// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-code-generator.cc, src/maglev/maglev-code-generator.h

use crate::builtin_definitions::builtin;
use crate::include::v8_callbacks::JitCodeEventCodeType;
use crate::include::v8_maybe::Destroy;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::array::array;
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{HashConstIteratorHeapObject, ne_hash_const_iterator};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, ne, reverse_iterator};
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::ranges::{eq_iterator, transform_view, transform_view_iterator};
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_144_VALUE, SOURCE_LOCATION_IMPL_151_VALUE, SOURCE_LOCATION_IMPL_253_VALUE,
    SOURCE_LOCATION_IMPL_324_VALUE, SOURCE_LOCATION_IMPL_343_VALUE, SOURCE_LOCATION_IMPL_360_VALUE,
    SOURCE_LOCATION_IMPL_394_VALUE, SOURCE_LOCATION_IMPL_433_VALUE, SOURCE_LOCATION_IMPL_437_VALUE,
    SOURCE_LOCATION_IMPL_444_VALUE, SOURCE_LOCATION_IMPL_46_VALUE, SOURCE_LOCATION_IMPL_512_VALUE,
    SOURCE_LOCATION_IMPL_561_VALUE, SOURCE_LOCATION_IMPL_578_VALUE, SOURCE_LOCATION_IMPL_598_VALUE,
    SOURCE_LOCATION_IMPL_616_VALUE, SOURCE_LOCATION_IMPL_633_VALUE, SOURCE_LOCATION_IMPL_675_VALUE,
    SOURCE_LOCATION_IMPL_695_VALUE, SOURCE_LOCATION_IMPL_742_VALUE, SOURCE_LOCATION_IMPL_798_VALUE,
    SOURCE_LOCATION_IMPL_846_VALUE, SOURCE_LOCATION_IMPL_868_VALUE, source_location, source_location_impl,
};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::unordered_set::UnorderedSetEqualToHeapObject;
use crate::lib::utility::{AssignMove, exchange_move, pair};
use crate::lib::vector::{VectorI32PairValueNode, vector};
use crate::src::base::hashmap::DefaultAllocationPolicy;
use crate::src::base::iterator::reversed;
use crate::src::base::lazy_instance::Construct;
use crate::src::base::logging::{check, cmp_eq_impl_9, cmp_eq_impl_i32_lhs, unreachable, v8_fatal};
use crate::src::base::pointer_with_payload::RegisterState;
use crate::src::base::small_vector::{SmallVector, SmallVectorZoneAllocator};
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::base::vector::{ConstVector, vector_of_2};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::assembler::AssemblerBase;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::compiler::OptimizedCompilationJob;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::maglev_safepoint_table::MaglevSafepointTableBuilder;
use crate::src::codegen::optimized_compilation_info::InlinedFunctionHolder;
use crate::src::codegen::register_base::{New, RegisterBase, print_register};
use crate::src::codegen::reglist_base::{Clear, RegListBase, RegListBaseIterator};
use crate::src::codegen::safepoint_table_base::SafepointTableBuilderBase;
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::STACK_SAVED_SAVED_FP_SIZE;
use crate::src::codegen::source_position::{InliningPosition, SourcePosition};
use crate::src::codegen::source_position_table::{RecordingMode, SourcePositionTableBuilder};
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{RETURN_REGISTER0, Register, XMMRegister};
use crate::src::common::globals::{DeoptimizeKind, INVALID_DISPATCH_HANDLE_STATIC, SYSTEM_POINTER_SIZE};
use crate::src::compiler::backend::instruction::{AllocatedOperand, InstructionOperand, print_instruction_operand};
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessState;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::{BytecodeArrayRef, HeapObjectRef, SharedFunctionInfoRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::copies::base::small_vector::{INLINE_SIZE_1, INLINE_SIZE_16, INLINE_SIZE_32, INLINE_SIZE_8};
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, always_preserve_deopt_reason};
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::deoptimizer::frame_translation_builder::FrameTranslationBuilder;
use crate::src::execution::frame_constants::StandardFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::handles::maybe_handles::{MaybeHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::CodeBuilder;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::memory_pool::ConstructMove;
use crate::src::interpreter::bytecode_register;
use crate::src::logging::log::V8FileLogger;
use crate::src::maglev::maglev_assembler;
use crate::src::maglev::maglev_assembler::{MaglevAssembler, StackSlot, TemporaryRegisterScopeBase};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_gen_state::{
    DeferredCodeInfo, MaglevCodeGenState, to_double_register, to_register, to_register_input, to_register_t_register,
    to_register_t_xmm_register,
};
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, PrintNode, print_print_node};
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, GraphProcessor, ProcessResult, ProcessWithState, ProcessingState,
};
use crate::src::maglev::maglev_interpreter_frame_state::{
    CompactInterpreterFrameState, MergePointInterpreterFrameState, MergePointRegisterState,
};
use crate::src::maglev::maglev_ir::{
    ArgumentsElements, BasicBlockRef, BranchControlNode, BranchIfFloat64Compare, BranchIfFloat64IsHole,
    BranchIfFloat64IsUndefinedOrHole, BranchIfFloat64ToBooleanTrue, BranchIfHoleyFloat64ToBooleanTrue,
    BranchIfInt32BitwiseAndNonZero, BranchIfInt32Compare, BranchIfInt32ToBooleanTrue, BranchIfIntPtrToBooleanTrue,
    BranchIfJSReceiver, BranchIfReferenceEqual, BranchIfRootConstant, BranchIfSmi, BranchIfToBooleanTrue,
    BranchIfTypedArrayBounds, BranchIfUint32Compare, BranchIfUndefinedOrNull, BranchIfUndetectable,
    BuiltinContinuationDeoptFrame, ConstructInvokeStubDeoptFrame, DeoptFrame, DeoptInfo, EagerDeoptInfo,
    ExceptionHandlerInfo, Field, Float64Constant, ForEachSlotIterationMode, FrameType, HoleyFloat64Constant,
    InlinedAllocation, InlinedArgumentsDeoptFrame, Input, InterpretedDeoptFrame, LazyDeoptInfo, Node, NodeBase,
    NodeBaseInputsClosure, ObjectType, Opcode, Phi, StoreFixedDoubleArrayElementT, Switch, UnconditionalControlNode,
    ValueNode, ValueRepresentation, VirtualObject, VirtualObjectAncestors, VirtualObjectList, is_constant_node,
    is_zero_extended_representation,
};
use crate::src::maglev::maglev_regalloc_data::{RegisterMerge, load_merge_state_value_node};
use crate::src::maglev::maglev_regalloc_node_info::{InputLocation, RegallocNodeInfo, RegallocValueNodeInfo, ValueLocation};
use crate::src::maglev::x64::maglev_assembler_x64::TemporaryRegisterScope;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::deoptimization_data::{DeoptimizationData, DeoptimizationLiteralArray, FrameCount};
use crate::src::objects::fixed_array::{DEFAULT_MODE, ProtectedFixedArray, TaggedArrayBaseProtectedFixedArray};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::pod_array::{PodArrayBase, TrustedPodArray};
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfoWrapper};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::Union;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::identity_map::IdentityMap;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, flat_hash_map};
use crate::third_party::abseil_cpp::absl::container::internal::common::{node_handle, node_handle_base};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    RawHashMapI32, RawHashMapI32_2, raw_hash_map,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    POf, RawHashSetIteratorI32FlatHashMapPolicyGapMoveTargets, RawHashSetIteratorI32FlatHashMapPolicyGapMoveTargets_2,
    RawHashSetIteratorI32FlatHashMapPolicyGapMoveTargets_3, raw_hash_set_2, raw_hash_set_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCodeGenerator {
    pub local_isolate: *mut LocalIsolate,
    pub safepoint_table_builder: MaglevSafepointTableBuilder,
    pub frame_translation_builder: FrameTranslationBuilder,
    pub source_position_table_builder: SourcePositionTableBuilder,
    pub code_gen_state: MaglevCodeGenState,
    pub masm: MaglevAssembler,
    pub graph: *mut Graph,
    pub protected_deopt_literals: IdentityMap<i32, DefaultAllocationPolicy>,
    pub deopt_literals: IdentityMap<i32, DefaultAllocationPolicy>,
    pub protected_deopt_literals_vector: ZoneVector<Handle<TrustedObject>>,
    pub deopt_literals_vector: ZoneVector<Handle<Object>>,
    pub deopt_exit_start_offset: i32,
    pub handler_table_offset: i32,
    pub inlined_function_count: i32,
    pub code_gen_succeeded: bool,
    pub deopt_data: Handle<DeoptimizationData>,
    pub code: MaybeHandle<Code>,
    pub retained_maps: SmallVector<Handle<Map>, 8>,
    pub is_context_specialized: bool,
    pub zone: *mut Zone,
}

impl MaglevCodeGenerator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <SmallVector<Handle<Map>, 8>>::destroy(&raw mut (*this).retained_maps);
        IdentityMap::<i32, DefaultAllocationPolicy>::destroy(&raw mut (*this).deopt_literals);
        IdentityMap::<i32, DefaultAllocationPolicy>::destroy(&raw mut (*this).protected_deopt_literals);
        MaglevAssembler::destroy(&raw mut (*this).masm);
        MaglevCodeGenState::destroy(&raw mut (*this).code_gen_state);
    }
}

rt::forward!(MaglevCodeGenerator as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl MaglevCodeGenerator {
    #[inline]
    pub unsafe fn retained_maps(this: *const Self) -> ConstVector<Handle<Map>> {
        vector_of_2::<
            *const SmallVector<Handle<Map>, 8>,
            ConstVector<Handle<Map>>,
            *const Handle<Map>,
            SmallVector<Handle<Map>, 8>,
        >(&raw const (*this).retained_maps)
    }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut Graph { (*this).graph }

    #[inline]
    pub unsafe fn stack_slot_count(this: *const Self) -> i32 {
        MaglevCodeGenState::stack_slots(&raw const (*this).code_gen_state)
    }

    #[inline]
    pub unsafe fn stack_slot_count_with_fixed_frame(this: *const Self) -> i32 {
        Self::stack_slot_count(this).wrapping_add(StandardFrameConstants::FIXED_SLOT_COUNT)
    }

    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> u16 {
        MaglevCodeGenState::parameter_count(&raw const (*this).code_gen_state)
    }

    #[inline]
    pub unsafe fn masm(this: *mut Self) -> *mut MaglevAssembler { &raw mut (*this).masm }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterTHelperRegister {
    pub _empty: u8,
}

impl RegisterTHelperRegister {
    pub const ALLOCATABLE_REGISTERS: RegListBase<Register> =
        RegListBase::<Register> { regs: 39887, _of: std::marker::PhantomData };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterTHelperXMMRegister {
    pub _empty: u8,
}

impl RegisterTHelperXMMRegister {
    pub const ALLOCATABLE_REGISTERS: RegListBase<XMMRegister> =
        RegListBase::<XMMRegister> { regs: 32767, _of: std::marker::PhantomData };
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NeedsDecompression {
    DoesNotNeedDecompression,
    NeedsDecompression,
}

/// The ParallelMoveResolver is used to resolve multiple moves between registers
/// and stack slots that are intended to happen, semantically, in parallel. It
/// finds chains of moves that would clobber each other, and emits them in a non
/// clobbering order; it also detects cycles of moves and breaks them by moving
/// to a temporary.
///
/// For example, given the moves:
///
///     r1 -> r2
///     r2 -> r3
///     r3 -> r4
///     r4 -> r1
///     r4 -> r5
///
/// These can be represented as a move graph
///
///     r2 → r3
///     ↑     ↓
///     r1 ← r4 → r5
///
/// and safely emitted (breaking the cycle with a temporary) as
///
///     r1 -> tmp
///     r4 -> r1
///     r4 -> r5
///     r3 -> r4
///     r2 -> r3
///    tmp -> r2
///
/// It additionally keeps track of materialising moves, which don't have a stack
/// slot but rather materialise a value from, e.g., a constant. These can safely
/// be emitted at the end, once all the parallel moves are done.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelMoveResolver<RegisterT, const DECOMPRESS_IF_NEEDED: bool, T = GapMoveTargets<RegisterT>> {
    pub masm: *mut MaglevAssembler,
    pub scratch: RegisterT,
    // Keep moves to/from registers and stack slots separate -- there are a fixed
    // number of registers but an infinite number of stack slots, so the register
    // moves can be kept in a fixed size array while the stack slot moves need a
    // map.
    /// moves_from_register[source] = target.
    pub moves_from_register: array<T, 16>,
    /// TODO(victorgomes): Use MaglevAssembler::StackSlot instead of int32_t.
    /// moves_from_stack_slot[source] = target.
    pub moves_from_stack_slot: flat_hash_map<
        i32,
        T,
        Hash<i32>,
        equal_to<i32>,
        allocator<pair<i32, T>>,
        raw_hash_set_2<FlatHashMapPolicy<i32, T>>,
    >,
    /// materializing_register_moves[target] = node.
    pub materializing_register_moves: array<*mut ValueNode, 16>,
    /// materializing_stack_slot_moves = {(node,target), ... }.
    pub materializing_stack_slot_moves: VectorI32PairValueNode,
    pub scratch_has_cycle_start: bool,
}

impl<RegisterT: Copy, const DECOMPRESS_IF_NEEDED: bool, T: Copy>
    ParallelMoveResolver<RegisterT, DECOMPRESS_IF_NEEDED, T>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: rt::Destroy,
        raw_hash_set_2<FlatHashMapPolicy<i32, T>>: POf,
    {
        VectorI32PairValueNode::destroy(&raw mut (*this).materializing_stack_slot_moves);
        flat_hash_map::<
            i32,
            T,
            Hash<i32>,
            equal_to<i32>,
            allocator<pair<i32, T>>,
            raw_hash_set_2<FlatHashMapPolicy<i32, T>>,
        >::destroy_2(&raw mut (*this).moves_from_stack_slot);
        array::<T, 16>::destroy(&raw mut (*this).moves_from_register);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, masm: *mut MaglevAssembler)
    where
        RegisterT: New,
        T: Construct,
    {
        (*this).masm = masm;
        (*this).scratch = RegisterBase::<RegisterT>::no_reg();
        rt::construct_array(
            &raw mut (*this).moves_from_register.__elems as *mut T,
            rt::len(&raw const (*this).moves_from_register.__elems),
            |e_1| <T as Construct>::construct(e_1),
        );
        (*this).moves_from_stack_slot = flat_hash_map::<
            i32,
            T,
            Hash<i32>,
            equal_to<i32>,
            allocator<pair<i32, T>>,
            raw_hash_set_2<FlatHashMapPolicy<i32, T>>,
        >::new();
        (*this).materializing_register_moves =
            array::<*mut ValueNode, 16> { __elems: [std::ptr::null_mut::<ValueNode>(); 16] };
        (*this).materializing_stack_slot_moves = VectorI32PairValueNode::new();
        (*this).scratch_has_cycle_start = false;
    }

    #[inline]
    pub unsafe fn record_move(
        this: *mut Self,
        source_node: *mut ValueNode,
        source: InstructionOperand,
        target: AllocatedOperand,
        target_needs_to_be_decompressed: bool,
    ) where
        Self: RecordMoveToRegister<RegisterT> + RecordMoveToStackSlot,
        *const InstructionOperand: ToRegisterT<RegisterT>,
    {
        if InstructionOperand::is_any_register(&raw const target.base.base) {
            <Self as RecordMoveToRegister<RegisterT>>::record_move_to_register(
                this,
                source_node,
                source,
                <*const InstructionOperand as ToRegisterT<RegisterT>>::to_register_t(&raw const target.base.base),
                target_needs_to_be_decompressed,
            );
        } else {
            <Self as RecordMoveToStackSlot>::record_move_to_stack_slot(
                this,
                source_node,
                source,
                MaglevAssembler::get_frame_pointer_offset_for_stack_slot((*this).masm, target),
                target_needs_to_be_decompressed,
            );
        }
    }

    #[inline]
    pub unsafe fn pop_targets_i32(ret: *mut T, this: *mut Self, source_slot: i32)
    where
        node_handle<T>: rt::Destroy,
        T: ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()> + Destroy<(), (), (), 0, 0, 0> + Construct,
    {
        let mut handle = rt::room::<node_handle<T>>();
        raw_hash_set_2::<FlatHashMapPolicy<i32, T>>::extract_i32(
            &raw mut handle,
            &raw mut (*this).moves_from_stack_slot.base.base,
            &raw const source_slot,
        );
        let _handle = rt::guard(&raw mut handle);
        if node_handle_base::<T>::empty(&raw const handle.base) {
            <T as Construct>::construct(ret);
            return;
        }
        <T as ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
            ret,
            node_handle::<T>::mapped(&raw const handle),
        );
    }

    /// Emit a single move chain starting at the given source (either a register or
    /// a stack slot). This is a destructive operation on the move graph, and
    /// removes the emitted edges from the graph. Subsequent calls with the same
    /// source should emit no code.
    #[inline]
    pub unsafe fn start_emit_move_chain<SourceT: Copy>(this: *mut Self, source: SourceT)
    where
        T: rt::Destroy + IsEmpty,
        Self: PopTargets<T, SourceT>
            + RecursivelyEmitMoveChainTargets<SourceT, T>
            + Pop<RegisterT>
            + EmitMovesFromSource<RegisterT, T>
            + EmitMovesFromSource<SourceT, T>,
        RegisterT: StartEmitMoveChainValue<DECOMPRESS_IF_NEEDED, SourceT>
            + StartEmitMoveChainValue_2<DECOMPRESS_IF_NEEDED, SourceT>,
    {
        let mut targets = rt::room::<T>();
        <Self as PopTargets<T, SourceT>>::pop_targets(&raw mut targets, this, source);
        let _targets = rt::guard(&raw mut targets);
        if <T as IsEmpty>::is_empty(&raw const targets) {
            return;
        }
        // Start recursively emitting the move chain, with this source as the start
        // of the chain.
        let has_cycle = <Self as RecursivelyEmitMoveChainTargets<SourceT, T>>::recursively_emit_move_chain_targets(
            this,
            source,
            &raw mut targets,
        );
        // Each connected component in the move graph can only have one cycle
        // (proof: each target can only have one incoming edge, so cycles in the
        // graph can only have outgoing edges, so there's no way to connect two
        // cycles). This means that if there's a cycle, the saved value must be the
        // chain start.
        if has_cycle {
            if !(*this).scratch_has_cycle_start {
                <Self as Pop<RegisterT>>::pop(this, (*this).scratch);
                (*this).scratch_has_cycle_start = true;
            }
            <Self as EmitMovesFromSource<RegisterT, T>>::emit_moves_from_source(
                this,
                (*this).scratch,
                &raw mut targets,
            );
            (*this).scratch_has_cycle_start = false;
            AssemblerBase::record_comment(
                Self::masm(this) as *mut AssemblerBase,
                string_view::of(c"--   * End of cycle"),
                SourceLocation::current(source_location {
                    __ptr: <RegisterT as StartEmitMoveChainValue<DECOMPRESS_IF_NEEDED, SourceT>>::value().p(),
                }),
            );
        } else {
            <Self as EmitMovesFromSource<SourceT, T>>::emit_moves_from_source(this, source, &raw mut targets);
            AssemblerBase::record_comment(
                Self::masm(this) as *mut AssemblerBase,
                string_view::of(c"--   * Chain emitted with no cycles"),
                SourceLocation::current(source_location {
                    __ptr: <RegisterT as StartEmitMoveChainValue_2<DECOMPRESS_IF_NEEDED, SourceT>>::value().p(),
                }),
            );
        }
    }

    #[inline]
    pub unsafe fn continue_emit_move_chain_i32(this: *mut Self, chain_start: i32, source: i32) -> bool
    where
        node_handle<T>: rt::Destroy,
        T: rt::Destroy
            + ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>
            + Destroy<(), (), (), 0, 0, 0>
            + Construct
            + IsEmpty,
        RegisterT:
            ContinueEmitMoveChainValue_3<DECOMPRESS_IF_NEEDED> + ContinueEmitMoveChainValue_2<DECOMPRESS_IF_NEEDED>,
        MaglevAssembler: Move<RegisterT>,
        Self: RecursivelyEmitMoveChainTargets<i32, T> + EmitMovesFromSource<i32, T>,
    {
        // If the recursion has returned to the start of the chain, then this must
        // be a cycle.
        if chain_start == source {
            AssemblerBase::record_comment(
                Self::masm(this) as *mut AssemblerBase,
                string_view::of(c"--   * Cycle"),
                SourceLocation::current(source_location {
                    __ptr: <RegisterT as ContinueEmitMoveChainValue_3<DECOMPRESS_IF_NEEDED>>::value().p(),
                }),
            );
            <MaglevAssembler as Move<RegisterT>>::move_(
                Self::masm(this),
                (*this).scratch,
                StackSlot { index: chain_start },
            );
            (*this).scratch_has_cycle_start = true;
            return true;
        }
        let mut targets = rt::room::<T>();
        Self::pop_targets_i32(&raw mut targets, this, source);
        let _targets = rt::guard(&raw mut targets);
        if <T as IsEmpty>::is_empty(&raw const targets) {
            AssemblerBase::record_comment(
                Self::masm(this) as *mut AssemblerBase,
                string_view::of(c"--   * End of chain"),
                SourceLocation::current(source_location {
                    __ptr: <RegisterT as ContinueEmitMoveChainValue_2<DECOMPRESS_IF_NEEDED>>::value().p(),
                }),
            );
            return false;
        }
        let has_cycle = <Self as RecursivelyEmitMoveChainTargets<i32, T>>::recursively_emit_move_chain_targets(
            this,
            chain_start,
            &raw mut targets,
        );
        <Self as EmitMovesFromSource<i32, T>>::emit_moves_from_source(this, source, &raw mut targets);
        has_cycle
    }

    #[inline]
    pub unsafe fn continue_emit_move_chain<ChainStartT: Copy, SourceT: Copy>(
        this: *mut Self,
        chain_start: ChainStartT,
        source: SourceT,
    ) -> bool
    where
        T: rt::Destroy + IsEmpty,
        Self:
            PopTargets<T, SourceT> + RecursivelyEmitMoveChainTargets<ChainStartT, T> + EmitMovesFromSource<SourceT, T>,
        RegisterT: ContinueEmitMoveChainValue<DECOMPRESS_IF_NEEDED, ChainStartT, SourceT>,
    {
        let mut targets = rt::room::<T>();
        <Self as PopTargets<T, SourceT>>::pop_targets(&raw mut targets, this, source);
        let _targets = rt::guard(&raw mut targets);
        if <T as IsEmpty>::is_empty(&raw const targets) {
            AssemblerBase::record_comment(
                Self::masm(this) as *mut AssemblerBase,
                string_view::of(c"--   * End of chain"),
                SourceLocation::current(source_location {
                    __ptr:
                        <RegisterT as ContinueEmitMoveChainValue<DECOMPRESS_IF_NEEDED, ChainStartT, SourceT>>::value()
                            .p(),
                }),
            );
            return false;
        }
        let has_cycle = <Self as RecursivelyEmitMoveChainTargets<ChainStartT, T>>::recursively_emit_move_chain_targets(
            this,
            chain_start,
            &raw mut targets,
        );
        <Self as EmitMovesFromSource<SourceT, T>>::emit_moves_from_source(this, source, &raw mut targets);
        has_cycle
    }

    #[inline]
    pub unsafe fn masm(this: *const Self) -> *mut MaglevAssembler { (*this).masm }
}

/// For the GapMoveTargets::needs_decompression member when decompress_if_needed
/// is false.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyNeedsDecompression<RegisterT> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<RegisterT>,
}

impl<RegisterT: Copy> DummyNeedsDecompression<RegisterT> {
    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn new(p1: NeedsDecompression) -> Self { Self { _empty: 0, _of: std::marker::PhantomData } }
}

/// The targets of moves from a source, i.e. the set of outgoing edges for
/// a node in the move graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapMoveTargets<RegisterT> {
    pub stack_slots: SmallVector<i32, 1>,
    pub registers: RegListBase<RegisterT>,
    pub _of: std::marker::PhantomData<RegisterT>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GapMoveTargetsRegister {
    pub stack_slots: SmallVector<i32, 1>,
    pub registers: RegListBase<Register>,
    /// We only need this field for decompress_if_needed, otherwise use an empty
    /// dummy value.
    pub needs_decompression: NeedsDecompression,
}

impl<RegisterT: Copy> GapMoveTargets<RegisterT> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).stack_slots = rt::zeroed!(SmallVector<i32, 1>);
        <SmallVector<i32, 1>>::construct::<{ INLINE_SIZE_1 }>(&raw mut (*this).stack_slots);
        (*this).registers = RegListBase::<RegisterT>::new();
        _ = DummyNeedsDecompression::<RegisterT>::new(NeedsDecompression::DoesNotNeedDecompression);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        <SmallVector<i32, 1>>::construct_move::<{ INLINE_SIZE_1 }, 4>(
            &raw mut (*this).stack_slots,
            &raw mut (*other).stack_slots,
        );
        (*this).registers = (*other).registers;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <SmallVector<i32, 1>>::assign_move::<4, { INLINE_SIZE_1 }>(
            &raw mut (*this).stack_slots,
            &raw mut (*other).stack_slots,
        );
        (*this).registers = (*other).registers;
        this
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        (*this).registers.is_empty() && <SmallVector<i32, 1>>::empty(&raw const (*this).stack_slots)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <SmallVector<i32, 1>>::destroy(&raw mut (*this).stack_slots); }
}

impl GapMoveTargetsRegister {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).stack_slots = rt::zeroed!(SmallVector<i32, 1>);
        <SmallVector<i32, 1>>::construct::<{ INLINE_SIZE_1 }>(&raw mut (*this).stack_slots);
        (*this).registers = RegListBase::<Register>::new();
        (*this).needs_decompression = NeedsDecompression::DoesNotNeedDecompression;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        <SmallVector<i32, 1>>::construct_move::<{ INLINE_SIZE_1 }, 4>(
            &raw mut (*this).stack_slots,
            &raw mut (*other).stack_slots,
        );
        (*this).registers = (*other).registers;
        (*this).needs_decompression = (*other).needs_decompression;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <SmallVector<i32, 1>>::assign_move::<4, { INLINE_SIZE_1 }>(
            &raw mut (*this).stack_slots,
            &raw mut (*other).stack_slots,
        );
        (*this).registers = (*other).registers;
        (*this).needs_decompression = (*other).needs_decompression;
        this
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        (*this).registers.is_empty() && <SmallVector<i32, 1>>::empty(&raw const (*this).stack_slots)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <SmallVector<i32, 1>>::destroy(&raw mut (*this).stack_slots); }
}

impl<RegisterT: Copy> rt::Destroy for GapMoveTargets<RegisterT> {
    #[inline(always)]
    unsafe fn destroy(this: *mut GapMoveTargets<RegisterT>) { GapMoveTargets::<RegisterT>::destroy(this) }
}

impl rt::Destroy for GapMoveTargetsRegister {
    #[inline(always)]
    unsafe fn destroy(this: *mut GapMoveTargetsRegister) { GapMoveTargetsRegister::destroy(this) }
}

pub const ALLOCATABLE_REGISTERS_T: RegListBase<Register> = RegisterTHelperRegister::ALLOCATABLE_REGISTERS;

pub static ALLOCATABLE_REGISTERS_T_REGISTER_STATIC: rt::Const<RegListBase<Register>> =
    rt::Const::new(ALLOCATABLE_REGISTERS_T);

impl ParallelMoveResolver<XMMRegister, false> {
    pub const ALLOCATABLE_REGISTERS_T: RegListBase<XMMRegister> = RegisterTHelperXMMRegister::ALLOCATABLE_REGISTERS;

    #[inline]
    pub unsafe fn emit_moves(this: *mut Self, scratch: XMMRegister) {
        (*this).scratch = scratch;
        let mut begin = (*ALLOCATABLE_REGISTERS_T_XMM_REGISTER_STATIC.p()).begin();
        let end = (*ALLOCATABLE_REGISTERS_T_XMM_REGISTER_STATIC.p()).end();
        while RegListBaseIterator::<XMMRegister>::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::<XMMRegister>::deref(&raw mut begin);
            Self::start_emit_move_chain::<XMMRegister>(this, reg);
            let materializing_register_move = *array::<*mut ValueNode, 16>::index_mut(
                &raw mut (*this).materializing_register_moves,
                reg.base.code() as usize,
            );
            if !materializing_register_move.is_null() {
                ValueNode::load_to_register_xmm_register(materializing_register_move, (*this).masm, reg);
            }
            RegListBaseIterator::<XMMRegister>::inc(&raw mut begin);
        }
        // Emit stack moves until the move set is empty -- each EmitMoveChain will
        // pop entries off the moves_from_stack_slot map so we can't use a simple
        // iteration here.
        while !raw_hash_set_2::<FlatHashMapPolicy<i32, GapMoveTargets<XMMRegister>>>::empty(
            &raw const (*this).moves_from_stack_slot.base.base,
        ) {
            Self::start_emit_move_chain::<i32>(
                this,
                (*RawHashSetIteratorI32FlatHashMapPolicyGapMoveTargets_3::arrow(&raw_hash_set_2::<
                    FlatHashMapPolicy<i32, GapMoveTargets<XMMRegister>>,
                >::begin_mut::<
                    map_slot_type<i32, GapMoveTargets<XMMRegister>>,
                >(
                    &raw mut (*this).moves_from_stack_slot.base.base,
                )))
                .first,
            );
        }
        let mut begin_2 = VectorI32PairValueNode::begin_mut(&raw mut (*this).materializing_stack_slot_moves);
        let end_2 = VectorI32PairValueNode::end_mut(&raw mut (*this).materializing_stack_slot_moves);
        while !eq_wrap_iter::<pair<i32, *mut ValueNode>>(begin_2, end_2) {
            let pair { first: stack_slot, second: node } = *begin_2.deref();
            ValueNode::load_to_register_xmm_register(node, (*this).masm, (*this).scratch);
            MaglevAssembler::move_xmm_register(Self::masm(this), StackSlot { index: stack_slot }, (*this).scratch);
            __wrap_iter::<*mut pair<i32, *mut ValueNode>>::inc(&raw mut begin_2);
        }
    }

    #[inline]
    pub unsafe fn record_move_to_register(
        this: *mut Self,
        node: *mut ValueNode,
        source: InstructionOperand,
        target_reg: XMMRegister,
        target_needs_to_be_decompressed: bool,
    ) {
        // There shouldn't have been another move to this register already.
        let targets: *mut GapMoveTargets<XMMRegister> = if InstructionOperand::is_any_register(&raw const source) {
            let source_reg = to_register_t_xmm_register(&raw const source);
            if target_reg.base.eq(source_reg.base) {
                // We should never have a register aliasing case that needs
                // decompression, since this path is only used by exception phis and
                // they have no reg->reg moves.
                return;
            }
            array::<GapMoveTargets<XMMRegister>, 16>::index_mut(
                &raw mut (*this).moves_from_register,
                source_reg.base.code() as usize,
            )
        } else if InstructionOperand::is_any_stack_slot(&raw const source) {
            let source_slot = MaglevAssembler::get_frame_pointer_offset_for_stack_slot(
                (*this).masm,
                AllocatedOperand::cast_instruction_operand(&raw const source),
            );
            RawHashMapI32_2::index_flat_hash_map_policy::<
                i32,
                GapMoveTargets<XMMRegister>,
                RawHashSetIteratorI32FlatHashMapPolicyGapMoveTargets_3,
                (),
            >(&raw mut (*this).moves_from_stack_slot.base, &raw const source_slot)
        } else {
            *array::<*mut ValueNode, 16>::index_mut(
                &raw mut (*this).materializing_register_moves,
                target_reg.base.code() as usize,
            ) = node;
            return;
        };
        RegListBase::<XMMRegister>::set(&raw mut (*targets).registers, target_reg);
    }

    #[inline]
    pub unsafe fn record_move_to_stack_slot(
        this: *mut Self,
        node: *mut ValueNode,
        source: InstructionOperand,
        target_slot: i32,
        target_needs_to_be_decompressed: bool,
    ) {
        // There shouldn't have been another move to this stack slot already.
        let needs_decompression = NeedsDecompression::DoesNotNeedDecompression;
        let targets: *mut GapMoveTargets<XMMRegister> = if InstructionOperand::is_any_register(&raw const source) {
            let source_reg = to_register_t_xmm_register(&raw const source);
            array::<GapMoveTargets<XMMRegister>, 16>::index_mut(
                &raw mut (*this).moves_from_register,
                source_reg.base.code() as usize,
            )
        } else if InstructionOperand::is_any_stack_slot(&raw const source) {
            let source_slot = MaglevAssembler::get_frame_pointer_offset_for_stack_slot(
                (*this).masm,
                AllocatedOperand::cast_instruction_operand(&raw const source),
            );
            if source_slot == target_slot && matches!(needs_decompression, NeedsDecompression::DoesNotNeedDecompression)
            {
                return;
            }
            RawHashMapI32_2::index_flat_hash_map_policy::<
                i32,
                GapMoveTargets<XMMRegister>,
                RawHashSetIteratorI32FlatHashMapPolicyGapMoveTargets_3,
                (),
            >(&raw mut (*this).moves_from_stack_slot.base, &raw const source_slot)
        } else {
            VectorI32PairValueNode::emplace_back::<i32, *mut ValueNode, *mut i32, *mut *mut ValueNode>(
                &raw mut (*this).materializing_stack_slot_moves,
                target_slot,
                node,
            );
            return;
        };
        <SmallVector<i32, 1>>::push_back(&raw mut (*targets).stack_slots, target_slot);
    }

    /// Finds and clears the targets for a given source. In terms of move graph,
    /// this returns and removes all outgoing edges from the source.
    #[inline]
    pub unsafe fn pop_targets(ret: *mut GapMoveTargets<XMMRegister>, this: *mut Self, source_reg: XMMRegister) {
        {
            rt::temp!(t, GapMoveTargets<XMMRegister>);
            exchange_move::<GapMoveTargets<XMMRegister>>(
                ret,
                array::<GapMoveTargets<XMMRegister>, 16>::index_mut(
                    &raw mut (*this).moves_from_register,
                    source_reg.base.code() as usize,
                ),
                {
                    GapMoveTargets::<XMMRegister>::construct(t.p());
                    t.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn continue_emit_move_chain_xmm_register(
        this: *mut Self,
        chain_start: XMMRegister,
        source: XMMRegister,
    ) -> bool {
        // If the recursion has returned to the start of the chain, then this must
        // be a cycle.
        if chain_start.base.eq(source.base) {
            AssemblerBase::record_comment(
                Self::masm(this) as *mut AssemblerBase,
                string_view::of(c"--   * Cycle"),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_512_VALUE.p() }),
            );
            MaglevAssembler::move_xmm_register_xmm_register_xmm_register(
                Self::masm(this),
                (*this).scratch,
                chain_start,
            );
            (*this).scratch_has_cycle_start = true;
            return true;
        }
        let mut targets = rt::room!(GapMoveTargets<XMMRegister>);
        Self::pop_targets(&raw mut targets, this, source);
        let _targets = rt::guard(&raw mut targets);
        if GapMoveTargets::<XMMRegister>::is_empty(&raw const targets) {
            AssemblerBase::record_comment(
                Self::masm(this) as *mut AssemblerBase,
                string_view::of(c"--   * End of chain"),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_151_VALUE.p() }),
            );
            return false;
        }
        let has_cycle = Self::recursively_emit_move_chain_targets::<XMMRegister>(this, chain_start, &raw mut targets);
        Self::emit_moves_from_source(this, source, &raw mut targets);
        has_cycle
    }

    #[inline]
    pub unsafe fn push_xmm_register(this: *mut Self, reg: XMMRegister) {
        MacroAssembler::push_all_xmm_register(
            Self::masm(this) as *mut MacroAssembler,
            RegListBase::<XMMRegister>::from_initializer_list(initializer_list::of(&[reg])),
            STACK_SAVED_SAVED_FP_SIZE,
        );
    }

    #[inline]
    pub unsafe fn pop_xmm_register(this: *mut Self, reg: XMMRegister) {
        MacroAssembler::pop_all_xmm_register(
            Self::masm(this) as *mut MacroAssembler,
            RegListBase::<XMMRegister>::from_initializer_list(initializer_list::of(&[reg])),
            STACK_SAVED_SAVED_FP_SIZE,
        );
    }
}

pub static ALLOCATABLE_REGISTERS_T_XMM_REGISTER_STATIC: rt::Const<RegListBase<XMMRegister>> =
    rt::Const::new(<ParallelMoveResolver<XMMRegister, false>>::ALLOCATABLE_REGISTERS_T);

impl<RegisterT: Copy> ParallelMoveResolver<RegisterT, false> {
    #[inline]
    pub unsafe fn record_move_target_reg(
        this: *mut Self,
        source_node: *mut ValueNode,
        source: InstructionOperand,
        target_reg: RegisterT,
        target_needs_to_be_decompressed: NeedsDecompression,
    ) where
        Self: RecordMoveToRegister<RegisterT>,
    {
        <Self as RecordMoveToRegister<RegisterT>>::record_move_to_register(
            this,
            source_node,
            source,
            target_reg,
            !matches!(target_needs_to_be_decompressed, NeedsDecompression::DoesNotNeedDecompression),
        );
    }

    /// Calls RecursivelyEmitMoveChain for each target of a source. This is used to
    /// share target visiting code between start_emit_move_chain and
    /// ContinueEmitMoveChain.
    #[inline]
    pub unsafe fn recursively_emit_move_chain_targets<ChainStartT: Copy>(
        this: *mut Self,
        chain_start: ChainStartT,
        targets: *mut GapMoveTargets<RegisterT>,
    ) -> bool
    where
        RegisterT: New,
        Self: ContinueEmitMoveChain<ChainStartT, RegisterT> + ContinueEmitMoveChain<ChainStartT, i32>,
        RegListBase<RegisterT>: Clear<RegisterT>,
    {
        let mut has_cycle = false;
        let mut begin = (*targets).registers.begin();
        let end = (*targets).registers.end();
        while RegListBaseIterator::<RegisterT>::ne(&raw mut begin, end) {
            let target = RegListBaseIterator::<RegisterT>::deref(&raw mut begin);
            has_cycle |= <Self as ContinueEmitMoveChain<ChainStartT, RegisterT>>::continue_emit_move_chain(
                this,
                chain_start,
                target,
            );
            RegListBaseIterator::<RegisterT>::inc(&raw mut begin);
        }
        for target_slot in rt::values(
            <SmallVector<i32, 1>>::begin_mut(&raw mut (*targets).stack_slots),
            <SmallVector<i32, 1>>::end_mut(&raw mut (*targets).stack_slots),
        ) {
            has_cycle |= <Self as ContinueEmitMoveChain<ChainStartT, i32>>::continue_emit_move_chain(
                this,
                chain_start,
                target_slot,
            );
        }
        has_cycle
    }

    #[inline]
    pub unsafe fn emit_moves_from_source(
        this: *mut Self,
        source_reg: RegisterT,
        targets: *mut GapMoveTargets<RegisterT>,
    ) where
        RegisterT: New,
        MaglevAssembler: maglev_assembler::Move<RegisterT, RegisterT> + MoveStackSlot<RegisterT>,
        RegListBase<RegisterT>: Clear<RegisterT>,
    {
        let mut begin = (*targets).registers.begin();
        let end = (*targets).registers.end();
        while RegListBaseIterator::<RegisterT>::ne(&raw mut begin, end) {
            let target_reg = RegListBaseIterator::<RegisterT>::deref(&raw mut begin);
            <MaglevAssembler as maglev_assembler::Move<RegisterT, RegisterT>>::move_(
                Self::masm(this),
                target_reg,
                source_reg,
            );
            RegListBaseIterator::<RegisterT>::inc(&raw mut begin);
        }
        for target_slot in rt::values(
            <SmallVector<i32, 1>>::begin_mut(&raw mut (*targets).stack_slots),
            <SmallVector<i32, 1>>::end_mut(&raw mut (*targets).stack_slots),
        ) {
            <MaglevAssembler as MoveStackSlot<RegisterT>>::move_(
                Self::masm(this),
                StackSlot { index: target_slot },
                source_reg,
            );
        }
    }

    #[inline]
    pub unsafe fn emit_moves_from_source_i32(this: *mut Self, source_slot: i32, targets: *mut GapMoveTargets<RegisterT>)
    where
        RegisterT: New,
        RegListBase<RegisterT>: Clear<RegisterT>,
        Self: Push<RegisterT>,
        MaglevAssembler: Move<RegisterT> + maglev_assembler::Move<RegisterT, RegisterT> + MoveStackSlot<RegisterT>,
    {
        // Cache the slot value on a register.
        let register_with_slot_value: RegisterT = if !(*targets).registers.is_empty() {
            // If one of the targets is a register, we can move our value into it and
            // optimize the moves from this stack slot to always be via that register.
            RegListBase::<RegisterT>::pop_first(&raw mut (*targets).registers)
        } else {
            // Otherwise, cache the slot value on the scratch register, clobbering it
            // if necessary.
            if (*this).scratch_has_cycle_start {
                <Self as Push<RegisterT>>::push(this, (*this).scratch);
                (*this).scratch_has_cycle_start = false;
            }
            (*this).scratch
        };
        // Now emit moves from that cached register instead of from the stack slot.
        <MaglevAssembler as Move<RegisterT>>::move_(
            Self::masm(this),
            register_with_slot_value,
            StackSlot { index: source_slot },
        );
        // Decompress after the first move, subsequent moves reuse this register so
        // they're guaranteed to be decompressed.
        Self::emit_moves_from_source(this, register_with_slot_value, targets);
    }
}

impl<const DECOMPRESS_IF_NEEDED: bool, T: Copy> ParallelMoveResolver<Register, DECOMPRESS_IF_NEEDED, T> {
    #[inline]
    pub unsafe fn emit_moves(this: *mut Self, scratch: Register)
    where
        T: rt::Destroy
            + ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>
            + AssignMove
            + Construct
            + IsEmpty
            + Destroy<(), (), (), 0, 0, 0>,
        node_handle<T>: rt::Destroy,
        Self: AllocatableRegistersT
            + RecursivelyEmitMoveChainTargets<Register, T>
            + EmitMovesFromSource<Register, T>
            + RecursivelyEmitMoveChainTargets<i32, T>
            + EmitMovesFromSource<i32, T>,
        Register: StartEmitMoveChainValue<DECOMPRESS_IF_NEEDED, Register>
            + StartEmitMoveChainValue_2<DECOMPRESS_IF_NEEDED, Register>
            + StartEmitMoveChainValue<DECOMPRESS_IF_NEEDED, i32>
            + StartEmitMoveChainValue_2<DECOMPRESS_IF_NEEDED, i32>,
    {
        (*this).scratch = scratch;
        let mut begin = (*<Self as AllocatableRegistersT>::value().p()).begin();
        let end = (*<Self as AllocatableRegistersT>::value().p()).end();
        while RegListBaseIterator::<Register>::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::<Register>::deref(&raw mut begin);
            Self::start_emit_move_chain::<Register>(this, reg);
            let materializing_register_move = *array::<*mut ValueNode, 16>::index_mut(
                &raw mut (*this).materializing_register_moves,
                reg.base.code() as usize,
            );
            if !materializing_register_move.is_null() {
                ValueNode::load_to_register(materializing_register_move, (*this).masm, reg);
            }
            RegListBaseIterator::<Register>::inc(&raw mut begin);
        }
        // Emit stack moves until the move set is empty -- each EmitMoveChain will
        // pop entries off the moves_from_stack_slot map so we can't use a simple
        // iteration here.
        while !raw_hash_set_2::<FlatHashMapPolicy<i32, T>>::empty(&raw const (*this).moves_from_stack_slot.base.base) {
            Self::start_emit_move_chain::<i32>(
                this,
                (*raw_hash_set_iterator::<FlatHashMapPolicy<i32, T>, map_slot_type<i32, T>>::arrow(&raw_hash_set_2::<
                    FlatHashMapPolicy<i32, T>,
                >::begin_mut::<
                    map_slot_type<i32, T>,
                >(
                    &raw mut (*this).moves_from_stack_slot.base.base,
                )))
                .first,
            );
        }
        let mut begin_2 = VectorI32PairValueNode::begin_mut(&raw mut (*this).materializing_stack_slot_moves);
        let end_2 = VectorI32PairValueNode::end_mut(&raw mut (*this).materializing_stack_slot_moves);
        while !eq_wrap_iter::<pair<i32, *mut ValueNode>>(begin_2, end_2) {
            let pair { first: stack_slot, second: node } = *begin_2.deref();
            ValueNode::load_to_register(node, (*this).masm, (*this).scratch);
            MaglevAssembler::move_(Self::masm(this), StackSlot { index: stack_slot }, (*this).scratch);
            __wrap_iter::<*mut pair<i32, *mut ValueNode>>::inc(&raw mut begin_2);
        }
    }

    #[inline]
    pub unsafe fn pop_targets(ret: *mut T, this: *mut Self, source_reg: Register)
    where
        T: rt::Destroy + ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()> + AssignMove + Construct,
    {
        {
            rt::temp!(t, T);
            exchange_move::<T>(
                ret,
                array::<T, 16>::index_mut(&raw mut (*this).moves_from_register, source_reg.base.code() as usize),
                {
                    <T as Construct>::construct(t.p());
                    t.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn continue_emit_move_chain_register(this: *mut Self, chain_start: Register, source: Register) -> bool
    where
        T: rt::Destroy
            + ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>
            + AssignMove
            + Construct
            + IsEmpty,
        Register:
            ContinueEmitMoveChainValue_4<DECOMPRESS_IF_NEEDED> + ContinueEmitMoveChainValue_5<DECOMPRESS_IF_NEEDED>,
        Self: RecursivelyEmitMoveChainTargets<Register, T> + EmitMovesFromSource<Register, T>,
    {
        // If the recursion has returned to the start of the chain, then this must
        // be a cycle.
        if chain_start.base.eq(source.base) {
            AssemblerBase::record_comment(
                Self::masm(this) as *mut AssemblerBase,
                string_view::of(c"--   * Cycle"),
                SourceLocation::current(source_location {
                    __ptr: <Register as ContinueEmitMoveChainValue_4<DECOMPRESS_IF_NEEDED>>::value().p(),
                }),
            );
            MaglevAssembler::move_register_register(Self::masm(this), (*this).scratch, chain_start);
            (*this).scratch_has_cycle_start = true;
            return true;
        }
        let mut targets = rt::room::<T>();
        Self::pop_targets(&raw mut targets, this, source);
        let _targets = rt::guard(&raw mut targets);
        if <T as IsEmpty>::is_empty(&raw const targets) {
            AssemblerBase::record_comment(
                Self::masm(this) as *mut AssemblerBase,
                string_view::of(c"--   * End of chain"),
                SourceLocation::current(source_location {
                    __ptr: <Register as ContinueEmitMoveChainValue_5<DECOMPRESS_IF_NEEDED>>::value().p(),
                }),
            );
            return false;
        }
        let has_cycle = <Self as RecursivelyEmitMoveChainTargets<Register, T>>::recursively_emit_move_chain_targets(
            this,
            chain_start,
            &raw mut targets,
        );
        <Self as EmitMovesFromSource<Register, T>>::emit_moves_from_source(this, source, &raw mut targets);
        has_cycle
    }

    #[inline]
    pub unsafe fn push(this: *mut Self, reg: Register) { MaglevAssembler::push::<Register>(Self::masm(this), reg); }

    #[inline]
    pub unsafe fn pop(this: *mut Self, reg: Register) { MaglevAssembler::pop(Self::masm(this), reg); }
}

impl ParallelMoveResolver<Register, false> {
    #[inline]
    pub unsafe fn record_move_to_register(
        this: *mut Self,
        node: *mut ValueNode,
        source: InstructionOperand,
        target_reg: Register,
        target_needs_to_be_decompressed: bool,
    ) {
        // There shouldn't have been another move to this register already.
        let targets: *mut GapMoveTargets<Register> = if InstructionOperand::is_any_register(&raw const source) {
            let source_reg = to_register_t_register(&raw const source);
            if target_reg.base.eq(source_reg.base) {
                // We should never have a register aliasing case that needs
                // decompression, since this path is only used by exception phis and
                // they have no reg->reg moves.
                return;
            }
            array::<GapMoveTargets<Register>, 16>::index_mut(
                &raw mut (*this).moves_from_register,
                source_reg.base.code() as usize,
            )
        } else if InstructionOperand::is_any_stack_slot(&raw const source) {
            let source_slot = MaglevAssembler::get_frame_pointer_offset_for_stack_slot(
                (*this).masm,
                AllocatedOperand::cast_instruction_operand(&raw const source),
            );
            RawHashMapI32::index_flat_hash_map_policy::<
                i32,
                GapMoveTargets<Register>,
                RawHashSetIteratorI32FlatHashMapPolicyGapMoveTargets,
                (),
            >(&raw mut (*this).moves_from_stack_slot.base, &raw const source_slot)
        } else {
            *array::<*mut ValueNode, 16>::index_mut(
                &raw mut (*this).materializing_register_moves,
                target_reg.base.code() as usize,
            ) = node;
            return;
        };
        RegListBase::<Register>::set(&raw mut (*targets).registers, target_reg);
    }

    #[inline]
    pub unsafe fn record_move_to_stack_slot(
        this: *mut Self,
        node: *mut ValueNode,
        source: InstructionOperand,
        target_slot: i32,
        target_needs_to_be_decompressed: bool,
    ) {
        // There shouldn't have been another move to this stack slot already.
        let needs_decompression = NeedsDecompression::DoesNotNeedDecompression;
        let targets: *mut GapMoveTargets<Register> = if InstructionOperand::is_any_register(&raw const source) {
            let source_reg = to_register_t_register(&raw const source);
            array::<GapMoveTargets<Register>, 16>::index_mut(
                &raw mut (*this).moves_from_register,
                source_reg.base.code() as usize,
            )
        } else if InstructionOperand::is_any_stack_slot(&raw const source) {
            let source_slot = MaglevAssembler::get_frame_pointer_offset_for_stack_slot(
                (*this).masm,
                AllocatedOperand::cast_instruction_operand(&raw const source),
            );
            if source_slot == target_slot && matches!(needs_decompression, NeedsDecompression::DoesNotNeedDecompression)
            {
                return;
            }
            RawHashMapI32::index_flat_hash_map_policy::<
                i32,
                GapMoveTargets<Register>,
                RawHashSetIteratorI32FlatHashMapPolicyGapMoveTargets,
                (),
            >(&raw mut (*this).moves_from_stack_slot.base, &raw const source_slot)
        } else {
            VectorI32PairValueNode::emplace_back::<i32, *mut ValueNode, *mut i32, *mut *mut ValueNode>(
                &raw mut (*this).materializing_stack_slot_moves,
                target_slot,
                node,
            );
            return;
        };
        <SmallVector<i32, 1>>::push_back(&raw mut (*targets).stack_slots, target_slot);
    }
}

impl ParallelMoveResolver<Register, true, GapMoveTargetsRegister> {
    #[inline]
    pub unsafe fn record_move_to_register(
        this: *mut Self,
        node: *mut ValueNode,
        source: InstructionOperand,
        target_reg: Register,
        target_needs_to_be_decompressed: bool,
    ) {
        // There shouldn't have been another move to this register already.
        let mut needs_decompression = NeedsDecompression::DoesNotNeedDecompression;
        if target_needs_to_be_decompressed && !ValueNode::decompresses_tagged_result(node) {
            needs_decompression = NeedsDecompression::NeedsDecompression;
        }
        let targets: *mut GapMoveTargetsRegister = if InstructionOperand::is_any_register(&raw const source) {
            let source_reg = to_register_t_register(&raw const source);
            if target_reg.base.eq(source_reg.base) {
                // We should never have a register aliasing case that needs
                // decompression, since this path is only used by exception phis and
                // they have no reg->reg moves.
                return;
            }
            array::<GapMoveTargetsRegister, 16>::index_mut(
                &raw mut (*this).moves_from_register,
                source_reg.base.code() as usize,
            )
        } else if InstructionOperand::is_any_stack_slot(&raw const source) {
            let source_slot = MaglevAssembler::get_frame_pointer_offset_for_stack_slot(
                (*this).masm,
                AllocatedOperand::cast_instruction_operand(&raw const source),
            );
            raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargetsRegister>>>::index_flat_hash_map_policy::<
                i32,
                GapMoveTargetsRegister,
                RawHashSetIteratorI32FlatHashMapPolicyGapMoveTargets_2,
                (),
            >(&raw mut (*this).moves_from_stack_slot.base, &raw const source_slot)
        } else {
            if matches!(needs_decompression, NeedsDecompression::NeedsDecompression) {
                ValueNode::set_tagged_result_needs_decompress(node);
            }
            *array::<*mut ValueNode, 16>::index_mut(
                &raw mut (*this).materializing_register_moves,
                target_reg.base.code() as usize,
            ) = node;
            return;
        };
        RegListBase::<Register>::set(&raw mut (*targets).registers, target_reg);
        if matches!(needs_decompression, NeedsDecompression::NeedsDecompression) {
            (*targets).needs_decompression = NeedsDecompression::NeedsDecompression;
        }
    }

    #[inline]
    pub unsafe fn record_move_to_stack_slot(
        this: *mut Self,
        node: *mut ValueNode,
        source: InstructionOperand,
        target_slot: i32,
        target_needs_to_be_decompressed: bool,
    ) {
        // There shouldn't have been another move to this stack slot already.
        let mut needs_decompression = NeedsDecompression::DoesNotNeedDecompression;
        if target_needs_to_be_decompressed && !ValueNode::decompresses_tagged_result(node) {
            needs_decompression = NeedsDecompression::NeedsDecompression;
        }
        let targets: *mut GapMoveTargetsRegister = if InstructionOperand::is_any_register(&raw const source) {
            let source_reg = to_register_t_register(&raw const source);
            array::<GapMoveTargetsRegister, 16>::index_mut(
                &raw mut (*this).moves_from_register,
                source_reg.base.code() as usize,
            )
        } else if InstructionOperand::is_any_stack_slot(&raw const source) {
            let source_slot = MaglevAssembler::get_frame_pointer_offset_for_stack_slot(
                (*this).masm,
                AllocatedOperand::cast_instruction_operand(&raw const source),
            );
            if source_slot == target_slot && matches!(needs_decompression, NeedsDecompression::DoesNotNeedDecompression)
            {
                return;
            }
            raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargetsRegister>>>::index_flat_hash_map_policy::<
                i32,
                GapMoveTargetsRegister,
                RawHashSetIteratorI32FlatHashMapPolicyGapMoveTargets_2,
                (),
            >(&raw mut (*this).moves_from_stack_slot.base, &raw const source_slot)
        } else {
            if matches!(needs_decompression, NeedsDecompression::NeedsDecompression) {
                ValueNode::set_tagged_result_needs_decompress(node);
            }
            VectorI32PairValueNode::emplace_back::<i32, *mut ValueNode, *mut i32, *mut *mut ValueNode>(
                &raw mut (*this).materializing_stack_slot_moves,
                target_slot,
                node,
            );
            return;
        };
        <SmallVector<i32, 1>>::push_back(&raw mut (*targets).stack_slots, target_slot);
        if matches!(needs_decompression, NeedsDecompression::NeedsDecompression) {
            (*targets).needs_decompression = NeedsDecompression::NeedsDecompression;
        }
    }

    #[inline]
    pub unsafe fn emit_moves_from_source(this: *mut Self, source_reg: Register, targets: *mut GapMoveTargetsRegister) {
        // The decompress_if_needed clause is redundant with the if-constexpr above,
        // but otherwise this code cannot be compiled by compilers not yet
        // implementing CWG2518.
        if matches!((*targets).needs_decompression, NeedsDecompression::NeedsDecompression) {
            MacroAssembler::decompress_tagged_register(Self::masm(this) as *mut MacroAssembler, source_reg, source_reg);
        }
        let mut begin = (*targets).registers.begin();
        let end = (*targets).registers.end();
        while RegListBaseIterator::<Register>::ne(&raw mut begin, end) {
            let target_reg = RegListBaseIterator::<Register>::deref(&raw mut begin);
            MaglevAssembler::move_register_register(Self::masm(this), target_reg, source_reg);
            RegListBaseIterator::<Register>::inc(&raw mut begin);
        }
        for target_slot in rt::values(
            <SmallVector<i32, 1>>::begin_mut(&raw mut (*targets).stack_slots),
            <SmallVector<i32, 1>>::end_mut(&raw mut (*targets).stack_slots),
        ) {
            MaglevAssembler::move_(Self::masm(this), StackSlot { index: target_slot }, source_reg);
        }
    }

    #[inline]
    pub unsafe fn emit_moves_from_source_i32(this: *mut Self, source_slot: i32, targets: *mut GapMoveTargetsRegister) {
        // Cache the slot value on a register.
        let register_with_slot_value: Register = if !(*targets).registers.is_empty() {
            // If one of the targets is a register, we can move our value into it and
            // optimize the moves from this stack slot to always be via that register.
            RegListBase::<Register>::pop_first(&raw mut (*targets).registers)
        } else {
            // Otherwise, cache the slot value on the scratch register, clobbering it
            // if necessary.
            if (*this).scratch_has_cycle_start {
                Self::push(this, (*this).scratch);
                (*this).scratch_has_cycle_start = false;
            }
            (*this).scratch
        };
        // Now emit moves from that cached register instead of from the stack slot.
        MaglevAssembler::move_register(Self::masm(this), register_with_slot_value, StackSlot { index: source_slot });
        // Decompress after the first move, subsequent moves reuse this register so
        // they're guaranteed to be decompressed.
        // The decompress_if_needed clause is redundant with the if-constexpr above,
        // but otherwise this code cannot be compiled by compilers not yet
        // implementing CWG2518.
        if matches!((*targets).needs_decompression, NeedsDecompression::NeedsDecompression) {
            MacroAssembler::decompress_tagged_register(
                Self::masm(this) as *mut MacroAssembler,
                register_with_slot_value,
                register_with_slot_value,
            );
            (*targets).needs_decompression = NeedsDecompression::DoesNotNeedDecompression;
        }
        Self::emit_moves_from_source(this, register_with_slot_value, targets);
    }

    #[inline]
    pub unsafe fn recursively_emit_move_chain_targets<ChainStartT: Copy>(
        this: *mut Self,
        chain_start: ChainStartT,
        targets: *mut GapMoveTargetsRegister,
    ) -> bool
    where
        Self: ContinueEmitMoveChain<ChainStartT, Register> + ContinueEmitMoveChain<ChainStartT, i32>,
    {
        let mut has_cycle = false;
        let mut begin = (*targets).registers.begin();
        let end = (*targets).registers.end();
        while RegListBaseIterator::<Register>::ne(&raw mut begin, end) {
            let target = RegListBaseIterator::<Register>::deref(&raw mut begin);
            has_cycle |= <Self as ContinueEmitMoveChain<ChainStartT, Register>>::continue_emit_move_chain(
                this,
                chain_start,
                target,
            );
            RegListBaseIterator::<Register>::inc(&raw mut begin);
        }
        for target_slot in rt::values(
            <SmallVector<i32, 1>>::begin_mut(&raw mut (*targets).stack_slots),
            <SmallVector<i32, 1>>::end_mut(&raw mut (*targets).stack_slots),
        ) {
            has_cycle |= <Self as ContinueEmitMoveChain<ChainStartT, i32>>::continue_emit_move_chain(
                this,
                chain_start,
                target_slot,
            );
        }
        has_cycle
    }
}

impl<RegisterT: Copy, const DECOMPRESS_IF_NEEDED: bool, T: Copy> rt::Destroy
    for ParallelMoveResolver<RegisterT, DECOMPRESS_IF_NEEDED, T>
where
    T: rt::Destroy,
    raw_hash_set_2<FlatHashMapPolicy<i32, T>>: POf,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut ParallelMoveResolver<RegisterT, DECOMPRESS_IF_NEEDED, T>) {
        ParallelMoveResolver::<RegisterT, DECOMPRESS_IF_NEEDED, T>::destroy(this)
    }
}

rt::forward!(ParallelMoveResolver<Register, false> as AllocatableRegistersT: value() -> &'static rt::Const<RegListBase<Register>> = &ALLOCATABLE_REGISTERS_T_REGISTER_STATIC);
rt::forward!(ParallelMoveResolver<Register, true, GapMoveTargetsRegister> as AllocatableRegistersT: value() -> &'static rt::Const<RegListBase<Register>> = &ALLOCATABLE_REGISTERS_T_REGISTER_STATIC);

pub trait ToRegisterT<RegisterT>: Sized {
    unsafe fn to_register_t(operand: *const InstructionOperand) -> RegisterT;
}

pub trait RecordMoveToRegister<RegisterT>: Sized {
    unsafe fn record_move_to_register(
        this: *mut Self,
        node: *mut ValueNode,
        source: InstructionOperand,
        target_reg: RegisterT,
        target_needs_to_be_decompressed: bool,
    );
}

pub trait RecordMoveToStackSlot: Sized {
    unsafe fn record_move_to_stack_slot(
        this: *mut Self,
        node: *mut ValueNode,
        source: InstructionOperand,
        target_slot: i32,
        target_needs_to_be_decompressed: bool,
    );
}

pub trait AllocatableRegistersT: Sized {
    unsafe fn value() -> &'static rt::Const<RegListBase<Register>>;
}

impl<RegisterT: Copy> Destroy<(), (), (), 0, 0, 0> for GapMoveTargets<RegisterT> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { GapMoveTargets::<RegisterT>::destroy(this) }
}

rt::forward!(GapMoveTargetsRegister as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl<RegisterT: Copy> Construct for GapMoveTargets<RegisterT> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { GapMoveTargets::<RegisterT>::construct(this) }
}

rt::forward!(GapMoveTargetsRegister as Construct: construct(this: *mut Self) = Self::construct);

impl<RegisterT: Copy> ConstructMove<*mut GapMoveTargets<RegisterT>, 0, (), (), (), (), (), (), (), (), (), ()>
    for GapMoveTargets<RegisterT>
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        GapMoveTargets::<RegisterT>::construct_move(this, other)
    }
}

rt::forward!(GapMoveTargetsRegister as ConstructMove<*mut GapMoveTargetsRegister, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);

impl<RegisterT: Copy> AssignMove for GapMoveTargets<RegisterT> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        GapMoveTargets::<RegisterT>::assign_move(this, other)
    }
}

rt::forward!(GapMoveTargetsRegister as AssignMove: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);

impl<RegisterT: Copy> IsEmpty for GapMoveTargets<RegisterT> {
    #[inline(always)]
    unsafe fn is_empty(this: *const Self) -> bool { GapMoveTargets::<RegisterT>::is_empty(this) }
}

rt::forward!(GapMoveTargetsRegister as IsEmpty: is_empty(this: *const Self) -> bool = Self::is_empty);
rt::forward!(ParallelMoveResolver<Register, false> as RecordMoveToRegister<Register>: record_move_to_register(this: *mut Self, node: *mut ValueNode, source: InstructionOperand, target_reg: Register, target_needs_to_be_decompressed: bool) = <ParallelMoveResolver<Register, false>>::record_move_to_register);
rt::forward!(ParallelMoveResolver<Register, true, GapMoveTargetsRegister> as RecordMoveToRegister<Register>: record_move_to_register(this: *mut Self, node: *mut ValueNode, source: InstructionOperand, target_reg: Register, target_needs_to_be_decompressed: bool) = ParallelMoveResolver::<Register, true, GapMoveTargetsRegister>::record_move_to_register);
rt::forward!(ParallelMoveResolver<XMMRegister, false> as RecordMoveToRegister<XMMRegister>: record_move_to_register(this: *mut Self, node: *mut ValueNode, source: InstructionOperand, target_reg: XMMRegister, target_needs_to_be_decompressed: bool) = <ParallelMoveResolver<XMMRegister, false>>::record_move_to_register);
rt::forward!(ParallelMoveResolver<Register, false> as RecordMoveToStackSlot: record_move_to_stack_slot(this: *mut Self, node: *mut ValueNode, source: InstructionOperand, target_slot: i32, target_needs_to_be_decompressed: bool) = <ParallelMoveResolver<Register, false>>::record_move_to_stack_slot);
rt::forward!(ParallelMoveResolver<Register, true, GapMoveTargetsRegister> as RecordMoveToStackSlot: record_move_to_stack_slot(this: *mut Self, node: *mut ValueNode, source: InstructionOperand, target_slot: i32, target_needs_to_be_decompressed: bool) = ParallelMoveResolver::<Register, true, GapMoveTargetsRegister>::record_move_to_stack_slot);
rt::forward!(ParallelMoveResolver<XMMRegister, false> as RecordMoveToStackSlot: record_move_to_stack_slot(this: *mut Self, node: *mut ValueNode, source: InstructionOperand, target_slot: i32, target_needs_to_be_decompressed: bool) = <ParallelMoveResolver<XMMRegister, false>>::record_move_to_stack_slot);

impl<T: Copy, const DECOMPRESS_IF_NEEDED: bool> PopTargets<T, Register>
    for ParallelMoveResolver<Register, DECOMPRESS_IF_NEEDED, T>
where
    T: rt::Destroy + ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()> + AssignMove + Construct,
{
    #[inline(always)]
    unsafe fn pop_targets(ret: *mut T, this: *mut Self, source_reg: Register) {
        ParallelMoveResolver::<Register, DECOMPRESS_IF_NEEDED, T>::pop_targets(ret, this, source_reg)
    }
}

rt::forward!(ParallelMoveResolver<XMMRegister, false> as PopTargets<GapMoveTargets<XMMRegister>, XMMRegister>: pop_targets(ret: *mut GapMoveTargets<XMMRegister>, this: *mut Self, source_reg: XMMRegister) = <ParallelMoveResolver<XMMRegister, false>>::pop_targets);

impl<T: Copy, RegisterT: Copy, const DECOMPRESS_IF_NEEDED: bool> PopTargets<T, i32>
    for ParallelMoveResolver<RegisterT, DECOMPRESS_IF_NEEDED, T>
where
    node_handle<T>: rt::Destroy,
    T: ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()> + Destroy<(), (), (), 0, 0, 0> + Construct,
{
    #[inline(always)]
    unsafe fn pop_targets(ret: *mut T, this: *mut Self, source_slot: i32) {
        ParallelMoveResolver::<RegisterT, DECOMPRESS_IF_NEEDED, T>::pop_targets_i32(ret, this, source_slot)
    }
}

pub trait IsEmpty: Sized {
    unsafe fn is_empty(this: *const Self) -> bool;
}

pub trait PopTargets<T, U>: Sized {
    unsafe fn pop_targets(ret: *mut T, this: *mut Self, source_slot: U);
}

pub trait RecursivelyEmitMoveChainTargets<ChainStartT, T>: Sized {
    unsafe fn recursively_emit_move_chain_targets(this: *mut Self, chain_start: ChainStartT, targets: *mut T) -> bool;
}

pub trait EmitMovesFromSource<T, U>: Sized {
    unsafe fn emit_moves_from_source(this: *mut Self, source_reg: T, targets: *mut U);
}

pub trait Pop<RegisterT>: Sized {
    unsafe fn pop(this: *mut Self, reg: RegisterT);
}

pub trait StartEmitMoveChainValue<const DECOMPRESS_IF_NEEDED: bool, SourceT>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait StartEmitMoveChainValue_2<const DECOMPRESS_IF_NEEDED: bool, SourceT>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait Move<T>: Sized {
    unsafe fn move_(this: *mut MaglevAssembler, dst: T, src: StackSlot);
}

pub trait ContinueEmitMoveChainValue_3<const DECOMPRESS_IF_NEEDED: bool>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ContinueEmitMoveChainValue_2<const DECOMPRESS_IF_NEEDED: bool>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ContinueEmitMoveChainValue<const DECOMPRESS_IF_NEEDED: bool, ChainStartT, SourceT>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ContinueEmitMoveChainValue_4<const DECOMPRESS_IF_NEEDED: bool>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ContinueEmitMoveChainValue_5<const DECOMPRESS_IF_NEEDED: bool>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

rt::forward!(ParallelMoveResolver<Register, false> as ContinueEmitMoveChain<i32, i32>: continue_emit_move_chain(this: *mut Self, chain_start: i32, source: i32) -> bool = <ParallelMoveResolver<Register, false>>::continue_emit_move_chain_i32);
rt::forward!(ParallelMoveResolver<Register, true, GapMoveTargetsRegister> as ContinueEmitMoveChain<i32, i32>: continue_emit_move_chain(this: *mut Self, chain_start: i32, source: i32) -> bool = Self::continue_emit_move_chain_i32);
rt::forward!(ParallelMoveResolver<XMMRegister, false> as ContinueEmitMoveChain<i32, i32>: continue_emit_move_chain(this: *mut Self, chain_start: i32, source: i32) -> bool = <ParallelMoveResolver<XMMRegister, false>>::continue_emit_move_chain_i32);
rt::forward!(ParallelMoveResolver<Register, false> as ContinueEmitMoveChain<i32, Register>: continue_emit_move_chain(this: *mut Self, chain_start: i32, source: Register) -> bool = <ParallelMoveResolver<Register, false>>::continue_emit_move_chain::<i32, Register>);
rt::forward!(ParallelMoveResolver<Register, false> as ContinueEmitMoveChain<Register, i32>: continue_emit_move_chain(this: *mut Self, chain_start: Register, source: i32) -> bool = <ParallelMoveResolver<Register, false>>::continue_emit_move_chain::<Register, i32>);
rt::forward!(ParallelMoveResolver<Register, true, GapMoveTargetsRegister> as ContinueEmitMoveChain<i32, Register>: continue_emit_move_chain(this: *mut Self, chain_start: i32, source: Register) -> bool = Self::continue_emit_move_chain::<i32, Register>);
rt::forward!(ParallelMoveResolver<Register, true, GapMoveTargetsRegister> as ContinueEmitMoveChain<Register, i32>: continue_emit_move_chain(this: *mut Self, chain_start: Register, source: i32) -> bool = Self::continue_emit_move_chain::<Register, i32>);
rt::forward!(ParallelMoveResolver<XMMRegister, false> as ContinueEmitMoveChain<i32, XMMRegister>: continue_emit_move_chain(this: *mut Self, chain_start: i32, source: XMMRegister) -> bool = <ParallelMoveResolver<XMMRegister, false>>::continue_emit_move_chain::<i32, XMMRegister>);
rt::forward!(ParallelMoveResolver<XMMRegister, false> as ContinueEmitMoveChain<XMMRegister, i32>: continue_emit_move_chain(this: *mut Self, chain_start: XMMRegister, source: i32) -> bool = <ParallelMoveResolver<XMMRegister, false>>::continue_emit_move_chain::<XMMRegister, i32>);
rt::forward!(ParallelMoveResolver<Register, false> as ContinueEmitMoveChain<Register, Register>: continue_emit_move_chain(this: *mut Self, chain_start: Register, source: Register) -> bool = <ParallelMoveResolver<Register, false>>::continue_emit_move_chain_register);
rt::forward!(ParallelMoveResolver<Register, true, GapMoveTargetsRegister> as ContinueEmitMoveChain<Register, Register>: continue_emit_move_chain(this: *mut Self, chain_start: Register, source: Register) -> bool = Self::continue_emit_move_chain_register);
rt::forward!(ParallelMoveResolver<XMMRegister, false> as ContinueEmitMoveChain<XMMRegister, XMMRegister>: continue_emit_move_chain(this: *mut Self, chain_start: XMMRegister, source: XMMRegister) -> bool = <ParallelMoveResolver<XMMRegister, false>>::continue_emit_move_chain_xmm_register);

pub trait ContinueEmitMoveChain<ChainStartT, SourceT>: Sized {
    unsafe fn continue_emit_move_chain(this: *mut Self, chain_start: ChainStartT, source: SourceT) -> bool;
}

impl<ChainStartT: Copy, RegisterT: Copy> RecursivelyEmitMoveChainTargets<ChainStartT, GapMoveTargets<RegisterT>>
    for ParallelMoveResolver<RegisterT, false>
where
    RegisterT: New,
    Self: ContinueEmitMoveChain<ChainStartT, RegisterT> + ContinueEmitMoveChain<ChainStartT, i32>,
    RegListBase<RegisterT>: Clear<RegisterT>,
{
    #[inline(always)]
    unsafe fn recursively_emit_move_chain_targets(
        this: *mut Self,
        chain_start: ChainStartT,
        targets: *mut GapMoveTargets<RegisterT>,
    ) -> bool {
        <ParallelMoveResolver<RegisterT, false>>::recursively_emit_move_chain_targets::<ChainStartT>(
            this,
            chain_start,
            targets,
        )
    }
}

impl<ChainStartT: Copy> RecursivelyEmitMoveChainTargets<ChainStartT, GapMoveTargetsRegister>
    for ParallelMoveResolver<Register, true, GapMoveTargetsRegister>
where
    Self: ContinueEmitMoveChain<ChainStartT, Register> + ContinueEmitMoveChain<ChainStartT, i32>,
{
    #[inline(always)]
    unsafe fn recursively_emit_move_chain_targets(
        this: *mut Self,
        chain_start: ChainStartT,
        targets: *mut GapMoveTargetsRegister,
    ) -> bool {
        ParallelMoveResolver::<Register, true, GapMoveTargetsRegister>::recursively_emit_move_chain_targets::<ChainStartT>(
            this,
            chain_start,
            targets,
        )
    }
}

pub trait MoveStackSlot<T>: Sized {
    unsafe fn move_(this: *mut MaglevAssembler, dst: StackSlot, src: T);
}

rt::forward!(ParallelMoveResolver<Register, false> as EmitMovesFromSource<Register, GapMoveTargets<Register>>: emit_moves_from_source(this: *mut Self, source_reg: Register, targets: *mut GapMoveTargets<Register>) = <ParallelMoveResolver<Register, false>>::emit_moves_from_source);
rt::forward!(ParallelMoveResolver<XMMRegister, false> as EmitMovesFromSource<XMMRegister, GapMoveTargets<XMMRegister>>: emit_moves_from_source(this: *mut Self, source_reg: XMMRegister, targets: *mut GapMoveTargets<XMMRegister>) = <ParallelMoveResolver<XMMRegister, false>>::emit_moves_from_source);
rt::forward!(ParallelMoveResolver<Register, true, GapMoveTargetsRegister> as EmitMovesFromSource<Register, GapMoveTargetsRegister>: emit_moves_from_source(this: *mut Self, source_reg: Register, targets: *mut GapMoveTargetsRegister) = ParallelMoveResolver::<Register, true, GapMoveTargetsRegister>::emit_moves_from_source);

pub trait Push<RegisterT>: Sized {
    unsafe fn push(this: *mut Self, reg: RegisterT);
}

rt::forward!(ParallelMoveResolver<Register, false> as EmitMovesFromSource<i32, GapMoveTargets<Register>>: emit_moves_from_source(this: *mut Self, source_slot: i32, targets: *mut GapMoveTargets<Register>) = <ParallelMoveResolver<Register, false>>::emit_moves_from_source_i32);
rt::forward!(ParallelMoveResolver<XMMRegister, false> as EmitMovesFromSource<i32, GapMoveTargets<XMMRegister>>: emit_moves_from_source(this: *mut Self, source_slot: i32, targets: *mut GapMoveTargets<XMMRegister>) = <ParallelMoveResolver<XMMRegister, false>>::emit_moves_from_source_i32);
rt::forward!(ParallelMoveResolver<Register, true, GapMoveTargetsRegister> as EmitMovesFromSource<i32, GapMoveTargetsRegister>: emit_moves_from_source(this: *mut Self, source_slot: i32, targets: *mut GapMoveTargetsRegister) = ParallelMoveResolver::<Register, true, GapMoveTargetsRegister>::emit_moves_from_source_i32);

impl<const DECOMPRESS_IF_NEEDED: bool, T: Copy> Push<Register>
    for ParallelMoveResolver<Register, DECOMPRESS_IF_NEEDED, T>
{
    #[inline(always)]
    unsafe fn push(this: *mut Self, reg: Register) {
        ParallelMoveResolver::<Register, DECOMPRESS_IF_NEEDED, T>::push(this, reg)
    }
}

rt::forward!(ParallelMoveResolver<XMMRegister, false> as Push<XMMRegister>: push(this: *mut Self, reg: XMMRegister) = <ParallelMoveResolver<XMMRegister, false>>::push_xmm_register);

impl<const DECOMPRESS_IF_NEEDED: bool, T: Copy> Pop<Register>
    for ParallelMoveResolver<Register, DECOMPRESS_IF_NEEDED, T>
{
    #[inline(always)]
    unsafe fn pop(this: *mut Self, reg: Register) {
        ParallelMoveResolver::<Register, DECOMPRESS_IF_NEEDED, T>::pop(this, reg)
    }
}

rt::forward!(ParallelMoveResolver<XMMRegister, false> as Pop<XMMRegister>: pop(this: *mut Self, reg: XMMRegister) = <ParallelMoveResolver<XMMRegister, false>>::pop_xmm_register);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionHandlerTrampolineBuilder {
    pub masm: *mut MaglevAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionHandlerTrampolineBuilderMove {
    pub target: *const ValueLocation,
    pub source: *mut ValueNode,
}

impl ExceptionHandlerTrampolineBuilderMove {
    #[inline]
    pub unsafe fn new(target: *const ValueLocation, source: *mut ValueNode) -> Self { Self { target, source } }
}

impl ExceptionHandlerTrampolineBuilder {
    #[inline]
    pub unsafe fn build(masm: *mut MaglevAssembler, node: *mut NodeBase) {
        let mut builder = Self::new(masm);
        Self::emit_trampoline_for(&raw mut builder, node);
    }

    #[inline]
    pub unsafe fn new(masm: *mut MaglevAssembler) -> Self { Self { masm } }

    #[inline]
    pub unsafe fn emit_trampoline_for(this: *mut Self, node: *mut NodeBase) {
        let handler_info = NodeBase::exception_handler_info_mut(node);
        if ExceptionHandlerInfo::should_lazy_deopt(handler_info) {
            return;
        }
        let catch_block = ExceptionHandlerInfo::catch_block(handler_info);
        let deopt_info = NodeBase::lazy_deopt_info_mut(node);
        // The exception handler trampoline resolves moves for exception phis and
        // then jumps to the actual catch block. There are a few points worth
        // noting:
        //
        // - All source locations are assumed to be stack slots, except the
        // accumulator which is stored in RETURN_REGISTER0. We don't emit an
        // explicit move for it, instead it is pushed and popped at the boundaries
        // of the entire move sequence (necessary due to materialisation).
        //
        // - Some values may require materialisation, i.e. heap number construction
        // through calls to the NewHeapNumber builtin. To avoid potential conflicts
        // with other moves (which may happen due to stack slot reuse, i.e. a
        // target location of move A may equal source location of move B), we
        // materialise and push results to new temporary stack slots before the
        // main move sequence, and then pop results into their final target
        // locations afterwards. Note this is only safe because a) materialised
        // values are tagged and b) the stack walk treats unknown stack slots as
        // tagged.

        let lazy_frame = LazyDeoptInfo::get_frame_for_exception_handler(deopt_info, handler_info);
        // TODO(v8:7700): Handle inlining.
        rt::object!(
            direct_moves = ParallelMoveResolver::<Register, true, GapMoveTargetsRegister>::construct((*this).masm)
        );
        rt::object!(SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>, materialising_moves = <SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>>::construct::<{ INLINE_SIZE_16 }>());
        let mut save_accumulator = false;
        Self::record_moves(
            this,
            InterpretedDeoptFrame::unit(lazy_frame),
            catch_block,
            InterpretedDeoptFrame::frame_state(lazy_frame),
            direct_moves,
            materialising_moves,
            &raw mut save_accumulator,
        );
        MaglevAssembler::bind_jump_target((*this).masm(), ExceptionHandlerInfo::trampoline_entry(handler_info));
        AssemblerBase::record_comment(
            (*this).masm() as *mut AssemblerBase,
            string_view::of(c"-- Exception handler trampoline START"),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_695_VALUE.p() }),
        );
        Self::emit_materialisations_and_push_results(this, materialising_moves, save_accumulator);
        AssemblerBase::record_comment(
            (*this).masm() as *mut AssemblerBase,
            string_view::of(c"EmitMoves"),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_324_VALUE.p() }),
        );
        rt::object!(temps = TemporaryRegisterScope::construct((*this).masm));
        let scratch = TemporaryRegisterScope::acquire_scratch(temps);
        ParallelMoveResolver::<Register, true, GapMoveTargetsRegister>::emit_moves(direct_moves, scratch);
        Self::emit_pop_materialised_results(this, materialising_moves, save_accumulator, scratch);
        MaglevAssembler::jump((*this).masm(), BasicBlock::label(catch_block), LabelDistance::Far);
        AssemblerBase::record_comment(
            (*this).masm() as *mut AssemblerBase,
            string_view::of(c"-- Exception handler trampoline END"),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_675_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn masm(self) -> *mut MaglevAssembler { self.masm }

    #[inline]
    pub unsafe fn record_moves(
        this: *mut Self,
        unit: *const MaglevCompilationUnit,
        catch_block: *mut BasicBlock,
        register_frame: *const CompactInterpreterFrameState,
        direct_moves: *mut ParallelMoveResolver<Register, true, GapMoveTargetsRegister>,
        materialising_moves: *mut SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>,
        save_accumulator: *mut bool,
    ) {
        if !BasicBlock::has_phi(catch_block) {
            return;
        }
        let range = BasicBlock::phis(catch_block);
        let mut begin = <ThreadedListBase<Phi>>::begin_mut(range);
        let end = <ThreadedListBase<Phi>>::end_mut(range);
        while !begin.eq(end) {
            'next: {
                let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin);
                if !ValueNode::has_valid_live_range(phi as *const ValueNode) {
                    break 'next;
                }
                let target = Node::result(phi as *mut Node) as *const ValueLocation;
                if Phi::owner(phi).eq(bytecode_register::Register::virtual_accumulator()) {
                    // If the accumulator is live, then it is the exception object located
                    // at RETURN_REGISTER0.  We don't emit a move for it since the value is
                    // already in the right spot, but we do have to ensure it isn't
                    // clobbered by calls to the NewHeapNumber builtin during
                    // materialisation.
                    *save_accumulator = true;
                    break 'next;
                }
                let mut source = CompactInterpreterFrameState::get_value_of(register_frame, Phi::owner(phi), unit);
                let vobj = NodeBase::try_cast_mut::<VirtualObject, { NodeBase::OPCODE_OF_VIRTUAL_OBJECT as u16 }>(
                    &raw mut (*source).base.base,
                );
                if !vobj.is_null() {
                    source = &raw mut (*VirtualObject::allocation(vobj)).base.base.base.base;
                }
                // All registers must have been spilled due to the call.
                // TODO(jgruber): Which call? Because any throw requires at least a call
                // to Runtime::kThrowFoo?
                // The DeoptInfoVisitor should unwrap identity nodes in frame states.
                match NodeBase::properties(&raw const (*source).base.base).value_representation() {
                    ValueRepresentation::Tagged => {
                        ParallelMoveResolver::<Register, true, GapMoveTargetsRegister>::record_move(
                            direct_moves,
                            source,
                            RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(source)),
                            AllocatedOperand::cast_instruction_operand(ValueLocation::operand(target)),
                            !matches!(
                                if ValueNode::decompresses_tagged_result(phi as *const ValueNode) {
                                    NeedsDecompression::NeedsDecompression
                                } else {
                                    NeedsDecompression::DoesNotNeedDecompression
                                },
                                NeedsDecompression::DoesNotNeedDecompression
                            ),
                        );
                    }
                    ValueRepresentation::Int32
                    | ValueRepresentation::Uint32
                    | ValueRepresentation::IntPtr
                    | ValueRepresentation::RawPtr => {
                        <SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>>::emplace_back_3::<
                            *const ValueLocation,
                            *mut ValueNode,
                            *mut *mut ValueNode,
                        >(materialising_moves, target, &raw mut source);
                    }
                    ValueRepresentation::Float64 | ValueRepresentation::HoleyFloat64 => {
                        <SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>>::emplace_back_3::<
                            *const ValueLocation,
                            *mut ValueNode,
                            *mut *mut ValueNode,
                        >(materialising_moves, target, &raw mut source);
                    }
                    ValueRepresentation::None => {
                        unreachable!();
                    }
                }
            }
            <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn emit_materialisations_and_push_results(
        this: *const Self,
        moves: *const SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>,
        save_accumulator: bool,
    ) {
        if <SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>>::empty(moves) {
            return;
        }
        // It's possible to optimize this further, at the cost of additional
        // complexity:
        //
        // - If the target location is a register, we could theoretically move the
        // materialised result there immediately, with the additional complication
        // that following calls to NewHeapNumber may clobber the register.
        //
        // - If the target location is a stack slot which is neither a source nor
        // target slot for any other moves (direct or materialising), we could move
        // the result there directly instead of pushing and later popping it. This
        // doesn't seem worth the extra code complexity though, given we are
        // talking about a presumably infrequent case for exception handlers.

        AssemblerBase::record_comment(
            (*this).masm() as *mut AssemblerBase,
            string_view::of(c"EmitMaterialisationsAndPushResults"),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_444_VALUE.p() }),
        );
        if save_accumulator {
            MaglevAssembler::push::<Register>((*this).masm(), RETURN_REGISTER0);
        }
        for move_ in rt::each(
            <SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>>::begin(moves),
            <SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>>::end(moves),
        ) {
            // We consider constants after all other operations, since constants
            // don't need to call NewHeapNumber.
            if is_constant_node(NodeBase::opcode(&raw const (*(*move_).source).base.base)) {
                continue;
            }
            MaglevAssembler::materialise_value_node((*this).masm(), RETURN_REGISTER0, (*move_).source);
            MaglevAssembler::push::<Register>((*this).masm(), RETURN_REGISTER0);
        }
    }

    #[inline]
    pub unsafe fn emit_pop_materialised_results(
        this: *const Self,
        moves: *const SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>,
        save_accumulator: bool,
        scratch: Register,
    ) {
        if <SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>>::empty(moves) {
            return;
        }
        AssemblerBase::record_comment(
            (*this).masm() as *mut AssemblerBase,
            string_view::of(c"EmitPopMaterialisedResults"),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_561_VALUE.p() }),
        );
        let range = reversed::<
            *const SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>,
            reverse_iterator<*mut ExceptionHandlerTrampolineBuilderMove>,
            SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>,
        >(moves);
        let mut begin = range.begin();
        let end = range.end();
        while ne::<ExceptionHandlerTrampolineBuilderMove>(begin, end) {
            let move_ = begin.deref() as *const ExceptionHandlerTrampolineBuilderMove;
            let target = (*move_).target;
            let target_reg: Register = if InstructionOperand::is_any_register(ValueLocation::operand(target)) {
                ValueLocation::assigned_general_register(target)
            } else {
                scratch
            };
            if is_constant_node(NodeBase::opcode(&raw const (*(*move_).source).base.base)) {
                MaglevAssembler::materialise_value_node((*this).masm(), target_reg, (*move_).source);
            } else {
                MaglevAssembler::pop((*this).masm(), target_reg);
            }
            if target_reg.base.eq(scratch.base) {
                MaglevAssembler::move_operand(
                    (*this).masm(),
                    MaglevAssembler::to_mem_operand((*this).masm, ValueLocation::operand(target)),
                    scratch,
                );
            }
            reverse_iterator::<*mut ExceptionHandlerTrampolineBuilderMove>::inc(&raw mut begin);
        }
        if save_accumulator {
            MaglevAssembler::pop((*this).masm(), RETURN_REGISTER0);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCodeGeneratingNodeProcessor {
    pub masm: *mut MaglevAssembler,
    pub zone: *mut Zone,
    pub collect_source_positions: bool,
}

impl MaglevCodeGeneratingNodeProcessor {
    #[inline]
    pub unsafe fn new(masm: *mut MaglevAssembler, zone: *mut Zone) -> Self {
        Self {
            masm,
            zone,
            collect_source_positions: MaglevCompilationInfo::collect_source_positions(
                MaglevCodeGenState::compilation_info(MaglevAssembler::code_gen_state(masm)),
            ),
        }
    }

    #[inline]
    pub unsafe fn pre_process_graph(this: *mut Self, graph: *mut Graph) {
        // TODO(victorgomes): I wonder if we want to create a struct that shares
        // these fields between graph and code_gen_state.
        MaglevCodeGenState::set_untagged_slots(Self::code_gen_state(this), Graph::untagged_stack_slots(graph) as i32);
        MaglevCodeGenState::set_tagged_slots(Self::code_gen_state(this), Graph::tagged_stack_slots(graph) as i32);
        MaglevCodeGenState::set_max_deopted_stack_size(
            Self::code_gen_state(this),
            Graph::max_deopted_stack_size(graph),
        );
        MaglevCodeGenState::set_max_call_stack_args_(Self::code_gen_state(this), Graph::max_call_stack_args(graph));
        if V8_FLAGS.maglev_break_on_entry.to_bool() {
            MacroAssembler::debug_break(Self::masm(this) as *mut MacroAssembler);
        }
        if Graph::is_osr(graph) {
            MaglevAssembler::osr_prologue(Self::masm(this), graph);
        } else {
            MaglevAssembler::prologue(Self::masm(this), graph);
        }
        // Maglev always sets up a frame.
        MacroAssemblerBase::set_has_frame(Self::masm(this) as *mut MacroAssemblerBase, true);
        // "Deferred" computation has to be done before block removal, because
        // block removal doesn't propagate deferredness of removed blocks.
        let mut deferred_count = Self::compute_deferred(this, graph);
        // If we deferred the first block, un-defer it. This can happen because we
        // defer a block if all its successors are deferred (i.e., lead to an
        // unconditional deopt). E.g., if we only executed exception throwing code
        // paths, the non-exception code paths might be untaken, and thus contain
        // unconditional deopts, so we end up deferring all non-exception code
        // paths, including the first block.
        if BasicBlock::is_deferred(*ZoneVector::<*mut BasicBlock>::index_mut(Graph::blocks(graph), 0)) {
            BasicBlock::set_deferred(*ZoneVector::<*mut BasicBlock>::index_mut(Graph::blocks(graph), 0), false);
            deferred_count = deferred_count.wrapping_sub(1);
        }
        // Reorder the blocks so that dererred blocks are at the end.
        let non_deferred_count = Graph::num_blocks(graph).wrapping_sub(deferred_count);
        let mut new_blocks =
            ZoneVector::<*mut BasicBlock>::with_size_usize_zone(Graph::num_blocks(graph) as usize, (*this).zone);
        let mut ix_non_deferred: usize = 0;
        let mut ix_deferred = non_deferred_count as usize;
        let mut block_it = Graph::begin(graph);
        while block_it != Graph::end(graph) {
            let block = *block_it;
            if BasicBlock::is_deferred(block) {
                let v = ix_deferred;
                ix_deferred = v.wrapping_add(1);
                *ZoneVector::<*mut BasicBlock>::index_mut(&raw mut new_blocks, v) = block;
            } else {
                let v = ix_non_deferred;
                ix_non_deferred = v.wrapping_add(1);
                *ZoneVector::<*mut BasicBlock>::index_mut(&raw mut new_blocks, v) = block;
            }
            block_it = block_it.add(1);
        }
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(ix_deferred, Graph::num_blocks(graph));
        rt::check!(_cmp, v8_fatal, c"ix_deferred == graph->num_blocks()");
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(ix_non_deferred, non_deferred_count);
        rt::check!(_cmp, v8_fatal, c"ix_non_deferred == non_deferred_count");
        {
            rt::local!(t = ZoneVector::<*mut BasicBlock>::construct_copy(&raw const new_blocks));
            Graph::set_blocks(graph, t);
        }
        // Remove empty blocks.
        let blocks = Graph::blocks(graph);
        let mut current_ix: usize = 0;
        let mut i: usize = 0;
        while i < ZoneVector::<*mut BasicBlock>::size(blocks) {
            let block = *ZoneVector::<*mut BasicBlock>::index_mut(blocks, i);
            if MaglevCodeGenState::real_jump_target(Self::code_gen_state(this), block) == block {
                // This block cannot be replaced.
                let v = current_ix;
                current_ix = v.wrapping_add(1);
                *ZoneVector::<*mut BasicBlock>::index_mut(blocks, v) = block;
            }
            i += 1;
        }
        ZoneVector::<*mut BasicBlock>::resize(blocks, current_ix);
    }

    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        if BasicBlock::is_loop(block) {
            Assembler::loop_header_align(Self::masm(this) as *mut Assembler);
        }
        if FlagValues::CODE_COMMENTS.to_bool() {
            rt::object!(ss = stringstream::construct());
            ostream::shl_u32(
                print_str(
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"-- Block b".as_ptr(),
                ),
                BasicBlock::id(block),
            );
            {
                rt::temp!(t, string);
                AssemblerBase::record_comment(
                    Self::masm(this) as *mut AssemblerBase,
                    string::to_string_view({
                        stringstream::str(t.p(), ss);
                        t.live()
                    }),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_616_VALUE.p() }),
                );
            }
        }
        MaglevAssembler::bind_block(Self::masm(this), block);
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_2<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        NodeT: ProcessValue_3 + GenerateCode_2,
    {
        if FlagValues::CODE_COMMENTS.to_bool() {
            rt::object!(ss = stringstream::construct());
            print_print_node(
                print_str(
                    ostream::shl_i32(
                        print_str(
                            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c"--   ".as_ptr(),
                        ),
                        MaglevGraphLabeller::node_id(Self::graph_labeller(this), node as *const NodeBase),
                    ),
                    c": ".as_ptr(),
                ),
                &PrintNode::new(node as *const NodeBase, false, false),
            );
            {
                rt::temp!(t, string);
                AssemblerBase::record_comment(
                    Self::masm(this) as *mut AssemblerBase,
                    string::to_string_view({
                        stringstream::str(t.p(), ss);
                        t.live()
                    }),
                    SourceLocation::current(source_location { __ptr: <NodeT as ProcessValue_3>::value().p() }),
                );
            }
        }
        let handled_gdbjit = false;
        if !handled_gdbjit && (*this).collect_source_positions {
            // TODO(leszeks): Consider collecting source position in a more memory
            // friendly way, if we don't need the whole graph labeller.
            let provenance =
                MaglevGraphLabeller::get_node_provenance(Self::graph_labeller(this), node as *const NodeBase);
            if (*provenance).position.is_known() {
                SourcePositionTableBuilder::add_position(
                    MaglevCodeGenState::source_position_table_builder(Self::code_gen_state(this)),
                    AssemblerBase::pc_offset((*this).masm as *const AssemblerBase) as usize,
                    (*provenance).position,
                    false,
                    true,
                );
            }
        }
        if FlagValues::MAGLEV_ASSERT_STACK_SIZE.to_bool() {
            MaglevAssembler::assert_stack_size_correct(Self::masm(this));
        }
        // Emit Phi moves before visiting the control node.
        if FlagValues::SLOW_DEBUG_CODE.to_bool() {
            // Check that all int32/uint32 inputs are zero extended.
            // Note that we don't do this for Phis, since they are virtual operations
            // whose inputs aren't actual inputs but are injected on incoming
            // branches. There's thus nothing to verify for the inputs we see for the
            // phi.
            let mut range = NodeBase::inputs_mut(node as *mut NodeBase);
            let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
            let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
            while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
                let input = begin.deref::<Input, 0>();
                let rep = NodeBase::properties(&raw const (*input.node()).base.base).value_representation();
                if is_zero_extended_representation(rep) {
                    // TODO(leszeks): Ideally we'd check non-register inputs too, but
                    // assert_zero_extended needs the scratch register, so we'd have to do
                    // some manual push/pop here to free up another register.
                    if ValueLocation::is_general_register(input.location() as *const ValueLocation) {
                        MacroAssembler::assert_zero_extended(
                            Self::masm(this) as *mut MacroAssembler,
                            to_register_input(input),
                        );
                    }
                }
                transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin);
            }
        }
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(Self::masm(this)));
        TemporaryRegisterScopeBase::include(
            scratch_scope as *mut TemporaryRegisterScopeBase,
            *RegallocNodeInfo::general_temporaries(NodeBase::regalloc_info(node as *const NodeBase)),
        );
        TemporaryRegisterScopeBase::include_double(
            scratch_scope as *mut TemporaryRegisterScopeBase,
            *RegallocNodeInfo::double_temporaries(NodeBase::regalloc_info(node as *const NodeBase)),
        );
        <NodeT as GenerateCode_2>::generate_code(node, Self::masm(this), state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        NodeT: ProcessValue + GenerateCode + ProcessValue_2,
    {
        if FlagValues::CODE_COMMENTS.to_bool() {
            rt::object!(ss = stringstream::construct());
            print_print_node(
                print_str(
                    ostream::shl_i32(
                        print_str(
                            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c"--   ".as_ptr(),
                        ),
                        MaglevGraphLabeller::node_id(Self::graph_labeller(this), node as *const NodeBase),
                    ),
                    c": ".as_ptr(),
                ),
                &PrintNode::new(node as *const NodeBase, false, false),
            );
            {
                rt::temp!(t, string);
                AssemblerBase::record_comment(
                    Self::masm(this) as *mut AssemblerBase,
                    string::to_string_view({
                        stringstream::str(t.p(), ss);
                        t.live()
                    }),
                    SourceLocation::current(source_location { __ptr: <NodeT as ProcessValue>::value().p() }),
                );
            }
        }
        let handled_gdbjit = false;
        if !handled_gdbjit && (*this).collect_source_positions {
            // TODO(leszeks): Consider collecting source position in a more memory
            // friendly way, if we don't need the whole graph labeller.
            let provenance =
                MaglevGraphLabeller::get_node_provenance(Self::graph_labeller(this), node as *const NodeBase);
            if (*provenance).position.is_known() {
                SourcePositionTableBuilder::add_position(
                    MaglevCodeGenState::source_position_table_builder(Self::code_gen_state(this)),
                    AssemblerBase::pc_offset((*this).masm as *const AssemblerBase) as usize,
                    (*provenance).position,
                    false,
                    true,
                );
            }
        }
        if FlagValues::MAGLEV_ASSERT_STACK_SIZE.to_bool() {
            MaglevAssembler::assert_stack_size_correct(Self::masm(this));
        }
        // Emit Phi moves before visiting the control node.
        if FlagValues::SLOW_DEBUG_CODE.to_bool() {
            // Check that all int32/uint32 inputs are zero extended.
            // Note that we don't do this for Phis, since they are virtual operations
            // whose inputs aren't actual inputs but are injected on incoming
            // branches. There's thus nothing to verify for the inputs we see for the
            // phi.
            let mut range = NodeBase::inputs_mut(node as *mut NodeBase);
            let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
            let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
            while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
                let input = begin.deref::<Input, 0>();
                let rep = NodeBase::properties(&raw const (*input.node()).base.base).value_representation();
                if is_zero_extended_representation(rep) {
                    // TODO(leszeks): Ideally we'd check non-register inputs too, but
                    // assert_zero_extended needs the scratch register, so we'd have to do
                    // some manual push/pop here to free up another register.
                    if ValueLocation::is_general_register(input.location() as *const ValueLocation) {
                        MacroAssembler::assert_zero_extended(
                            Self::masm(this) as *mut MacroAssembler,
                            to_register_input(input),
                        );
                    }
                }
                transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin);
            }
        }
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(Self::masm(this)));
        TemporaryRegisterScopeBase::include(
            scratch_scope as *mut TemporaryRegisterScopeBase,
            *RegallocNodeInfo::general_temporaries(
                ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo
            ),
        );
        TemporaryRegisterScopeBase::include_double(
            scratch_scope as *mut TemporaryRegisterScopeBase,
            *RegallocNodeInfo::double_temporaries(
                ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo
            ),
        );
        <NodeT as GenerateCode>::generate_code(node, Self::masm(this), state);
        let value_node = NodeBase::cast_mut::<ValueNode>(node as *mut NodeBase);
        let node_info = ValueNode::regalloc_info(value_node);
        let mut is_spilled = false;
        if !node_info.is_null() && RegallocValueNodeInfo::has_valid_live_range(node_info) {
            is_spilled = RegallocValueNodeInfo::is_spilled(node_info);
        }
        if is_spilled {
            let source = AllocatedOperand::cast_instruction_operand(ValueLocation::operand_mut(
                RegallocValueNodeInfo::result(node_info),
            ));
            // We shouldn't spill nodes which already output to the stack.
            if !InstructionOperand::is_any_stack_slot(&raw const source.base.base) {
                if FlagValues::CODE_COMMENTS.to_bool() {
                    AssemblerBase::record_comment(
                        Self::masm(this) as *mut AssemblerBase,
                        string_view::of(c"--   Spill:"),
                        SourceLocation::current(source_location { __ptr: <NodeT as ProcessValue_2>::value().p() }),
                    );
                }
                if InstructionOperand::is_register(&raw const source.base.base) {
                    MaglevAssembler::move_operand(
                        Self::masm(this),
                        MaglevAssembler::get_stack_slot(Self::masm(this), RegallocValueNodeInfo::spill_slot(node_info)),
                        to_register(&raw const source.base.base),
                    );
                } else {
                    MaglevAssembler::store_float64(
                        Self::masm(this),
                        MaglevAssembler::get_stack_slot(Self::masm(this), RegallocValueNodeInfo::spill_slot(node_info)),
                        to_double_register(&raw const source.base.base),
                    );
                }
            } else {
                // Otherwise, the result source stack slot should be equal to the
                // spill slot.
            }
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_3<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        NodeT: ProcessValue_4 + GenerateCode_3,
        Self: PatchJumps<NodeT>,
    {
        if FlagValues::CODE_COMMENTS.to_bool() {
            rt::object!(ss = stringstream::construct());
            print_print_node(
                print_str(
                    ostream::shl_i32(
                        print_str(
                            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c"--   ".as_ptr(),
                        ),
                        MaglevGraphLabeller::node_id(Self::graph_labeller(this), node as *const NodeBase),
                    ),
                    c": ".as_ptr(),
                ),
                &PrintNode::new(node as *const NodeBase, false, false),
            );
            {
                rt::temp!(t, string);
                AssemblerBase::record_comment(
                    Self::masm(this) as *mut AssemblerBase,
                    string::to_string_view({
                        stringstream::str(t.p(), ss);
                        t.live()
                    }),
                    SourceLocation::current(source_location { __ptr: <NodeT as ProcessValue_4>::value().p() }),
                );
            }
        }
        let handled_gdbjit = false;
        if !handled_gdbjit && (*this).collect_source_positions {
            // TODO(leszeks): Consider collecting source position in a more memory
            // friendly way, if we don't need the whole graph labeller.
            let provenance =
                MaglevGraphLabeller::get_node_provenance(Self::graph_labeller(this), node as *const NodeBase);
            if (*provenance).position.is_known() {
                SourcePositionTableBuilder::add_position(
                    MaglevCodeGenState::source_position_table_builder(Self::code_gen_state(this)),
                    AssemblerBase::pc_offset((*this).masm as *const AssemblerBase) as usize,
                    (*provenance).position,
                    false,
                    true,
                );
            }
        }
        if FlagValues::MAGLEV_ASSERT_STACK_SIZE.to_bool() {
            MaglevAssembler::assert_stack_size_correct(Self::masm(this));
        }
        <Self as PatchJumps<NodeT>>::patch_jumps(this, node);
        // Emit Phi moves before visiting the control node.
        if FlagValues::SLOW_DEBUG_CODE.to_bool() {
            // Check that all int32/uint32 inputs are zero extended.
            // Note that we don't do this for Phis, since they are virtual operations
            // whose inputs aren't actual inputs but are injected on incoming
            // branches. There's thus nothing to verify for the inputs we see for the
            // phi.
            let mut range = NodeBase::inputs_mut(node as *mut NodeBase);
            let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
            let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
            while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
                let input = begin.deref::<Input, 0>();
                let rep = NodeBase::properties(&raw const (*input.node()).base.base).value_representation();
                if is_zero_extended_representation(rep) {
                    // TODO(leszeks): Ideally we'd check non-register inputs too, but
                    // assert_zero_extended needs the scratch register, so we'd have to do
                    // some manual push/pop here to free up another register.
                    if ValueLocation::is_general_register(input.location() as *const ValueLocation) {
                        MacroAssembler::assert_zero_extended(
                            Self::masm(this) as *mut MacroAssembler,
                            to_register_input(input),
                        );
                    }
                }
                transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin);
            }
        }
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(Self::masm(this)));
        TemporaryRegisterScopeBase::include(
            scratch_scope as *mut TemporaryRegisterScopeBase,
            *RegallocNodeInfo::general_temporaries(NodeBase::regalloc_info(node as *const NodeBase)),
        );
        TemporaryRegisterScopeBase::include_double(
            scratch_scope as *mut TemporaryRegisterScopeBase,
            *RegallocNodeInfo::double_temporaries(NodeBase::regalloc_info(node as *const NodeBase)),
        );
        <NodeT as GenerateCode_3>::generate_code(node, Self::masm(this), state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_4<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        NodeT: ProcessValue_5 + GenerateCode_4,
    {
        if FlagValues::CODE_COMMENTS.to_bool() {
            rt::object!(ss = stringstream::construct());
            print_print_node(
                print_str(
                    ostream::shl_i32(
                        print_str(
                            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c"--   ".as_ptr(),
                        ),
                        MaglevGraphLabeller::node_id(Self::graph_labeller(this), node as *const NodeBase),
                    ),
                    c": ".as_ptr(),
                ),
                &PrintNode::new(node as *const NodeBase, false, false),
            );
            {
                rt::temp!(t, string);
                AssemblerBase::record_comment(
                    Self::masm(this) as *mut AssemblerBase,
                    string::to_string_view({
                        stringstream::str(t.p(), ss);
                        t.live()
                    }),
                    SourceLocation::current(source_location { __ptr: <NodeT as ProcessValue_5>::value().p() }),
                );
            }
        }
        let handled_gdbjit = false;
        if !handled_gdbjit && (*this).collect_source_positions {
            // TODO(leszeks): Consider collecting source position in a more memory
            // friendly way, if we don't need the whole graph labeller.
            let provenance =
                MaglevGraphLabeller::get_node_provenance(Self::graph_labeller(this), node as *const NodeBase);
            if (*provenance).position.is_known() {
                SourcePositionTableBuilder::add_position(
                    MaglevCodeGenState::source_position_table_builder(Self::code_gen_state(this)),
                    AssemblerBase::pc_offset((*this).masm as *const AssemblerBase) as usize,
                    (*provenance).position,
                    false,
                    true,
                );
            }
        }
        if FlagValues::MAGLEV_ASSERT_STACK_SIZE.to_bool() {
            MaglevAssembler::assert_stack_size_correct(Self::masm(this));
        }
        Self::patch_jumps_2::<NodeT>(this, node);
        // Emit Phi moves before visiting the control node.
        Self::emit_block_end_gap_moves(
            this,
            NodeBase::cast_mut::<UnconditionalControlNode>(node as *mut NodeBase),
            state,
        );
        if FlagValues::SLOW_DEBUG_CODE.to_bool() {
            // Check that all int32/uint32 inputs are zero extended.
            // Note that we don't do this for Phis, since they are virtual operations
            // whose inputs aren't actual inputs but are injected on incoming
            // branches. There's thus nothing to verify for the inputs we see for the
            // phi.
            let mut range = NodeBase::inputs_mut(node as *mut NodeBase);
            let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
            let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
            while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
                let input = begin.deref::<Input, 0>();
                let rep = NodeBase::properties(&raw const (*input.node()).base.base).value_representation();
                if is_zero_extended_representation(rep) {
                    // TODO(leszeks): Ideally we'd check non-register inputs too, but
                    // assert_zero_extended needs the scratch register, so we'd have to do
                    // some manual push/pop here to free up another register.
                    if ValueLocation::is_general_register(input.location() as *const ValueLocation) {
                        MacroAssembler::assert_zero_extended(
                            Self::masm(this) as *mut MacroAssembler,
                            to_register_input(input),
                        );
                    }
                }
                transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin);
            }
        }
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(Self::masm(this)));
        TemporaryRegisterScopeBase::include(
            scratch_scope as *mut TemporaryRegisterScopeBase,
            *RegallocNodeInfo::general_temporaries(NodeBase::regalloc_info(node as *const NodeBase)),
        );
        TemporaryRegisterScopeBase::include_double(
            scratch_scope as *mut TemporaryRegisterScopeBase,
            *RegallocNodeInfo::double_temporaries(NodeBase::regalloc_info(node as *const NodeBase)),
        );
        <NodeT as GenerateCode_4>::generate_code(node, Self::masm(this), state);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_5<NodeT: Copy, const N: u8>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        NodeT: ProcessValue_6,
        StoreFixedDoubleArrayElementT<NodeT, N>: GenerateCode_5,
    {
        if FlagValues::CODE_COMMENTS.to_bool() {
            rt::object!(ss = stringstream::construct());
            print_print_node(
                print_str(
                    ostream::shl_i32(
                        print_str(
                            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c"--   ".as_ptr(),
                        ),
                        MaglevGraphLabeller::node_id(Self::graph_labeller(this), node as *const NodeBase),
                    ),
                    c": ".as_ptr(),
                ),
                &PrintNode::new(node as *const NodeBase, false, false),
            );
            {
                rt::temp!(t, string);
                AssemblerBase::record_comment(
                    Self::masm(this) as *mut AssemblerBase,
                    string::to_string_view({
                        stringstream::str(t.p(), ss);
                        t.live()
                    }),
                    SourceLocation::current(source_location { __ptr: <NodeT as ProcessValue_6>::value().p() }),
                );
            }
        }
        let handled_gdbjit = false;
        if !handled_gdbjit && (*this).collect_source_positions {
            // TODO(leszeks): Consider collecting source position in a more memory
            // friendly way, if we don't need the whole graph labeller.
            let provenance =
                MaglevGraphLabeller::get_node_provenance(Self::graph_labeller(this), node as *const NodeBase);
            if (*provenance).position.is_known() {
                SourcePositionTableBuilder::add_position(
                    MaglevCodeGenState::source_position_table_builder(Self::code_gen_state(this)),
                    AssemblerBase::pc_offset((*this).masm as *const AssemblerBase) as usize,
                    (*provenance).position,
                    false,
                    true,
                );
            }
        }
        if FlagValues::MAGLEV_ASSERT_STACK_SIZE.to_bool() {
            MaglevAssembler::assert_stack_size_correct(Self::masm(this));
        }
        // Emit Phi moves before visiting the control node.
        if FlagValues::SLOW_DEBUG_CODE.to_bool() {
            // Check that all int32/uint32 inputs are zero extended.
            // Note that we don't do this for Phis, since they are virtual operations
            // whose inputs aren't actual inputs but are injected on incoming
            // branches. There's thus nothing to verify for the inputs we see for the
            // phi.
            let mut range = NodeBase::inputs_mut(node as *mut NodeBase);
            let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
            let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
            while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
                let input = begin.deref::<Input, 0>();
                let rep = NodeBase::properties(&raw const (*input.node()).base.base).value_representation();
                if is_zero_extended_representation(rep) {
                    // TODO(leszeks): Ideally we'd check non-register inputs too, but
                    // assert_zero_extended needs the scratch register, so we'd have to do
                    // some manual push/pop here to free up another register.
                    if ValueLocation::is_general_register(input.location() as *const ValueLocation) {
                        MacroAssembler::assert_zero_extended(
                            Self::masm(this) as *mut MacroAssembler,
                            to_register_input(input),
                        );
                    }
                }
                transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin);
            }
        }
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(Self::masm(this)));
        TemporaryRegisterScopeBase::include(
            scratch_scope as *mut TemporaryRegisterScopeBase,
            *RegallocNodeInfo::general_temporaries(NodeBase::regalloc_info(node as *const NodeBase)),
        );
        TemporaryRegisterScopeBase::include_double(
            scratch_scope as *mut TemporaryRegisterScopeBase,
            *RegallocNodeInfo::double_temporaries(NodeBase::regalloc_info(node as *const NodeBase)),
        );
        <StoreFixedDoubleArrayElementT<NodeT, N> as GenerateCode_5>::generate_code(
            node as *mut StoreFixedDoubleArrayElementT<NodeT, N>,
            Self::masm(this),
            state,
        );
        ProcessResult::Continue
    }

    /// Jump threading: instead of jumping to an empty block A which just
    /// unconditionally jumps to B, redirect the jump to B directly.
    #[inline]
    pub unsafe fn patch_jumps<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        let control_node = NodeBase::cast_mut::<BranchControlNode>(node as *mut NodeBase);
        BranchControlNode::set_if_true(
            control_node,
            MaglevCodeGenState::real_jump_target(Self::code_gen_state(this), BranchControlNode::if_true(control_node)),
        );
        BranchControlNode::set_if_false(
            control_node,
            MaglevCodeGenState::real_jump_target(Self::code_gen_state(this), BranchControlNode::if_false(control_node)),
        );
    }

    #[inline]
    pub unsafe fn patch_jumps_2<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        let control_node = NodeBase::cast_mut::<UnconditionalControlNode>(node as *mut NodeBase);
        UnconditionalControlNode::set_target(
            control_node,
            MaglevCodeGenState::real_jump_target(
                Self::code_gen_state(this),
                UnconditionalControlNode::target(control_node),
            ),
        );
    }

    #[inline]
    pub unsafe fn process_phi(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        if FlagValues::CODE_COMMENTS.to_bool() {
            rt::object!(ss = stringstream::construct());
            print_print_node(
                print_str(
                    ostream::shl_i32(
                        print_str(
                            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c"--   ".as_ptr(),
                        ),
                        MaglevGraphLabeller::node_id(Self::graph_labeller(this), node as *const NodeBase),
                    ),
                    c": ".as_ptr(),
                ),
                &PrintNode::new(node as *const NodeBase, false, false),
            );
            {
                rt::temp!(t, string);
                AssemblerBase::record_comment(
                    Self::masm(this) as *mut AssemblerBase,
                    string::to_string_view({
                        stringstream::str(t.p(), ss);
                        t.live()
                    }),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_343_VALUE.p() }),
                );
            }
        }
        let handled_gdbjit = false;
        if !handled_gdbjit && (*this).collect_source_positions {
            // TODO(leszeks): Consider collecting source position in a more memory
            // friendly way, if we don't need the whole graph labeller.
            let provenance =
                MaglevGraphLabeller::get_node_provenance(Self::graph_labeller(this), node as *const NodeBase);
            if (*provenance).position.is_known() {
                SourcePositionTableBuilder::add_position(
                    MaglevCodeGenState::source_position_table_builder(Self::code_gen_state(this)),
                    AssemblerBase::pc_offset((*this).masm as *const AssemblerBase) as usize,
                    (*provenance).position,
                    false,
                    true,
                );
            }
        }
        if FlagValues::MAGLEV_ASSERT_STACK_SIZE.to_bool() {
            MaglevAssembler::assert_stack_size_correct(Self::masm(this));
        }
        // Emit Phi moves before visiting the control node.
        rt::object!(scratch_scope = TemporaryRegisterScope::construct(Self::masm(this)));
        TemporaryRegisterScopeBase::include(
            scratch_scope as *mut TemporaryRegisterScopeBase,
            *RegallocNodeInfo::general_temporaries(
                ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo
            ),
        );
        TemporaryRegisterScopeBase::include_double(
            scratch_scope as *mut TemporaryRegisterScopeBase,
            *RegallocNodeInfo::double_temporaries(
                ValueNode::regalloc_info(node as *const ValueNode) as *mut RegallocNodeInfo
            ),
        );
        Phi::generate_code(node, Self::masm(this), state);
        let value_node = NodeBase::cast_mut::<ValueNode>(node as *mut NodeBase);
        let node_info = ValueNode::regalloc_info(value_node);
        let mut is_spilled = false;
        if !node_info.is_null() && RegallocValueNodeInfo::has_valid_live_range(node_info) {
            is_spilled = RegallocValueNodeInfo::is_spilled(node_info);
        }
        if is_spilled {
            let source = AllocatedOperand::cast_instruction_operand(ValueLocation::operand_mut(
                RegallocValueNodeInfo::result(node_info),
            ));
            // We shouldn't spill nodes which already output to the stack.
            if !InstructionOperand::is_any_stack_slot(&raw const source.base.base) {
                if FlagValues::CODE_COMMENTS.to_bool() {
                    AssemblerBase::record_comment(
                        Self::masm(this) as *mut AssemblerBase,
                        string_view::of(c"--   Spill:"),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_433_VALUE.p() }),
                    );
                }
                if InstructionOperand::is_register(&raw const source.base.base) {
                    MaglevAssembler::move_operand(
                        Self::masm(this),
                        MaglevAssembler::get_stack_slot(Self::masm(this), RegallocValueNodeInfo::spill_slot(node_info)),
                        to_register(&raw const source.base.base),
                    );
                } else {
                    MaglevAssembler::store_float64(
                        Self::masm(this),
                        MaglevAssembler::get_stack_slot(Self::masm(this), RegallocValueNodeInfo::spill_slot(node_info)),
                        to_double_register(&raw const source.base.base),
                    );
                }
            } else {
                // Otherwise, the result source stack slot should be equal to the
                // spill slot.
            }
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn emit_block_end_gap_moves(
        this: *mut Self,
        mut node: *mut UnconditionalControlNode,
        state: *const ProcessingState,
    ) {
        let target = UnconditionalControlNode::target(node);
        if !BasicBlock::has_state(target) {
            AssemblerBase::record_comment(
                Self::masm(this) as *mut AssemblerBase,
                string_view::of(c"--   Target has no state, must be a fallthrough"),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_360_VALUE.p() }),
            );
            return;
        }
        let predecessor_id = BasicBlock::predecessor_id(ProcessingState::block(state));
        rt::object!(temps = TemporaryRegisterScope::construct((*this).masm));
        let scratch = TemporaryRegisterScope::acquire_scratch(temps);
        let double_scratch = TemporaryRegisterScope::acquire_scratch_double(temps);
        // TODO(leszeks): Move these to fields, to allow their data structure
        // allocations to be reused. Will need some sort of state resetting.
        rt::object!(ParallelMoveResolver<Register, false>, register_moves = <ParallelMoveResolver<Register, false>>::construct((*this).masm));
        rt::object!(ParallelMoveResolver<XMMRegister, false>, double_register_moves = <ParallelMoveResolver<XMMRegister, false>>::construct((*this).masm));
        // Remember what registers were assigned to by a Phi, to avoid clobbering
        // them with RegisterMoves.
        let mut registers_set_by_phis = RegListBase::<Register>::new();
        let mut double_registers_set_by_phis = RegListBase::<XMMRegister>::new();
        AssemblerBase::record_comment(
            Self::masm(this) as *mut AssemblerBase,
            string_view::of(c"--   Gap moves:"),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_742_VALUE.p() }),
        );
        if BasicBlock::has_phi(target) {
            let phis = BasicBlock::phis(target);
            let mut begin = <ThreadedListBase<Phi>>::begin_mut(phis);
            let end = <ThreadedListBase<Phi>>::end_mut(phis);
            while !begin.eq(end) {
                'next: {
                    let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin);
                    // Ignore dead phis.
                    // TODO(leszeks): We should remove dead phis entirely and turn this into
                    // a DCHECK.
                    if !ValueNode::has_valid_live_range(phi as *const ValueNode) {
                        if FlagValues::CODE_COMMENTS.to_bool() {
                            rt::object!(ss = stringstream::construct());
                            print_str(
                                ostream::shl_i32(
                                    print_str(
                                        ostream::shl_void(
                                            print_str(
                                                print_instruction_operand(
                                                    print_str(
                                                        (ss as *mut u8).add(offset_of!(stringstream, vptr_16))
                                                            as *mut ostream,
                                                        c"--   * ".as_ptr(),
                                                    ),
                                                    NodeBase::input_mut(
                                                        &raw mut (*phi).base.base,
                                                        BasicBlock::predecessor_id(ProcessingState::block(state)),
                                                    )
                                                    .operand(),
                                                ),
                                                c" → ".as_ptr(),
                                            ),
                                            target as *const rt::c_void,
                                        ),
                                        c" (n".as_ptr(),
                                    ),
                                    MaglevGraphLabeller::node_id(
                                        Self::graph_labeller(this),
                                        &raw const (*phi).base.base,
                                    ),
                                ),
                                c") [DEAD]".as_ptr(),
                            );
                            {
                                rt::temp!(t, string);
                                AssemblerBase::record_comment(
                                    Self::masm(this) as *mut AssemblerBase,
                                    string::to_string_view({
                                        stringstream::str(t.p(), ss);
                                        t.live()
                                    }),
                                    SourceLocation::current(source_location {
                                        __ptr: SOURCE_LOCATION_IMPL_798_VALUE.p(),
                                    }),
                                );
                            }
                        }
                        break 'next;
                    }
                    let input = NodeBase::input_mut(
                        &raw mut (*phi).base.base,
                        BasicBlock::predecessor_id(ProcessingState::block(state)),
                    );
                    let input_node = input.node();
                    let source = *input.operand();
                    let target_operand = AllocatedOperand::cast_instruction_operand(ValueLocation::operand_mut(
                        Node::result(phi as *mut Node),
                    ));
                    if FlagValues::CODE_COMMENTS.to_bool() {
                        rt::object!(ss = stringstream::construct());
                        print_str(
                            ostream::shl_i32(
                                print_str(
                                    ostream::shl_void(
                                        print_str(
                                            print_instruction_operand(
                                                print_str(
                                                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16))
                                                        as *mut ostream,
                                                    c"--   * ".as_ptr(),
                                                ),
                                                &raw const source,
                                            ),
                                            c" → ".as_ptr(),
                                        ),
                                        target as *const rt::c_void,
                                    ),
                                    c" (n".as_ptr(),
                                ),
                                MaglevGraphLabeller::node_id(Self::graph_labeller(this), &raw const (*phi).base.base),
                            ),
                            c")".as_ptr(),
                        );
                        {
                            rt::temp!(t, string);
                            AssemblerBase::record_comment(
                                Self::masm(this) as *mut AssemblerBase,
                                string::to_string_view({
                                    stringstream::str(t.p(), ss);
                                    t.live()
                                }),
                                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_437_VALUE.p() }),
                            );
                        }
                    }
                    if ValueNode::use_double_register(phi as *const ValueNode) {
                        <ParallelMoveResolver<XMMRegister, false>>::record_move(
                            double_register_moves,
                            input_node,
                            source,
                            target_operand,
                            false,
                        );
                    } else {
                        <ParallelMoveResolver<Register, false>>::record_move(
                            register_moves,
                            input_node,
                            source,
                            target_operand,
                            NeedsDecompression::DoesNotNeedDecompression
                                != NeedsDecompression::DoesNotNeedDecompression,
                        );
                    }
                    if InstructionOperand::is_any_register(&raw const target_operand.base.base) {
                        if ValueNode::use_double_register(phi as *const ValueNode) {
                            RegListBase::<XMMRegister>::set(
                                &raw mut double_registers_set_by_phis,
                                target_operand.base.get_double_register(),
                            );
                        } else {
                            RegListBase::<Register>::set(
                                &raw mut registers_set_by_phis,
                                target_operand.base.get_register(),
                            );
                        }
                    }
                }
                <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin);
            }
        }
        MergePointRegisterState::for_each_general_register(
            MergePointInterpreterFrameState::register_state(BasicBlock::state(target)),
            {
                let registers_set_by_phis = &raw const registers_set_by_phis;
                move |reg: Register, state: *mut RegisterState| {
                    // Don't clobber registers set by a Phi.
                    if (*registers_set_by_phis).has(reg) {
                        return;
                    }
                    let mut node = std::ptr::null_mut::<ValueNode>();
                    let mut merge = std::ptr::null_mut::<RegisterMerge>();
                    if load_merge_state_value_node(*state, &raw mut node, &raw mut merge) {
                        let source = *RegisterMerge::operand(merge, predecessor_id as usize);
                        if FlagValues::CODE_COMMENTS.to_bool() {
                            rt::object!(ss = stringstream::construct());
                            print_register::<Register>(
                                print_str(
                                    print_instruction_operand(
                                        print_str(
                                            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                            c"--   * ".as_ptr(),
                                        ),
                                        &raw const source,
                                    ),
                                    c" → ".as_ptr(),
                                ),
                                reg,
                            );
                            {
                                rt::temp!(t, string);
                                AssemblerBase::record_comment(
                                    Self::masm(this) as *mut AssemblerBase,
                                    string::to_string_view({
                                        stringstream::str(t.p(), ss);
                                        t.live()
                                    }),
                                    SourceLocation::current(source_location {
                                        __ptr: SOURCE_LOCATION_IMPL_394_VALUE.p(),
                                    }),
                                );
                            }
                        }
                        <ParallelMoveResolver<Register, false>>::record_move_target_reg(
                            register_moves,
                            node,
                            source,
                            reg,
                            NeedsDecompression::DoesNotNeedDecompression,
                        );
                    }
                }
            },
        );
        <ParallelMoveResolver<Register, false>>::emit_moves(register_moves, scratch);
        AssemblerBase::record_comment(
            Self::masm(this) as *mut AssemblerBase,
            string_view::of(c"--   Double gap moves:"),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_868_VALUE.p() }),
        );
        MergePointRegisterState::for_each_double_register(
            MergePointInterpreterFrameState::register_state(BasicBlock::state(target)),
            {
                let double_registers_set_by_phis = &raw const double_registers_set_by_phis;
                move |reg: XMMRegister, state: *mut RegisterState| {
                    // Don't clobber registers set by a Phi.
                    if (*double_registers_set_by_phis).has(reg) {
                        return;
                    }
                    let mut node = std::ptr::null_mut::<ValueNode>();
                    let mut merge = std::ptr::null_mut::<RegisterMerge>();
                    if load_merge_state_value_node(*state, &raw mut node, &raw mut merge) {
                        let source = *RegisterMerge::operand(merge, predecessor_id as usize);
                        if FlagValues::CODE_COMMENTS.to_bool() {
                            rt::object!(ss = stringstream::construct());
                            print_register::<XMMRegister>(
                                print_str(
                                    print_instruction_operand(
                                        print_str(
                                            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                            c"--   * ".as_ptr(),
                                        ),
                                        &raw const source,
                                    ),
                                    c" → ".as_ptr(),
                                ),
                                reg,
                            );
                            {
                                rt::temp!(t, string);
                                AssemblerBase::record_comment(
                                    Self::masm(this) as *mut AssemblerBase,
                                    string::to_string_view({
                                        stringstream::str(t.p(), ss);
                                        t.live()
                                    }),
                                    SourceLocation::current(source_location {
                                        __ptr: SOURCE_LOCATION_IMPL_144_VALUE.p(),
                                    }),
                                );
                            }
                        }
                        <ParallelMoveResolver<XMMRegister, false>>::record_move_target_reg(
                            double_register_moves,
                            node,
                            source,
                            reg,
                            NeedsDecompression::DoesNotNeedDecompression,
                        );
                    }
                }
            },
        );
        <ParallelMoveResolver<XMMRegister, false>>::emit_moves(double_register_moves, double_scratch);
    }

    #[inline]
    pub unsafe fn masm(this: *const Self) -> *mut MaglevAssembler { (*this).masm }

    #[inline]
    pub unsafe fn code_gen_state(this: *const Self) -> *mut MaglevCodeGenState {
        MaglevAssembler::code_gen_state(Self::masm(this))
    }

    #[inline]
    pub unsafe fn graph_labeller(this: *const Self) -> *mut MaglevGraphLabeller {
        MaglevCodeGenState::graph_labeller(Self::code_gen_state(this))
    }

    #[inline]
    pub unsafe fn patch_jumps_switch(this: *mut Self, node: *mut Switch) {
        let switch_node = NodeBase::cast_mut::<Switch>(node as *mut NodeBase);
        let targets = Switch::targets(switch_node);
        let mut i: i32 = 0;
        while i < Switch::size(switch_node) {
            BasicBlockRef::set_block_ptr(
                targets.offset(i as isize),
                MaglevCodeGenState::real_jump_target(
                    Self::code_gen_state(this),
                    BasicBlockRef::block_ptr(targets.offset(i as isize)),
                ),
            );
            i += 1;
        }
        if Switch::has_fallthrough(switch_node) {
            Switch::set_fallthrough(
                switch_node,
                MaglevCodeGenState::real_jump_target(Self::code_gen_state(this), Switch::fallthrough(switch_node)),
            );
        }
    }

    #[inline]
    pub unsafe fn compute_deferred(this: *mut Self, graph: *mut Graph) -> i32 {
        let mut deferred_count: i32 = 0;
        // Propagate deferredness: If a block is deferred, defer all its successors,
        // except if a successor has another predecessor which is not deferred.

        // In addition, if all successors of a block are deferred, defer it too.

        // Work queue is a queue of blocks which are deferred, so we'll need to
        // check whether to defer their successors and predecessors.
        rt::local!(
            SmallZoneVector<*mut BasicBlock, 32>,
            work_queue = SmallZoneVector::<*mut BasicBlock, 32>::construct::<{ INLINE_SIZE_32 }>((*this).zone)
        );
        let mut block_it = Graph::begin(graph);
        while block_it != Graph::end(graph) {
            let mut block = *block_it;
            if BasicBlock::is_deferred(block) {
                deferred_count = deferred_count.wrapping_add(1);
                SmallVectorZoneAllocator::<*mut BasicBlock, 32>::emplace_back(
                    work_queue as *mut SmallVectorZoneAllocator<*mut BasicBlock, 32>,
                    &raw mut block,
                );
            }
            block_it = block_it.add(1);
        }
        // The algorithm below is O(N * e^2) where e is the maximum number of
        // predecessors / successors. We check whether we should defer a block at
        // most e times. When doing the check, we check each predecessor / successor
        // once.
        while !SmallVectorZoneAllocator::<*mut BasicBlock, 32>::empty(
            work_queue as *const SmallVectorZoneAllocator<*mut BasicBlock, 32>,
        ) {
            let mut block = *SmallVectorZoneAllocator::<*mut BasicBlock, 32>::back_mut(
                work_queue as *mut SmallVectorZoneAllocator<*mut BasicBlock, 32>,
            );
            SmallVectorZoneAllocator::<*mut BasicBlock, 32>::pop_back(
                work_queue as *mut SmallVectorZoneAllocator<*mut BasicBlock, 32>,
                1,
            );
            // Check if we should defer any successor.
            BasicBlock::for_each_successor(block, {
                let deferred_count = &raw mut deferred_count;
                move |mut successor: *mut BasicBlock| {
                    if BasicBlock::is_deferred(successor) {
                        return;
                    }
                    let mut should_defer = true;
                    BasicBlock::for_each_predecessor(successor, {
                        let should_defer = &raw mut should_defer;
                        move |predecessor: *mut BasicBlock| {
                            if !BasicBlock::is_deferred(predecessor) {
                                *should_defer = false;
                            }
                        }
                    });
                    if should_defer {
                        *deferred_count = (*deferred_count).wrapping_add(1);
                        SmallVectorZoneAllocator::<*mut BasicBlock, 32>::emplace_back(
                            work_queue as *mut SmallVectorZoneAllocator<*mut BasicBlock, 32>,
                            &raw mut successor,
                        );
                        BasicBlock::set_deferred(successor, true);
                    }
                }
            });
            // Check if we should defer any predecessor.
            BasicBlock::for_each_predecessor(block, {
                let deferred_count = &raw mut deferred_count;
                move |mut predecessor: *mut BasicBlock| {
                    if BasicBlock::is_deferred(predecessor) {
                        return;
                    }
                    let mut should_defer = true;
                    BasicBlock::for_each_successor(predecessor, {
                        let should_defer = &raw mut should_defer;
                        move |successor: *mut BasicBlock| {
                            if !BasicBlock::is_deferred(successor) {
                                *should_defer = false;
                            }
                        }
                    });
                    if should_defer {
                        *deferred_count = (*deferred_count).wrapping_add(1);
                        SmallVectorZoneAllocator::<*mut BasicBlock, 32>::emplace_back(
                            work_queue as *mut SmallVectorZoneAllocator<*mut BasicBlock, 32>,
                            &raw mut predecessor,
                        );
                        BasicBlock::set_deferred(predecessor, true);
                    }
                }
            });
        }
        deferred_count
    }
}

pub trait PatchJumps<NodeT>: Sized {
    unsafe fn patch_jumps(this: *mut MaglevCodeGeneratingNodeProcessor, node: *mut NodeT);
}

pub trait GenerateCode: Sized {
    unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState);
}

pub trait GenerateCode_2: Sized {
    unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState);
}

pub trait GenerateCode_5: Sized {
    unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState);
}

pub trait GenerateCode_4: Sized {
    unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState);
}

pub trait GenerateCode_3: Sized {
    unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState);
}

pub trait ProcessValue_3: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ProcessValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ProcessValue_2: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ProcessValue_4: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ProcessValue_5: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ProcessValue_6: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

impl<NodeT: Copy> ProcessWithState<NodeT, ()> for MaglevCodeGeneratingNodeProcessor
where
    NodeT: ProcessValue + GenerateCode + ProcessValue_2,
{
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeT, state: *const ProcessingState) -> ProcessResult {
        MaglevCodeGeneratingNodeProcessor::process::<NodeT>(this, node, state)
    }
}

rt::forward!(MaglevCodeGeneratingNodeProcessor as PatchJumps<BranchIfFloat64Compare>: patch_jumps(this: *mut Self, node: *mut BranchIfFloat64Compare) = Self::patch_jumps::<BranchIfFloat64Compare>);
rt::forward!(MaglevCodeGeneratingNodeProcessor as PatchJumps<BranchIfFloat64IsHole>: patch_jumps(this: *mut Self, node: *mut BranchIfFloat64IsHole) = Self::patch_jumps::<BranchIfFloat64IsHole>);
rt::forward!(MaglevCodeGeneratingNodeProcessor as PatchJumps<BranchIfFloat64IsUndefinedOrHole>: patch_jumps(this: *mut Self, node: *mut BranchIfFloat64IsUndefinedOrHole) = Self::patch_jumps::<BranchIfFloat64IsUndefinedOrHole>);
rt::forward!(MaglevCodeGeneratingNodeProcessor as PatchJumps<BranchIfFloat64ToBooleanTrue>: patch_jumps(this: *mut Self, node: *mut BranchIfFloat64ToBooleanTrue) = Self::patch_jumps::<BranchIfFloat64ToBooleanTrue>);
rt::forward!(MaglevCodeGeneratingNodeProcessor as PatchJumps<BranchIfHoleyFloat64ToBooleanTrue>: patch_jumps(this: *mut Self, node: *mut BranchIfHoleyFloat64ToBooleanTrue) = Self::patch_jumps::<BranchIfHoleyFloat64ToBooleanTrue>);
rt::forward!(MaglevCodeGeneratingNodeProcessor as PatchJumps<BranchIfInt32BitwiseAndNonZero>: patch_jumps(this: *mut Self, node: *mut BranchIfInt32BitwiseAndNonZero) = Self::patch_jumps::<BranchIfInt32BitwiseAndNonZero>);
rt::forward!(MaglevCodeGeneratingNodeProcessor as PatchJumps<BranchIfInt32Compare>: patch_jumps(this: *mut Self, node: *mut BranchIfInt32Compare) = Self::patch_jumps::<BranchIfInt32Compare>);
rt::forward!(MaglevCodeGeneratingNodeProcessor as PatchJumps<BranchIfInt32ToBooleanTrue>: patch_jumps(this: *mut Self, node: *mut BranchIfInt32ToBooleanTrue) = Self::patch_jumps::<BranchIfInt32ToBooleanTrue>);
rt::forward!(MaglevCodeGeneratingNodeProcessor as PatchJumps<BranchIfIntPtrToBooleanTrue>: patch_jumps(this: *mut Self, node: *mut BranchIfIntPtrToBooleanTrue) = Self::patch_jumps::<BranchIfIntPtrToBooleanTrue>);
rt::forward!(MaglevCodeGeneratingNodeProcessor as PatchJumps<BranchIfJSReceiver>: patch_jumps(this: *mut Self, node: *mut BranchIfJSReceiver) = Self::patch_jumps::<BranchIfJSReceiver>);
rt::forward!(MaglevCodeGeneratingNodeProcessor as PatchJumps<BranchIfReferenceEqual>: patch_jumps(this: *mut Self, node: *mut BranchIfReferenceEqual) = Self::patch_jumps::<BranchIfReferenceEqual>);
rt::forward!(MaglevCodeGeneratingNodeProcessor as PatchJumps<BranchIfRootConstant>: patch_jumps(this: *mut Self, node: *mut BranchIfRootConstant) = Self::patch_jumps::<BranchIfRootConstant>);
rt::forward!(MaglevCodeGeneratingNodeProcessor as PatchJumps<BranchIfSmi>: patch_jumps(this: *mut Self, node: *mut BranchIfSmi) = Self::patch_jumps::<BranchIfSmi>);
rt::forward!(MaglevCodeGeneratingNodeProcessor as PatchJumps<BranchIfToBooleanTrue>: patch_jumps(this: *mut Self, node: *mut BranchIfToBooleanTrue) = Self::patch_jumps::<BranchIfToBooleanTrue>);
rt::forward!(MaglevCodeGeneratingNodeProcessor as PatchJumps<BranchIfTypedArrayBounds>: patch_jumps(this: *mut Self, node: *mut BranchIfTypedArrayBounds) = Self::patch_jumps::<BranchIfTypedArrayBounds>);
rt::forward!(MaglevCodeGeneratingNodeProcessor as PatchJumps<BranchIfUint32Compare>: patch_jumps(this: *mut Self, node: *mut BranchIfUint32Compare) = Self::patch_jumps::<BranchIfUint32Compare>);
rt::forward!(MaglevCodeGeneratingNodeProcessor as PatchJumps<BranchIfUndefinedOrNull>: patch_jumps(this: *mut Self, node: *mut BranchIfUndefinedOrNull) = Self::patch_jumps::<BranchIfUndefinedOrNull>);
rt::forward!(MaglevCodeGeneratingNodeProcessor as PatchJumps<BranchIfUndetectable>: patch_jumps(this: *mut Self, node: *mut BranchIfUndetectable) = Self::patch_jumps::<BranchIfUndetectable>);
rt::forward!(MaglevCodeGeneratingNodeProcessor as PatchJumps<Switch>: patch_jumps(this: *mut Self, node: *mut Switch) = Self::patch_jumps_switch);

pub unsafe fn get_frame_count(mut deopt_frame: *const DeoptFrame) -> FrameCount {
    let mut total: i32 = 0;
    let mut js_frame: i32 = 0;
    loop {
        if DeoptFrame::is_js_frame(deopt_frame) {
            js_frame = js_frame.wrapping_add(1);
        }
        total = total.wrapping_add(1);
        deopt_frame = DeoptFrame::parent(deopt_frame);
        if deopt_frame.is_null() {
            break;
        }
    }
    FrameCount { total_frame_count: total, js_frame_count: js_frame }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevFrameTranslationBuilder {
    pub local_isolate: *mut LocalIsolate,
    pub masm: *mut MaglevAssembler,
    pub translation_array_builder: *mut FrameTranslationBuilder,
    pub protected_deopt_literals: *mut IdentityMap<i32, DefaultAllocationPolicy>,
    pub deopt_literals: *mut IdentityMap<i32, DefaultAllocationPolicy>,
    pub protected_deopt_literals_vector: *mut ZoneVector<Handle<TrustedObject>>,
    pub deopt_literals_vector: *mut ZoneVector<Handle<Object>>,
    pub object_ids: vector<isize, allocator<isize>>,
}

impl MaglevFrameTranslationBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::<isize, allocator<isize>>::destroy(&raw mut (*this).object_ids); }

    #[inline]
    pub unsafe fn new(
        local_isolate: *mut LocalIsolate,
        masm: *mut MaglevAssembler,
        translation_array_builder: *mut FrameTranslationBuilder,
        protected_deopt_literals: *mut IdentityMap<i32, DefaultAllocationPolicy>,
        deopt_literals: *mut IdentityMap<i32, DefaultAllocationPolicy>,
        protected_deopt_literals_vector: *mut ZoneVector<Handle<TrustedObject>>,
        deopt_literals_vector: *mut ZoneVector<Handle<Object>>,
    ) -> Self {
        Self {
            local_isolate,
            masm,
            translation_array_builder,
            protected_deopt_literals,
            deopt_literals,
            protected_deopt_literals_vector,
            deopt_literals_vector,
            object_ids: vector::<isize, allocator<isize>>::with_n(10),
        }
    }

    #[inline]
    pub unsafe fn build_eager_deopt(this: *mut Self, deopt_info: *mut EagerDeoptInfo) {
        Self::build_begin_deopt(this, deopt_info as *mut DeoptInfo);
        let mut current_input_location =
            DeoptInfo::input_locations(deopt_info as *const DeoptInfo) as *const InputLocation;
        let virtual_objects = DeoptFrame::get_virtual_objects(DeoptInfo::top_frame_mut(deopt_info as *mut DeoptInfo));
        Self::recursive_build_deopt_frame(
            this,
            DeoptInfo::top_frame_mut(deopt_info as *mut DeoptInfo),
            &raw mut current_input_location,
            &raw const virtual_objects,
        );
        let _cmp = cmp_eq_impl_9::<InputLocation>(
            current_input_location,
            DeoptInfo::input_locations_end(deopt_info as *const DeoptInfo),
        );
        rt::check!(_cmp, v8_fatal, c"current_input_location == deopt_info->input_locations_end()");
    }

    #[inline]
    pub unsafe fn build_lazy_deopt(this: *mut Self, deopt_info: *mut LazyDeoptInfo) {
        Self::build_begin_deopt(this, deopt_info as *mut DeoptInfo);
        let mut current_input_location =
            DeoptInfo::input_locations(deopt_info as *const DeoptInfo) as *const InputLocation;
        let virtual_objects = DeoptFrame::get_virtual_objects(DeoptInfo::top_frame_mut(deopt_info as *mut DeoptInfo));
        if !DeoptFrame::parent_mut(DeoptInfo::top_frame_mut(deopt_info as *mut DeoptInfo)).is_null() {
            // Deopt input locations are in the order of deopt frame emission, so
            // update the pointer after emitting the parent frame.
            Self::recursive_build_deopt_frame(
                this,
                DeoptFrame::parent_mut(DeoptInfo::top_frame_mut(deopt_info as *mut DeoptInfo)),
                &raw mut current_input_location,
                &raw const virtual_objects,
            );
        }
        let top_frame = DeoptInfo::top_frame_mut(deopt_info as *mut DeoptInfo) as *const DeoptFrame;
        match DeoptFrame::type_(top_frame) {
            FrameType::InterpretedFrame => {
                Self::build_single_deopt_frame_with_result_location(
                    this,
                    DeoptFrame::as_interpreted(top_frame),
                    &raw mut current_input_location,
                    &raw const virtual_objects,
                    LazyDeoptInfo::result_location(deopt_info),
                    LazyDeoptInfo::result_size(deopt_info),
                );
            }
            FrameType::InlinedArgumentsFrame => {
                // The inlined arguments frame can never be the top frame.
                unreachable!();
            }
            FrameType::ConstructInvokeStubFrame => {
                Self::build_single_deopt_frame_construct_invoke_stub_deopt_frame(
                    this,
                    DeoptFrame::as_construct_stub(top_frame),
                    &raw mut current_input_location,
                    &raw const virtual_objects,
                );
            }
            FrameType::BuiltinContinuationFrame => {
                Self::build_single_deopt_frame_builtin_continuation_deopt_frame(
                    this,
                    DeoptFrame::as_builtin_continuation(top_frame),
                    &raw mut current_input_location,
                    &raw const virtual_objects,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn deopt_stack_slot_index_from_fp_offset(this: *mut Self, offset: i32) -> i32 {
        1 - offset / SYSTEM_POINTER_SIZE
    }

    #[inline]
    pub unsafe fn deopt_stack_slot_from_stack_slot(this: *mut Self, operand: AllocatedOperand) -> i32 {
        Self::deopt_stack_slot_index_from_fp_offset(
            this,
            MaglevAssembler::get_frame_pointer_offset_for_stack_slot((*this).masm, operand),
        )
    }

    #[inline]
    pub unsafe fn build_begin_deopt(this: *mut Self, deopt_info: *mut DeoptInfo) {
        vector::<isize, allocator<isize>>::clear(&raw mut (*this).object_ids);
        let FrameCount { total_frame_count: frame_count, js_frame_count: jsframe_count } =
            get_frame_count(DeoptInfo::top_frame_mut(deopt_info));
        DeoptInfo::set_translation_index(
            deopt_info,
            FrameTranslationBuilder::begin_translation(
                (*this).translation_array_builder,
                frame_count,
                jsframe_count,
                (*DeoptInfo::feedback_to_update(deopt_info)).is_valid(),
            ),
        );
        if (*DeoptInfo::feedback_to_update(deopt_info)).is_valid() {
            FrameTranslationBuilder::add_update_feedback(
                (*this).translation_array_builder,
                Self::get_deopt_literal(
                    this,
                    TaggedObject::from_tagged_impl(
                        (*DeoptInfo::feedback_to_update(deopt_info)).vector.deref().base.base,
                    ),
                ),
                FeedbackSource::index(DeoptInfo::feedback_to_update(deopt_info)),
            );
        }
    }

    #[inline]
    pub unsafe fn recursive_build_deopt_frame(
        this: *mut Self,
        frame: *const DeoptFrame,
        current_input_location: *mut *const InputLocation,
        virtual_objects: *const VirtualObjectList,
    ) {
        if !DeoptFrame::parent(frame).is_null() {
            // Deopt input locations are in the order of deopt frame emission, so
            // update the pointer after emitting the parent frame.
            Self::recursive_build_deopt_frame(this, DeoptFrame::parent(frame), current_input_location, virtual_objects);
        }
        match DeoptFrame::type_(frame) {
            FrameType::InterpretedFrame => {
                Self::build_single_deopt_frame(
                    this,
                    DeoptFrame::as_interpreted(frame),
                    current_input_location,
                    virtual_objects,
                );
            }
            FrameType::InlinedArgumentsFrame => {
                Self::build_single_deopt_frame_inlined_arguments_deopt_frame(
                    this,
                    DeoptFrame::as_inlined_arguments(frame),
                    current_input_location,
                    virtual_objects,
                );
            }
            FrameType::ConstructInvokeStubFrame => {
                Self::build_single_deopt_frame_construct_invoke_stub_deopt_frame(
                    this,
                    DeoptFrame::as_construct_stub(frame),
                    current_input_location,
                    virtual_objects,
                );
            }
            FrameType::BuiltinContinuationFrame => {
                Self::build_single_deopt_frame_builtin_continuation_deopt_frame(
                    this,
                    DeoptFrame::as_builtin_continuation(frame),
                    current_input_location,
                    virtual_objects,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn build_single_deopt_frame_with_result_location(
        this: *mut Self,
        frame: *const InterpretedDeoptFrame,
        current_input_location: *mut *const InputLocation,
        virtual_objects: *const VirtualObjectList,
        result_location: bytecode_register::Register,
        result_size: i32,
    ) {
        let return_offset = InterpretedDeoptFrame::compute_return_offset(frame, result_location, result_size);
        FrameTranslationBuilder::begin_interpreted_frame(
            (*this).translation_array_builder,
            InterpretedDeoptFrame::bytecode_position(frame),
            Self::get_deopt_literal_heap_object_ref(
                this,
                DeoptFrame::get_shared_function_info(frame as *const DeoptFrame).base,
            ),
            Self::get_protected_deopt_literal(
                this,
                <Tagged<TrustedObject>>::from_tagged::<BytecodeArray>(
                    BytecodeArrayRef::object(&DeoptFrame::get_bytecode_array(frame as *const DeoptFrame)).deref(),
                ),
            ),
            MaglevCompilationUnit::register_count(InterpretedDeoptFrame::unit(frame)) as u32,
            return_offset,
            result_size,
        );
        Self::build_deopt_frame_values(
            this,
            InterpretedDeoptFrame::unit(frame),
            InterpretedDeoptFrame::frame_state(frame),
            InterpretedDeoptFrame::closure(frame),
            current_input_location,
            virtual_objects,
        );
    }

    #[inline]
    pub unsafe fn build_single_deopt_frame(
        this: *mut Self,
        frame: *const InterpretedDeoptFrame,
        current_input_location: *mut *const InputLocation,
        virtual_objects: *const VirtualObjectList,
    ) {
        // Returns offset/count is used for updating an accumulator or register
        // after a lazy deopt -- this function is overloaded to allow them to be
        // passed in.
        let return_offset: i32 = 0;
        let return_count: i32 = 0;
        FrameTranslationBuilder::begin_interpreted_frame(
            (*this).translation_array_builder,
            InterpretedDeoptFrame::bytecode_position(frame),
            Self::get_deopt_literal_heap_object_ref(
                this,
                DeoptFrame::get_shared_function_info(frame as *const DeoptFrame).base,
            ),
            Self::get_protected_deopt_literal(
                this,
                <Tagged<TrustedObject>>::from_tagged::<BytecodeArray>(
                    BytecodeArrayRef::object(&DeoptFrame::get_bytecode_array(frame as *const DeoptFrame)).deref(),
                ),
            ),
            MaglevCompilationUnit::register_count(InterpretedDeoptFrame::unit(frame)) as u32,
            return_offset,
            return_count,
        );
        Self::build_deopt_frame_values(
            this,
            InterpretedDeoptFrame::unit(frame),
            InterpretedDeoptFrame::frame_state(frame),
            InterpretedDeoptFrame::closure(frame),
            current_input_location,
            virtual_objects,
        );
    }

    #[inline]
    pub unsafe fn build_single_deopt_frame_inlined_arguments_deopt_frame(
        this: *mut Self,
        frame: *const InlinedArgumentsDeoptFrame,
        current_input_location: *mut *const InputLocation,
        virtual_objects: *const VirtualObjectList,
    ) {
        FrameTranslationBuilder::begin_inlined_extra_arguments(
            (*this).translation_array_builder,
            Self::get_deopt_literal_heap_object_ref(
                this,
                DeoptFrame::get_shared_function_info(frame as *const DeoptFrame).base,
            ),
            InlinedArgumentsDeoptFrame::arguments(frame).size() as u32,
            BytecodeArrayRef::parameter_count(&DeoptFrame::get_bytecode_array(frame as *const DeoptFrame)) as u32,
        );
        // Closure
        Self::build_deopt_frame_single_value(
            this,
            InlinedArgumentsDeoptFrame::closure(frame),
            current_input_location,
            virtual_objects,
        );
        // Arguments
        // TODO(victorgomes): Technically we don't need all arguments, only the
        // extra ones. But doing this at the moment, since it matches the
        // TurboFan behaviour.
        let range = InlinedArgumentsDeoptFrame::arguments(frame);
        for value in rt::values(range.begin(), range.end()) {
            Self::build_deopt_frame_single_value(this, value, current_input_location, virtual_objects);
        }
    }

    #[inline]
    pub unsafe fn build_single_deopt_frame_construct_invoke_stub_deopt_frame(
        this: *mut Self,
        frame: *const ConstructInvokeStubDeoptFrame,
        current_input_location: *mut *const InputLocation,
        virtual_objects: *const VirtualObjectList,
    ) {
        FrameTranslationBuilder::begin_construct_invoke_stub_frame(
            (*this).translation_array_builder,
            Self::get_deopt_literal_heap_object_ref(
                this,
                DeoptFrame::get_shared_function_info(frame as *const DeoptFrame).base,
            ),
        );
        // Implicit receiver
        Self::build_deopt_frame_single_value(
            this,
            ConstructInvokeStubDeoptFrame::receiver(frame),
            current_input_location,
            virtual_objects,
        );
        // Context
        Self::build_deopt_frame_single_value(
            this,
            ConstructInvokeStubDeoptFrame::context(frame),
            current_input_location,
            virtual_objects,
        );
    }

    #[inline]
    pub unsafe fn build_single_deopt_frame_builtin_continuation_deopt_frame(
        this: *mut Self,
        frame: *const BuiltinContinuationDeoptFrame,
        current_input_location: *mut *const InputLocation,
        virtual_objects: *const VirtualObjectList,
    ) {
        let bailout_id = Builtins::GetContinuationBytecodeOffset(*BuiltinContinuationDeoptFrame::builtin_id(frame));
        let literal_id = Self::get_deopt_literal_heap_object_ref(
            this,
            DeoptFrame::get_shared_function_info(frame as *const DeoptFrame).base,
        );
        if BuiltinContinuationDeoptFrame::is_javascript(frame) {
            FrameTranslationBuilder::begin_java_script_builtin_continuation_frame(
                (*this).translation_array_builder,
                bailout_id,
                literal_id,
                BuiltinContinuationDeoptFrame::translation_height(frame) as u32,
            );
        } else {
            FrameTranslationBuilder::begin_builtin_continuation_frame(
                (*this).translation_array_builder,
                bailout_id,
                literal_id,
                BuiltinContinuationDeoptFrame::translation_height(frame) as u32,
            );
        }
        // Closure
        if BuiltinContinuationDeoptFrame::is_javascript(frame) {
            FrameTranslationBuilder::store_literal(
                (*this).translation_array_builder,
                Self::get_deopt_literal_heap_object_ref(
                    this,
                    BuiltinContinuationDeoptFrame::javascript_target(frame).base.base.base,
                ),
            );
        } else {
            FrameTranslationBuilder::store_optimized_out((*this).translation_array_builder);
        }
        // Parameters. For stubs, this is the parameters in the expected order (the
        // first N parameters are in registers, then remaining parameters are stack
        // parameters). For JS continuations, this is the stack parameters only,
        // with the JS trampoline's register parameters handled second. This is
        // because JS frame iteration requires the receiver to be the first
        // parameter.
        let range = BuiltinContinuationDeoptFrame::parameters(frame);
        for value in rt::values(range.begin(), range.end()) {
            Self::build_deopt_frame_single_value(this, value, current_input_location, virtual_objects);
        }
        if BuiltinContinuationDeoptFrame::is_javascript(frame) {
            // Fixed register parameters for JS frames.
            // JAVA_SCRIPT_CALL_TARGET_REGISTER
            FrameTranslationBuilder::store_literal(
                (*this).translation_array_builder,
                Self::get_deopt_literal_heap_object_ref(
                    this,
                    BuiltinContinuationDeoptFrame::javascript_target(frame).base.base.base,
                ),
            );
            // JAVA_SCRIPT_CALL_NEW_TARGET_REGISTER
            FrameTranslationBuilder::store_literal(
                (*this).translation_array_builder,
                Self::get_deopt_literal(
                    this,
                    TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_local_isolate((*this).local_isolate).undefined_value().base.base.base,
                    ),
                ),
            );
            // JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER
            FrameTranslationBuilder::store_literal(
                (*this).translation_array_builder,
                Self::get_deopt_literal(
                    this,
                    TaggedObject::from_tagged_impl(
                        Smi::from_int(Builtins::GetStackParameterCount(*BuiltinContinuationDeoptFrame::builtin_id(
                            frame,
                        )))
                        .base,
                    ),
                ),
            );
            // JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER
            FrameTranslationBuilder::store_literal(
                (*this).translation_array_builder,
                Self::get_deopt_literal(
                    this,
                    TaggedObject::from_tagged_impl(
                        Smi::from_int(*JSDispatchHandle::value(INVALID_DISPATCH_HANDLE_STATIC.p()) as i32).base,
                    ),
                ),
            );
        }
        // Context
        let value = BuiltinContinuationDeoptFrame::context(frame);
        Self::build_deopt_frame_single_value(this, value, current_input_location, virtual_objects);
    }

    #[inline]
    pub unsafe fn build_deopt_store_register(
        this: *mut Self,
        operand: *const AllocatedOperand,
        repr: ValueRepresentation,
    ) {
        match repr {
            ValueRepresentation::IntPtr => {
                FrameTranslationBuilder::store_int_ptr_register(
                    (*this).translation_array_builder,
                    (*operand).base.get_register(),
                );
            }
            ValueRepresentation::Tagged => {
                FrameTranslationBuilder::store_register(
                    (*this).translation_array_builder,
                    (*operand).base.get_register(),
                );
            }
            ValueRepresentation::Int32 => {
                FrameTranslationBuilder::store_int32_register(
                    (*this).translation_array_builder,
                    (*operand).base.get_register(),
                );
            }
            ValueRepresentation::Uint32 => {
                FrameTranslationBuilder::store_uint32_register(
                    (*this).translation_array_builder,
                    (*operand).base.get_register(),
                );
            }
            ValueRepresentation::Float64 => {
                FrameTranslationBuilder::store_double_register(
                    (*this).translation_array_builder,
                    (*operand).base.get_double_register(),
                );
            }
            ValueRepresentation::HoleyFloat64 => {
                FrameTranslationBuilder::store_holey_double_register(
                    (*this).translation_array_builder,
                    (*operand).base.get_double_register(),
                );
            }
            ValueRepresentation::RawPtr | ValueRepresentation::None => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn build_deopt_store_stack_slot(this: *mut Self, operand: AllocatedOperand, repr: ValueRepresentation) {
        let stack_slot = Self::deopt_stack_slot_from_stack_slot(this, operand);
        match repr {
            ValueRepresentation::IntPtr => {
                FrameTranslationBuilder::store_int_ptr_stack_slot((*this).translation_array_builder, stack_slot);
            }
            ValueRepresentation::Tagged => {
                FrameTranslationBuilder::store_stack_slot((*this).translation_array_builder, stack_slot);
            }
            ValueRepresentation::Int32 => {
                FrameTranslationBuilder::store_int32_stack_slot((*this).translation_array_builder, stack_slot);
            }
            ValueRepresentation::Uint32 => {
                FrameTranslationBuilder::store_uint32_stack_slot((*this).translation_array_builder, stack_slot);
            }
            ValueRepresentation::Float64 => {
                FrameTranslationBuilder::store_double_stack_slot((*this).translation_array_builder, stack_slot);
            }
            ValueRepresentation::HoleyFloat64 => {
                FrameTranslationBuilder::store_holey_double_stack_slot((*this).translation_array_builder, stack_slot);
            }
            ValueRepresentation::RawPtr | ValueRepresentation::None => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn get_duplicated_id(this: *mut Self, id: isize) -> i32 {
        let mut idx: i32 = 0;
        while idx < vector::<isize, allocator<isize>>::size(&raw const (*this).object_ids) as i32 {
            if *vector::<isize, allocator<isize>>::index_mut(&raw mut (*this).object_ids, idx as usize) == id {
                // Although this is not technically necessary, the translated state
                // machinery assign ids to duplicates, so we need to push something to
                // get fresh ids.
                vector::<isize, allocator<isize>>::push_back_copy(&raw mut (*this).object_ids, id);
                return idx;
            }
            idx += 1;
        }
        vector::<isize, allocator<isize>>::push_back_copy(&raw mut (*this).object_ids, id);
        Self::NOT_DUPLICATED
    }

    #[inline]
    pub unsafe fn create_unduplicatable_id(this: *mut Self) -> i32 {
        vector::<isize, allocator<isize>>::push_back_move(&raw mut (*this).object_ids, Self::NOT_DUPLICATED as isize);
        Self::NOT_DUPLICATED
    }

    #[inline]
    pub unsafe fn build_nested_value(
        this: *mut Self,
        value: *const ValueNode,
        input_location: *mut *const InputLocation,
        virtual_objects: *const VirtualObjectList,
    ) {
        let opcode = NodeBase::opcode(&raw const (*value).base.base);
        // Identity nodes must have been unwrapped earlier using
        // VirtualObject::unwrap_identities.
        if is_constant_node(opcode) {
            if matches!(opcode, Opcode::Float64Constant) {
                FrameTranslationBuilder::store_double_literal(
                    (*this).translation_array_builder,
                    Float64Constant::value(NodeBase::cast::<Float64Constant>(&raw const (*value).base.base)),
                );
                return;
            }
            if matches!(opcode, Opcode::HoleyFloat64Constant) {
                FrameTranslationBuilder::store_holey_double_literal(
                    (*this).translation_array_builder,
                    HoleyFloat64Constant::value(NodeBase::cast::<HoleyFloat64Constant>(&raw const (*value).base.base)),
                );
                return;
            }
            FrameTranslationBuilder::store_literal(
                (*this).translation_array_builder,
                Self::get_deopt_literal(this, ValueNode::reify(value, (*this).local_isolate).deref_object()),
            );
            return;
        }
        // Special nodes.
        match opcode {
            Opcode::ArgumentsElements => {
                FrameTranslationBuilder::arguments_elements(
                    (*this).translation_array_builder,
                    ArgumentsElements::create_arguments_type(NodeBase::cast::<ArgumentsElements>(
                        &raw const (*value).base.base,
                    )),
                );
                // We simulate the deoptimizer deduplication machinery, which will give
                // a fresh id to the ArgumentsElements. For that, we need to push
                // something object_ids We push -1, since no object should have id -1.
                vector::<isize, allocator<isize>>::push_back_move(&raw mut (*this).object_ids, -1);
            }
            Opcode::ArgumentsLength => {
                FrameTranslationBuilder::arguments_length((*this).translation_array_builder);
            }
            Opcode::RestLength => {
                FrameTranslationBuilder::rest_length((*this).translation_array_builder);
            }
            Opcode::VirtualObject => {
                unreachable!();
            }
            _ => {
                Self::build_deopt_frame_single_value(this, value, input_location, virtual_objects);
            }
        }
    }

    #[inline]
    pub unsafe fn build_virtual_object(
        this: *mut Self,
        object: *const VirtualObject,
        input_location: *mut *const InputLocation,
        virtual_objects: *const VirtualObjectList,
    ) {
        let object_type = VirtualObject::object_type(object);
        // HeapNumbers may be mutable object fields; each materialization must
        // create a fresh box, so they are never deduplicated.
        // TODO(victorgomes): Constrain which objects may contain mutable
        // HeapNumbers. Immutable HeapNumbers can be stored as a literal object
        // instead of a captured object.
        let dup_id: i32 = if matches!(object_type, ObjectType::HeapNumber) {
            Self::create_unduplicatable_id(this)
        } else {
            Self::get_duplicated_id(this, VirtualObject::allocation(object) as usize as isize)
        };
        if dup_id != Self::NOT_DUPLICATED {
            FrameTranslationBuilder::duplicate_object((*this).translation_array_builder, dup_id);
            VirtualObject::for_each_nested_runtime_input(
                object,
                *virtual_objects,
                move |_: *mut ValueNode| {
                    *input_location = (*input_location).add(1);
                },
                ForEachSlotIterationMode::ForDeopt,
                std::ptr::null::<VirtualObjectAncestors>(),
            );
            return;
        }
        if matches!(object_type, ObjectType::ConsString) {
            FrameTranslationBuilder::string_concat((*this).translation_array_builder);
        } else {
            let fields = VirtualObject::slot_count(object);
            FrameTranslationBuilder::begin_captured_object((*this).translation_array_builder, fields);
        }
        let callback = move |node: *mut ValueNode, desc: *const Field| -> bool {
            Self::build_nested_value(this, node, input_location, virtual_objects);
            true
        };
        VirtualObject::for_each_slot_2(object, callback, ForEachSlotIterationMode::ForDeopt);
    }

    #[inline]
    pub unsafe fn build_deopt_frame_single_value(
        this: *mut Self,
        mut value: *const ValueNode,
        input_location: *mut *const InputLocation,
        virtual_objects: *const VirtualObjectList,
    ) {
        value = ValueNode::unwrap_identities(value);
        let alloc_ = NodeBase::try_cast::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>(
            &raw const (*value).base.base,
        );
        if !alloc_.is_null() {
            let vobject = VirtualObjectList::find_allocated_with(virtual_objects, alloc_);
            if !vobject.is_null() && InlinedAllocation::has_been_elided(alloc_) {
                Self::build_virtual_object(this, vobject, input_location, virtual_objects);
                return;
            }
        }
        if (*ValueLocation::operand(*input_location as *const ValueLocation)).is_constant() {
            if matches!(NodeBase::opcode(&raw const (*value).base.base), Opcode::Float64Constant) {
                FrameTranslationBuilder::store_double_literal(
                    (*this).translation_array_builder,
                    Float64Constant::value(NodeBase::cast::<Float64Constant>(&raw const (*value).base.base)),
                );
            } else if matches!(NodeBase::opcode(&raw const (*value).base.base), Opcode::HoleyFloat64Constant) {
                FrameTranslationBuilder::store_holey_double_literal(
                    (*this).translation_array_builder,
                    HoleyFloat64Constant::value(NodeBase::cast::<HoleyFloat64Constant>(&raw const (*value).base.base)),
                );
            } else {
                FrameTranslationBuilder::store_literal(
                    (*this).translation_array_builder,
                    Self::get_deopt_literal(this, ValueNode::reify(value, (*this).local_isolate).deref_object()),
                );
            }
        } else {
            let operand = AllocatedOperand::cast_instruction_operand(ValueLocation::operand(
                *input_location as *const ValueLocation,
            ));
            let repr = NodeBase::properties(&raw const (*value).base.base).value_representation();
            if InstructionOperand::is_any_register(&raw const operand.base.base) {
                Self::build_deopt_store_register(this, &raw const operand, repr);
            } else {
                Self::build_deopt_store_stack_slot(this, operand, repr);
            }
        }
        *input_location = (*input_location).add(1);
    }

    #[inline]
    pub unsafe fn build_deopt_frame_values(
        this: *mut Self,
        compilation_unit: *const MaglevCompilationUnit,
        checkpoint_state: *const CompactInterpreterFrameState,
        closure: *const ValueNode,
        input_location: *mut *const InputLocation,
        virtual_objects: *const VirtualObjectList,
    ) {
        // TODO(leszeks): The input locations array happens to be in the same
        // order as closure+parameters+context+locals+accumulator are accessed
        // here. We should make this clearer and guard against this invariant
        // failing.

        // Closure
        Self::build_deopt_frame_single_value(this, closure, input_location, virtual_objects);
        // Parameters
        let mut i: i32 = 0;
        let i = &raw mut i;
        CompactInterpreterFrameState::for_each_parameter(
            checkpoint_state,
            compilation_unit,
            move |value: *mut ValueNode, reg: bytecode_register::Register| {
                Self::build_deopt_frame_single_value(this, value, input_location, virtual_objects);
                *i = (*i).wrapping_add(1);
            },
        );
        // Context
        let context_value = *CompactInterpreterFrameState::context(checkpoint_state, compilation_unit);
        Self::build_deopt_frame_single_value(this, context_value, input_location, virtual_objects);
        // Locals
        let mut i: i32 = 0;
        CompactInterpreterFrameState::for_each_local(checkpoint_state, compilation_unit, {
            let i = &raw mut i;
            move |value: *mut ValueNode, reg: bytecode_register::Register| {
                while *i < reg.index() {
                    FrameTranslationBuilder::store_optimized_out((*this).translation_array_builder);
                    *i = (*i).wrapping_add(1);
                }
                Self::build_deopt_frame_single_value(this, value, input_location, virtual_objects);
                *i = (*i).wrapping_add(1);
            }
        });
        while i < MaglevCompilationUnit::register_count(compilation_unit) {
            FrameTranslationBuilder::store_optimized_out((*this).translation_array_builder);
            i = i.wrapping_add(1);
        }
        // Accumulator
        if BytecodeLivenessState::accumulator_is_live(CompactInterpreterFrameState::liveness(checkpoint_state)) {
            let value = *CompactInterpreterFrameState::accumulator(checkpoint_state, compilation_unit);
            Self::build_deopt_frame_single_value(this, value, input_location, virtual_objects);
        } else {
            FrameTranslationBuilder::store_optimized_out((*this).translation_array_builder);
        }
    }

    #[inline]
    pub unsafe fn get_protected_deopt_literal(this: *mut Self, obj: Tagged<TrustedObject>) -> i32 {
        let res = IdentityMap::<i32, DefaultAllocationPolicy>::find_or_insert_tagged(
            (*this).protected_deopt_literals,
            TaggedObject::from_tagged_impl(obj.base.base),
        );
        if !res.already_exists {
            let canonical = JSHeapBroker::canonical_persistent_handle::<TrustedObject>(
                MaglevCompilationInfo::broker(MaglevCodeGenState::compilation_info(MaglevAssembler::code_gen_state(
                    (*this).masm,
                ))),
                obj,
            );
            ZoneVector::<Handle<TrustedObject>>::push_back_copy(
                (*this).protected_deopt_literals_vector,
                &raw const canonical,
            );
            *res.entry = ZoneVector::<Handle<TrustedObject>>::size((*this).protected_deopt_literals_vector)
                .wrapping_sub(1) as i32;
        }
        *res.entry
    }

    #[inline]
    pub unsafe fn get_deopt_literal(this: *mut Self, obj: TaggedObject) -> i32 {
        let res = IdentityMap::<i32, DefaultAllocationPolicy>::find_or_insert_tagged((*this).deopt_literals, obj);
        if !res.already_exists {
            let canonical = JSHeapBroker::canonical_persistent_handle_object(
                MaglevCompilationInfo::broker(MaglevCodeGenState::compilation_info(MaglevAssembler::code_gen_state(
                    (*this).masm,
                ))),
                obj,
            );
            ZoneVector::<Handle<Object>>::push_back_copy((*this).deopt_literals_vector, &raw const canonical);
            *res.entry = ZoneVector::<Handle<Object>>::size((*this).deopt_literals_vector).wrapping_sub(1) as i32;
        }
        *res.entry
    }

    #[inline]
    pub unsafe fn get_deopt_literal_heap_object_ref(this: *mut Self, ref_: HeapObjectRef) -> i32 {
        let res = IdentityMap::<i32, DefaultAllocationPolicy>::find_or_insert_tagged(
            (*this).deopt_literals,
            TaggedObject::from_tagged_impl(HeapObjectRef::object(&raw const ref_).deref_heap_object().base),
        );
        if !res.already_exists {
            ZoneVector::<Handle<Object>>::push_back(
                (*this).deopt_literals_vector,
                &mut Handle::<Object>::from_handle::<HeapObject>(HeapObjectRef::object(&raw const ref_)),
            );
            *res.entry = ZoneVector::<Handle<Object>>::size((*this).deopt_literals_vector).wrapping_sub(1) as i32;
        }
        *res.entry
    }

    pub const NOT_DUPLICATED: i32 = -1;
}

impl rt::Destroy for MaglevFrameTranslationBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevFrameTranslationBuilder) { MaglevFrameTranslationBuilder::destroy(this) }
}

impl MaglevCodeGenerator {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        compilation_info: *mut MaglevCompilationInfo,
        graph: *mut Graph,
    ) {
        (*this).local_isolate = isolate;
        (*this).safepoint_table_builder = MaglevSafepointTableBuilder::new(
            MaglevCompilationInfo::zone(compilation_info),
            Graph::tagged_stack_slots(graph),
        );
        (*this).frame_translation_builder = FrameTranslationBuilder::new(MaglevCompilationInfo::zone(compilation_info));
        SourcePositionTableBuilder::construct(
            &raw mut (*this).source_position_table_builder,
            MaglevCompilationInfo::zone(compilation_info),
            RecordingMode::RECORD_SOURCE_POSITIONS,
        );
        MaglevCodeGenState::construct(
            &raw mut (*this).code_gen_state,
            compilation_info,
            &raw mut (*this).safepoint_table_builder,
            &raw mut (*this).source_position_table_builder,
            Graph::max_block_id(graph),
        );
        MaglevAssembler::construct(
            &raw mut (*this).masm,
            LocalIsolate::get_main_thread_isolate_unsafe(isolate),
            MaglevCompilationInfo::zone(compilation_info),
            &raw mut (*this).code_gen_state,
        );
        (*this).graph = graph;
        (*this).protected_deopt_literals = IdentityMap::<i32, DefaultAllocationPolicy>::new(
            LocalHeap::heap(LocalIsolate::heap_mut(isolate)),
            rt::zeroed!(DefaultAllocationPolicy),
        );
        (*this).deopt_literals = IdentityMap::<i32, DefaultAllocationPolicy>::new(
            LocalHeap::heap(LocalIsolate::heap_mut(isolate)),
            rt::zeroed!(DefaultAllocationPolicy),
        );
        (*this).protected_deopt_literals_vector =
            ZoneVector::<Handle<TrustedObject>>::new(MaglevCompilationInfo::zone(compilation_info));
        (*this).deopt_literals_vector =
            ZoneVector::<Handle<Object>>::new(MaglevCompilationInfo::zone(compilation_info));
        (*this).deopt_exit_start_offset = -1;
        (*this).handler_table_offset = 0;
        (*this).inlined_function_count = 0;
        (*this).code_gen_succeeded = false;
        (*this).deopt_data = Handle::<DeoptimizationData>::new();
        (*this).code = MaybeHandle::<Code>::new();
        <SmallVector<Handle<Map>, 8>>::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).retained_maps);
        (*this).is_context_specialized = MaglevCompilationInfo::specialize_to_function_context(compilation_info);
        (*this).zone = MaglevCompilationInfo::zone(compilation_info);
    }

    pub unsafe fn assemble(this: *mut Self) -> bool {
        if !Self::emit_code(this) {
            return false;
        }
        Self::emit_metadata(this);
        if V8_FLAGS.maglev_build_code_on_background.to_bool() {
            (*this).code = LocalHeap::new_persistent_maybe_handle::<Code>(
                LocalIsolate::heap_mut((*this).local_isolate),
                Self::build_code_object(this, (*this).local_isolate),
            );
            let mut code = Handle::<Code>::new();
            if (*this).code.to_handle(&raw mut code) {
                {
                    rt::temp!(t, SmallVector<Handle<Map>, 8>);
                    OptimizedCompilationJob::collect_retained_maps(
                        t.p(),
                        DirectHandle::<Code>::from_handle(code),
                        MaglevCompilationInfo::detach_canonical_handles(MaglevCodeGenState::compilation_info(
                            &raw const (*this).code_gen_state,
                        )),
                    );
                    <SmallVector<Handle<Map>, 8>>::assign_move_small_vector_move::<{ INLINE_SIZE_8 }>(
                        &raw mut (*this).retained_maps,
                        t.live(),
                    );
                }
            }
        } else if V8_FLAGS.maglev_deopt_data_on_background.to_bool() {
            // Only do this if not --maglev-build-code-on-background, since that will do
            // it itself.
            (*this).deopt_data = LocalHeap::new_persistent_handle_object::<DeoptimizationData>(
                LocalIsolate::heap_mut((*this).local_isolate),
                Self::generate_deoptimization_data(this, (*this).local_isolate),
            );
        }
        true
    }

    pub unsafe fn generate(this: *mut Self, isolate: *mut Isolate) -> MaybeHandle<Code> {
        if V8_FLAGS.maglev_build_code_on_background.to_bool() {
            let mut code = Handle::<Code>::new();
            if (*this).code.to_handle(&raw mut code) {
                return MaybeHandle::from_handle::<Code>(handle::<Tagged<Code>, Code>(code.deref(), isolate));
            }
            return MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
        }
        Self::build_code_object(this, Isolate::main_thread_local_isolate(isolate))
    }

    pub unsafe fn emit_code(this: *mut Self) -> bool {
        let mut processor =
            GraphProcessor::<MaglevCodeGeneratingNodeProcessor>::new_zone(Self::masm(this), (*this).zone);
        Self::record_inlined_functions(this);
        if Graph::is_osr((*this).graph) {
            MacroAssembler::abort(&raw mut (*this).masm.base, AbortReason::ShouldNotDirectlyEnterOsrFunction);
            AssemblerBase::record_comment(
                &raw mut (*this).masm.base.base.base.base.base.base,
                string_view::of(c"-- OSR entrypoint --"),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_846_VALUE.p() }),
            );
            MaglevAssembler::bind_jump_target(
                &raw mut (*this).masm,
                MaglevCodeGenState::osr_entry(&raw mut (*this).code_gen_state),
            );
        }
        GraphProcessor::<MaglevCodeGeneratingNodeProcessor>::process_graph_maglev_code_generating_node_processor(
            &raw mut processor,
            (*this).graph,
        );
        Self::emit_deferred_code(this);
        let deopts_emitted = Self::emit_deopts(this);
        IdentityMap::<i32, DefaultAllocationPolicy>::clear(&raw mut (*this).protected_deopt_literals);
        IdentityMap::<i32, DefaultAllocationPolicy>::clear(&raw mut (*this).deopt_literals);
        if !deopts_emitted {
            return false;
        }
        Self::emit_exception_handler_trampolines(this);
        Self::emit_retained_objects(this);
        (*this).code_gen_succeeded = true;
        true
    }

    pub unsafe fn record_inlined_functions(this: *mut Self) {
        // The inlined functions should be the first literals.
        let range = Graph::inlined_functions((*this).graph);
        for inlined in rt::each(
            ZoneVector::<InlinedFunctionHolder>::begin_mut(range),
            ZoneVector::<InlinedFunctionHolder>::end_mut(range),
        ) {
            let res = IdentityMap::<i32, DefaultAllocationPolicy>::find_or_insert(
                &raw mut (*this).deopt_literals,
                DirectHandle::<Object>::from_handle_shared_function_info((*inlined).shared_info),
            );
            if !res.already_exists {
                ZoneVector::<Handle<Object>>::push_back(
                    &raw mut (*this).deopt_literals_vector,
                    &mut Handle::<Object>::from_handle::<SharedFunctionInfo>((*inlined).shared_info),
                );
                *res.entry =
                    ZoneVector::<Handle<Object>>::size(&raw const (*this).deopt_literals_vector).wrapping_sub(1) as i32;
            }
            InlinedFunctionHolder::register_inlined_function_id(inlined, *res.entry as usize);
        }
        (*this).inlined_function_count =
            ZoneVector::<Handle<Object>>::size(&raw const (*this).deopt_literals_vector) as i32;
    }

    pub unsafe fn emit_deferred_code(this: *mut Self) {
        // Loop over deferred_code() multiple times, clearing the vector on each
        // outer loop, so that deferred code can itself emit deferred code.
        while !vector::<*mut DeferredCodeInfo, allocator<*mut DeferredCodeInfo>>::empty(
            MaglevCodeGenState::deferred_code(&raw const (*this).code_gen_state),
        ) {
            {
                let mut range = rt::room!(vector<*mut DeferredCodeInfo, allocator<*mut DeferredCodeInfo>>);
                MaglevCodeGenState::take_deferred_code(&raw mut range, &raw mut (*this).code_gen_state);
                let _range = rt::guard(&raw mut range);
                for deferred_code in rt::values(
                    vector::<*mut DeferredCodeInfo, allocator<*mut DeferredCodeInfo>>::begin_mut(&raw mut range).__i,
                    vector::<*mut DeferredCodeInfo, allocator<*mut DeferredCodeInfo>>::end_mut(&raw mut range).__i,
                ) {
                    AssemblerBase::record_comment(
                        Self::masm(this) as *mut AssemblerBase,
                        string_view::of(c"-- Deferred block"),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_253_VALUE.p() }),
                    );
                    Assembler::bind(Self::masm(this) as *mut Assembler, &raw mut (*deferred_code).deferred_code_label);
                    DeferredCodeInfo::generate(deferred_code, Self::masm(this));
                    MacroAssembler::trap(Self::masm(this) as *mut MacroAssembler);
                }
            }
        }
    }

    pub unsafe fn emit_deopts(this: *mut Self) -> bool {
        let num_deopts = vector::<*mut EagerDeoptInfo, allocator<*mut EagerDeoptInfo>>::size(
            MaglevCodeGenState::eager_deopts(&raw const (*this).code_gen_state),
        )
        .wrapping_add(vector::<*mut LazyDeoptInfo, allocator<*mut LazyDeoptInfo>>::size(
            MaglevCodeGenState::lazy_deopts(&raw const (*this).code_gen_state),
        ));
        if num_deopts > Deoptimizer::MAX_NUMBER_OF_ENTRIES as usize {
            return false;
        }
        rt::scoped!(
            MaglevFrameTranslationBuilder,
            translation_builder = MaglevFrameTranslationBuilder::new(
                (*this).local_isolate,
                &raw mut (*this).masm,
                &raw mut (*this).frame_translation_builder,
                &raw mut (*this).protected_deopt_literals,
                &raw mut (*this).deopt_literals,
                &raw mut (*this).protected_deopt_literals_vector,
                &raw mut (*this).deopt_literals_vector
            )
        );
        // Deoptimization exits must be as small as possible, since their count grows
        // with function size. These labels are an optimization which extracts the
        // (potentially large) instruction sequence for the final jump to the
        // deoptimization entry into a single spot per InstructionStream object. All
        // deopt exits can then near-call to this label. Note: not used on all
        // architectures.
        let mut eager_deopt_entry = Label::new();
        let mut lazy_deopt_entry = Label::new();
        MaglevAssembler::maybe_emit_deopt_builtins_call(
            Self::masm(this),
            vector::<*mut EagerDeoptInfo, allocator<*mut EagerDeoptInfo>>::size(MaglevCodeGenState::eager_deopts(
                &raw const (*this).code_gen_state,
            )),
            &raw mut eager_deopt_entry,
            vector::<*mut LazyDeoptInfo, allocator<*mut LazyDeoptInfo>>::size(MaglevCodeGenState::lazy_deopts(
                &raw const (*this).code_gen_state,
            )),
            &raw mut lazy_deopt_entry,
        );
        (*this).deopt_exit_start_offset = AssemblerBase::pc_offset(Self::masm(this) as *const AssemblerBase);
        let mut deopt_index: i32 = 0;
        AssemblerBase::record_comment(
            Self::masm(this) as *mut AssemblerBase,
            string_view::of(c"-- Non-lazy deopts"),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_46_VALUE.p() }),
        );
        let range = MaglevCodeGenState::eager_deopts(&raw const (*this).code_gen_state);
        for deopt_info in rt::values(
            vector::<*mut EagerDeoptInfo, allocator<*mut EagerDeoptInfo>>::begin(range).__i,
            vector::<*mut EagerDeoptInfo, allocator<*mut EagerDeoptInfo>>::end(range).__i,
        ) {
            LocalHeap::safepoint(LocalIsolate::heap_mut((*this).local_isolate));
            MaglevFrameTranslationBuilder::build_eager_deopt(&raw mut translation_builder, deopt_info);
            Assembler::bind(
                Self::masm(this) as *mut Assembler,
                DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo),
            );
            MacroAssembler::call_for_deoptimization(
                Self::masm(this) as *mut MacroAssembler,
                builtin::DeoptimizationEntry_Eager,
                deopt_index,
                DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo),
                DeoptimizeKind::Eager,
                std::ptr::null_mut::<Label>(),
                &raw mut eager_deopt_entry,
            );
            // record_deopt_reason has to be right after the call so that the deopt is
            // associated with the correct pc.
            if MaglevCompilationInfo::collect_source_positions(MaglevAssembler::compilation_info(
                &raw const (*this).masm,
            )) || always_preserve_deopt_reason(EagerDeoptInfo::reason(deopt_info))
            {
                Assembler::record_deopt_reason(
                    Self::masm(this) as *mut Assembler,
                    EagerDeoptInfo::reason(deopt_info),
                    0,
                    if MaglevCompilationInfo::collect_source_positions(MaglevAssembler::compilation_info(
                        &raw const (*this).masm,
                    )) {
                        DeoptFrame::get_source_position(DeoptInfo::top_frame_mut(deopt_info as *mut DeoptInfo))
                    } else {
                        SourcePosition::unknown()
                    },
                    deopt_index,
                );
            }
            deopt_index = deopt_index.wrapping_add(1);
        }
        AssemblerBase::record_comment(
            Self::masm(this) as *mut AssemblerBase,
            string_view::of(c"-- Lazy deopts"),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_633_VALUE.p() }),
        );
        let mut last_updated_safepoint: i32 = 0;
        let range_2 = MaglevCodeGenState::lazy_deopts(&raw const (*this).code_gen_state);
        for deopt_info in rt::values(
            vector::<*mut LazyDeoptInfo, allocator<*mut LazyDeoptInfo>>::begin(range_2).__i,
            vector::<*mut LazyDeoptInfo, allocator<*mut LazyDeoptInfo>>::end(range_2).__i,
        ) {
            LocalHeap::safepoint(LocalIsolate::heap_mut((*this).local_isolate));
            MaglevFrameTranslationBuilder::build_lazy_deopt(&raw mut translation_builder, deopt_info);
            MacroAssembler::bind_exception_handler(
                Self::masm(this) as *mut MacroAssembler,
                DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo),
            );
            MacroAssembler::call_for_deoptimization(
                Self::masm(this) as *mut MacroAssembler,
                builtin::DeoptimizationEntry_Lazy,
                deopt_index,
                DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo),
                DeoptimizeKind::Lazy,
                std::ptr::null_mut::<Label>(),
                &raw mut lazy_deopt_entry,
            );
            // record_deopt_reason has to be right after the call so that the deopt is
            // associated with the correct pc.
            if MaglevCompilationInfo::collect_source_positions(MaglevAssembler::compilation_info(
                &raw const (*this).masm,
            )) {
                Assembler::record_deopt_reason(
                    Self::masm(this) as *mut Assembler,
                    DeoptimizeReason::Unknown,
                    0,
                    DeoptFrame::get_source_position(DeoptInfo::top_frame_mut(deopt_info as *mut DeoptInfo)),
                    deopt_index,
                );
            }
            last_updated_safepoint = MaglevSafepointTableBuilder::update_deoptimization_info(
                &raw mut (*this).safepoint_table_builder,
                LazyDeoptInfo::deopting_call_return_pc(deopt_info),
                (*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).pos(),
                last_updated_safepoint,
                deopt_index,
            );
            deopt_index = deopt_index.wrapping_add(1);
        }
        true
    }

    pub unsafe fn emit_exception_handler_trampolines(this: *mut Self) {
        if vector::<*mut NodeBase, allocator<*mut NodeBase>>::empty(MaglevCodeGenState::handlers(
            &raw const (*this).code_gen_state,
        )) {
            return;
        }
        AssemblerBase::record_comment(
            Self::masm(this) as *mut AssemblerBase,
            string_view::of(c"-- Exception handler trampolines"),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_578_VALUE.p() }),
        );
        let range = MaglevCodeGenState::handlers(&raw const (*this).code_gen_state);
        for node in rt::values(
            vector::<*mut NodeBase, allocator<*mut NodeBase>>::begin(range).__i,
            vector::<*mut NodeBase, allocator<*mut NodeBase>>::end(range).__i,
        ) {
            // Materializations of Phi inputs in the trampoline could allocate
            // HeapNumbers.
            ExceptionHandlerTrampolineBuilder::build(Self::masm(this), node);
        }
    }

    pub unsafe fn emit_retained_objects(this: *mut Self) {
        if UnorderedSetEqualToHeapObject::empty(MaglevCodeGenState::retained_objects(&raw const (*this).code_gen_state))
        {
            return;
        }
        // This code is never executed; it's just for inserting weak embedded objects
        // into the code.
        AssemblerBase::record_comment(
            Self::masm(this) as *mut AssemblerBase,
            string_view::of(c"-- Retained objects"),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_598_VALUE.p() }),
        );
        MacroAssembler::trap(Self::masm(this) as *mut MacroAssembler);
        rt::object!(temps = TemporaryRegisterScope::construct(Self::masm(this)));
        let scratch = TemporaryRegisterScope::acquire_scratch(temps);
        let range = MaglevCodeGenState::retained_objects(&raw const (*this).code_gen_state);
        let mut begin = UnorderedSetEqualToHeapObject::begin(range);
        let end = UnorderedSetEqualToHeapObject::end(range);
        while ne_hash_const_iterator::<Handle<HeapObject>, Handle<HeapObject>>(begin, end) {
            let heap_object = *begin.deref();
            MaglevAssembler::move_register_heap_object(Self::masm(this), scratch, heap_object);
            HashConstIteratorHeapObject::inc(&raw mut begin);
        }
    }

    pub unsafe fn emit_metadata(this: *mut Self) {
        // Final alignment before starting on the metadata section.
        Assembler::align(Self::masm(this) as *mut Assembler, InstructionStream::METADATA_ALIGNMENT);
        MaglevSafepointTableBuilder::emit(
            &raw mut (*this).safepoint_table_builder,
            Self::masm(this) as *mut Assembler,
            Self::stack_slot_count_with_fixed_frame(this),
        );
        // Exception handler table.
        (*this).handler_table_offset = HandlerTable::emit_return_table_start(Self::masm(this) as *mut Assembler);
        let range = MaglevCodeGenState::handlers(&raw const (*this).code_gen_state);
        for node in rt::values(
            vector::<*mut NodeBase, allocator<*mut NodeBase>>::begin(range).__i,
            vector::<*mut NodeBase, allocator<*mut NodeBase>>::end(range).__i,
        ) {
            let info = NodeBase::exception_handler_info_mut(node);
            let pos: i32 = if ExceptionHandlerInfo::should_lazy_deopt(info) {
                HandlerTable::LAZY_DEOPT
            } else {
                (*ExceptionHandlerInfo::trampoline_entry(info)).pos()
            };
            HandlerTable::emit_return_entry(
                Self::masm(this) as *mut Assembler,
                ExceptionHandlerInfo::pc_offset(info),
                pos,
            );
        }
    }

    pub unsafe fn build_code_object(this: *mut Self, local_isolate: *mut LocalIsolate) -> MaybeHandle<Code> {
        if !(*this).code_gen_succeeded {
            return MaybeHandle::new();
        }
        // Allocate the source position table.
        let source_positions = SourcePositionTableBuilder::to_source_position_table_local_isolate(
            &raw mut (*this).source_position_table_builder,
            local_isolate,
        );
        let deopt_data: Handle<DeoptimizationData> = if V8_FLAGS.maglev_deopt_data_on_background.to_bool()
            && !V8_FLAGS.maglev_build_code_on_background.to_bool()
        {
            (*this).deopt_data
        } else {
            Self::generate_deoptimization_data(this, local_isolate)
        };
        check!(!deopt_data.base.is_null(), c"!deopt_data.is_null()");
        let mut desc = CodeDesc::new();
        Assembler::get_code_with_safepoint_table_builder(
            Self::masm(this) as *mut Assembler,
            local_isolate,
            &raw mut desc,
            &raw mut (*this).safepoint_table_builder as *mut SafepointTableBuilderBase,
            (*this).handler_table_offset,
        );
        let mut builder: CodeBuilder = {
            rt::local!(t = CodeBuilder::construct_with_local_isolate(local_isolate, &raw const desc, CodeKind::MAGLEV));
            *CodeBuilder::set_osr_offset(
                CodeBuilder::set_inlined_bytecode_size(
                    CodeBuilder::set_source_position_table(
                        CodeBuilder::set_deoptimization_data(
                            CodeBuilder::set_parameter_count(
                                CodeBuilder::set_stack_slots(t, Self::stack_slot_count_with_fixed_frame(this)),
                                Self::parameter_count(this),
                            ),
                            deopt_data,
                        ),
                        source_positions,
                    ),
                    Graph::total_inlined_bytecode_size((*this).graph)
                        .wrapping_add(Graph::total_inlined_bytecode_size_small((*this).graph))
                        as u32,
                ),
                MaglevCompilationInfo::toplevel_osr_offset(MaglevCodeGenState::compilation_info(
                    &raw const (*this).code_gen_state,
                )),
            )
        };
        if (*this).is_context_specialized {
            CodeBuilder::set_is_context_specialized(&raw mut builder);
        }
        let maybe_code = CodeBuilder::try_build(&raw mut builder);
        let mut code = Handle::<Code>::new();
        if maybe_code.to_handle(&raw mut code) {
            let isolate = LocalIsolate::get_main_thread_isolate_unsafe(local_isolate);
            let logger = Isolate::v8_file_logger(isolate);
            if V8FileLogger::is_listening_to_code_events(logger) {
                V8FileLogger::code_line_pos_info_record_event(
                    logger,
                    Code::instruction_start(code.arrow().arrow()),
                    source_positions.deref(),
                    JitCodeEventCodeType::JIT_CODE,
                );
            }
        }
        maybe_code
    }

    pub unsafe fn generate_deoptimization_data(
        this: *mut Self,
        local_isolate: *mut LocalIsolate,
    ) -> Handle<DeoptimizationData> {
        let eager_deopt_count = vector::<*mut EagerDeoptInfo, allocator<*mut EagerDeoptInfo>>::size(
            MaglevCodeGenState::eager_deopts(&raw const (*this).code_gen_state),
        ) as i32;
        let lazy_deopt_count = vector::<*mut LazyDeoptInfo, allocator<*mut LazyDeoptInfo>>::size(
            MaglevCodeGenState::lazy_deopts(&raw const (*this).code_gen_state),
        ) as i32;
        let deopt_count = lazy_deopt_count.wrapping_add(eager_deopt_count);
        if deopt_count == 0 && !Graph::is_osr((*this).graph) {
            return DeoptimizationData::empty_local_isolate(local_isolate);
        }
        let data = DeoptimizationData::make_local_isolate(local_isolate, deopt_count);
        let translations = FrameTranslationBuilder::to_frame_translation(
            &raw mut (*this).frame_translation_builder,
            LocalIsolate::factory(local_isolate),
        );
        let sfi_wrapper = FactoryBase::<LocalFactory>::new_shared_function_info_wrapper::<LocalIsolate>(
            LocalIsolate::factory(local_isolate) as *mut FactoryBase<LocalFactory>,
            DirectHandle::<SharedFunctionInfo>::from_handle(SharedFunctionInfoRef::object(
                &MaglevCompilationUnit::shared_function_info(MaglevCompilationInfo::toplevel_compilation_unit(
                    MaglevCodeGenState::compilation_info(&raw const (*this).code_gen_state),
                )),
            )),
        );
        let raw_data = data.deref();
        DeoptimizationData::set_frame_translation(raw_data.arrow(), translations.deref());
        DeoptimizationData::set_inlined_function_count(raw_data.arrow(), Smi::from_int((*this).inlined_function_count));
        DeoptimizationData::set_optimization_id(
            raw_data.arrow(),
            Smi::from_int(MaglevCompilationInfo::optimization_id(MaglevCodeGenState::compilation_info(
                &raw const (*this).code_gen_state,
            ))),
        );
        DeoptimizationData::set_deopt_exit_start(raw_data.arrow(), Smi::from_int((*this).deopt_exit_start_offset));
        DeoptimizationData::set_eager_deopt_count(raw_data.arrow(), Smi::from_int(eager_deopt_count));
        DeoptimizationData::set_lazy_deopt_count(raw_data.arrow(), Smi::from_int(lazy_deopt_count));
        DeoptimizationData::set_wrapped_shared_function_info(
            raw_data.arrow(),
            TaggedUnion::<Union<Smi, SharedFunctionInfoWrapper>, TaggedObject>::from_tagged::<SharedFunctionInfoWrapper>(
                sfi_wrapper.deref(),
            ),
        );
        let inlined_functions_size =
            ZoneVector::<InlinedFunctionHolder>::size(Graph::inlined_functions((*this).graph)) as u32;
        let protected_literals =
            DirectHandle::<ProtectedFixedArray>::from_handle(FactoryBase::<LocalFactory>::new_protected_fixed_array::<
                LocalIsolate,
                LocalHeap,
            >(
                LocalIsolate::factory(local_isolate) as *mut FactoryBase<LocalFactory>,
                ZoneVector::<Handle<TrustedObject>>::size(&raw const (*this).protected_deopt_literals_vector) as u32,
            ));
        let literals = FactoryBase::<LocalFactory>::new_deoptimization_literal_array::<LocalIsolate, LocalHeap>(
            LocalIsolate::factory(local_isolate) as *mut FactoryBase<LocalFactory>,
            ZoneVector::<Handle<Object>>::size(&raw const (*this).deopt_literals_vector) as u32,
        );
        let inlining_positions =
            TrustedPodArray::<InliningPosition>::make_local_isolate(local_isolate, inlined_functions_size);
        let raw_protected_literals = protected_literals.deref();
        let mut i: usize = 0;
        while i < ZoneVector::<Handle<TrustedObject>>::size(&raw const (*this).protected_deopt_literals_vector) {
            TaggedArrayBaseProtectedFixedArray::set_value(
                raw_protected_literals.arrow() as *mut TaggedArrayBaseProtectedFixedArray,
                i as u32,
                TaggedUnion::<Union<Smi, TrustedObject>, TaggedObject>::from_tagged::<TrustedObject>(
                    (*ZoneVector::<Handle<TrustedObject>>::index_mut(
                        &raw mut (*this).protected_deopt_literals_vector,
                        i,
                    ))
                    .deref(),
                ),
                DEFAULT_MODE,
            );
            i += 1;
        }
        let raw_literals = literals.deref();
        let mut i: usize = 0;
        while i < ZoneVector::<Handle<Object>>::size(&raw const (*this).deopt_literals_vector) {
            DeoptimizationLiteralArray::set(
                raw_literals.arrow(),
                i as i32,
                (*ZoneVector::<Handle<Object>>::index_mut(&raw mut (*this).deopt_literals_vector, i)).deref_object(),
            );
            i += 1;
        }
        for i in 0..inlined_functions_size {
            let inlined_function_info =
                *ZoneVector::<InlinedFunctionHolder>::index_mut(Graph::inlined_functions((*this).graph), i as usize);
            PodArrayBase::<InliningPosition, TrustedByteArray>::set(
                inlining_positions.arrow().arrow().arrow() as *mut PodArrayBase<InliningPosition, TrustedByteArray>,
                i,
                &raw const inlined_function_info.position,
            );
        }
        let raw_data = data.deref();
        DeoptimizationData::set_protected_literal_array(raw_data.arrow(), raw_protected_literals);
        DeoptimizationData::set_literal_array(raw_data.arrow(), raw_literals);
        DeoptimizationData::set_inlining_positions(raw_data.arrow(), inlining_positions.deref());
        let info = MaglevCodeGenState::compilation_info(&raw const (*this).code_gen_state);
        DeoptimizationData::set_osr_bytecode_offset(
            raw_data.arrow(),
            Smi::from_int(MaglevCompilationInfo::toplevel_osr_offset(info).to_int()),
        );
        if Graph::is_osr((*this).graph) {
            DeoptimizationData::set_osr_pc_offset(
                raw_data.arrow(),
                Smi::from_int((*MaglevCodeGenState::osr_entry(&raw mut (*this).code_gen_state)).pos()),
            );
        } else {
            DeoptimizationData::set_osr_pc_offset(raw_data.arrow(), Smi::from_int(-1));
        }
        // Populate deoptimization entries.
        let mut i: i32 = 0;
        let range = MaglevCodeGenState::eager_deopts(&raw const (*this).code_gen_state);
        for deopt_info in rt::values(
            vector::<*mut EagerDeoptInfo, allocator<*mut EagerDeoptInfo>>::begin(range).__i,
            vector::<*mut EagerDeoptInfo, allocator<*mut EagerDeoptInfo>>::end(range).__i,
        ) {
            DeoptimizationData::set_bytecode_offset(
                raw_data.arrow(),
                i,
                DeoptFrame::get_bytecode_offset(DeoptInfo::top_frame_mut(deopt_info as *mut DeoptInfo)),
            );
            DeoptimizationData::set_translation_index(
                raw_data.arrow(),
                i,
                Smi::from_int(DeoptInfo::translation_index(deopt_info as *const DeoptInfo)),
            );
            DeoptimizationData::set_pc(
                raw_data.arrow(),
                i,
                Smi::from_int((*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).pos()),
            );
            i = i.wrapping_add(1);
        }
        let range_2 = MaglevCodeGenState::lazy_deopts(&raw const (*this).code_gen_state);
        for deopt_info in rt::values(
            vector::<*mut LazyDeoptInfo, allocator<*mut LazyDeoptInfo>>::begin(range_2).__i,
            vector::<*mut LazyDeoptInfo, allocator<*mut LazyDeoptInfo>>::end(range_2).__i,
        ) {
            DeoptimizationData::set_bytecode_offset(
                raw_data.arrow(),
                i,
                DeoptFrame::get_bytecode_offset(DeoptInfo::top_frame_mut(deopt_info as *mut DeoptInfo)),
            );
            DeoptimizationData::set_translation_index(
                raw_data.arrow(),
                i,
                Smi::from_int(DeoptInfo::translation_index(deopt_info as *const DeoptInfo)),
            );
            DeoptimizationData::set_pc(
                raw_data.arrow(),
                i,
                Smi::from_int((*DeoptInfo::deopt_entry_label(deopt_info as *mut DeoptInfo)).pos()),
            );
            i = i.wrapping_add(1);
        }
        data
    }
}
