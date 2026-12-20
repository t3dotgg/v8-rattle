// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/memory-optimization-reducer.cc, src/compiler/turboshaft/memory-optimization-reducer.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::include::v8_internal::{
    Internals, IsSharedExternalPointerType, TagRange, kExternalPointerIndexShift, kExternalPointerPayloadMask,
    kExternalPointerTagMask, kExternalPointerTagShift, kHeapObjectTag,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr___optional_storage_base_BlockState_3a359, __Cr_optional_15d95, __Cr_optional_695cf,
    __Cr_optional_Variable_574c0, __optional_move_base_MemoryAnalyzer_0,
};
use crate::lib::__utility::pair::pair;
use crate::lib::initializer_list::initializer_list;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::tuple::__Cr___tuple_impl_babb9;
use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag};
use crate::src::base::container_utils::any_of_Vector_const_OpIndex_Lambda;
use crate::src::base::flags::Flags;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::SmallVector_Block_ptr_4;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::interface_descriptors::{
    AllocateDescriptor, StaticCallInterfaceDescriptor, WasmAllocateSharedDescriptor,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, allocation_type, branch_hint, kMaxRegularHeapObjectSize, stub_call_mode,
};
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, Assembler_GraphVisitor_0103, Assembler_GraphVisitor_1865, Assembler_GraphVisitor_83cf,
    ConditionWithHint, EmitProjectionReducer, GraphEmitter_048c, GraphEmitter_94fe, GraphEmitter_fd6c, ReducerBase,
    kGotoDestination,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::call_descriptors_util::CallDescriptorBuilder_NoArguments;
use crate::src::compiler::turboshaft::copying_phase::{GraphVisitor, GraphVisitor_98b2};
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OperationIterator};
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer_84c6;
use crate::src::compiler::turboshaft::index::{
    Any, BlockIndex, CallTarget, ConstOrV_Word32_u32, ConstOrV_Word64_usize, None_, OpIndex, OptionalOpIndex,
    UntaggedUnion, V, V_AnyOrNone, WordWithBits,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::turboshaft_LateLoadEliminationReducer_5058f;
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer, MachineOptimizationReducer_de0b,
};
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, ConstantOp, DecideObjectIsSmi, GotoOp, OpEffects, OpMaskT_TaggedBitcastOp_0dd3, Operation, OperationT,
    PhiOp, ShouldSkipOperation, StoreOp, SuccessorBlocks, TSCallDescriptor, TaggedBitcastOp, VariableData, WordBinopOp,
    constant_op_kind, is_smi_decision, op_shl_OpIndex, opcode_, turboshaft_mask_93ab5, word_binop_op_kind,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, WordRepresentation, op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::{FixedBlockSidetable, FixedSidetable_optional_BlockState_BlockIndex};
use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTableKey, turboshaft_SnapshotTableEntry_13633};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::{ShouldSkipOptimizationStep, op_eq, turboshaft_any_of_2aecf};
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducer_490a, ValueNumberingReducer_60ea, ValueNumberingReducer_8925,
};
use crate::src::compiler::turboshaft::variable_reducer::{VariableReducer, VariableReducer_60fb};
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer_4963;
use crate::src::compiler::write_barrier_kind::{
    WriteBarrierKind, kAssertNoWriteBarrier, kFullWriteBarrier, kNoWriteBarrier, kPointerWriteBarrier,
    kSkippedWriteBarrier,
};
use crate::src::copies::lib::__optional::comparison::op_ne_u32_u32_0;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::flags::flags::FlagValues;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMap_3b1c, ZoneAbslFlatHashMap_const_AllocateOp_ptr_u32_Hash_Eq, ZoneAbslFlatHashSet_V_None__c8df,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEq_Eq, HashEq_Hash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{raw_hash_map_423c, raw_hash_map_a461};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_iterator_ref_iterator_ref_929b3, container_internal_op_ne_iterator_ref_iterator_ref_258f9,
    raw_hash_set_3a4d, raw_hash_set_49ce, raw_hash_set_49ce_iterator, raw_hash_set_9335, raw_hash_set_9335_iterator,
};

pub unsafe fn CreateAllocateBuiltinDescriptor(zone: *mut Zone, isolate: *mut Isolate) -> *const TSCallDescriptor {
    TSCallDescriptor::Create(
        Linkage::GetStubCallDescriptor(
            zone,
            &AllocateDescriptor::new().base.base,
            StaticCallInterfaceDescriptor::<AllocateDescriptor>::internal_GetStackParameterCount_311bc(),
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            if !isolate.is_null() { stub_call_mode::kCallCodeObject } else { stub_call_mode::kCallBuiltinPointer },
        ),
        StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false),
        StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        zone,
        std::ptr::null::<JSWasmCallParameters>(),
    )
}

pub unsafe fn CreateAllocateWasmSharedBuiltinDescriptor(
    zone: *mut Zone,
    isolate: *mut Isolate,
) -> *const TSCallDescriptor {
    TSCallDescriptor::Create(
        Linkage::GetStubCallDescriptor(
            zone,
            &WasmAllocateSharedDescriptor::new().base.base,
            StaticCallInterfaceDescriptor::<AllocateDescriptor>::internal_GetStackParameterCount_311bc(),
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            stub_call_mode::kCallBuiltinPointer,
        ),
        StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false),
        StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        zone,
        std::ptr::null::<JSWasmCallParameters>(),
    )
}

impl MemoryAnalyzer {
    pub unsafe fn Run(this: *mut Self) {
        __Cr_optional_15d95::<MemoryAnalyzer_BlockState>::__Cr_op_assign_T_444_c0b3f(
            FixedSidetable_optional_BlockState_BlockIndex::op_index_BlockIndex(
                &raw mut (*this).block_states.base,
                (*this).current_block,
            ),
            MemoryAnalyzer_BlockState {
                last_allocation: std::ptr::null::<AllocateOp>(),
                reserved_size: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
            },
        );
        let end = BlockIndex::new_u32(Graph::block_count((*this).input_graph));
        while (*this).current_block.op_lt(end) {
            (*this).state = *__Cr_optional_15d95::<MemoryAnalyzer_BlockState>::__Cr_op_deref_c7901(
                FixedSidetable_optional_BlockState_BlockIndex::op_index_BlockIndex(
                    &raw mut (*this).block_states.base,
                    (*this).current_block,
                ),
            );
            let operations_range = Graph::operations_const(
                (*this).input_graph,
                Graph::Get_BlockIndex_const((*this).input_graph, (*this).current_block),
            );
            // Set the next block index here already, to allow it to be changed if
            // needed.
            (*this).current_block = BlockIndex::new_u32((*this).current_block.id().wrapping_add(1));
            let mut begin_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(
                &raw const operations_range,
            );
            let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(
                &raw const operations_range,
            );
            while begin_1.op_ne(end_1) {
                let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
                Self::Process(this, op);
                Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
            }
        }
    }

    pub unsafe fn Process(this: *mut Self, op: *const Operation) {
        if ShouldSkipOperation(op) {
            return;
        }
        let alloc_ = Operation::turboshaft_TryCast_const_1024_c504d::<
            AllocateOp,
            { OperationT::<AllocateOp>::turboshaft_opcode_34417 },
        >(op);
        if !alloc_.is_null() {
            Self::ProcessAllocation(this, alloc_);
            return;
        }
        let store = Operation::turboshaft_TryCast_const_1024_c504d::<
            StoreOp,
            { OperationT::<StoreOp>::turboshaft_opcode_41cbd },
        >(op);
        if !store.is_null() {
            Self::ProcessStore(this, store);
            return;
        }
        let t_2 = Operation::Effects(op);
        if t_2.can_allocate() {
            (*this).state = MemoryAnalyzer_BlockState::new();
        }
        if Operation::IsBlockTerminator(op) {
            Self::ProcessBlockTerminator(this, op);
        }
    }

    /// Update the successor block states based on the state of the current block.
    /// For loop backedges, we need to re-start the analysis from the loop header
    /// unless the backedge state is unchanged.
    pub unsafe fn ProcessBlockTerminator(this: *mut Self, terminator: *const Operation) {
        let goto_op = Operation::turboshaft_TryCast_const_1024_c504d::<
            GotoOp,
            { OperationT::<GotoOp>::turboshaft_opcode_ae64e },
        >(terminator);
        if !goto_op.is_null() {
            if Graph::IsLoopBackedge((*this).input_graph, goto_op) {
                let target_state = FixedSidetable_optional_BlockState_BlockIndex::op_index_BlockIndex(
                    &raw mut (*this).block_states.base,
                    Block::index((*goto_op).destination),
                );
                let mut old_state =
                    *__Cr_optional_15d95::<MemoryAnalyzer_BlockState>::__Cr_op_deref_c7901(target_state);
                Self::MergeCurrentStateIntoSuccessor(this, (*goto_op).destination);
                if MemoryAnalyzer_BlockState::op_ne(
                    &raw mut old_state,
                    __Cr_optional_15d95::<MemoryAnalyzer_BlockState>::__Cr_op_deref_c7901(target_state),
                ) {
                    // We can never fold allocations inside of the loop into an
                    // allocation before the loop, since this leads to unbounded
                    // allocation size. An unknown `reserved_size` will prevent adding
                    // allocations inside of the loop.
                    __Cr_optional_15d95::<u32>::op_assign_nullopt_t(
                        &raw mut (*__Cr_optional_15d95::<MemoryAnalyzer_BlockState>::__Cr_op_arrow_35013(target_state))
                            .reserved_size,
                        nullopt,
                    );
                    // Redo the analysis from the beginning of the loop.
                    (*this).current_block = Block::index((*goto_op).destination);
                }
                return;
            } else if Block::IsLoop((*goto_op).destination) {
                // Look ahead to detect allocating loops earlier, avoiding a wrong
                // speculation resulting in processing the loop twice.
                let range_1 = Graph::operations_const((*this).input_graph, (*goto_op).destination);
                let mut begin_1 =
                    iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
                let end_1 =
                    iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
                while begin_1.op_ne(end_1) {
                    let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
                    let t_2 = Operation::Effects(op);
                    if t_2.can_allocate() && !ShouldSkipOperation(op) {
                        (*this).state = MemoryAnalyzer_BlockState::new();
                        break;
                    }
                    Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
                }
            }
        }
        {
            rt::local!(range_2, SmallVector_Block_ptr_4);
            SuccessorBlocks(range_2, terminator);
            let _range_2 = rt::guard(range_2);
            for successor in rt::values(SmallVector_Block_ptr_4::begin(range_2), SmallVector_Block_ptr_4::end(range_2))
            {
                Self::MergeCurrentStateIntoSuccessor(this, successor);
            }
        }
    }

