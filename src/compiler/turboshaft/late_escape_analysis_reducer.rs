// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/late-escape-analysis-reducer.cc, src/compiler/turboshaft/late-escape-analysis-reducer.h

use crate::lib::functional::equal_to;
use crate::lib::utility::pair;
use crate::src::base::iterator::iterator_range;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer,
    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{
    BranchEliminationReducer, Construct, Destroy, PhaseZone,
};
use crate::src::compiler::turboshaft::copying_phase::{Analyze, ModifiableInputGraph};
use crate::src::compiler::turboshaft::graph::{Graph, OperationIterator};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{AllocateOp, Operation, OperationT, StoreOp, should_skip_operation};
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashMapOpIndexZoneVector, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorOpIndexFlatHashMapPolicyOpIndex, RawHashSetOpIndexZoneVector, eq,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

// LateEscapeAnalysis removes allocation that have no uses besides the stores
// initializing the object.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateEscapeAnalysisAnalyzer {
    pub graph: *mut Graph,
    pub phase_zone: *mut Zone,
    /// {alloc_uses} records all the uses of each AllocateOp.
    pub alloc_uses: ZoneAbslFlatHashMapOpIndexZoneVector,
    /// {allocs} is filled with all of the AllocateOp of the graph, and then
    /// iterated upon to determine which allocations can be removed and which
    /// cannot.
    pub allocs: ZoneVector<OpIndex>,
}

impl LateEscapeAnalysisAnalyzer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneAbslFlatHashMapOpIndexZoneVector::destroy(&raw mut (*this).alloc_uses);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, graph: *mut Graph, zone: *mut Zone) {
        (*this).graph = graph;
        (*this).phase_zone = zone;
        ZoneAbslFlatHashMapOpIndexZoneVector::construct(&raw mut (*this).alloc_uses, zone, 0);
        (*this).allocs = ZoneVector::<OpIndex>::new(zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateEscapeAnalysisReducer<Next> {
    pub base: Next,
    pub analyzer: LateEscapeAnalysisAnalyzer,
}

impl<Next: Copy> LateEscapeAnalysisReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(this: *mut Self)
    where
        Next: Construct<T, V, W, X, Y, Y, (), (), (), ()>,
        T: ModifiableInputGraph + PhaseZone,
    {
        <Next as Construct<T, V, W, X, Y, Y, (), (), (), ()>>::construct(this as *mut Next);
        LateEscapeAnalysisAnalyzer::construct(
            &raw mut (*this).analyzer,
            <T as ModifiableInputGraph>::modifiable_input_graph(Self::asm::<T>(this)),
            <T as PhaseZone>::phase_zone(Self::asm::<T>(this)),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: Destroy,
    {
        LateEscapeAnalysisAnalyzer::destroy(&raw mut (*this).analyzer);
        <Next as Destroy>::destroy(this as *mut Next);
    }

    #[inline]
    pub unsafe fn asm<T: Copy>(this: *mut Self) -> *mut T {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut T
    }

    #[inline]
    pub unsafe fn analyze<T: Copy>(this: *mut Self)
    where
        MemoryOptimizationReducer<T>: Analyze<()>,
    {
        LateEscapeAnalysisAnalyzer::run(&raw mut (*this).analyzer);
        <MemoryOptimizationReducer<T> as Analyze<()>>::analyze(this as *mut MemoryOptimizationReducer<T>);
    }
}

pub type LateEscapeAnalysisReducerValueNumberingReducer = LateEscapeAnalysisReducer<
    MachineOptimizationReducer<
        MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>,
    >,
>;

pub type LateEscapeAnalysisReducerGraphEmitter = LateEscapeAnalysisReducer<
    MemoryOptimizationReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
        >,
    >,
>;

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> Construct<T, U, V, W, X, Y, (), (), (), ()>
    for LateEscapeAnalysisReducer<Next>
where
    Next: Construct<T, V, W, X, Y, Y, (), (), (), ()>,
    T: ModifiableInputGraph + PhaseZone,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { LateEscapeAnalysisReducer::<Next>::construct::<T, U, V, W, X, Y>(this) }
}

impl<Next: Copy> Destroy for LateEscapeAnalysisReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LateEscapeAnalysisReducer::<Next>::destroy(this) }
}

