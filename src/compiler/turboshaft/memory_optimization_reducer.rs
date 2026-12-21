// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/memory-optimization-reducer.cc, src/compiler/turboshaft/memory-optimization-reducer.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{
    CppHeapPointerTagRange, EXTERNAL_POINTER_INDEX_SHIFT, EXTERNAL_POINTER_PAYLOAD_MASK, EXTERNAL_POINTER_TAG_MASK,
    EXTERNAL_POINTER_TAG_SHIFT, HEAP_OBJECT_TAG, Internals, is_shared_external_pointer_type,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, OptionalMemoryAnalyzer, optional_2, optional_3};
use crate::lib::ostream::{print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::tuple::tuple_2;
use crate::src::base::container_utils::any_of;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow};
use crate::src::base::template_meta_programming::list::{List1AssemblerOpInterface, List1GraphVisitor, List1_2};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    AllocateDescriptor, FirstInvalidRegisterHelper_2, MAX_REGISTER_PARAMS, StaticCallInterfaceDescriptor,
    WasmAllocateSharedDescriptor,
};
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, MAX_REGULAR_HEAP_OBJECT_SIZE, StubCallMode,
};
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::utils;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerIfElseCascadeToSwitchReducer, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerMachineOptimizationReducerMemoryOptimizationReducer, AssemblerOpInterface,
    AssemblerOpInterfaceIfElseCascadeToSwitchReducer,
    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer, ConditionWithHint, EmitProjectionReducer,
    GOTO_DESTINATION, GraphEmitter, ReduceIfReachableConstant, ReduceIfReachableStore, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::copying_phase::{
    GraphVisitor, GraphVisitorMemoryOptimizationReducer, ReduceAllocate, ReduceLoadExternalPointer,
    ReduceMajorGcForCompilerTesting,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer;
use crate::src::compiler::turboshaft::index::{
    AnyOrNone, BlockIndex, CallTarget, ConstOrV, None_, OpIndex, OptionalOpIndex, V, Word32, Word64,
};
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::{
    Analyze, LateEscapeAnalysisReducerValueNumberingReducer,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::{Destroy, MachineOptimizationReducer};
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, ConstantOp, ConstantOpKind, GotoOp, IsSmiDecision, OPERATION_T_OPCODE,
    OP_MASK_T_MASK_72057589742960895, OpEffects, OpMaskT, Operation, OperationT, PhiOp, StoreOp, TSCallDescriptor,
    TaggedBitcastOp, WordBinopOp, WordBinopOpKind, decide_object_is_smi, print_op_index, should_skip_operation,
    successor_blocks,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, WordRepresentation, eq,
};
use crate::src::compiler::turboshaft::runtime_call_descriptors::RuntimeMajorGCForCompilerTesting;
use crate::src::compiler::turboshaft::sidetable::FixedBlockSidetable;
use crate::src::compiler::turboshaft::snapshot_table::Variable;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::{VariableReducer, VariableReducerMemoryOptimizationReducer};
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::optional::ne_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::FlagValues;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMapAllocateOp, ZoneAbslFlatHashMapU32AllocateOp, ZoneAbslFlatHashSetNone,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetAllocateOp, RawHashSetIteratorAllocateOpAllocateOp, RawHashSetIteratorAllocateOpU32, RawHashSetNone,
    RawHashSetU32AllocateOp, ne,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn value_needs_write_barrier(graph: Ptr<Graph>, value: Ptr<Operation>, isolate: Ptr<Isolate>) -> bool {
    if value.is_op_mask_t::<{ OP_MASK_T_MASK_72057589742960895 }, { OpMaskT::<TaggedBitcastOp, 0xffffff000000ff, 1126999418470480>::VALUE }>() {
        return false;
    } else {
        let constant = value.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
        if !constant.is_null() {
            if matches!(constant.kind, ConstantOpKind::HeapObject) {
                let mut root_index = RootIndex::UndefinedValue;
                if isolate.roots_table().is_root_handle(constant.handle(), root_index.p()) && RootsTable::is_immortal_immovable(root_index) {
                    return false;
                }
            } else if matches!(constant.kind, ConstantOpKind::Smi) {
                return false;
            }
        } else {
            let phi = value.try_cast::<PhiOp, { OperationT::<PhiOp>::OPCODE as u8 }>();
            if !phi.is_null() {
                if eq(phi.rep.base, RegisterRepresentation::tagged().base) {
                    return any_of(phi.inputs_phi_op(), move |input: OpIndex| -> bool {
                        let input_op = graph.get(input);
                        // If we have a Phi as the Phi's input, we give up to avoid infinite
                        // recursion.
                        if input_op.is::<{ OperationT::<PhiOp>::OPCODE as u8 }>() {
                            return true;
                        }
                        value_needs_write_barrier(graph, input_op, isolate)
                    });
                }
            }
        }
    }
    true
}

#[inline]
pub unsafe fn unwrap_allocate(graph: Ptr<Graph>, mut op: Ptr<Operation>) -> Ptr<AllocateOp> {
    loop {
        let allocate = op.try_cast::<AllocateOp, { OperationT::<AllocateOp>::OPCODE as u8 }>();
        if !allocate.is_null() {
            return allocate;
        } else {
            let bitcast = op.try_cast::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::OPCODE as u8 }>();
            if !bitcast.is_null() {
                op = graph.get(bitcast.input());
            } else {
                let binop = op.try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>();
                if !binop.is_null()
                    && utils::eq(
                        binop.kind,
                        utils::any_of::<tuple_2<Ptr<WordBinopOpKind>, Ptr<WordBinopOpKind>>>::new(
                            Ptr::to(&mut WordBinopOpKind::Add),
                            Ptr::to(&mut WordBinopOpKind::Sub),
                        ),
                    )
                {
                    op = graph.get(binop.left().base);
                } else {
                    return Ptr::null();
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
    pub data: Ptr<PipelineData>,
    pub phase_zone: Ptr<Zone>,
    pub input_graph: Ptr<Graph>,
    pub isolate: Ptr<Isolate>,
    pub allocation_folding: AllocationFolding,
    pub is_wasm: bool,
    pub block_states: FixedBlockSidetable<optional_3<MemoryAnalyzerBlockState>>,
    pub folded_into: ZoneAbslFlatHashMapAllocateOp,
    pub skipped_write_barriers: ZoneAbslFlatHashSetNone,
    pub reserved_size: ZoneAbslFlatHashMapU32AllocateOp,
    pub current_block: BlockIndex,
    pub state: MemoryAnalyzerBlockState,
    pub pipeline_kind: TurboshaftPipelineKind,
}

impl MemoryAnalyzer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.reserved_size.destroy();
        self.skipped_write_barriers.destroy();
        self.folded_into.destroy();
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AllocationFolding {
    DoAllocationFolding,
    DontAllocationFolding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryAnalyzerBlockState {
    pub last_allocation: Ptr<AllocateOp>,
    pub reserved_size: optional_2<u32>,
}

impl MemoryAnalyzerBlockState {
    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool {
        self.last_allocation != other.last_allocation || ne_u32(self.reserved_size.p(), other.reserved_size.p())
    }
}

impl MemoryAnalyzer {
    #[inline]
    pub unsafe fn construct(
        &self,
        data: Ptr<PipelineData>,
        phase_zone: Ptr<Zone>,
        input_graph: Ptr<Graph>,
        allocation_folding: AllocationFolding,
        is_wasm: bool,
    ) {
        self.m().data = data;
        self.m().phase_zone = phase_zone;
        self.m().input_graph = input_graph;
        self.m().isolate = self.data.isolate();
        self.m().allocation_folding = allocation_folding;
        self.m().is_wasm = is_wasm;
        self.m().block_states = FixedBlockSidetable::<optional_3<MemoryAnalyzerBlockState>>::new(
            self.input_graph.block_count() as usize,
            self.phase_zone,
        );
        self.folded_into.construct(self.phase_zone, 0);
        self.skipped_write_barriers.construct(self.phase_zone, 0);
        self.reserved_size.construct(self.phase_zone, 0);
        self.m().current_block = BlockIndex::with_id(0);
        self.m().state = MemoryAnalyzerBlockState::new();
        self.m().pipeline_kind = self.data.pipeline_kind();
    }
}

impl MemoryAnalyzerBlockState {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { last_allocation: Ptr::null(), reserved_size: optional_2::from_nullopt_t(NULLOPT) }
    }
}

impl MemoryAnalyzer {
    #[inline]
    pub unsafe fn is_part_of_last_allocation(&self, op: Ptr<Operation>) -> bool {
        let allocation = unwrap_allocate(self.input_graph, op);
        if allocation.is_null() {
            return false;
        }
        if self.state.last_allocation.is_null() {
            return false;
        }
        if !matches!(self.state.last_allocation.type_, AllocationType::Young) {
            return false;
        }
        if self.state.last_allocation == allocation {
            return true;
        }
        let it = RawHashSetAllocateOp::find_mut::<Ptr<AllocateOp>, map_slot_type<Ptr<AllocateOp>, Ptr<AllocateOp>>, ()>(
            &self.folded_into,
            allocation.p(),
        );
        if raw_hash_set::eq(
            it.p(),
            Ptr::to(&mut RawHashSetAllocateOp::end_mut::<map_slot_type<Ptr<AllocateOp>, Ptr<AllocateOp>>>(
                &self.folded_into,
            )),
        ) {
            return false;
        }
        it.arrow().second == self.state.last_allocation
    }

    #[inline]
    pub unsafe fn skip_write_barrier(&self, store: Ptr<StoreOp>) -> bool {
        let object = self.input_graph.get(store.base());
        let value = self.input_graph.get(store.value());
        let write_barrier_kind = store.write_barrier;
        if matches!(write_barrier_kind, WriteBarrierKind::NoWriteBarrier) {
            return false;
        }
        if !matches!(write_barrier_kind, WriteBarrierKind::AssertNoWriteBarrier) {
            // If we have {AssertNoWriteBarrier}, we cannot skip elimination
            // checks.
            if should_skip_optimization_step() {
                return false;
            }
        }
        if self.is_part_of_last_allocation(object) {
            return true;
        }
        if !value_needs_write_barrier(self.input_graph, value, self.isolate) {
            return true;
        }
        if FlagValues::DISABLE_WRITE_BARRIERS.to_value() {
            return true;
        }
        if matches!(write_barrier_kind, WriteBarrierKind::AssertNoWriteBarrier) {
            rt::object!(str_ = stringstream::construct());
            {
                rt::temp!(t, string);
                print_str(
                    print_string(
                        print_str(
                            print_op_index(
                                print_str(
                                    str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                    c"MemoryOptimizationReducer could not remove write barrier for operation\n  #".p(),
                                ),
                                self.input_graph.index(store.base.base.p()),
                            ),
                            c": ".p(),
                        ),
                        {
                            store.to_string(t.p());
                            t.live()
                        },
                    ),
                    c"\n".p(),
                );
            }
            {
                rt::temp!(t, string);
                str_.str(t.p());
                v8_fatal(c"%s".p(), rt::va!(t.live().c_str()))
            }
        }
        false
    }

    #[inline]
    pub unsafe fn is_folded_allocation(&self, op: V<AnyOrNone>) -> bool {
        RawHashSetAllocateOp::count::<Ptr<AllocateOp>, map_slot_type<Ptr<AllocateOp>, Ptr<AllocateOp>>>(
            &self.folded_into,
            Ptr::to(
                &mut self.input_graph.get(op.base).try_cast::<AllocateOp, { OperationT::<AllocateOp>::OPCODE as u8 }>(),
            ),
        ) != 0
    }

    #[inline]
    pub unsafe fn reserved_size(&self, alloc_: V<AnyOrNone>) -> optional_2<u32> {
        let it = RawHashSetU32AllocateOp::find_mut::<Ptr<AllocateOp>, map_slot_type<Ptr<AllocateOp>, u32>, ()>(
            &self.reserved_size,
            Ptr::to(
                &mut self
                    .input_graph
                    .get(alloc_.base)
                    .try_cast::<AllocateOp, { OperationT::<AllocateOp>::OPCODE as u8 }>(),
            ),
        );
        if ne(
            it.p(),
            Ptr::to(&mut RawHashSetU32AllocateOp::end_mut::<map_slot_type<Ptr<AllocateOp>, u32>>(&self.reserved_size)),
        ) {
            return optional_2::from_value_2(it.arrow().second);
        }
        optional_2::from_nullopt_t(NULLOPT)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryOptimizationReducer<Next> {
    pub base: Next,
    pub analyzer: OptionalMemoryAnalyzer,
    pub isolate: Ptr<Isolate>,
    pub allocate_builtin_descriptor: Ptr<TSCallDescriptor>,
    pub allocate_wasm_shared_builtin_descriptor: Ptr<TSCallDescriptor>,
    pub top: [optional_3<Variable>; 2],
    pub skipped_write_barrier_kind: WriteBarrierKind,
}

rt::derives!([Next: Copy] MemoryOptimizationReducer<Next>, base: Next);

impl MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>> {
    #[inline]
    pub unsafe fn construct(&self) {
        BranchEliminationReducer::<LateLoadEliminationReducer<WasmCodeCoverageReducer>>::construct(self);
        self.analyzer.construct();
        self.m().isolate = self.asm().data().isolate();
        self.m().allocate_builtin_descriptor = Ptr::null();
        self.m().allocate_wasm_shared_builtin_descriptor = Ptr::null();
        rt::construct_array(self.top.p().cast::<optional_3<Variable>>(), rt::len(self.top.p()), |e_1| {
            *e_1.m() = optional_3::<Variable>::new()
        });
        self.m().skipped_write_barrier_kind = if FlagValues::VERIFY_WRITE_BARRIERS.to_value() {
            WriteBarrierKind::SkippedWriteBarrier
        } else {
            WriteBarrierKind::NoWriteBarrier
        };
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.analyzer.destroy();
        BranchEliminationReducer::<LateLoadEliminationReducer<WasmCodeCoverageReducer>>::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    // TODO(dmercadier): Add static_assert that this is ran as part of a
    // CopyingPhase.

    #[inline]
    pub unsafe fn analyze(&self) {
        let info = self.asm().data().info();
        let mut is_wasm = info.is_wasm() || info.is_wasm_builtin();
        self.analyzer.emplace(
            Ptr::to(&mut self.asm().data()),
            Ptr::to(&mut self.asm().phase_zone()),
            self.asm().input_graph(),
            Ptr::to(&mut if info.allocation_folding() {
                AllocationFolding::DoAllocationFolding
            } else {
                AllocationFolding::DontAllocationFolding
            }),
            is_wasm.p(),
        );
        self.analyzer.arrow_mut().run();
        LateLoadEliminationReducer::<WasmCodeCoverageReducer>::analyze(self);
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store(&self, ig_index: V<None_>, store: Ptr<StoreOp>) -> V<None_> {
        if !matches!(store.write_barrier, WriteBarrierKind::AssertNoWriteBarrier) {
            // We cannot skip this optimization if we have to eliminate a
            // {AssertNoWriteBarrier}.
            if should_skip_optimization_step() {
                return V::from_op_index(UniformReducerAdapter::<
                    ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                >::reduce_input_graph_store::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    List1GraphVisitor,
                    LateEscapeAnalysisReducerValueNumberingReducer,
                    MemoryOptimizationReducer<
                        BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                    >,
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    List1GraphVisitor,
                >(self, ig_index.base, store));
            }
        }
        if RawHashSetNone::count::<V<None_>, V<None_>>(&self.analyzer.arrow_mut().skipped_write_barriers, ig_index.p())
            != 0
        {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).store_optional_op_index_atomic_memory_order(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<LateEscapeAnalysisReducerValueNumberingReducer>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(store.base(), -1), rt::base_after!(self.asm(), AssemblerData, GraphVisitor<LateEscapeAnalysisReducerValueNumberingReducer>).map_to_new_graph_optional_op_index::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(store.index(), -1), rt::base_after!(self.asm(), AssemblerData, GraphVisitor<LateEscapeAnalysisReducerValueNumberingReducer>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(store.value(), -1), store.kind, store.stored_rep, self.skipped_write_barrier_kind, store.memory_order(), store.offset, store.element_size_log2, store.maybe_initializing_or_transitioning, store.trusted_pointer_tag());
            return V::invalid();
        }
        // DCHECK_NE(store.write_barrier, WriteBarrierKind::AssertNoWriteBarrier);
        // Checking if we can realx a FullWriteBarrier into a PointerWriteBarrier.
        // Note that it's important to do this here in REDUCE_INPUT_GRAPH rather
        // than in a REDUCE method, since this allows decide_object_is_smi to see
        // Allocates from the input_graph (which don't exist in the output graph
        // since the current reducer lowers them).
        if matches!(store.write_barrier, WriteBarrierKind::FullWriteBarrier)
            && matches!(
                decide_object_is_smi(self.asm().input_graph(), V::from_op_index(store.value()), 0),
                IsSmiDecision::False
            )
        {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).store_optional_op_index_atomic_memory_order(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<LateEscapeAnalysisReducerValueNumberingReducer>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(store.base(), -1), rt::base_after!(self.asm(), AssemblerData, GraphVisitor<LateEscapeAnalysisReducerValueNumberingReducer>).map_to_new_graph_optional_op_index::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(store.index(), -1), rt::base_after!(self.asm(), AssemblerData, GraphVisitor<LateEscapeAnalysisReducerValueNumberingReducer>).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(store.value(), -1), store.kind, store.stored_rep, WriteBarrierKind::PointerWriteBarrier, store.memory_order(), store.offset, store.element_size_log2, store.maybe_initializing_or_transitioning, store.trusted_pointer_tag());
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_input_graph_store::<
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            List1GraphVisitor,
            LateEscapeAnalysisReducerValueNumberingReducer,
            MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            List1GraphVisitor,
        >(self, ig_index.base, store))
    }

    #[inline]
    pub unsafe fn reduce_allocate(
        &self,
        size: V<Word64>,
        mut type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> V<HeapObject> {
        // DCHECK_EQ(type, any_of(AllocationType::Young, AllocationType::Old, AllocationType::SharedOld));
        if matches!(type_, AllocationType::SharedOld) {
            // DCHECK_EQ(isolate, nullptr);  // Only possible in wasm.
            // DCHECK(analyzer->is_wasm);
            let allocate_builtin = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
            )
            .number_constant_f64(builtin::WasmAllocateInSharedHeap as f64)
            .base;
            let allocated = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
            )
            .call(
                V::from_op_index(allocate_builtin),
                initializer_list::of(&[
                    size.base,
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .smi_constant(Smi::from_int(alignment as i32))
                    .base,
                ]),
                self.allocate_wasm_shared_builtin_descriptor(),
                OpEffects::new().can_call_anything(),
            )
            .base;
            return V::from_op_index(allocated);
        }
        // DCHECK_EQ(alignment, TaggedAligned);
        if FlagValues::SINGLE_GENERATION.to_value() && matches!(type_, AllocationType::Young) {
            type_ = AllocationType::Old;
        }
        let top_address = V::<Word64>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
            )
            .isolate_field(if matches!(type_, AllocationType::Young) {
                IsolateFieldId::NewAllocationInfoTop
            } else {
                IsolateFieldId::OldAllocationInfoTop
            }),
        );
        if self.analyzer.arrow_mut().is_folded_allocation(self.asm().current_operation_origin()) {
            // DCHECK_NE(__ get_variable(top(type)), V<word_ptr>::invalid());
            let obj_addr = V::<Word64>::from_op_index(rt::base_after!(self.asm(), AssemblerData, VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer>).get_variable(self.top::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, LateEscapeAnalysisReducerValueNumberingReducer>(type_)));
            rt::base_after!(self.asm(), AssemblerData, VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer>).set_variable_emit_projection_reducer_wasm_code_coverage_reducer(self.top::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, LateEscapeAnalysisReducerValueNumberingReducer>(type_), rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_ptr_add(ConstOrV::from_op_index(rt::base_after!(self.asm(), AssemblerData, VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer>).get_variable(self.top::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, LateEscapeAnalysisReducerValueNumberingReducer>(type_))), ConstOrV::from_v(size)).base);
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).store_off_heap(top_address.base, rt::base_after!(self.asm(), AssemblerData, VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer>).get_variable(self.top::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, LateEscapeAnalysisReducerValueNumberingReducer>(type_)), MemoryRepresentation::uint_ptr(), 0);
            return rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
            )
            .bitcast_word_ptr_to_heap_object(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                )
                .word_ptr_add(
                    ConstOrV::from_v(obj_addr),
                    ConstOrV::from_v(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                        )
                        .int_ptr_constant(HEAP_OBJECT_TAG as isize),
                    ),
                ),
            );
        }
        rt::base_after!(self.asm(), AssemblerData, VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer>).set_variable_emit_projection_reducer_wasm_code_coverage_reducer(self.top::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, LateEscapeAnalysisReducerValueNumberingReducer>(type_), rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).load_off_heap(top_address.base, MemoryRepresentation::uint_ptr()));
        let allocate_builtin: V<CallTarget> = if !self.analyzer.arrow_mut().is_wasm {
            if matches!(type_, AllocationType::Young) {
                V::<CallTarget>::from_v_code(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .builtin_code(builtin::AllocateInYoungGeneration, self.isolate),
                )
            } else {
                V::<CallTarget>::from_v_code(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .builtin_code(builtin::AllocateInOldGeneration, self.isolate),
                )
            }
        } else {
            // This lowering is used by Wasm, where we compile isolate-independent
            // code. Builtin calls simply encode the target builtin ID, which will
            // be patched to the builtin's address later.
            if self.isolate.is_null() {
                let builtin: Builtin = if matches!(type_, AllocationType::Young) {
                    builtin::WasmAllocateInYoungGeneration
                } else {
                    builtin::WasmAllocateInOldGeneration
                };
                V::<CallTarget>::from_v_smi(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .smi_constant(Smi::from_enum_builtin(builtin)),
                )
            } else if matches!(type_, AllocationType::Young) {
                V::<CallTarget>::from_v_code(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .builtin_code(builtin::WasmAllocateInYoungGeneration, self.isolate),
                )
            } else {
                V::<CallTarget>::from_v_code(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .builtin_code(builtin::WasmAllocateInOldGeneration, self.isolate),
                )
            }
        };
        let call_runtime = self.asm().new_block();
        let done = self.asm().new_block();
        let limit_address = self
            .get_limit_address::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>(type_);
        // If the allocation size is not statically known or is known to be larger
        // than MAX_REGULAR_HEAP_OBJECT_SIZE, do not update {top(type)} in case of a
        // runtime call. This is needed because we cannot allocation-fold large and
        // normal-sized objects.
        let mut constant_size: usize = 0;
        if !rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
        )
        .matcher()
        .match_integral_word_constant_usize(
            V::from_v_word64_word_with_bits(size),
            WordRepresentation::word_ptr(),
            constant_size.p(),
            Ptr::null(),
        ) || constant_size > MAX_REGULAR_HEAP_OBJECT_SIZE as usize
        {
            let result = rt::base_after!(
                self.asm(),
                AssemblerData,
                VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer>
            )
            .new_loop_invariant_variable(RegisterRepresentation::tagged().base);
            if constant_size == 0 {
                // Check if we can do bump pointer allocation here.
                let top_value = V::<Word64>::from_op_index(rt::base_after!(self.asm(), AssemblerData, VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer>).get_variable(self.top::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, LateEscapeAnalysisReducerValueNumberingReducer>(type_)));
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer>
                )
                .set_variable_emit_projection_reducer_wasm_code_coverage_reducer(
                    result,
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .bitcast_word_ptr_to_heap_object(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                        )
                        .word_ptr_add(
                            ConstOrV::from_v(top_value),
                            ConstOrV::from_v(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                                )
                                .int_ptr_constant(HEAP_OBJECT_TAG as isize),
                            ),
                        ),
                    )
                    .base,
                );
                let new_top = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                )
                .word_ptr_add(ConstOrV::from_v(top_value), ConstOrV::from_v(size));
                let limit = V::<Word64>::from_op_index(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .load_off_heap(limit_address.base, MemoryRepresentation::uint_ptr()),
                );
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                )
                .goto_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                        )
                        .uint_ptr_less_than(
                            ConstOrV::<Word64, usize, optional_2<usize>>::from_v(new_top),
                            ConstOrV::<Word64, usize, optional_2<usize>>::from_v(limit),
                        ),
                        BranchHint::True,
                    ),
                    call_runtime,
                );
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                )
                .goto_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                        )
                        .uint_ptr_less_than(
                            ConstOrV::<Word64, usize, optional_2<usize>>::from_v(size),
                            ConstOrV::<Word64, usize, optional_2<usize>>::from_v(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                                )
                                .int_ptr_constant(MAX_REGULAR_HEAP_OBJECT_SIZE as isize),
                            ),
                        ),
                        BranchHint::True,
                    ),
                    call_runtime,
                );
                if FlagValues::VERIFY_WRITE_BARRIERS.to_value() {
                    self.set_last_young_allocation::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>(type_, top_value);
                }
                rt::base_after!(self.asm(), AssemblerData, VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer>).set_variable_emit_projection_reducer_wasm_code_coverage_reducer(self.top::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, LateEscapeAnalysisReducerValueNumberingReducer>(type_), new_top.base);
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                )
                .store_off_heap(top_address.base, new_top.base, MemoryRepresentation::uint_ptr(), 0);
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                )
                .goto(done);
            }
            if constant_size != 0 || self.asm().bind(call_runtime) {
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer>
                )
                .set_variable_emit_projection_reducer_wasm_code_coverage_reducer(
                    result,
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .call_heap_object(
                        allocate_builtin,
                        initializer_list::of(&[size.base]),
                        self.allocate_builtin_descriptor(),
                        OpEffects::new().can_allocate(),
                    )
                    .base,
                );
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                )
                .goto(done);
            }
            self.asm().bind_reachable(done);
            return V::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer>
                )
                .get_variable(result),
            );
        }
        let c = self.analyzer.arrow_mut().reserved_size(self.asm().current_operation_origin());
        let reservation_size: V<Word64> = if c.to_bool() {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
            )
            .uint_ptr_constant(*c.deref_mut() as usize)
        } else {
            size
        };
        // Check if we can do bump pointer allocation here.
        let reachable = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
        )
        .goto_if_not_word32(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
            )
            .uint_ptr_less_than(
                ConstOrV::from_v(size),
                ConstOrV::from_v(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .int_ptr_constant(MAX_REGULAR_HEAP_OBJECT_SIZE as isize),
                ),
            ),
            call_runtime,
            BranchHint::True,
        ) != GOTO_DESTINATION;
        if reachable {
            let limit = V::<Word64>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                )
                .load_off_heap(limit_address.base, MemoryRepresentation::uint_ptr()),
            );
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).branch_word32(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).uint_ptr_less_than(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_ptr_add(ConstOrV::from_op_index(rt::base_after!(self.asm(), AssemblerData, VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer>).get_variable(self.top::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, LateEscapeAnalysisReducerValueNumberingReducer>(type_))), ConstOrV::from_v(reservation_size))), ConstOrV::from_v(limit)), done, call_runtime, BranchHint::True);
        }
        // Call the runtime if bump pointer area exhausted.
        if self.asm().bind(call_runtime) {
            let allocated = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
            )
            .call_heap_object(
                allocate_builtin,
                initializer_list::of(&[reservation_size.base]),
                self.allocate_builtin_descriptor(),
                OpEffects::new().can_allocate(),
            );
            rt::base_after!(self.asm(), AssemblerData, VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer>).set_variable_emit_projection_reducer_wasm_code_coverage_reducer(self.top::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, LateEscapeAnalysisReducerValueNumberingReducer>(type_), rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_ptr_sub(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).bitcast_heap_object_to_word_ptr(allocated)), ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).int_ptr_constant(HEAP_OBJECT_TAG as isize))).base);
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
            )
            .goto(done);
        }
        self.asm().bind_reachable(done);
        // Compute the new top and write it back.
        let obj_addr = V::<Word64>::from_op_index(rt::base_after!(self.asm(), AssemblerData, VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer>).get_variable(self.top::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, LateEscapeAnalysisReducerValueNumberingReducer>(type_)));
        if FlagValues::VERIFY_WRITE_BARRIERS.to_value() {
            self.set_last_young_allocation::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>(type_, obj_addr);
        }
        rt::base_after!(self.asm(), AssemblerData, VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer>).set_variable_emit_projection_reducer_wasm_code_coverage_reducer(self.top::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, LateEscapeAnalysisReducerValueNumberingReducer>(type_), rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_ptr_add(ConstOrV::from_op_index(rt::base_after!(self.asm(), AssemblerData, VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer>).get_variable(self.top::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, LateEscapeAnalysisReducerValueNumberingReducer>(type_))), ConstOrV::from_v(size)).base);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).store_off_heap(top_address.base, rt::base_after!(self.asm(), AssemblerData, VariableReducer<LateEscapeAnalysisReducerValueNumberingReducer>).get_variable(self.top::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, LateEscapeAnalysisReducerValueNumberingReducer>(type_)), MemoryRepresentation::uint_ptr(), 0);
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
        )
        .bitcast_word_ptr_to_heap_object(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
            )
            .word_ptr_add(
                ConstOrV::from_v(obj_addr),
                ConstOrV::from_v(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .int_ptr_constant(HEAP_OBJECT_TAG as isize),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_load_external_pointer(
        &self,
        handle: V<Word32>,
        tag_range: CppHeapPointerTagRange,
    ) -> V<Word64> {
        // Decode loaded external pointer.
        let table_address: V<Word64> = if is_shared_external_pointer_type(tag_range) {
            let table_address_address = V::<Word64>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                )
                .isolate_field(IsolateFieldId::SharedExternalPointerTable),
            );
            V::<Word64>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                )
                .load_off_heap(table_address_address.base, MemoryRepresentation::uint_ptr()),
            )
        } else {
            V::<Word64>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                )
                .isolate_field(IsolateFieldId::ExternalPointerTable),
            )
        };
        let table = V::<Word64>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
            )
            .load_off_heap_i32(
                table_address.base,
                Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET,
                MemoryRepresentation::uint_ptr(),
            ),
        );
        let index = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
        )
        .word32_shift_right_logical(
            ConstOrV::from_v(handle),
            <ConstOrV<Word32, u32>>::new(EXTERNAL_POINTER_INDEX_SHIFT),
        );
        let pointer = V::<Word64>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
            )
            .load_off_heap_optional_op_index(
                table.base,
                OptionalOpIndex::from_op_index(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .change_uint32_to_uint64(ConstOrV::from_v(index))
                    .base,
                ),
                0,
                MemoryRepresentation::uint64(),
            ),
        );
        // We don't expect to see empty fields here. If this is ever needed,
        // consider using an dedicated empty value entry for those tags instead
        // (i.e. an entry with the right tag and nullptr payload).
        // DCHECK(!external_pointer_can_be_empty(tag_range));
        let done = self.asm().new_block();
        if tag_range.size() == 1 {
            // The common and simple case: we expect a specific tag.
            let mut tag_bits = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
            )
            .word64_bitwise_and(
                ConstOrV::from_v(pointer),
                ConstOrV::<Word64, usize, optional_2<usize>>::new(EXTERNAL_POINTER_TAG_MASK),
            );
            tag_bits = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
            )
            .word64_shift_right_logical(
                ConstOrV::from_v(tag_bits),
                <ConstOrV<Word32, u32>>::new(EXTERNAL_POINTER_TAG_SHIFT as u32),
            );
            let tag = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
            )
            .truncate_word64_to_word32(ConstOrV::from_v(tag_bits));
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
            )
            .goto_if_word32(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                )
                .word32_equal(ConstOrV::from_v(tag), <ConstOrV<Word32, u32>>::new(tag_range.first as u32)),
                done,
                BranchHint::True,
            );
            // TODO(saelo): it would be nicer to abort here with
            // AbortReason::ExternalPointerTagMismatch. That might require adding a
            // builtin call here though, which is not currently available.
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
            )
            .unreachable();
        } else {
            // Not currently supported. Implement once needed.
            // DCHECK_NE(tag_range, ANY_EXTERNAL_POINTER_TAG_RANGE);
            unreachable!();
        }
        self.asm().bind_reachable(done);
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
        )
        .word64_bitwise_and(
            ConstOrV::from_v(pointer),
            ConstOrV::<Word64, usize, optional_2<usize>>::new(EXTERNAL_POINTER_PAYLOAD_MASK),
        )
    }

    #[inline]
    pub unsafe fn reduce_major_gc_for_compiler_testing(&self) -> V<None_> {
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
        )
        .call_runtime::<RuntimeMajorGCForCompilerTesting, _, Object, 0, false, ()>(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
            )
            .no_context_constant(),
            Ptr::to(&mut NoArguments { _empty: 0 }),
        );
        V::invalid()
    }

    #[inline]
    pub unsafe fn allocate_builtin_descriptor(&self) -> Ptr<TSCallDescriptor> {
        if self.allocate_builtin_descriptor.is_null() {
            self.m().allocate_builtin_descriptor =
                create_allocate_builtin_descriptor(self.asm().graph_zone(), self.isolate);
        }
        self.allocate_builtin_descriptor
    }

    #[inline]
    pub unsafe fn allocate_wasm_shared_builtin_descriptor(&self) -> Ptr<TSCallDescriptor> {
        if self.allocate_wasm_shared_builtin_descriptor.is_null() {
            self.m().allocate_wasm_shared_builtin_descriptor =
                create_allocate_wasm_shared_builtin_descriptor(self.asm().graph_zone(), self.isolate);
        }
        self.allocate_wasm_shared_builtin_descriptor
    }
}