    /// We try to merge the new allocation into a previous dominating allocation.
    /// We also allow folding allocations across blocks, as long as there is a
    /// dominating relationship.
    pub unsafe fn ProcessAllocation(this: *mut Self, alloc_: *const AllocateOp) {
        if ShouldSkipOptimizationStep() {
            return;
        }
        let mut new_size = __Cr_optional_15d95::<usize>::__Cr_new_2e22f();
        let size = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(Graph::Get_const(
            (*this).input_graph,
            AllocateOp::size(alloc_).base,
        ));
        if !size.is_null() {
            new_size = __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(ConstantOp::integral(size));
        }
        // If the new allocation has a static size and is of the same type, then we
        // can fold it into the previous allocation unless the folded allocation would
        // exceed `kMaxRegularHeapObjectSize`.
        if (*this).allocation_folding == memory_analyzer_allocation_folding::kDoAllocationFolding
            && !(*this).state.last_allocation.is_null()
            && new_size.base.base.base.base.base.__Cr_has_value_const_bef97()
            && (*this).state.reserved_size.base.base.base.base.base.__Cr_has_value_const_bef97()
            && (*alloc_).type_ == (*(*this).state.last_allocation).type_
            && (*alloc_).type_ != allocation_type::kSharedOld
            && *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut new_size)
                <= (kMaxRegularHeapObjectSize as u32).wrapping_sub(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(
                    &raw mut (*this).state.reserved_size,
                )) as usize
        {
            (*this).state.reserved_size = __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(
                (*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).state.reserved_size))
                    .wrapping_add(*__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut new_size) as u32),
            );
            *raw_hash_map_423c::op_index_1108(&raw mut (*this).folded_into.base.base, &mut { alloc_ }) =
                (*this).state.last_allocation;
            let max_reserved_size = raw_hash_map_a461::op_index_5072(
                &raw mut (*this).reserved_size.base.base,
                &raw mut (*this).state.last_allocation,
            );
            *max_reserved_size = (*max_reserved_size)
                .max(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).state.reserved_size));
            return;
        }
        (*this).state.last_allocation = alloc_;
        __Cr_optional_15d95::<u32>::op_assign_nullopt_t(&raw mut (*this).state.reserved_size, nullopt);
        if new_size.base.base.base.base.base.__Cr_has_value_const_bef97()
            && *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut new_size)
                <= kMaxRegularHeapObjectSize as usize
        {
            (*this).state.reserved_size = __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(
                *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut new_size) as u32,
            );
        }
        // We might be re-visiting the current block. In this case, we need to remove
        // an allocation that can no longer be folded.
        raw_hash_set_9335::erase_AllocateOp_ptr_ref(&raw mut (*this).reserved_size.base.base.base, &{ alloc_ });
        raw_hash_set_49ce::erase_AllocateOp_ptr_ref(&raw mut (*this).folded_into.base.base.base, &{ alloc_ });
    }

    pub unsafe fn ProcessStore(this: *mut Self, store: *const StoreOp) {
        let store_op_index = V::<None_>::new_OpIndex(Graph::Index((*this).input_graph, &raw const (*store).base.base));
        if Self::SkipWriteBarrier(this, store) {
            raw_hash_set_3a4d::insert_V_None__0(
                &raw mut (*this).skipped_write_barriers.base.base,
                &raw const store_op_index,
            );
        } else {
            // We might be re-visiting the current block. In this case, we need to
            // still update the information.
            raw_hash_set_3a4d::erase_V_None_(
                &raw mut (*this).skipped_write_barriers.base.base,
                &raw const store_op_index,
            );
        }
    }

    pub unsafe fn MergeCurrentStateIntoSuccessor(this: *mut Self, successor: *const Block) {
        let target_state = FixedSidetable_optional_BlockState_BlockIndex::op_index_BlockIndex(
            &raw mut (*this).block_states.base,
            Block::index(successor),
        );
        if !__Cr___optional_storage_base_BlockState_3a359::__Cr_has_value_const_8f61d(
            &raw const (*target_state).base.base.base.base.base,
        ) {
            __Cr_optional_15d95::<MemoryAnalyzer_BlockState>::__Cr_op_assign_T_444_c0b3f(target_state, (*this).state);
            return;
        }
        // All predecessors need to have the same last allocation for us to continue
        // folding into it.
        if (*__Cr_optional_15d95::<MemoryAnalyzer_BlockState>::__Cr_op_arrow_35013(target_state)).last_allocation
            != (*this).state.last_allocation
        {
            __Cr_optional_15d95::<MemoryAnalyzer_BlockState>::__Cr_op_assign_T_444_c0b3f(
                target_state,
                MemoryAnalyzer_BlockState::new(),
            );
            return;
        }
        // We take the maximum allocation size of all predecessors. If the size is
        // unknown because it is dynamic, we remember the allocation to eliminate
        // write barriers.
        if (*__Cr_optional_15d95::<MemoryAnalyzer_BlockState>::__Cr_op_arrow_35013(target_state))
            .reserved_size
            .base
            .base
            .base
            .base
            .base
            .__Cr_has_value_const_bef97()
            && (*this).state.reserved_size.base.base.base.base.base.__Cr_has_value_const_bef97()
        {
            (*__Cr_optional_15d95::<MemoryAnalyzer_BlockState>::__Cr_op_arrow_35013(target_state)).reserved_size =
                __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(
                    (*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(
                        &raw mut (*__Cr_optional_15d95::<MemoryAnalyzer_BlockState>::__Cr_op_arrow_35013(target_state))
                            .reserved_size,
                    ))
                    .max(*__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).state.reserved_size)),
                );
        } else {
            __Cr_optional_15d95::<u32>::op_assign_nullopt_t(
                &raw mut (*__Cr_optional_15d95::<MemoryAnalyzer_BlockState>::__Cr_op_arrow_35013(target_state))
                    .reserved_size,
                nullopt,
            );
        }
    }
}

#[inline]
pub unsafe fn ValueNeedsWriteBarrier(graph: *const Graph, value: *const Operation, isolate: *mut Isolate) -> bool {
    if Operation::turboshaft_Is_const_1005_782df::<
        { turboshaft_mask_93ab5 },
        { OpMaskT_TaggedBitcastOp_0dd3::turboshaft_value_bcd49 },
    >(value)
    {
        return false;
    } else {
        let constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(value);
        if !constant.is_null() {
            if (*constant).kind == constant_op_kind::kHeapObject {
                let mut root_index: RootIndex = 0;
                if RootsTable::IsRootHandle_HeapObject(
                    Isolate::roots_table(isolate),
                    ConstantOp::handle(constant),
                    &raw mut root_index,
                ) && RootsTable::IsImmortalImmovable(root_index)
                {
                    return false;
                }
            } else if (*constant).kind == constant_op_kind::kSmi {
                return false;
            }
        } else {
            let phi = Operation::turboshaft_TryCast_const_1024_c504d::<
                PhiOp,
                { OperationT::<PhiOp>::turboshaft_opcode_bc690 },
            >(value);
            if !phi.is_null() {
                if op_eq_MaybeRegisterRepresentation((*phi).rep.base, RegisterRepresentation::Tagged().base) {
                    return any_of_Vector_const_OpIndex_Lambda(
                        OperationT::<PhiOp>::turboshaft_inputs_const_1f6ad(phi as *const OperationT<PhiOp>),
                        &ValueNeedsWriteBarrier_Lambda { graph, isolate },
                    );
                }
            }
        }
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNeedsWriteBarrier_Lambda {
    pub graph: *const Graph,
    pub isolate: *mut Isolate,
}

impl ValueNeedsWriteBarrier_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, input: OpIndex) -> bool {
        let input_op = Graph::Get_const((*this).graph, input);
        // If we have a Phi as the Phi's input, we give up to avoid infinite
        // recursion.
        if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(input_op) {
            return true;
        }
        ValueNeedsWriteBarrier((*this).graph, input_op, (*this).isolate)
    }
}

#[inline]
pub unsafe fn UnwrapAllocate(graph: *const Graph, mut op: *const Operation) -> *const AllocateOp {
    loop {
        let allocate = Operation::turboshaft_TryCast_const_1024_c504d::<
            AllocateOp,
            { OperationT::<AllocateOp>::turboshaft_opcode_34417 },
        >(op);
        if !allocate.is_null() {
            return allocate;
        } else {
            let bitcast = Operation::turboshaft_TryCast_const_1024_c504d::<
                TaggedBitcastOp,
                { OperationT::<TaggedBitcastOp>::turboshaft_opcode_08d20 },
            >(op);
            if !bitcast.is_null() {
                op = Graph::Get_const(graph, TaggedBitcastOp::input(bitcast));
            } else {
                let binop = Operation::turboshaft_TryCast_const_1024_c504d::<
                    WordBinopOp,
                    { OperationT::<WordBinopOp>::turboshaft_opcode_1c39e },
                >(op);
                if !binop.is_null()
                    && op_eq(
                        (*binop).kind,
                        turboshaft_any_of_2aecf::<u8, __Cr___tuple_impl_babb9>::new_Kind_ref(
                            &word_binop_op_kind::kAdd,
                            &word_binop_op_kind::kSub,
                        ),
                    )
                {
                    op = Graph::Get_const(graph, WordBinopOp::left_Word(binop).base);
                } else {
                    return std::ptr::null::<AllocateOp>();
                }
            }
        }
    }
}

/// The main purpose of memory optimization is folding multiple allocations
/// into one. For this, the first allocation reserves additional space, that is
/// consumed by subsequent allocations, which only move the allocation top
/// pointer and are therefore guaranteed to succeed. Another nice side-effect
/// of allocation folding is that more stores are performed on the most recent
/// allocation, which allows us to eliminate the write barrier for the store.
///
/// This analysis works by keeping track of the most recent non-folded
/// allocation, as well as the number of bytes this allocation needs to reserve
/// to satisfy all subsequent allocations.
/// We can do write barrier elimination across loops if the loop does not
/// contain any potentially allocating operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryAnalyzer {
    pub data: *mut PipelineData,
    pub phase_zone: *mut Zone,
    pub input_graph: *const Graph,
    pub isolate_: *mut Isolate,
    pub allocation_folding: MemoryAnalyzer_AllocationFolding,
    pub is_wasm: bool,
    pub block_states: FixedBlockSidetable<__Cr_optional_15d95<MemoryAnalyzer_BlockState>>,
    pub folded_into: ZoneAbslFlatHashMap_3b1c,
    pub skipped_write_barriers: ZoneAbslFlatHashSet_V_None__c8df,
    pub reserved_size: ZoneAbslFlatHashMap_const_AllocateOp_ptr_u32_Hash_Eq,
    pub current_block: BlockIndex,
    pub state: MemoryAnalyzer_BlockState,
    pub pipeline_kind: TurboshaftPipelineKind,
}

impl MemoryAnalyzer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashMap_const_AllocateOp_ptr_u32_Hash_Eq::internal_dtor_ac0a6(&raw mut (*this).reserved_size);
        ZoneAbslFlatHashSet_V_None__c8df::internal_dtor_29302(&raw mut (*this).skipped_write_barriers);
        ZoneAbslFlatHashMap_3b1c::internal_dtor_34a6d(&raw mut (*this).folded_into);
    }
}

pub type MemoryAnalyzer_AllocationFolding = i32;
pub mod memory_analyzer_allocation_folding {
    pub const kDoAllocationFolding: i32 = 0;
    pub const kDontAllocationFolding: i32 = 1;
}

impl MemoryAnalyzer {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        data: *mut PipelineData,
        phase_zone: *mut Zone,
        input_graph: *const Graph,
        allocation_folding: MemoryAnalyzer_AllocationFolding,
        is_wasm: bool,
    ) {
        (*this).data = data;
        (*this).phase_zone = phase_zone;
        (*this).input_graph = input_graph;
        (*this).isolate_ = PipelineData::isolate((*this).data);
        (*this).allocation_folding = allocation_folding;
        (*this).is_wasm = is_wasm;
        (*this).block_states =
            FixedBlockSidetable::<__Cr_optional_15d95<MemoryAnalyzer_BlockState>>::turboshaft_new_usize_Zone_ptr_b5543(
                Graph::block_count((*this).input_graph) as usize,
                (*this).phase_zone,
            );
        ZoneAbslFlatHashMap_3b1c::internal_ctor_Zone_ptr_usize_ce547(
            &raw mut (*this).folded_into,
            (*this).phase_zone,
            0,
        );
        ZoneAbslFlatHashSet_V_None__c8df::internal_ctor_Zone_ptr_usize_39c0c(
            &raw mut (*this).skipped_write_barriers,
            (*this).phase_zone,
            0,
        );
        ZoneAbslFlatHashMap_const_AllocateOp_ptr_u32_Hash_Eq::internal_ctor_Zone_ptr_usize_93a28(
            &raw mut (*this).reserved_size,
            (*this).phase_zone,
            0,
        );
        (*this).current_block = BlockIndex::new_u32(0);
        (*this).state = MemoryAnalyzer_BlockState::new();
        (*this).pipeline_kind = PipelineData::pipeline_kind((*this).data);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryAnalyzer_BlockState {
    pub last_allocation: *const AllocateOp,
    pub reserved_size: __Cr_optional_15d95<u32>,
}

impl MemoryAnalyzer_BlockState {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            last_allocation: std::ptr::null::<AllocateOp>(),
            reserved_size: __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        }
    }

    #[inline]
    pub unsafe fn op_ne(this: *mut Self, other: *const Self) -> bool {
        (*this).last_allocation != (*other).last_allocation
            || op_ne_u32_u32_0(&raw const (*this).reserved_size, &raw const (*other).reserved_size)
    }
}

impl MemoryAnalyzer {
    #[inline]
    pub unsafe fn IsPartOfLastAllocation(this: *mut Self, op: *const Operation) -> bool {
        let allocation = UnwrapAllocate((*this).input_graph, op);
        if allocation.is_null() {
            return false;
        }
        if (*this).state.last_allocation.is_null() {
            return false;
        }
        if (*(*this).state.last_allocation).type_ != allocation_type::kYoung {
            return false;
        }
        if (*this).state.last_allocation == allocation {
            return true;
        }
        let it = raw_hash_set_49ce::container_internal_find_T_3509_c3cd3(
            &raw mut (*this).folded_into.base.base.base,
            &raw const allocation,
        );
        if container_internal_op_eq_iterator_ref_iterator_ref_929b3::<
            FlatHashMapPolicy<*const AllocateOp, *const AllocateOp>,
            HashEq_Hash<*const AllocateOp>,
            HashEq_Eq<*const AllocateOp>,
            pair<*const AllocateOp, *const AllocateOp>,
            map_slot_type<*const AllocateOp, *const AllocateOp>,
        >(
            &raw const it,
            &raw_hash_set_49ce::end::<map_slot_type<*const AllocateOp, *const AllocateOp>>(
                &raw mut (*this).folded_into.base.base.base,
            ),
        ) {
            return false;
        }
        (*raw_hash_set_49ce_iterator::op_arrow(&raw const it)).second == (*this).state.last_allocation
    }

