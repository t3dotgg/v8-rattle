// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/late-escape-analysis-reducer.cc, src/compiler/turboshaft/late-escape-analysis-reducer.h

use crate::lib::utility::pair;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerIfElseCascadeToSwitchReducer, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerLateEscapeAnalysisReducerValueNumberingReducer, AssemblerOpInterfaceIfElseCascadeToSwitchReducer,
    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{AllocateOp, OperationT, StoreOp, should_skip_operation};
use crate::src::compiler::turboshaft::required_optimization_reducer::Construct_6;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashMapOpIndexZoneVector, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorOpIndexFlatHashMapPolicyOpIndex, RawHashSetOpIndexZoneVector, eq,
};
use rt::{Place as _, Ptr, Text as _};

// LateEscapeAnalysis removes allocation that have no uses besides the stores
// initializing the object.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateEscapeAnalysisAnalyzer {
    pub graph: Ptr<Graph>,
    pub phase_zone: Ptr<Zone>,
    /// {alloc_uses} records all the uses of each AllocateOp.
    pub alloc_uses: ZoneAbslFlatHashMapOpIndexZoneVector,
    /// {allocs} is filled with all of the AllocateOp of the graph, and then
    /// iterated upon to determine which allocations can be removed and which
    /// cannot.
    pub allocs: ZoneVector<OpIndex>,
}

impl LateEscapeAnalysisAnalyzer {
    #[inline]
    pub unsafe fn destroy(&self) { self.alloc_uses.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, graph: Ptr<Graph>, zone: Ptr<Zone>) {
        self.m().graph = graph;
        self.m().phase_zone = zone;
        self.alloc_uses.construct(zone, 0);
        self.m().allocs = ZoneVector::<OpIndex>::new(zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LateEscapeAnalysisReducer<Next> {
    pub base: Next,
    pub analyzer: LateEscapeAnalysisAnalyzer,
}

rt::derives!([Next: Copy] LateEscapeAnalysisReducer<Next>, base: Next);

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
    pub unsafe fn construct(&self) {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >,
        >::construct(self);
        self.analyzer.construct(
            self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>().modifiable_input_graph(),
            self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>().phase_zone(),
        );
    }

    #[inline]
    pub unsafe fn analyze_stack_bottom(&self) { self.analyzer.run(); }
}

impl<T: Copy> LateEscapeAnalysisReducer<MachineOptimizationReducer<T>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        MachineOptimizationReducer<T>: Destroy,
    {
        self.analyzer.destroy();
        <MachineOptimizationReducer<T> as Destroy>::destroy(self);
    }
}

pub type LateEscapeAnalysisReducerValueNumberingReducer = LateEscapeAnalysisReducer<
    MachineOptimizationReducer<
        MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>,
    >,
>;

impl LateEscapeAnalysisReducerValueNumberingReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        MachineOptimizationReducer::<
            MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>,
        >::construct(self);
        self.analyzer.construct(
            self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().modifiable_input_graph(),
            self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().phase_zone(),
        );
    }
}

pub type LateEscapeAnalysisReducerGraphEmitter = LateEscapeAnalysisReducer<
    MemoryOptimizationReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
        >,
    >,
>;

impl LateEscapeAnalysisReducerGraphEmitter {
    #[inline]
    pub unsafe fn construct(&self) {
        MemoryOptimizationReducer::<
            MachineOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
            >,
        >::construct(self);
        self.analyzer.construct(
            self.asm::<AssemblerIfElseCascadeToSwitchReducer>().modifiable_input_graph(),
            self.asm::<AssemblerIfElseCascadeToSwitchReducer>().phase_zone(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.analyzer.destroy();
        MemoryOptimizationReducer::<
            MachineOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
            >,
        >::destroy(self);
    }
}

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

rt::forward!(LateEscapeAnalysisReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>>> as Construct_6: construct(&self) = Self::construct);
rt::forward!(LateEscapeAnalysisReducerValueNumberingReducer as Construct_6: construct(&self) = Self::construct);

impl<Next: Copy> LateEscapeAnalysisReducer<Next> {
    #[inline]
    pub unsafe fn asm<T: Copy>(&self) -> Ptr<T> { self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast() }

    #[inline]
    pub unsafe fn analyze<T: Copy>(&self)
    where
        MemoryOptimizationReducer<T>: Analyze,
    {
        self.analyzer.run();
        <MemoryOptimizationReducer<T> as Analyze>::analyze(&self.p().cast::<MemoryOptimizationReducer<T>>());
    }
}

pub trait Analyze: Sized {
    unsafe fn analyze(&self);
}

impl LateEscapeAnalysisAnalyzer {
    pub unsafe fn run(&self) {
        self.collect_uses_and_allocations();
        self.find_removable_allocations();
    }

    pub unsafe fn record_allocate_use(&self, alloc_: OpIndex, use_: OpIndex) {
        let pair { first: it, second: new_entry } = raw_hash_map::<RawHashSetOpIndexZoneVector>::try_emplace_4::<
            OpIndex,
            Ptr<Zone>,
            RawHashSetIteratorOpIndexFlatHashMapPolicyOpIndex,
            Ptr<Ptr<Zone>>,
            (),
        >(&self.alloc_uses, alloc_.p(), self.phase_zone.p());
        let uses = it.arrow().second.p();
        if new_entry {
            uses.reserve(self.graph.get_mut(alloc_).saturated_use_count.get_maybe_saturated() as usize);
        }
        uses.push_back_copy(use_.p());
    }

    /// Collects the Allocate Operations and their uses.
    pub unsafe fn collect_uses_and_allocations(&self) {
        let range = self.graph.all_operations_mut();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let op = begin.deref();
                if should_skip_operation(op) {
                    break 'next;
                }
                let op_index = self.graph.index(op);
                let range_2 = op.inputs();
                for input in rt::values(range_2.begin(), range_2.end()) {
                    if self.graph.get_mut(input).is::<{ OperationT::<AllocateOp>::OPCODE as u8 }>() {
                        self.record_allocate_use(input, op_index);
                    }
                }
                if op.is::<{ OperationT::<AllocateOp>::OPCODE as u8 }>() {
                    self.allocs.push_back_copy(op_index.p());
                }
            }
            begin.inc();
        }
    }

