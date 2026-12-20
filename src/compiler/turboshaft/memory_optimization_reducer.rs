// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/memory-optimization-reducer.cc, src/compiler/turboshaft/memory-optimization-reducer.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{
    Internals, IsSharedExternalPointerType, kExternalPointerIndexShift, kExternalPointerPayloadMask,
    kExternalPointerTagMask, kExternalPointerTagShift, kHeapObjectTag,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_usize;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::base::container_utils::any_of_Vector_const_OpIndex_Lambda;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::SmallVector_Block_ptr_4;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::interface_descriptors::{
    AllocateDescriptor, StaticCallInterfaceDescriptor_AllocateDescriptor, WasmAllocateSharedDescriptor,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, allocation_type, branch_hint, kMaxRegularHeapObjectSize, stub_call_mode,
};
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_25c3, AssemblerOpInterface_2bb6, AssemblerOpInterface_bed2, Assembler_GraphVisitor_0103,
    Assembler_GraphVisitor_1865, Assembler_GraphVisitor_83cf, ConditionWithHint, EmitProjectionReducer_6ec6,
    kGotoDestination,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer_809d;
use crate::src::compiler::turboshaft::call_descriptors_util::CallDescriptorBuilder_NoArguments;
use crate::src::compiler::turboshaft::copying_phase::{GraphVisitor_32bb, GraphVisitor_6ac1, GraphVisitor_98b2};
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OperationIterator_const_Operation_const_Graph};
use crate::src::compiler::turboshaft::index::{
    BlockIndex, ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, OptionalOpIndex, V_Any, V_AnyOrNone, V_CallTarget,
    V_HeapObject, V_None_, V_Object, V_Word32, V_Word64,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer_4d0e;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer_3d27;
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, ConstantOp, DecideObjectIsSmi, OpEffects, Operation, OperationT_PhiOp, ShouldSkipOperation, StoreOp,
    SuccessorBlocks, TSCallDescriptor, TaggedBitcastOp, WordBinopOp, constant_op_kind, is_smi_decision, op_shl_OpIndex,
    word_binop_op_kind,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, WordRepresentation, op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::{
    FixedBlockSidetable_optional_BlockState, FixedSidetable_optional_BlockState_BlockIndex,
};
use crate::src::compiler::turboshaft::snapshot_table::Variable;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_4ac9, UniformReducerAdapter_da37, UniformReducerAdapter_e4c7,
};
use crate::src::compiler::turboshaft::utils::{
    ShouldSkipOptimizationStep, turboshaft_any_of_Kind_Kind_bdbcf,
    turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_91814,
};
use crate::src::compiler::turboshaft::variable_reducer::{VariableReducer_506b, VariableReducer_5b8f, VariableReducer_60fb};
use crate::src::compiler::write_barrier_kind::{
    WriteBarrierKind, kAssertNoWriteBarrier, kFullWriteBarrier, kNoWriteBarrier, kPointerWriteBarrier,
    kSkippedWriteBarrier,
};
use crate::src::copies::base::flags::{Flags_Property_u8, base_Flags_Flag_u32_e813d};
use crate::src::copies::base::iterator::iterator_range_b68d;
use crate::src::copies::include::v8_internal::ExternalPointerTagRange;
use crate::src::copies::lib::__optional::comparison::op_ne_u32_u32_0;
use crate::src::copies::lib::__optional::optional::{
    __Cr___optional_storage_base_BlockState_3a359, __Cr_optional_BlockState_613f7, __Cr_optional_Variable_574c0,
    optional_MemoryAnalyzer, optional_u32,
};
use crate::src::copies::lib::initializer_list::initializer_list_OpIndex;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    raw_hash_map_423c, raw_hash_map_a461,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_iterator_ref_iterator_ref_7c0c3, container_internal_op_ne_iterator_ref_iterator_ref_2dc9b,
    raw_hash_set_3a4d, raw_hash_set_49ce, raw_hash_set_49ce_iterator, raw_hash_set_9335, raw_hash_set_9335_iterator,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::flags::flags::FlagValues;
use crate::src::objects::smi::Smi;
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMap_3b1c, ZoneAbslFlatHashMap_const_AllocateOp_ptr_u32_Hash_Eq, ZoneAbslFlatHashSet_V_None__c8df,
};

pub unsafe fn CreateAllocateBuiltinDescriptor(zone: *mut Zone, isolate: *mut Isolate) -> *const TSCallDescriptor {
    TSCallDescriptor::Create(
        Linkage::GetStubCallDescriptor(
            zone,
            &AllocateDescriptor::new().base.base,
            {
                AllocateDescriptor::new();
                StaticCallInterfaceDescriptor_AllocateDescriptor::GetStackParameterCount()
            },
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            Flags_Property_u8::new_Property(Operator::kNoThrow),
            if !isolate.is_null() { stub_call_mode::kCallCodeObject } else { stub_call_mode::kCallBuiltinPointer },
        ),
        CanThrow::new(false),
        LazyDeoptOnThrow::new(false),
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
            {
                AllocateDescriptor::new();
                StaticCallInterfaceDescriptor_AllocateDescriptor::GetStackParameterCount()
            },
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            Flags_Property_u8::new_Property(Operator::kNoThrow),
            stub_call_mode::kCallBuiltinPointer,
        ),
        CanThrow::new(false),
        LazyDeoptOnThrow::new(false),
        zone,
        std::ptr::null::<JSWasmCallParameters>(),
    )
}

impl MemoryAnalyzer {
    pub unsafe fn Run(this: *mut Self) {
        __Cr_optional_BlockState_613f7::op_assign_BlockState_0(
            FixedSidetable_optional_BlockState_BlockIndex::op_index(
                &raw mut (*this).block_states.base,
                (*this).current_block,
            ),
            MemoryAnalyzer_BlockState {
                last_allocation: std::ptr::null::<AllocateOp>(),
                reserved_size: optional_u32::new_nullopt_t(nullopt),
            },
        );
        let end = BlockIndex::new_u32(Graph::block_count((*this).input_graph));
        while (*this).current_block.op_lt(end) {
            (*this).state =
                *__Cr_optional_BlockState_613f7::op_deref(FixedSidetable_optional_BlockState_BlockIndex::op_index(
                    &raw mut (*this).block_states.base,
                    (*this).current_block,
                ));
            let operations_range = Graph::operations_const(
                (*this).input_graph,
                Graph::Get_BlockIndex_const((*this).input_graph, (*this).current_block),
            );
            // Set the next block index here already, to allow it to be changed if
            // needed.
            (*this).current_block = BlockIndex::new_u32((*this).current_block.id().wrapping_add(1));
            let mut begin_1 = iterator_range_b68d::begin(&raw const operations_range);
            let end_1 = iterator_range_b68d::end(&raw const operations_range);
            while begin_1.op_ne(end_1) {
                let op: *const Operation =
                    Graph_OperationIterator_const_Operation_const_Graph::op_deref(&raw mut begin_1);
                Self::Process(this, op);
                Graph_OperationIterator_const_Operation_const_Graph::op_inc(&raw mut begin_1);
            }
        }
    }

    pub unsafe fn Process(this: *mut Self, op: *const Operation) {
        if ShouldSkipOperation(op) {
            return;
        }
        let alloc_ = Operation::TryCast_AllocateOp(op);
        if !alloc_.is_null() {
            Self::ProcessAllocation(this, alloc_);
            return;
        }
        let store = Operation::TryCast_StoreOp_const(op);
        if !store.is_null() {
            Self::ProcessStore(this, store);
            return;
        }
        let t_2: OpEffects = Operation::Effects(op);
        if t_2.can_allocate() {
            (*this).state = MemoryAnalyzer_BlockState::new();
        }
        if Operation::IsBlockTerminator(op) {
            Self::ProcessBlockTerminator(this, op);
        }
    }