impl
    LateEscapeAnalysisReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn analyze_stack_bottom(this: *mut Self) { LateEscapeAnalysisAnalyzer::run(&raw mut (*this).analyzer); }
}

rt::forward!(LateEscapeAnalysisReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>>> as Analyze<()>: analyze(this: *mut Self) = LateEscapeAnalysisReducer::<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>>>::analyze_stack_bottom);
rt::forward!(LateEscapeAnalysisReducerValueNumberingReducer as Analyze<()>: analyze(this: *mut Self) = Self::analyze::<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>);
rt::forward!(LateEscapeAnalysisReducerGraphEmitter as Analyze<()>: analyze(this: *mut Self) = Self::analyze::<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>>>);

impl LateEscapeAnalysisAnalyzer {
    pub unsafe fn run(this: *mut Self) {
        Self::collect_uses_and_allocations(this);
        Self::find_removable_allocations(this);
    }

    pub unsafe fn record_allocate_use(this: *mut Self, alloc_: OpIndex, use_: OpIndex) {
        let pair { first: it, second: new_entry } = raw_hash_map::<RawHashSetOpIndexZoneVector>::try_emplace_op_index(
            &raw mut (*this).alloc_uses.base.base,
            &raw const alloc_,
            &raw mut (*this).phase_zone,
        );
        let uses = &raw mut (*RawHashSetIteratorOpIndexFlatHashMapPolicyOpIndex::arrow(&raw const it)).second;
        if new_entry {
            ZoneVector::<OpIndex>::reserve(
                uses,
                (*Graph::get_mut((*this).graph, alloc_)).saturated_use_count.get_maybe_saturated() as usize,
            );
        }
        ZoneVector::<OpIndex>::push_back_copy(uses, &raw const use_);
    }

