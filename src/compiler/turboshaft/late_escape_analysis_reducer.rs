// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/late-escape-analysis-reducer.cc, src/compiler/turboshaft/late-escape-analysis-reducer.h

use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair_const_OpIndex_ZoneVector_OpIndex};
use crate::src::base::iterator::iterator_range;
use crate::src::compiler::turboshaft::assembler::{
    Assembler_GraphVisitor_0103, Assembler_GraphVisitor_83cf, Assembler_GraphVisitor_ba3d, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::graph::{Graph, Graph_OperationIterator};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::memory_optimization_reducer::{
    MemoryOptimizationReducer_7f5c, MemoryOptimizationReducer_9a00,
};
use crate::src::compiler::turboshaft::operations::{AllocateOp, Operation, OperationT, ShouldSkipOperation, StoreOp};
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_22df;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashMap_OpIndex_3844, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type_OpIndex_ZoneVector_OpIndex;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_7ff4;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_iterator_ref_iterator_ref_929b3, raw_hash_set_fec1, raw_hash_set_fec1_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

impl LateEscapeAnalysisAnalyzer {
    pub unsafe fn Run(this: *mut Self) {
        Self::CollectUsesAndAllocations(this);
        Self::FindRemovableAllocations(this);
    }

    pub unsafe fn RecordAllocateUse(this: *mut Self, alloc_: OpIndex, use_: OpIndex) {
        let mut parts = raw_hash_map_7ff4::try_emplace_OpIndex_0_Zone_ptr_ref_0(
            &raw mut (*this).alloc_uses_.base.base,
            &raw const alloc_,
            &raw mut (*this).phase_zone_,
        );
        let it = __Cr_get_T_610_8d36b::<raw_hash_set_fec1_iterator, bool>(&raw mut parts);
        let new_entry = __Cr_get_T_610_04e97::<raw_hash_set_fec1_iterator, bool>(&raw mut parts);
        let uses = &raw mut (*raw_hash_set_fec1_iterator::op_arrow(it)).second;
        if *new_entry {
            ZoneVector::<OpIndex>::internal_reserve_usize_5e1d3(
                uses,
                (*Graph::Get((*this).graph_, alloc_)).saturated_use_count.GetMaybeSaturated() as usize,
            );
        }
        ZoneVector::<OpIndex>::internal_push_back_T_8c5cf(uses, &raw const use_);
    }

    /// Collects the Allocate Operations and their uses.
    pub unsafe fn CollectUsesAndAllocations(this: *mut Self) {
        let range_1 = Graph::AllOperations((*this).graph_);
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*mut Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*mut Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let op = Graph_OperationIterator::<*mut Graph>::turboshaft_op_deref_5b53e(&raw mut begin_1);
                if ShouldSkipOperation(op) {
                    break 'next;
                }
                let op_index = Graph::Index((*this).graph_, op);
                let range_2 = Operation::inputs(op);
                for input in rt::values(range_2.begin(), range_2.end()) {
                    if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<AllocateOp>::turboshaft_opcode_34417 }>(
                        Graph::Get((*this).graph_, input),
                    ) {
                        Self::RecordAllocateUse(this, input, op_index);
                    }
                }
                if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<AllocateOp>::turboshaft_opcode_34417 }>(
                    op,
                ) {
                    ZoneVector::<OpIndex>::internal_push_back_T_8c5cf(&raw mut (*this).allocs_, &raw const op_index);
                }
            }
            Graph_OperationIterator::<*mut Graph>::turboshaft_op_inc_42595(&raw mut begin_1);
        }
    }

    pub unsafe fn FindRemovableAllocations(this: *mut Self) {
        while !ZoneVector::<OpIndex>::empty(&raw const (*this).allocs_) {
            let current_alloc = *ZoneVector::<OpIndex>::back(&raw mut (*this).allocs_);
            ZoneVector::<OpIndex>::internal_pop_back_25ff7(&raw mut (*this).allocs_);
            if ShouldSkipOperation(Graph::Get((*this).graph_, current_alloc)) {
                // We are re-visiting an allocation that we've actually already removed.
                continue;
            }
            if !Self::AllocationIsEscaping(this, current_alloc) {
                Self::MarkToRemove(this, current_alloc);
            }
        }
    }

    pub unsafe fn AllocationIsEscaping(this: *mut Self, alloc_: OpIndex) -> bool {
        if container_internal_op_eq_iterator_ref_iterator_ref_929b3::<
            FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex,
            Hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
            pair_const_OpIndex_ZoneVector_OpIndex,
            map_slot_type_OpIndex_ZoneVector_OpIndex,
        >(
            &raw_hash_set_fec1::find_OpIndex_ref_3509(&raw mut (*this).alloc_uses_.base.base.base, &raw const alloc_),
            &raw_hash_set_fec1::end::<map_slot_type_OpIndex_ZoneVector_OpIndex>(
                &raw mut (*this).alloc_uses_.base.base.base,
            ),
        ) {
            return false;
        }
        let range_1 = raw_hash_map_7ff4::at_OpIndex_8bc1(&raw mut (*this).alloc_uses_.base.base, &raw const alloc_);
        for use_ in rt::values(ZoneVector::<OpIndex>::begin(range_1), ZoneVector::<OpIndex>::end(range_1)) {
            if Self::EscapesThroughUse(this, alloc_, use_) {
                return true;
            }
        }
        // We haven't found any non-store use
        false
    }

    /// Returns true if {using_op_idx} is an operation that forces {alloc} to be
    /// emitted.
    pub unsafe fn EscapesThroughUse(this: *mut Self, alloc_: OpIndex, using_op_idx: OpIndex) -> bool {
        if ShouldSkipOperation(Graph::Get((*this).graph_, alloc_)) {
            // {using_op_idx} is an Allocate itself, which has been removed.
            return false;
        }
        let op = Graph::Get((*this).graph_, using_op_idx) as *const Operation;
        let store_op = Operation::turboshaft_TryCast_const_1024_c504d::<
            StoreOp,
            { OperationT::<StoreOp>::turboshaft_opcode_41cbd },
        >(op);
        if !store_op.is_null() {
            // A StoreOp only makes {alloc} escape if it uses {alloc} as the {value} or
            // the {index}. Put otherwise, StoreOp makes {alloc} escape if it writes
            // {alloc}, but not if it writes **to** {alloc}.
            return StoreOp::value(store_op).op_eq(alloc_);
        }
        true
    }

    pub unsafe fn MarkToRemove(this: *mut Self, alloc_: OpIndex) {
        if ShouldSkipOptimizationStep() {
            return;
        }
        Graph::KillOperation((*this).graph_, alloc_);
        if container_internal_op_eq_iterator_ref_iterator_ref_929b3::<
            FlatHashMapPolicy_OpIndex_ZoneVector_OpIndex,
            Hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
            pair_const_OpIndex_ZoneVector_OpIndex,
            map_slot_type_OpIndex_ZoneVector_OpIndex,
        >(
            &raw_hash_set_fec1::find_OpIndex_ref_3509(&raw mut (*this).alloc_uses_.base.base.base, &raw const alloc_),
            &raw_hash_set_fec1::end::<map_slot_type_OpIndex_ZoneVector_OpIndex>(
                &raw mut (*this).alloc_uses_.base.base.base,
            ),
        ) {
            return;
        }
        // The uses of {alloc} should also be skipped.
        let range_1 = raw_hash_map_7ff4::at_OpIndex_8bc1(&raw mut (*this).alloc_uses_.base.base, &raw const alloc_);
        for use_ in rt::values(ZoneVector::<OpIndex>::begin(range_1), ZoneVector::<OpIndex>::end(range_1)) {
            let store = Operation::Cast::<StoreOp>(Graph::Get((*this).graph_, use_)) as *const StoreOp;
            if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<AllocateOp>::turboshaft_opcode_34417 }>(
                Graph::Get((*this).graph_, StoreOp::value(store)),
            ) {
                // This store was storing the result of an allocation. Because we now
                // removed this store, we might be able to remove the other allocation
                // as well.
                ZoneVector::<OpIndex>::internal_push_back_T_ed28d(&raw mut (*this).allocs_, &mut StoreOp::value(store));
            }
            Graph::KillOperation((*this).graph_, use_);
        }
    }
}