    // Update the successor block states based on the state of the current block.
    // For loop backedges, we need to re-start the analysis from the loop header
    // unless the backedge state is unchanged.
    pub unsafe fn ProcessBlockTerminator(this: *mut Self, terminator: *const Operation) {
        let goto_op = Operation::TryCast_GotoOp_const(terminator);
        if !goto_op.is_null() {
            if Graph::IsLoopBackedge((*this).input_graph, goto_op) {
                let target_state: *mut __Cr_optional_BlockState_613f7 =
                    FixedSidetable_optional_BlockState_BlockIndex::op_index(
                        &raw mut (*this).block_states.base,
                        Block::index((*goto_op).destination),
                    );
                let mut old_state = *__Cr_optional_BlockState_613f7::op_deref(target_state);
                Self::MergeCurrentStateIntoSuccessor(this, (*goto_op).destination);
                if MemoryAnalyzer_BlockState::op_ne(
                    &raw mut old_state,
                    __Cr_optional_BlockState_613f7::op_deref(target_state),
                ) {
                    // We can never fold allocations inside of the loop into an
                    // allocation before the loop, since this leads to unbounded
                    // allocation size. An unknown `reserved_size` will prevent adding
                    // allocations inside of the loop.
                    optional_u32::op_assign(
                        &raw mut (*__Cr_optional_BlockState_613f7::op_arrow(target_state)).reserved_size,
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
                let mut begin_1 = iterator_range_b68d::begin(&raw const range_1);
                let end_1 = iterator_range_b68d::end(&raw const range_1);
                while begin_1.op_ne(end_1) {
                    let op: *const Operation =
                        Graph_OperationIterator_const_Operation_const_Graph::op_deref(&raw mut begin_1);
                    let t_2: OpEffects = Operation::Effects(op);
                    if t_2.can_allocate() && !ShouldSkipOperation(op) {
                        (*this).state = MemoryAnalyzer_BlockState::new();
                        break;
                    }
                    Graph_OperationIterator_const_Operation_const_Graph::op_inc(&raw mut begin_1);
                }
            }
        }
        {
            rt::large!(range_2, SmallVector_Block_ptr_4);
            SuccessorBlocks(range_2, terminator);
            let ___range3 = rt::guard(range_2);
            for successor in rt::values(SmallVector_Block_ptr_4::begin(range_2), SmallVector_Block_ptr_4::end(range_2))
            {
                Self::MergeCurrentStateIntoSuccessor(this, successor);
            }
        }
    }

    // We try to merge the new allocation into a previous dominating allocation.
    // We also allow folding allocations across blocks, as long as there is a
    // dominating relationship.
    pub unsafe fn ProcessAllocation(this: *mut Self, alloc_: *const AllocateOp) {
        if ShouldSkipOptimizationStep() {
            return;
        }
        let mut new_size = optional_usize::new();
        let size =
            Operation::TryCast_ConstantOp_const(Graph::Get_const((*this).input_graph, AllocateOp::size(alloc_).base));
        if !size.is_null() {
            new_size = optional_usize::__Cr_new_usize_0_usize_ref_389_5c79b(ConstantOp::integral(size));
        }
        // If the new allocation has a static size and is of the same type, then we
        // can fold it into the previous allocation unless the folded allocation would
        // exceed `kMaxRegularHeapObjectSize`.
        if (*this).allocation_folding == memory_analyzer_allocation_folding::kDoAllocationFolding
            && !(*this).state.last_allocation.is_null()
            && new_size.base.base.base.base.base.__Cr_has_value_const_914d6()
            && (*this).state.reserved_size.base.base.base.base.base.has_value()
            && (*alloc_).type_ == (*(*this).state.last_allocation).type_
            && (*alloc_).type_ != allocation_type::kSharedOld
            && *optional_usize::__Cr_op_deref_ab5e7(&raw mut new_size)
                <= (kMaxRegularHeapObjectSize as u32)
                    .wrapping_sub(*optional_u32::__Cr_op_deref_7b1ba(&raw mut (*this).state.reserved_size))
                    as usize
        {
            (*this).state.reserved_size = optional_u32::new_u32_0(
                (*optional_u32::__Cr_op_deref_7b1ba(&raw mut (*this).state.reserved_size))
                    .wrapping_add(*optional_usize::__Cr_op_deref_ab5e7(&raw mut new_size) as u32),
            );
            *raw_hash_map_423c::op_index_1108(&raw mut (*this).folded_into.base.base, &mut { alloc_ }) =
                (*this).state.last_allocation;
            let max_reserved_size: *mut u32 = raw_hash_map_a461::op_index_5072(
                &raw mut (*this).reserved_size.base.base,
                &raw mut (*this).state.last_allocation,
            );
            *max_reserved_size =
                (*max_reserved_size).max(*optional_u32::__Cr_op_deref_7b1ba(&raw mut (*this).state.reserved_size));
            return;
        }
        (*this).state.last_allocation = alloc_;
        optional_u32::op_assign(&raw mut (*this).state.reserved_size, nullopt);
        if new_size.base.base.base.base.base.__Cr_has_value_const_914d6()
            && *optional_usize::__Cr_op_deref_ab5e7(&raw mut new_size) <= kMaxRegularHeapObjectSize as usize
        {
            (*this).state.reserved_size =
                optional_u32::new_u32_0(*optional_usize::__Cr_op_deref_ab5e7(&raw mut new_size) as u32);
        }
        // We might be re-visiting the current block. In this case, we need to remove
        // an allocation that can no longer be folded.
        raw_hash_set_9335::erase_const_AllocateOp_ptr(&raw mut (*this).reserved_size.base.base.base, &{ alloc_ });
        raw_hash_set_49ce::erase_const_AllocateOp_ptr(&raw mut (*this).folded_into.base.base.base, &{ alloc_ });
    }

    pub unsafe fn ProcessStore(this: *mut Self, store: *const StoreOp) {
        let store_op_index = V_None_::new_OpIndex(Graph::Index((*this).input_graph, &raw const (*store).base.base));
        if Self::SkipWriteBarrier(this, store) {
            raw_hash_set_3a4d::insert_V_None__0(
                &raw mut (*this).skipped_write_barriers.base.base,
                &raw const store_op_index,
            );
        } else {
            raw_hash_set_3a4d::erase_V_None_(
                &raw mut (*this).skipped_write_barriers.base.base,
                &raw const store_op_index,
            );
        }
    }

    pub unsafe fn MergeCurrentStateIntoSuccessor(this: *mut Self, successor: *const Block) {
        let target_state: *mut __Cr_optional_BlockState_613f7 = FixedSidetable_optional_BlockState_BlockIndex::op_index(
            &raw mut (*this).block_states.base,
            Block::index(successor),
        );
        if !__Cr___optional_storage_base_BlockState_3a359::has_value(
            &raw const (*target_state).base.base.base.base.base,
        ) {
            __Cr_optional_BlockState_613f7::op_assign_BlockState_ref_0(target_state, (*this).state);
            return;
        }
        // All predecessors need to have the same last allocation for us to continue
        // folding into it.
        if (*__Cr_optional_BlockState_613f7::op_arrow(target_state)).last_allocation != (*this).state.last_allocation {
            __Cr_optional_BlockState_613f7::op_assign_BlockState_0(target_state, MemoryAnalyzer_BlockState::new());
            return;
        }
        // We take the maximum allocation size of all predecessors. If the size is
        // unknown because it is dynamic, we remember the allocation to eliminate
        // write barriers.
        if (*__Cr_optional_BlockState_613f7::op_arrow(target_state)).reserved_size.base.base.base.base.base.has_value()
            && (*this).state.reserved_size.base.base.base.base.base.has_value()
        {
            (*__Cr_optional_BlockState_613f7::op_arrow(target_state)).reserved_size =
                optional_u32::__Cr_new_u32_ref_0_u32_ref_389_e936f(
                    (*optional_u32::__Cr_op_deref_7b1ba(
                        &raw mut (*__Cr_optional_BlockState_613f7::op_arrow(target_state)).reserved_size,
                    ))
                    .max(*optional_u32::__Cr_op_deref_7b1ba(&raw mut (*this).state.reserved_size)),
                );
        } else {
            optional_u32::op_assign(
                &raw mut (*__Cr_optional_BlockState_613f7::op_arrow(target_state)).reserved_size,
                nullopt,
            );
        }
    }
}

#[inline]
pub unsafe fn ValueNeedsWriteBarrier(graph: *const Graph, value: *const Operation, isolate: *mut Isolate) -> bool {
    if Operation::Is_cdc9(value) {
        return false;
    } else {
        let constant = Operation::TryCast_ConstantOp_const(value);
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
            let phi = Operation::TryCast_PhiOp(value);
            if !phi.is_null() {
                if op_eq_MaybeRegisterRepresentation((*phi).rep.base, RegisterRepresentation::Tagged().base) {
                    return any_of_Vector_const_OpIndex_Lambda(
                        OperationT_PhiOp::inputs_const(phi as *const OperationT_PhiOp),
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
        let input_op: *const Operation = Graph::Get_const((*this).graph, input);
        // If we have a Phi as the Phi's input, we give up to avoid infinite
        // recursion.
        if Operation::Is_PhiOp(input_op) {
            return true;
        }
        ValueNeedsWriteBarrier((*this).graph, input_op, (*this).isolate)
    }
}

#[inline]
pub unsafe fn UnwrapAllocate(graph: *const Graph, mut op: *const Operation) -> *const AllocateOp {
    loop {
        let allocate = Operation::TryCast_AllocateOp(op);
        if !allocate.is_null() {
            return allocate;
        } else {
            let bitcast = Operation::TryCast_TaggedBitcastOp(op);
            if !bitcast.is_null() {
                op = Graph::Get_const(graph, TaggedBitcastOp::input(bitcast));
            } else {
                let binop = Operation::TryCast_WordBinopOp_const(op);
                if !binop.is_null()
                    && turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_91814(
                        (*binop).kind,
                        turboshaft_any_of_Kind_Kind_bdbcf::new(&word_binop_op_kind::kAdd, &word_binop_op_kind::kSub),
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

// The main purpose of memory optimization is folding multiple allocations
// into one. For this, the first allocation reserves additional space, that is
// consumed by subsequent allocations, which only move the allocation top
// pointer and are therefore guaranteed to succeed. Another nice side-effect
// of allocation folding is that more stores are performed on the most recent
// allocation, which allows us to eliminate the write barrier for the store.
//
// This analysis works by keeping track of the most recent non-folded
// allocation, as well as the number of bytes this allocation needs to reserve
// to satisfy all subsequent allocations.
// We can do write barrier elimination across loops if the loop does not
// contain any potentially allocating operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryAnalyzer {
    pub data: *mut PipelineData,
    pub phase_zone: *mut Zone,
    pub input_graph: *const Graph,
    pub isolate_: *mut Isolate,
    pub allocation_folding: MemoryAnalyzer_AllocationFolding,
    pub is_wasm: bool,
    pub block_states: FixedBlockSidetable_optional_BlockState,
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
        ZoneAbslFlatHashMap_const_AllocateOp_ptr_u32_Hash_Eq::dtor(&raw mut (*this).reserved_size);
        ZoneAbslFlatHashSet_V_None__c8df::dtor(&raw mut (*this).skipped_write_barriers);
        ZoneAbslFlatHashMap_3b1c::dtor(&raw mut (*this).folded_into);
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
        (*this).block_states = FixedBlockSidetable_optional_BlockState::new(
            Graph::block_count((*this).input_graph) as usize,
            (*this).phase_zone,
        );
        ZoneAbslFlatHashMap_3b1c::ctor(&raw mut (*this).folded_into, (*this).phase_zone, 0);
        ZoneAbslFlatHashSet_V_None__c8df::ctor(&raw mut (*this).skipped_write_barriers, (*this).phase_zone, 0);
        ZoneAbslFlatHashMap_const_AllocateOp_ptr_u32_Hash_Eq::ctor(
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
    pub reserved_size: optional_u32,
}

impl MemoryAnalyzer_BlockState {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { last_allocation: std::ptr::null::<AllocateOp>(), reserved_size: optional_u32::new_nullopt_t(nullopt) }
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
        let it = raw_hash_set_49ce::find_const_AllocateOp_ptr(
            &raw mut (*this).folded_into.base.base.base,
            &raw const allocation,
        );
        if container_internal_op_eq_iterator_ref_iterator_ref_7c0c3(
            &raw const it,
            &raw_hash_set_49ce::end(&raw mut (*this).folded_into.base.base.base),
        ) {
            return false;
        }
        (*raw_hash_set_49ce_iterator::op_arrow(&raw const it)).second == (*this).state.last_allocation
    }

    #[inline]
    pub unsafe fn SkipWriteBarrier(this: *mut Self, store: *const StoreOp) -> bool {
        let object: *const Operation = Graph::Get_const((*this).input_graph, StoreOp::base(store));
        let value: *const Operation = Graph::Get_const((*this).input_graph, StoreOp::value(store));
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
            rt::large!(str_, stringstream);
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
                )
            };
            {
                rt::temp!(t_2, string);
                V8_Fatal(
                    c"%s".as_ptr(),
                    rt::va!(string::c_str({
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
            &Operation::TryCast_AllocateOp(Graph::Get_const((*this).input_graph, op.base)),
        ) != 0
    }

    #[inline]
    pub unsafe fn ReservedSize(this: *mut Self, alloc_: V_AnyOrNone) -> optional_u32 {
        let it = raw_hash_set_9335::find_const_AllocateOp_ptr(
            &raw mut (*this).reserved_size.base.base.base,
            &Operation::TryCast_AllocateOp(Graph::Get_const((*this).input_graph, alloc_.base)),
        );
        if container_internal_op_ne_iterator_ref_iterator_ref_2dc9b(
            &raw const it,
            &raw_hash_set_9335::end(&raw mut (*this).reserved_size.base.base.base),
        ) {
            return optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(
                (*raw_hash_set_9335_iterator::op_arrow(&raw const it)).second,
            );
        }
        optional_u32::new_nullopt_t(nullopt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryOptimizationReducer_9a00 {
    pub base: BranchEliminationReducer_809d,
    pub analyzer_: optional_MemoryAnalyzer,
    pub isolate_: *mut Isolate,
    pub allocate_builtin_descriptor_: *const TSCallDescriptor,
    pub allocate_wasm_shared_builtin_descriptor_: *const TSCallDescriptor,
    pub top_: [__Cr_optional_Variable_574c0; 2],
    pub skipped_write_barrier_kind_: WriteBarrierKind,
}

impl MemoryOptimizationReducer_9a00 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BranchEliminationReducer_809d::ctor(this as *mut BranchEliminationReducer_809d);
        optional_MemoryAnalyzer::ctor(&raw mut (*this).analyzer_);
        (*this).isolate_ = PipelineData::isolate(Assembler_GraphVisitor_0103::data(Self::Asm(this)));
        (*this).allocate_builtin_descriptor_ = std::ptr::null::<TSCallDescriptor>();
        (*this).allocate_wasm_shared_builtin_descriptor_ = std::ptr::null::<TSCallDescriptor>();
        rt::construct_array(&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0, 2usize, |e_1| {
            *e_1 = __Cr_optional_Variable_574c0::new()
        });
        (*this).skipped_write_barrier_kind_ =
            if FlagValues::verify_write_barriers.to_bool() { kSkippedWriteBarrier } else { kNoWriteBarrier };
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_MemoryAnalyzer::dtor(&raw mut (*this).analyzer_);
        BranchEliminationReducer_809d::dtor(this as *mut BranchEliminationReducer_809d);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryOptimizationReducer_4f0d {
    pub base: EmitProjectionReducer_6ec6,
    pub analyzer_: optional_MemoryAnalyzer,
    pub isolate_: *mut Isolate,
    pub allocate_builtin_descriptor_: *const TSCallDescriptor,
    pub allocate_wasm_shared_builtin_descriptor_: *const TSCallDescriptor,
    pub top_: [__Cr_optional_Variable_574c0; 2],
    pub skipped_write_barrier_kind_: WriteBarrierKind,
}

impl MemoryOptimizationReducer_4f0d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EmitProjectionReducer_6ec6::ctor(this as *mut EmitProjectionReducer_6ec6);
        optional_MemoryAnalyzer::ctor(&raw mut (*this).analyzer_);
        (*this).isolate_ = PipelineData::isolate(Assembler_GraphVisitor_1865::data(Self::Asm(this)));
        (*this).allocate_builtin_descriptor_ = std::ptr::null::<TSCallDescriptor>();
        (*this).allocate_wasm_shared_builtin_descriptor_ = std::ptr::null::<TSCallDescriptor>();
        rt::construct_array(&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0, 2usize, |e_1| {
            *e_1 = __Cr_optional_Variable_574c0::new()
        });
        (*this).skipped_write_barrier_kind_ =
            if FlagValues::verify_write_barriers.to_bool() { kSkippedWriteBarrier } else { kNoWriteBarrier };
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_MemoryAnalyzer::dtor(&raw mut (*this).analyzer_);
        EmitProjectionReducer_6ec6::dtor(this as *mut EmitProjectionReducer_6ec6);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryOptimizationReducer_7f5c {
    pub base: MachineOptimizationReducer_3d27,
    pub analyzer_: optional_MemoryAnalyzer,
    pub isolate_: *mut Isolate,
    pub allocate_builtin_descriptor_: *const TSCallDescriptor,
    pub allocate_wasm_shared_builtin_descriptor_: *const TSCallDescriptor,
    pub top_: [__Cr_optional_Variable_574c0; 2],
    pub skipped_write_barrier_kind_: WriteBarrierKind,
}

impl MemoryOptimizationReducer_7f5c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineOptimizationReducer_3d27::ctor(this as *mut MachineOptimizationReducer_3d27);
        optional_MemoryAnalyzer::ctor(&raw mut (*this).analyzer_);
        (*this).isolate_ = PipelineData::isolate(Assembler_GraphVisitor_83cf::data(Self::Asm(this)));
        (*this).allocate_builtin_descriptor_ = std::ptr::null::<TSCallDescriptor>();
        (*this).allocate_wasm_shared_builtin_descriptor_ = std::ptr::null::<TSCallDescriptor>();
        rt::construct_array(&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0, 2usize, |e_1| {
            *e_1 = __Cr_optional_Variable_574c0::new()
        });
        (*this).skipped_write_barrier_kind_ =
            if FlagValues::verify_write_barriers.to_bool() { kSkippedWriteBarrier } else { kNoWriteBarrier };
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_MemoryAnalyzer::dtor(&raw mut (*this).analyzer_);
        MachineOptimizationReducer_3d27::dtor(this as *mut MachineOptimizationReducer_3d27);
    }
}

impl MemoryOptimizationReducer_9a00 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_0103 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_0103
    }
}

impl MemoryOptimizationReducer_4f0d {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_1865 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_1865
    }
}

impl MemoryOptimizationReducer_7f5c {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_83cf {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_83cf
    }
}

impl MemoryOptimizationReducer_9a00 {
    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        let info = PipelineData::info(Assembler_GraphVisitor_0103::data(Self::Asm(this)));
        let mut is_wasm: bool = OptimizedCompilationInfo::IsWasm(info) || OptimizedCompilationInfo::IsWasmBuiltin(info);
        optional_MemoryAnalyzer::emplace_PipelineData_ptr_9452(
            &raw mut (*this).analyzer_,
            &mut Assembler_GraphVisitor_0103::data(Self::Asm(this)),
            &mut Assembler_GraphVisitor_0103::phase_zone(Self::Asm(this)),
            Assembler_GraphVisitor_0103::input_graph(Self::Asm(this)),
            &mut if OptimizedCompilationInfo::allocation_folding(info) {
                memory_analyzer_allocation_folding::kDoAllocationFolding
            } else {
                memory_analyzer_allocation_folding::kDontAllocationFolding
            },
            &raw mut is_wasm,
        );
        MemoryAnalyzer::Run(optional_MemoryAnalyzer::op_arrow(&raw mut (*this).analyzer_));
        LateLoadEliminationReducer_4d0e::Analyze(this as *mut LateLoadEliminationReducer_4d0e);
    }
}

impl MemoryOptimizationReducer_4f0d {
    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        let info = PipelineData::info(Assembler_GraphVisitor_1865::data(Self::Asm(this)));
        let mut is_wasm: bool = OptimizedCompilationInfo::IsWasm(info) || OptimizedCompilationInfo::IsWasmBuiltin(info);
        optional_MemoryAnalyzer::emplace_PipelineData_ptr_9452(
            &raw mut (*this).analyzer_,
            &mut Assembler_GraphVisitor_1865::data(Self::Asm(this)),
            &mut Assembler_GraphVisitor_1865::phase_zone(Self::Asm(this)),
            Assembler_GraphVisitor_1865::input_graph(Self::Asm(this)),
            &mut if OptimizedCompilationInfo::allocation_folding(info) {
                memory_analyzer_allocation_folding::kDoAllocationFolding
            } else {
                memory_analyzer_allocation_folding::kDontAllocationFolding
            },
            &raw mut is_wasm,
        );
        MemoryAnalyzer::Run(optional_MemoryAnalyzer::op_arrow(&raw mut (*this).analyzer_));
    }
}

impl MemoryOptimizationReducer_7f5c {
    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        let info = PipelineData::info(Assembler_GraphVisitor_83cf::data(Self::Asm(this)));
        let mut is_wasm: bool = OptimizedCompilationInfo::IsWasm(info) || OptimizedCompilationInfo::IsWasmBuiltin(info);
        optional_MemoryAnalyzer::emplace_PipelineData_ptr_9452(
            &raw mut (*this).analyzer_,
            &mut Assembler_GraphVisitor_83cf::data(Self::Asm(this)),
            &mut Assembler_GraphVisitor_83cf::phase_zone(Self::Asm(this)),
            Assembler_GraphVisitor_83cf::input_graph(Self::Asm(this)),
            &mut if OptimizedCompilationInfo::allocation_folding(info) {
                memory_analyzer_allocation_folding::kDoAllocationFolding
            } else {
                memory_analyzer_allocation_folding::kDontAllocationFolding
            },
            &raw mut is_wasm,
        );
        MemoryAnalyzer::Run(optional_MemoryAnalyzer::op_arrow(&raw mut (*this).analyzer_));
    }
}

impl MemoryOptimizationReducer_9a00 {
    #[inline]
    pub unsafe fn ReduceInputGraphStore(this: *mut Self, ig_index: V_None_, store: *const StoreOp) -> V_None_ {
        if (*store).write_barrier != kAssertNoWriteBarrier {
            // We cannot skip this optimization if we have to eliminate a
            // {kAssertNoWriteBarrier}.
            if ShouldSkipOptimizationStep() {
                return V_None_::new_OpIndex(UniformReducerAdapter_e4c7::ReduceInputGraphStore(
                    this as *mut UniformReducerAdapter_e4c7,
                    ig_index.base,
                    store,
                ));
            }
        }
        if raw_hash_set_3a4d::count_V_None_(
            &raw const (*optional_MemoryAnalyzer::op_arrow(&raw mut (*this).analyzer_))
                .skipped_write_barriers
                .base
                .base,
            &raw const ig_index,
        ) != 0
        {
            AssemblerOpInterface_2bb6::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_6a8da(
                &raw mut (*Self::Asm(this))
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
                GraphVisitor_98b2::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2,
                    StoreOp::base(store),
                    -1,
                ),
                GraphVisitor_98b2::MapToNewGraph_0_OptionalOpIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2,
                    StoreOp::index(store),
                    -1,
                ),
                GraphVisitor_98b2::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2,
                    StoreOp::value(store),
                    -1,
                ),
                (*store).kind,
                (*store).stored_rep,
                (*this).skipped_write_barrier_kind_,
                StoreOp::memory_order(store),
                (*store).offset,
                (*store).element_size_log2,
                (*store).maybe_initializing_or_transitioning,
                StoreOp::trusted_pointer_tag(store),
            );
            return V_None_::Invalid();
        }
        // Checking if we can realx a FullWriteBarrier into a PointerWriteBarrier.
        // Note that it's important to do this here in REDUCE_INPUT_GRAPH rather
        // than in a REDUCE method, since this allows DecideObjectIsSmi to see
        // Allocates from the input_graph (which don't exist in the output graph
        // since the current reducer lowers them).
        if (*store).write_barrier == kFullWriteBarrier
            && DecideObjectIsSmi(
                Assembler_GraphVisitor_0103::input_graph(Self::Asm(this)),
                V_Object::new_OpIndex(StoreOp::value(store)),
                0,
            ) == is_smi_decision::kFalse
        {
            AssemblerOpInterface_2bb6::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_6a8da(
                &raw mut (*Self::Asm(this))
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
                GraphVisitor_98b2::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2,
                    StoreOp::base(store),
                    -1,
                ),
                GraphVisitor_98b2::MapToNewGraph_0_OptionalOpIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2,
                    StoreOp::index(store),
                    -1,
                ),
                GraphVisitor_98b2::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2,
                    StoreOp::value(store),
                    -1,
                ),
                (*store).kind,
                (*store).stored_rep,
                kPointerWriteBarrier,
                StoreOp::memory_order(store),
                (*store).offset,
                (*store).element_size_log2,
                (*store).maybe_initializing_or_transitioning,
                StoreOp::trusted_pointer_tag(store),
            );
            return V_None_::Invalid();
        }
        V_None_::new_OpIndex(UniformReducerAdapter_e4c7::ReduceInputGraphStore(
            this as *mut UniformReducerAdapter_e4c7,
            ig_index.base,
            store,
        ))
    }
}