    pub unsafe fn find_removable_allocations(&self) {
        while !self.allocs.empty() {
            let current_alloc = *self.allocs.back_mut();
            self.allocs.pop_back();
            if should_skip_operation(self.graph.get_mut(current_alloc)) {
                // We are re-visiting an allocation that we've actually already removed.
                continue;
            }
            if !self.allocation_is_escaping(current_alloc) {
                self.mark_to_remove(current_alloc);
            }
        }
    }

    pub unsafe fn allocation_is_escaping(&self, alloc_: OpIndex) -> bool {
        if eq(
            Ptr::to(&mut RawHashSetOpIndexZoneVector::find_mut::<
                OpIndex,
                map_slot_type<OpIndex, ZoneVector<OpIndex>>,
                (),
            >(&self.alloc_uses, alloc_.p())),
            Ptr::to(&mut RawHashSetOpIndexZoneVector::end_mut::<map_slot_type<OpIndex, ZoneVector<OpIndex>>>(
                &self.alloc_uses,
            )),
        ) {
            return false;
        }
        let range = raw_hash_map::<RawHashSetOpIndexZoneVector>::at_mut::<OpIndex>(&self.alloc_uses, alloc_.p());
        for use_ in rt::values(range.begin_mut(), range.end_mut()) {
            if self.escapes_through_use(alloc_, use_) {
                return true;
            }
        }
        // We haven't found any non-store use
        false
    }

    /// Returns true if {using_op_idx} is an operation that forces {alloc} to be
    /// emitted.
    pub unsafe fn escapes_through_use(&self, alloc_: OpIndex, using_op_idx: OpIndex) -> bool {
        if should_skip_operation(self.graph.get_mut(alloc_)) {
            // {using_op_idx} is an Allocate itself, which has been removed.
            return false;
        }
        let op = self.graph.get_mut(using_op_idx);
        let store_op = op.try_cast::<StoreOp, { OperationT::<StoreOp>::OPCODE as u8 }>();
        if !store_op.is_null() {
            // A StoreOp only makes {alloc} escape if it uses {alloc} as the {value} or
            // the {index}. Put otherwise, StoreOp makes {alloc} escape if it writes
            // {alloc}, but not if it writes **to** {alloc}.
            return store_op.value().eq(alloc_);
        }
        true
    }

    pub unsafe fn mark_to_remove(&self, alloc_: OpIndex) {
        if should_skip_optimization_step() {
            return;
        }
        self.graph.kill_operation(alloc_);
        if eq(
            Ptr::to(&mut RawHashSetOpIndexZoneVector::find_mut::<
                OpIndex,
                map_slot_type<OpIndex, ZoneVector<OpIndex>>,
                (),
            >(&self.alloc_uses, alloc_.p())),
            Ptr::to(&mut RawHashSetOpIndexZoneVector::end_mut::<map_slot_type<OpIndex, ZoneVector<OpIndex>>>(
                &self.alloc_uses,
            )),
        ) {
            return;
        }
        // The uses of {alloc} should also be skipped.
        let range = raw_hash_map::<RawHashSetOpIndexZoneVector>::at_mut::<OpIndex>(&self.alloc_uses, alloc_.p());
        for use_ in rt::values(range.begin_mut(), range.end_mut()) {
            let store = (*self.graph.get_mut(use_)).cast_mut::<StoreOp>();
            if self.graph.get_mut(store.value()).is::<{ OperationT::<AllocateOp>::OPCODE as u8 }>() {
                // This store was storing the result of an allocation. Because we now
                // removed this store, we might be able to remove the other allocation
                // as well.
                self.allocs.push_back(Ptr::to(&mut store.value()));
            }
            self.graph.kill_operation(use_);
        }
    }
}