    #[inline]
    pub unsafe fn SkipWriteBarrier(this: *mut Self, store: *const StoreOp) -> bool {
        let object = Graph::Get_const((*this).input_graph, StoreOp::base(store));
        let value = Graph::Get_const((*this).input_graph, StoreOp::value(store));
        let write_barrier_kind = (*store).write_barrier;
        if write_barrier_kind == kNoWriteBarrier {
            return false;
        }
        if write_barrier_kind != kAssertNoWriteBarrier {
            // If we have {kAssertNoWriteBarrier}, we cannot skip elimination
            // checks.
            if ShouldSkipOptimizationStep() {
                return false;
            }
        }
        if Self::IsPartOfLastAllocation(this, object) {
            return true;
        }
        if !ValueNeedsWriteBarrier((*this).input_graph, value, (*this).isolate_) {
            return true;
        }
        if FlagValues::disable_write_barriers.to_bool() {
            return true;
        }
        if write_barrier_kind == kAssertNoWriteBarrier {
            rt::local!(str_, stringstream);
            stringstream::ctor(str_);
            let _str = rt::guard(str_);
            {
                rt::temp!(t_1, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_OpIndex(
                                op_shl_char_traits_i8_i8_ptr(
                                    (str_ as *mut u8).add(16) as *mut ostream,
                                    c"MemoryOptimizationReducer could not remove write barrier for operation\n  #"
                                        .as_ptr(),
                                ),
                                Graph::Index((*this).input_graph, &raw const (*store).base.base),
                            ),
                            c": ".as_ptr(),
                        ),
                        {
                            Operation::ToString(t_1.p(), &raw const (*store).base.base);
                            t_1.live()
                        },
                    ),
                    c"\n".as_ptr(),
                );
            }
            {
                rt::temp!(t_2, string);
                V8_Fatal(
                    c"%s".as_ptr(),
                    rt::va!(string::__Cr_c_str_const_e0295({
                        stringstream::str__const(t_2.p(), str_);
                        t_2.live()
                    })),
                )
            }
        }
        false
    }

    #[inline]
    pub unsafe fn IsFoldedAllocation(this: *mut Self, op: V_AnyOrNone) -> bool {
        raw_hash_set_49ce::count_const_AllocateOp_ptr(
            &raw const (*this).folded_into.base.base.base,
            &Operation::turboshaft_TryCast_const_1024_c504d::<
                AllocateOp,
                { OperationT::<AllocateOp>::turboshaft_opcode_34417 },
            >(Graph::Get_const((*this).input_graph, op.base)),
        ) != 0
    }

    #[inline]
    pub unsafe fn ReservedSize(this: *mut Self, alloc_: V_AnyOrNone) -> __Cr_optional_15d95<u32> {
        let it = raw_hash_set_9335::container_internal_find_T_3509_c3cd3(
            &raw mut (*this).reserved_size.base.base.base,
            &Operation::turboshaft_TryCast_const_1024_c504d::<
                AllocateOp,
                { OperationT::<AllocateOp>::turboshaft_opcode_34417 },
            >(Graph::Get_const((*this).input_graph, alloc_.base)),
        );
        if container_internal_op_ne_iterator_ref_iterator_ref_258f9::<
            FlatHashMapPolicy<*const AllocateOp, u32>,
            HashEq_Hash<*const AllocateOp>,
            HashEq_Eq<*const AllocateOp>,
            pair<*const AllocateOp, u32>,
            map_slot_type<*const AllocateOp, u32>,
        >(
            &raw const it,
            &raw_hash_set_9335::end::<map_slot_type<*const AllocateOp, u32>>(
                &raw mut (*this).reserved_size.base.base.base,
            ),
        ) {
            return __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(
                (*raw_hash_set_9335_iterator::op_arrow(&raw const it)).second,
            );
        }
        __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryOptimizationReducer<Next> {
    pub base: Next,
    pub analyzer_: __Cr_optional_695cf<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>,
    pub isolate_: *mut Isolate,
    pub allocate_builtin_descriptor_: *const TSCallDescriptor,
    pub allocate_wasm_shared_builtin_descriptor_: *const TSCallDescriptor,
    pub top_: [__Cr_optional_Variable_574c0; 2],
    pub skipped_write_barrier_kind_: WriteBarrierKind,
}

pub type MemoryOptimizationReducer_9a00 = MemoryOptimizationReducer<
    BranchEliminationReducer<turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>>,
>;

impl MemoryOptimizationReducer_9a00 {
    #[inline]
    pub unsafe fn turboshaft_ctor_16e74(this: *mut Self) {
        BranchEliminationReducer::<turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>>::turboshaft_ctor_02309(this as *mut BranchEliminationReducer<turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>>);
        __Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::ctor(&raw mut (*this).analyzer_);
        (*this).isolate_ =
            PipelineData::isolate(Assembler_GraphVisitor_0103::data(Self::Asm::<Assembler_GraphVisitor_0103>(this)));
        (*this).allocate_builtin_descriptor_ = std::ptr::null::<TSCallDescriptor>();
        (*this).allocate_wasm_shared_builtin_descriptor_ = std::ptr::null::<TSCallDescriptor>();
        rt::construct_array(
            &raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0,
            rt::len(&raw const (*this).top_),
            |e_1| *e_1 = __Cr_optional_Variable_574c0::__Cr_new_0c043(),
        );
        (*this).skipped_write_barrier_kind_ =
            if FlagValues::verify_write_barriers.to_bool() { kSkippedWriteBarrier } else { kNoWriteBarrier };
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_57593(this: *mut Self) {
        __Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::__Cr_dtor_f7bfb(
            &raw mut (*this).analyzer_,
        );
        BranchEliminationReducer::<turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>>::turboshaft_dtor_86c7f(this as *mut BranchEliminationReducer<turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>>);
    }

    // TODO(dmercadier): Add static_assert that this is ran as part of a
    // CopyingPhase.

    #[inline]
    pub unsafe fn turboshaft_Analyze_54fd6(this: *mut Self) {
        let info =
            PipelineData::info(Assembler_GraphVisitor_0103::data(Self::Asm::<Assembler_GraphVisitor_0103>(this)));
        let mut is_wasm = OptimizedCompilationInfo::IsWasm(info) || OptimizedCompilationInfo::IsWasmBuiltin(info);
        __Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::emplace_PipelineData_ptr_9452(
            &raw mut (*this).analyzer_,
            &mut Assembler_GraphVisitor_0103::data(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
            &mut Assembler_GraphVisitor_0103::phase_zone(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
            Assembler_GraphVisitor_0103::input_graph(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
            &mut if OptimizedCompilationInfo::allocation_folding(info) {
                memory_analyzer_allocation_folding::kDoAllocationFolding
            } else {
                memory_analyzer_allocation_folding::kDontAllocationFolding
            },
            &raw mut is_wasm,
        );
        MemoryAnalyzer::Run(
            __Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::__Cr_op_arrow_f3827(
                &raw mut (*this).analyzer_,
            ),
        );
        turboshaft_LateLoadEliminationReducer_5058f::<WasmCodeCoverageReducer_4963>::Analyze(
            this as *mut turboshaft_LateLoadEliminationReducer_5058f<WasmCodeCoverageReducer_4963>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphStore_V_None__StoreOp_ref_9ddcf(
        this: *mut Self,
        ig_index: V<None_>,
        store: *const StoreOp,
    ) -> V<None_> {
        if (*store).write_barrier != kAssertNoWriteBarrier {
            // We cannot skip this optimization if we have to eliminate a
            // {kAssertNoWriteBarrier}.
            if ShouldSkipOptimizationStep() {
                return V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_60ea>::turboshaft_ReduceInputGraphStore_OpIndex_StoreOp_ref_897ea(this as *mut UniformReducerAdapter<ValueNumberingReducer_60ea>, ig_index.base, store));
            }
        }
        if raw_hash_set_3a4d::count_V_None_(&raw const (*__Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::__Cr_op_arrow_f3827(&raw mut (*this).analyzer_)).skipped_write_barriers.base.base, &raw const ig_index) != 0 {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_6a8da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, GraphVisitor_98b2::turboshaft_MapToNewGraph_0_OpIndex_i32_237_bfb02(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2, StoreOp::base(store), -1), GraphVisitor_98b2::turboshaft_MapToNewGraph_0_OptionalOpIndex_i32_464_63bd5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2, StoreOp::index(store), -1), GraphVisitor_98b2::turboshaft_MapToNewGraph_0_OpIndex_i32_237_bfb02(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2, StoreOp::value(store), -1), (*store).kind, (*store).stored_rep, (*this).skipped_write_barrier_kind_, StoreOp::memory_order(store), (*store).offset, (*store).element_size_log2, (*store).maybe_initializing_or_transitioning, StoreOp::trusted_pointer_tag(store));
            return V::<None_>::Invalid();
        }
        // Checking if we can realx a FullWriteBarrier into a PointerWriteBarrier.
        // Note that it's important to do this here in REDUCE_INPUT_GRAPH rather
        // than in a REDUCE method, since this allows DecideObjectIsSmi to see
        // Allocates from the input_graph (which don't exist in the output graph
        // since the current reducer lowers them).
        if (*store).write_barrier == kFullWriteBarrier
            && DecideObjectIsSmi(
                Assembler_GraphVisitor_0103::input_graph(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
                V::<Object>::new_OpIndex(StoreOp::value(store)),
                0,
            ) == is_smi_decision::kFalse
        {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_6a8da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, GraphVisitor_98b2::turboshaft_MapToNewGraph_0_OpIndex_i32_237_bfb02(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2, StoreOp::base(store), -1), GraphVisitor_98b2::turboshaft_MapToNewGraph_0_OptionalOpIndex_i32_464_63bd5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2, StoreOp::index(store), -1), GraphVisitor_98b2::turboshaft_MapToNewGraph_0_OpIndex_i32_237_bfb02(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2, StoreOp::value(store), -1), (*store).kind, (*store).stored_rep, kPointerWriteBarrier, StoreOp::memory_order(store), (*store).offset, (*store).element_size_log2, (*store).maybe_initializing_or_transitioning, StoreOp::trusted_pointer_tag(store));
            return V::<None_>::Invalid();
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_60ea>::turboshaft_ReduceInputGraphStore_OpIndex_StoreOp_ref_897ea(this as *mut UniformReducerAdapter<ValueNumberingReducer_60ea>, ig_index.base, store))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceAllocate_V_Word64_AllocationType_AllocationAlignment_e8d58(
        this: *mut Self,
        size: V<WordWithBits<64>>,
        mut type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> V<HeapObject> {
        if type_ == allocation_type::kSharedOld {
            let allocate_builtin =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_NumberConstant_f64_ffe0e(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this))
                        .base_GraphVisitor_98b2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    builtin::WasmAllocateInSharedHeap as f64,
                )
                .base;
            let allocated = AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_175fb::<UntaggedUnion<Any, None_>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(allocate_builtin), initializer_list::<OpIndex> { __begin_: &[size.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_SmiConstant_Tagged_Smi_d34cd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, Smi::FromInt(alignment as i32)).base] as *const [OpIndex; 2] as *const OpIndex, __size_: 2 }, Self::turboshaft_AllocateWasmSharedBuiltinDescriptor_3deec(this), OpEffects::new().CanCallAnything()).base;
            return V::<HeapObject>::new_OpIndex(allocated);
        }
        if FlagValues::single_generation.to_bool() && type_ == allocation_type::kYoung {
            type_ = allocation_type::kOld;
        }
        let top_address = V::<WordWithBits<64>>::new_OpIndex(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_IsolateField_IsolateFieldId_c3538(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this))
                    .base_GraphVisitor_98b2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                if type_ == allocation_type::kYoung {
                    isolate_field_id::kNewAllocationInfoTop
                } else {
                    isolate_field_id::kOldAllocationInfoTop
                },
            ),
        );
        if MemoryAnalyzer::IsFoldedAllocation(
            __Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::__Cr_op_arrow_f3827(
                &raw mut (*this).analyzer_,
            ),
            Assembler_GraphVisitor_0103::current_operation_origin(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
        ) {
            let obj_addr = V::<WordWithBits<64>>::new_OpIndex(VariableReducer_60fb::GetVariable(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base,
                Self::turboshaft_top_AllocationType_533b4(this, type_),
            ));
            VariableReducer_60fb::turboshaft_SetVariable_Variable_OpIndex_108be(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base, Self::turboshaft_top_AllocationType_533b4(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_85855(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(VariableReducer_60fb::GetVariable(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base, Self::turboshaft_top_AllocationType_533b4(this, type_))), ConstOrV_Word64_usize::new_Word64(size)).base);
            AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_865f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, top_address.base, VariableReducer_60fb::GetVariable(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base, Self::turboshaft_top_AllocationType_533b4(this, type_)), MemoryRepresentation::UintPtr(), 0);
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_BitcastWordPtrToHeapObject_V_Word64_44a0b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_85855(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(obj_addr), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_IntPtrConstant_isize_54217(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, kHeapObjectTag as isize))));
        }
        VariableReducer_60fb::turboshaft_SetVariable_Variable_OpIndex_108be(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base, Self::turboshaft_top_AllocationType_533b4(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_LoadOffHeap_OpIndex_MemoryRepresentation_494d1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, top_address.base, MemoryRepresentation::UintPtr()));
        let allocate_builtin: V<CallTarget> = if !(*__Cr_optional_695cf::<
            MemoryAnalyzer,
            __optional_move_base_MemoryAnalyzer_0,
        >::__Cr_op_arrow_f3827(&raw mut (*this).analyzer_))
        .is_wasm
        {
            if type_ == allocation_type::kYoung {
                V::<CallTarget>::new_T::<Code>(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_BuiltinCode_Builtin_Isolate_ptr_d758b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, builtin::AllocateInYoungGeneration, (*this).isolate_))
            } else {
                V::<CallTarget>::new_T::<Code>(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_BuiltinCode_Builtin_Isolate_ptr_d758b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, builtin::AllocateInOldGeneration, (*this).isolate_))
            }
        } else {
            // This lowering is used by Wasm, where we compile isolate-independent
            // code. Builtin calls simply encode the target builtin ID, which will
            // be patched to the builtin's address later.
            if (*this).isolate_.is_null() {
                let builtin: Builtin = if type_ == allocation_type::kYoung {
                    builtin::WasmAllocateInYoungGeneration
                } else {
                    builtin::WasmAllocateInOldGeneration
                };
                V::<CallTarget>::new_T::<Smi>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_SmiConstant_Tagged_Smi_d34cd(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this))
                            .base_GraphVisitor_98b2
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        Smi::internal_FromEnum_T_92_7a213(builtin),
                    ),
                )
            } else if type_ == allocation_type::kYoung {
                V::<CallTarget>::new_T::<Code>(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_BuiltinCode_Builtin_Isolate_ptr_d758b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, builtin::WasmAllocateInYoungGeneration, (*this).isolate_))
            } else {
                V::<CallTarget>::new_T::<Code>(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_BuiltinCode_Builtin_Isolate_ptr_d758b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, builtin::WasmAllocateInOldGeneration, (*this).isolate_))
            }
        };
        let call_runtime = Assembler_GraphVisitor_0103::NewBlock(Self::Asm::<Assembler_GraphVisitor_0103>(this));
        let done = Assembler_GraphVisitor_0103::NewBlock(Self::Asm::<Assembler_GraphVisitor_0103>(this));
        let limit_address = Self::turboshaft_GetLimitAddress_AllocationType_6a748(this, type_);
        // If the allocation size is not statically known or is known to be larger
        // than kMaxRegularHeapObjectSize, do not update {top(type)} in case of a
        // runtime call. This is needed because we cannot allocation-fold large and
        // normal-sized objects.
        let mut constant_size: usize = 0;
        if !(*AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::matcher(
            &raw const (*Self::Asm::<Assembler_GraphVisitor_0103>(this))
                .base_GraphVisitor_98b2
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        ))
        .MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<WordWithBits<64>>(size),
            WordRepresentation::WordPtr(),
            &raw mut constant_size,
            std::ptr::null_mut::<isize>(),
        ) || constant_size > kMaxRegularHeapObjectSize as usize
        {
            let result = VariableReducer_60fb::NewLoopInvariantVariable(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base,
                RegisterRepresentation::Tagged().base,
            );
            if constant_size == 0 {
                // Check if we can do bump pointer allocation here.
                let top_value = V::<WordWithBits<64>>::new_OpIndex(VariableReducer_60fb::GetVariable(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base,
                    Self::turboshaft_top_AllocationType_533b4(this, type_),
                ));
                VariableReducer_60fb::turboshaft_SetVariable_Variable_OpIndex_108be(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base, result, AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_BitcastWordPtrToHeapObject_V_Word64_44a0b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_85855(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(top_value), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_IntPtrConstant_isize_54217(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, kHeapObjectTag as isize)))).base);
                let new_top = AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_85855(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(top_value), ConstOrV_Word64_usize::new_Word64(size));
                let limit = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_LoadOffHeap_OpIndex_MemoryRepresentation_494d1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, limit_address.base, MemoryRepresentation::UintPtr()));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_GotoIfNot_ConditionWithHint_Block_ptr_e7479(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_UintPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_bdc7b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(new_top), ConstOrV_Word64_usize::new_Word64(limit)), branch_hint::kTrue), call_runtime);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_GotoIfNot_ConditionWithHint_Block_ptr_e7479(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_UintPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_bdc7b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(size), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_IntPtrConstant_isize_54217(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, kMaxRegularHeapObjectSize as isize))), branch_hint::kTrue), call_runtime);
                if FlagValues::verify_write_barriers.to_bool() {
                    Self::turboshaft_SetLastYoungAllocation_AllocationType_V_Word64_179cb(this, type_, top_value);
                }
                VariableReducer_60fb::turboshaft_SetVariable_Variable_OpIndex_108be(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base,
                    Self::turboshaft_top_AllocationType_533b4(this, type_),
                    new_top.base,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_865f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, top_address.base, new_top.base, MemoryRepresentation::UintPtr(), 0);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Goto_Block_ptr_2459e(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this))
                        .base_GraphVisitor_98b2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    done,
                );
            }
            if constant_size != 0
                || Assembler_GraphVisitor_0103::Bind(
                    Self::Asm::<Assembler_GraphVisitor_0103>(this),
                    call_runtime,
                    SourceLocation::CurrentIfDebug(),
                )
            {
                VariableReducer_60fb::turboshaft_SetVariable_Variable_OpIndex_108be(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base, result, AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_175fb::<HeapObject>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, allocate_builtin, initializer_list::<OpIndex> { __begin_: &[size.base] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, Self::turboshaft_AllocateBuiltinDescriptor_9934e(this), OpEffects::new().CanAllocate()).base);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Goto_Block_ptr_2459e(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this))
                        .base_GraphVisitor_98b2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    done,
                );
            }
            Assembler_GraphVisitor_0103::BindReachable(Self::Asm::<Assembler_GraphVisitor_0103>(this), done);
            return V::<HeapObject>::new_OpIndex(VariableReducer_60fb::GetVariable(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base,
                result,
            ));
        }
        let mut c = MemoryAnalyzer::ReservedSize(
            __Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::__Cr_op_arrow_f3827(
                &raw mut (*this).analyzer_,
            ),
            Assembler_GraphVisitor_0103::current_operation_origin(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
        );
        let reservation_size: V<WordWithBits<64>> = if c.__Cr_to_bool_const_b2e93() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_UintPtrConstant_usize_b7ede(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this))
                    .base_GraphVisitor_98b2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut c) as usize,
            )
        } else {
            size
        };
        // Check if we can do bump pointer allocation here.
        let reachable = AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_GotoIfNot_V_Word32_Block_ptr_BranchHint_c91a7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_UintPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_bdc7b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(size), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_IntPtrConstant_isize_54217(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, kMaxRegularHeapObjectSize as isize))), call_runtime, branch_hint::kTrue) != kGotoDestination;
        if reachable {
            let limit = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_LoadOffHeap_OpIndex_MemoryRepresentation_494d1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, limit_address.base, MemoryRepresentation::UintPtr()));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_8cffe(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_UintPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_bdc7b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_85855(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(VariableReducer_60fb::GetVariable(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base, Self::turboshaft_top_AllocationType_533b4(this, type_))), ConstOrV_Word64_usize::new_Word64(reservation_size))), ConstOrV_Word64_usize::new_Word64(limit)), done, call_runtime, branch_hint::kTrue);
        }
        // Call the runtime if bump pointer area exhausted.
        if Assembler_GraphVisitor_0103::Bind(
            Self::Asm::<Assembler_GraphVisitor_0103>(this),
            call_runtime,
            SourceLocation::CurrentIfDebug(),
        ) {
            let allocated = AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_175fb::<HeapObject>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, allocate_builtin, initializer_list::<OpIndex> { __begin_: &[reservation_size.base] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, Self::turboshaft_AllocateBuiltinDescriptor_9934e(this), OpEffects::new().CanAllocate());
            VariableReducer_60fb::turboshaft_SetVariable_Variable_OpIndex_108be(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base, Self::turboshaft_top_AllocationType_533b4(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_WordPtrSub_ConstOrV_Word64_usize_ConstOrV_Word64_usize_e2a82(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_BitcastHeapObjectToWordPtr_V_HeapObject_f8a6a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, allocated)), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_IntPtrConstant_isize_54217(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, kHeapObjectTag as isize))).base);
            AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Goto_Block_ptr_2459e(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this))
                    .base_GraphVisitor_98b2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                done,
            );
        }
        Assembler_GraphVisitor_0103::BindReachable(Self::Asm::<Assembler_GraphVisitor_0103>(this), done);
        // Compute the new top and write it back.
        let obj_addr = V::<WordWithBits<64>>::new_OpIndex(VariableReducer_60fb::GetVariable(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base,
            Self::turboshaft_top_AllocationType_533b4(this, type_),
        ));
        if FlagValues::verify_write_barriers.to_bool() {
            Self::turboshaft_SetLastYoungAllocation_AllocationType_V_Word64_179cb(this, type_, obj_addr);
        }
        VariableReducer_60fb::turboshaft_SetVariable_Variable_OpIndex_108be(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base, Self::turboshaft_top_AllocationType_533b4(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_85855(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(VariableReducer_60fb::GetVariable(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base, Self::turboshaft_top_AllocationType_533b4(this, type_))), ConstOrV_Word64_usize::new_Word64(size)).base);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_865f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, top_address.base, VariableReducer_60fb::GetVariable(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base, Self::turboshaft_top_AllocationType_533b4(this, type_)), MemoryRepresentation::UintPtr(), 0);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_BitcastWordPtrToHeapObject_V_Word64_44a0b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_85855(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(obj_addr), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_IntPtrConstant_isize_54217(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, kHeapObjectTag as isize))))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoadExternalPointer_V_Word32_ExternalPointerTagRange_8f195(
        this: *mut Self,
        handle: V<WordWithBits<32>>,
        tag_range: TagRange,
    ) -> V<WordWithBits<64>> {
        // Decode loaded external pointer.
        let table_address: V<WordWithBits<64>> = if IsSharedExternalPointerType(tag_range) {
            let table_address_address = V::<WordWithBits<64>>::new_OpIndex(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_IsolateField_IsolateFieldId_c3538(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this))
                        .base_GraphVisitor_98b2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    isolate_field_id::kSharedExternalPointerTable,
                ),
            );
            V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_LoadOffHeap_OpIndex_MemoryRepresentation_494d1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, table_address_address.base, MemoryRepresentation::UintPtr()))
        } else {
            V::<WordWithBits<64>>::new_OpIndex(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_IsolateField_IsolateFieldId_c3538(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this))
                        .base_GraphVisitor_98b2
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    isolate_field_id::kExternalPointerTable,
                ),
            )
        };
        let table = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_LoadOffHeap_OpIndex_i32_MemoryRepresentation_adb6f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, table_address.base, Internals::kExternalEntityTableBasePointerOffset, MemoryRepresentation::UintPtr()));
        let index = AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Word32ShiftRightLogical_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ab5ec(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(handle), ConstOrV_Word32_u32::new(kExternalPointerIndexShift));
        let pointer = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_LoadOffHeap_OpIndex_OptionalOpIndex_i32_MemoryRepresentatio_f97a0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, table.base, OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_ChangeUint32ToUint64_ConstOrV_Word32_u32_143b9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(index)).base), 0, MemoryRepresentation::Uint64()));
        // We don't expect to see empty fields here. If this is ever needed,
        // consider using an dedicated empty value entry for those tags instead
        // (i.e. an entry with the right tag and nullptr payload).
        let done = Assembler_GraphVisitor_0103::NewBlock(Self::Asm::<Assembler_GraphVisitor_0103>(this));
        if tag_range.Size() == 1 {
            // The common and simple case: we expect a specific tag.
            let mut tag_bits = AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Word64BitwiseAnd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_5bb56(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(pointer), ConstOrV_Word64_usize::new(kExternalPointerTagMask));
            tag_bits = AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Word64ShiftRightLogical_ConstOrV_Word64_usize_ConstOrV_Word32_u32_68007(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(tag_bits), ConstOrV_Word32_u32::new(kExternalPointerTagShift as u32));
            let tag = AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_a6f37(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(tag_bits));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_GotoIf_V_Word32_Block_ptr_BranchHint_0459c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1ff5f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(tag), ConstOrV_Word32_u32::new(tag_range.first as u32)), done, branch_hint::kTrue);
            // TODO(saelo): it would be nicer to abort here with
            // AbortReason::kExternalPointerTagMismatch. That might require adding a
            // builtin call here though, which is not currently available.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Unreachable_f0151(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this))
                    .base_GraphVisitor_98b2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            );
        } else {
            // Not currently supported. Implement once needed.
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        Assembler_GraphVisitor_0103::BindReachable(Self::Asm::<Assembler_GraphVisitor_0103>(this), done);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_Word64BitwiseAnd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_5bb56(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(pointer), ConstOrV_Word64_usize::new(kExternalPointerPayloadMask))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceMajorGCForCompilerTesting_b43a1(this: *mut Self) -> V<None_> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_CallRuntime_MajorGCForCompilerTesting_V_Context_NoArguments_ref_4065_ca72c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_NoContextConstant_7b313(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base), &CallDescriptorBuilder_NoArguments { _empty: 0 });
        V::<None_>::Invalid()
    }

    #[inline]
    pub unsafe fn turboshaft_top_AllocationType_533b4(
        this: *mut Self,
        type_: AllocationType,
    ) -> SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>> {
        if !(*(&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0).offset(type_ as isize))
            .base
            .base
            .base
            .base
            .base
            .__Cr_has_value_const_bef97()
        {
            __Cr_optional_Variable_574c0::__Cr_emplace_T_467_7cb11(
                (&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0).offset(type_ as isize),
                &mut VariableReducer_60fb::NewLoopInvariantVariable(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base,
                    RegisterRepresentation::WordPtr().base,
                ),
            );
        }
        *__Cr_optional_Variable_574c0::__Cr_value_f7c19(
            (&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0).offset(type_ as isize),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_AllocateBuiltinDescriptor_9934e(this: *mut Self) -> *const TSCallDescriptor {
        if (*this).allocate_builtin_descriptor_.is_null() {
            (*this).allocate_builtin_descriptor_ = CreateAllocateBuiltinDescriptor(
                Assembler_GraphVisitor_0103::graph_zone(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
                (*this).isolate_,
            );
        }
        (*this).allocate_builtin_descriptor_
    }

    #[inline]
    pub unsafe fn turboshaft_AllocateWasmSharedBuiltinDescriptor_3deec(this: *mut Self) -> *const TSCallDescriptor {
        if (*this).allocate_wasm_shared_builtin_descriptor_.is_null() {
            (*this).allocate_wasm_shared_builtin_descriptor_ = CreateAllocateWasmSharedBuiltinDescriptor(
                Assembler_GraphVisitor_0103::graph_zone(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
                (*this).isolate_,
            );
        }
        (*this).allocate_wasm_shared_builtin_descriptor_
    }

    #[inline]
    pub unsafe fn turboshaft_SetLastYoungAllocation_AllocationType_V_Word64_179cb(
        this: *mut Self,
        type_: AllocationType,
        obj: V<WordWithBits<64>>,
    ) {
        let last_value: V<WordWithBits<64>> = if type_ == allocation_type::kYoung {
            obj
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_IntPtrConstant_isize_54217(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this))
                    .base_GraphVisitor_98b2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                0,
            )
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_865f3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_IsolateField_IsolateFieldId_c3538(&raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this)).base_GraphVisitor_98b2.base.base.base.base.base.base.base.base.base.base.base.base.base, isolate_field_id::kLastYoungAllocation), last_value.base, MemoryRepresentation::UintPtr(), 0);
    }

    #[inline]
    pub unsafe fn turboshaft_GetLimitAddress_AllocationType_6a748(
        this: *mut Self,
        type_: AllocationType,
    ) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::new_OpIndex(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_fd6c>>::turboshaft_IsolateField_IsolateFieldId_c3538(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_0103>(this))
                    .base_GraphVisitor_98b2
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                if type_ == allocation_type::kYoung {
                    isolate_field_id::kNewAllocationInfoLimit
                } else {
                    isolate_field_id::kOldAllocationInfoLimit
                },
            ),
        )
    }
}