impl MemoryOptimizationReducer_4f0d {
    #[inline]
    pub unsafe fn ReduceInputGraphStore(this: *mut Self, ig_index: V_None_, store: *const StoreOp) -> V_None_ {
        if (*store).write_barrier != kAssertNoWriteBarrier {
            // We cannot skip this optimization if we have to eliminate a
            // {kAssertNoWriteBarrier}.
            if ShouldSkipOptimizationStep() {
                return V_None_::new_OpIndex(UniformReducerAdapter_4ac9::ReduceInputGraphStore(
                    this as *mut UniformReducerAdapter_4ac9,
                    ig_index.base,
                    store,
                ));
            }
        }
        if raw_hash_set_3a4d::count_V_None_(
            &raw const (*optional_MemoryAnalyzer::op_arrow(&raw mut (*this).analyzer_))
                .skipped_write_barriers
                .base
                .base,
            &raw const ig_index,
        ) != 0
        {
            AssemblerOpInterface_25c3::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_2fc88(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                GraphVisitor_6ac1::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1,
                    StoreOp::base(store),
                    -1,
                ),
                GraphVisitor_6ac1::MapToNewGraph_0_OptionalOpIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1,
                    StoreOp::index(store),
                    -1,
                ),
                GraphVisitor_6ac1::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1,
                    StoreOp::value(store),
                    -1,
                ),
                (*store).kind,
                (*store).stored_rep,
                (*this).skipped_write_barrier_kind_,
                StoreOp::memory_order(store),
                (*store).offset,
                (*store).element_size_log2,
                (*store).maybe_initializing_or_transitioning,
                StoreOp::trusted_pointer_tag(store),
            );
            return V_None_::Invalid();
        }
        // Checking if we can realx a FullWriteBarrier into a PointerWriteBarrier.
        // Note that it's important to do this here in REDUCE_INPUT_GRAPH rather
        // than in a REDUCE method, since this allows DecideObjectIsSmi to see
        // Allocates from the input_graph (which don't exist in the output graph
        // since the current reducer lowers them).
        if (*store).write_barrier == kFullWriteBarrier
            && DecideObjectIsSmi(
                Assembler_GraphVisitor_1865::input_graph(Self::Asm(this)),
                V_Object::new_OpIndex(StoreOp::value(store)),
                0,
            ) == is_smi_decision::kFalse
        {
            AssemblerOpInterface_25c3::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_2fc88(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                GraphVisitor_6ac1::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1,
                    StoreOp::base(store),
                    -1,
                ),
                GraphVisitor_6ac1::MapToNewGraph_0_OptionalOpIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1,
                    StoreOp::index(store),
                    -1,
                ),
                GraphVisitor_6ac1::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1,
                    StoreOp::value(store),
                    -1,
                ),
                (*store).kind,
                (*store).stored_rep,
                kPointerWriteBarrier,
                StoreOp::memory_order(store),
                (*store).offset,
                (*store).element_size_log2,
                (*store).maybe_initializing_or_transitioning,
                StoreOp::trusted_pointer_tag(store),
            );
            return V_None_::Invalid();
        }
        V_None_::new_OpIndex(UniformReducerAdapter_4ac9::ReduceInputGraphStore(
            this as *mut UniformReducerAdapter_4ac9,
            ig_index.base,
            store,
        ))
    }
}

impl MemoryOptimizationReducer_7f5c {
    #[inline]
    pub unsafe fn ReduceInputGraphStore(this: *mut Self, ig_index: V_None_, store: *const StoreOp) -> V_None_ {
        if (*store).write_barrier != kAssertNoWriteBarrier {
            // We cannot skip this optimization if we have to eliminate a
            // {kAssertNoWriteBarrier}.
            if ShouldSkipOptimizationStep() {
                return V_None_::new_OpIndex(UniformReducerAdapter_da37::ReduceInputGraphStore(
                    this as *mut UniformReducerAdapter_da37,
                    ig_index.base,
                    store,
                ));
            }
        }
        if raw_hash_set_3a4d::count_V_None_(
            &raw const (*optional_MemoryAnalyzer::op_arrow(&raw mut (*this).analyzer_))
                .skipped_write_barriers
                .base
                .base,
            &raw const ig_index,
        ) != 0
        {
            AssemblerOpInterface_bed2::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_85c69(
                &raw mut (*Self::Asm(this))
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
                GraphVisitor_32bb::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb,
                    StoreOp::base(store),
                    -1,
                ),
                GraphVisitor_32bb::MapToNewGraph_0_OptionalOpIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb,
                    StoreOp::index(store),
                    -1,
                ),
                GraphVisitor_32bb::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb,
                    StoreOp::value(store),
                    -1,
                ),
                (*store).kind,
                (*store).stored_rep,
                (*this).skipped_write_barrier_kind_,
                StoreOp::memory_order(store),
                (*store).offset,
                (*store).element_size_log2,
                (*store).maybe_initializing_or_transitioning,
                StoreOp::trusted_pointer_tag(store),
            );
            return V_None_::Invalid();
        }
        // Checking if we can realx a FullWriteBarrier into a PointerWriteBarrier.
        // Note that it's important to do this here in REDUCE_INPUT_GRAPH rather
        // than in a REDUCE method, since this allows DecideObjectIsSmi to see
        // Allocates from the input_graph (which don't exist in the output graph
        // since the current reducer lowers them).
        if (*store).write_barrier == kFullWriteBarrier
            && DecideObjectIsSmi(
                Assembler_GraphVisitor_83cf::input_graph(Self::Asm(this)),
                V_Object::new_OpIndex(StoreOp::value(store)),
                0,
            ) == is_smi_decision::kFalse
        {
            AssemblerOpInterface_bed2::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_85c69(
                &raw mut (*Self::Asm(this))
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
                GraphVisitor_32bb::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb,
                    StoreOp::base(store),
                    -1,
                ),
                GraphVisitor_32bb::MapToNewGraph_0_OptionalOpIndex(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb,
                    StoreOp::index(store),
                    -1,
                ),
                GraphVisitor_32bb::MapToNewGraph_0(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb,
                    StoreOp::value(store),
                    -1,
                ),
                (*store).kind,
                (*store).stored_rep,
                kPointerWriteBarrier,
                StoreOp::memory_order(store),
                (*store).offset,
                (*store).element_size_log2,
                (*store).maybe_initializing_or_transitioning,
                StoreOp::trusted_pointer_tag(store),
            );
            return V_None_::Invalid();
        }
        V_None_::new_OpIndex(UniformReducerAdapter_da37::ReduceInputGraphStore(
            this as *mut UniformReducerAdapter_da37,
            ig_index.base,
            store,
        ))
    }
}