impl
    MemoryOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >::construct(self);
        self.analyzer.construct();
        self.m().isolate = self.asm().data().isolate();
        self.m().allocate_builtin_descriptor = Ptr::null();
        self.m().allocate_wasm_shared_builtin_descriptor = Ptr::null();
        rt::construct_array(self.top.p().cast::<optional_3<Variable>>(), rt::len(self.top.p()), |e_1| {
            *e_1.m() = optional_3::<Variable>::new()
        });
        self.m().skipped_write_barrier_kind = if FlagValues::VERIFY_WRITE_BARRIERS.to_value() {
            WriteBarrierKind::SkippedWriteBarrier
        } else {
            WriteBarrierKind::NoWriteBarrier
        };
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.analyzer.destroy();
        EmitProjectionReducer::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerMachineOptimizationReducerMemoryOptimizationReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn analyze(&self) {
        let info = self.asm().data().info();
        let mut is_wasm = info.is_wasm() || info.is_wasm_builtin();
        self.analyzer.emplace(
            Ptr::to(&mut self.asm().data()),
            Ptr::to(&mut self.asm().phase_zone()),
            self.asm().input_graph(),
            Ptr::to(&mut if info.allocation_folding() {
                AllocationFolding::DoAllocationFolding
            } else {
                AllocationFolding::DontAllocationFolding
            }),
            is_wasm.p(),
        );
        self.analyzer.arrow_mut().run();
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store(&self, ig_index: V<None_>, store: Ptr<StoreOp>) -> V<None_> {
        if !matches!(store.write_barrier, WriteBarrierKind::AssertNoWriteBarrier) {
            // We cannot skip this optimization if we have to eliminate a
            // {AssertNoWriteBarrier}.
            if should_skip_optimization_step() {
                return V::from_op_index(UniformReducerAdapter::<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >::reduce_input_graph_store::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    List1AssemblerOpInterface,
                    MachineOptimizationReducer<
                        MemoryOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                >,
                            >,
                        >,
                    >,
                    MemoryOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                    >,
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    List1AssemblerOpInterface,
                >(self, ig_index.base, store));
            }
        }
        if RawHashSetNone::count::<V<None_>, V<None_>>(&self.analyzer.arrow_mut().skipped_write_barriers, ig_index.p())
            != 0
        {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).store_optional_op_index_atomic_memory_order(rt::base_after!(self.asm(), AssemblerData, GraphVisitorMemoryOptimizationReducer).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(store.base(), -1), rt::base_after!(self.asm(), AssemblerData, GraphVisitorMemoryOptimizationReducer).map_to_new_graph_optional_op_index::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(store.index(), -1), rt::base_after!(self.asm(), AssemblerData, GraphVisitorMemoryOptimizationReducer).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(store.value(), -1), store.kind, store.stored_rep, self.skipped_write_barrier_kind, store.memory_order(), store.offset, store.element_size_log2, store.maybe_initializing_or_transitioning, store.trusted_pointer_tag());
            return V::invalid();
        }
        // DCHECK_NE(store.write_barrier, WriteBarrierKind::AssertNoWriteBarrier);
        // Checking if we can realx a FullWriteBarrier into a PointerWriteBarrier.
        // Note that it's important to do this here in REDUCE_INPUT_GRAPH rather
        // than in a REDUCE method, since this allows decide_object_is_smi to see
        // Allocates from the input_graph (which don't exist in the output graph
        // since the current reducer lowers them).
        if matches!(store.write_barrier, WriteBarrierKind::FullWriteBarrier)
            && matches!(
                decide_object_is_smi(self.asm().input_graph(), V::from_op_index(store.value()), 0),
                IsSmiDecision::False
            )
        {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).store_optional_op_index_atomic_memory_order(rt::base_after!(self.asm(), AssemblerData, GraphVisitorMemoryOptimizationReducer).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(store.base(), -1), rt::base_after!(self.asm(), AssemblerData, GraphVisitorMemoryOptimizationReducer).map_to_new_graph_optional_op_index::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(store.index(), -1), rt::base_after!(self.asm(), AssemblerData, GraphVisitorMemoryOptimizationReducer).map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(store.value(), -1), store.kind, store.stored_rep, WriteBarrierKind::PointerWriteBarrier, store.memory_order(), store.offset, store.element_size_log2, store.maybe_initializing_or_transitioning, store.trusted_pointer_tag());
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >::reduce_input_graph_store::<
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            List1AssemblerOpInterface,
            MachineOptimizationReducer<
                MemoryOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                >,
            >,
            MemoryOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
            >,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            List1AssemblerOpInterface,
        >(self, ig_index.base, store))
    }

    #[inline]
    pub unsafe fn reduce_allocate(
        &self,
        size: V<Word64>,
        mut type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> V<HeapObject> {
        // DCHECK_EQ(type, any_of(AllocationType::Young, AllocationType::Old, AllocationType::SharedOld));
        if matches!(type_, AllocationType::SharedOld) {
            // DCHECK_EQ(isolate, nullptr);  // Only possible in wasm.
            // DCHECK(analyzer->is_wasm);
            let allocate_builtin = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
            )
            .number_constant_f64(builtin::WasmAllocateInSharedHeap as f64)
            .base;
            let allocated = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
            )
            .call(
                V::from_op_index(allocate_builtin),
                initializer_list::of(&[
                    size.base,
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .smi_constant(Smi::from_int(alignment as i32))
                    .base,
                ]),
                self.allocate_wasm_shared_builtin_descriptor(),
                OpEffects::new().can_call_anything(),
            )
            .base;
            return V::from_op_index(allocated);
        }
        // DCHECK_EQ(alignment, TaggedAligned);
        if FlagValues::SINGLE_GENERATION.to_value() && matches!(type_, AllocationType::Young) {
            type_ = AllocationType::Old;
        }
        let top_address = V::<Word64>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
            )
            .isolate_field(if matches!(type_, AllocationType::Young) {
                IsolateFieldId::NewAllocationInfoTop
            } else {
                IsolateFieldId::OldAllocationInfoTop
            }),
        );
        if self.analyzer.arrow_mut().is_folded_allocation(self.asm().current_operation_origin()) {
            // DCHECK_NE(__ get_variable(top(type)), V<word_ptr>::invalid());
            let obj_addr = V::<Word64>::from_op_index(rt::base_after!(self.asm(), AssemblerData, VariableReducerMemoryOptimizationReducer).get_variable(self.top::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>>>(type_)));
            rt::base_after!(self.asm(), AssemblerData, VariableReducerMemoryOptimizationReducer).set_variable_graph_emitter_machine_optimization_reducer_memory_optimization_reducer(self.top::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>>>(type_), rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_ptr_add(ConstOrV::from_op_index(rt::base_after!(self.asm(), AssemblerData, VariableReducerMemoryOptimizationReducer).get_variable(self.top::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>>>(type_))), ConstOrV::from_v(size)).base);
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).store_off_heap(top_address.base, rt::base_after!(self.asm(), AssemblerData, VariableReducerMemoryOptimizationReducer).get_variable(self.top::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>>>(type_)), MemoryRepresentation::uint_ptr(), 0);
            return rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
            )
            .bitcast_word_ptr_to_heap_object(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                )
                .word_ptr_add(
                    ConstOrV::from_v(obj_addr),
                    ConstOrV::from_v(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                        )
                        .int_ptr_constant(HEAP_OBJECT_TAG as isize),
                    ),
                ),
            );
        }
        rt::base_after!(self.asm(), AssemblerData, VariableReducerMemoryOptimizationReducer)
            .set_variable_graph_emitter_machine_optimization_reducer_memory_optimization_reducer(
                self.top::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, MachineOptimizationReducer<
                    MemoryOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                    >,
                >>(type_),
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                )
                .load_off_heap(top_address.base, MemoryRepresentation::uint_ptr()),
            );
        let allocate_builtin: V<CallTarget> = if !self.analyzer.arrow_mut().is_wasm {
            if matches!(type_, AllocationType::Young) {
                V::<CallTarget>::from_v_code(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .builtin_code(builtin::AllocateInYoungGeneration, self.isolate),
                )
            } else {
                V::<CallTarget>::from_v_code(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .builtin_code(builtin::AllocateInOldGeneration, self.isolate),
                )
            }
        } else {
            // This lowering is used by Wasm, where we compile isolate-independent
            // code. Builtin calls simply encode the target builtin ID, which will
            // be patched to the builtin's address later.
            if self.isolate.is_null() {
                let builtin: Builtin = if matches!(type_, AllocationType::Young) {
                    builtin::WasmAllocateInYoungGeneration
                } else {
                    builtin::WasmAllocateInOldGeneration
                };
                V::<CallTarget>::from_v_smi(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .smi_constant(Smi::from_enum_builtin(builtin)),
                )
            } else if matches!(type_, AllocationType::Young) {
                V::<CallTarget>::from_v_code(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .builtin_code(builtin::WasmAllocateInYoungGeneration, self.isolate),
                )
            } else {
                V::<CallTarget>::from_v_code(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .builtin_code(builtin::WasmAllocateInOldGeneration, self.isolate),
                )
            }
        };
        let call_runtime = self.asm().new_block();
        let done = self.asm().new_block();
        let limit_address = self.get_limit_address::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1AssemblerOpInterface>(type_);
        // If the allocation size is not statically known or is known to be larger
        // than MAX_REGULAR_HEAP_OBJECT_SIZE, do not update {top(type)} in case of a
        // runtime call. This is needed because we cannot allocation-fold large and
        // normal-sized objects.
        let mut constant_size: usize = 0;
        if !rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
        )
        .matcher()
        .match_integral_word_constant_usize(
            V::from_v_word64_word_with_bits(size),
            WordRepresentation::word_ptr(),
            constant_size.p(),
            Ptr::null(),
        ) || constant_size > MAX_REGULAR_HEAP_OBJECT_SIZE as usize
        {
            let result = rt::base_after!(self.asm(), AssemblerData, VariableReducerMemoryOptimizationReducer)
                .new_loop_invariant_variable(RegisterRepresentation::tagged().base);
            if constant_size == 0 {
                // Check if we can do bump pointer allocation here.
                let top_value = V::<Word64>::from_op_index(rt::base_after!(self.asm(), AssemblerData, VariableReducerMemoryOptimizationReducer).get_variable(self.top::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>>>(type_)));
                rt::base_after!(self.asm(), AssemblerData, VariableReducerMemoryOptimizationReducer)
                    .set_variable_graph_emitter_machine_optimization_reducer_memory_optimization_reducer(
                        result,
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                        )
                        .bitcast_word_ptr_to_heap_object(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                            )
                            .word_ptr_add(
                                ConstOrV::from_v(top_value),
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                                    )
                                    .int_ptr_constant(HEAP_OBJECT_TAG as isize),
                                ),
                            ),
                        )
                        .base,
                    );
                let new_top = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                )
                .word_ptr_add(ConstOrV::from_v(top_value), ConstOrV::from_v(size));
                let limit = V::<Word64>::from_op_index(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .load_off_heap(limit_address.base, MemoryRepresentation::uint_ptr()),
                );
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                )
                .goto_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                        )
                        .uint_ptr_less_than(
                            ConstOrV::<Word64, usize, optional_2<usize>>::from_v(new_top),
                            ConstOrV::<Word64, usize, optional_2<usize>>::from_v(limit),
                        ),
                        BranchHint::True,
                    ),
                    call_runtime,
                );
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                )
                .goto_if_not(
                    ConditionWithHint::new(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                        )
                        .uint_ptr_less_than(
                            ConstOrV::<Word64, usize, optional_2<usize>>::from_v(size),
                            ConstOrV::<Word64, usize, optional_2<usize>>::from_v(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                                )
                                .int_ptr_constant(MAX_REGULAR_HEAP_OBJECT_SIZE as isize),
                            ),
                        ),
                        BranchHint::True,
                    ),
                    call_runtime,
                );
                if FlagValues::VERIFY_WRITE_BARRIERS.to_value() {
                    self.set_last_young_allocation::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1AssemblerOpInterface>(type_, top_value);
                }
                rt::base_after!(self.asm(), AssemblerData, VariableReducerMemoryOptimizationReducer).set_variable_graph_emitter_machine_optimization_reducer_memory_optimization_reducer(self.top::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>>>(type_), new_top.base);
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                )
                .store_off_heap(top_address.base, new_top.base, MemoryRepresentation::uint_ptr(), 0);
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                )
                .goto(done);
            }
            if constant_size != 0 || self.asm().bind(call_runtime) {
                rt::base_after!(self.asm(), AssemblerData, VariableReducerMemoryOptimizationReducer)
                    .set_variable_graph_emitter_machine_optimization_reducer_memory_optimization_reducer(
                        result,
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                        )
                        .call_heap_object(
                            allocate_builtin,
                            initializer_list::of(&[size.base]),
                            self.allocate_builtin_descriptor(),
                            OpEffects::new().can_allocate(),
                        )
                        .base,
                    );
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                )
                .goto(done);
            }
            self.asm().bind_reachable(done);
            return V::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, VariableReducerMemoryOptimizationReducer)
                    .get_variable(result),
            );
        }
        let c = self.analyzer.arrow_mut().reserved_size(self.asm().current_operation_origin());
        let reservation_size: V<Word64> = if c.to_bool() {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
            )
            .uint_ptr_constant(*c.deref_mut() as usize)
        } else {
            size
        };
        // Check if we can do bump pointer allocation here.
        let reachable = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
        )
        .goto_if_not_word32(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
            )
            .uint_ptr_less_than(
                ConstOrV::from_v(size),
                ConstOrV::from_v(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .int_ptr_constant(MAX_REGULAR_HEAP_OBJECT_SIZE as isize),
                ),
            ),
            call_runtime,
            BranchHint::True,
        ) != GOTO_DESTINATION;
        if reachable {
            let limit = V::<Word64>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                )
                .load_off_heap(limit_address.base, MemoryRepresentation::uint_ptr()),
            );
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).branch_word32(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).uint_ptr_less_than(ConstOrV::from_v(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_ptr_add(ConstOrV::from_op_index(rt::base_after!(self.asm(), AssemblerData, VariableReducerMemoryOptimizationReducer).get_variable(self.top::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>>>(type_))), ConstOrV::from_v(reservation_size))), ConstOrV::from_v(limit)), done, call_runtime, BranchHint::True);
        }
        // Call the runtime if bump pointer area exhausted.
        if self.asm().bind(call_runtime) {
            let allocated = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
            )
            .call_heap_object(
                allocate_builtin,
                initializer_list::of(&[reservation_size.base]),
                self.allocate_builtin_descriptor(),
                OpEffects::new().can_allocate(),
            );
            rt::base_after!(self.asm(), AssemblerData, VariableReducerMemoryOptimizationReducer)
                .set_variable_graph_emitter_machine_optimization_reducer_memory_optimization_reducer(
                self.top::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, MachineOptimizationReducer<
                    MemoryOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                    >,
                >>(type_),
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                )
                .word_ptr_sub(
                    ConstOrV::from_v(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                        )
                        .bitcast_heap_object_to_word_ptr(allocated),
                    ),
                    ConstOrV::from_v(
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                        )
                        .int_ptr_constant(HEAP_OBJECT_TAG as isize),
                    ),
                )
                .base,
            );
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
            )
            .goto(done);
        }
        self.asm().bind_reachable(done);
        // Compute the new top and write it back.
        let obj_addr = V::<Word64>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, VariableReducerMemoryOptimizationReducer).get_variable(
                self.top::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, MachineOptimizationReducer<
                    MemoryOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                    >,
                >>(type_),
            ),
        );
        if FlagValues::VERIFY_WRITE_BARRIERS.to_value() {
            self.set_last_young_allocation::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1AssemblerOpInterface>(type_, obj_addr);
        }
        rt::base_after!(self.asm(), AssemblerData, VariableReducerMemoryOptimizationReducer).set_variable_graph_emitter_machine_optimization_reducer_memory_optimization_reducer(self.top::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>>>(type_), rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_ptr_add(ConstOrV::from_op_index(rt::base_after!(self.asm(), AssemblerData, VariableReducerMemoryOptimizationReducer).get_variable(self.top::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>>>(type_))), ConstOrV::from_v(size)).base);
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
        )
        .store_off_heap(
            top_address.base,
            rt::base_after!(self.asm(), AssemblerData, VariableReducerMemoryOptimizationReducer).get_variable(
                self.top::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, MachineOptimizationReducer<
                    MemoryOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                    >,
                >>(type_),
            ),
            MemoryRepresentation::uint_ptr(),
            0,
        );
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
        )
        .bitcast_word_ptr_to_heap_object(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
            )
            .word_ptr_add(
                ConstOrV::from_v(obj_addr),
                ConstOrV::from_v(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .int_ptr_constant(HEAP_OBJECT_TAG as isize),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_load_external_pointer(
        &self,
        handle: V<Word32>,
        tag_range: CppHeapPointerTagRange,
    ) -> V<Word64> {
        // Decode loaded external pointer.
        let table_address: V<Word64> = if is_shared_external_pointer_type(tag_range) {
            let table_address_address = V::<Word64>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                )
                .isolate_field(IsolateFieldId::SharedExternalPointerTable),
            );
            V::<Word64>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                )
                .load_off_heap(table_address_address.base, MemoryRepresentation::uint_ptr()),
            )
        } else {
            V::<Word64>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                )
                .isolate_field(IsolateFieldId::ExternalPointerTable),
            )
        };
        let table = V::<Word64>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
            )
            .load_off_heap_i32(
                table_address.base,
                Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET,
                MemoryRepresentation::uint_ptr(),
            ),
        );
        let index = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
        )
        .word32_shift_right_logical(
            ConstOrV::from_v(handle),
            <ConstOrV<Word32, u32>>::new(EXTERNAL_POINTER_INDEX_SHIFT),
        );
        let pointer = V::<Word64>::from_op_index(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
            )
            .load_off_heap_optional_op_index(
                table.base,
                OptionalOpIndex::from_op_index(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .change_uint32_to_uint64(ConstOrV::from_v(index))
                    .base,
                ),
                0,
                MemoryRepresentation::uint64(),
            ),
        );
        // We don't expect to see empty fields here. If this is ever needed,
        // consider using an dedicated empty value entry for those tags instead
        // (i.e. an entry with the right tag and nullptr payload).
        // DCHECK(!external_pointer_can_be_empty(tag_range));
        let done = self.asm().new_block();
        if tag_range.size() == 1 {
            // The common and simple case: we expect a specific tag.
            let mut tag_bits = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
            )
            .word64_bitwise_and(
                ConstOrV::from_v(pointer),
                ConstOrV::<Word64, usize, optional_2<usize>>::new(EXTERNAL_POINTER_TAG_MASK),
            );
            tag_bits = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
            )
            .word64_shift_right_logical(
                ConstOrV::from_v(tag_bits),
                <ConstOrV<Word32, u32>>::new(EXTERNAL_POINTER_TAG_SHIFT as u32),
            );
            let tag = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
            )
            .truncate_word64_to_word32(ConstOrV::from_v(tag_bits));
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
            )
            .goto_if_word32(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                )
                .word32_equal(ConstOrV::from_v(tag), <ConstOrV<Word32, u32>>::new(tag_range.first as u32)),
                done,
                BranchHint::True,
            );
            // TODO(saelo): it would be nicer to abort here with
            // AbortReason::ExternalPointerTagMismatch. That might require adding a
            // builtin call here though, which is not currently available.
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
            )
            .unreachable();
        } else {
            // Not currently supported. Implement once needed.
            // DCHECK_NE(tag_range, ANY_EXTERNAL_POINTER_TAG_RANGE);
            unreachable!();
        }
        self.asm().bind_reachable(done);
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
        )
        .word64_bitwise_and(
            ConstOrV::from_v(pointer),
            ConstOrV::<Word64, usize, optional_2<usize>>::new(EXTERNAL_POINTER_PAYLOAD_MASK),
        )
    }

    #[inline]
    pub unsafe fn reduce_major_gc_for_compiler_testing(&self) -> V<None_> {
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
        )
        .call_runtime::<RuntimeMajorGCForCompilerTesting, _, Object, 0, false, ()>(
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
            )
            .no_context_constant(),
            Ptr::to(&mut NoArguments { _empty: 0 }),
        );
        V::invalid()
    }

    #[inline]
    pub unsafe fn allocate_builtin_descriptor(&self) -> Ptr<TSCallDescriptor> {
        if self.allocate_builtin_descriptor.is_null() {
            self.m().allocate_builtin_descriptor =
                create_allocate_builtin_descriptor(self.asm().graph_zone(), self.isolate);
        }
        self.allocate_builtin_descriptor
    }

    #[inline]
    pub unsafe fn allocate_wasm_shared_builtin_descriptor(&self) -> Ptr<TSCallDescriptor> {
        if self.allocate_wasm_shared_builtin_descriptor.is_null() {
            self.m().allocate_wasm_shared_builtin_descriptor =
                create_allocate_wasm_shared_builtin_descriptor(self.asm().graph_zone(), self.isolate);
        }
        self.allocate_wasm_shared_builtin_descriptor
    }
}