impl MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_8925>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_e927c(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducer_8925>::turboshaft_ctor_9bf00(
            this as *mut EmitProjectionReducer<ValueNumberingReducer_8925>,
        );
        __Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::ctor(&raw mut (*this).analyzer_);
        (*this).isolate_ =
            PipelineData::isolate(Assembler_GraphVisitor_1865::data(Self::Asm::<Assembler_GraphVisitor_1865>(this)));
        (*this).allocate_builtin_descriptor_ = std::ptr::null::<TSCallDescriptor>();
        (*this).allocate_wasm_shared_builtin_descriptor_ = std::ptr::null::<TSCallDescriptor>();
        rt::construct_array(
            &raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0,
            rt::len(&raw const (*this).top_),
            |e_1| *e_1 = __Cr_optional_Variable_574c0::__Cr_new_0c043(),
        );
        (*this).skipped_write_barrier_kind_ =
            if FlagValues::verify_write_barriers.to_bool() { kSkippedWriteBarrier } else { kNoWriteBarrier };
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_e538e(this: *mut Self) {
        __Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::__Cr_dtor_f7bfb(
            &raw mut (*this).analyzer_,
        );
        EmitProjectionReducer::<ValueNumberingReducer_8925>::turboshaft_dtor_73c71(
            this as *mut EmitProjectionReducer<ValueNumberingReducer_8925>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Analyze_a14ca(this: *mut Self) {
        let info =
            PipelineData::info(Assembler_GraphVisitor_1865::data(Self::Asm::<Assembler_GraphVisitor_1865>(this)));
        let mut is_wasm = OptimizedCompilationInfo::IsWasm(info) || OptimizedCompilationInfo::IsWasmBuiltin(info);
        __Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::emplace_PipelineData_ptr_9452(
            &raw mut (*this).analyzer_,
            &mut Assembler_GraphVisitor_1865::data(Self::Asm::<Assembler_GraphVisitor_1865>(this)),
            &mut Assembler_GraphVisitor_1865::phase_zone(Self::Asm::<Assembler_GraphVisitor_1865>(this)),
            Assembler_GraphVisitor_1865::input_graph(Self::Asm::<Assembler_GraphVisitor_1865>(this)),
            &mut if OptimizedCompilationInfo::allocation_folding(info) {
                memory_analyzer_allocation_folding::kDoAllocationFolding
            } else {
                memory_analyzer_allocation_folding::kDontAllocationFolding
            },
            &raw mut is_wasm,
        );
        MemoryAnalyzer::Run(
            __Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::__Cr_op_arrow_f3827(
                &raw mut (*this).analyzer_,
            ),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphStore_V_None__StoreOp_ref_37a4d(
        this: *mut Self,
        ig_index: V<None_>,
        store: *const StoreOp,
    ) -> V<None_> {
        if (*store).write_barrier != kAssertNoWriteBarrier {
            // We cannot skip this optimization if we have to eliminate a
            // {kAssertNoWriteBarrier}.
            if ShouldSkipOptimizationStep() {
                return V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_8925>::turboshaft_ReduceInputGraphStore_OpIndex_StoreOp_ref_3c16e(this as *mut UniformReducerAdapter<ValueNumberingReducer_8925>, ig_index.base, store));
            }
        }
        if raw_hash_set_3a4d::count_V_None_(&raw const (*__Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::__Cr_op_arrow_f3827(&raw mut (*this).analyzer_)).skipped_write_barriers.base.base, &raw const ig_index) != 0 {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_2fc88(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, GraphVisitor::<MachineOptimizationReducer_de0b>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_16359(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1, StoreOp::base(store), -1), GraphVisitor::<MachineOptimizationReducer_de0b>::turboshaft_MapToNewGraph_0_OptionalOpIndex_i32_464_6dacd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1, StoreOp::index(store), -1), GraphVisitor::<MachineOptimizationReducer_de0b>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_16359(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1, StoreOp::value(store), -1), (*store).kind, (*store).stored_rep, (*this).skipped_write_barrier_kind_, StoreOp::memory_order(store), (*store).offset, (*store).element_size_log2, (*store).maybe_initializing_or_transitioning, StoreOp::trusted_pointer_tag(store));
            return V::<None_>::Invalid();
        }
        // Checking if we can realx a FullWriteBarrier into a PointerWriteBarrier.
        // Note that it's important to do this here in REDUCE_INPUT_GRAPH rather
        // than in a REDUCE method, since this allows DecideObjectIsSmi to see
        // Allocates from the input_graph (which don't exist in the output graph
        // since the current reducer lowers them).
        if (*store).write_barrier == kFullWriteBarrier
            && DecideObjectIsSmi(
                Assembler_GraphVisitor_1865::input_graph(Self::Asm::<Assembler_GraphVisitor_1865>(this)),
                V::<Object>::new_OpIndex(StoreOp::value(store)),
                0,
            ) == is_smi_decision::kFalse
        {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_2fc88(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, GraphVisitor::<MachineOptimizationReducer_de0b>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_16359(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1, StoreOp::base(store), -1), GraphVisitor::<MachineOptimizationReducer_de0b>::turboshaft_MapToNewGraph_0_OptionalOpIndex_i32_464_6dacd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1, StoreOp::index(store), -1), GraphVisitor::<MachineOptimizationReducer_de0b>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_16359(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1, StoreOp::value(store), -1), (*store).kind, (*store).stored_rep, kPointerWriteBarrier, StoreOp::memory_order(store), (*store).offset, (*store).element_size_log2, (*store).maybe_initializing_or_transitioning, StoreOp::trusted_pointer_tag(store));
            return V::<None_>::Invalid();
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_8925>::turboshaft_ReduceInputGraphStore_OpIndex_StoreOp_ref_3c16e(this as *mut UniformReducerAdapter<ValueNumberingReducer_8925>, ig_index.base, store))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceAllocate_V_Word64_AllocationType_AllocationAlignment_04385(
        this: *mut Self,
        size: V<WordWithBits<64>>,
        mut type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> V<HeapObject> {
        if type_ == allocation_type::kSharedOld {
            let allocate_builtin =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_NumberConstant_f64_40747(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this))
                        .base_GraphVisitor_6ac1
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    builtin::WasmAllocateInSharedHeap as f64,
                )
                .base;
            let allocated = AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_ff85f::<UntaggedUnion<Any, None_>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(allocate_builtin), initializer_list::<OpIndex> { __begin_: &[size.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_SmiConstant_Tagged_Smi_a3ec4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, Smi::FromInt(alignment as i32)).base] as *const [OpIndex; 2] as *const OpIndex, __size_: 2 }, Self::turboshaft_AllocateWasmSharedBuiltinDescriptor_b7200(this), OpEffects::new().CanCallAnything()).base;
            return V::<HeapObject>::new_OpIndex(allocated);
        }
        if FlagValues::single_generation.to_bool() && type_ == allocation_type::kYoung {
            type_ = allocation_type::kOld;
        }
        let top_address = V::<WordWithBits<64>>::new_OpIndex(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_IsolateField_IsolateFieldId_72b6f(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this))
                    .base_GraphVisitor_6ac1
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                if type_ == allocation_type::kYoung {
                    isolate_field_id::kNewAllocationInfoTop
                } else {
                    isolate_field_id::kOldAllocationInfoTop
                },
            ),
        );
        if MemoryAnalyzer::IsFoldedAllocation(
            __Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::__Cr_op_arrow_f3827(
                &raw mut (*this).analyzer_,
            ),
            Assembler_GraphVisitor_1865::current_operation_origin(Self::Asm::<Assembler_GraphVisitor_1865>(this)),
        ) {
            let obj_addr =
                V::<WordWithBits<64>>::new_OpIndex(VariableReducer::<MachineOptimizationReducer_de0b>::GetVariable(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base,
                    Self::turboshaft_top_AllocationType_9cb36(this, type_),
                ));
            VariableReducer::<MachineOptimizationReducer_de0b>::turboshaft_SetVariable_Variable_OpIndex_0d62c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base, Self::turboshaft_top_AllocationType_9cb36(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_479e9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(VariableReducer::<MachineOptimizationReducer_de0b>::GetVariable(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base, Self::turboshaft_top_AllocationType_9cb36(this, type_))), ConstOrV_Word64_usize::new_Word64(size)).base);
            AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_df353(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, top_address.base, VariableReducer::<MachineOptimizationReducer_de0b>::GetVariable(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base, Self::turboshaft_top_AllocationType_9cb36(this, type_)), MemoryRepresentation::UintPtr(), 0);
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_BitcastWordPtrToHeapObject_V_Word64_517da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_479e9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(obj_addr), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_IntPtrConstant_isize_6938c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, kHeapObjectTag as isize))));
        }
        VariableReducer::<MachineOptimizationReducer_de0b>::turboshaft_SetVariable_Variable_OpIndex_0d62c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base, Self::turboshaft_top_AllocationType_9cb36(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_LoadOffHeap_OpIndex_MemoryRepresentation_1053e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, top_address.base, MemoryRepresentation::UintPtr()));
        let allocate_builtin: V<CallTarget> = if !(*__Cr_optional_695cf::<
            MemoryAnalyzer,
            __optional_move_base_MemoryAnalyzer_0,
        >::__Cr_op_arrow_f3827(&raw mut (*this).analyzer_))
        .is_wasm
        {
            if type_ == allocation_type::kYoung {
                V::<CallTarget>::new_T::<Code>(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_BuiltinCode_Builtin_Isolate_ptr_40872(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, builtin::AllocateInYoungGeneration, (*this).isolate_))
            } else {
                V::<CallTarget>::new_T::<Code>(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_BuiltinCode_Builtin_Isolate_ptr_40872(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, builtin::AllocateInOldGeneration, (*this).isolate_))
            }
        } else {
            // This lowering is used by Wasm, where we compile isolate-independent
            // code. Builtin calls simply encode the target builtin ID, which will
            // be patched to the builtin's address later.
            if (*this).isolate_.is_null() {
                let builtin: Builtin = if type_ == allocation_type::kYoung {
                    builtin::WasmAllocateInYoungGeneration
                } else {
                    builtin::WasmAllocateInOldGeneration
                };
                V::<CallTarget>::new_T::<Smi>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_SmiConstant_Tagged_Smi_a3ec4(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this))
                            .base_GraphVisitor_6ac1
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        Smi::internal_FromEnum_T_92_7a213(builtin),
                    ),
                )
            } else if type_ == allocation_type::kYoung {
                V::<CallTarget>::new_T::<Code>(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_BuiltinCode_Builtin_Isolate_ptr_40872(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, builtin::WasmAllocateInYoungGeneration, (*this).isolate_))
            } else {
                V::<CallTarget>::new_T::<Code>(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_BuiltinCode_Builtin_Isolate_ptr_40872(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, builtin::WasmAllocateInOldGeneration, (*this).isolate_))
            }
        };
        let call_runtime = Assembler_GraphVisitor_1865::NewBlock(Self::Asm::<Assembler_GraphVisitor_1865>(this));
        let done = Assembler_GraphVisitor_1865::NewBlock(Self::Asm::<Assembler_GraphVisitor_1865>(this));
        let limit_address = Self::turboshaft_GetLimitAddress_AllocationType_47124(this, type_);
        // If the allocation size is not statically known or is known to be larger
        // than kMaxRegularHeapObjectSize, do not update {top(type)} in case of a
        // runtime call. This is needed because we cannot allocation-fold large and
        // normal-sized objects.
        let mut constant_size: usize = 0;
        if !(*AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::matcher(
            &raw const (*Self::Asm::<Assembler_GraphVisitor_1865>(this))
                .base_GraphVisitor_6ac1
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        ))
        .MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<WordWithBits<64>>(size),
            WordRepresentation::WordPtr(),
            &raw mut constant_size,
            std::ptr::null_mut::<isize>(),
        ) || constant_size > kMaxRegularHeapObjectSize as usize
        {
            let result = VariableReducer::<MachineOptimizationReducer_de0b>::NewLoopInvariantVariable(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base,
                RegisterRepresentation::Tagged().base,
            );
            if constant_size == 0 {
                // Check if we can do bump pointer allocation here.
                let top_value = V::<WordWithBits<64>>::new_OpIndex(
                    VariableReducer::<MachineOptimizationReducer_de0b>::GetVariable(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base,
                        Self::turboshaft_top_AllocationType_9cb36(this, type_),
                    ),
                );
                VariableReducer::<MachineOptimizationReducer_de0b>::turboshaft_SetVariable_Variable_OpIndex_0d62c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base, result, AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_BitcastWordPtrToHeapObject_V_Word64_517da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_479e9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(top_value), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_IntPtrConstant_isize_6938c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, kHeapObjectTag as isize)))).base);
                let new_top = AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_479e9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(top_value), ConstOrV_Word64_usize::new_Word64(size));
                let limit = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_LoadOffHeap_OpIndex_MemoryRepresentation_1053e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, limit_address.base, MemoryRepresentation::UintPtr()));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_GotoIfNot_ConditionWithHint_Block_ptr_db7db(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_UintPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_e7603(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(new_top), ConstOrV_Word64_usize::new_Word64(limit)), branch_hint::kTrue), call_runtime);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_GotoIfNot_ConditionWithHint_Block_ptr_db7db(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_UintPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_e7603(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(size), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_IntPtrConstant_isize_6938c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, kMaxRegularHeapObjectSize as isize))), branch_hint::kTrue), call_runtime);
                if FlagValues::verify_write_barriers.to_bool() {
                    Self::turboshaft_SetLastYoungAllocation_AllocationType_V_Word64_38dd4(this, type_, top_value);
                }
                VariableReducer::<MachineOptimizationReducer_de0b>::turboshaft_SetVariable_Variable_OpIndex_0d62c(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base,
                    Self::turboshaft_top_AllocationType_9cb36(this, type_),
                    new_top.base,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_df353(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, top_address.base, new_top.base, MemoryRepresentation::UintPtr(), 0);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_Goto_Block_ptr_af0cf(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this))
                        .base_GraphVisitor_6ac1
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    done,
                );
            }
            if constant_size != 0
                || Assembler_GraphVisitor_1865::Bind(
                    Self::Asm::<Assembler_GraphVisitor_1865>(this),
                    call_runtime,
                    SourceLocation::CurrentIfDebug(),
                )
            {
                VariableReducer::<MachineOptimizationReducer_de0b>::turboshaft_SetVariable_Variable_OpIndex_0d62c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base, result, AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_ff85f::<HeapObject>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, allocate_builtin, initializer_list::<OpIndex> { __begin_: &[size.base] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, Self::turboshaft_AllocateBuiltinDescriptor_fb274(this), OpEffects::new().CanAllocate()).base);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_Goto_Block_ptr_af0cf(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this))
                        .base_GraphVisitor_6ac1
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    done,
                );
            }
            Assembler_GraphVisitor_1865::BindReachable(Self::Asm::<Assembler_GraphVisitor_1865>(this), done);
            return V::<HeapObject>::new_OpIndex(VariableReducer::<MachineOptimizationReducer_de0b>::GetVariable(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base,
                result,
            ));
        }
        let mut c = MemoryAnalyzer::ReservedSize(
            __Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::__Cr_op_arrow_f3827(
                &raw mut (*this).analyzer_,
            ),
            Assembler_GraphVisitor_1865::current_operation_origin(Self::Asm::<Assembler_GraphVisitor_1865>(this)),
        );
        let reservation_size: V<WordWithBits<64>> = if c.__Cr_to_bool_const_b2e93() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_UintPtrConstant_usize_825e8(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this))
                    .base_GraphVisitor_6ac1
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut c) as usize,
            )
        } else {
            size
        };
        // Check if we can do bump pointer allocation here.
        let reachable = AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_GotoIfNot_V_Word32_Block_ptr_BranchHint_131c4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_UintPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_e7603(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(size), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_IntPtrConstant_isize_6938c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, kMaxRegularHeapObjectSize as isize))), call_runtime, branch_hint::kTrue) != kGotoDestination;
        if reachable {
            let limit = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_LoadOffHeap_OpIndex_MemoryRepresentation_1053e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, limit_address.base, MemoryRepresentation::UintPtr()));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_8cb40(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_UintPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_e7603(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_479e9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(VariableReducer::<MachineOptimizationReducer_de0b>::GetVariable(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base, Self::turboshaft_top_AllocationType_9cb36(this, type_))), ConstOrV_Word64_usize::new_Word64(reservation_size))), ConstOrV_Word64_usize::new_Word64(limit)), done, call_runtime, branch_hint::kTrue);
        }
        // Call the runtime if bump pointer area exhausted.
        if Assembler_GraphVisitor_1865::Bind(
            Self::Asm::<Assembler_GraphVisitor_1865>(this),
            call_runtime,
            SourceLocation::CurrentIfDebug(),
        ) {
            let allocated = AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_ff85f::<HeapObject>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, allocate_builtin, initializer_list::<OpIndex> { __begin_: &[reservation_size.base] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, Self::turboshaft_AllocateBuiltinDescriptor_fb274(this), OpEffects::new().CanAllocate());
            VariableReducer::<MachineOptimizationReducer_de0b>::turboshaft_SetVariable_Variable_OpIndex_0d62c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base, Self::turboshaft_top_AllocationType_9cb36(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_WordPtrSub_ConstOrV_Word64_usize_ConstOrV_Word64_usize_013dc(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_BitcastHeapObjectToWordPtr_V_HeapObject_d1464(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, allocated)), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_IntPtrConstant_isize_6938c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, kHeapObjectTag as isize))).base);
            AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_Goto_Block_ptr_af0cf(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this))
                    .base_GraphVisitor_6ac1
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                done,
            );
        }
        Assembler_GraphVisitor_1865::BindReachable(Self::Asm::<Assembler_GraphVisitor_1865>(this), done);
        // Compute the new top and write it back.
        let obj_addr =
            V::<WordWithBits<64>>::new_OpIndex(VariableReducer::<MachineOptimizationReducer_de0b>::GetVariable(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base,
                Self::turboshaft_top_AllocationType_9cb36(this, type_),
            ));
        if FlagValues::verify_write_barriers.to_bool() {
            Self::turboshaft_SetLastYoungAllocation_AllocationType_V_Word64_38dd4(this, type_, obj_addr);
        }
        VariableReducer::<MachineOptimizationReducer_de0b>::turboshaft_SetVariable_Variable_OpIndex_0d62c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base, Self::turboshaft_top_AllocationType_9cb36(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_479e9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(VariableReducer::<MachineOptimizationReducer_de0b>::GetVariable(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base, Self::turboshaft_top_AllocationType_9cb36(this, type_))), ConstOrV_Word64_usize::new_Word64(size)).base);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_df353(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, top_address.base, VariableReducer::<MachineOptimizationReducer_de0b>::GetVariable(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base, Self::turboshaft_top_AllocationType_9cb36(this, type_)), MemoryRepresentation::UintPtr(), 0);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_BitcastWordPtrToHeapObject_V_Word64_517da(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_479e9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(obj_addr), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_IntPtrConstant_isize_6938c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, kHeapObjectTag as isize))))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoadExternalPointer_V_Word32_ExternalPointerTagRange_10145(
        this: *mut Self,
        handle: V<WordWithBits<32>>,
        tag_range: TagRange,
    ) -> V<WordWithBits<64>> {
        // Decode loaded external pointer.
        let table_address: V<WordWithBits<64>> = if IsSharedExternalPointerType(tag_range) {
            let table_address_address = V::<WordWithBits<64>>::new_OpIndex(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_IsolateField_IsolateFieldId_72b6f(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this))
                        .base_GraphVisitor_6ac1
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    isolate_field_id::kSharedExternalPointerTable,
                ),
            );
            V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_LoadOffHeap_OpIndex_MemoryRepresentation_1053e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, table_address_address.base, MemoryRepresentation::UintPtr()))
        } else {
            V::<WordWithBits<64>>::new_OpIndex(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_IsolateField_IsolateFieldId_72b6f(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this))
                        .base_GraphVisitor_6ac1
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    isolate_field_id::kExternalPointerTable,
                ),
            )
        };
        let table = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_LoadOffHeap_OpIndex_i32_MemoryRepresentation_9dafe(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, table_address.base, Internals::kExternalEntityTableBasePointerOffset, MemoryRepresentation::UintPtr()));
        let index = AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_Word32ShiftRightLogical_ConstOrV_Word32_u32_ConstOrV_Word32_u32_382eb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(handle), ConstOrV_Word32_u32::new(kExternalPointerIndexShift));
        let pointer = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_LoadOffHeap_OpIndex_OptionalOpIndex_i32_MemoryRepresentatio_475ad(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, table.base, OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_ChangeUint32ToUint64_ConstOrV_Word32_u32_94df1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(index)).base), 0, MemoryRepresentation::Uint64()));
        // We don't expect to see empty fields here. If this is ever needed,
        // consider using an dedicated empty value entry for those tags instead
        // (i.e. an entry with the right tag and nullptr payload).
        let done = Assembler_GraphVisitor_1865::NewBlock(Self::Asm::<Assembler_GraphVisitor_1865>(this));
        if tag_range.Size() == 1 {
            // The common and simple case: we expect a specific tag.
            let mut tag_bits = AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_Word64BitwiseAnd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_1271d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(pointer), ConstOrV_Word64_usize::new(kExternalPointerTagMask));
            tag_bits = AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_Word64ShiftRightLogical_ConstOrV_Word64_usize_ConstOrV_Word32_u32_47742(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(tag_bits), ConstOrV_Word32_u32::new(kExternalPointerTagShift as u32));
            let tag = AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_914ed(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(tag_bits));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_GotoIf_V_Word32_Block_ptr_BranchHint_fed92(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_6deee(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(tag), ConstOrV_Word32_u32::new(tag_range.first as u32)), done, branch_hint::kTrue);
            // TODO(saelo): it would be nicer to abort here with
            // AbortReason::kExternalPointerTagMismatch. That might require adding a
            // builtin call here though, which is not currently available.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_Unreachable_8d485(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this))
                    .base_GraphVisitor_6ac1
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            );
        } else {
            // Not currently supported. Implement once needed.
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        Assembler_GraphVisitor_1865::BindReachable(Self::Asm::<Assembler_GraphVisitor_1865>(this), done);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_Word64BitwiseAnd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_1271d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(pointer), ConstOrV_Word64_usize::new(kExternalPointerPayloadMask))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceMajorGCForCompilerTesting_64797(this: *mut Self) -> V<None_> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_CallRuntime_MajorGCForCompilerTesting_V_Context_NoArguments_ref_4065_d80bf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_NoContextConstant_d725d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base), &CallDescriptorBuilder_NoArguments { _empty: 0 });
        V::<None_>::Invalid()
    }

    #[inline]
    pub unsafe fn turboshaft_top_AllocationType_9cb36(
        this: *mut Self,
        type_: AllocationType,
    ) -> SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>> {
        if !(*(&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0).offset(type_ as isize))
            .base
            .base
            .base
            .base
            .base
            .__Cr_has_value_const_bef97()
        {
            __Cr_optional_Variable_574c0::__Cr_emplace_T_467_7cb11(
                (&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0).offset(type_ as isize),
                &mut VariableReducer::<MachineOptimizationReducer_de0b>::NewLoopInvariantVariable(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base,
                    RegisterRepresentation::WordPtr().base,
                ),
            );
        }
        *__Cr_optional_Variable_574c0::__Cr_value_f7c19(
            (&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0).offset(type_ as isize),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_AllocateBuiltinDescriptor_fb274(this: *mut Self) -> *const TSCallDescriptor {
        if (*this).allocate_builtin_descriptor_.is_null() {
            (*this).allocate_builtin_descriptor_ = CreateAllocateBuiltinDescriptor(
                Assembler_GraphVisitor_1865::graph_zone(Self::Asm::<Assembler_GraphVisitor_1865>(this)),
                (*this).isolate_,
            );
        }
        (*this).allocate_builtin_descriptor_
    }

    #[inline]
    pub unsafe fn turboshaft_AllocateWasmSharedBuiltinDescriptor_b7200(this: *mut Self) -> *const TSCallDescriptor {
        if (*this).allocate_wasm_shared_builtin_descriptor_.is_null() {
            (*this).allocate_wasm_shared_builtin_descriptor_ = CreateAllocateWasmSharedBuiltinDescriptor(
                Assembler_GraphVisitor_1865::graph_zone(Self::Asm::<Assembler_GraphVisitor_1865>(this)),
                (*this).isolate_,
            );
        }
        (*this).allocate_wasm_shared_builtin_descriptor_
    }

    #[inline]
    pub unsafe fn turboshaft_SetLastYoungAllocation_AllocationType_V_Word64_38dd4(
        this: *mut Self,
        type_: AllocationType,
        obj: V<WordWithBits<64>>,
    ) {
        let last_value: V<WordWithBits<64>> = if type_ == allocation_type::kYoung {
            obj
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_IntPtrConstant_isize_6938c(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this))
                    .base_GraphVisitor_6ac1
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                0,
            )
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_df353(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_IsolateField_IsolateFieldId_72b6f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base, isolate_field_id::kLastYoungAllocation), last_value.base, MemoryRepresentation::UintPtr(), 0);
    }

    #[inline]
    pub unsafe fn turboshaft_GetLimitAddress_AllocationType_47124(
        this: *mut Self,
        type_: AllocationType,
    ) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::new_OpIndex(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_94fe>>::turboshaft_IsolateField_IsolateFieldId_72b6f(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_1865>(this))
                    .base_GraphVisitor_6ac1
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                if type_ == allocation_type::kYoung {
                    isolate_field_id::kNewAllocationInfoLimit
                } else {
                    isolate_field_id::kOldAllocationInfoLimit
                },
            ),
        )
    }
}