impl MemoryOptimizationReducer_9a00 {
    #[inline]
    pub unsafe fn ReduceAllocate(
        this: *mut Self,
        size: V_Word64,
        mut type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> V_HeapObject {
        if type_ == allocation_type::kSharedOld {
            let mut allocate_builtin = AssemblerOpInterface_2bb6::NumberConstant(
                &raw mut (*Self::Asm(this))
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
            let allocated = AssemblerOpInterface_2bb6::Call_AnyOrNone(
                &raw mut (*Self::Asm(this))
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
                V_CallTarget::new_OpIndex(allocate_builtin),
                initializer_list_OpIndex {
                    __begin_: &[
                        size.base,
                        AssemblerOpInterface_2bb6::SmiConstant(
                            &raw mut (*Self::Asm(this))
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
                            Smi::FromInt(alignment as i32),
                        )
                        .base,
                    ] as *const [OpIndex; 2] as *const OpIndex,
                    __size_: 2,
                },
                Self::AllocateWasmSharedBuiltinDescriptor(this),
                OpEffects::new().CanCallAnything(),
            )
            .base;
            return V_HeapObject::new_OpIndex(allocated);
        }
        if FlagValues::single_generation.to_bool() && type_ == allocation_type::kYoung {
            type_ = allocation_type::kOld;
        }
        let top_address = V_Word64::new_OpIndex(AssemblerOpInterface_2bb6::IsolateField(
            &raw mut (*Self::Asm(this))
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
        ));
        if MemoryAnalyzer::IsFoldedAllocation(
            optional_MemoryAnalyzer::op_arrow(&raw mut (*this).analyzer_),
            Assembler_GraphVisitor_0103::current_operation_origin(Self::Asm(this)),
        ) {
            let obj_addr = V_Word64::new_OpIndex(VariableReducer_60fb::GetVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base,
                Self::top(this, type_),
            ));
            VariableReducer_60fb::SetVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base,
                Self::top(this, type_),
                AssemblerOpInterface_2bb6::WordPtrAdd(
                    &raw mut (*Self::Asm(this))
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
                    ConstOrV_Word64_usize::new_OpIndex(VariableReducer_60fb::GetVariable(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base,
                        Self::top(this, type_),
                    )),
                    ConstOrV_Word64_usize::new_Word64(size),
                )
                .base,
            );
            AssemblerOpInterface_2bb6::StoreOffHeap(
                &raw mut (*Self::Asm(this))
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
                top_address.base,
                VariableReducer_60fb::GetVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base,
                    Self::top(this, type_),
                ),
                MemoryRepresentation::UintPtr(),
                0,
            );
            return AssemblerOpInterface_2bb6::BitcastWordPtrToHeapObject(
                &raw mut (*Self::Asm(this))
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
                AssemblerOpInterface_2bb6::WordPtrAdd(
                    &raw mut (*Self::Asm(this))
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
                    ConstOrV_Word64_usize::new_Word64(obj_addr),
                    ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_2bb6::IntPtrConstant(
                        &raw mut (*Self::Asm(this))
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
                        kHeapObjectTag as isize,
                    )),
                ),
            );
        }
        VariableReducer_60fb::SetVariable(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base,
            Self::top(this, type_),
            AssemblerOpInterface_2bb6::LoadOffHeap(
                &raw mut (*Self::Asm(this))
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
                top_address.base,
                MemoryRepresentation::UintPtr(),
            ),
        );
        let mut allocate_builtin = V_CallTarget::new();
        if !(*optional_MemoryAnalyzer::op_arrow(&raw mut (*this).analyzer_)).is_wasm {
            if type_ == allocation_type::kYoung {
                allocate_builtin = V_CallTarget::new_Code(AssemblerOpInterface_2bb6::BuiltinCode(
                    &raw mut (*Self::Asm(this))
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
                    builtin::AllocateInYoungGeneration,
                    (*this).isolate_,
                ));
            } else {
                allocate_builtin = V_CallTarget::new_Code(AssemblerOpInterface_2bb6::BuiltinCode(
                    &raw mut (*Self::Asm(this))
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
                    builtin::AllocateInOldGeneration,
                    (*this).isolate_,
                ));
            }
        } else {
            // This lowering is used by Wasm, where we compile isolate-independent
            // code. Builtin calls simply encode the target builtin ID, which will
            // be patched to the builtin's address later.
            if (*this).isolate_.is_null() {
                let mut builtin: Builtin = 0;
                if type_ == allocation_type::kYoung {
                    builtin = builtin::WasmAllocateInYoungGeneration;
                } else {
                    builtin = builtin::WasmAllocateInOldGeneration;
                }
                allocate_builtin = V_CallTarget::new_Smi(AssemblerOpInterface_2bb6::SmiConstant(
                    &raw mut (*Self::Asm(this))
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
                    Smi::FromEnum_Builtin(builtin),
                ));
            } else if type_ == allocation_type::kYoung {
                allocate_builtin = V_CallTarget::new_Code(AssemblerOpInterface_2bb6::BuiltinCode(
                    &raw mut (*Self::Asm(this))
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
                    builtin::WasmAllocateInYoungGeneration,
                    (*this).isolate_,
                ));
            } else {
                allocate_builtin = V_CallTarget::new_Code(AssemblerOpInterface_2bb6::BuiltinCode(
                    &raw mut (*Self::Asm(this))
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
                    builtin::WasmAllocateInOldGeneration,
                    (*this).isolate_,
                ));
            }
        }
        let call_runtime = Assembler_GraphVisitor_0103::NewBlock(Self::Asm(this));
        let done = Assembler_GraphVisitor_0103::NewBlock(Self::Asm(this));
        let limit_address = Self::GetLimitAddress(this, type_);
        // If the allocation size is not statically known or is known to be larger
        // than kMaxRegularHeapObjectSize, do not update {top(type)} in case of a
        // runtime call. This is needed because we cannot allocation-fold large and
        // normal-sized objects.
        let mut constant_size: usize = 0;
        if !(*AssemblerOpInterface_2bb6::matcher(
            &raw const (*Self::Asm(this))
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
            V_Any::new_Word64(size),
            WordRepresentation::WordPtr(),
            &raw mut constant_size,
            std::ptr::null_mut::<isize>(),
        ) || constant_size > kMaxRegularHeapObjectSize as usize
        {
            let result = VariableReducer_60fb::NewLoopInvariantVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base,
                RegisterRepresentation::Tagged().base,
            );
            if constant_size == 0 {
                // Check if we can do bump pointer allocation here.
                let top_value = V_Word64::new_OpIndex(VariableReducer_60fb::GetVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base,
                    Self::top(this, type_),
                ));
                VariableReducer_60fb::SetVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base,
                    result,
                    AssemblerOpInterface_2bb6::BitcastWordPtrToHeapObject(
                        &raw mut (*Self::Asm(this))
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
                        AssemblerOpInterface_2bb6::WordPtrAdd(
                            &raw mut (*Self::Asm(this))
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
                            ConstOrV_Word64_usize::new_Word64(top_value),
                            ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_2bb6::IntPtrConstant(
                                &raw mut (*Self::Asm(this))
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
                                kHeapObjectTag as isize,
                            )),
                        ),
                    )
                    .base,
                );
                let new_top = AssemblerOpInterface_2bb6::WordPtrAdd(
                    &raw mut (*Self::Asm(this))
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
                    ConstOrV_Word64_usize::new_Word64(top_value),
                    ConstOrV_Word64_usize::new_Word64(size),
                );
                let limit = V_Word64::new_OpIndex(AssemblerOpInterface_2bb6::LoadOffHeap(
                    &raw mut (*Self::Asm(this))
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
                    limit_address.base,
                    MemoryRepresentation::UintPtr(),
                ));
                AssemblerOpInterface_2bb6::GotoIfNot(
                    &raw mut (*Self::Asm(this))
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
                    ConditionWithHint::new(
                        AssemblerOpInterface_2bb6::UintPtrLessThan(
                            &raw mut (*Self::Asm(this))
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
                            ConstOrV_Word64_usize::new_Word64(new_top),
                            ConstOrV_Word64_usize::new_Word64(limit),
                        ),
                        branch_hint::kTrue,
                    ),
                    call_runtime,
                );
                AssemblerOpInterface_2bb6::GotoIfNot(
                    &raw mut (*Self::Asm(this))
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
                    ConditionWithHint::new(
                        AssemblerOpInterface_2bb6::UintPtrLessThan(
                            &raw mut (*Self::Asm(this))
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
                            ConstOrV_Word64_usize::new_Word64(size),
                            ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_2bb6::IntPtrConstant(
                                &raw mut (*Self::Asm(this))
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
                                kMaxRegularHeapObjectSize as isize,
                            )),
                        ),
                        branch_hint::kTrue,
                    ),
                    call_runtime,
                );
                if FlagValues::verify_write_barriers.to_bool() {
                    Self::SetLastYoungAllocation(this, type_, top_value);
                }
                VariableReducer_60fb::SetVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base,
                    Self::top(this, type_),
                    new_top.base,
                );
                AssemblerOpInterface_2bb6::StoreOffHeap(
                    &raw mut (*Self::Asm(this))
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
                    top_address.base,
                    new_top.base,
                    MemoryRepresentation::UintPtr(),
                    0,
                );
                AssemblerOpInterface_2bb6::Goto(
                    &raw mut (*Self::Asm(this))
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
                || Assembler_GraphVisitor_0103::Bind(Self::Asm(this), call_runtime, SourceLocation::CurrentIfDebug())
            {
                VariableReducer_60fb::SetVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base,
                    result,
                    AssemblerOpInterface_2bb6::Call_HeapObject(
                        &raw mut (*Self::Asm(this))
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
                        allocate_builtin,
                        initializer_list_OpIndex {
                            __begin_: &[size.base] as *const [OpIndex; 1] as *const OpIndex,
                            __size_: 1,
                        },
                        Self::AllocateBuiltinDescriptor(this),
                        OpEffects::new().CanAllocate(),
                    )
                    .base,
                );
                AssemblerOpInterface_2bb6::Goto(
                    &raw mut (*Self::Asm(this))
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
            Assembler_GraphVisitor_0103::BindReachable(Self::Asm(this), done);
            return V_HeapObject::new_OpIndex(VariableReducer_60fb::GetVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base,
                result,
            ));
        }
        let mut reservation_size = V_Word64::new();
        let mut c = MemoryAnalyzer::ReservedSize(
            optional_MemoryAnalyzer::op_arrow(&raw mut (*this).analyzer_),
            Assembler_GraphVisitor_0103::current_operation_origin(Self::Asm(this)),
        );
        if c.to_bool() {
            reservation_size = AssemblerOpInterface_2bb6::UintPtrConstant(
                &raw mut (*Self::Asm(this))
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
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut c) as usize,
            );
        } else {
            reservation_size = size;
        }
        // Check if we can do bump pointer allocation here.
        let reachable: bool = AssemblerOpInterface_2bb6::GotoIfNot_V_Word32(
            &raw mut (*Self::Asm(this))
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
            AssemblerOpInterface_2bb6::UintPtrLessThan(
                &raw mut (*Self::Asm(this))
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
                ConstOrV_Word64_usize::new_Word64(size),
                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_2bb6::IntPtrConstant(
                    &raw mut (*Self::Asm(this))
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
                    kMaxRegularHeapObjectSize as isize,
                )),
            ),
            call_runtime,
            branch_hint::kTrue,
        ) as i32
            != kGotoDestination as i32;
        if reachable {
            let limit = V_Word64::new_OpIndex(AssemblerOpInterface_2bb6::LoadOffHeap(
                &raw mut (*Self::Asm(this))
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
                limit_address.base,
                MemoryRepresentation::UintPtr(),
            ));
            AssemblerOpInterface_2bb6::Branch_V_Word32(
                &raw mut (*Self::Asm(this))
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
                AssemblerOpInterface_2bb6::UintPtrLessThan(
                    &raw mut (*Self::Asm(this))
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
                    ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_2bb6::WordPtrAdd(
                        &raw mut (*Self::Asm(this))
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
                        ConstOrV_Word64_usize::new_OpIndex(VariableReducer_60fb::GetVariable(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base,
                            Self::top(this, type_),
                        )),
                        ConstOrV_Word64_usize::new_Word64(reservation_size),
                    )),
                    ConstOrV_Word64_usize::new_Word64(limit),
                ),
                done,
                call_runtime,
                branch_hint::kTrue,
            );
        }
        // Call the runtime if bump pointer area exhausted.
        if Assembler_GraphVisitor_0103::Bind(Self::Asm(this), call_runtime, SourceLocation::CurrentIfDebug()) {
            let allocated = AssemblerOpInterface_2bb6::Call_HeapObject(
                &raw mut (*Self::Asm(this))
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
                allocate_builtin,
                initializer_list_OpIndex {
                    __begin_: &[reservation_size.base] as *const [OpIndex; 1] as *const OpIndex,
                    __size_: 1,
                },
                Self::AllocateBuiltinDescriptor(this),
                OpEffects::new().CanAllocate(),
            );
            VariableReducer_60fb::SetVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base,
                Self::top(this, type_),
                AssemblerOpInterface_2bb6::WordPtrSub(
                    &raw mut (*Self::Asm(this))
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
                    ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_2bb6::BitcastHeapObjectToWordPtr(
                        &raw mut (*Self::Asm(this))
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
                        allocated,
                    )),
                    ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_2bb6::IntPtrConstant(
                        &raw mut (*Self::Asm(this))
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
                        kHeapObjectTag as isize,
                    )),
                )
                .base,
            );
            AssemblerOpInterface_2bb6::Goto(
                &raw mut (*Self::Asm(this))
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
        Assembler_GraphVisitor_0103::BindReachable(Self::Asm(this), done);
        // Compute the new top and write it back.
        let obj_addr = V_Word64::new_OpIndex(VariableReducer_60fb::GetVariable(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base,
            Self::top(this, type_),
        ));
        if FlagValues::verify_write_barriers.to_bool() {
            Self::SetLastYoungAllocation(this, type_, obj_addr);
        }
        VariableReducer_60fb::SetVariable(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base,
            Self::top(this, type_),
            AssemblerOpInterface_2bb6::WordPtrAdd(
                &raw mut (*Self::Asm(this))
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
                ConstOrV_Word64_usize::new_OpIndex(VariableReducer_60fb::GetVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base,
                    Self::top(this, type_),
                )),
                ConstOrV_Word64_usize::new_Word64(size),
            )
            .base,
        );
        AssemblerOpInterface_2bb6::StoreOffHeap(
            &raw mut (*Self::Asm(this))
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
            top_address.base,
            VariableReducer_60fb::GetVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base,
                Self::top(this, type_),
            ),
            MemoryRepresentation::UintPtr(),
            0,
        );
        AssemblerOpInterface_2bb6::BitcastWordPtrToHeapObject(
            &raw mut (*Self::Asm(this))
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
            AssemblerOpInterface_2bb6::WordPtrAdd(
                &raw mut (*Self::Asm(this))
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
                ConstOrV_Word64_usize::new_Word64(obj_addr),
                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_2bb6::IntPtrConstant(
                    &raw mut (*Self::Asm(this))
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
                    kHeapObjectTag as isize,
                )),
            ),
        )
    }
}