// LateEscapeAnalysis removes allocation that have no uses besides the stores
// initializing the object.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateEscapeAnalysisAnalyzer {
    pub graph_: *mut Graph,
    pub phase_zone_: *mut Zone,
    /// {alloc_uses_} records all the uses of each AllocateOp.
    pub alloc_uses_: ZoneAbslFlatHashMap_OpIndex_3844,
    /// {allocs_} is filled with all of the AllocateOp of the graph, and then
    /// iterated upon to determine which allocations can be removed and which
    /// cannot.
    pub allocs_: ZoneVector<OpIndex>,
}

impl LateEscapeAnalysisAnalyzer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashMap_OpIndex_3844::internal_dtor_5cb3d(&raw mut (*this).alloc_uses_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *mut Graph, zone: *mut Zone) {
        (*this).graph_ = graph;
        (*this).phase_zone_ = zone;
        ZoneAbslFlatHashMap_OpIndex_3844::internal_ctor_Zone_ptr_usize_47bec(&raw mut (*this).alloc_uses_, zone, 0);
        (*this).allocs_ = ZoneVector::<OpIndex>::new(zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateEscapeAnalysisReducer<Next> {
    pub base: Next,
    pub analyzer_: LateEscapeAnalysisAnalyzer,
}

pub type LateEscapeAnalysisReducer_fa49 =
    LateEscapeAnalysisReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_22df>>>;

impl LateEscapeAnalysisReducer_fa49 {
    #[inline]
    pub unsafe fn turboshaft_ctor_50cdb(this: *mut Self) {
        MachineOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer_22df>>::turboshaft_ctor_41056(
            this as *mut MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_22df>>,
        );
        LateEscapeAnalysisAnalyzer::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_ba3d::modifiable_input_graph(Self::Asm::<Assembler_GraphVisitor_ba3d>(this)),
            Assembler_GraphVisitor_ba3d::phase_zone(Self::Asm::<Assembler_GraphVisitor_ba3d>(this)),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_05866(this: *mut Self) {
        LateEscapeAnalysisAnalyzer::dtor(&raw mut (*this).analyzer_);
        MachineOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer_22df>>::turboshaft_dtor_117d3(
            this as *mut MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_22df>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Analyze_ff3be(this: *mut Self) {
        LateEscapeAnalysisAnalyzer::Run(&raw mut (*this).analyzer_);
    }
}

impl LateEscapeAnalysisReducer<MachineOptimizationReducer<MemoryOptimizationReducer_9a00>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_47fe9(this: *mut Self) {
        MachineOptimizationReducer::<MemoryOptimizationReducer_9a00>::turboshaft_ctor_ba806(
            this as *mut MachineOptimizationReducer<MemoryOptimizationReducer_9a00>,
        );
        LateEscapeAnalysisAnalyzer::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_0103::modifiable_input_graph(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
            Assembler_GraphVisitor_0103::phase_zone(Self::Asm::<Assembler_GraphVisitor_0103>(this)),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_518b2(this: *mut Self) {
        LateEscapeAnalysisAnalyzer::dtor(&raw mut (*this).analyzer_);
        MachineOptimizationReducer::<MemoryOptimizationReducer_9a00>::turboshaft_dtor_becff(
            this as *mut MachineOptimizationReducer<MemoryOptimizationReducer_9a00>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_Analyze_da435(this: *mut Self) {
        LateEscapeAnalysisAnalyzer::Run(&raw mut (*this).analyzer_);
        MemoryOptimizationReducer_9a00::turboshaft_Analyze_54fd6(this as *mut MemoryOptimizationReducer_9a00);
    }
}

impl LateEscapeAnalysisReducer<MemoryOptimizationReducer_7f5c> {
    #[inline]
    pub unsafe fn turboshaft_ctor_ffc30(this: *mut Self) {
        MemoryOptimizationReducer_7f5c::turboshaft_ctor_51ba6(this as *mut MemoryOptimizationReducer_7f5c);
        LateEscapeAnalysisAnalyzer::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_83cf::modifiable_input_graph(Self::Asm::<Assembler_GraphVisitor_83cf>(this)),
            Assembler_GraphVisitor_83cf::phase_zone(Self::Asm::<Assembler_GraphVisitor_83cf>(this)),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_63a6a(this: *mut Self) {
        LateEscapeAnalysisAnalyzer::dtor(&raw mut (*this).analyzer_);
        MemoryOptimizationReducer_7f5c::turboshaft_dtor_149b0(this as *mut MemoryOptimizationReducer_7f5c);
    }

    #[inline]
    pub unsafe fn turboshaft_Analyze_2dd24(this: *mut Self) {
        LateEscapeAnalysisAnalyzer::Run(&raw mut (*this).analyzer_);
        MemoryOptimizationReducer_7f5c::turboshaft_Analyze_967b8(this as *mut MemoryOptimizationReducer_7f5c);
    }
}

impl<Next: Copy> LateEscapeAnalysisReducer<Next> {
    #[inline]
    pub unsafe fn Asm<T: Copy>(this: *mut Self) -> *mut T { (this as *mut u8).sub(32) as *mut T }
}
