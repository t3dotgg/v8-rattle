// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/late-escape-analysis-reducer.cc, src/compiler/turboshaft/late-escape-analysis-reducer.h

use crate::src::compiler::turboshaft::assembler::{
    Assembler_GraphVisitor_0103, Assembler_GraphVisitor_83cf, Assembler_GraphVisitor_ba3d,
};
use crate::src::compiler::turboshaft::graph::{Graph, Graph_OperationIterator_Operation_Graph};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer_50fd, MachineOptimizationReducer_d5a1,
};
use crate::src::compiler::turboshaft::memory_optimization_reducer::{
    MemoryOptimizationReducer_7f5c, MemoryOptimizationReducer_9a00,
};
use crate::src::compiler::turboshaft::operations::{Operation, ShouldSkipOperation, StoreOp};
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::copies::base::iterator::iterator_range_2d0e;
use crate::src::copies::lib::__utility::pair::{
    __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_aed10,
    __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_5fadd,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_7ff4;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_iterator_ref_iterator_ref_b3840, raw_hash_set_fec1, raw_hash_set_fec1_iterator,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashMap_OpIndex_3844, ZoneVector_OpIndex};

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
        let it: *mut raw_hash_set_fec1_iterator =
            __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_aed10(&raw mut parts);
        let new_entry: *mut bool = __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_5fadd(&raw mut parts);
        let uses: *mut ZoneVector_OpIndex = &raw mut (*raw_hash_set_fec1_iterator::op_arrow(it)).second;
        if *new_entry {
            ZoneVector_OpIndex::reserve(
                uses,
                (*Graph::Get((*this).graph_, alloc_)).saturated_use_count.GetMaybeSaturated() as usize,
            );
        }
        ZoneVector_OpIndex::internal_push_back_OpIndex_ref_57b10(uses, &raw const use_);
    }

    // Collects the Allocate Operations and their uses.
    pub unsafe fn CollectUsesAndAllocations(this: *mut Self) {
        let range_1 = Graph::AllOperations((*this).graph_);
        let mut begin_1 = iterator_range_2d0e::begin(&raw const range_1);
        let end_1 = iterator_range_2d0e::end(&raw const range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let op: *mut Operation = Graph_OperationIterator_Operation_Graph::op_deref(&raw mut begin_1);
                if ShouldSkipOperation(op) {
                    break 'next;
                }
                let op_index = Graph::Index((*this).graph_, op);
                let range_2 = Operation::inputs(op);
                for input in rt::values(range_2.begin(), range_2.end()) {
                    if Operation::Is_AllocateOp(Graph::Get((*this).graph_, input)) {
                        Self::RecordAllocateUse(this, input, op_index);
                    }
                }
                if Operation::Is_AllocateOp(op) {
                    ZoneVector_OpIndex::internal_push_back_OpIndex_ref_57b10(
                        &raw mut (*this).allocs_,
                        &raw const op_index,
                    );
                }
            }
            Graph_OperationIterator_Operation_Graph::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn FindRemovableAllocations(this: *mut Self) {
        while !ZoneVector_OpIndex::empty(&raw const (*this).allocs_) {
            let current_alloc = *ZoneVector_OpIndex::back(&raw mut (*this).allocs_);
            ZoneVector_OpIndex::pop_back(&raw mut (*this).allocs_);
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
        if container_internal_op_eq_iterator_ref_iterator_ref_b3840(
            &raw_hash_set_fec1::find_OpIndex(&raw mut (*this).alloc_uses_.base.base.base, &raw const alloc_),
            &raw_hash_set_fec1::end(&raw mut (*this).alloc_uses_.base.base.base),
        ) {
            return false;
        }
        let range_1: *mut ZoneVector_OpIndex =
            raw_hash_map_7ff4::at_OpIndex_8bc1(&raw mut (*this).alloc_uses_.base.base, &raw const alloc_);
        for use_ in rt::values(ZoneVector_OpIndex::begin(range_1), ZoneVector_OpIndex::end(range_1)) {
            if Self::EscapesThroughUse(this, alloc_, use_) {
                return true;
            }
        }
        // We haven't found any non-store use
        false
    }

    // Returns true if {using_op_idx} is an operation that forces {alloc} to be
    // emitted.
    pub unsafe fn EscapesThroughUse(this: *mut Self, alloc_: OpIndex, using_op_idx: OpIndex) -> bool {
        if ShouldSkipOperation(Graph::Get((*this).graph_, alloc_)) {
            // {using_op_idx} is an Allocate itself, which has been removed.
            return false;
        }
        let op: *const Operation = Graph::Get((*this).graph_, using_op_idx);
        let store_op = Operation::TryCast_StoreOp_const(op);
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
        if container_internal_op_eq_iterator_ref_iterator_ref_b3840(
            &raw_hash_set_fec1::find_OpIndex(&raw mut (*this).alloc_uses_.base.base.base, &raw const alloc_),
            &raw_hash_set_fec1::end(&raw mut (*this).alloc_uses_.base.base.base),
        ) {
            return;
        }
        // The uses of {alloc} should also be skipped.
        let range_1: *mut ZoneVector_OpIndex =
            raw_hash_map_7ff4::at_OpIndex_8bc1(&raw mut (*this).alloc_uses_.base.base, &raw const alloc_);
        for use_ in rt::values(ZoneVector_OpIndex::begin(range_1), ZoneVector_OpIndex::end(range_1)) {
            let store: *const StoreOp = Operation::Cast_StoreOp(Graph::Get((*this).graph_, use_));
            if Operation::Is_AllocateOp(Graph::Get((*this).graph_, StoreOp::value(store))) {
                // This store was storing the result of an allocation. Because we now
                // removed this store, we might be able to remove the other allocation
                // as well.
                ZoneVector_OpIndex::internal_push_back_OpIndex_ref_4a945(
                    &raw mut (*this).allocs_,
                    &mut StoreOp::value(store),
                );
            }
            Graph::KillOperation((*this).graph_, use_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateEscapeAnalysisAnalyzer {
    pub graph_: *mut Graph,
    pub phase_zone_: *mut Zone,
    // {alloc_uses_} records all the uses of each AllocateOp.
    pub alloc_uses_: ZoneAbslFlatHashMap_OpIndex_3844,
    // {allocs_} is filled with all of the AllocateOp of the graph, and then
    // iterated upon to determine which allocations can be removed and which
    // cannot.
    pub allocs_: ZoneVector_OpIndex,
}

impl LateEscapeAnalysisAnalyzer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneAbslFlatHashMap_OpIndex_3844::dtor(&raw mut (*this).alloc_uses_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *mut Graph, zone: *mut Zone) {
        (*this).graph_ = graph;
        (*this).phase_zone_ = zone;
        ZoneAbslFlatHashMap_OpIndex_3844::ctor(&raw mut (*this).alloc_uses_, zone, 0);
        (*this).allocs_ = ZoneVector_OpIndex::new(zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateEscapeAnalysisReducer_fa49 {
    pub base: MachineOptimizationReducer_d5a1,
    pub analyzer_: LateEscapeAnalysisAnalyzer,
}

impl LateEscapeAnalysisReducer_fa49 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineOptimizationReducer_d5a1::ctor(this as *mut MachineOptimizationReducer_d5a1);
        LateEscapeAnalysisAnalyzer::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_ba3d::modifiable_input_graph(Self::Asm(this)),
            Assembler_GraphVisitor_ba3d::phase_zone(Self::Asm(this)),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateEscapeAnalysisAnalyzer::dtor(&raw mut (*this).analyzer_);
        MachineOptimizationReducer_d5a1::dtor(this as *mut MachineOptimizationReducer_d5a1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateEscapeAnalysisReducer_b439 {
    pub base: MachineOptimizationReducer_50fd,
    pub analyzer_: LateEscapeAnalysisAnalyzer,
}

impl LateEscapeAnalysisReducer_b439 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineOptimizationReducer_50fd::ctor(this as *mut MachineOptimizationReducer_50fd);
        LateEscapeAnalysisAnalyzer::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_0103::modifiable_input_graph(Self::Asm(this)),
            Assembler_GraphVisitor_0103::phase_zone(Self::Asm(this)),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateEscapeAnalysisAnalyzer::dtor(&raw mut (*this).analyzer_);
        MachineOptimizationReducer_50fd::dtor(this as *mut MachineOptimizationReducer_50fd);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateEscapeAnalysisReducer_3718 {
    pub base: MemoryOptimizationReducer_7f5c,
    pub analyzer_: LateEscapeAnalysisAnalyzer,
}

impl LateEscapeAnalysisReducer_3718 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemoryOptimizationReducer_7f5c::ctor(this as *mut MemoryOptimizationReducer_7f5c);
        LateEscapeAnalysisAnalyzer::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_83cf::modifiable_input_graph(Self::Asm(this)),
            Assembler_GraphVisitor_83cf::phase_zone(Self::Asm(this)),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LateEscapeAnalysisAnalyzer::dtor(&raw mut (*this).analyzer_);
        MemoryOptimizationReducer_7f5c::dtor(this as *mut MemoryOptimizationReducer_7f5c);
    }
}

impl LateEscapeAnalysisReducer_fa49 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_ba3d {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_ba3d
    }
}

impl LateEscapeAnalysisReducer_b439 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_0103 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_0103
    }
}

impl LateEscapeAnalysisReducer_3718 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_83cf {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_83cf
    }
}

impl LateEscapeAnalysisReducer_fa49 {
    #[inline]
    pub unsafe fn Analyze(this: *mut Self) { LateEscapeAnalysisAnalyzer::Run(&raw mut (*this).analyzer_); }
}

impl LateEscapeAnalysisReducer_b439 {
    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        LateEscapeAnalysisAnalyzer::Run(&raw mut (*this).analyzer_);
        MemoryOptimizationReducer_9a00::Analyze(this as *mut MemoryOptimizationReducer_9a00);
    }
}

impl LateEscapeAnalysisReducer_3718 {
    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        LateEscapeAnalysisAnalyzer::Run(&raw mut (*this).analyzer_);
        MemoryOptimizationReducer_7f5c::Analyze(this as *mut MemoryOptimizationReducer_7f5c);
    }
}