impl MemoryOptimizationReducer_4f0d {
    #[inline]
    pub unsafe fn ReduceAllocate(
        this: *mut Self,
        size: V_Word64,
        mut type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> V_HeapObject {
        if type_ == allocation_type::kSharedOld {
            let mut allocate_builtin = AssemblerOpInterface_25c3::NumberConstant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                builtin::WasmAllocateInSharedHeap as f64,
            )
            .base;
            let allocated = AssemblerOpInterface_25c3::Call_AnyOrNone(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                V_CallTarget::new_OpIndex(allocate_builtin),
                initializer_list_OpIndex {
                    __begin_: &[
                        size.base,
                        AssemblerOpInterface_25c3::SmiConstant(
                            &raw mut (*Self::Asm(this))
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
                            Smi::FromInt(alignment as i32),
                        )
                        .base,
                    ] as *const [OpIndex; 2] as *const OpIndex,
                    __size_: 2,
                },
                Self::AllocateWasmSharedBuiltinDescriptor(this),
                OpEffects::new().CanCallAnything(),
            )
            .base;
            return V_HeapObject::new_OpIndex(allocated);
        }
        if FlagValues::single_generation.to_bool() && type_ == allocation_type::kYoung {
            type_ = allocation_type::kOld;
        }
        let top_address = V_Word64::new_OpIndex(AssemblerOpInterface_25c3::IsolateField(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
            if type_ == allocation_type::kYoung {
                isolate_field_id::kNewAllocationInfoTop
            } else {
                isolate_field_id::kOldAllocationInfoTop
            },
        ));
        if MemoryAnalyzer::IsFoldedAllocation(
            optional_MemoryAnalyzer::op_arrow(&raw mut (*this).analyzer_),
            Assembler_GraphVisitor_1865::current_operation_origin(Self::Asm(this)),
        ) {
            let obj_addr = V_Word64::new_OpIndex(VariableReducer_506b::GetVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base,
                Self::top(this, type_),
            ));
            VariableReducer_506b::SetVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base,
                Self::top(this, type_),
                AssemblerOpInterface_25c3::WordPtrAdd(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word64_usize::new_OpIndex(VariableReducer_506b::GetVariable(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base,
                        Self::top(this, type_),
                    )),
                    ConstOrV_Word64_usize::new_Word64(size),
                )
                .base,
            );
            AssemblerOpInterface_25c3::StoreOffHeap(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                top_address.base,
                VariableReducer_506b::GetVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base,
                    Self::top(this, type_),
                ),
                MemoryRepresentation::UintPtr(),
                0,
            );
            return AssemblerOpInterface_25c3::BitcastWordPtrToHeapObject(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                AssemblerOpInterface_25c3::WordPtrAdd(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word64_usize::new_Word64(obj_addr),
                    ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_25c3::IntPtrConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                        kHeapObjectTag as isize,
                    )),
                ),
            );
        }
        VariableReducer_506b::SetVariable(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base,
            Self::top(this, type_),
            AssemblerOpInterface_25c3::LoadOffHeap(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                top_address.base,
                MemoryRepresentation::UintPtr(),
            ),
        );
        let mut allocate_builtin = V_CallTarget::new();
        if !(*optional_MemoryAnalyzer::op_arrow(&raw mut (*this).analyzer_)).is_wasm {
            if type_ == allocation_type::kYoung {
                allocate_builtin = V_CallTarget::new_Code(AssemblerOpInterface_25c3::BuiltinCode(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                    builtin::AllocateInYoungGeneration,
                    (*this).isolate_,
                ));
            } else {
                allocate_builtin = V_CallTarget::new_Code(AssemblerOpInterface_25c3::BuiltinCode(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                    builtin::AllocateInOldGeneration,
                    (*this).isolate_,
                ));
            }
        } else {
            // This lowering is used by Wasm, where we compile isolate-independent
            // code. Builtin calls simply encode the target builtin ID, which will
            // be patched to the builtin's address later.
            if (*this).isolate_.is_null() {
                let mut builtin: Builtin = 0;
                if type_ == allocation_type::kYoung {
                    builtin = builtin::WasmAllocateInYoungGeneration;
                } else {
                    builtin = builtin::WasmAllocateInOldGeneration;
                }
                allocate_builtin = V_CallTarget::new_Smi(AssemblerOpInterface_25c3::SmiConstant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                    Smi::FromEnum_Builtin(builtin),
                ));
            } else if type_ == allocation_type::kYoung {
                allocate_builtin = V_CallTarget::new_Code(AssemblerOpInterface_25c3::BuiltinCode(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                    builtin::WasmAllocateInYoungGeneration,
                    (*this).isolate_,
                ));
            } else {
                allocate_builtin = V_CallTarget::new_Code(AssemblerOpInterface_25c3::BuiltinCode(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                    builtin::WasmAllocateInOldGeneration,
                    (*this).isolate_,
                ));
            }
        }
        let call_runtime = Assembler_GraphVisitor_1865::NewBlock(Self::Asm(this));
        let done = Assembler_GraphVisitor_1865::NewBlock(Self::Asm(this));
        let limit_address = Self::GetLimitAddress(this, type_);
        // If the allocation size is not statically known or is known to be larger
        // than kMaxRegularHeapObjectSize, do not update {top(type)} in case of a
        // runtime call. This is needed because we cannot allocation-fold large and
        // normal-sized objects.
        let mut constant_size: usize = 0;
        if !(*AssemblerOpInterface_25c3::matcher(
            &raw const (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
        ))
        .MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word64(size),
            WordRepresentation::WordPtr(),
            &raw mut constant_size,
            std::ptr::null_mut::<isize>(),
        ) || constant_size > kMaxRegularHeapObjectSize as usize
        {
            let result = VariableReducer_506b::NewLoopInvariantVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base,
                RegisterRepresentation::Tagged().base,
            );
            if constant_size == 0 {
                // Check if we can do bump pointer allocation here.
                let top_value = V_Word64::new_OpIndex(VariableReducer_506b::GetVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base,
                    Self::top(this, type_),
                ));
                VariableReducer_506b::SetVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base,
                    result,
                    AssemblerOpInterface_25c3::BitcastWordPtrToHeapObject(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                        AssemblerOpInterface_25c3::WordPtrAdd(
                            &raw mut (*Self::Asm(this))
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
                            ConstOrV_Word64_usize::new_Word64(top_value),
                            ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_25c3::IntPtrConstant(
                                &raw mut (*Self::Asm(this))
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
                                kHeapObjectTag as isize,
                            )),
                        ),
                    )
                    .base,
                );
                let new_top = AssemblerOpInterface_25c3::WordPtrAdd(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word64_usize::new_Word64(top_value),
                    ConstOrV_Word64_usize::new_Word64(size),
                );
                let limit = V_Word64::new_OpIndex(AssemblerOpInterface_25c3::LoadOffHeap(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                    limit_address.base,
                    MemoryRepresentation::UintPtr(),
                ));
                AssemblerOpInterface_25c3::GotoIfNot(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_25c3::UintPtrLessThan(
                            &raw mut (*Self::Asm(this))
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
                            ConstOrV_Word64_usize::new_Word64(new_top),
                            ConstOrV_Word64_usize::new_Word64(limit),
                        ),
                        branch_hint::kTrue,
                    ),
                    call_runtime,
                );
                AssemblerOpInterface_25c3::GotoIfNot(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_25c3::UintPtrLessThan(
                            &raw mut (*Self::Asm(this))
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
                            ConstOrV_Word64_usize::new_Word64(size),
                            ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_25c3::IntPtrConstant(
                                &raw mut (*Self::Asm(this))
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
                                kMaxRegularHeapObjectSize as isize,
                            )),
                        ),
                        branch_hint::kTrue,
                    ),
                    call_runtime,
                );
                if FlagValues::verify_write_barriers.to_bool() {
                    Self::SetLastYoungAllocation(this, type_, top_value);
                }
                VariableReducer_506b::SetVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base,
                    Self::top(this, type_),
                    new_top.base,
                );
                AssemblerOpInterface_25c3::StoreOffHeap(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                    top_address.base,
                    new_top.base,
                    MemoryRepresentation::UintPtr(),
                    0,
                );
                AssemblerOpInterface_25c3::Goto(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                    done,
                );
            }
            if constant_size != 0
                || Assembler_GraphVisitor_1865::Bind(Self::Asm(this), call_runtime, SourceLocation::CurrentIfDebug())
            {
                VariableReducer_506b::SetVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base,
                    result,
                    AssemblerOpInterface_25c3::Call_HeapObject(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                        allocate_builtin,
                        initializer_list_OpIndex {
                            __begin_: &[size.base] as *const [OpIndex; 1] as *const OpIndex,
                            __size_: 1,
                        },
                        Self::AllocateBuiltinDescriptor(this),
                        OpEffects::new().CanAllocate(),
                    )
                    .base,
                );
                AssemblerOpInterface_25c3::Goto(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                    done,
                );
            }
            Assembler_GraphVisitor_1865::BindReachable(Self::Asm(this), done);
            return V_HeapObject::new_OpIndex(VariableReducer_506b::GetVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base,
                result,
            ));
        }
        let mut reservation_size = V_Word64::new();
        let mut c = MemoryAnalyzer::ReservedSize(
            optional_MemoryAnalyzer::op_arrow(&raw mut (*this).analyzer_),
            Assembler_GraphVisitor_1865::current_operation_origin(Self::Asm(this)),
        );
        if c.to_bool() {
            reservation_size = AssemblerOpInterface_25c3::UintPtrConstant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut c) as usize,
            );
        } else {
            reservation_size = size;
        }
        // Check if we can do bump pointer allocation here.
        let reachable: bool = AssemblerOpInterface_25c3::GotoIfNot_V_Word32(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
            AssemblerOpInterface_25c3::UintPtrLessThan(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                ConstOrV_Word64_usize::new_Word64(size),
                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_25c3::IntPtrConstant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                    kMaxRegularHeapObjectSize as isize,
                )),
            ),
            call_runtime,
            branch_hint::kTrue,
        ) as i32
            != kGotoDestination as i32;
        if reachable {
            let limit = V_Word64::new_OpIndex(AssemblerOpInterface_25c3::LoadOffHeap(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                limit_address.base,
                MemoryRepresentation::UintPtr(),
            ));
            AssemblerOpInterface_25c3::Branch_V_Word32(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                AssemblerOpInterface_25c3::UintPtrLessThan(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_25c3::WordPtrAdd(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                        ConstOrV_Word64_usize::new_OpIndex(VariableReducer_506b::GetVariable(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base,
                            Self::top(this, type_),
                        )),
                        ConstOrV_Word64_usize::new_Word64(reservation_size),
                    )),
                    ConstOrV_Word64_usize::new_Word64(limit),
                ),
                done,
                call_runtime,
                branch_hint::kTrue,
            );
        }
        // Call the runtime if bump pointer area exhausted.
        if Assembler_GraphVisitor_1865::Bind(Self::Asm(this), call_runtime, SourceLocation::CurrentIfDebug()) {
            let allocated = AssemblerOpInterface_25c3::Call_HeapObject(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                allocate_builtin,
                initializer_list_OpIndex {
                    __begin_: &[reservation_size.base] as *const [OpIndex; 1] as *const OpIndex,
                    __size_: 1,
                },
                Self::AllocateBuiltinDescriptor(this),
                OpEffects::new().CanAllocate(),
            );
            VariableReducer_506b::SetVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base,
                Self::top(this, type_),
                AssemblerOpInterface_25c3::WordPtrSub(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_25c3::BitcastHeapObjectToWordPtr(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                        allocated,
                    )),
                    ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_25c3::IntPtrConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                        kHeapObjectTag as isize,
                    )),
                )
                .base,
            );
            AssemblerOpInterface_25c3::Goto(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                done,
            );
        }
        Assembler_GraphVisitor_1865::BindReachable(Self::Asm(this), done);
        // Compute the new top and write it back.
        let obj_addr = V_Word64::new_OpIndex(VariableReducer_506b::GetVariable(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base,
            Self::top(this, type_),
        ));
        if FlagValues::verify_write_barriers.to_bool() {
            Self::SetLastYoungAllocation(this, type_, obj_addr);
        }
        VariableReducer_506b::SetVariable(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base,
            Self::top(this, type_),
            AssemblerOpInterface_25c3::WordPtrAdd(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                ConstOrV_Word64_usize::new_OpIndex(VariableReducer_506b::GetVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base,
                    Self::top(this, type_),
                )),
                ConstOrV_Word64_usize::new_Word64(size),
            )
            .base,
        );
        AssemblerOpInterface_25c3::StoreOffHeap(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
            top_address.base,
            VariableReducer_506b::GetVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base,
                Self::top(this, type_),
            ),
            MemoryRepresentation::UintPtr(),
            0,
        );
        AssemblerOpInterface_25c3::BitcastWordPtrToHeapObject(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
            AssemblerOpInterface_25c3::WordPtrAdd(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                ConstOrV_Word64_usize::new_Word64(obj_addr),
                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_25c3::IntPtrConstant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                    kHeapObjectTag as isize,
                )),
            ),
        )
    }
}