pub type MemoryOptimizationReducer_7f5c =
    MemoryOptimizationReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_490a>>>;

impl MemoryOptimizationReducer_7f5c {
    #[inline]
    pub unsafe fn turboshaft_ctor_51ba6(this: *mut Self) {
        MachineOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer_490a>>::turboshaft_ctor_e2210(
            this as *mut MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_490a>>,
        );
        __Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::ctor(&raw mut (*this).analyzer_);
        (*this).isolate_ =
            PipelineData::isolate(Assembler_GraphVisitor_83cf::data(Self::Asm::<Assembler_GraphVisitor_83cf>(this)));
        (*this).allocate_builtin_descriptor_ = std::ptr::null::<TSCallDescriptor>();
        (*this).allocate_wasm_shared_builtin_descriptor_ = std::ptr::null::<TSCallDescriptor>();
        rt::construct_array(
            &raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0,
            rt::len(&raw const (*this).top_),
            |e_1| *e_1 = __Cr_optional_Variable_574c0::__Cr_new_0c043(),
        );
        (*this).skipped_write_barrier_kind_ =
            if FlagValues::verify_write_barriers.to_bool() { kSkippedWriteBarrier } else { kNoWriteBarrier };
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_149b0(this: *mut Self) {
        __Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::__Cr_dtor_f7bfb(
            &raw mut (*this).analyzer_,
        );
        MachineOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer_490a>>::turboshaft_dtor_117d3(
            this as *mut MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_490a>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Analyze_967b8(this: *mut Self) {
        let info =
            PipelineData::info(Assembler_GraphVisitor_83cf::data(Self::Asm::<Assembler_GraphVisitor_83cf>(this)));
        let mut is_wasm = OptimizedCompilationInfo::IsWasm(info) || OptimizedCompilationInfo::IsWasmBuiltin(info);
        __Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::emplace_PipelineData_ptr_9452(
            &raw mut (*this).analyzer_,
            &mut Assembler_GraphVisitor_83cf::data(Self::Asm::<Assembler_GraphVisitor_83cf>(this)),
            &mut Assembler_GraphVisitor_83cf::phase_zone(Self::Asm::<Assembler_GraphVisitor_83cf>(this)),
            Assembler_GraphVisitor_83cf::input_graph(Self::Asm::<Assembler_GraphVisitor_83cf>(this)),
            &mut if OptimizedCompilationInfo::allocation_folding(info) {
                memory_analyzer_allocation_folding::kDoAllocationFolding
            } else {
                memory_analyzer_allocation_folding::kDontAllocationFolding
            },
            &raw mut is_wasm,
        );
        MemoryAnalyzer::Run(
            __Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::__Cr_op_arrow_f3827(
                &raw mut (*this).analyzer_,
            ),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphStore_V_None__StoreOp_ref_d23ce(
        this: *mut Self,
        ig_index: V<None_>,
        store: *const StoreOp,
    ) -> V<None_> {
        if (*store).write_barrier != kAssertNoWriteBarrier {
            // We cannot skip this optimization if we have to eliminate a
            // {kAssertNoWriteBarrier}.
            if ShouldSkipOptimizationStep() {
                return V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_490a>::turboshaft_ReduceInputGraphStore_OpIndex_StoreOp_ref_0ce42(this as *mut UniformReducerAdapter<ValueNumberingReducer_490a>, ig_index.base, store));
            }
        }
        if raw_hash_set_3a4d::count_V_None_(&raw const (*__Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::__Cr_op_arrow_f3827(&raw mut (*this).analyzer_)).skipped_write_barriers.base.base, &raw const ig_index) != 0 {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_85c69(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, GraphVisitor::<IfElseCascadeToSwitchReducer_84c6>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_5d529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb, StoreOp::base(store), -1), GraphVisitor::<IfElseCascadeToSwitchReducer_84c6>::turboshaft_MapToNewGraph_0_OptionalOpIndex_i32_464_e4f4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb, StoreOp::index(store), -1), GraphVisitor::<IfElseCascadeToSwitchReducer_84c6>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_5d529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb, StoreOp::value(store), -1), (*store).kind, (*store).stored_rep, (*this).skipped_write_barrier_kind_, StoreOp::memory_order(store), (*store).offset, (*store).element_size_log2, (*store).maybe_initializing_or_transitioning, StoreOp::trusted_pointer_tag(store));
            return V::<None_>::Invalid();
        }
        // Checking if we can realx a FullWriteBarrier into a PointerWriteBarrier.
        // Note that it's important to do this here in REDUCE_INPUT_GRAPH rather
        // than in a REDUCE method, since this allows DecideObjectIsSmi to see
        // Allocates from the input_graph (which don't exist in the output graph
        // since the current reducer lowers them).
        if (*store).write_barrier == kFullWriteBarrier
            && DecideObjectIsSmi(
                Assembler_GraphVisitor_83cf::input_graph(Self::Asm::<Assembler_GraphVisitor_83cf>(this)),
                V::<Object>::new_OpIndex(StoreOp::value(store)),
                0,
            ) == is_smi_decision::kFalse
        {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_85c69(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, GraphVisitor::<IfElseCascadeToSwitchReducer_84c6>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_5d529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb, StoreOp::base(store), -1), GraphVisitor::<IfElseCascadeToSwitchReducer_84c6>::turboshaft_MapToNewGraph_0_OptionalOpIndex_i32_464_e4f4b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb, StoreOp::index(store), -1), GraphVisitor::<IfElseCascadeToSwitchReducer_84c6>::turboshaft_MapToNewGraph_0_OpIndex_i32_237_5d529(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb, StoreOp::value(store), -1), (*store).kind, (*store).stored_rep, kPointerWriteBarrier, StoreOp::memory_order(store), (*store).offset, (*store).element_size_log2, (*store).maybe_initializing_or_transitioning, StoreOp::trusted_pointer_tag(store));
            return V::<None_>::Invalid();
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_490a>::turboshaft_ReduceInputGraphStore_OpIndex_StoreOp_ref_0ce42(this as *mut UniformReducerAdapter<ValueNumberingReducer_490a>, ig_index.base, store))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceAllocate_V_Word64_AllocationType_AllocationAlignment_0c061(
        this: *mut Self,
        size: V<WordWithBits<64>>,
        mut type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> V<HeapObject> {
        if type_ == allocation_type::kSharedOld {
            let allocate_builtin =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_NumberConstant_f64_4ffbe(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this))
                        .base_GraphVisitor_32bb
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    builtin::WasmAllocateInSharedHeap as f64,
                )
                .base;
            let allocated = AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_302fb::<UntaggedUnion<Any, None_>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(allocate_builtin), initializer_list::<OpIndex> { __begin_: &[size.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_SmiConstant_Tagged_Smi_80596(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, Smi::FromInt(alignment as i32)).base] as *const [OpIndex; 2] as *const OpIndex, __size_: 2 }, Self::turboshaft_AllocateWasmSharedBuiltinDescriptor_bf38c(this), OpEffects::new().CanCallAnything()).base;
            return V::<HeapObject>::new_OpIndex(allocated);
        }
        if FlagValues::single_generation.to_bool() && type_ == allocation_type::kYoung {
            type_ = allocation_type::kOld;
        }
        let top_address = V::<WordWithBits<64>>::new_OpIndex(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_IsolateField_IsolateFieldId_35f62(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this))
                    .base_GraphVisitor_32bb
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                if type_ == allocation_type::kYoung {
                    isolate_field_id::kNewAllocationInfoTop
                } else {
                    isolate_field_id::kOldAllocationInfoTop
                },
            ),
        );
        if MemoryAnalyzer::IsFoldedAllocation(
            __Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::__Cr_op_arrow_f3827(
                &raw mut (*this).analyzer_,
            ),
            Assembler_GraphVisitor_83cf::current_operation_origin(Self::Asm::<Assembler_GraphVisitor_83cf>(this)),
        ) {
            let obj_addr =
                V::<WordWithBits<64>>::new_OpIndex(VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::GetVariable(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base,
                    Self::turboshaft_top_AllocationType_f7887(this, type_),
                ));
            VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::turboshaft_SetVariable_Variable_OpIndex_ce2af(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base, Self::turboshaft_top_AllocationType_f7887(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_0d6f1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::GetVariable(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base, Self::turboshaft_top_AllocationType_f7887(this, type_))), ConstOrV_Word64_usize::new_Word64(size)).base);
            AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_afd2b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, top_address.base, VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::GetVariable(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base, Self::turboshaft_top_AllocationType_f7887(this, type_)), MemoryRepresentation::UintPtr(), 0);
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_BitcastWordPtrToHeapObject_V_Word64_19bff(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_0d6f1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(obj_addr), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_IntPtrConstant_isize_8b45f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, kHeapObjectTag as isize))));
        }
        VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::turboshaft_SetVariable_Variable_OpIndex_ce2af(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base, Self::turboshaft_top_AllocationType_f7887(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_LoadOffHeap_OpIndex_MemoryRepresentation_2ba28(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, top_address.base, MemoryRepresentation::UintPtr()));
        let allocate_builtin: V<CallTarget> = if !(*__Cr_optional_695cf::<
            MemoryAnalyzer,
            __optional_move_base_MemoryAnalyzer_0,
        >::__Cr_op_arrow_f3827(&raw mut (*this).analyzer_))
        .is_wasm
        {
            if type_ == allocation_type::kYoung {
                V::<CallTarget>::new_T::<Code>(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_BuiltinCode_Builtin_Isolate_ptr_eec45(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, builtin::AllocateInYoungGeneration, (*this).isolate_))
            } else {
                V::<CallTarget>::new_T::<Code>(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_BuiltinCode_Builtin_Isolate_ptr_eec45(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, builtin::AllocateInOldGeneration, (*this).isolate_))
            }
        } else {
            // This lowering is used by Wasm, where we compile isolate-independent
            // code. Builtin calls simply encode the target builtin ID, which will
            // be patched to the builtin's address later.
            if (*this).isolate_.is_null() {
                let builtin: Builtin = if type_ == allocation_type::kYoung {
                    builtin::WasmAllocateInYoungGeneration
                } else {
                    builtin::WasmAllocateInOldGeneration
                };
                V::<CallTarget>::new_T::<Smi>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_SmiConstant_Tagged_Smi_80596(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this))
                            .base_GraphVisitor_32bb
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        Smi::internal_FromEnum_T_92_7a213(builtin),
                    ),
                )
            } else if type_ == allocation_type::kYoung {
                V::<CallTarget>::new_T::<Code>(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_BuiltinCode_Builtin_Isolate_ptr_eec45(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, builtin::WasmAllocateInYoungGeneration, (*this).isolate_))
            } else {
                V::<CallTarget>::new_T::<Code>(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_BuiltinCode_Builtin_Isolate_ptr_eec45(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, builtin::WasmAllocateInOldGeneration, (*this).isolate_))
            }
        };
        let call_runtime = Assembler_GraphVisitor_83cf::NewBlock(Self::Asm::<Assembler_GraphVisitor_83cf>(this));
        let done = Assembler_GraphVisitor_83cf::NewBlock(Self::Asm::<Assembler_GraphVisitor_83cf>(this));
        let limit_address = Self::turboshaft_GetLimitAddress_AllocationType_66a1d(this, type_);
        // If the allocation size is not statically known or is known to be larger
        // than kMaxRegularHeapObjectSize, do not update {top(type)} in case of a
        // runtime call. This is needed because we cannot allocation-fold large and
        // normal-sized objects.
        let mut constant_size: usize = 0;
        if !(*AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::matcher(
            &raw const (*Self::Asm::<Assembler_GraphVisitor_83cf>(this))
                .base_GraphVisitor_32bb
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        ))
        .MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<WordWithBits<64>>(size),
            WordRepresentation::WordPtr(),
            &raw mut constant_size,
            std::ptr::null_mut::<isize>(),
        ) || constant_size > kMaxRegularHeapObjectSize as usize
        {
            let result = VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::NewLoopInvariantVariable(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base,
                RegisterRepresentation::Tagged().base,
            );
            if constant_size == 0 {
                // Check if we can do bump pointer allocation here.
                let top_value = V::<WordWithBits<64>>::new_OpIndex(
                    VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::GetVariable(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base,
                        Self::turboshaft_top_AllocationType_f7887(this, type_),
                    ),
                );
                VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::turboshaft_SetVariable_Variable_OpIndex_ce2af(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base, result, AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_BitcastWordPtrToHeapObject_V_Word64_19bff(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_0d6f1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(top_value), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_IntPtrConstant_isize_8b45f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, kHeapObjectTag as isize)))).base);
                let new_top = AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_0d6f1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(top_value), ConstOrV_Word64_usize::new_Word64(size));
                let limit = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_LoadOffHeap_OpIndex_MemoryRepresentation_2ba28(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, limit_address.base, MemoryRepresentation::UintPtr()));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_GotoIfNot_ConditionWithHint_Block_ptr_3e6ac(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_UintPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a5f4d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(new_top), ConstOrV_Word64_usize::new_Word64(limit)), branch_hint::kTrue), call_runtime);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_GotoIfNot_ConditionWithHint_Block_ptr_3e6ac(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_UintPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a5f4d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(size), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_IntPtrConstant_isize_8b45f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, kMaxRegularHeapObjectSize as isize))), branch_hint::kTrue), call_runtime);
                if FlagValues::verify_write_barriers.to_bool() {
                    Self::turboshaft_SetLastYoungAllocation_AllocationType_V_Word64_ad24e(this, type_, top_value);
                }
                VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::turboshaft_SetVariable_Variable_OpIndex_ce2af(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base,
                    Self::turboshaft_top_AllocationType_f7887(this, type_),
                    new_top.base,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_afd2b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, top_address.base, new_top.base, MemoryRepresentation::UintPtr(), 0);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_Goto_Block_ptr_ac442(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this))
                        .base_GraphVisitor_32bb
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    done,
                );
            }
            if constant_size != 0
                || Assembler_GraphVisitor_83cf::Bind(
                    Self::Asm::<Assembler_GraphVisitor_83cf>(this),
                    call_runtime,
                    SourceLocation::CurrentIfDebug(),
                )
            {
                VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::turboshaft_SetVariable_Variable_OpIndex_ce2af(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base, result, AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_302fb::<HeapObject>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, allocate_builtin, initializer_list::<OpIndex> { __begin_: &[size.base] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, Self::turboshaft_AllocateBuiltinDescriptor_b8722(this), OpEffects::new().CanAllocate()).base);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_Goto_Block_ptr_ac442(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this))
                        .base_GraphVisitor_32bb
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    done,
                );
            }
            Assembler_GraphVisitor_83cf::BindReachable(Self::Asm::<Assembler_GraphVisitor_83cf>(this), done);
            return V::<HeapObject>::new_OpIndex(VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::GetVariable(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base,
                result,
            ));
        }
        let mut c = MemoryAnalyzer::ReservedSize(
            __Cr_optional_695cf::<MemoryAnalyzer, __optional_move_base_MemoryAnalyzer_0>::__Cr_op_arrow_f3827(
                &raw mut (*this).analyzer_,
            ),
            Assembler_GraphVisitor_83cf::current_operation_origin(Self::Asm::<Assembler_GraphVisitor_83cf>(this)),
        );
        let reservation_size: V<WordWithBits<64>> = if c.__Cr_to_bool_const_b2e93() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_UintPtrConstant_usize_c1481(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this))
                    .base_GraphVisitor_32bb
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut c) as usize,
            )
        } else {
            size
        };
        // Check if we can do bump pointer allocation here.
        let reachable = AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_GotoIfNot_V_Word32_Block_ptr_BranchHint_9bffb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_UintPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a5f4d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(size), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_IntPtrConstant_isize_8b45f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, kMaxRegularHeapObjectSize as isize))), call_runtime, branch_hint::kTrue) != kGotoDestination;
        if reachable {
            let limit = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_LoadOffHeap_OpIndex_MemoryRepresentation_2ba28(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, limit_address.base, MemoryRepresentation::UintPtr()));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_a5be8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_UintPtrLessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a5f4d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_0d6f1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::GetVariable(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base, Self::turboshaft_top_AllocationType_f7887(this, type_))), ConstOrV_Word64_usize::new_Word64(reservation_size))), ConstOrV_Word64_usize::new_Word64(limit)), done, call_runtime, branch_hint::kTrue);
        }
        // Call the runtime if bump pointer area exhausted.
        if Assembler_GraphVisitor_83cf::Bind(
            Self::Asm::<Assembler_GraphVisitor_83cf>(this),
            call_runtime,
            SourceLocation::CurrentIfDebug(),
        ) {
            let allocated = AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_302fb::<HeapObject>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, allocate_builtin, initializer_list::<OpIndex> { __begin_: &[reservation_size.base] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, Self::turboshaft_AllocateBuiltinDescriptor_b8722(this), OpEffects::new().CanAllocate());
            VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::turboshaft_SetVariable_Variable_OpIndex_ce2af(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base, Self::turboshaft_top_AllocationType_f7887(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_WordPtrSub_ConstOrV_Word64_usize_ConstOrV_Word64_usize_33649(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_BitcastHeapObjectToWordPtr_V_HeapObject_c3f70(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, allocated)), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_IntPtrConstant_isize_8b45f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, kHeapObjectTag as isize))).base);
            AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_Goto_Block_ptr_ac442(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this))
                    .base_GraphVisitor_32bb
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                done,
            );
        }
        Assembler_GraphVisitor_83cf::BindReachable(Self::Asm::<Assembler_GraphVisitor_83cf>(this), done);
        // Compute the new top and write it back.
        let obj_addr =
            V::<WordWithBits<64>>::new_OpIndex(VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::GetVariable(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base,
                Self::turboshaft_top_AllocationType_f7887(this, type_),
            ));
        if FlagValues::verify_write_barriers.to_bool() {
            Self::turboshaft_SetLastYoungAllocation_AllocationType_V_Word64_ad24e(this, type_, obj_addr);
        }
        VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::turboshaft_SetVariable_Variable_OpIndex_ce2af(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base, Self::turboshaft_top_AllocationType_f7887(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_0d6f1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::GetVariable(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base, Self::turboshaft_top_AllocationType_f7887(this, type_))), ConstOrV_Word64_usize::new_Word64(size)).base);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_afd2b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, top_address.base, VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::GetVariable(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base, Self::turboshaft_top_AllocationType_f7887(this, type_)), MemoryRepresentation::UintPtr(), 0);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_BitcastWordPtrToHeapObject_V_Word64_19bff(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_0d6f1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(obj_addr), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_IntPtrConstant_isize_8b45f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, kHeapObjectTag as isize))))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoadExternalPointer_V_Word32_ExternalPointerTagRange_bd958(
        this: *mut Self,
        handle: V<WordWithBits<32>>,
        tag_range: TagRange,
    ) -> V<WordWithBits<64>> {
        // Decode loaded external pointer.
        let table_address: V<WordWithBits<64>> = if IsSharedExternalPointerType(tag_range) {
            let table_address_address = V::<WordWithBits<64>>::new_OpIndex(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_IsolateField_IsolateFieldId_35f62(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this))
                        .base_GraphVisitor_32bb
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    isolate_field_id::kSharedExternalPointerTable,
                ),
            );
            V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_LoadOffHeap_OpIndex_MemoryRepresentation_2ba28(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, table_address_address.base, MemoryRepresentation::UintPtr()))
        } else {
            V::<WordWithBits<64>>::new_OpIndex(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_IsolateField_IsolateFieldId_35f62(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this))
                        .base_GraphVisitor_32bb
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    isolate_field_id::kExternalPointerTable,
                ),
            )
        };
        let table = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_LoadOffHeap_OpIndex_i32_MemoryRepresentation_62e46(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, table_address.base, Internals::kExternalEntityTableBasePointerOffset, MemoryRepresentation::UintPtr()));
        let index = AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_Word32ShiftRightLogical_ConstOrV_Word32_u32_ConstOrV_Word32_u32_5378d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(handle), ConstOrV_Word32_u32::new(kExternalPointerIndexShift));
        let pointer = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_LoadOffHeap_OpIndex_OptionalOpIndex_i32_MemoryRepresentatio_5efbf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, table.base, OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_ChangeUint32ToUint64_ConstOrV_Word32_u32_a79a4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(index)).base), 0, MemoryRepresentation::Uint64()));
        // We don't expect to see empty fields here. If this is ever needed,
        // consider using an dedicated empty value entry for those tags instead
        // (i.e. an entry with the right tag and nullptr payload).
        let done = Assembler_GraphVisitor_83cf::NewBlock(Self::Asm::<Assembler_GraphVisitor_83cf>(this));
        if tag_range.Size() == 1 {
            // The common and simple case: we expect a specific tag.
            let mut tag_bits = AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_Word64BitwiseAnd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_42e39(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(pointer), ConstOrV_Word64_usize::new(kExternalPointerTagMask));
            tag_bits = AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_Word64ShiftRightLogical_ConstOrV_Word64_usize_ConstOrV_Word32_u32_81a1f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(tag_bits), ConstOrV_Word32_u32::new(kExternalPointerTagShift as u32));
            let tag = AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_80a27(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(tag_bits));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_GotoIf_V_Word32_Block_ptr_BranchHint_aae79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_638d2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(tag), ConstOrV_Word32_u32::new(tag_range.first as u32)), done, branch_hint::kTrue);
            // TODO(saelo): it would be nicer to abort here with
            // AbortReason::kExternalPointerTagMismatch. That might require adding a
            // builtin call here though, which is not currently available.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_Unreachable_17c7f(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this))
                    .base_GraphVisitor_32bb
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            );
        } else {
            // Not currently supported. Implement once needed.
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        Assembler_GraphVisitor_83cf::BindReachable(Self::Asm::<Assembler_GraphVisitor_83cf>(this), done);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_Word64BitwiseAnd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_42e39(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(pointer), ConstOrV_Word64_usize::new(kExternalPointerPayloadMask))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceMajorGCForCompilerTesting_9280b(this: *mut Self) -> V<None_> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_CallRuntime_MajorGCForCompilerTesting_V_Context_NoArguments_ref_4065_94c49(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_NoContextConstant_3b98b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base), &CallDescriptorBuilder_NoArguments { _empty: 0 });
        V::<None_>::Invalid()
    }

    #[inline]
    pub unsafe fn turboshaft_top_AllocationType_f7887(
        this: *mut Self,
        type_: AllocationType,
    ) -> SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>> {
        if !(*(&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0).offset(type_ as isize))
            .base
            .base
            .base
            .base
            .base
            .__Cr_has_value_const_bef97()
        {
            __Cr_optional_Variable_574c0::__Cr_emplace_T_467_7cb11(
                (&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0).offset(type_ as isize),
                &mut VariableReducer::<IfElseCascadeToSwitchReducer_84c6>::NewLoopInvariantVariable(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base,
                    RegisterRepresentation::WordPtr().base,
                ),
            );
        }
        *__Cr_optional_Variable_574c0::__Cr_value_f7c19(
            (&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0).offset(type_ as isize),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_AllocateBuiltinDescriptor_b8722(this: *mut Self) -> *const TSCallDescriptor {
        if (*this).allocate_builtin_descriptor_.is_null() {
            (*this).allocate_builtin_descriptor_ = CreateAllocateBuiltinDescriptor(
                Assembler_GraphVisitor_83cf::graph_zone(Self::Asm::<Assembler_GraphVisitor_83cf>(this)),
                (*this).isolate_,
            );
        }
        (*this).allocate_builtin_descriptor_
    }

    #[inline]
    pub unsafe fn turboshaft_AllocateWasmSharedBuiltinDescriptor_bf38c(this: *mut Self) -> *const TSCallDescriptor {
        if (*this).allocate_wasm_shared_builtin_descriptor_.is_null() {
            (*this).allocate_wasm_shared_builtin_descriptor_ = CreateAllocateWasmSharedBuiltinDescriptor(
                Assembler_GraphVisitor_83cf::graph_zone(Self::Asm::<Assembler_GraphVisitor_83cf>(this)),
                (*this).isolate_,
            );
        }
        (*this).allocate_wasm_shared_builtin_descriptor_
    }

    #[inline]
    pub unsafe fn turboshaft_SetLastYoungAllocation_AllocationType_V_Word64_ad24e(
        this: *mut Self,
        type_: AllocationType,
        obj: V<WordWithBits<64>>,
    ) {
        let last_value: V<WordWithBits<64>> = if type_ == allocation_type::kYoung {
            obj
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_IntPtrConstant_isize_8b45f(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this))
                    .base_GraphVisitor_32bb
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                0,
            )
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_afd2b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_IsolateField_IsolateFieldId_35f62(&raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base, isolate_field_id::kLastYoungAllocation), last_value.base, MemoryRepresentation::UintPtr(), 0);
    }

    #[inline]
    pub unsafe fn turboshaft_GetLimitAddress_AllocationType_66a1d(
        this: *mut Self,
        type_: AllocationType,
    ) -> V<WordWithBits<64>> {
        V::<WordWithBits<64>>::new_OpIndex(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_048c>>::turboshaft_IsolateField_IsolateFieldId_35f62(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_83cf>(this))
                    .base_GraphVisitor_32bb
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                if type_ == allocation_type::kYoung {
                    isolate_field_id::kNewAllocationInfoLimit
                } else {
                    isolate_field_id::kOldAllocationInfoLimit
                },
            ),
        )
    }
}

impl<Next: Copy> MemoryOptimizationReducer<Next> {
    #[inline]
    pub unsafe fn Asm<T: Copy>(this: *mut Self) -> *mut T { (this as *mut u8).sub(32) as *mut T }
}
