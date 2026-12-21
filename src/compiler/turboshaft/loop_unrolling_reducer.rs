// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-unrolling-reducer.cc, src/compiler/turboshaft/loop-unrolling-reducer.h

use std::marker::PhantomData;
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::unordered_map::eq_hash_const_iterator;
use crate::lib::utility::pair;
use crate::src::base::bits::{
    signed_add_overflow32, signed_add_overflow64, signed_mul_overflow32, signed_mul_overflow64, signed_sub_overflow32,
    signed_sub_overflow64,
};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::hashing::hash;
use crate::src::base::logging::unreachable;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::template_meta_programming::list::List1ValueNumberingReducer;
use crate::src::common::scoped_modification::ScopedModification;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer, EmitProjectionReducer, GraphEmitter,
    ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{AnyOrNone, None_, OpIndex, V, Word};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducerMachineOptimizationReducer;
use crate::src::compiler::turboshaft::loop_finder::{ConfigFlags, LoopFinder, LoopFinderLoopInfo};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operation_matcher::{OperationMatcher, OptionMatch, ValueMatchWord};
use crate::src::compiler::turboshaft::operations::{
    BranchOp, ComparisonOp, ComparisonOpKind, GotoOp, JSStackCheckOp, JSStackCheckOpKind, OperationT,
    OverflowCheckedBinopOp, OverflowCheckedBinopOpKind, PhiOp, ProjectionOp, WasmStackCheckOp, WordBinopOpKind,
};
use crate::src::compiler::turboshaft::representations::{WordRepresentation, eq};
use crate::src::compiler::turboshaft::required_optimization_reducer::{Construct_8, Destroy_3};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::{AnyOfCmpOp, eq_3, should_skip_optimization_step};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashSetU32, ZoneSetBlock, ZoneUnorderedMap};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::RawHashSetU32U32FlatHashSetPolicy;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterationCount {
    pub kind: IterationCountKind,
    pub count: usize,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IterationCountKind {
    Exact,
    Approx,
    Unknown,
}

impl IterationCount {
    /// Loops with an exact number of iteration could be unrolled.
    #[inline]
    pub unsafe fn exact(count: usize) -> Self { Self::with_kind_and_count(IterationCountKind::Exact, count) }

    /// We can remove stack checks from loops with a small number of iterations.
    #[inline]
    pub unsafe fn approx(count: usize) -> Self { Self::with_kind_and_count(IterationCountKind::Approx, count) }

    #[inline]
    pub unsafe fn unknown() -> Self { Self::with_kind(IterationCountKind::Unknown) }

    #[inline]
    pub unsafe fn new() -> Self { Self { kind: IterationCountKind::Unknown, count: 0 } }

    #[inline]
    // DCHECK_NE(kind, Kind::Exact);
    pub unsafe fn with_kind(kind: IterationCountKind) -> Self { Self { kind, count: 0 } }

    #[inline]
    // DCHECK_EQ(kind, any_of(Kind::Exact, Kind::Approx));
    pub unsafe fn with_kind_and_count(kind: IterationCountKind, count: usize) -> Self { Self { kind, count } }

    #[inline]
    // DCHECK_EQ(kind, Kind::Exact);
    pub unsafe fn exact_count(self) -> usize { self.count }

    #[inline]
    // DCHECK_EQ(kind, Kind::Approx);
    pub unsafe fn approx_count(self) -> usize { self.count }

    #[inline]
    pub unsafe fn is_exact(self) -> bool { matches!(self.kind, IterationCountKind::Exact) }

    #[inline]
    pub unsafe fn is_approx(self) -> bool { matches!(self.kind, IterationCountKind::Approx) }

    #[inline]
    pub unsafe fn is_unknown(self) -> bool { matches!(self.kind, IterationCountKind::Unknown) }

    #[inline]
    pub unsafe fn is_smaller_than(&self, max: usize) -> bool {
        (self.is_exact() || self.is_approx()) && self.count < max
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCanonicalForLoopMatcher {
    pub matcher: Ptr<OperationMatcher>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CmpOp {
    Equal,
    SignedLessThan,
    SignedLessThanOrEqual,
    UnsignedLessThan,
    UnsignedLessThanOrEqual,
    SignedGreaterThan,
    SignedGreaterThanOrEqual,
    UnsignedGreaterThan,
    UnsignedGreaterThanOrEqual,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StaticCanonicalForLoopMatcherBinOp {
    Add,
    Mul,
    Sub,
    BitwiseAnd,
    BitwiseOr,
    BitwiseXor,
    OverflowCheckedAdd,
    OverflowCheckedMul,
    OverflowCheckedSub,
}

impl StaticCanonicalForLoopMatcher {
    // In the context of this class, a "static canonical for-loop" is one of the
    // form `for (let i = cst; i cmp cst; i = i binop cst)`. That is, a fairly
    // simple for-loop, for which we can statically compute the number of
    // iterations.
    //
    // There is an added constraint that this class can only match loops with few
    // iterations (controlled by the `max_iter` parameter), for performance
    // reasons (because it's a bit tricky to compute how many iterations a loop
    // has, see the `HasFewerIterationsThan` method).
    //
    // This class and its methods are not in OperationMatcher, even though they
    // could fit there, because they seemed a bit too loop-unrolling specific.
    // However, if they can ever be useful for something else, any of the
    // "MatchXXX" method of this class could be moved to OperationMatcher.

    #[inline]
    pub unsafe fn new(matcher: Ptr<OperationMatcher>) -> Self { Self { matcher } }

    /// When trying to compute the number of iterations of a loop, we simulate the
    /// first {MAX_EXACT_ITER} iterations of the loop, and check if the loop ends
    /// during these first few iterations. This is slightly inneficient, hence the
    /// small value for {MAX_EXACT_ITER}, but it's simpler than using a formula to
    /// compute the number of iterations (in particular because of overflows).
    pub const MAX_EXACT_ITER: usize = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzer {
    pub input_graph: Ptr<Graph>,
    pub matcher: OperationMatcher,
    pub loop_finder: LoopFinder,
    /// {loop_iteration_count} maps loop headers to number of iterations. It
    /// doesn't contain entries for loops for which we don't know the number of
    /// iterations.
    pub loop_iteration_count: ZoneUnorderedMap<Ptr<Block>, IterationCount, hash<Ptr<Block>>>,
    pub canonical_loop_matcher: StaticCanonicalForLoopMatcher,
    pub is_wasm: bool,
    pub max_loop_size_for_partial_unrolling: usize,
    pub can_unroll_at_least_one_loop: bool,
    pub stack_checks_to_remove: Ptr<ZoneAbslFlatHashSetU32>,
}

impl LoopUnrollingAnalyzer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.loop_iteration_count.destroy();
        self.loop_finder.destroy();
    }

    // LoopUnrollingAnalyzer analyzes the loops of the graph, and in particular
    // tries to figure out if some inner loops have a fixed (and known) number of
    // iterations. In particular, it tries to pattern match loops like
    //
    //    for (let i = 0; i < 4; i++) { ... }
    //
    // where `i++` could alternatively be pretty much any WordBinopOp or
    // OverflowCheckedBinopOp, and `i < 4` could be any ComparisonOp.
    // Such loops, if small enough, could be fully unrolled.
    //
    // Loops that don't have statically-known bounds could still be partially
    // unrolled if they are small enough.

    #[inline]
    pub unsafe fn construct(&self, phase_zone: Ptr<Zone>, input_graph: Ptr<Graph>, is_wasm: bool) {
        self.m().input_graph = input_graph;
        self.m().matcher = OperationMatcher::new(input_graph);
        self.loop_finder.construct(phase_zone, input_graph, EnumSet::<ConfigFlags, i8> { bits: 1, _of: PhantomData });
        self.loop_iteration_count.construct(phase_zone, 0);
        self.m().canonical_loop_matcher = StaticCanonicalForLoopMatcher::new(self.matcher.p());
        self.m().is_wasm = is_wasm;
        self.m().max_loop_size_for_partial_unrolling = if self.is_wasm {
            Self::WASM_MAX_LOOP_SIZE_FOR_PARTIAL_UNROLLING
        } else {
            Self::JS_MAX_LOOP_SIZE_FOR_PARTIAL_UNROLLING
        };
        self.m().can_unroll_at_least_one_loop = false;
        self.m().stack_checks_to_remove = input_graph.stack_checks_to_remove_mut();
        self.detect_unrollable_loops();
    }

    #[inline]
    pub unsafe fn should_fully_unroll_loop(&self, loop_header: Ptr<Block>) -> bool {
        rt::dcheck!(loop_header.is_loop());
        let header_info = self.loop_finder.get_loop_info(loop_header);
        if header_info.has_inner_loops {
            return false;
        }
        if header_info.op_count > Self::MAX_LOOP_SIZE_FOR_FULL_UNROLLING {
            return false;
        }
        let iter_count = self.get_iteration_count(loop_header);
        iter_count.is_exact() && iter_count.exact_count() <= Self::MAX_LOOP_ITERATIONS_FOR_FULL_UNROLLING
    }

    #[inline]
    pub unsafe fn should_partially_unroll_loop(&self, loop_header: Ptr<Block>) -> bool {
        rt::dcheck!(loop_header.is_loop());
        let info = self.loop_finder.get_loop_info(loop_header);
        !info.has_inner_loops && !info.has_any_call && info.op_count < self.max_loop_size_for_partial_unrolling
    }

    #[inline]
    // DCHECK(loop_header->is_loop());
    pub unsafe fn get_loop_op_count(&self, loop_header: Ptr<Block>) -> usize {
        self.loop_finder.get_loop_info(loop_header).op_count
    }

    /// The returned unroll count is the total number of copies of the loop body
    /// in the resulting graph, i.e., an unroll count of N means N-1 copies of the
    /// body which were partially unrolled, and 1 for the original/remaining body.
    #[inline]
    pub unsafe fn get_partial_unroll_count(&self, loop_header: Ptr<Block>) -> usize {
        // Don't unroll if the function is already huge.
        // Otherwise we have run into pathological runtimes or large memory usage,
        // e.g., in register allocation in the past, see https://crbug.com/383661627
        // for an example / reproducer.
        // Even though we return an unroll count of one (i.e., don't unroll at all
        // really), running this phase can speed up subsequent optimizations,
        // probably because it produces loops in a "compact"/good block order for
        // analyses, namely <loop header>, <loop body>, <loop exit>, <rest of code>.
        // In principle, we should fix complexity problems in analyses, make sure
        // loops are already produced in this order, and not rely on the "unrolling"
        // here for the order alone, but this is a longer standing issue.
        if self.input_graph.op_id_count() as usize > Self::MAX_FUNCTION_SIZE_FOR_PARTIAL_UNROLLING {
            return 1;
        }
        if self.is_wasm {
            let info = self.loop_finder.get_loop_info(loop_header);
            return Self::MAX_PARTIAL_UNROLLING_COUNT.min(rt::div(Self::WASM_MAX_UNROLLED_LOOP_SIZE, info.op_count));
        }
        Self::MAX_PARTIAL_UNROLLING_COUNT
    }

    #[inline]
    pub unsafe fn should_remove_loop(&self, loop_header: Ptr<Block>) -> bool {
        let iter_count = self.get_iteration_count(loop_header);
        iter_count.is_exact() && iter_count.exact_count() == 0
    }

    #[inline]
    pub unsafe fn get_iteration_count(&self, loop_header: Ptr<Block>) -> IterationCount {
        rt::dcheck!(loop_header.is_loop());
        let it = self.loop_iteration_count.find(loop_header.p());
        if eq_hash_const_iterator(it, self.loop_iteration_count.end()) {
            return IterationCount::unknown();
        }
        it.second
    }

    #[inline]
    pub unsafe fn get_loop_body(&self, ret: Ptr<ZoneSetBlock>, loop_header: Ptr<Block>) {
        self.loop_finder.get_loop_body(ret, loop_header);
    }

    #[inline]
    pub unsafe fn get_loop_header(&self, block: Ptr<Block>) -> Ptr<Block> { self.loop_finder.get_loop_header(block) }

    #[inline]
    pub unsafe fn can_unroll_at_least_one_loop(&self) -> bool { self.can_unroll_at_least_one_loop }

    /// TODO(dmercadier): consider tweaking these value for a better size-speed
    /// trade-off. In particular, having the number of iterations to unroll be a
    /// function of the loop's size and a MaxLoopSize could make sense.
    pub const MAX_LOOP_SIZE_FOR_FULL_UNROLLING: usize = 150;

    /// This function size limit is quite arbitrary. It is large enough that we
    /// probably never hit it in JavaScript and it is lower than the operation
    /// count we have seen in some huge Wasm functions in the past, e.g., function
    /// #21937 of https://crbug.com/383661627 (1.7M operations, 2.7MB wire bytes).
    pub const MAX_FUNCTION_SIZE_FOR_PARTIAL_UNROLLING: usize = 1_000_000;

    pub const JS_MAX_LOOP_SIZE_FOR_PARTIAL_UNROLLING: usize = 64;

    pub const WASM_MAX_LOOP_SIZE_FOR_PARTIAL_UNROLLING: usize = 80;

    pub const WASM_MAX_UNROLLED_LOOP_SIZE: usize = 240;

    pub const MAX_LOOP_ITERATIONS_FOR_FULL_UNROLLING: usize = 4;

    pub const MAX_PARTIAL_UNROLLING_COUNT: usize = 4;

    pub const MAX_ITER_FOR_STACK_CHECK_REMOVAL: usize = 5000;
}

impl rt::Destroy for LoopUnrollingAnalyzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoopUnrollingAnalyzer) { LoopUnrollingAnalyzer::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopStackCheckElisionReducer<Next> {
    pub base: Next,
    pub skip_next_stack_check: bool,
    /// The analysis should have ran before the CopyingPhase starts, and stored in
    /// `PipelineData::Get().stack_checks_to_remove()` the loops whose stack checks
    /// should be removed.
    pub stack_checks_to_remove: Ptr<ZoneAbslFlatHashSetU32>,
    pub remove_stack_checks: bool,
    pub broker: Ptr<JSHeapBroker>,
}

rt::derives!([Next: Copy] LoopStackCheckElisionReducer<Next>, base: Next);

pub type LoopStackCheckElisionReducerReducerBase = LoopStackCheckElisionReducer<
    LateLoadEliminationReducerMachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
        >,
    >,
>;

impl LoopStackCheckElisionReducerReducerBase {
    #[inline]
    pub unsafe fn construct(&self) {
        LateLoadEliminationReducerMachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
                >,
            >,
        >::construct(self);
        self.m().skip_next_stack_check = false;
        self.m().stack_checks_to_remove = self
            .asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>()
            .input_graph()
            .stack_checks_to_remove();
        self.m().remove_stack_checks = !RawHashSetU32U32FlatHashSetPolicy::empty(&*self.stack_checks_to_remove);
        self.m().broker = self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>().data().broker();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        LateLoadEliminationReducerMachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
                >,
            >,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        BranchEliminationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
        >::bind(self, new_block);
        if !self.remove_stack_checks {
            return;
        }
        if new_block.is_loop() {
            let origin = new_block.origin_for_block_end();
            if !origin.is_null() {
                if RawHashSetU32U32FlatHashSetPolicy::contains::<u32, u32>(
                    &*self.stack_checks_to_remove,
                    Ptr::to(&mut origin.index().id()),
                ) {
                    self.m().skip_next_stack_check = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_input_graph_js_stack_check(
        &self,
        ig_idx: V<None_>,
        stack_check: Ptr<JSStackCheckOp>,
    ) -> V<None_> {
        if self.skip_next_stack_check && matches!(stack_check.kind, JSStackCheckOpKind::Loop) {
            self.m().skip_next_stack_check = false;
            return V::new();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_input_graph_js_stack_check::<Self>(self, ig_idx.base, stack_check))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_stack_check(
        &self,
        ig_idx: V<None_>,
        stack_check: Ptr<WasmStackCheckOp>,
    ) -> V<None_> {
        if self.skip_next_stack_check && matches!(stack_check.kind, JSStackCheckOpKind::Loop) {
            self.m().skip_next_stack_check = false;
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_input_graph_wasm_stack_check::<Self>(self, ig_idx.base, stack_check))
    }
}

impl LoopStackCheckElisionReducer<LoopUnrollingReducer> {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopUnrollingReducer::construct(self);
        self.m().skip_next_stack_check = false;
        self.m().stack_checks_to_remove = self
            .asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>()
            .input_graph()
            .stack_checks_to_remove();
        self.m().remove_stack_checks = !RawHashSetU32U32FlatHashSetPolicy::empty(&*self.stack_checks_to_remove);
        self.m().broker = self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>().data().broker();
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopUnrollingReducer::destroy(self); }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        ValueNumberingReducer::<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>::bind(
            self, new_block,
        );
        if !self.remove_stack_checks {
            return;
        }
        if new_block.is_loop() {
            let origin = new_block.origin_for_block_end();
            if !origin.is_null() {
                if RawHashSetU32U32FlatHashSetPolicy::contains::<u32, u32>(
                    &*self.stack_checks_to_remove,
                    Ptr::to(&mut origin.index().id()),
                ) {
                    self.m().skip_next_stack_check = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_input_graph_js_stack_check(
        &self,
        ig_idx: V<None_>,
        stack_check: Ptr<JSStackCheckOp>,
    ) -> V<None_> {
        if self.skip_next_stack_check && matches!(stack_check.kind, JSStackCheckOpKind::Loop) {
            self.m().skip_next_stack_check = false;
            return V::new();
        }
        LoopUnrollingReducer::reduce_input_graph_js_stack_check(self, ig_idx, stack_check)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_stack_check(
        &self,
        ig_idx: V<None_>,
        stack_check: Ptr<WasmStackCheckOp>,
    ) -> V<None_> {
        if self.skip_next_stack_check && matches!(stack_check.kind, JSStackCheckOpKind::Loop) {
            self.m().skip_next_stack_check = false;
            return V::invalid();
        }
        LoopUnrollingReducer::reduce_input_graph_wasm_stack_check(self, ig_idx, stack_check)
    }
}

rt::forward!(LoopStackCheckElisionReducerReducerBase as Construct_8: construct(&self) = Self::construct);
rt::forward!(LoopStackCheckElisionReducerReducerBase as Destroy_3: destroy(&self) = Self::destroy);
rt::forward!(LoopStackCheckElisionReducer<LoopUnrollingReducer> as Construct_8: construct(&self) = Self::construct);
rt::forward!(LoopStackCheckElisionReducer<LoopUnrollingReducer> as Destroy_3: destroy(&self) = Self::destroy);

impl<Next: Copy> LoopStackCheckElisionReducer<Next> {
    #[inline]
    pub unsafe fn asm<T: Copy>(&self) -> Ptr<T> { self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingReducer {
    pub base: MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >,
    >,
    /// The analysis should be ran ahead of time so that the LoopUnrollingPhase
    /// doesn't trigger the CopyingPhase if there are no loops to unroll.
    pub analyzer: Ptr<LoopUnrollingAnalyzer>,
    /// {unrolling} is true if a loop is currently being unrolled.
    pub unrolling: UnrollingStatus,
    pub skip_next_stack_check: bool,
    pub stack_checks_to_remove: Ptr<ZoneAbslFlatHashSetU32>,
    pub current_loop_header: Ptr<Block>,
    pub broker: Ptr<JSHeapBroker>,
}

rt::derives!(LoopUnrollingReducer, base: MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>>>);

impl LoopUnrollingReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >,
        >::construct(self);
        self.m().analyzer = self.asm().input_graph().loop_unrolling_analyzer();
        self.m().unrolling = UnrollingStatus::NotUnrolling;
        self.m().skip_next_stack_check = false;
        self.m().stack_checks_to_remove = self.asm().input_graph().stack_checks_to_remove();
        self.m().current_loop_header = Ptr::null();
        self.m().broker = self.asm().data().broker();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    // TODO(dmercadier): Add static_assert that this is ran as part of a
    // CopyingPhase.

    #[inline]
    pub unsafe fn reduce_input_graph_goto(&self, ig_idx: V<None_>, gto: Ptr<GotoOp>) -> V<None_> {
        let dst = gto.destination;
        'no_change: {
            if matches!(self.unrolling, UnrollingStatus::NotUnrolling) && dst.is_loop() && !gto.is_backedge {
                // We trigger unrolling when reaching the GotoOp that jumps to the loop
                // header (note that loop headers only have 2 predecessor, including the
                // backedge), and that isn't the backedge.
                if should_skip_optimization_step() {
                    break 'no_change;
                }
                if self.analyzer.should_remove_loop(dst) && self.remove_loop(dst) {
                    return V::new();
                } else if self.analyzer.should_fully_unroll_loop(dst) && self.fully_unroll_loop(dst) {
                    return V::new();
                } else if self.analyzer.should_partially_unroll_loop(dst) && self.partially_unroll_loop(dst) {
                    return V::new();
                }
            } else if matches!(self.unrolling, UnrollingStatus::Unrolling) && dst == self.current_loop_header {
                // Skipping the backedge of the loop: fully_unroll_loop and
                // partially_unroll_loop will emit a Goto to the next unrolled iteration.
                return V::new();
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >::reduce_input_graph_goto::<LoopStackCheckElisionReducer<Self>>(
            self, ig_idx.base, gto
        ))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch(&self, ig_idx: V<None_>, branch: Ptr<BranchOp>) -> V<None_> {
        if matches!(self.unrolling, UnrollingStatus::RemoveLoop) {
            // We know that the branch of the final inlined header of a fully unrolled
            // loop never actually goes to the loop, so we can replace it by a Goto
            // (so that the non-unrolled loop doesn't get emitted). We still need to
            // figure out if we should Goto to the true or false side of the BranchOp.
            let header = self.asm().current_block().origin_for_block_end();
            let is_true_in_loop = self.analyzer.get_loop_header(branch.if_true) == header;
            let is_false_in_loop = self.analyzer.get_loop_header(branch.if_false) == header;
            if is_true_in_loop && !is_false_in_loop {
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                )
                .goto(
                    rt::base_after!(self.asm(), AssemblerData, GraphVisitor<LoopStackCheckElisionReducer<Self>>)
                        .map_to_new_graph(branch.if_false),
                );
                return V::from_op_index(OpIndex::invalid());
            } else if is_false_in_loop && !is_true_in_loop {
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                )
                .goto(
                    rt::base_after!(self.asm(), AssemblerData, GraphVisitor<LoopStackCheckElisionReducer<Self>>)
                        .map_to_new_graph(branch.if_true),
                );
                return V::from_op_index(OpIndex::invalid());
            } else {
                // Both the true and false destinations of this block are in the loop,
                // which means that the exit of the loop is later down the graph. We
                // thus still emit the branch, which will lead to the loop being emitted
                // (unless some other reducers in the stack manage to get rid of the
                // loop).
                // DCHECK(is_true_in_loop && is_false_in_loop);
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >::reduce_input_graph_branch::<
            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
            List1ValueNumberingReducer,
            LoopStackCheckElisionReducer<Self>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >,
        >(self, ig_idx.base, branch))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_js_stack_check(&self, ig_idx: V<None_>, check: Ptr<JSStackCheckOp>) -> V<None_> {
        if should_skip_optimization_step() || !self.skip_next_stack_check {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >::reduce_input_graph_js_stack_check::<()>(self, ig_idx.base, check));
        }
        V::invalid()
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_stack_check(
        &self,
        ig_idx: V<None_>,
        check: Ptr<WasmStackCheckOp>,
    ) -> V<None_> {
        if should_skip_optimization_step() || !self.skip_next_stack_check {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >::reduce_input_graph_wasm_stack_check::<()>(self, ig_idx.base, check));
        }
        V::invalid()
    }

    #[inline]
    pub unsafe fn stop_unrolling_if_unreachable(&self, output_graph_header: optional_2<Ptr<Block>>) -> bool {
        if self.asm().generating_unreachable_operations() {
            // By unrolling the loop, we realized that it was actually exiting early
            // (probably because a Branch inside the loop was using a loop Phi in a
            // condition, and unrolling showed that this loop Phi became true or
            // false), and that lasts iterations were unreachable. We thus don't both
            // unrolling the next iterations of the loop.
            self.m().unrolling = UnrollingStatus::NotUnrolling;
            if output_graph_header.has_value() {
                // The loop that we're unrolling has a header (which means that we're
                // only partially unrolling), which needs to be turned into a Merge (and
                // its PendingLoopPhis into regular Phis).
                self.asm().finalize_loop(*output_graph_header.deref_mut());
            }
            return true;
        }
        false
    }

    pub unsafe fn partially_unroll_loop(&self, header: Ptr<Block>) -> bool {
        // DCHECK_EQ(unrolling, UnrollingStatus::NotUnrolling);
        // DCHECK(!skip_next_stack_check);
        if !rt::base_after!(self.asm(), AssemblerData, VariableReducer<LoopStackCheckElisionReducer<Self>>)
            .can_create_n_variables(self.analyzer.get_loop_op_count(header))
        {
            return false;
        }
        self.m().unrolling = UnrollingStatus::Unrolling;
        rt::object!(ZoneSetBlock, mut loop_body = self.analyzer.get_loop_body(header));
        self.m().current_loop_header = header;
        let unroll_count = self.analyzer.get_partial_unroll_count(header);
        // DCHECK_GT(unroll_count, 0);
        let _set_true = rt::scoped(ScopedModification::new(
            rt::base_after!(self.asm(), AssemblerData, GraphVisitor<LoopStackCheckElisionReducer<Self>>)
                .turn_loop_without_backedge_into_merge(),
            false,
        ));
        // We remove the stack check of all iterations but the last one.
        // Emitting the 1st iteration of the loop (with a proper loop header). We
        // remove the stack check of all iterations except the last one.
        let _skip_stack_checks = rt::scoped(ScopedModification::new(self.skip_next_stack_check.p(), true));
        let output_graph_header: Ptr<Block> = {
            rt::temp!(t, ZoneSetBlock);
            rt::base_after!(self.asm(), AssemblerData, GraphVisitor<LoopStackCheckElisionReducer<Self>>)
                .clone_sub_graph(
                    {
                        t.p().construct_copy(loop_body.p());
                        t.live()
                    },
                    /* keep_loop_kinds */ true,
                )
        };
        if self.stop_unrolling_if_unreachable(optional_2::from_value_2(output_graph_header)) {
            return true;
        }
        // Emitting the subsequent folded iterations. We set `unrolling` to
        // Unrolling so that stack checks are skipped.
        self.m().unrolling = UnrollingStatus::Unrolling;
        for i in 0..unroll_count.wrapping_sub(1) {
            let is_last_iteration = i == unroll_count.wrapping_sub(2);
            let skip_stack_check = !is_last_iteration
                || RawHashSetU32U32FlatHashSetPolicy::contains::<u32, u32>(
                    &*self.stack_checks_to_remove,
                    Ptr::to(&mut header.index().id()),
                );
            let _inner_skip_stack_checks =
                rt::scoped(ScopedModification::new(self.skip_next_stack_check.p(), skip_stack_check));
            {
                rt::temp!(t, ZoneSetBlock);
                rt::base_after!(self.asm(), AssemblerData, GraphVisitor<LoopStackCheckElisionReducer<Self>>)
                    .clone_sub_graph(
                        {
                            t.p().construct_copy(loop_body.p());
                            t.live()
                        },
                        /* keep_loop_kinds */ false,
                    );
            }
            if self.stop_unrolling_if_unreachable(optional_2::from_value_2(output_graph_header)) {
                return true;
            }
        }
        // reduce_input_graph_goto ignores backedge Gotos while Unrolling is true, which
        // means that we are still missing the loop's backedge, which we thus emit
        // now.
        // DCHECK(output_graph_header->is_loop());
        let backedge_block = self.asm().current_block();
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
        )
        .goto(output_graph_header);
        self.fix_loop_phis(header, output_graph_header, backedge_block);
        self.m().unrolling = UnrollingStatus::NotUnrolling;
        true
    }

    pub unsafe fn fix_loop_phis(
        &self,
        input_graph_loop: Ptr<Block>,
        output_graph_loop: Ptr<Block>,
        backedge_block: Ptr<Block>,
    ) {
        // FixLoopPhis for partially unrolled loops is a bit tricky: the mapping from
        // input Loop Phis to output Loop Phis is in the Variable Snapshot of the
        // header (`output_graph_loop`), but the mapping from the 2nd input of the
        // input graph loop phis to the 2nd input of the output graph loop phis is in
        // the snapshot of the backedge (`backedge_block`).
        // VariableReducer::ReduceGotoOp (which was called right before this function
        // because we emitted the backedge Goto) already set the current snapshot to
        // be at the loop header. So, we start by computing the mapping input loop
        // phis -> output loop phis (using the loop header's snapshot). Then, we
        // restore the backedge snapshot to compute the mapping input graph 2nd phi
        // input to output graph 2nd phi input.
        // DCHECK(input_graph_loop->is_loop());
        // DCHECK(output_graph_loop->is_loop());
        // The mapping InputGraphPhi -> OutputGraphPendingPhi should be retrieved from
        // `output_graph_loop`'s snapshot (the current mapping is for the latest
        // folded loop iteration, not for the loop header).
        rt::base_after!(self.asm(), AssemblerData, VariableReducer<LoopStackCheckElisionReducer<Self>>)
            .seal_and_save_variable_snapshot();
        rt::base_after!(self.asm(), AssemblerData, VariableReducer<LoopStackCheckElisionReducer<Self>>)
            .restore_temporary_variable_snapshot_after(output_graph_loop);
        rt::object!(
            SmallVector<pair<Ptr<PhiOp>, OpIndex>, 16>,
            phis = <SmallVector<pair<Ptr<PhiOp>, OpIndex>, 16>>::construct()
        );
        let range = self.asm().input_graph().operations_op_index(input_graph_loop.begin(), input_graph_loop.end());
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let op = begin.deref_const();
                let input_phi = op.try_cast::<PhiOp, { OperationT::<PhiOp>::OPCODE as u8 }>();
                if !input_phi.is_null() {
                    let phi_index = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        GraphVisitor<LoopStackCheckElisionReducer<Self>>
                    )
                    .map_to_new_graph_op_index_op_index::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(
                        self.asm().input_graph().index(input_phi.cast()),
                        -1,
                    );
                    if !phi_index.valid() || !output_graph_loop.contains(phi_index) {
                        // Unused phis are skipped, so they are not be mapped to anything in
                        // the new graph. If the phi is reduced to an operation from a
                        // different block, then there is no loop phi in the current loop
                        // header to take care of.
                        break 'next;
                    }
                    phis.push_back(pair::with_u1(input_phi, phi_index));
                }
            }
            begin.inc();
        }
        // The mapping for the InputGraphPhi 2nd input should however be retrieved
        // from the last block of the loop.
        rt::base_after!(self.asm(), AssemblerData, VariableReducer<LoopStackCheckElisionReducer<Self>>)
            .close_temporary_variable_snapshot();
        rt::base_after!(self.asm(), AssemblerData, VariableReducer<LoopStackCheckElisionReducer<Self>>)
            .restore_temporary_variable_snapshot_after(backedge_block);
        for at_2 in rt::each(phis.begin_mut(), phis.end_mut()) {
            let pair { first: input_phi, second: output_phi_index } = *at_2;
            rt::base_after!(
                self.asm(),
                AssemblerData,
                ReducerBase<
                    GraphEmitter<
                        StackBottom<
                            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                            List1ValueNumberingReducer,
                        >,
                    >,
                >
            )
            .fix_loop_phi(input_phi, output_phi_index, output_graph_loop);
        }
        rt::base_after!(self.asm(), AssemblerData, VariableReducer<LoopStackCheckElisionReducer<Self>>)
            .close_temporary_variable_snapshot();
    }

    pub unsafe fn remove_loop(&self, header: Ptr<Block>) -> bool {
        // DCHECK_EQ(unrolling, UnrollingStatus::NotUnrolling);
        // DCHECK(!skip_next_stack_check);
        if !rt::base_after!(self.asm(), AssemblerData, VariableReducer<LoopStackCheckElisionReducer<Self>>)
            .can_create_n_variables(self.analyzer.get_loop_op_count(header))
        {
            // TODO(dmercadier): in theory, remove_loop shouldn't need Variables, since
            // it cannot be called while unrolling an outer loop, since we only unroll
            // innermost loops. We should teach clone_and_inline_block that it doesn't
            // always need to introduce Variables, and then remove this bailout.
            return false;
        }
        // When removing a loop, we still need to emit the header (since it has to
        // always be executed before the 1st iteration anyways), but by setting
        // {unrolling} to `RemoveLoop`, the final Branch of the loop will become a
        // Goto to outside the loop.
        self.m().unrolling = UnrollingStatus::RemoveLoop;
        rt::base_after!(self.asm(), AssemblerData, GraphVisitor<LoopStackCheckElisionReducer<Self>>)
            .clone_and_inline_block(header);
        self.m().unrolling = UnrollingStatus::NotUnrolling;
        true
    }

    pub unsafe fn fully_unroll_loop(&self, header: Ptr<Block>) -> bool {
        // DCHECK_EQ(unrolling, UnrollingStatus::NotUnrolling);
        // DCHECK(!skip_next_stack_check);
        let _skip_stack_checks = rt::scoped(ScopedModification::new(self.skip_next_stack_check.p(), true));
        if !rt::base_after!(self.asm(), AssemblerData, VariableReducer<LoopStackCheckElisionReducer<Self>>)
            .can_create_n_variables(self.analyzer.get_loop_op_count(header))
        {
            return false;
        }
        let iter_count = self.analyzer.get_iteration_count(header).exact_count();
        rt::object!(ZoneSetBlock, mut loop_body = self.analyzer.get_loop_body(header));
        self.m().current_loop_header = header;
        self.m().unrolling = UnrollingStatus::Unrolling;
        for _ in 0..iter_count {
            {
                rt::temp!(t, ZoneSetBlock);
                rt::base_after!(self.asm(), AssemblerData, GraphVisitor<LoopStackCheckElisionReducer<Self>>)
                    .clone_sub_graph(
                        {
                            t.p().construct_copy(loop_body.p());
                            t.live()
                        },
                        /* keep_loop_kinds */ false,
                    );
            }
            if self.stop_unrolling_if_unreachable(optional_2::from_nullopt_t(NULLOPT)) {
                return true;
            }
        }
        self.m().unrolling = UnrollingStatus::RemoveLoop;
        rt::base_after!(self.asm(), AssemblerData, GraphVisitor<LoopStackCheckElisionReducer<Self>>)
            .clone_and_inline_block(header);
        self.m().unrolling = UnrollingStatus::NotUnrolling;
        true
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UnrollingStatus {
    /// Not currently unrolling a loop.
    NotUnrolling,
    /// Currently unrolling a loop.
    Unrolling,
    /// We use RemoveLoop in 2 cases:
    ///   - When unrolling is finished and we are currently emitting the header
    ///     one last time, and should change its final branch into a Goto.
    ///   - We decided to remove a loop and will just emit its header.
    /// Both cases are fairly similar: we are currently emitting a loop header,
    /// and would like to not emit the loop body that follows.
    RemoveLoop,
}

impl LoopUnrollingAnalyzer {
    pub unsafe fn detect_unrollable_loops(&self) {
        let range = self.loop_finder.loop_headers();
        let begin = range.begin();
        let end = range.end();
        while !eq_hash_const_iterator(begin, end) {
            let parts = begin.deref();
            let start = parts.first.p();
            let info = parts.second.p();
            let iter_count = self.get_loop_iteration_count(info);
            self.loop_iteration_count.insert(Ptr::to(&mut pair::with_u1(*start, iter_count)));
            if self.should_fully_unroll_loop(*start) || self.should_partially_unroll_loop(*start) {
                self.m().can_unroll_at_least_one_loop = true;
            }
            if iter_count.is_smaller_than(Self::MAX_ITER_FOR_STACK_CHECK_REMOVAL) {
                RawHashSetU32U32FlatHashSetPolicy::insert_move::<u32>(
                    &*self.stack_checks_to_remove,
                    Ptr::to(&mut (*start).index().id()),
                );
            }
            begin.inc();
        }
    }

    pub unsafe fn get_loop_iteration_count(&self, info: Ptr<LoopFinderLoopInfo>) -> IterationCount {
        let start = info.start;
        rt::dcheck!(start.is_loop());
        // Checking that the condition for the loop can be computed statically, and
        // that the loop contains no more than MAX_LOOP_ITERATIONS_FOR_FULL_UNROLLING
        // iterations.
        let branch = start
            .last_operation_mut(self.input_graph)
            .try_cast_mut::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>();
        if branch.is_null() {
            // This looks like an infinite loop, or like something weird is used to
            // decide whether to loop or not.
            return IterationCount::new();
        }
        // Checking that one of the successor of the loop header is indeed not in the
        // loop (otherwise, the Branch that ends the loop header is not the Branch
        // that decides to exit the loop).
        let if_true_header = self.loop_finder.get_loop_header(branch.if_true);
        let if_false_header = self.loop_finder.get_loop_header(branch.if_false);
        if if_true_header == if_false_header {
            return IterationCount::new();
        }
        // If {if_true} is in the loop, then we're looping if the condition is true,
        // but if {if_false} is in the loop, then we're looping if the condition is
        // false.
        let loop_if_cond_is = if_true_header == start;
        self.canonical_loop_matcher.get_iter_count_if_static_canonical_for_loop(
            start,
            branch.condition().base,
            loop_if_cond_is,
        )
    }
}

impl StaticCanonicalForLoopMatcher {
    /// Tries to match `phi cmp cst` (or `cst cmp phi`).
    pub unsafe fn match_phi_compare_cst(
        &self,
        cond_idx: OpIndex,
        cmp_op: Ptr<CmpOp>,
        phi: Ptr<OpIndex>,
        cst: Ptr<usize>,
    ) -> bool {
        let cond = self.matcher.get(V::from_op_index(cond_idx));
        let cmp = cond.try_cast::<ComparisonOp, { OperationT::<ComparisonOp>::OPCODE as u8 }>();
        if !cmp.is_null() {
            *cmp_op.m() = Self::comparison_kind_to_cmp_op(cmp.kind);
        } else {
            return false;
        }
        let left = cond.input(0);
        let right = cond.input(1);
        if self.matcher.match_phi(V::from_op_index(left), optional_2::from_value(2)) {
            if self.matcher.match_unsigned_integral_constant(V::from_op_index(right), cst) {
                *phi.m() = left;
                return true;
            }
        } else if self.matcher.match_phi(V::from_op_index(right), optional_2::from_value(2)) {
            if self.matcher.match_unsigned_integral_constant(V::from_op_index(left), cst) {
                *cmp_op.m() = Self::invert_comparison_op(*cmp_op);
                *phi.m() = right;
                return true;
            }
        }
        false
    }

    pub unsafe fn match_checked_overflow_binop(
        &self,
        idx: OpIndex,
        left: Ptr<V<Word>>,
        right: Ptr<V<Word>>,
        binop_op: Ptr<StaticCanonicalForLoopMatcherBinOp>,
        binop_rep: Ptr<WordRepresentation>,
    ) -> bool {
        let proj =
            self.matcher.try_cast::<ProjectionOp, { OperationT::<ProjectionOp>::OPCODE as u8 }>(V::from_op_index(idx));
        if !proj.is_null() {
            if proj.index as i32 != OverflowCheckedBinopOp::VALUE_INDEX {
                return false;
            }
            let binop =
                self.matcher
                    .try_cast::<OverflowCheckedBinopOp, { OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 }>(
                        V::<AnyOrNone>::from_v_any(proj.input()),
                    );
            if !binop.is_null() {
                *left.m() = binop.left();
                *right.m() = binop.right();
                *binop_op.m() = Self::binop_from_overflow_checked_binop_kind(binop.kind);
                *binop_rep.m() = binop.rep;
                return true;
            }
        }
        false
    }

    pub unsafe fn match_word_binop(
        &self,
        idx: OpIndex,
        left: Ptr<V<Word>>,
        right: Ptr<V<Word>>,
        binop_op: Ptr<StaticCanonicalForLoopMatcherBinOp>,
        binop_rep: Ptr<WordRepresentation>,
    ) -> bool {
        let mut kind = WordBinopOpKind::Add;
        if self.matcher.match_word_binop_word(
            V::from_op_index(idx),
            ValueMatchWord::new(left),
            ValueMatchWord::new(right),
            OptionMatch::from_ptr(kind.p()),
            OptionMatch::from_ptr(binop_rep),
        ) && Self::binop_kind_is_supported(kind)
        {
            *binop_op.m() = Self::binop_from_word_binop_kind(kind);
            return true;
        }
        false
    }

    pub unsafe fn get_iter_count_if_static_canonical_for_loop(
        &self,
        header: Ptr<Block>,
        cond_idx: OpIndex,
        loop_if_cond_is: bool,
    ) -> IterationCount {
        let mut cmp_op = CmpOp::Equal;
        let mut phi_idx = OpIndex::new();
        let mut cmp_cst: usize = 0;
        if !self.match_phi_compare_cst(cond_idx, cmp_op.p(), phi_idx.p(), cmp_cst.p()) {
            return IterationCount::new();
        }
        if !header.contains(phi_idx) {
            // The termination condition for this loop is based on a Phi that is defined
            // in another loop.
            return IterationCount::new();
        }
        let phi = (*self.matcher).cast::<PhiOp>(V::from_op_index(phi_idx));
        // We have: phi(..., ...) cmp_op cmp_cst
        // eg, for (i = ...; i < 42; ...)
        let mut phi_cst: usize = 0;
        if self.matcher.match_unsigned_integral_constant(phi.forward_edge(), phi_cst.p()) {
            // We have: phi(phi_cst, ...) cmp_op cmp_cst
            // eg, for (i = 0; i < 42; ...)
            let mut left = V::<Word>::new();
            let mut right = V::<Word>::new();
            let mut binop_op = StaticCanonicalForLoopMatcherBinOp::Add;
            let mut binop_rep = WordRepresentation::new();
            if self.match_word_binop(phi.back_edge().base, left.p(), right.p(), binop_op.p(), binop_rep.p())
                || self.match_checked_overflow_binop(
                    phi.back_edge().base,
                    left.p(),
                    right.p(),
                    binop_op.p(),
                    binop_rep.p(),
                )
            {
                // We have: phi(phi_cst, ... binop_op ...) cmp_op cmp_cst
                // eg, for (i = 0; i < 42; i = ... + ...)
                if left.eq(phi_idx) {
                    // We have: phi(phi_cst, phi binop_op ...) cmp_op cmp_cst
                    // eg, for (i = 0; i < 42; i = i + ...)
                    let mut binop_cst: usize = 0;
                    if self.matcher.match_unsigned_integral_constant(V::from_v(right), binop_cst.p()) {
                        // We have: phi(phi_cst, phi binop_op binop_cst) cmp_op cmp_cst
                        // eg, for (i = 0; i < 42; i = i + 2)
                        return self.count_iterations(
                            cmp_cst,
                            cmp_op,
                            phi_cst,
                            binop_cst,
                            binop_op,
                            binop_rep,
                            loop_if_cond_is,
                        );
                    }
                } else if right.eq(phi_idx) {
                    // We have: phi(phi_cst, ... binop_op phi) cmp_op cmp_cst
                    // eg, for (i = 0; i < 42; i = ... + i)

                    // We need the binop to be commutative, because count_iterations will
                    // simulate i = i op cst.
                    if Self::binop_is_commutative(binop_op) {
                        let mut binop_cst: usize = 0;
                        if self.matcher.match_unsigned_integral_constant(V::from_v(left), binop_cst.p()) {
                            // We have: phi(phi_cst, binop_cst binop_op phi) cmp_op cmp_cst
                            // eg, for (i = 0; i < 42; i = 2 + i)
                            return self.count_iterations(
                                cmp_cst,
                                cmp_op,
                                phi_cst,
                                binop_cst,
                                binop_op,
                                binop_rep,
                                loop_if_cond_is,
                            );
                        }
                    }
                }
            }
        }
        // The condition is not an operation that we support.
        IterationCount::new()
    }

    #[inline]
    pub unsafe fn binop_kind_is_supported(binop_kind: WordBinopOpKind) -> bool {
        match binop_kind {
            // This list needs to be kept in sync with the `Next` function that follows.
            WordBinopOpKind::Add
            | WordBinopOpKind::Mul
            | WordBinopOpKind::Sub
            | WordBinopOpKind::BitwiseAnd
            | WordBinopOpKind::BitwiseOr
            | WordBinopOpKind::BitwiseXor => true,
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn binop_is_commutative(op: StaticCanonicalForLoopMatcherBinOp) -> bool {
        match op {
            StaticCanonicalForLoopMatcherBinOp::Add
            | StaticCanonicalForLoopMatcherBinOp::Mul
            | StaticCanonicalForLoopMatcherBinOp::BitwiseAnd
            | StaticCanonicalForLoopMatcherBinOp::BitwiseOr
            | StaticCanonicalForLoopMatcherBinOp::BitwiseXor
            | StaticCanonicalForLoopMatcherBinOp::OverflowCheckedAdd
            | StaticCanonicalForLoopMatcherBinOp::OverflowCheckedMul => true,
            StaticCanonicalForLoopMatcherBinOp::Sub | StaticCanonicalForLoopMatcherBinOp::OverflowCheckedSub => false,
        }
    }

    #[inline]
    pub unsafe fn binop_from_word_binop_kind(kind: WordBinopOpKind) -> StaticCanonicalForLoopMatcherBinOp {
        rt::dcheck!(Self::binop_kind_is_supported(kind));
        match kind {
            WordBinopOpKind::Add => StaticCanonicalForLoopMatcherBinOp::Add,
            WordBinopOpKind::Mul => StaticCanonicalForLoopMatcherBinOp::Mul,
            WordBinopOpKind::Sub => StaticCanonicalForLoopMatcherBinOp::Sub,
            WordBinopOpKind::BitwiseAnd => StaticCanonicalForLoopMatcherBinOp::BitwiseAnd,
            WordBinopOpKind::BitwiseOr => StaticCanonicalForLoopMatcherBinOp::BitwiseOr,
            WordBinopOpKind::BitwiseXor => StaticCanonicalForLoopMatcherBinOp::BitwiseXor,
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn binop_from_overflow_checked_binop_kind(
        kind: OverflowCheckedBinopOpKind,
    ) -> StaticCanonicalForLoopMatcherBinOp {
        match kind {
            OverflowCheckedBinopOpKind::SignedAdd => StaticCanonicalForLoopMatcherBinOp::OverflowCheckedAdd,
            OverflowCheckedBinopOpKind::SignedMul => StaticCanonicalForLoopMatcherBinOp::OverflowCheckedMul,
            OverflowCheckedBinopOpKind::SignedSub => StaticCanonicalForLoopMatcherBinOp::OverflowCheckedSub,
        }
    }
}

pub unsafe fn print_iteration_count(os: Ptr<ostream>, count: Ptr<IterationCount>) -> Ptr<ostream> {
    if count.is_exact() {
        print_str(print_str(os, c"Exact[".p()).shl_usize(count.exact_count()), c"]".p())
    } else if count.is_approx() {
        print_str(print_str(os, c"Approx[".p()).shl_usize(count.approx_count()), c"]".p())
    } else {
        print_str(os, c"Unknown".p())
    }
}

pub unsafe fn print_cmp_op(os: Ptr<ostream>, cmp: Ptr<CmpOp>) -> Ptr<ostream> {
    match *cmp {
        CmpOp::Equal => print_str(os, c"==".p()),
        CmpOp::SignedLessThan => print_str(os, c"<ˢ".p()),
        CmpOp::SignedLessThanOrEqual => print_str(os, c"<=ˢ".p()),
        CmpOp::UnsignedLessThan => print_str(os, c"<ᵘ".p()),
        CmpOp::UnsignedLessThanOrEqual => print_str(os, c"<=ᵘ".p()),
        CmpOp::SignedGreaterThan => print_str(os, c">ˢ".p()),
        CmpOp::SignedGreaterThanOrEqual => print_str(os, c">=ˢ".p()),
        CmpOp::UnsignedGreaterThan => print_str(os, c">ᵘ".p()),
        CmpOp::UnsignedGreaterThanOrEqual => print_str(os, c">=ᵘ".p()),
    }
}

pub unsafe fn print_bin_op(os: Ptr<ostream>, binop: Ptr<StaticCanonicalForLoopMatcherBinOp>) -> Ptr<ostream> {
    match *binop {
        StaticCanonicalForLoopMatcherBinOp::Add => print_str(os, c"+".p()),
        StaticCanonicalForLoopMatcherBinOp::Mul => print_str(os, c"*".p()),
        StaticCanonicalForLoopMatcherBinOp::Sub => print_str(os, c"-".p()),
        StaticCanonicalForLoopMatcherBinOp::BitwiseAnd => print_str(os, c"&".p()),
        StaticCanonicalForLoopMatcherBinOp::BitwiseOr => print_str(os, c"|".p()),
        StaticCanonicalForLoopMatcherBinOp::BitwiseXor => print_str(os, c"^".p()),
        StaticCanonicalForLoopMatcherBinOp::OverflowCheckedAdd => print_str(os, c"+ᵒ".p()),
        StaticCanonicalForLoopMatcherBinOp::OverflowCheckedMul => print_str(os, c"*ᵒ".p()),
        StaticCanonicalForLoopMatcherBinOp::OverflowCheckedSub => print_str(os, c"-ᵒ".p()),
    }
}

pub unsafe fn next_i32(
    val: i32,
    incr: i32,
    binop_op: StaticCanonicalForLoopMatcherBinOp,
    binop_rep: WordRepresentation,
) -> optional_2<i32> {
    match binop_op {
        StaticCanonicalForLoopMatcherBinOp::BitwiseAnd => optional_2::from_value(val & incr),
        StaticCanonicalForLoopMatcherBinOp::BitwiseOr => optional_2::from_value(val | incr),
        StaticCanonicalForLoopMatcherBinOp::BitwiseXor => optional_2::from_value(val ^ incr),
        StaticCanonicalForLoopMatcherBinOp::Add | StaticCanonicalForLoopMatcherBinOp::OverflowCheckedAdd => {
            if eq(binop_rep.base.base, WordRepresentation::word32().base.base) {
                let mut res: i32 = 0;
                if signed_add_overflow32(val, incr, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res)
            } else {
                // DCHECK_EQ(binop_rep, WordRepresentation::word64());
                let mut res: isize = 0;
                if signed_add_overflow64(val as isize, incr as isize, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res as i32)
            }
        }
        StaticCanonicalForLoopMatcherBinOp::Mul | StaticCanonicalForLoopMatcherBinOp::OverflowCheckedMul => {
            if eq(binop_rep.base.base, WordRepresentation::word32().base.base) {
                let mut res: i32 = 0;
                if signed_mul_overflow32(val, incr, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res)
            } else {
                // DCHECK_EQ(binop_rep, WordRepresentation::word64());
                let mut res: isize = 0;
                if signed_mul_overflow64(val as isize, incr as isize, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res as i32)
            }
        }
        StaticCanonicalForLoopMatcherBinOp::Sub | StaticCanonicalForLoopMatcherBinOp::OverflowCheckedSub => {
            if eq(binop_rep.base.base, WordRepresentation::word32().base.base) {
                let mut res: i32 = 0;
                if signed_sub_overflow32(val, incr, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res)
            } else {
                // DCHECK_EQ(binop_rep, WordRepresentation::word64());
                let mut res: isize = 0;
                if signed_sub_overflow64(val as isize, incr as isize, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res as i32)
            }
        }
    }
}

pub unsafe fn next_isize(
    val: isize,
    incr: isize,
    binop_op: StaticCanonicalForLoopMatcherBinOp,
    binop_rep: WordRepresentation,
) -> optional_2<isize> {
    match binop_op {
        StaticCanonicalForLoopMatcherBinOp::BitwiseAnd => optional_2::from_value(val & incr),
        StaticCanonicalForLoopMatcherBinOp::BitwiseOr => optional_2::from_value(val | incr),
        StaticCanonicalForLoopMatcherBinOp::BitwiseXor => optional_2::from_value(val ^ incr),
        StaticCanonicalForLoopMatcherBinOp::Add | StaticCanonicalForLoopMatcherBinOp::OverflowCheckedAdd => {
            if eq(binop_rep.base.base, WordRepresentation::word32().base.base) {
                let mut res: i32 = 0;
                if signed_add_overflow32(val as i32, incr as i32, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res as isize)
            } else {
                // DCHECK_EQ(binop_rep, WordRepresentation::word64());
                let mut res: isize = 0;
                if signed_add_overflow64(val, incr, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res)
            }
        }
        StaticCanonicalForLoopMatcherBinOp::Mul | StaticCanonicalForLoopMatcherBinOp::OverflowCheckedMul => {
            if eq(binop_rep.base.base, WordRepresentation::word32().base.base) {
                let mut res: i32 = 0;
                if signed_mul_overflow32(val as i32, incr as i32, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res as isize)
            } else {
                // DCHECK_EQ(binop_rep, WordRepresentation::word64());
                let mut res: isize = 0;
                if signed_mul_overflow64(val, incr, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res)
            }
        }
        StaticCanonicalForLoopMatcherBinOp::Sub | StaticCanonicalForLoopMatcherBinOp::OverflowCheckedSub => {
            if eq(binop_rep.base.base, WordRepresentation::word32().base.base) {
                let mut res: i32 = 0;
                if signed_sub_overflow32(val as i32, incr as i32, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res as isize)
            } else {
                // DCHECK_EQ(binop_rep, WordRepresentation::word64());
                let mut res: isize = 0;
                if signed_sub_overflow64(val, incr, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res)
            }
        }
    }
}

pub unsafe fn next_u32(
    val: u32,
    incr: u32,
    binop_op: StaticCanonicalForLoopMatcherBinOp,
    binop_rep: WordRepresentation,
) -> optional_2<u32> {
    match binop_op {
        StaticCanonicalForLoopMatcherBinOp::BitwiseAnd => optional_2::from_value(val & incr),
        StaticCanonicalForLoopMatcherBinOp::BitwiseOr => optional_2::from_value(val | incr),
        StaticCanonicalForLoopMatcherBinOp::BitwiseXor => optional_2::from_value(val ^ incr),
        StaticCanonicalForLoopMatcherBinOp::Add | StaticCanonicalForLoopMatcherBinOp::OverflowCheckedAdd => {
            if eq(binop_rep.base.base, WordRepresentation::word32().base.base) {
                let mut res: i32 = 0;
                if signed_add_overflow32(val as i32, incr as i32, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res as u32)
            } else {
                // DCHECK_EQ(binop_rep, WordRepresentation::word64());
                let mut res: isize = 0;
                if signed_add_overflow64(val as isize, incr as isize, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res as u32)
            }
        }
        StaticCanonicalForLoopMatcherBinOp::Mul | StaticCanonicalForLoopMatcherBinOp::OverflowCheckedMul => {
            if eq(binop_rep.base.base, WordRepresentation::word32().base.base) {
                let mut res: i32 = 0;
                if signed_mul_overflow32(val as i32, incr as i32, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res as u32)
            } else {
                // DCHECK_EQ(binop_rep, WordRepresentation::word64());
                let mut res: isize = 0;
                if signed_mul_overflow64(val as isize, incr as isize, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res as u32)
            }
        }
        StaticCanonicalForLoopMatcherBinOp::Sub | StaticCanonicalForLoopMatcherBinOp::OverflowCheckedSub => {
            if eq(binop_rep.base.base, WordRepresentation::word32().base.base) {
                let mut res: i32 = 0;
                if signed_sub_overflow32(val as i32, incr as i32, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res as u32)
            } else {
                // DCHECK_EQ(binop_rep, WordRepresentation::word64());
                let mut res: isize = 0;
                if signed_sub_overflow64(val as isize, incr as isize, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res as u32)
            }
        }
    }
}

pub unsafe fn next_usize(
    val: usize,
    incr: usize,
    binop_op: StaticCanonicalForLoopMatcherBinOp,
    binop_rep: WordRepresentation,
) -> optional_2<usize> {
    match binop_op {
        StaticCanonicalForLoopMatcherBinOp::BitwiseAnd => optional_2::from_value(val & incr),
        StaticCanonicalForLoopMatcherBinOp::BitwiseOr => optional_2::from_value(val | incr),
        StaticCanonicalForLoopMatcherBinOp::BitwiseXor => optional_2::from_value(val ^ incr),
        StaticCanonicalForLoopMatcherBinOp::Add | StaticCanonicalForLoopMatcherBinOp::OverflowCheckedAdd => {
            if eq(binop_rep.base.base, WordRepresentation::word32().base.base) {
                let mut res: i32 = 0;
                if signed_add_overflow32(val as i32, incr as i32, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res as usize)
            } else {
                // DCHECK_EQ(binop_rep, WordRepresentation::word64());
                let mut res: isize = 0;
                if signed_add_overflow64(val as isize, incr as isize, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res as usize)
            }
        }
        StaticCanonicalForLoopMatcherBinOp::Mul | StaticCanonicalForLoopMatcherBinOp::OverflowCheckedMul => {
            if eq(binop_rep.base.base, WordRepresentation::word32().base.base) {
                let mut res: i32 = 0;
                if signed_mul_overflow32(val as i32, incr as i32, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res as usize)
            } else {
                // DCHECK_EQ(binop_rep, WordRepresentation::word64());
                let mut res: isize = 0;
                if signed_mul_overflow64(val as isize, incr as isize, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res as usize)
            }
        }
        StaticCanonicalForLoopMatcherBinOp::Sub | StaticCanonicalForLoopMatcherBinOp::OverflowCheckedSub => {
            if eq(binop_rep.base.base, WordRepresentation::word32().base.base) {
                let mut res: i32 = 0;
                if signed_sub_overflow32(val as i32, incr as i32, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res as usize)
            } else {
                // DCHECK_EQ(binop_rep, WordRepresentation::word64());
                let mut res: isize = 0;
                if signed_sub_overflow64(val as isize, incr as isize, res.p()) {
                    return optional_2::from_nullopt_t(NULLOPT);
                }
                optional_2::from_value(res as usize)
            }
        }
    }
}

pub unsafe fn cmp_i32(val: i32, max: i32, cmp_op: CmpOp) -> bool {
    match cmp_op {
        CmpOp::SignedLessThan | CmpOp::UnsignedLessThan => val < max,
        CmpOp::SignedLessThanOrEqual | CmpOp::UnsignedLessThanOrEqual => val <= max,
        CmpOp::SignedGreaterThan | CmpOp::UnsignedGreaterThan => val > max,
        CmpOp::SignedGreaterThanOrEqual | CmpOp::UnsignedGreaterThanOrEqual => val >= max,
        CmpOp::Equal => val == max,
    }
}

pub unsafe fn cmp_isize(val: isize, max: isize, cmp_op: CmpOp) -> bool {
    match cmp_op {
        CmpOp::SignedLessThan | CmpOp::UnsignedLessThan => val < max,
        CmpOp::SignedLessThanOrEqual | CmpOp::UnsignedLessThanOrEqual => val <= max,
        CmpOp::SignedGreaterThan | CmpOp::UnsignedGreaterThan => val > max,
        CmpOp::SignedGreaterThanOrEqual | CmpOp::UnsignedGreaterThanOrEqual => val >= max,
        CmpOp::Equal => val == max,
    }
}

pub unsafe fn cmp_u32(val: u32, max: u32, cmp_op: CmpOp) -> bool {
    match cmp_op {
        CmpOp::SignedLessThan | CmpOp::UnsignedLessThan => val < max,
        CmpOp::SignedLessThanOrEqual | CmpOp::UnsignedLessThanOrEqual => val <= max,
        CmpOp::SignedGreaterThan | CmpOp::UnsignedGreaterThan => val > max,
        CmpOp::SignedGreaterThanOrEqual | CmpOp::UnsignedGreaterThanOrEqual => val >= max,
        CmpOp::Equal => val == max,
    }
}

pub unsafe fn cmp_usize(val: usize, max: usize, cmp_op: CmpOp) -> bool {
    match cmp_op {
        CmpOp::SignedLessThan | CmpOp::UnsignedLessThan => val < max,
        CmpOp::SignedLessThanOrEqual | CmpOp::UnsignedLessThanOrEqual => val <= max,
        CmpOp::SignedGreaterThan | CmpOp::UnsignedGreaterThan => val > max,
        CmpOp::SignedGreaterThanOrEqual | CmpOp::UnsignedGreaterThanOrEqual => val >= max,
        CmpOp::Equal => val == max,
    }
}

pub unsafe fn sub_will_overflow_i32(lhs: i32, rhs: i32) -> bool {
    let mut unused: i32 = 0;
    signed_sub_overflow32(lhs, rhs, unused.p())
}

pub unsafe fn sub_will_overflow_isize(lhs: isize, rhs: isize) -> bool {
    let mut unused: isize = 0;
    signed_sub_overflow64(lhs, rhs, unused.p())
}

pub unsafe fn sub_will_overflow_u32(lhs: u32, rhs: u32) -> bool {
    let mut unused: i32 = 0;
    signed_sub_overflow32(lhs as i32, rhs as i32, unused.p())
}

pub unsafe fn sub_will_overflow_usize(lhs: usize, rhs: usize) -> bool {
    let mut unused: isize = 0;
    signed_sub_overflow64(lhs as isize, rhs as isize, unused.p())
}

pub unsafe fn div_will_overflow_i32(dividend: i32, divisor: i32) -> bool { dividend == i32::MIN && divisor == -1 }

pub unsafe fn div_will_overflow_isize(dividend: isize, divisor: isize) -> bool {
    dividend == isize::MIN && divisor == -1
}

pub unsafe fn div_will_overflow<Int: Copy>(dividend: Int, divisor: Int) -> bool { false }

impl StaticCanonicalForLoopMatcher {
    /// Returns true if the loop
    /// `for (i = init, i cmp_op max; i = i binop_op binop_cst)` has fewer than
    /// `max_iter` iterations.
    pub unsafe fn count_iterations_impl_i32(
        &self,
        init: i32,
        max: i32,
        cmp_op: CmpOp,
        binop_cst: i32,
        binop_op: StaticCanonicalForLoopMatcherBinOp,
        binop_rep: WordRepresentation,
        loop_if_cond_is: bool,
    ) -> IterationCount {
        // DCHECK_EQ(std::is_unsigned_v<Int>, (cmp_op == CmpOp::kUnsignedLessThan || cmp_op ==
        //     CmpOp::UnsignedLessThanOrEqual || cmp_op == CmpOp::kUnsignedGreaterThan || cmp_op ==
        //     CmpOp::UnsignedGreaterThanOrEqual));
        // It's a bit hard to compute the number of iterations without some kind of
        // (simple) SMT solver, especially when taking overflows into account. Thus,
        // we just simulate the evolution of the loop counter: we repeatedly compute
        // `init binop_op binop_cst`, and compare the result with `max`. This is
        // somewhat inefficient, so it should only be done if `MAX_EXACT_ITER` is
        // small.
        // DCHECK_LE(MAX_EXACT_ITER, 10);
        let mut curr = init;
        let mut iter_count: usize = 0;
        while iter_count < Self::MAX_EXACT_ITER {
            if cmp_i32(curr, max, cmp_op) != loop_if_cond_is {
                return IterationCount::exact(iter_count);
            }
            let next = next_i32(curr, binop_cst, binop_op, binop_rep);
            if next.to_bool() {
                curr = *next.deref_mut();
            } else {
                // There was an overflow, bailing out.
                break;
            }
            iter_count += 1;
        }
        if binop_cst == 0 {
            // If {binop_cst} is 0, the loop should either execute a single time or loop
            // infinitely (since the increment is in the form of "i = i op binop_cst"
            // with op being an arithmetic or bitwise binop). If we didn't detect above
            // that it executes a single time, then we are in the latter case.
            return IterationCount::new();
        }
        // Trying to figure out an approximate number of iterations
        if matches!(binop_op, StaticCanonicalForLoopMatcherBinOp::Add) {
            if eq_3(
                cmp_op,
                AnyOfCmpOp::new(
                    Ptr::to(&mut CmpOp::UnsignedLessThan),
                    Ptr::to(&mut CmpOp::UnsignedLessThanOrEqual),
                    Ptr::to(&mut CmpOp::SignedLessThan),
                    Ptr::to(&mut CmpOp::SignedLessThanOrEqual),
                ),
            ) && init < max
                && !sub_will_overflow_i32(max, init)
                && loop_if_cond_is
            {
                // eg, for (int i = 0; i < 42; i += 2)
                if binop_cst < 0 {
                    // Will either loop forever or rely on underflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                // DCHECK(!div_will_overflow(max - init, binop_cst));
                let quotient: i32 = rt::div(max.wrapping_sub(init), binop_cst);
                // DCHECK_GE(quotient, 0);
                return IterationCount::approx(quotient as usize);
            }
            if eq_3(
                cmp_op,
                AnyOfCmpOp::new(
                    Ptr::to(&mut CmpOp::UnsignedGreaterThan),
                    Ptr::to(&mut CmpOp::UnsignedGreaterThanOrEqual),
                    Ptr::to(&mut CmpOp::SignedGreaterThan),
                    Ptr::to(&mut CmpOp::SignedGreaterThanOrEqual),
                ),
            ) && init > max
                && !sub_will_overflow_i32(max, init)
                && loop_if_cond_is
            {
                // eg, for (int i = 42; i > 0; i += -2)
                if binop_cst > 0 {
                    // Will either loop forever or rely on overflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if div_will_overflow_i32(max.wrapping_sub(init), binop_cst) {
                    return IterationCount::new();
                }
                let quotient: i32 = rt::div(max.wrapping_sub(init), binop_cst);
                // DCHECK_GE(quotient, 0);
                return IterationCount::approx(quotient as usize);
            }
            if matches!(cmp_op, CmpOp::Equal) && !sub_will_overflow_i32(max, init) && !loop_if_cond_is {
                // eg, for (int i = 0;  i != 42; i += 2)
                // or, for (int i = 42; i != 0;  i += -2)
                if init < max && binop_cst < 0 {
                    // Will either loop forever or rely on underflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if init > max && binop_cst > 0 {
                    // Will either loop forever or rely on overflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if div_will_overflow_i32(max.wrapping_sub(init), binop_cst) {
                    return IterationCount::new();
                }
                let remainder: i32 = rt::rem(max.wrapping_sub(init), binop_cst);
                if remainder != 0 {
                    // Will loop forever or rely on over/underflow wrap-around to eventually
                    // stop.
                    return IterationCount::new();
                }
                let quotient: i32 = rt::div(max.wrapping_sub(init), binop_cst);
                // DCHECK_GE(quotient, 0);
                return IterationCount::approx(quotient as usize);
            }
        }
        IterationCount::new()
    }

    pub unsafe fn count_iterations_impl_isize(
        &self,
        init: isize,
        max: isize,
        cmp_op: CmpOp,
        binop_cst: isize,
        binop_op: StaticCanonicalForLoopMatcherBinOp,
        binop_rep: WordRepresentation,
        loop_if_cond_is: bool,
    ) -> IterationCount {
        // DCHECK_EQ(std::is_unsigned_v<Int>, (cmp_op == CmpOp::kUnsignedLessThan || cmp_op ==
        //     CmpOp::UnsignedLessThanOrEqual || cmp_op == CmpOp::kUnsignedGreaterThan || cmp_op ==
        //     CmpOp::UnsignedGreaterThanOrEqual));
        // It's a bit hard to compute the number of iterations without some kind of
        // (simple) SMT solver, especially when taking overflows into account. Thus,
        // we just simulate the evolution of the loop counter: we repeatedly compute
        // `init binop_op binop_cst`, and compare the result with `max`. This is
        // somewhat inefficient, so it should only be done if `MAX_EXACT_ITER` is
        // small.
        // DCHECK_LE(MAX_EXACT_ITER, 10);
        let mut curr = init;
        let mut iter_count: usize = 0;
        while iter_count < Self::MAX_EXACT_ITER {
            if cmp_isize(curr, max, cmp_op) != loop_if_cond_is {
                return IterationCount::exact(iter_count);
            }
            let next = next_isize(curr, binop_cst, binop_op, binop_rep);
            if next.to_bool() {
                curr = *next.deref_mut();
            } else {
                // There was an overflow, bailing out.
                break;
            }
            iter_count += 1;
        }
        if binop_cst == 0 {
            // If {binop_cst} is 0, the loop should either execute a single time or loop
            // infinitely (since the increment is in the form of "i = i op binop_cst"
            // with op being an arithmetic or bitwise binop). If we didn't detect above
            // that it executes a single time, then we are in the latter case.
            return IterationCount::new();
        }
        // Trying to figure out an approximate number of iterations
        if matches!(binop_op, StaticCanonicalForLoopMatcherBinOp::Add) {
            if eq_3(
                cmp_op,
                AnyOfCmpOp::new(
                    Ptr::to(&mut CmpOp::UnsignedLessThan),
                    Ptr::to(&mut CmpOp::UnsignedLessThanOrEqual),
                    Ptr::to(&mut CmpOp::SignedLessThan),
                    Ptr::to(&mut CmpOp::SignedLessThanOrEqual),
                ),
            ) && init < max
                && !sub_will_overflow_isize(max, init)
                && loop_if_cond_is
            {
                // eg, for (int i = 0; i < 42; i += 2)
                if binop_cst < 0 {
                    // Will either loop forever or rely on underflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                // DCHECK(!div_will_overflow(max - init, binop_cst));
                let quotient: isize = rt::div(max.wrapping_sub(init), binop_cst);
                // DCHECK_GE(quotient, 0);
                return IterationCount::approx(quotient as usize);
            }
            if eq_3(
                cmp_op,
                AnyOfCmpOp::new(
                    Ptr::to(&mut CmpOp::UnsignedGreaterThan),
                    Ptr::to(&mut CmpOp::UnsignedGreaterThanOrEqual),
                    Ptr::to(&mut CmpOp::SignedGreaterThan),
                    Ptr::to(&mut CmpOp::SignedGreaterThanOrEqual),
                ),
            ) && init > max
                && !sub_will_overflow_isize(max, init)
                && loop_if_cond_is
            {
                // eg, for (int i = 42; i > 0; i += -2)
                if binop_cst > 0 {
                    // Will either loop forever or rely on overflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if div_will_overflow_isize(max.wrapping_sub(init), binop_cst) {
                    return IterationCount::new();
                }
                let quotient: isize = rt::div(max.wrapping_sub(init), binop_cst);
                // DCHECK_GE(quotient, 0);
                return IterationCount::approx(quotient as usize);
            }
            if matches!(cmp_op, CmpOp::Equal) && !sub_will_overflow_isize(max, init) && !loop_if_cond_is {
                // eg, for (int i = 0;  i != 42; i += 2)
                // or, for (int i = 42; i != 0;  i += -2)
                if init < max && binop_cst < 0 {
                    // Will either loop forever or rely on underflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if init > max && binop_cst > 0 {
                    // Will either loop forever or rely on overflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if div_will_overflow_isize(max.wrapping_sub(init), binop_cst) {
                    return IterationCount::new();
                }
                let remainder: isize = rt::rem(max.wrapping_sub(init), binop_cst);
                if remainder != 0 {
                    // Will loop forever or rely on over/underflow wrap-around to eventually
                    // stop.
                    return IterationCount::new();
                }
                let quotient: isize = rt::div(max.wrapping_sub(init), binop_cst);
                // DCHECK_GE(quotient, 0);
                return IterationCount::approx(quotient as usize);
            }
        }
        IterationCount::new()
    }

    pub unsafe fn count_iterations_impl_u32(
        &self,
        init: u32,
        max: u32,
        cmp_op: CmpOp,
        binop_cst: u32,
        binop_op: StaticCanonicalForLoopMatcherBinOp,
        binop_rep: WordRepresentation,
        loop_if_cond_is: bool,
    ) -> IterationCount {
        // DCHECK_EQ(std::is_unsigned_v<Int>, (cmp_op == CmpOp::kUnsignedLessThan || cmp_op ==
        //     CmpOp::UnsignedLessThanOrEqual || cmp_op == CmpOp::kUnsignedGreaterThan || cmp_op ==
        //     CmpOp::UnsignedGreaterThanOrEqual));
        // It's a bit hard to compute the number of iterations without some kind of
        // (simple) SMT solver, especially when taking overflows into account. Thus,
        // we just simulate the evolution of the loop counter: we repeatedly compute
        // `init binop_op binop_cst`, and compare the result with `max`. This is
        // somewhat inefficient, so it should only be done if `MAX_EXACT_ITER` is
        // small.
        // DCHECK_LE(MAX_EXACT_ITER, 10);
        let mut curr = init;
        let mut iter_count: usize = 0;
        while iter_count < Self::MAX_EXACT_ITER {
            if cmp_u32(curr, max, cmp_op) != loop_if_cond_is {
                return IterationCount::exact(iter_count);
            }
            let next = next_u32(curr, binop_cst, binop_op, binop_rep);
            if next.to_bool() {
                curr = *next.deref_mut();
            } else {
                // There was an overflow, bailing out.
                break;
            }
            iter_count += 1;
        }
        if binop_cst == 0 {
            // If {binop_cst} is 0, the loop should either execute a single time or loop
            // infinitely (since the increment is in the form of "i = i op binop_cst"
            // with op being an arithmetic or bitwise binop). If we didn't detect above
            // that it executes a single time, then we are in the latter case.
            return IterationCount::new();
        }
        // Trying to figure out an approximate number of iterations
        if matches!(binop_op, StaticCanonicalForLoopMatcherBinOp::Add) {
            if eq_3(
                cmp_op,
                AnyOfCmpOp::new(
                    Ptr::to(&mut CmpOp::UnsignedLessThan),
                    Ptr::to(&mut CmpOp::UnsignedLessThanOrEqual),
                    Ptr::to(&mut CmpOp::SignedLessThan),
                    Ptr::to(&mut CmpOp::SignedLessThanOrEqual),
                ),
            ) && init < max
                && !sub_will_overflow_u32(max, init)
                && loop_if_cond_is
            {
                // eg, for (int i = 0; i < 42; i += 2)
                if binop_cst < 0 {
                    // Will either loop forever or rely on underflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                // DCHECK(!div_will_overflow(max - init, binop_cst));
                let quotient = max.wrapping_sub(init) / binop_cst;
                // DCHECK_GE(quotient, 0);
                return IterationCount::approx(quotient as usize);
            }
            if eq_3(
                cmp_op,
                AnyOfCmpOp::new(
                    Ptr::to(&mut CmpOp::UnsignedGreaterThan),
                    Ptr::to(&mut CmpOp::UnsignedGreaterThanOrEqual),
                    Ptr::to(&mut CmpOp::SignedGreaterThan),
                    Ptr::to(&mut CmpOp::SignedGreaterThanOrEqual),
                ),
            ) && init > max
                && !sub_will_overflow_u32(max, init)
                && loop_if_cond_is
            {
                // eg, for (int i = 42; i > 0; i += -2)
                if binop_cst > 0 {
                    // Will either loop forever or rely on overflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if div_will_overflow(max.wrapping_sub(init), binop_cst) {
                    return IterationCount::new();
                }
                let quotient = max.wrapping_sub(init) / binop_cst;
                // DCHECK_GE(quotient, 0);
                return IterationCount::approx(quotient as usize);
            }
            if matches!(cmp_op, CmpOp::Equal) && !sub_will_overflow_u32(max, init) && !loop_if_cond_is {
                // eg, for (int i = 0;  i != 42; i += 2)
                // or, for (int i = 42; i != 0;  i += -2)
                if init < max && binop_cst < 0 {
                    // Will either loop forever or rely on underflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if init > max && binop_cst > 0 {
                    // Will either loop forever or rely on overflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if div_will_overflow(max.wrapping_sub(init), binop_cst) {
                    return IterationCount::new();
                }
                let remainder = max.wrapping_sub(init) % binop_cst;
                if remainder != 0 {
                    // Will loop forever or rely on over/underflow wrap-around to eventually
                    // stop.
                    return IterationCount::new();
                }
                let quotient = max.wrapping_sub(init) / binop_cst;
                // DCHECK_GE(quotient, 0);
                return IterationCount::approx(quotient as usize);
            }
        }
        IterationCount::new()
    }

    pub unsafe fn count_iterations_impl_usize(
        &self,
        init: usize,
        max: usize,
        cmp_op: CmpOp,
        binop_cst: usize,
        binop_op: StaticCanonicalForLoopMatcherBinOp,
        binop_rep: WordRepresentation,
        loop_if_cond_is: bool,
    ) -> IterationCount {
        // DCHECK_EQ(std::is_unsigned_v<Int>, (cmp_op == CmpOp::kUnsignedLessThan || cmp_op ==
        //     CmpOp::UnsignedLessThanOrEqual || cmp_op == CmpOp::kUnsignedGreaterThan || cmp_op ==
        //     CmpOp::UnsignedGreaterThanOrEqual));
        // It's a bit hard to compute the number of iterations without some kind of
        // (simple) SMT solver, especially when taking overflows into account. Thus,
        // we just simulate the evolution of the loop counter: we repeatedly compute
        // `init binop_op binop_cst`, and compare the result with `max`. This is
        // somewhat inefficient, so it should only be done if `MAX_EXACT_ITER` is
        // small.
        // DCHECK_LE(MAX_EXACT_ITER, 10);
        let mut curr = init;
        let mut iter_count: usize = 0;
        while iter_count < Self::MAX_EXACT_ITER {
            if cmp_usize(curr, max, cmp_op) != loop_if_cond_is {
                return IterationCount::exact(iter_count);
            }
            let next = next_usize(curr, binop_cst, binop_op, binop_rep);
            if next.to_bool() {
                curr = *next.deref_mut();
            } else {
                // There was an overflow, bailing out.
                break;
            }
            iter_count += 1;
        }
        if binop_cst == 0 {
            // If {binop_cst} is 0, the loop should either execute a single time or loop
            // infinitely (since the increment is in the form of "i = i op binop_cst"
            // with op being an arithmetic or bitwise binop). If we didn't detect above
            // that it executes a single time, then we are in the latter case.
            return IterationCount::new();
        }
        // Trying to figure out an approximate number of iterations
        if matches!(binop_op, StaticCanonicalForLoopMatcherBinOp::Add) {
            if eq_3(
                cmp_op,
                AnyOfCmpOp::new(
                    Ptr::to(&mut CmpOp::UnsignedLessThan),
                    Ptr::to(&mut CmpOp::UnsignedLessThanOrEqual),
                    Ptr::to(&mut CmpOp::SignedLessThan),
                    Ptr::to(&mut CmpOp::SignedLessThanOrEqual),
                ),
            ) && init < max
                && !sub_will_overflow_usize(max, init)
                && loop_if_cond_is
            {
                // eg, for (int i = 0; i < 42; i += 2)
                if binop_cst < 0 {
                    // Will either loop forever or rely on underflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                // DCHECK(!div_will_overflow(max - init, binop_cst));
                let quotient = max.wrapping_sub(init) / binop_cst;
                // DCHECK_GE(quotient, 0);
                return IterationCount::approx(quotient);
            }
            if eq_3(
                cmp_op,
                AnyOfCmpOp::new(
                    Ptr::to(&mut CmpOp::UnsignedGreaterThan),
                    Ptr::to(&mut CmpOp::UnsignedGreaterThanOrEqual),
                    Ptr::to(&mut CmpOp::SignedGreaterThan),
                    Ptr::to(&mut CmpOp::SignedGreaterThanOrEqual),
                ),
            ) && init > max
                && !sub_will_overflow_usize(max, init)
                && loop_if_cond_is
            {
                // eg, for (int i = 42; i > 0; i += -2)
                if binop_cst > 0 {
                    // Will either loop forever or rely on overflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if div_will_overflow(max.wrapping_sub(init), binop_cst) {
                    return IterationCount::new();
                }
                let quotient = max.wrapping_sub(init) / binop_cst;
                // DCHECK_GE(quotient, 0);
                return IterationCount::approx(quotient);
            }
            if matches!(cmp_op, CmpOp::Equal) && !sub_will_overflow_usize(max, init) && !loop_if_cond_is {
                // eg, for (int i = 0;  i != 42; i += 2)
                // or, for (int i = 42; i != 0;  i += -2)
                if init < max && binop_cst < 0 {
                    // Will either loop forever or rely on underflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if init > max && binop_cst > 0 {
                    // Will either loop forever or rely on overflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if div_will_overflow(max.wrapping_sub(init), binop_cst) {
                    return IterationCount::new();
                }
                let remainder = max.wrapping_sub(init) % binop_cst;
                if remainder != 0 {
                    // Will loop forever or rely on over/underflow wrap-around to eventually
                    // stop.
                    return IterationCount::new();
                }
                let quotient = max.wrapping_sub(init) / binop_cst;
                // DCHECK_GE(quotient, 0);
                return IterationCount::approx(quotient);
            }
        }
        IterationCount::new()
    }

    /// Returns true if the loop
    /// `for (i = initial_input, i cmp_op cmp_cst; i = i binop_op binop_cst)` has
    /// fewer than `max_iter` iterations.
    pub unsafe fn count_iterations(
        &self,
        cmp_cst: usize,
        cmp_op: CmpOp,
        initial_input: usize,
        binop_cst: usize,
        binop_op: StaticCanonicalForLoopMatcherBinOp,
        binop_rep: WordRepresentation,
        loop_if_cond_is: bool,
    ) -> IterationCount {
        match cmp_op {
            CmpOp::SignedLessThan
            | CmpOp::SignedLessThanOrEqual
            | CmpOp::SignedGreaterThan
            | CmpOp::SignedGreaterThanOrEqual
            | CmpOp::Equal => {
                if eq(binop_rep.base.base, WordRepresentation::word32().base.base) {
                    self.count_iterations_impl_i32(
                        initial_input as i32,
                        cmp_cst as i32,
                        cmp_op,
                        binop_cst as i32,
                        binop_op,
                        binop_rep,
                        loop_if_cond_is,
                    )
                } else {
                    rt::dcheck!(eq(binop_rep.base.base, WordRepresentation::word64().base.base));
                    self.count_iterations_impl_isize(
                        initial_input as isize,
                        cmp_cst as isize,
                        cmp_op,
                        binop_cst as isize,
                        binop_op,
                        binop_rep,
                        loop_if_cond_is,
                    )
                }
            }
            CmpOp::UnsignedLessThan
            | CmpOp::UnsignedLessThanOrEqual
            | CmpOp::UnsignedGreaterThan
            | CmpOp::UnsignedGreaterThanOrEqual => {
                if eq(binop_rep.base.base, WordRepresentation::word32().base.base) {
                    self.count_iterations_impl_u32(
                        initial_input as u32,
                        cmp_cst as u32,
                        cmp_op,
                        binop_cst as u32,
                        binop_op,
                        binop_rep,
                        loop_if_cond_is,
                    )
                } else {
                    rt::dcheck!(eq(binop_rep.base.base, WordRepresentation::word64().base.base));
                    self.count_iterations_impl_usize(
                        initial_input,
                        cmp_cst,
                        cmp_op,
                        binop_cst,
                        binop_op,
                        binop_rep,
                        loop_if_cond_is,
                    )
                }
            }
        }
    }

    #[inline]
    pub unsafe fn comparison_kind_to_cmp_op(kind: ComparisonOpKind) -> CmpOp {
        match kind {
            ComparisonOpKind::Equal => CmpOp::Equal,
            ComparisonOpKind::SignedLessThan => CmpOp::SignedLessThan,
            ComparisonOpKind::SignedLessThanOrEqual => CmpOp::SignedLessThanOrEqual,
            ComparisonOpKind::UnsignedLessThan => CmpOp::UnsignedLessThan,
            ComparisonOpKind::UnsignedLessThanOrEqual => CmpOp::UnsignedLessThanOrEqual,
        }
    }

    #[inline]
    pub unsafe fn invert_comparison_op(op: CmpOp) -> CmpOp {
        match op {
            CmpOp::Equal => CmpOp::Equal,
            CmpOp::SignedLessThan => CmpOp::SignedGreaterThan,
            CmpOp::SignedLessThanOrEqual => CmpOp::SignedGreaterThanOrEqual,
            CmpOp::UnsignedLessThan => CmpOp::UnsignedGreaterThan,
            CmpOp::UnsignedLessThanOrEqual => CmpOp::UnsignedGreaterThanOrEqual,
            CmpOp::SignedGreaterThan => CmpOp::SignedLessThan,
            CmpOp::SignedGreaterThanOrEqual => CmpOp::SignedLessThanOrEqual,
            CmpOp::UnsignedGreaterThan => CmpOp::UnsignedLessThan,
            CmpOp::UnsignedGreaterThanOrEqual => CmpOp::UnsignedLessThanOrEqual,
        }
    }
}