impl MemoryOptimizationReducer_7f5c {
    #[inline]
    pub unsafe fn ReduceAllocate(
        this: *mut Self,
        size: V_Word64,
        mut type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> V_HeapObject {
        if type_ == allocation_type::kSharedOld {
            let mut allocate_builtin = AssemblerOpInterface_bed2::NumberConstant(
                &raw mut (*Self::Asm(this))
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
            let allocated = AssemblerOpInterface_bed2::Call_AnyOrNone(
                &raw mut (*Self::Asm(this))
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
                V_CallTarget::new_OpIndex(allocate_builtin),
                initializer_list_OpIndex {
                    __begin_: &[
                        size.base,
                        AssemblerOpInterface_bed2::SmiConstant(
                            &raw mut (*Self::Asm(this))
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
                            Smi::FromInt(alignment as i32),
                        )
                        .base,
                    ] as *const [OpIndex; 2] as *const OpIndex,
                    __size_: 2,
                },
                Self::AllocateWasmSharedBuiltinDescriptor(this),
                OpEffects::new().CanCallAnything(),
            )
            .base;
            return V_HeapObject::new_OpIndex(allocated);
        }
        if FlagValues::single_generation.to_bool() && type_ == allocation_type::kYoung {
            type_ = allocation_type::kOld;
        }
        let top_address = V_Word64::new_OpIndex(AssemblerOpInterface_bed2::IsolateField(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base,
            if type_ == allocation_type::kYoung {
                isolate_field_id::kNewAllocationInfoTop
            } else {
                isolate_field_id::kOldAllocationInfoTop
            },
        ));
        if MemoryAnalyzer::IsFoldedAllocation(
            optional_MemoryAnalyzer::op_arrow(&raw mut (*this).analyzer_),
            Assembler_GraphVisitor_83cf::current_operation_origin(Self::Asm(this)),
        ) {
            let obj_addr = V_Word64::new_OpIndex(VariableReducer_5b8f::GetVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base,
                Self::top(this, type_),
            ));
            VariableReducer_5b8f::SetVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base,
                Self::top(this, type_),
                AssemblerOpInterface_bed2::WordPtrAdd(
                    &raw mut (*Self::Asm(this))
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
                    ConstOrV_Word64_usize::new_OpIndex(VariableReducer_5b8f::GetVariable(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base,
                        Self::top(this, type_),
                    )),
                    ConstOrV_Word64_usize::new_Word64(size),
                )
                .base,
            );
            AssemblerOpInterface_bed2::StoreOffHeap(
                &raw mut (*Self::Asm(this))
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
                top_address.base,
                VariableReducer_5b8f::GetVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base,
                    Self::top(this, type_),
                ),
                MemoryRepresentation::UintPtr(),
                0,
            );
            return AssemblerOpInterface_bed2::BitcastWordPtrToHeapObject(
                &raw mut (*Self::Asm(this))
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
                AssemblerOpInterface_bed2::WordPtrAdd(
                    &raw mut (*Self::Asm(this))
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
                    ConstOrV_Word64_usize::new_Word64(obj_addr),
                    ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_bed2::IntPtrConstant(
                        &raw mut (*Self::Asm(this))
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
                        kHeapObjectTag as isize,
                    )),
                ),
            );
        }
        VariableReducer_5b8f::SetVariable(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base,
            Self::top(this, type_),
            AssemblerOpInterface_bed2::LoadOffHeap(
                &raw mut (*Self::Asm(this))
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
                top_address.base,
                MemoryRepresentation::UintPtr(),
            ),
        );
        let mut allocate_builtin = V_CallTarget::new();
        if !(*optional_MemoryAnalyzer::op_arrow(&raw mut (*this).analyzer_)).is_wasm {
            if type_ == allocation_type::kYoung {
                allocate_builtin = V_CallTarget::new_Code(AssemblerOpInterface_bed2::BuiltinCode(
                    &raw mut (*Self::Asm(this))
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
                    builtin::AllocateInYoungGeneration,
                    (*this).isolate_,
                ));
            } else {
                allocate_builtin = V_CallTarget::new_Code(AssemblerOpInterface_bed2::BuiltinCode(
                    &raw mut (*Self::Asm(this))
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
                    builtin::AllocateInOldGeneration,
                    (*this).isolate_,
                ));
            }
        } else {
            // This lowering is used by Wasm, where we compile isolate-independent
            // code. Builtin calls simply encode the target builtin ID, which will
            // be patched to the builtin's address later.
            if (*this).isolate_.is_null() {
                let mut builtin: Builtin = 0;
                if type_ == allocation_type::kYoung {
                    builtin = builtin::WasmAllocateInYoungGeneration;
                } else {
                    builtin = builtin::WasmAllocateInOldGeneration;
                }
                allocate_builtin = V_CallTarget::new_Smi(AssemblerOpInterface_bed2::SmiConstant(
                    &raw mut (*Self::Asm(this))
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
                    Smi::FromEnum_Builtin(builtin),
                ));
            } else if type_ == allocation_type::kYoung {
                allocate_builtin = V_CallTarget::new_Code(AssemblerOpInterface_bed2::BuiltinCode(
                    &raw mut (*Self::Asm(this))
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
                    builtin::WasmAllocateInYoungGeneration,
                    (*this).isolate_,
                ));
            } else {
                allocate_builtin = V_CallTarget::new_Code(AssemblerOpInterface_bed2::BuiltinCode(
                    &raw mut (*Self::Asm(this))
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
                    builtin::WasmAllocateInOldGeneration,
                    (*this).isolate_,
                ));
            }
        }
        let call_runtime = Assembler_GraphVisitor_83cf::NewBlock(Self::Asm(this));
        let done = Assembler_GraphVisitor_83cf::NewBlock(Self::Asm(this));
        let limit_address = Self::GetLimitAddress(this, type_);
        // If the allocation size is not statically known or is known to be larger
        // than kMaxRegularHeapObjectSize, do not update {top(type)} in case of a
        // runtime call. This is needed because we cannot allocation-fold large and
        // normal-sized objects.
        let mut constant_size: usize = 0;
        if !(*AssemblerOpInterface_bed2::matcher(
            &raw const (*Self::Asm(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base,
        ))
        .MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word64(size),
            WordRepresentation::WordPtr(),
            &raw mut constant_size,
            std::ptr::null_mut::<isize>(),
        ) || constant_size > kMaxRegularHeapObjectSize as usize
        {
            let result = VariableReducer_5b8f::NewLoopInvariantVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base,
                RegisterRepresentation::Tagged().base,
            );
            if constant_size == 0 {
                // Check if we can do bump pointer allocation here.
                let top_value = V_Word64::new_OpIndex(VariableReducer_5b8f::GetVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base,
                    Self::top(this, type_),
                ));
                VariableReducer_5b8f::SetVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base,
                    result,
                    AssemblerOpInterface_bed2::BitcastWordPtrToHeapObject(
                        &raw mut (*Self::Asm(this))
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
                        AssemblerOpInterface_bed2::WordPtrAdd(
                            &raw mut (*Self::Asm(this))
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
                            ConstOrV_Word64_usize::new_Word64(top_value),
                            ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_bed2::IntPtrConstant(
                                &raw mut (*Self::Asm(this))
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
                                kHeapObjectTag as isize,
                            )),
                        ),
                    )
                    .base,
                );
                let new_top = AssemblerOpInterface_bed2::WordPtrAdd(
                    &raw mut (*Self::Asm(this))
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
                    ConstOrV_Word64_usize::new_Word64(top_value),
                    ConstOrV_Word64_usize::new_Word64(size),
                );
                let limit = V_Word64::new_OpIndex(AssemblerOpInterface_bed2::LoadOffHeap(
                    &raw mut (*Self::Asm(this))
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
                    limit_address.base,
                    MemoryRepresentation::UintPtr(),
                ));
                AssemblerOpInterface_bed2::GotoIfNot(
                    &raw mut (*Self::Asm(this))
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
                    ConditionWithHint::new(
                        AssemblerOpInterface_bed2::UintPtrLessThan(
                            &raw mut (*Self::Asm(this))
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
                            ConstOrV_Word64_usize::new_Word64(new_top),
                            ConstOrV_Word64_usize::new_Word64(limit),
                        ),
                        branch_hint::kTrue,
                    ),
                    call_runtime,
                );
                AssemblerOpInterface_bed2::GotoIfNot(
                    &raw mut (*Self::Asm(this))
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
                    ConditionWithHint::new(
                        AssemblerOpInterface_bed2::UintPtrLessThan(
                            &raw mut (*Self::Asm(this))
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
                            ConstOrV_Word64_usize::new_Word64(size),
                            ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_bed2::IntPtrConstant(
                                &raw mut (*Self::Asm(this))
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
                                kMaxRegularHeapObjectSize as isize,
                            )),
                        ),
                        branch_hint::kTrue,
                    ),
                    call_runtime,
                );
                if FlagValues::verify_write_barriers.to_bool() {
                    Self::SetLastYoungAllocation(this, type_, top_value);
                }
                VariableReducer_5b8f::SetVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base,
                    Self::top(this, type_),
                    new_top.base,
                );
                AssemblerOpInterface_bed2::StoreOffHeap(
                    &raw mut (*Self::Asm(this))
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
                    top_address.base,
                    new_top.base,
                    MemoryRepresentation::UintPtr(),
                    0,
                );
                AssemblerOpInterface_bed2::Goto(
                    &raw mut (*Self::Asm(this))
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
                || Assembler_GraphVisitor_83cf::Bind(Self::Asm(this), call_runtime, SourceLocation::CurrentIfDebug())
            {
                VariableReducer_5b8f::SetVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base,
                    result,
                    AssemblerOpInterface_bed2::Call_HeapObject(
                        &raw mut (*Self::Asm(this))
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
                        allocate_builtin,
                        initializer_list_OpIndex {
                            __begin_: &[size.base] as *const [OpIndex; 1] as *const OpIndex,
                            __size_: 1,
                        },
                        Self::AllocateBuiltinDescriptor(this),
                        OpEffects::new().CanAllocate(),
                    )
                    .base,
                );
                AssemblerOpInterface_bed2::Goto(
                    &raw mut (*Self::Asm(this))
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
            Assembler_GraphVisitor_83cf::BindReachable(Self::Asm(this), done);
            return V_HeapObject::new_OpIndex(VariableReducer_5b8f::GetVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base,
                result,
            ));
        }
        let mut reservation_size = V_Word64::new();
        let mut c = MemoryAnalyzer::ReservedSize(
            optional_MemoryAnalyzer::op_arrow(&raw mut (*this).analyzer_),
            Assembler_GraphVisitor_83cf::current_operation_origin(Self::Asm(this)),
        );
        if c.to_bool() {
            reservation_size = AssemblerOpInterface_bed2::UintPtrConstant(
                &raw mut (*Self::Asm(this))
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
                *optional_u32::__Cr_op_deref_7b1ba(&raw mut c) as usize,
            );
        } else {
            reservation_size = size;
        }
        // Check if we can do bump pointer allocation here.
        let reachable: bool = AssemblerOpInterface_bed2::GotoIfNot_V_Word32(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base,
            AssemblerOpInterface_bed2::UintPtrLessThan(
                &raw mut (*Self::Asm(this))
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
                ConstOrV_Word64_usize::new_Word64(size),
                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_bed2::IntPtrConstant(
                    &raw mut (*Self::Asm(this))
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
                    kMaxRegularHeapObjectSize as isize,
                )),
            ),
            call_runtime,
            branch_hint::kTrue,
        ) as i32
            != kGotoDestination as i32;
        if reachable {
            let limit = V_Word64::new_OpIndex(AssemblerOpInterface_bed2::LoadOffHeap(
                &raw mut (*Self::Asm(this))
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
                limit_address.base,
                MemoryRepresentation::UintPtr(),
            ));
            AssemblerOpInterface_bed2::Branch_V_Word32(
                &raw mut (*Self::Asm(this))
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
                AssemblerOpInterface_bed2::UintPtrLessThan(
                    &raw mut (*Self::Asm(this))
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
                    ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_bed2::WordPtrAdd(
                        &raw mut (*Self::Asm(this))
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
                        ConstOrV_Word64_usize::new_OpIndex(VariableReducer_5b8f::GetVariable(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base,
                            Self::top(this, type_),
                        )),
                        ConstOrV_Word64_usize::new_Word64(reservation_size),
                    )),
                    ConstOrV_Word64_usize::new_Word64(limit),
                ),
                done,
                call_runtime,
                branch_hint::kTrue,
            );
        }
        // Call the runtime if bump pointer area exhausted.
        if Assembler_GraphVisitor_83cf::Bind(Self::Asm(this), call_runtime, SourceLocation::CurrentIfDebug()) {
            let allocated = AssemblerOpInterface_bed2::Call_HeapObject(
                &raw mut (*Self::Asm(this))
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
                allocate_builtin,
                initializer_list_OpIndex {
                    __begin_: &[reservation_size.base] as *const [OpIndex; 1] as *const OpIndex,
                    __size_: 1,
                },
                Self::AllocateBuiltinDescriptor(this),
                OpEffects::new().CanAllocate(),
            );
            VariableReducer_5b8f::SetVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base,
                Self::top(this, type_),
                AssemblerOpInterface_bed2::WordPtrSub(
                    &raw mut (*Self::Asm(this))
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
                    ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_bed2::BitcastHeapObjectToWordPtr(
                        &raw mut (*Self::Asm(this))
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
                        allocated,
                    )),
                    ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_bed2::IntPtrConstant(
                        &raw mut (*Self::Asm(this))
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
                        kHeapObjectTag as isize,
                    )),
                )
                .base,
            );
            AssemblerOpInterface_bed2::Goto(
                &raw mut (*Self::Asm(this))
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
        Assembler_GraphVisitor_83cf::BindReachable(Self::Asm(this), done);
        // Compute the new top and write it back.
        let obj_addr = V_Word64::new_OpIndex(VariableReducer_5b8f::GetVariable(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base,
            Self::top(this, type_),
        ));
        if FlagValues::verify_write_barriers.to_bool() {
            Self::SetLastYoungAllocation(this, type_, obj_addr);
        }
        VariableReducer_5b8f::SetVariable(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base,
            Self::top(this, type_),
            AssemblerOpInterface_bed2::WordPtrAdd(
                &raw mut (*Self::Asm(this))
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
                ConstOrV_Word64_usize::new_OpIndex(VariableReducer_5b8f::GetVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base,
                    Self::top(this, type_),
                )),
                ConstOrV_Word64_usize::new_Word64(size),
            )
            .base,
        );
        AssemblerOpInterface_bed2::StoreOffHeap(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base,
            top_address.base,
            VariableReducer_5b8f::GetVariable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base,
                Self::top(this, type_),
            ),
            MemoryRepresentation::UintPtr(),
            0,
        );
        AssemblerOpInterface_bed2::BitcastWordPtrToHeapObject(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base,
            AssemblerOpInterface_bed2::WordPtrAdd(
                &raw mut (*Self::Asm(this))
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
                ConstOrV_Word64_usize::new_Word64(obj_addr),
                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_bed2::IntPtrConstant(
                    &raw mut (*Self::Asm(this))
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
                    kHeapObjectTag as isize,
                )),
            ),
        )
    }
}