impl
    MemoryOptimizationReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
        >,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        MachineOptimizationReducer::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
        >::construct(self);
        self.analyzer.construct();
        self.m().isolate = self.asm().data().isolate();
        self.m().allocate_builtin_descriptor = Ptr::null();
        self.m().allocate_wasm_shared_builtin_descriptor = Ptr::null();
        rt::construct_array(self.top.p().cast::<optional_3<Variable>>(), rt::len(self.top.p()), |e_1| {
            *e_1.m() = optional_3::<Variable>::new()
        });
        self.m().skipped_write_barrier_kind = if FlagValues::VERIFY_WRITE_BARRIERS.to_value() {
            WriteBarrierKind::SkippedWriteBarrier
        } else {
            WriteBarrierKind::NoWriteBarrier
        };
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.analyzer.destroy();
        MachineOptimizationReducer::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerIfElseCascadeToSwitchReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn analyze(&self) {
        let info = self.asm().data().info();
        let mut is_wasm = info.is_wasm() || info.is_wasm_builtin();
        self.analyzer.emplace(
            Ptr::to(&mut self.asm().data()),
            Ptr::to(&mut self.asm().phase_zone()),
            self.asm().input_graph(),
            Ptr::to(&mut if info.allocation_folding() {
                AllocationFolding::DoAllocationFolding
            } else {
                AllocationFolding::DontAllocationFolding
            }),
            is_wasm.p(),
        );
        self.analyzer.arrow_mut().run();
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store(&self, ig_index: V<None_>, store: Ptr<StoreOp>) -> V<None_> {
        if !matches!(store.write_barrier, WriteBarrierKind::AssertNoWriteBarrier) {
            // We cannot skip this optimization if we have to eliminate a
            // {AssertNoWriteBarrier}.
            if should_skip_optimization_step() {
                return V::from_op_index(UniformReducerAdapter::<
                    ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                >::reduce_input_graph_store::<
                    AssemblerIfElseCascadeToSwitchReducer,
                    List1_2,
                    IfElseCascadeToSwitchReducer,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                    (),
                    (),
                >(self, ig_index.base, store));
            }
        }
        if RawHashSetNone::count::<V<None_>, V<None_>>(&self.analyzer.arrow_mut().skipped_write_barriers, ig_index.p())
            != 0
        {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                .store_optional_op_index_atomic_memory_order(
                    rt::base_after!(self.asm(), AssemblerData, GraphVisitor<IfElseCascadeToSwitchReducer>)
                        .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerIfElseCascadeToSwitchReducer>(
                        store.base(),
                        -1,
                    ),
                    rt::base_after!(self.asm(), AssemblerData, GraphVisitor<IfElseCascadeToSwitchReducer>)
                        .map_to_new_graph_optional_op_index::<AssemblerIfElseCascadeToSwitchReducer>(store.index(), -1),
                    rt::base_after!(self.asm(), AssemblerData, GraphVisitor<IfElseCascadeToSwitchReducer>)
                        .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerIfElseCascadeToSwitchReducer>(
                        store.value(),
                        -1,
                    ),
                    store.kind,
                    store.stored_rep,
                    self.skipped_write_barrier_kind,
                    store.memory_order(),
                    store.offset,
                    store.element_size_log2,
                    store.maybe_initializing_or_transitioning,
                    store.trusted_pointer_tag(),
                );
            return V::invalid();
        }
        // DCHECK_NE(store.write_barrier, WriteBarrierKind::AssertNoWriteBarrier);
        // Checking if we can realx a FullWriteBarrier into a PointerWriteBarrier.
        // Note that it's important to do this here in REDUCE_INPUT_GRAPH rather
        // than in a REDUCE method, since this allows decide_object_is_smi to see
        // Allocates from the input_graph (which don't exist in the output graph
        // since the current reducer lowers them).
        if matches!(store.write_barrier, WriteBarrierKind::FullWriteBarrier)
            && matches!(
                decide_object_is_smi(self.asm().input_graph(), V::from_op_index(store.value()), 0),
                IsSmiDecision::False
            )
        {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                .store_optional_op_index_atomic_memory_order(
                    rt::base_after!(self.asm(), AssemblerData, GraphVisitor<IfElseCascadeToSwitchReducer>)
                        .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerIfElseCascadeToSwitchReducer>(
                        store.base(),
                        -1,
                    ),
                    rt::base_after!(self.asm(), AssemblerData, GraphVisitor<IfElseCascadeToSwitchReducer>)
                        .map_to_new_graph_optional_op_index::<AssemblerIfElseCascadeToSwitchReducer>(store.index(), -1),
                    rt::base_after!(self.asm(), AssemblerData, GraphVisitor<IfElseCascadeToSwitchReducer>)
                        .map_to_new_graph_op_index_op_index_no_can_be_invalid::<AssemblerIfElseCascadeToSwitchReducer>(
                        store.value(),
                        -1,
                    ),
                    store.kind,
                    store.stored_rep,
                    WriteBarrierKind::PointerWriteBarrier,
                    store.memory_order(),
                    store.offset,
                    store.element_size_log2,
                    store.maybe_initializing_or_transitioning,
                    store.trusted_pointer_tag(),
                );
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::reduce_input_graph_store::<AssemblerIfElseCascadeToSwitchReducer, List1_2, IfElseCascadeToSwitchReducer, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, (), ()>(self, ig_index.base, store))
    }

    #[inline]
    pub unsafe fn reduce_allocate(
        &self,
        size: V<Word64>,
        mut type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> V<HeapObject> {
        // DCHECK_EQ(type, any_of(AllocationType::Young, AllocationType::Old, AllocationType::SharedOld));
        if matches!(type_, AllocationType::SharedOld) {
            // DCHECK_EQ(isolate, nullptr);  // Only possible in wasm.
            // DCHECK(analyzer->is_wasm);
            let allocate_builtin =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                    .number_constant_f64(builtin::WasmAllocateInSharedHeap as f64)
                    .base;
            let allocated =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                    .call(
                        V::from_op_index(allocate_builtin),
                        initializer_list::of(&[
                            size.base,
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                            )
                            .smi_constant(Smi::from_int(alignment as i32))
                            .base,
                        ]),
                        self.allocate_wasm_shared_builtin_descriptor(),
                        OpEffects::new().can_call_anything(),
                    )
                    .base;
            return V::from_op_index(allocated);
        }
        // DCHECK_EQ(alignment, TaggedAligned);
        if FlagValues::SINGLE_GENERATION.to_value() && matches!(type_, AllocationType::Young) {
            type_ = AllocationType::Old;
        }
        let top_address = V::<Word64>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer).isolate_field(
                if matches!(type_, AllocationType::Young) {
                    IsolateFieldId::NewAllocationInfoTop
                } else {
                    IsolateFieldId::OldAllocationInfoTop
                },
            ),
        );
        if self.analyzer.arrow_mut().is_folded_allocation(self.asm().current_operation_origin()) {
            // DCHECK_NE(__ get_variable(top(type)), V<word_ptr>::invalid());
            let obj_addr = V::<Word64>::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, VariableReducer<IfElseCascadeToSwitchReducer>).get_variable(
                    self.top::<AssemblerIfElseCascadeToSwitchReducer, IfElseCascadeToSwitchReducer>(type_),
                ),
            );
            rt::base_after!(self.asm(), AssemblerData, VariableReducer<IfElseCascadeToSwitchReducer>)
                .set_variable_assembler_op_interface_machine_optimization_reducer(
                    self.top::<AssemblerIfElseCascadeToSwitchReducer, IfElseCascadeToSwitchReducer>(type_),
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                        .word_ptr_add(
                            ConstOrV::from_op_index(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    VariableReducer<IfElseCascadeToSwitchReducer>
                                )
                                .get_variable(
                                    self.top::<AssemblerIfElseCascadeToSwitchReducer, IfElseCascadeToSwitchReducer>(
                                        type_,
                                    ),
                                ),
                            ),
                            ConstOrV::from_v(size),
                        )
                        .base,
                );
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                .store_off_heap(
                    top_address.base,
                    rt::base_after!(self.asm(), AssemblerData, VariableReducer<IfElseCascadeToSwitchReducer>)
                        .get_variable(
                            self.top::<AssemblerIfElseCascadeToSwitchReducer, IfElseCascadeToSwitchReducer>(type_),
                        ),
                    MemoryRepresentation::uint_ptr(),
                    0,
                );
            return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                .bitcast_word_ptr_to_heap_object(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                        .word_ptr_add(
                            ConstOrV::from_v(obj_addr),
                            ConstOrV::from_v(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                )
                                .int_ptr_constant(HEAP_OBJECT_TAG as isize),
                            ),
                        ),
                );
        }
        rt::base_after!(self.asm(), AssemblerData, VariableReducer<IfElseCascadeToSwitchReducer>)
            .set_variable_assembler_op_interface_machine_optimization_reducer(
                self.top::<AssemblerIfElseCascadeToSwitchReducer, IfElseCascadeToSwitchReducer>(type_),
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                    .load_off_heap(top_address.base, MemoryRepresentation::uint_ptr()),
            );
        let allocate_builtin: V<CallTarget> = if !self.analyzer.arrow_mut().is_wasm {
            if matches!(type_, AllocationType::Young) {
                V::<CallTarget>::from_v_code(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                        .builtin_code(builtin::AllocateInYoungGeneration, self.isolate),
                )
            } else {
                V::<CallTarget>::from_v_code(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                        .builtin_code(builtin::AllocateInOldGeneration, self.isolate),
                )
            }
        } else {
            // This lowering is used by Wasm, where we compile isolate-independent
            // code. Builtin calls simply encode the target builtin ID, which will
            // be patched to the builtin's address later.
            if self.isolate.is_null() {
                let builtin: Builtin = if matches!(type_, AllocationType::Young) {
                    builtin::WasmAllocateInYoungGeneration
                } else {
                    builtin::WasmAllocateInOldGeneration
                };
                V::<CallTarget>::from_v_smi(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                        .smi_constant(Smi::from_enum_builtin(builtin)),
                )
            } else if matches!(type_, AllocationType::Young) {
                V::<CallTarget>::from_v_code(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                        .builtin_code(builtin::WasmAllocateInYoungGeneration, self.isolate),
                )
            } else {
                V::<CallTarget>::from_v_code(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                        .builtin_code(builtin::WasmAllocateInOldGeneration, self.isolate),
                )
            }
        };
        let call_runtime = self.asm().new_block();
        let done = self.asm().new_block();
        let limit_address = self.get_limit_address::<AssemblerIfElseCascadeToSwitchReducer, List1_2>(type_);
        // If the allocation size is not statically known or is known to be larger
        // than MAX_REGULAR_HEAP_OBJECT_SIZE, do not update {top(type)} in case of a
        // runtime call. This is needed because we cannot allocation-fold large and
        // normal-sized objects.
        let mut constant_size: usize = 0;
        if !rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
            .matcher()
            .match_integral_word_constant_usize(
                V::from_v_word64_word_with_bits(size),
                WordRepresentation::word_ptr(),
                constant_size.p(),
                Ptr::null(),
            )
            || constant_size > MAX_REGULAR_HEAP_OBJECT_SIZE as usize
        {
            let result = rt::base_after!(self.asm(), AssemblerData, VariableReducer<IfElseCascadeToSwitchReducer>)
                .new_loop_invariant_variable(RegisterRepresentation::tagged().base);
            if constant_size == 0 {
                // Check if we can do bump pointer allocation here.
                let top_value = V::<Word64>::from_op_index(
                    rt::base_after!(self.asm(), AssemblerData, VariableReducer<IfElseCascadeToSwitchReducer>)
                        .get_variable(
                            self.top::<AssemblerIfElseCascadeToSwitchReducer, IfElseCascadeToSwitchReducer>(type_),
                        ),
                );
                rt::base_after!(self.asm(), AssemblerData, VariableReducer<IfElseCascadeToSwitchReducer>)
                    .set_variable_assembler_op_interface_machine_optimization_reducer(
                        result,
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                            .bitcast_word_ptr_to_heap_object(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                )
                                .word_ptr_add(
                                    ConstOrV::from_v(top_value),
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                        )
                                        .int_ptr_constant(HEAP_OBJECT_TAG as isize),
                                    ),
                                ),
                            )
                            .base,
                    );
                let new_top =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                        .word_ptr_add(ConstOrV::from_v(top_value), ConstOrV::from_v(size));
                let limit = V::<Word64>::from_op_index(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                        .load_off_heap(limit_address.base, MemoryRepresentation::uint_ptr()),
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                    .goto_if_not(
                        ConditionWithHint::new(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                            )
                            .uint_ptr_less_than(
                                ConstOrV::<Word64, usize, optional_2<usize>>::from_v(new_top),
                                ConstOrV::<Word64, usize, optional_2<usize>>::from_v(limit),
                            ),
                            BranchHint::True,
                        ),
                        call_runtime,
                    );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                    .goto_if_not(
                        ConditionWithHint::new(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                            )
                            .uint_ptr_less_than(
                                ConstOrV::<Word64, usize, optional_2<usize>>::from_v(size),
                                ConstOrV::<Word64, usize, optional_2<usize>>::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                    )
                                    .int_ptr_constant(MAX_REGULAR_HEAP_OBJECT_SIZE as isize),
                                ),
                            ),
                            BranchHint::True,
                        ),
                        call_runtime,
                    );
                if FlagValues::VERIFY_WRITE_BARRIERS.to_value() {
                    self.set_last_young_allocation::<AssemblerIfElseCascadeToSwitchReducer, List1_2>(type_, top_value);
                }
                rt::base_after!(self.asm(), AssemblerData, VariableReducer<IfElseCascadeToSwitchReducer>)
                    .set_variable_assembler_op_interface_machine_optimization_reducer(
                        self.top::<AssemblerIfElseCascadeToSwitchReducer, IfElseCascadeToSwitchReducer>(type_),
                        new_top.base,
                    );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                    .store_off_heap(top_address.base, new_top.base, MemoryRepresentation::uint_ptr(), 0);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer).goto(done);
            }
            if constant_size != 0 || self.asm().bind(call_runtime) {
                rt::base_after!(self.asm(), AssemblerData, VariableReducer<IfElseCascadeToSwitchReducer>)
                    .set_variable_assembler_op_interface_machine_optimization_reducer(
                        result,
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                            .call_heap_object(
                                allocate_builtin,
                                initializer_list::of(&[size.base]),
                                self.allocate_builtin_descriptor(),
                                OpEffects::new().can_allocate(),
                            )
                            .base,
                    );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer).goto(done);
            }
            self.asm().bind_reachable(done);
            return V::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, VariableReducer<IfElseCascadeToSwitchReducer>)
                    .get_variable(result),
            );
        }
        let c = self.analyzer.arrow_mut().reserved_size(self.asm().current_operation_origin());
        let reservation_size: V<Word64> = if c.to_bool() {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                .uint_ptr_constant(*c.deref_mut() as usize)
        } else {
            size
        };
        // Check if we can do bump pointer allocation here.
        let reachable = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
            .goto_if_not_word32(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                    .uint_ptr_less_than(
                        ConstOrV::from_v(size),
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                            )
                            .int_ptr_constant(MAX_REGULAR_HEAP_OBJECT_SIZE as isize),
                        ),
                    ),
                call_runtime,
                BranchHint::True,
            )
            != GOTO_DESTINATION;
        if reachable {
            let limit = V::<Word64>::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                    .load_off_heap(limit_address.base, MemoryRepresentation::uint_ptr()),
            );
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer).branch_word32(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                    .uint_ptr_less_than(
                    ConstOrV::from_v(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                            .word_ptr_add(
                            ConstOrV::from_op_index(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    VariableReducer<IfElseCascadeToSwitchReducer>
                                )
                                .get_variable(
                                    self.top::<AssemblerIfElseCascadeToSwitchReducer, IfElseCascadeToSwitchReducer>(
                                        type_,
                                    ),
                                ),
                            ),
                            ConstOrV::from_v(reservation_size),
                        ),
                    ),
                    ConstOrV::from_v(limit),
                ),
                done,
                call_runtime,
                BranchHint::True,
            );
        }
        // Call the runtime if bump pointer area exhausted.
        if self.asm().bind(call_runtime) {
            let allocated =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                    .call_heap_object(
                        allocate_builtin,
                        initializer_list::of(&[reservation_size.base]),
                        self.allocate_builtin_descriptor(),
                        OpEffects::new().can_allocate(),
                    );
            rt::base_after!(self.asm(), AssemblerData, VariableReducer<IfElseCascadeToSwitchReducer>)
                .set_variable_assembler_op_interface_machine_optimization_reducer(
                    self.top::<AssemblerIfElseCascadeToSwitchReducer, IfElseCascadeToSwitchReducer>(type_),
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                        .word_ptr_sub(
                            ConstOrV::from_v(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                )
                                .bitcast_heap_object_to_word_ptr(allocated),
                            ),
                            ConstOrV::from_v(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                )
                                .int_ptr_constant(HEAP_OBJECT_TAG as isize),
                            ),
                        )
                        .base,
                );
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer).goto(done);
        }
        self.asm().bind_reachable(done);
        // Compute the new top and write it back.
        let obj_addr = V::<Word64>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, VariableReducer<IfElseCascadeToSwitchReducer>)
                .get_variable(self.top::<AssemblerIfElseCascadeToSwitchReducer, IfElseCascadeToSwitchReducer>(type_)),
        );
        if FlagValues::VERIFY_WRITE_BARRIERS.to_value() {
            self.set_last_young_allocation::<AssemblerIfElseCascadeToSwitchReducer, List1_2>(type_, obj_addr);
        }
        rt::base_after!(self.asm(), AssemblerData, VariableReducer<IfElseCascadeToSwitchReducer>)
            .set_variable_assembler_op_interface_machine_optimization_reducer(
                self.top::<AssemblerIfElseCascadeToSwitchReducer, IfElseCascadeToSwitchReducer>(type_),
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                    .word_ptr_add(
                        ConstOrV::from_op_index(
                            rt::base_after!(self.asm(), AssemblerData, VariableReducer<IfElseCascadeToSwitchReducer>)
                                .get_variable(
                                    self.top::<AssemblerIfElseCascadeToSwitchReducer, IfElseCascadeToSwitchReducer>(
                                        type_,
                                    ),
                                ),
                        ),
                        ConstOrV::from_v(size),
                    )
                    .base,
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer).store_off_heap(
            top_address.base,
            rt::base_after!(self.asm(), AssemblerData, VariableReducer<IfElseCascadeToSwitchReducer>)
                .get_variable(self.top::<AssemblerIfElseCascadeToSwitchReducer, IfElseCascadeToSwitchReducer>(type_)),
            MemoryRepresentation::uint_ptr(),
            0,
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
            .bitcast_word_ptr_to_heap_object(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                    .word_ptr_add(
                        ConstOrV::from_v(obj_addr),
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                            )
                            .int_ptr_constant(HEAP_OBJECT_TAG as isize),
                        ),
                    ),
            )
    }

    #[inline]
    pub unsafe fn reduce_load_external_pointer(
        &self,
        handle: V<Word32>,
        tag_range: CppHeapPointerTagRange,
    ) -> V<Word64> {
        // Decode loaded external pointer.
        let table_address: V<Word64> = if is_shared_external_pointer_type(tag_range) {
            let table_address_address = V::<Word64>::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                    .isolate_field(IsolateFieldId::SharedExternalPointerTable),
            );
            V::<Word64>::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                    .load_off_heap(table_address_address.base, MemoryRepresentation::uint_ptr()),
            )
        } else {
            V::<Word64>::from_op_index(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                    .isolate_field(IsolateFieldId::ExternalPointerTable),
            )
        };
        let table = V::<Word64>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                .load_off_heap_i32(
                    table_address.base,
                    Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET,
                    MemoryRepresentation::uint_ptr(),
                ),
        );
        let index = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
            .word32_shift_right_logical(
                ConstOrV::from_v(handle),
                <ConstOrV<Word32, u32>>::new(EXTERNAL_POINTER_INDEX_SHIFT),
            );
        let pointer = V::<Word64>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                .load_off_heap_optional_op_index(
                    table.base,
                    OptionalOpIndex::from_op_index(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                            .change_uint32_to_uint64(ConstOrV::from_v(index))
                            .base,
                    ),
                    0,
                    MemoryRepresentation::uint64(),
                ),
        );
        // We don't expect to see empty fields here. If this is ever needed,
        // consider using an dedicated empty value entry for those tags instead
        // (i.e. an entry with the right tag and nullptr payload).
        // DCHECK(!external_pointer_can_be_empty(tag_range));
        let done = self.asm().new_block();
        if tag_range.size() == 1 {
            // The common and simple case: we expect a specific tag.
            let mut tag_bits =
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                    .word64_bitwise_and(
                        ConstOrV::from_v(pointer),
                        ConstOrV::<Word64, usize, optional_2<usize>>::new(EXTERNAL_POINTER_TAG_MASK),
                    );
            tag_bits = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                .word64_shift_right_logical(
                    ConstOrV::from_v(tag_bits),
                    <ConstOrV<Word32, u32>>::new(EXTERNAL_POINTER_TAG_SHIFT as u32),
                );
            let tag = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                .truncate_word64_to_word32(ConstOrV::from_v(tag_bits));
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                .goto_if_word32(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                        .word32_equal(ConstOrV::from_v(tag), <ConstOrV<Word32, u32>>::new(tag_range.first as u32)),
                    done,
                    BranchHint::True,
                );
            // TODO(saelo): it would be nicer to abort here with
            // AbortReason::ExternalPointerTagMismatch. That might require adding a
            // builtin call here though, which is not currently available.
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer).unreachable();
        } else {
            // Not currently supported. Implement once needed.
            // DCHECK_NE(tag_range, ANY_EXTERNAL_POINTER_TAG_RANGE);
            unreachable!();
        }
        self.asm().bind_reachable(done);
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer).word64_bitwise_and(
            ConstOrV::from_v(pointer),
            ConstOrV::<Word64, usize, optional_2<usize>>::new(EXTERNAL_POINTER_PAYLOAD_MASK),
        )
    }

    #[inline]
    pub unsafe fn reduce_major_gc_for_compiler_testing(&self) -> V<None_> {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
            .call_runtime::<RuntimeMajorGCForCompilerTesting, _, Object, 0, false, ()>(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer)
                .no_context_constant(),
            Ptr::to(&mut NoArguments { _empty: 0 }),
        );
        V::invalid()
    }

    #[inline]
    pub unsafe fn allocate_builtin_descriptor(&self) -> Ptr<TSCallDescriptor> {
        if self.allocate_builtin_descriptor.is_null() {
            self.m().allocate_builtin_descriptor =
                create_allocate_builtin_descriptor(self.asm().graph_zone(), self.isolate);
        }
        self.allocate_builtin_descriptor
    }

    #[inline]
    pub unsafe fn allocate_wasm_shared_builtin_descriptor(&self) -> Ptr<TSCallDescriptor> {
        if self.allocate_wasm_shared_builtin_descriptor.is_null() {
            self.m().allocate_wasm_shared_builtin_descriptor =
                create_allocate_wasm_shared_builtin_descriptor(self.asm().graph_zone(), self.isolate);
        }
        self.allocate_wasm_shared_builtin_descriptor
    }
}