    /// Collects the Allocate Operations and their uses.
    pub unsafe fn collect_uses_and_allocations(this: *mut Self) {
        let range = Graph::all_operations_mut((*this).graph);
        let mut begin = iterator_range::<OperationIterator<*mut Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*mut Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            'next: {
                let op = OperationIterator::<*mut Graph>::deref(&raw mut begin);
                if should_skip_operation(op) {
                    break 'next;
                }
                let op_index = Graph::index((*this).graph, op);
                let range_2 = Operation::inputs(op);
                for input in rt::values(range_2.begin(), range_2.end()) {
                    if Operation::is::<{ OperationT::<AllocateOp>::OPCODE as u8 }>(Graph::get_mut((*this).graph, input))
                    {
                        Self::record_allocate_use(this, input, op_index);
                    }
                }
                if Operation::is::<{ OperationT::<AllocateOp>::OPCODE as u8 }>(op) {
                    ZoneVector::<OpIndex>::push_back_copy(&raw mut (*this).allocs, &raw const op_index);
                }
            }
            OperationIterator::<*mut Graph>::inc(&raw mut begin);
        }
    }

    pub unsafe fn find_removable_allocations(this: *mut Self) {
        while !ZoneVector::<OpIndex>::empty(&raw const (*this).allocs) {
            let current_alloc = *ZoneVector::<OpIndex>::back_mut(&raw mut (*this).allocs);
            ZoneVector::<OpIndex>::pop_back(&raw mut (*this).allocs);
            if should_skip_operation(Graph::get_mut((*this).graph, current_alloc)) {
                // We are re-visiting an allocation that we've actually already removed.
                continue;
            }
            if !Self::allocation_is_escaping(this, current_alloc) {
                Self::mark_to_remove(this, current_alloc);
            }
        }
    }

    pub unsafe fn allocation_is_escaping(this: *mut Self, alloc_: OpIndex) -> bool {
        if eq::<
            FlatHashMapPolicy<OpIndex, ZoneVector<OpIndex>>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            pair<OpIndex, ZoneVector<OpIndex>>,
            map_slot_type<OpIndex, ZoneVector<OpIndex>>,
        >(
            &RawHashSetOpIndexZoneVector::find_mut::<
                OpIndex,
                map_slot_type<OpIndex, ZoneVector<OpIndex>>,
                FlatHashMapPolicyBase,
            >(&raw mut (*this).alloc_uses.base.base.base, &raw const alloc_),
            &RawHashSetOpIndexZoneVector::end_mut::<map_slot_type<OpIndex, ZoneVector<OpIndex>>>(
                &raw mut (*this).alloc_uses.base.base.base,
            ),
        ) {
            return false;
        }
        let range = raw_hash_map::<RawHashSetOpIndexZoneVector>::at_mut::<
            OpIndex,
            ZoneVector<OpIndex>,
            RawHashSetIteratorOpIndexFlatHashMapPolicyOpIndex,
            FlatHashMapPolicyBase,
            (),
            (),
            OpIndex,
        >(&raw mut (*this).alloc_uses.base.base, &raw const alloc_);
        for use_ in rt::values(ZoneVector::<OpIndex>::begin_mut(range), ZoneVector::<OpIndex>::end_mut(range)) {
            if Self::escapes_through_use(this, alloc_, use_) {
                return true;
            }
        }
        // We haven't found any non-store use
        false
    }

    /// Returns true if {using_op_idx} is an operation that forces {alloc} to be
    /// emitted.
    pub unsafe fn escapes_through_use(this: *mut Self, alloc_: OpIndex, using_op_idx: OpIndex) -> bool {
        if should_skip_operation(Graph::get_mut((*this).graph, alloc_)) {
            // {using_op_idx} is an Allocate itself, which has been removed.
            return false;
        }
        let op = Graph::get_mut((*this).graph, using_op_idx) as *const Operation;
        let store_op = Operation::try_cast::<StoreOp, { OperationT::<StoreOp>::OPCODE as u8 }>(op);
        if !store_op.is_null() {
            // A StoreOp only makes {alloc} escape if it uses {alloc} as the {value} or
            // the {index}. Put otherwise, StoreOp makes {alloc} escape if it writes
            // {alloc}, but not if it writes **to** {alloc}.
            return StoreOp::value(store_op).eq(alloc_);
        }
        true
    }

    pub unsafe fn mark_to_remove(this: *mut Self, alloc_: OpIndex) {
        if should_skip_optimization_step() {
            return;
        }
        Graph::kill_operation((*this).graph, alloc_);
        if eq::<
            FlatHashMapPolicy<OpIndex, ZoneVector<OpIndex>>,
            Hash<OpIndex>,
            equal_to<OpIndex>,
            pair<OpIndex, ZoneVector<OpIndex>>,
            map_slot_type<OpIndex, ZoneVector<OpIndex>>,
        >(
            &RawHashSetOpIndexZoneVector::find_mut::<
                OpIndex,
                map_slot_type<OpIndex, ZoneVector<OpIndex>>,
                FlatHashMapPolicyBase,
            >(&raw mut (*this).alloc_uses.base.base.base, &raw const alloc_),
            &RawHashSetOpIndexZoneVector::end_mut::<map_slot_type<OpIndex, ZoneVector<OpIndex>>>(
                &raw mut (*this).alloc_uses.base.base.base,
            ),
        ) {
            return;
        }
        // The uses of {alloc} should also be skipped.
        let range = raw_hash_map::<RawHashSetOpIndexZoneVector>::at_mut::<
            OpIndex,
            ZoneVector<OpIndex>,
            RawHashSetIteratorOpIndexFlatHashMapPolicyOpIndex,
            FlatHashMapPolicyBase,
            (),
            (),
            OpIndex,
        >(&raw mut (*this).alloc_uses.base.base, &raw const alloc_);
        for use_ in rt::values(ZoneVector::<OpIndex>::begin_mut(range), ZoneVector::<OpIndex>::end_mut(range)) {
            let store = Operation::cast_mut::<StoreOp>(Graph::get_mut((*this).graph, use_)) as *const StoreOp;
            if Operation::is::<{ OperationT::<AllocateOp>::OPCODE as u8 }>(Graph::get_mut(
                (*this).graph,
                StoreOp::value(store),
            )) {
                // This store was storing the result of an allocation. Because we now
                // removed this store, we might be able to remove the other allocation
                // as well.
                ZoneVector::<OpIndex>::push_back(&raw mut (*this).allocs, &mut StoreOp::value(store));
            }
            Graph::kill_operation((*this).graph, use_);
        }
    }
}