impl MemoryOptimizationReducer_9a00 {
    #[inline]
    pub unsafe fn ReduceLoadExternalPointer(
        this: *mut Self,
        handle: V_Word32,
        tag_range: ExternalPointerTagRange,
    ) -> V_Word64 {
        // Decode loaded external pointer.
        let mut table_address = V_Word64::new();
        if IsSharedExternalPointerType(tag_range) {
            let table_address_address = V_Word64::new_OpIndex(AssemblerOpInterface_2bb6::IsolateField(
                &raw mut (*Self::Asm(this))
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
            ));
            table_address = V_Word64::new_OpIndex(AssemblerOpInterface_2bb6::LoadOffHeap(
                &raw mut (*Self::Asm(this))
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
                table_address_address.base,
                MemoryRepresentation::UintPtr(),
            ));
        } else {
            table_address = V_Word64::new_OpIndex(AssemblerOpInterface_2bb6::IsolateField(
                &raw mut (*Self::Asm(this))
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
            ));
        }
        let table = V_Word64::new_OpIndex(AssemblerOpInterface_2bb6::LoadOffHeap_i32(
            &raw mut (*Self::Asm(this))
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
            table_address.base,
            Internals::kExternalEntityTableBasePointerOffset,
            MemoryRepresentation::UintPtr(),
        ));
        let index = AssemblerOpInterface_2bb6::Word32ShiftRightLogical(
            &raw mut (*Self::Asm(this))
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
            ConstOrV_Word32_u32::new_Word32(handle),
            ConstOrV_Word32_u32::new(kExternalPointerIndexShift),
        );
        let pointer = V_Word64::new_OpIndex(AssemblerOpInterface_2bb6::LoadOffHeap_OptionalOpIndex(
            &raw mut (*Self::Asm(this))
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
            table.base,
            OptionalOpIndex::new_OpIndex(
                AssemblerOpInterface_2bb6::ChangeUint32ToUint64(
                    &raw mut (*Self::Asm(this))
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
                    ConstOrV_Word32_u32::new_Word32(index),
                )
                .base,
            ),
            0,
            MemoryRepresentation::Uint64(),
        ));
        let done = Assembler_GraphVisitor_0103::NewBlock(Self::Asm(this));
        if tag_range.Size() == 1 {
            // The common and simple case: we expect a specific tag.
            let mut tag_bits = AssemblerOpInterface_2bb6::Word64BitwiseAnd(
                &raw mut (*Self::Asm(this))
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
                ConstOrV_Word64_usize::new_Word64(pointer),
                ConstOrV_Word64_usize::new(kExternalPointerTagMask),
            );
            tag_bits = AssemblerOpInterface_2bb6::Word64ShiftRightLogical(
                &raw mut (*Self::Asm(this))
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
                ConstOrV_Word64_usize::new_Word64(tag_bits),
                ConstOrV_Word32_u32::new(kExternalPointerTagShift as u32),
            );
            let tag = AssemblerOpInterface_2bb6::TruncateWord64ToWord32(
                &raw mut (*Self::Asm(this))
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
                ConstOrV_Word64_usize::new_Word64(tag_bits),
            );
            AssemblerOpInterface_2bb6::GotoIf(
                &raw mut (*Self::Asm(this))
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
                AssemblerOpInterface_2bb6::Word32Equal(
                    &raw mut (*Self::Asm(this))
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
                    ConstOrV_Word32_u32::new_Word32(tag),
                    ConstOrV_Word32_u32::new(tag_range.first as u32),
                ),
                done,
                branch_hint::kTrue,
            );
            AssemblerOpInterface_2bb6::Unreachable(
                &raw mut (*Self::Asm(this))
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
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        Assembler_GraphVisitor_0103::BindReachable(Self::Asm(this), done);
        AssemblerOpInterface_2bb6::Word64BitwiseAnd(
            &raw mut (*Self::Asm(this))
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
            ConstOrV_Word64_usize::new_Word64(pointer),
            ConstOrV_Word64_usize::new(kExternalPointerPayloadMask),
        )
    }
}

impl MemoryOptimizationReducer_4f0d {
    #[inline]
    pub unsafe fn ReduceLoadExternalPointer(
        this: *mut Self,
        handle: V_Word32,
        tag_range: ExternalPointerTagRange,
    ) -> V_Word64 {
        // Decode loaded external pointer.
        let mut table_address = V_Word64::new();
        if IsSharedExternalPointerType(tag_range) {
            let table_address_address = V_Word64::new_OpIndex(AssemblerOpInterface_25c3::IsolateField(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                isolate_field_id::kSharedExternalPointerTable,
            ));
            table_address = V_Word64::new_OpIndex(AssemblerOpInterface_25c3::LoadOffHeap(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                table_address_address.base,
                MemoryRepresentation::UintPtr(),
            ));
        } else {
            table_address = V_Word64::new_OpIndex(AssemblerOpInterface_25c3::IsolateField(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                isolate_field_id::kExternalPointerTable,
            ));
        }
        let table = V_Word64::new_OpIndex(AssemblerOpInterface_25c3::LoadOffHeap_i32(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
            table_address.base,
            Internals::kExternalEntityTableBasePointerOffset,
            MemoryRepresentation::UintPtr(),
        ));
        let index = AssemblerOpInterface_25c3::Word32ShiftRightLogical(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
            ConstOrV_Word32_u32::new_Word32(handle),
            ConstOrV_Word32_u32::new(kExternalPointerIndexShift),
        );
        let pointer = V_Word64::new_OpIndex(AssemblerOpInterface_25c3::LoadOffHeap_OptionalOpIndex(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
            table.base,
            OptionalOpIndex::new_OpIndex(
                AssemblerOpInterface_25c3::ChangeUint32ToUint64(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(index),
                )
                .base,
            ),
            0,
            MemoryRepresentation::Uint64(),
        ));
        let done = Assembler_GraphVisitor_1865::NewBlock(Self::Asm(this));
        if tag_range.Size() == 1 {
            // The common and simple case: we expect a specific tag.
            let mut tag_bits = AssemblerOpInterface_25c3::Word64BitwiseAnd(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                ConstOrV_Word64_usize::new_Word64(pointer),
                ConstOrV_Word64_usize::new(kExternalPointerTagMask),
            );
            tag_bits = AssemblerOpInterface_25c3::Word64ShiftRightLogical(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                ConstOrV_Word64_usize::new_Word64(tag_bits),
                ConstOrV_Word32_u32::new(kExternalPointerTagShift as u32),
            );
            let tag = AssemblerOpInterface_25c3::TruncateWord64ToWord32(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                ConstOrV_Word64_usize::new_Word64(tag_bits),
            );
            AssemblerOpInterface_25c3::GotoIf(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                AssemblerOpInterface_25c3::Word32Equal(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                    ConstOrV_Word32_u32::new_Word32(tag),
                    ConstOrV_Word32_u32::new(tag_range.first as u32),
                ),
                done,
                branch_hint::kTrue,
            );
            AssemblerOpInterface_25c3::Unreachable(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
            );
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        Assembler_GraphVisitor_1865::BindReachable(Self::Asm(this), done);
        AssemblerOpInterface_25c3::Word64BitwiseAnd(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
            ConstOrV_Word64_usize::new_Word64(pointer),
            ConstOrV_Word64_usize::new(kExternalPointerPayloadMask),
        )
    }
}

impl MemoryOptimizationReducer_7f5c {
    #[inline]
    pub unsafe fn ReduceLoadExternalPointer(
        this: *mut Self,
        handle: V_Word32,
        tag_range: ExternalPointerTagRange,
    ) -> V_Word64 {
        // Decode loaded external pointer.
        let mut table_address = V_Word64::new();
        if IsSharedExternalPointerType(tag_range) {
            let table_address_address = V_Word64::new_OpIndex(AssemblerOpInterface_bed2::IsolateField(
                &raw mut (*Self::Asm(this))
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
            ));
            table_address = V_Word64::new_OpIndex(AssemblerOpInterface_bed2::LoadOffHeap(
                &raw mut (*Self::Asm(this))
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
                table_address_address.base,
                MemoryRepresentation::UintPtr(),
            ));
        } else {
            table_address = V_Word64::new_OpIndex(AssemblerOpInterface_bed2::IsolateField(
                &raw mut (*Self::Asm(this))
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
            ));
        }
        let table = V_Word64::new_OpIndex(AssemblerOpInterface_bed2::LoadOffHeap_i32(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base,
            table_address.base,
            Internals::kExternalEntityTableBasePointerOffset,
            MemoryRepresentation::UintPtr(),
        ));
        let index = AssemblerOpInterface_bed2::Word32ShiftRightLogical(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base,
            ConstOrV_Word32_u32::new_Word32(handle),
            ConstOrV_Word32_u32::new(kExternalPointerIndexShift),
        );
        let pointer = V_Word64::new_OpIndex(AssemblerOpInterface_bed2::LoadOffHeap_OptionalOpIndex(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base,
            table.base,
            OptionalOpIndex::new_OpIndex(
                AssemblerOpInterface_bed2::ChangeUint32ToUint64(
                    &raw mut (*Self::Asm(this))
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
                    ConstOrV_Word32_u32::new_Word32(index),
                )
                .base,
            ),
            0,
            MemoryRepresentation::Uint64(),
        ));
        let done = Assembler_GraphVisitor_83cf::NewBlock(Self::Asm(this));
        if tag_range.Size() == 1 {
            // The common and simple case: we expect a specific tag.
            let mut tag_bits = AssemblerOpInterface_bed2::Word64BitwiseAnd(
                &raw mut (*Self::Asm(this))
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
                ConstOrV_Word64_usize::new_Word64(pointer),
                ConstOrV_Word64_usize::new(kExternalPointerTagMask),
            );
            tag_bits = AssemblerOpInterface_bed2::Word64ShiftRightLogical(
                &raw mut (*Self::Asm(this))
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
                ConstOrV_Word64_usize::new_Word64(tag_bits),
                ConstOrV_Word32_u32::new(kExternalPointerTagShift as u32),
            );
            let tag = AssemblerOpInterface_bed2::TruncateWord64ToWord32(
                &raw mut (*Self::Asm(this))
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
                ConstOrV_Word64_usize::new_Word64(tag_bits),
            );
            AssemblerOpInterface_bed2::GotoIf(
                &raw mut (*Self::Asm(this))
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
                AssemblerOpInterface_bed2::Word32Equal(
                    &raw mut (*Self::Asm(this))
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
                    ConstOrV_Word32_u32::new_Word32(tag),
                    ConstOrV_Word32_u32::new(tag_range.first as u32),
                ),
                done,
                branch_hint::kTrue,
            );
            AssemblerOpInterface_bed2::Unreachable(
                &raw mut (*Self::Asm(this))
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
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        Assembler_GraphVisitor_83cf::BindReachable(Self::Asm(this), done);
        AssemblerOpInterface_bed2::Word64BitwiseAnd(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base,
            ConstOrV_Word64_usize::new_Word64(pointer),
            ConstOrV_Word64_usize::new(kExternalPointerPayloadMask),
        )
    }
}

impl MemoryOptimizationReducer_9a00 {
    #[inline]
    pub unsafe fn ReduceMajorGCForCompilerTesting(this: *mut Self) -> V_None_ {
        AssemblerOpInterface_2bb6::CallRuntime_MajorGCForCompilerTesting(
            &raw mut (*Self::Asm(this))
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
            AssemblerOpInterface_2bb6::NoContextConstant(
                &raw mut (*Self::Asm(this))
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
            ),
            &CallDescriptorBuilder_NoArguments { _empty: 0 },
        );
        V_None_::Invalid()
    }
}

impl MemoryOptimizationReducer_4f0d {
    #[inline]
    pub unsafe fn ReduceMajorGCForCompilerTesting(this: *mut Self) -> V_None_ {
        AssemblerOpInterface_25c3::CallRuntime_MajorGCForCompilerTesting(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
            AssemblerOpInterface_25c3::NoContextConstant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
            ),
            &CallDescriptorBuilder_NoArguments { _empty: 0 },
        );
        V_None_::Invalid()
    }
}

impl MemoryOptimizationReducer_7f5c {
    #[inline]
    pub unsafe fn ReduceMajorGCForCompilerTesting(this: *mut Self) -> V_None_ {
        AssemblerOpInterface_bed2::CallRuntime_MajorGCForCompilerTesting(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base,
            AssemblerOpInterface_bed2::NoContextConstant(
                &raw mut (*Self::Asm(this))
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
            ),
            &CallDescriptorBuilder_NoArguments { _empty: 0 },
        );
        V_None_::Invalid()
    }
}

impl MemoryOptimizationReducer_9a00 {
    #[inline]
    pub unsafe fn top(this: *mut Self, type_: AllocationType) -> Variable {
        if !(*(&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0).offset(type_ as isize))
            .base
            .base
            .base
            .base
            .base
            .has_value()
        {
            __Cr_optional_Variable_574c0::emplace_Variable_0(
                (&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0).offset(type_ as isize),
                &mut VariableReducer_60fb::NewLoopInvariantVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_98b2.base.base,
                    RegisterRepresentation::WordPtr().base,
                ),
            );
        }
        *__Cr_optional_Variable_574c0::value(
            (&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0).offset(type_ as isize),
        )
    }
}

impl MemoryOptimizationReducer_4f0d {
    #[inline]
    pub unsafe fn top(this: *mut Self, type_: AllocationType) -> Variable {
        if !(*(&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0).offset(type_ as isize))
            .base
            .base
            .base
            .base
            .base
            .has_value()
        {
            __Cr_optional_Variable_574c0::emplace_Variable_0(
                (&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0).offset(type_ as isize),
                &mut VariableReducer_506b::NewLoopInvariantVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base,
                    RegisterRepresentation::WordPtr().base,
                ),
            );
        }
        *__Cr_optional_Variable_574c0::value(
            (&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0).offset(type_ as isize),
        )
    }
}

impl MemoryOptimizationReducer_7f5c {
    #[inline]
    pub unsafe fn top(this: *mut Self, type_: AllocationType) -> Variable {
        if !(*(&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0).offset(type_ as isize))
            .base
            .base
            .base
            .base
            .base
            .has_value()
        {
            __Cr_optional_Variable_574c0::emplace_Variable_0(
                (&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0).offset(type_ as isize),
                &mut VariableReducer_5b8f::NewLoopInvariantVariable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base,
                    RegisterRepresentation::WordPtr().base,
                ),
            );
        }
        *__Cr_optional_Variable_574c0::value(
            (&raw mut (*this).top_ as *mut __Cr_optional_Variable_574c0).offset(type_ as isize),
        )
    }
}

impl MemoryOptimizationReducer_9a00 {
    #[inline]
    pub unsafe fn AllocateBuiltinDescriptor(this: *mut Self) -> *const TSCallDescriptor {
        if (*this).allocate_builtin_descriptor_.is_null() {
            (*this).allocate_builtin_descriptor_ = CreateAllocateBuiltinDescriptor(
                Assembler_GraphVisitor_0103::graph_zone(Self::Asm(this)),
                (*this).isolate_,
            );
        }
        (*this).allocate_builtin_descriptor_
    }
}

impl MemoryOptimizationReducer_4f0d {
    #[inline]
    pub unsafe fn AllocateBuiltinDescriptor(this: *mut Self) -> *const TSCallDescriptor {
        if (*this).allocate_builtin_descriptor_.is_null() {
            (*this).allocate_builtin_descriptor_ = CreateAllocateBuiltinDescriptor(
                Assembler_GraphVisitor_1865::graph_zone(Self::Asm(this)),
                (*this).isolate_,
            );
        }
        (*this).allocate_builtin_descriptor_
    }
}

impl MemoryOptimizationReducer_7f5c {
    #[inline]
    pub unsafe fn AllocateBuiltinDescriptor(this: *mut Self) -> *const TSCallDescriptor {
        if (*this).allocate_builtin_descriptor_.is_null() {
            (*this).allocate_builtin_descriptor_ = CreateAllocateBuiltinDescriptor(
                Assembler_GraphVisitor_83cf::graph_zone(Self::Asm(this)),
                (*this).isolate_,
            );
        }
        (*this).allocate_builtin_descriptor_
    }
}

impl MemoryOptimizationReducer_9a00 {
    #[inline]
    pub unsafe fn AllocateWasmSharedBuiltinDescriptor(this: *mut Self) -> *const TSCallDescriptor {
        if (*this).allocate_wasm_shared_builtin_descriptor_.is_null() {
            (*this).allocate_wasm_shared_builtin_descriptor_ = CreateAllocateWasmSharedBuiltinDescriptor(
                Assembler_GraphVisitor_0103::graph_zone(Self::Asm(this)),
                (*this).isolate_,
            );
        }
        (*this).allocate_wasm_shared_builtin_descriptor_
    }
}

impl MemoryOptimizationReducer_4f0d {
    #[inline]
    pub unsafe fn AllocateWasmSharedBuiltinDescriptor(this: *mut Self) -> *const TSCallDescriptor {
        if (*this).allocate_wasm_shared_builtin_descriptor_.is_null() {
            (*this).allocate_wasm_shared_builtin_descriptor_ = CreateAllocateWasmSharedBuiltinDescriptor(
                Assembler_GraphVisitor_1865::graph_zone(Self::Asm(this)),
                (*this).isolate_,
            );
        }
        (*this).allocate_wasm_shared_builtin_descriptor_
    }
}

impl MemoryOptimizationReducer_7f5c {
    #[inline]
    pub unsafe fn AllocateWasmSharedBuiltinDescriptor(this: *mut Self) -> *const TSCallDescriptor {
        if (*this).allocate_wasm_shared_builtin_descriptor_.is_null() {
            (*this).allocate_wasm_shared_builtin_descriptor_ = CreateAllocateWasmSharedBuiltinDescriptor(
                Assembler_GraphVisitor_83cf::graph_zone(Self::Asm(this)),
                (*this).isolate_,
            );
        }
        (*this).allocate_wasm_shared_builtin_descriptor_
    }
}

impl MemoryOptimizationReducer_9a00 {
    #[inline]
    pub unsafe fn SetLastYoungAllocation(this: *mut Self, type_: AllocationType, obj: V_Word64) {
        let last_value: V_Word64 = if type_ == allocation_type::kYoung {
            obj
        } else {
            AssemblerOpInterface_2bb6::IntPtrConstant(
                &raw mut (*Self::Asm(this))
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
        AssemblerOpInterface_2bb6::StoreOffHeap(
            &raw mut (*Self::Asm(this))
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
            AssemblerOpInterface_2bb6::IsolateField(
                &raw mut (*Self::Asm(this))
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
                isolate_field_id::kLastYoungAllocation,
            ),
            last_value.base,
            MemoryRepresentation::UintPtr(),
            0,
        );
    }
}

impl MemoryOptimizationReducer_4f0d {
    #[inline]
    pub unsafe fn SetLastYoungAllocation(this: *mut Self, type_: AllocationType, obj: V_Word64) {
        let last_value: V_Word64 = if type_ == allocation_type::kYoung {
            obj
        } else {
            AssemblerOpInterface_25c3::IntPtrConstant(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                0,
            )
        };
        AssemblerOpInterface_25c3::StoreOffHeap(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
            AssemblerOpInterface_25c3::IsolateField(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
                isolate_field_id::kLastYoungAllocation,
            ),
            last_value.base,
            MemoryRepresentation::UintPtr(),
            0,
        );
    }
}

impl MemoryOptimizationReducer_7f5c {
    #[inline]
    pub unsafe fn SetLastYoungAllocation(this: *mut Self, type_: AllocationType, obj: V_Word64) {
        let last_value: V_Word64 = if type_ == allocation_type::kYoung {
            obj
        } else {
            AssemblerOpInterface_bed2::IntPtrConstant(
                &raw mut (*Self::Asm(this))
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
        AssemblerOpInterface_bed2::StoreOffHeap(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base,
            AssemblerOpInterface_bed2::IsolateField(
                &raw mut (*Self::Asm(this))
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
                isolate_field_id::kLastYoungAllocation,
            ),
            last_value.base,
            MemoryRepresentation::UintPtr(),
            0,
        );
    }
}

impl MemoryOptimizationReducer_9a00 {
    #[inline]
    pub unsafe fn GetLimitAddress(this: *mut Self, type_: AllocationType) -> V_Word64 {
        V_Word64::new_OpIndex(AssemblerOpInterface_2bb6::IsolateField(
            &raw mut (*Self::Asm(this))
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
        ))
    }
}

impl MemoryOptimizationReducer_4f0d {
    #[inline]
    pub unsafe fn GetLimitAddress(this: *mut Self, type_: AllocationType) -> V_Word64 {
        V_Word64::new_OpIndex(AssemblerOpInterface_25c3::IsolateField(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_6ac1.base.base.base.base.base.base.base.base.base,
            if type_ == allocation_type::kYoung {
                isolate_field_id::kNewAllocationInfoLimit
            } else {
                isolate_field_id::kOldAllocationInfoLimit
            },
        ))
    }
}

impl MemoryOptimizationReducer_7f5c {
    #[inline]
    pub unsafe fn GetLimitAddress(this: *mut Self, type_: AllocationType) -> V_Word64 {
        V_Word64::new_OpIndex(AssemblerOpInterface_bed2::IsolateField(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_32bb.base.base.base.base.base.base.base.base.base.base.base,
            if type_ == allocation_type::kYoung {
                isolate_field_id::kNewAllocationInfoLimit
            } else {
                isolate_field_id::kOldAllocationInfoLimit
            },
        ))
    }
}