rt::forward!(MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>> as Destroy: destroy(&self) = Self::destroy);

impl<Next: Copy> MemoryOptimizationReducer<Next> {
    #[inline]
    pub unsafe fn top<T: Copy, U: Copy>(&self, type_: AllocationType) -> Variable
    where
        Self: Asm<T>,
    {
        // DCHECK(type == AllocationType::Young || type == AllocationType::Old);
        if !self.top.p().cast::<optional_3<Variable>>().offset(type_ as isize).base.has_value() {
            self.top.p().cast::<optional_3<Variable>>().offset(type_ as isize).emplace::<Variable, _>(Ptr::to(
                &mut rt::base_after!(<Self as Asm<T>>::asm(self), AssemblerData, VariableReducer<U>)
                    .new_loop_invariant_variable(RegisterRepresentation::word_ptr().base),
            ));
        }
        *self.top.p().cast::<optional_3<Variable>>().offset(type_ as isize).value_mut()
    }

    #[inline]
    pub unsafe fn set_last_young_allocation<T: Copy, U: Copy>(&self, type_: AllocationType, obj: V<Word64>)
    where
        Self: Asm<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            ReduceIfReachableConstant<ExternalReference> + ReduceIfReachableConstant<usize> + ReduceIfReachableStore,
    {
        // DCHECK(v8_flags.verify_write_barriers);
        let last_value: V<Word64> = if matches!(type_, AllocationType::Young) {
            obj
        } else {
            rt::base_after!(
                <Self as Asm<T>>::asm(self),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .int_ptr_constant(0)
        };
        rt::base_after!(
            <Self as Asm<T>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .store_off_heap(
            rt::base_after!(
                <Self as Asm<T>>::asm(self),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .isolate_field(IsolateFieldId::LastYoungAllocation),
            last_value.base,
            MemoryRepresentation::uint_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn get_limit_address<T: Copy, U: Copy>(&self, type_: AllocationType) -> V<Word64>
    where
        Self: Asm<T>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            ReduceIfReachableConstant<ExternalReference>,
    {
        V::from_op_index(
            rt::base_after!(
                <Self as Asm<T>>::asm(self),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .isolate_field(if matches!(type_, AllocationType::Young) {
                IsolateFieldId::NewAllocationInfoLimit
            } else {
                IsolateFieldId::OldAllocationInfoLimit
            }),
        )
    }
}

rt::forward!(MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>> as Asm<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>: asm(&self) -> Ptr<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer> = Self::asm);
rt::forward!(MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>> as Asm<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>: asm(&self) -> Ptr<AssemblerMachineOptimizationReducerMemoryOptimizationReducer> = Self::asm);
rt::forward!(MemoryOptimizationReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>>> as Asm<AssemblerIfElseCascadeToSwitchReducer>: asm(&self) -> Ptr<AssemblerIfElseCascadeToSwitchReducer> = Self::asm);
rt::forward!(MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>> as Analyze: analyze(&self) = Self::analyze);
rt::forward!(MemoryOptimizationReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>>> as Analyze: analyze(&self) = Self::analyze);
rt::forward!(MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>> as ReduceAllocate: reduce_allocate(&self, size: V<Word64>, type_: AllocationType, alignment: AllocationAlignment) -> V<HeapObject> = Self::reduce_allocate);
rt::forward!(MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>> as ReduceAllocate: reduce_allocate(&self, size: V<Word64>, type_: AllocationType, alignment: AllocationAlignment) -> V<HeapObject> = Self::reduce_allocate);
rt::forward!(MemoryOptimizationReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>>> as ReduceAllocate: reduce_allocate(&self, size: V<Word64>, type_: AllocationType, alignment: AllocationAlignment) -> V<HeapObject> = Self::reduce_allocate);
rt::forward!(MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>> as ReduceLoadExternalPointer: reduce_load_external_pointer(&self, handle: V<Word32>, tag_range: CppHeapPointerTagRange) -> V<Word64> = Self::reduce_load_external_pointer);
rt::forward!(MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>> as ReduceLoadExternalPointer: reduce_load_external_pointer(&self, handle: V<Word32>, tag_range: CppHeapPointerTagRange) -> V<Word64> = Self::reduce_load_external_pointer);
rt::forward!(MemoryOptimizationReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>>> as ReduceLoadExternalPointer: reduce_load_external_pointer(&self, handle: V<Word32>, tag_range: CppHeapPointerTagRange) -> V<Word64> = Self::reduce_load_external_pointer);
rt::forward!(MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>> as ReduceMajorGcForCompilerTesting: reduce_major_gc_for_compiler_testing(&self) -> V<None_> = Self::reduce_major_gc_for_compiler_testing);
rt::forward!(MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>> as ReduceMajorGcForCompilerTesting: reduce_major_gc_for_compiler_testing(&self) -> V<None_> = Self::reduce_major_gc_for_compiler_testing);
rt::forward!(MemoryOptimizationReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>>> as ReduceMajorGcForCompilerTesting: reduce_major_gc_for_compiler_testing(&self) -> V<None_> = Self::reduce_major_gc_for_compiler_testing);

pub trait Asm<T>: Sized {
    unsafe fn asm(&self) -> Ptr<T>;
}

pub unsafe fn create_allocate_builtin_descriptor(zone: Ptr<Zone>, isolate: Ptr<Isolate>) -> Ptr<TSCallDescriptor> {
    TSCallDescriptor::create(
        Linkage::get_stub_call_descriptor(
            zone,
            Ptr::to(&mut AllocateDescriptor::new().base.base),
            StaticCallInterfaceDescriptor::<AllocateDescriptor>::get_stack_parameter_count::<
                1,
                FirstInvalidRegisterHelper_2<1>,
                _,
                _,
                _,
                _,
                _,
                _,
                _,
                _,
                _,
                _,
                AllocateDescriptor,
                { MAX_REGISTER_PARAMS },
            >(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            if !isolate.is_null() { StubCallMode::CallCodeObject } else { StubCallMode::CallBuiltinPointer },
        ),
        CanThrow::new(false),
        LazyDeoptOnThrow::new(false),
        zone,
        Ptr::null(),
    )
}

pub unsafe fn create_allocate_wasm_shared_builtin_descriptor(
    zone: Ptr<Zone>,
    isolate: Ptr<Isolate>,
) -> Ptr<TSCallDescriptor> {
    TSCallDescriptor::create(
        Linkage::get_stub_call_descriptor(
            zone,
            Ptr::to(&mut WasmAllocateSharedDescriptor::new().base.base),
            StaticCallInterfaceDescriptor::<AllocateDescriptor>::get_stack_parameter_count::<
                1,
                FirstInvalidRegisterHelper_2<1>,
                _,
                _,
                _,
                _,
                _,
                _,
                _,
                _,
                _,
                _,
                AllocateDescriptor,
                { MAX_REGISTER_PARAMS },
            >(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            StubCallMode::CallBuiltinPointer,
        ),
        CanThrow::new(false),
        LazyDeoptOnThrow::new(false),
        zone,
        Ptr::null(),
    )
}

impl MemoryAnalyzer {
    pub unsafe fn run(&self) {
        self.block_states.index_mut(self.current_block).assign_value_2::<MemoryAnalyzerBlockState>(
            MemoryAnalyzerBlockState {
                last_allocation: Ptr::null(),
                reserved_size: optional_2::from_nullopt_t(NULLOPT),
            },
        );
        let end = BlockIndex::with_id(self.input_graph.block_count());
        while self.current_block.lt(end) {
            self.m().state = *(*self.block_states.index_mut(self.current_block)).deref_mut();
            let operations_range = self.input_graph.operations(self.input_graph.get_block_index(self.current_block));
            // Set the next block index here already, to allow it to be changed if
            // needed.
            self.m().current_block = BlockIndex::with_id(self.current_block.id().wrapping_add(1));
            let begin = operations_range.begin();
            let end_2 = operations_range.end();
            while begin.ne(end_2) {
                let op = begin.deref_const();
                self.process(op);
                begin.inc();
            }
        }
    }

    pub unsafe fn process(&self, op: Ptr<Operation>) {
        if should_skip_operation(op) {
            return;
        }
        let alloc_ = op.try_cast::<AllocateOp, { OperationT::<AllocateOp>::OPCODE as u8 }>();
        if !alloc_.is_null() {
            self.process_allocation(alloc_);
            return;
        }
        let store = op.try_cast::<StoreOp, { OperationT::<StoreOp>::OPCODE as u8 }>();
        if !store.is_null() {
            self.process_store(store);
            return;
        }
        let t = op.effects();
        if t.can_allocate_bit() {
            self.m().state = MemoryAnalyzerBlockState::new();
        }
        if op.is_block_terminator() {
            self.process_block_terminator(op);
        }
    }

    /// Update the successor block states based on the state of the current block.
    /// For loop backedges, we need to re-start the analysis from the loop header
    /// unless the backedge state is unchanged.
    pub unsafe fn process_block_terminator(&self, terminator: Ptr<Operation>) {
        let goto_op = terminator.try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>();
        if !goto_op.is_null() {
            if self.input_graph.is_loop_backedge(goto_op) {
                let target_state = self.block_states.index_mut(goto_op.destination.index());
                let old_state = *(*target_state).deref_mut();
                self.merge_current_state_into_successor(goto_op.destination);
                if old_state.ne((*target_state).deref_mut()) {
                    // We can never fold allocations inside of the loop into an
                    // allocation before the loop, since this leads to unbounded
                    // allocation size. An unknown `reserved_size` will prevent adding
                    // allocations inside of the loop.
                    target_state.arrow_mut_2().reserved_size.assign(NULLOPT);
                    // Redo the analysis from the beginning of the loop.
                    self.m().current_block = goto_op.destination.index();
                }
                return;
            } else if goto_op.destination.is_loop() {
                // Look ahead to detect allocating loops earlier, avoiding a wrong
                // speculation resulting in processing the loop twice.
                let mut range = self.input_graph.operations(goto_op.destination);
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end) {
                    let op = begin.deref_const();
                    let t = op.effects();
                    if t.can_allocate_bit() && !should_skip_operation(op) {
                        self.m().state = MemoryAnalyzerBlockState::new();
                        break;
                    }
                    begin.inc();
                }
            }
        }
        rt::object!(SmallVector<Ptr<Block>, 4>, mut range = successor_blocks(terminator));
        for successor in rt::values(range.begin_mut(), range.end_mut()) {
            self.merge_current_state_into_successor(successor);
        }
    }

    /// We try to merge the new allocation into a previous dominating allocation.
    /// We also allow folding allocations across blocks, as long as there is a
    /// dominating relationship.
    pub unsafe fn process_allocation(&self, alloc_: Ptr<AllocateOp>) {
        if should_skip_optimization_step() {
            return;
        }
        let mut new_size = optional_2::<usize>::new();
        let size = self.input_graph.get(alloc_.size().base).try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
        if !size.is_null() {
            new_size = optional_2::from_value(size.integral());
        }
        // If the new allocation has a static size and is of the same type, then we
        // can fold it into the previous allocation unless the folded allocation would
        // exceed `MAX_REGULAR_HEAP_OBJECT_SIZE`.
        if matches!(self.allocation_folding, AllocationFolding::DoAllocationFolding)
            && !self.state.last_allocation.is_null()
            && new_size.has_value()
            && self.state.reserved_size.has_value()
            && alloc_.type_ == self.state.last_allocation.type_
            && !matches!(alloc_.type_, AllocationType::SharedOld)
            && *new_size.deref_mut()
                <= (MAX_REGULAR_HEAP_OBJECT_SIZE as u32).wrapping_sub(*self.state.reserved_size.deref_mut()) as usize
        {
            self.m().state.reserved_size = optional_2::from_value(
                (*self.state.reserved_size.deref_mut()).wrapping_add(*new_size.deref_mut() as u32),
            );
            *raw_hash_map::<RawHashSetAllocateOp>::index::<
                Ptr<AllocateOp>,
                Ptr<AllocateOp>,
                Ptr<AllocateOp>,
                RawHashSetIteratorAllocateOpAllocateOp,
                Ptr<AllocateOp>,
            >(&self.folded_into, Ptr::to(&mut { alloc_ }))
            .m() = self.state.last_allocation;
            let max_reserved_size = raw_hash_map::<RawHashSetU32AllocateOp>::index::<
                Ptr<AllocateOp>,
                u32,
                Ptr<AllocateOp>,
                RawHashSetIteratorAllocateOpU32,
                Ptr<Ptr<AllocateOp>>,
            >(&self.reserved_size, self.state.last_allocation.p());
            *max_reserved_size.m() = (*max_reserved_size).max(*self.state.reserved_size.deref_mut());
            return;
        }
        self.m().state.last_allocation = alloc_;
        self.state.reserved_size.assign(NULLOPT);
        if new_size.has_value() && *new_size.deref_mut() <= MAX_REGULAR_HEAP_OBJECT_SIZE as usize {
            self.m().state.reserved_size = optional_2::from_value(*new_size.deref_mut() as u32);
        }
        // We might be re-visiting the current block. In this case, we need to remove
        // an allocation that can no longer be folded.
        RawHashSetU32AllocateOp::erase::<Ptr<AllocateOp>, map_slot_type<Ptr<AllocateOp>, u32>>(
            &self.reserved_size,
            Ptr::to(&mut { alloc_ }),
        );
        RawHashSetAllocateOp::erase::<Ptr<AllocateOp>, map_slot_type<Ptr<AllocateOp>, Ptr<AllocateOp>>>(
            &self.folded_into,
            Ptr::to(&mut { alloc_ }),
        );
    }

    pub unsafe fn process_store(&self, store: Ptr<StoreOp>) {
        let store_op_index = V::<None_>::from_op_index(self.input_graph.index(store.base.base.p()));
        if self.skip_write_barrier(store) {
            RawHashSetNone::insert_value(&self.skipped_write_barriers, store_op_index.p());
        } else {
            // We might be re-visiting the current block. In this case, we need to
            // still update the information.
            rt::dcheck!(!matches!(store.write_barrier, WriteBarrierKind::AssertNoWriteBarrier));
            RawHashSetNone::erase::<V<None_>, V<None_>>(&self.skipped_write_barriers, store_op_index.p());
        }
    }

    pub unsafe fn merge_current_state_into_successor(&self, successor: Ptr<Block>) {
        let target_state = self.block_states.index_mut(successor.index());
        if !target_state.base.has_value_2() {
            target_state.assign_value_2::<Ptr<MemoryAnalyzerBlockState>>(self.state);
            return;
        }
        // All predecessors need to have the same last allocation for us to continue
        // folding into it.
        if target_state.arrow_mut_2().last_allocation != self.state.last_allocation {
            target_state.assign_value_2::<MemoryAnalyzerBlockState>(MemoryAnalyzerBlockState::new());
            return;
        }
        // We take the maximum allocation size of all predecessors. If the size is
        // unknown because it is dynamic, we remember the allocation to eliminate
        // write barriers.
        if target_state.arrow_mut_2().reserved_size.has_value() && self.state.reserved_size.has_value() {
            target_state.arrow_mut_2().m().reserved_size = optional_2::from_value_2(
                (*target_state.arrow_mut_2().reserved_size.deref_mut()).max(*self.state.reserved_size.deref_mut()),
            );
        } else {
            target_state.arrow_mut_2().reserved_size.assign(NULLOPT);
        }
    }
}
