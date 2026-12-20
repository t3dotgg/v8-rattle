// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/memory-optimization-reducer.cc, src/compiler/turboshaft/memory-optimization-reducer.h

use crate::builtin_definitions::builtin;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::include::v8_internal::{
    EXTERNAL_POINTER_INDEX_SHIFT, EXTERNAL_POINTER_PAYLOAD_MASK, EXTERNAL_POINTER_TAG_MASK, EXTERNAL_POINTER_TAG_SHIFT,
    HEAP_OBJECT_TAG, Internals, TagRange, is_shared_external_pointer_type,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, OptionalMoveBaseMemoryAnalyzer, OptionalStorageBaseBlockState_3, optional, optional_2};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use crate::lib::utility::pair;
use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag};
use crate::src::base::flags::Flags;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::{fatal_2, unreachable};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::interface_descriptors::{
    AllocateDescriptor, FirstInvalidRegisterHelper_2, MAX_REGISTER_PARAMS, StaticCallInterfaceDescriptor,
    WasmAllocateSharedDescriptor,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, MAX_REGULAR_HEAP_OBJECT_SIZE, StubCallMode,
};
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::{assembler, machine_optimization_reducer, utils};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerIfElseCascadeToSwitchReducer, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerMachineOptimizationReducerMemoryOptimizationReducer, AssemblerOpInterface, ConditionWithHint, Construct,
    Data, EmitProjectionReducer, GOTO_DESTINATION, GraphEmitterIfElseCascadeToSwitchReducer,
    GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer,
    GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer, GraphZone_2, InputGraph, PhaseZone, ReducerBase,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::copying_phase::{
    GraphVisitor,
    GraphVisitorEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph, OperationIterator};
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer;
use crate::src::compiler::turboshaft::index::{
    Any, BlockIndex, ConstOrVWord32, ConstOrVWord64, None_, OpIndex, OptionalOpIndex, UntaggedUnion,
    UntaggedUnionWord64, V, VAnyOrNone, WordWithBits,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer_2;
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer, MachineOptimizationReducerMemoryOptimizationReducer,
};
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, ConstantOp, ConstantOpKind, GotoOp, IsSmiDecision, OPERATION_T_OPCODE,
    OP_MASK_T_MASK_72057589742960895, OpEffects, OpMaskT1126999418470479, Operation, OperationT, PhiOp, StoreOp,
    TSCallDescriptor, TaggedBitcastOp, WordBinopOp, WordBinopOpKind, decide_object_is_smi, print_op_index,
    should_skip_operation, successor_blocks,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, WordRepresentation, eq,
};
use crate::src::compiler::turboshaft::sidetable::{FixedBlockSidetable, FixedSidetableBlockState};
use crate::src::compiler::turboshaft::snapshot_table::SnapshotTableKeyVariableData;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducerIfElseCascadeToSwitchReducer,
    ValueNumberingReducerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer,
};
use crate::src::compiler::turboshaft::variable_reducer::{
    VariableReducer,
    VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer,
};
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::container_utils::any_of;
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
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    RawHashMapAllocateOpAllocateOp, RawHashMapAllocateOpU32,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetAllocateOpAllocateOp, RawHashSetAllocateOpU32, RawHashSetIteratorAllocateOpAllocateOp,
    RawHashSetIteratorAllocateOpU32, RawHashSetNone, ne_4,
};
use rt::offset_of;

#[inline]
pub unsafe fn value_needs_write_barrier(graph: *const Graph, value: *const Operation, isolate: *mut Isolate) -> bool {
    if Operation::is_op_mask_t::<{ OP_MASK_T_MASK_72057589742960895 }, { OpMaskT1126999418470479::VALUE }>(value) {
        return false;
    } else {
        let constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(value);
        if !constant.is_null() {
            if matches!((*constant).kind, ConstantOpKind::HeapObject) {
                let mut root_index = RootIndex::UndefinedValue;
                if RootsTable::is_root_handle(
                    Isolate::roots_table(isolate),
                    ConstantOp::handle(constant),
                    &raw mut root_index,
                ) && RootsTable::is_immortal_immovable(root_index)
                {
                    return false;
                }
            } else if matches!((*constant).kind, ConstantOpKind::Smi) {
                return false;
            }
        } else {
            let phi = Operation::try_cast::<PhiOp, { OperationT::<PhiOp>::OPCODE as u8 }>(value);
            if !phi.is_null() {
                if eq((*phi).rep.base, RegisterRepresentation::tagged().base) {
                    return any_of(
                        OperationT::<PhiOp>::inputs_const(phi as *const OperationT<PhiOp>),
                        &ValueNeedsWriteBarrierClosure { graph, isolate },
                    );
                }
            }
        }
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueNeedsWriteBarrierClosure {
    pub graph: *const Graph,
    pub isolate: *mut Isolate,
}

impl ValueNeedsWriteBarrierClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, input: OpIndex) -> bool {
        let input_op = Graph::get((*this).graph, input);
        // If we have a Phi as the Phi's input, we give up to avoid infinite
        // recursion.
        if Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(input_op) {
            return true;
        }
        value_needs_write_barrier((*this).graph, input_op, (*this).isolate)
    }
}

impl Call<OpIndex, bool, 0, (), 0> for ValueNeedsWriteBarrierClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, input: OpIndex) -> bool { ValueNeedsWriteBarrierClosure::call(this, input) }
}

#[inline]
pub unsafe fn unwrap_allocate(graph: *const Graph, mut op: *const Operation) -> *const AllocateOp {
    loop {
        let allocate = Operation::try_cast::<AllocateOp, { OperationT::<AllocateOp>::OPCODE as u8 }>(op);
        if !allocate.is_null() {
            return allocate;
        } else {
            let bitcast = Operation::try_cast::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::OPCODE as u8 }>(op);
            if !bitcast.is_null() {
                op = Graph::get(graph, TaggedBitcastOp::input(bitcast));
            } else {
                let binop = Operation::try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>(op);
                if !binop.is_null()
                    && utils::eq::<WordBinopOpKind>(
                        (*binop).kind,
                        utils::any_of::<WordBinopOpKind>::new(&WordBinopOpKind::Add, &WordBinopOpKind::Sub),
                    )
                {
                    op = Graph::get(graph, WordBinopOp::left(binop).base);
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
    pub isolate: *mut Isolate,
    pub allocation_folding: AllocationFolding,
    pub is_wasm: bool,
    pub block_states: FixedBlockSidetable<optional<MemoryAnalyzerBlockState>>,
    pub folded_into: ZoneAbslFlatHashMapAllocateOp,
    pub skipped_write_barriers: ZoneAbslFlatHashSetNone,
    pub reserved_size: ZoneAbslFlatHashMapU32AllocateOp,
    pub current_block: BlockIndex,
    pub state: MemoryAnalyzerBlockState,
    pub pipeline_kind: TurboshaftPipelineKind,
}

impl MemoryAnalyzer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneAbslFlatHashMapU32AllocateOp::destroy(&raw mut (*this).reserved_size);
        ZoneAbslFlatHashSetNone::destroy_2(&raw mut (*this).skipped_write_barriers);
        ZoneAbslFlatHashMapAllocateOp::destroy(&raw mut (*this).folded_into);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for MemoryAnalyzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MemoryAnalyzer::destroy(this) }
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
    pub last_allocation: *const AllocateOp,
    pub reserved_size: optional<u32>,
}

impl MemoryAnalyzerBlockState {
    #[inline]
    pub unsafe fn ne(this: *mut Self, other: *const Self) -> bool {
        (*this).last_allocation != (*other).last_allocation
            || ne_u32(&raw const (*this).reserved_size, &raw const (*other).reserved_size)
    }
}

impl MemoryAnalyzer {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        phase_zone: *mut Zone,
        input_graph: *const Graph,
        allocation_folding: AllocationFolding,
        is_wasm: bool,
    ) {
        (*this).data = data;
        (*this).phase_zone = phase_zone;
        (*this).input_graph = input_graph;
        (*this).isolate = PipelineData::isolate((*this).data);
        (*this).allocation_folding = allocation_folding;
        (*this).is_wasm = is_wasm;
        (*this).block_states = FixedBlockSidetable::<optional<MemoryAnalyzerBlockState>>::new(
            Graph::block_count((*this).input_graph) as usize,
            (*this).phase_zone,
        );
        ZoneAbslFlatHashMapAllocateOp::construct(&raw mut (*this).folded_into, (*this).phase_zone, 0);
        ZoneAbslFlatHashSetNone::construct(&raw mut (*this).skipped_write_barriers, (*this).phase_zone, 0);
        ZoneAbslFlatHashMapU32AllocateOp::construct(&raw mut (*this).reserved_size, (*this).phase_zone, 0);
        (*this).current_block = BlockIndex::with_id(0);
        (*this).state = MemoryAnalyzerBlockState::new();
        (*this).pipeline_kind = PipelineData::pipeline_kind((*this).data);
    }
}

impl MemoryAnalyzerBlockState {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            last_allocation: std::ptr::null::<AllocateOp>(),
            reserved_size: optional::<u32>::from_nullopt_t_u32(NULLOPT),
        }
    }
}

impl MemoryAnalyzer {
    #[inline]
    pub unsafe fn is_part_of_last_allocation(this: *mut Self, op: *const Operation) -> bool {
        let allocation = unwrap_allocate((*this).input_graph, op);
        if allocation.is_null() {
            return false;
        }
        if (*this).state.last_allocation.is_null() {
            return false;
        }
        if !matches!((*(*this).state.last_allocation).type_, AllocationType::Young) {
            return false;
        }
        if (*this).state.last_allocation == allocation {
            return true;
        }
        let it = RawHashSetAllocateOpAllocateOp::find::<
            *const AllocateOp,
            map_slot_type<*const AllocateOp, *const AllocateOp>,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).folded_into.base.base.base, &raw const allocation);
        if raw_hash_set::eq::<
            FlatHashMapPolicy<*const AllocateOp, *const AllocateOp>,
            HashEqHash<*const AllocateOp>,
            HashEqEq<*const AllocateOp>,
            pair<*const AllocateOp, *const AllocateOp>,
            map_slot_type<*const AllocateOp, *const AllocateOp>,
        >(
            &raw const it,
            &RawHashSetAllocateOpAllocateOp::end::<map_slot_type<*const AllocateOp, *const AllocateOp>>(
                &raw mut (*this).folded_into.base.base.base,
            ),
        ) {
            return false;
        }
        (*RawHashSetIteratorAllocateOpAllocateOp::arrow(&raw const it)).second == (*this).state.last_allocation
    }

    #[inline]
    pub unsafe fn skip_write_barrier(this: *mut Self, store: *const StoreOp) -> bool {
        let object = Graph::get((*this).input_graph, StoreOp::base(store));
        let value = Graph::get((*this).input_graph, StoreOp::value(store));
        let write_barrier_kind = (*store).write_barrier;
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
        if Self::is_part_of_last_allocation(this, object) {
            return true;
        }
        if !value_needs_write_barrier((*this).input_graph, value, (*this).isolate) {
            return true;
        }
        if FlagValues::DISABLE_WRITE_BARRIERS.to_bool() {
            return true;
        }
        if matches!(write_barrier_kind, WriteBarrierKind::AssertNoWriteBarrier) {
            rt::object!(str_ = basic_stringstream::construct());
            {
                rt::temp!(t, basic_string<i8>);
                print_str(
                    print_string(
                        print_str(
                            print_op_index(
                                print_str(
                                    (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                        as *mut basic_ostream,
                                    c"MemoryOptimizationReducer could not remove write barrier for operation\n  #"
                                        .as_ptr(),
                                ),
                                Graph::index((*this).input_graph, &raw const (*store).base.base),
                            ),
                            c": ".as_ptr(),
                        ),
                        {
                            Operation::to_string(t.p(), &raw const (*store).base.base);
                            t.live()
                        },
                    ),
                    c"\n".as_ptr(),
                );
            }
            fatal_2!(
                t,
                c"%s".as_ptr(),
                <basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), str_);
                    t.live()
                })
            );
        }
        false
    }

    #[inline]
    pub unsafe fn is_folded_allocation(this: *mut Self, op: VAnyOrNone) -> bool {
        RawHashSetAllocateOpAllocateOp::count::<
            *const AllocateOp,
            map_slot_type<*const AllocateOp, *const AllocateOp>,
            FlatHashMapPolicyBase,
        >(
            &raw const (*this).folded_into.base.base.base,
            &Operation::try_cast::<AllocateOp, { OperationT::<AllocateOp>::OPCODE as u8 }>(Graph::get(
                (*this).input_graph,
                op.base,
            )),
        ) != 0
    }

    #[inline]
    pub unsafe fn reserved_size(this: *mut Self, alloc_: VAnyOrNone) -> optional<u32> {
        let it = RawHashSetAllocateOpU32::find::<
            *const AllocateOp,
            map_slot_type<*const AllocateOp, u32>,
            FlatHashMapPolicyBase,
        >(
            &raw mut (*this).reserved_size.base.base.base,
            &Operation::try_cast::<AllocateOp, { OperationT::<AllocateOp>::OPCODE as u8 }>(Graph::get(
                (*this).input_graph,
                alloc_.base,
            )),
        );
        if ne_4::<
            FlatHashMapPolicy<*const AllocateOp, u32>,
            HashEqHash<*const AllocateOp>,
            HashEqEq<*const AllocateOp>,
            pair<*const AllocateOp, u32>,
            map_slot_type<*const AllocateOp, u32>,
        >(
            &raw const it,
            &RawHashSetAllocateOpU32::end::<map_slot_type<*const AllocateOp, u32>>(
                &raw mut (*this).reserved_size.base.base.base,
            ),
        ) {
            return optional::from_v_ref((*RawHashSetIteratorAllocateOpU32::arrow(&raw const it)).second);
        }
        optional::<u32>::from_nullopt_t_u32(NULLOPT)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryOptimizationReducer<Next> {
    pub base: Next,
    pub analyzer: optional_2<MemoryAnalyzer, OptionalMoveBaseMemoryAnalyzer>,
    pub isolate: *mut Isolate,
    pub allocate_builtin_descriptor: *const TSCallDescriptor,
    pub allocate_wasm_shared_builtin_descriptor: *const TSCallDescriptor,
    pub top: [optional<SnapshotTableKeyVariableData>; 2],
    pub skipped_write_barrier_kind: WriteBarrierKind,
}

pub type MemoryOptimizationReducerReducerBase =
    MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer_2<WasmCodeCoverageReducer>>>;

impl<Next: Copy> MemoryOptimizationReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy, U: Copy, V: Copy>(this: *mut Self)
    where
        Next: Construct<V, U, U, (), (), ()>,
        T: Data,
        Self: Asm<T>,
    {
        <Next as Construct<V, U, U, (), (), ()>>::construct(this as *mut Next);
        optional_2::<MemoryAnalyzer, OptionalMoveBaseMemoryAnalyzer>::construct(&raw mut (*this).analyzer);
        (*this).isolate = PipelineData::isolate(<T as Data>::data(<Self as Asm<T>>::asm(this)));
        (*this).allocate_builtin_descriptor = std::ptr::null::<TSCallDescriptor>();
        (*this).allocate_wasm_shared_builtin_descriptor = std::ptr::null::<TSCallDescriptor>();
        rt::construct_array(
            &raw mut (*this).top as *mut optional<SnapshotTableKeyVariableData>,
            rt::len(&raw const (*this).top),
            |e_1| *e_1 = optional::<SnapshotTableKeyVariableData>::new(),
        );
        (*this).skipped_write_barrier_kind = if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
            WriteBarrierKind::SkippedWriteBarrier
        } else {
            WriteBarrierKind::NoWriteBarrier
        };
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: assembler::Destroy,
    {
        optional_2::<MemoryAnalyzer, OptionalMoveBaseMemoryAnalyzer>::destroy(&raw mut (*this).analyzer);
        <Next as assembler::Destroy>::destroy(this as *mut Next);
    }

    // TODO(dmercadier): Add static_assert that this is ran as part of a
    // CopyingPhase.

    #[inline]
    pub unsafe fn analyze<T: Copy>(this: *mut Self)
    where
        T: Data + PhaseZone + InputGraph,
        Self: Asm<T>,
    {
        let info = PipelineData::info(<T as Data>::data(<Self as Asm<T>>::asm(this)));
        let mut is_wasm = OptimizedCompilationInfo::is_wasm(info) || OptimizedCompilationInfo::is_wasm_builtin(info);
        optional_2::<MemoryAnalyzer, OptionalMoveBaseMemoryAnalyzer>::emplace_pipeline_data(
            &raw mut (*this).analyzer,
            &mut <T as Data>::data(<Self as Asm<T>>::asm(this)),
            &mut <T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)),
            <T as InputGraph>::input_graph(<Self as Asm<T>>::asm(this)),
            &mut if OptimizedCompilationInfo::allocation_folding(info) {
                AllocationFolding::DoAllocationFolding
            } else {
                AllocationFolding::DontAllocationFolding
            },
            &raw mut is_wasm,
        );
        MemoryAnalyzer::run(optional_2::<MemoryAnalyzer, OptionalMoveBaseMemoryAnalyzer>::arrow_mut(
            &raw mut (*this).analyzer,
        ));
    }

    #[inline]
    pub unsafe fn allocate_builtin_descriptor<T: Copy>(this: *mut Self) -> *const TSCallDescriptor
    where
        T: GraphZone_2,
        Self: Asm<T>,
    {
        if (*this).allocate_builtin_descriptor.is_null() {
            (*this).allocate_builtin_descriptor = create_allocate_builtin_descriptor(
                <T as GraphZone_2>::graph_zone(<Self as Asm<T>>::asm(this)),
                (*this).isolate,
            );
        }
        (*this).allocate_builtin_descriptor
    }

    #[inline]
    pub unsafe fn allocate_wasm_shared_builtin_descriptor<T: Copy>(this: *mut Self) -> *const TSCallDescriptor
    where
        T: GraphZone_2,
        Self: Asm<T>,
    {
        if (*this).allocate_wasm_shared_builtin_descriptor.is_null() {
            (*this).allocate_wasm_shared_builtin_descriptor = create_allocate_wasm_shared_builtin_descriptor(
                <T as GraphZone_2>::graph_zone(<Self as Asm<T>>::asm(this)),
                (*this).isolate,
            );
        }
        (*this).allocate_wasm_shared_builtin_descriptor
    }
}

pub type MemoryOptimizationReducerStackBottom = MemoryOptimizationReducer<
    MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducerIfElseCascadeToSwitchReducer>>,
>;

impl<Next: Copy, T: Copy, U: Copy, V: Copy> machine_optimization_reducer::Construct<T, U, V>
    for MemoryOptimizationReducer<Next>
where
    Next: Construct<V, U, U, (), (), ()>,
    T: Data,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { MemoryOptimizationReducer::<Next>::construct::<T, U, V>(this) }
}

impl<Next: Copy> assembler::Destroy for MemoryOptimizationReducer<Next>
where
    Next: assembler::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MemoryOptimizationReducer::<Next>::destroy(this) }
}

impl MemoryOptimizationReducerReducerBase {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer
    }

    #[inline]
    pub unsafe fn analyze_reducer_base(this: *mut Self) {
        let info =
            PipelineData::info(AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::data(Self::asm(this)));
        let mut is_wasm = OptimizedCompilationInfo::is_wasm(info) || OptimizedCompilationInfo::is_wasm_builtin(info);
        optional_2::<MemoryAnalyzer, OptionalMoveBaseMemoryAnalyzer>::emplace_pipeline_data(
            &raw mut (*this).analyzer,
            &mut AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::data(Self::asm(this)),
            &mut AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::phase_zone(Self::asm(this)),
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::input_graph(Self::asm(this)),
            &mut if OptimizedCompilationInfo::allocation_folding(info) {
                AllocationFolding::DoAllocationFolding
            } else {
                AllocationFolding::DontAllocationFolding
            },
            &raw mut is_wasm,
        );
        MemoryAnalyzer::run(optional_2::<MemoryAnalyzer, OptionalMoveBaseMemoryAnalyzer>::arrow_mut(
            &raw mut (*this).analyzer,
        ));
        LateLoadEliminationReducer_2::<WasmCodeCoverageReducer>::analyze(
            this as *mut LateLoadEliminationReducer_2<WasmCodeCoverageReducer>,
        );
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store(this: *mut Self, ig_index: V<None_>, store: *const StoreOp) -> V<None_> {
        if !matches!((*store).write_barrier, WriteBarrierKind::AssertNoWriteBarrier) {
            // We cannot skip this optimization if we have to eliminate a
            // {AssertNoWriteBarrier}.
            if should_skip_optimization_step() {
                return V::from_op_index(UniformReducerAdapter::<
                    ValueNumberingReducerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >::reduce_input_graph_store(
                    this as *mut UniformReducerAdapter<
                        ValueNumberingReducerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >,
                    ig_index.base,
                    store,
                ));
            }
        }
        if RawHashSetNone::count::<V<None_>, V<None_>, FlatHashSetPolicy<V<None_>>>(
            &raw const (*optional_2::<MemoryAnalyzer, OptionalMoveBaseMemoryAnalyzer>::arrow_mut(
                &raw mut (*this).analyzer,
            ))
            .skipped_write_barriers
            .base
            .base,
            &raw const ig_index,
        ) != 0
        {
            AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::store_optional_op_index_atomic_memory_order(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, GraphVisitorEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::map_to_new_graph_op_index_op_index(&raw mut (*Self::asm(this)).base_reducer_stack, StoreOp::base(store), -1), GraphVisitorEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::map_to_new_graph_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack, StoreOp::index(store), -1), GraphVisitorEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::map_to_new_graph_op_index_op_index(&raw mut (*Self::asm(this)).base_reducer_stack, StoreOp::value(store), -1), (*store).kind, (*store).stored_rep, (*this).skipped_write_barrier_kind, StoreOp::memory_order(store), (*store).offset, (*store).element_size_log2, (*store).maybe_initializing_or_transitioning, StoreOp::trusted_pointer_tag(store));
            return V::invalid();
        }
        // Checking if we can realx a FullWriteBarrier into a PointerWriteBarrier.
        // Note that it's important to do this here in REDUCE_INPUT_GRAPH rather
        // than in a REDUCE method, since this allows decide_object_is_smi to see
        // Allocates from the input_graph (which don't exist in the output graph
        // since the current reducer lowers them).
        if matches!((*store).write_barrier, WriteBarrierKind::FullWriteBarrier)
            && matches!(
                decide_object_is_smi(
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::input_graph(Self::asm(this)),
                    V::<Object>::from_op_index(StoreOp::value(store)),
                    0
                ),
                IsSmiDecision::False
            )
        {
            AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::store_optional_op_index_atomic_memory_order(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, GraphVisitorEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::map_to_new_graph_op_index_op_index(&raw mut (*Self::asm(this)).base_reducer_stack, StoreOp::base(store), -1), GraphVisitorEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::map_to_new_graph_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack, StoreOp::index(store), -1), GraphVisitorEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::map_to_new_graph_op_index_op_index(&raw mut (*Self::asm(this)).base_reducer_stack, StoreOp::value(store), -1), (*store).kind, (*store).stored_rep, WriteBarrierKind::PointerWriteBarrier, StoreOp::memory_order(store), (*store).offset, (*store).element_size_log2, (*store).maybe_initializing_or_transitioning, StoreOp::trusted_pointer_tag(store));
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducerLateEscapeAnalysisReducerMemoryOptimizationReducer>::reduce_input_graph_store(this as *mut UniformReducerAdapter<ValueNumberingReducerLateEscapeAnalysisReducerMemoryOptimizationReducer>, ig_index.base, store))
    }

    #[inline]
    pub unsafe fn reduce_allocate(
        this: *mut Self,
        size: V<WordWithBits<64>>,
        mut type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> V<HeapObject> {
        if matches!(type_, AllocationType::SharedOld) {
            let allocate_builtin = AssemblerOpInterface::<
                ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >::number_constant_f64::<
                ValueNumberingReducerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >,
                builtin::WasmAllocateInSharedHeap as f64,
            )
            .base;
            let allocated = AssemblerOpInterface::<
                ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >::call::<UntaggedUnion<Any, None_>>(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >,
                V::<UntaggedUnionWord64>::from_op_index(allocate_builtin),
                initializer_list::<OpIndex> {
                    __begin: &[
                        size.base,
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                        >::smi_constant_assembler(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                                >,
                            Smi::from_int(alignment as i32),
                        )
                        .base,
                    ] as *const [OpIndex; 2] as *const OpIndex,
                    __size: 2,
                },
                Self::allocate_wasm_shared_builtin_descriptor::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this),
                OpEffects::new().can_call_anything(),
            )
            .base;
            return V::from_op_index(allocated);
        }
        if FlagValues::SINGLE_GENERATION.to_bool() && matches!(type_, AllocationType::Young) {
            type_ = AllocationType::Old;
        }
        let top_address = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::isolate_field_late_escape_analysis_reducer(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                >,
            if matches!(type_, AllocationType::Young) {
                IsolateFieldId::NewAllocationInfoTop
            } else {
                IsolateFieldId::OldAllocationInfoTop
            },
        ));
        if MemoryAnalyzer::is_folded_allocation(
            optional_2::<MemoryAnalyzer, OptionalMoveBaseMemoryAnalyzer>::arrow_mut(&raw mut (*this).analyzer),
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::current_operation_origin(Self::asm(this)),
        ) {
            let obj_addr = V::<WordWithBits<64>>::from_op_index(VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::get_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer, Self::top(this, type_)));
            VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::set_variable::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer, Self::top(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::word_ptr_add_late_escape_analysis_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_op_index(VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::get_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer, Self::top(this, type_))), ConstOrVWord64::from_v(size)).base);
            AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, top_address.base, VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::get_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer, Self::top(this, type_)), MemoryRepresentation::uint_ptr(), 0);
            return AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::bitcast_word_ptr_to_heap_object(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::word_ptr_add_late_escape_analysis_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(obj_addr), ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::int_ptr_constant_late_escape_analysis_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, HEAP_OBJECT_TAG as isize))));
        }
        VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::set_variable::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer, Self::top(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::load_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, top_address.base, MemoryRepresentation::uint_ptr()));
        let allocate_builtin: V<UntaggedUnionWord64> =
            if !(*optional_2::<MemoryAnalyzer, OptionalMoveBaseMemoryAnalyzer>::arrow_mut(&raw mut (*this).analyzer))
                .is_wasm
            {
                if matches!(type_, AllocationType::Young) {
                    V::<UntaggedUnionWord64>::from_v_code(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >::builtin_code::<
                        ValueNumberingReducerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                            >,
                        builtin::AllocateInYoungGeneration,
                        (*this).isolate,
                    ))
                } else {
                    V::<UntaggedUnionWord64>::from_v_code(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >::builtin_code::<
                        ValueNumberingReducerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                            >,
                        builtin::AllocateInOldGeneration,
                        (*this).isolate,
                    ))
                }
            } else {
                // This lowering is used by Wasm, where we compile isolate-independent
                // code. Builtin calls simply encode the target builtin ID, which will
                // be patched to the builtin's address later.
                if (*this).isolate.is_null() {
                    let builtin: Builtin = if matches!(type_, AllocationType::Young) {
                        builtin::WasmAllocateInYoungGeneration
                    } else {
                        builtin::WasmAllocateInOldGeneration
                    };
                    V::<UntaggedUnionWord64>::from_v_smi(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >::smi_constant_assembler(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                            >,
                        Smi::from_enum_builtin(builtin),
                    ))
                } else if matches!(type_, AllocationType::Young) {
                    V::<UntaggedUnionWord64>::from_v_code(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >::builtin_code::<
                        ValueNumberingReducerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                            >,
                        builtin::WasmAllocateInYoungGeneration,
                        (*this).isolate,
                    ))
                } else {
                    V::<UntaggedUnionWord64>::from_v_code(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >::builtin_code::<
                        ValueNumberingReducerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                            >,
                        builtin::WasmAllocateInOldGeneration,
                        (*this).isolate,
                    ))
                }
            };
        let call_runtime = AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::new_block(Self::asm(this));
        let done = AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::new_block(Self::asm(this));
        let limit_address = Self::get_limit_address(this, type_);
        // If the allocation size is not statically known or is known to be larger
        // than MAX_REGULAR_HEAP_OBJECT_SIZE, do not update {top(type)} in case of a
        // runtime call. This is needed because we cannot allocation-fold large and
        // normal-sized objects.
        let mut constant_size: usize = 0;
        if !(*AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::matcher(&raw mut (*Self::asm(this)).base_reducer_stack as *const AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>)).match_integral_word_constant_usize(V::<Any>::from_v_word64_word_with_bits(size), WordRepresentation::word_ptr(), &raw mut constant_size, std::ptr::null_mut::<isize>()) || constant_size > MAX_REGULAR_HEAP_OBJECT_SIZE as usize {
            let result = VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::new_loop_invariant_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer, RegisterRepresentation::tagged().base);
            if constant_size == 0 {
                // Check if we can do bump pointer allocation here.
                let top_value = V::<WordWithBits<64>>::from_op_index(VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::get_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer, Self::top(this, type_)));
                VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::set_variable::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer, result, AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::bitcast_word_ptr_to_heap_object(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::word_ptr_add_late_escape_analysis_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(top_value), ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::int_ptr_constant_late_escape_analysis_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, HEAP_OBJECT_TAG as isize)))).base);
                let new_top = AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::word_ptr_add_late_escape_analysis_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(top_value), ConstOrVWord64::from_v(size));
                let limit = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::load_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, limit_address.base, MemoryRepresentation::uint_ptr()));
                AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::goto_if_not(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::uint_ptr_less_than_assembler(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(new_top), ConstOrVWord64::from_v(limit)), BranchHint::True), call_runtime);
                AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::goto_if_not(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::uint_ptr_less_than_assembler(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(size), ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::int_ptr_constant_late_escape_analysis_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, MAX_REGULAR_HEAP_OBJECT_SIZE as isize))), BranchHint::True), call_runtime);
                if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
                    Self::set_last_young_allocation(this, type_, top_value);
                }
                VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::set_variable::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer, Self::top(this, type_), new_top.base);
                AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, top_address.base, new_top.base, MemoryRepresentation::uint_ptr(), 0);
                AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::goto(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, done);
            }
            if constant_size != 0 || AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::bind(Self::asm(this), call_runtime) {
                VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::set_variable::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer, result, AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::call::<HeapObject>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, allocate_builtin, initializer_list::<OpIndex> { __begin: &[size.base] as *const [OpIndex; 1] as *const OpIndex, __size: 1 }, Self::allocate_builtin_descriptor::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this), OpEffects::new().can_allocate()).base);
                AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::goto(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, done);
            }
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::bind_reachable(Self::asm(this), done);
            return V::from_op_index(VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::get_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer, result));
        }
        let mut c = MemoryAnalyzer::reserved_size(
            optional_2::<MemoryAnalyzer, OptionalMoveBaseMemoryAnalyzer>::arrow_mut(&raw mut (*this).analyzer),
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::current_operation_origin(Self::asm(this)),
        );
        let reservation_size: V<WordWithBits<64>> = if c.to_bool() {
            AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::uint_ptr_constant_late_escape_analysis_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, *optional::<u32>::deref_mut(&raw mut c) as usize)
        } else {
            size
        };
        // Check if we can do bump pointer allocation here.
        let reachable = AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::goto_if_not_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::uint_ptr_less_than_assembler(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(size), ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::int_ptr_constant_late_escape_analysis_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, MAX_REGULAR_HEAP_OBJECT_SIZE as isize))), call_runtime, BranchHint::True) != GOTO_DESTINATION;
        if reachable {
            let limit = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >::load_off_heap(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >,
                limit_address.base,
                MemoryRepresentation::uint_ptr(),
            ));
            AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::branch_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::uint_ptr_less_than_assembler(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::word_ptr_add_late_escape_analysis_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_op_index(VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::get_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer, Self::top(this, type_))), ConstOrVWord64::from_v(reservation_size))), ConstOrVWord64::from_v(limit)), done, call_runtime, BranchHint::True);
        }
        // Call the runtime if bump pointer area exhausted.
        if AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::bind(Self::asm(this), call_runtime) {
            let allocated = AssemblerOpInterface::<
                ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >::call::<HeapObject>(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >,
                allocate_builtin,
                initializer_list::<OpIndex> {
                    __begin: &[reservation_size.base] as *const [OpIndex; 1] as *const OpIndex,
                    __size: 1,
                },
                Self::allocate_builtin_descriptor::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this),
                OpEffects::new().can_allocate(),
            );
            VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::set_variable::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer, Self::top(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::word_ptr_sub_assembler(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::bitcast_heap_object_to_word_ptr(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, allocated)), ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::int_ptr_constant_late_escape_analysis_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, HEAP_OBJECT_TAG as isize))).base);
            AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::goto(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >,
                done,
            );
        }
        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::bind_reachable(Self::asm(this), done);
        // Compute the new top and write it back.
        let obj_addr = V::<WordWithBits<64>>::from_op_index(VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::get_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer, Self::top(this, type_)));
        if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
            Self::set_last_young_allocation(this, type_, obj_addr);
        }
        VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::set_variable::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer, Self::top(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::word_ptr_add_late_escape_analysis_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_op_index(VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::get_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer, Self::top(this, type_))), ConstOrVWord64::from_v(size)).base);
        AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, top_address.base, VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::get_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer, Self::top(this, type_)), MemoryRepresentation::uint_ptr(), 0);
        AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::bitcast_word_ptr_to_heap_object(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::word_ptr_add_late_escape_analysis_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(obj_addr), ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::int_ptr_constant_late_escape_analysis_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, HEAP_OBJECT_TAG as isize))))
    }

    #[inline]
    pub unsafe fn reduce_load_external_pointer(
        this: *mut Self,
        handle: V<WordWithBits<32>>,
        tag_range: TagRange,
    ) -> V<WordWithBits<64>> {
        // Decode loaded external pointer.
        let table_address: V<WordWithBits<64>> = if is_shared_external_pointer_type(tag_range) {
            let table_address_address =
                V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                >::isolate_field_late_escape_analysis_reducer(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                        >,
                    IsolateFieldId::SharedExternalPointerTable,
                ));
            V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >::load_off_heap(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >,
                table_address_address.base,
                MemoryRepresentation::uint_ptr(),
            ))
        } else {
            V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >::isolate_field_late_escape_analysis_reducer(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >,
                IsolateFieldId::ExternalPointerTable,
            ))
        };
        let table = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::load_off_heap_i32(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                >,
            table_address.base,
            Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET,
            MemoryRepresentation::uint_ptr(),
        ));
        let index = AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::word32_shift_right_logical_assembler(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, ConstOrVWord32::from_v(handle), ConstOrVWord32::new(EXTERNAL_POINTER_INDEX_SHIFT));
        let pointer = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::load_off_heap_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, table.base, OptionalOpIndex::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::change_uint32_to_uint64_assembler(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, ConstOrVWord32::from_v(index)).base), 0, MemoryRepresentation::uint64()));
        // We don't expect to see empty fields here. If this is ever needed,
        // consider using an dedicated empty value entry for those tags instead
        // (i.e. an entry with the right tag and nullptr payload).
        let done = AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::new_block(Self::asm(this));
        if tag_range.size() == 1 {
            // The common and simple case: we expect a specific tag.
            let mut tag_bits = AssemblerOpInterface::<
                ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >::word64_bitwise_and_assembler(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >,
                ConstOrVWord64::from_v(pointer),
                ConstOrVWord64::new(EXTERNAL_POINTER_TAG_MASK),
            );
            tag_bits = AssemblerOpInterface::<
                ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >::word64_shift_right_logical_assembler(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >,
                ConstOrVWord64::from_v(tag_bits),
                ConstOrVWord32::new(EXTERNAL_POINTER_TAG_SHIFT as u32),
            );
            let tag = AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::truncate_word64_to_word32_assembler(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(tag_bits));
            AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::goto_if_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::word32_equal_late_escape_analysis_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, ConstOrVWord32::from_v(tag), ConstOrVWord32::new(tag_range.first as u32)), done, BranchHint::True);
            // TODO(saelo): it would be nicer to abort here with
            // AbortReason::ExternalPointerTagMismatch. That might require adding a
            // builtin call here though, which is not currently available.
            AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::unreachable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>);
        } else {
            // Not currently supported. Implement once needed.
            unreachable!();
        }
        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::bind_reachable(Self::asm(this), done);
        AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::word64_bitwise_and_assembler(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(pointer), ConstOrVWord64::new(EXTERNAL_POINTER_PAYLOAD_MASK))
    }

    #[inline]
    pub unsafe fn reduce_major_gc_for_compiler_testing(this: *mut Self) -> V<None_> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::call_runtime_major_gc_for_compiler_testing::<ValueNumberingReducerLateEscapeAnalysisReducerMemoryOptimizationReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::no_context_constant_assembler(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>), &NoArguments { _empty: 0 });
        V::invalid()
    }

    #[inline]
    pub unsafe fn top(this: *mut Self, type_: AllocationType) -> SnapshotTableKeyVariableData {
        if !(*(&raw mut (*this).top as *mut optional<SnapshotTableKeyVariableData>).offset(type_ as isize))
            .base
            .base
            .base
            .base
            .base
            .has_value()
        {
            optional::<SnapshotTableKeyVariableData>::emplace((&raw mut (*this).top as *mut optional<SnapshotTableKeyVariableData>).offset(type_ as isize), &mut VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer::new_loop_invariant_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer, RegisterRepresentation::word_ptr().base));
        }
        *optional::<SnapshotTableKeyVariableData>::value_mut(
            (&raw mut (*this).top as *mut optional<SnapshotTableKeyVariableData>).offset(type_ as isize),
        )
    }

    #[inline]
    pub unsafe fn set_last_young_allocation(this: *mut Self, type_: AllocationType, obj: V<WordWithBits<64>>) {
        let last_value: V<WordWithBits<64>> = if matches!(type_, AllocationType::Young) {
            obj
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::int_ptr_constant_late_escape_analysis_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, 0)
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>::isolate_field_late_escape_analysis_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>>, IsolateFieldId::LastYoungAllocation), last_value.base, MemoryRepresentation::uint_ptr(), 0);
    }

    #[inline]
    pub unsafe fn get_limit_address(this: *mut Self, type_: AllocationType) -> V<WordWithBits<64>> {
        V::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::isolate_field_late_escape_analysis_reducer(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                >,
            if matches!(type_, AllocationType::Young) {
                IsolateFieldId::NewAllocationInfoLimit
            } else {
                IsolateFieldId::OldAllocationInfoLimit
            },
        ))
    }
}

impl
    MemoryOptimizationReducer<
        EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer>,
    >
{
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerMachineOptimizationReducerMemoryOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerMachineOptimizationReducerMemoryOptimizationReducer
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store(this: *mut Self, ig_index: V<None_>, store: *const StoreOp) -> V<None_> {
        if !matches!((*store).write_barrier, WriteBarrierKind::AssertNoWriteBarrier) {
            // We cannot skip this optimization if we have to eliminate a
            // {AssertNoWriteBarrier}.
            if should_skip_optimization_step() {
                return V::from_op_index(UniformReducerAdapter::<
                    ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer,
                >::reduce_input_graph_store(
                    this as *mut UniformReducerAdapter<
                        ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer,
                    >,
                    ig_index.base,
                    store,
                ));
            }
        }
        if RawHashSetNone::count::<V<None_>, V<None_>, FlatHashSetPolicy<V<None_>>>(
            &raw const (*optional_2::<MemoryAnalyzer, OptionalMoveBaseMemoryAnalyzer>::arrow_mut(
                &raw mut (*this).analyzer,
            ))
            .skipped_write_barriers
            .base
            .base,
            &raw const ig_index,
        ) != 0
        {
            AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::store_optional_op_index_atomic_memory_order(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, GraphVisitor::<MachineOptimizationReducerMemoryOptimizationReducer>::map_to_new_graph_op_index_op_index_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_memory_optimization_reducer_machine_optimization_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, StoreOp::base(store), -1), GraphVisitor::<MachineOptimizationReducerMemoryOptimizationReducer>::map_to_new_graph_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack, StoreOp::index(store), -1), GraphVisitor::<MachineOptimizationReducerMemoryOptimizationReducer>::map_to_new_graph_op_index_op_index_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_memory_optimization_reducer_machine_optimization_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, StoreOp::value(store), -1), (*store).kind, (*store).stored_rep, (*this).skipped_write_barrier_kind, StoreOp::memory_order(store), (*store).offset, (*store).element_size_log2, (*store).maybe_initializing_or_transitioning, StoreOp::trusted_pointer_tag(store));
            return V::invalid();
        }
        // Checking if we can realx a FullWriteBarrier into a PointerWriteBarrier.
        // Note that it's important to do this here in REDUCE_INPUT_GRAPH rather
        // than in a REDUCE method, since this allows decide_object_is_smi to see
        // Allocates from the input_graph (which don't exist in the output graph
        // since the current reducer lowers them).
        if matches!((*store).write_barrier, WriteBarrierKind::FullWriteBarrier)
            && matches!(
                decide_object_is_smi(
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer::input_graph(Self::asm(this)),
                    V::<Object>::from_op_index(StoreOp::value(store)),
                    0
                ),
                IsSmiDecision::False
            )
        {
            AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::store_optional_op_index_atomic_memory_order(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, GraphVisitor::<MachineOptimizationReducerMemoryOptimizationReducer>::map_to_new_graph_op_index_op_index_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_memory_optimization_reducer_machine_optimization_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, StoreOp::base(store), -1), GraphVisitor::<MachineOptimizationReducerMemoryOptimizationReducer>::map_to_new_graph_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack, StoreOp::index(store), -1), GraphVisitor::<MachineOptimizationReducerMemoryOptimizationReducer>::map_to_new_graph_op_index_op_index_graph_emitter_reducer_base_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_memory_optimization_reducer_machine_optimization_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, StoreOp::value(store), -1), (*store).kind, (*store).stored_rep, WriteBarrierKind::PointerWriteBarrier, StoreOp::memory_order(store), (*store).offset, (*store).element_size_log2, (*store).maybe_initializing_or_transitioning, StoreOp::trusted_pointer_tag(store));
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer,
        >::reduce_input_graph_store(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer,
            >,
            ig_index.base,
            store,
        ))
    }

    #[inline]
    pub unsafe fn reduce_allocate(
        this: *mut Self,
        size: V<WordWithBits<64>>,
        mut type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> V<HeapObject> {
        if matches!(type_, AllocationType::SharedOld) {
            let allocate_builtin = AssemblerOpInterface::<
                ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
            >::number_constant_f64::<()>(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                builtin::WasmAllocateInSharedHeap as f64,
            )
            .base;
            let allocated = AssemblerOpInterface::<
                ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
            >::call::<UntaggedUnion<Any, None_>>(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                V::<UntaggedUnionWord64>::from_op_index(allocate_builtin),
                initializer_list::<OpIndex> {
                    __begin: &[
                        size.base,
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                        >::smi_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                                >,
                            Smi::from_int(alignment as i32),
                        )
                        .base,
                    ] as *const [OpIndex; 2] as *const OpIndex,
                    __size: 2,
                },
                Self::allocate_wasm_shared_builtin_descriptor::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this),
                OpEffects::new().can_call_anything(),
            )
            .base;
            return V::from_op_index(allocated);
        }
        if FlagValues::SINGLE_GENERATION.to_bool() && matches!(type_, AllocationType::Young) {
            type_ = AllocationType::Old;
        }
        let top_address = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
        >::isolate_field(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
            if matches!(type_, AllocationType::Young) {
                IsolateFieldId::NewAllocationInfoTop
            } else {
                IsolateFieldId::OldAllocationInfoTop
            },
        ));
        if MemoryAnalyzer::is_folded_allocation(
            optional_2::<MemoryAnalyzer, OptionalMoveBaseMemoryAnalyzer>::arrow_mut(&raw mut (*this).analyzer),
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer::current_operation_origin(Self::asm(this)),
        ) {
            let obj_addr = V::<WordWithBits<64>>::from_op_index(VariableReducer::<
                MachineOptimizationReducerMemoryOptimizationReducer,
            >::get_variable(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut VariableReducer<MachineOptimizationReducerMemoryOptimizationReducer>,
                Self::top(this, type_),
            ));
            VariableReducer::<MachineOptimizationReducerMemoryOptimizationReducer>::set_variable::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<MachineOptimizationReducerMemoryOptimizationReducer>, Self::top(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::word_ptr_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_op_index(VariableReducer::<MachineOptimizationReducerMemoryOptimizationReducer>::get_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<MachineOptimizationReducerMemoryOptimizationReducer>, Self::top(this, type_))), ConstOrVWord64::from_v(size)).base);
            AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, top_address.base, VariableReducer::<MachineOptimizationReducerMemoryOptimizationReducer>::get_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<MachineOptimizationReducerMemoryOptimizationReducer>, Self::top(this, type_)), MemoryRepresentation::uint_ptr(), 0);
            return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::bitcast_word_ptr_to_heap_object(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::word_ptr_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(obj_addr), ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::int_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, HEAP_OBJECT_TAG as isize))));
        }
        VariableReducer::<MachineOptimizationReducerMemoryOptimizationReducer>::set_variable::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<MachineOptimizationReducerMemoryOptimizationReducer>, Self::top(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::load_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, top_address.base, MemoryRepresentation::uint_ptr()));
        let allocate_builtin: V<UntaggedUnionWord64> =
            if !(*optional_2::<MemoryAnalyzer, OptionalMoveBaseMemoryAnalyzer>::arrow_mut(&raw mut (*this).analyzer))
                .is_wasm
            {
                if matches!(type_, AllocationType::Young) {
                    V::<UntaggedUnionWord64>::from_v_code(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                    >::builtin_code::<()>(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                            >,
                        builtin::AllocateInYoungGeneration,
                        (*this).isolate,
                    ))
                } else {
                    V::<UntaggedUnionWord64>::from_v_code(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                    >::builtin_code::<()>(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                            >,
                        builtin::AllocateInOldGeneration,
                        (*this).isolate,
                    ))
                }
            } else {
                // This lowering is used by Wasm, where we compile isolate-independent
                // code. Builtin calls simply encode the target builtin ID, which will
                // be patched to the builtin's address later.
                if (*this).isolate.is_null() {
                    let builtin: Builtin = if matches!(type_, AllocationType::Young) {
                        builtin::WasmAllocateInYoungGeneration
                    } else {
                        builtin::WasmAllocateInOldGeneration
                    };
                    V::<UntaggedUnionWord64>::from_v_smi(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                    >::smi_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                            >,
                        Smi::from_enum_builtin(builtin),
                    ))
                } else if matches!(type_, AllocationType::Young) {
                    V::<UntaggedUnionWord64>::from_v_code(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                    >::builtin_code::<()>(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                            >,
                        builtin::WasmAllocateInYoungGeneration,
                        (*this).isolate,
                    ))
                } else {
                    V::<UntaggedUnionWord64>::from_v_code(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                    >::builtin_code::<()>(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                            >,
                        builtin::WasmAllocateInOldGeneration,
                        (*this).isolate,
                    ))
                }
            };
        let call_runtime = AssemblerMachineOptimizationReducerMemoryOptimizationReducer::new_block(Self::asm(this));
        let done = AssemblerMachineOptimizationReducerMemoryOptimizationReducer::new_block(Self::asm(this));
        let limit_address = Self::get_limit_address(this, type_);
        // If the allocation size is not statically known or is known to be larger
        // than MAX_REGULAR_HEAP_OBJECT_SIZE, do not update {top(type)} in case of a
        // runtime call. This is needed because we cannot allocation-fold large and
        // normal-sized objects.
        let mut constant_size: usize = 0;
        if !(*AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::matcher(&raw mut (*Self::asm(this)).base_reducer_stack as *const AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>)).match_integral_word_constant_usize(V::<Any>::from_v_word64_word_with_bits(size), WordRepresentation::word_ptr(), &raw mut constant_size, std::ptr::null_mut::<isize>()) || constant_size > MAX_REGULAR_HEAP_OBJECT_SIZE as usize {
            let result = VariableReducer::<MachineOptimizationReducerMemoryOptimizationReducer>::new_loop_invariant_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<MachineOptimizationReducerMemoryOptimizationReducer>, RegisterRepresentation::tagged().base);
            if constant_size == 0 {
                // Check if we can do bump pointer allocation here.
                let top_value = V::<WordWithBits<64>>::from_op_index(VariableReducer::<MachineOptimizationReducerMemoryOptimizationReducer>::get_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<MachineOptimizationReducerMemoryOptimizationReducer>, Self::top(this, type_)));
                VariableReducer::<MachineOptimizationReducerMemoryOptimizationReducer>::set_variable::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<MachineOptimizationReducerMemoryOptimizationReducer>, result, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::bitcast_word_ptr_to_heap_object(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::word_ptr_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(top_value), ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::int_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, HEAP_OBJECT_TAG as isize)))).base);
                let new_top = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::word_ptr_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(top_value), ConstOrVWord64::from_v(size));
                let limit = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::load_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, limit_address.base, MemoryRepresentation::uint_ptr()));
                AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::goto_if_not(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::uint_ptr_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(new_top), ConstOrVWord64::from_v(limit)), BranchHint::True), call_runtime);
                AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::goto_if_not(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::uint_ptr_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(size), ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::int_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, MAX_REGULAR_HEAP_OBJECT_SIZE as isize))), BranchHint::True), call_runtime);
                if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
                    Self::set_last_young_allocation(this, type_, top_value);
                }
                VariableReducer::<MachineOptimizationReducerMemoryOptimizationReducer>::set_variable::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<MachineOptimizationReducerMemoryOptimizationReducer>, Self::top(this, type_), new_top.base);
                AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, top_address.base, new_top.base, MemoryRepresentation::uint_ptr(), 0);
                AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::goto(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, done);
            }
            if constant_size != 0 || AssemblerMachineOptimizationReducerMemoryOptimizationReducer::bind(Self::asm(this), call_runtime) {
                VariableReducer::<MachineOptimizationReducerMemoryOptimizationReducer>::set_variable::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<MachineOptimizationReducerMemoryOptimizationReducer>, result, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::call::<HeapObject>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, allocate_builtin, initializer_list::<OpIndex> { __begin: &[size.base] as *const [OpIndex; 1] as *const OpIndex, __size: 1 }, Self::allocate_builtin_descriptor::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this), OpEffects::new().can_allocate()).base);
                AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::goto(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, done);
            }
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer::bind_reachable(Self::asm(this), done);
            return V::from_op_index(VariableReducer::<MachineOptimizationReducerMemoryOptimizationReducer>::get_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<MachineOptimizationReducerMemoryOptimizationReducer>, result));
        }
        let mut c = MemoryAnalyzer::reserved_size(
            optional_2::<MemoryAnalyzer, OptionalMoveBaseMemoryAnalyzer>::arrow_mut(&raw mut (*this).analyzer),
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer::current_operation_origin(Self::asm(this)),
        );
        let reservation_size: V<WordWithBits<64>> = if c.to_bool() {
            AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::uint_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, *optional::<u32>::deref_mut(&raw mut c) as usize)
        } else {
            size
        };
        // Check if we can do bump pointer allocation here.
        let reachable = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::goto_if_not_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::uint_ptr_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(size), ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::int_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, MAX_REGULAR_HEAP_OBJECT_SIZE as isize))), call_runtime, BranchHint::True) != GOTO_DESTINATION;
        if reachable {
            let limit = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
            >::load_off_heap(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                limit_address.base,
                MemoryRepresentation::uint_ptr(),
            ));
            AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::branch_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::uint_ptr_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::word_ptr_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_op_index(VariableReducer::<MachineOptimizationReducerMemoryOptimizationReducer>::get_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<MachineOptimizationReducerMemoryOptimizationReducer>, Self::top(this, type_))), ConstOrVWord64::from_v(reservation_size))), ConstOrVWord64::from_v(limit)), done, call_runtime, BranchHint::True);
        }
        // Call the runtime if bump pointer area exhausted.
        if AssemblerMachineOptimizationReducerMemoryOptimizationReducer::bind(Self::asm(this), call_runtime) {
            let allocated = AssemblerOpInterface::<
                ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
            >::call::<HeapObject>(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                allocate_builtin,
                initializer_list::<OpIndex> {
                    __begin: &[reservation_size.base] as *const [OpIndex; 1] as *const OpIndex,
                    __size: 1,
                },
                Self::allocate_builtin_descriptor::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this),
                OpEffects::new().can_allocate(),
            );
            VariableReducer::<MachineOptimizationReducerMemoryOptimizationReducer>::set_variable::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<MachineOptimizationReducerMemoryOptimizationReducer>, Self::top(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::word_ptr_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::bitcast_heap_object_to_word_ptr(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, allocated)), ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::int_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, HEAP_OBJECT_TAG as isize))).base);
            AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::goto(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                done,
            );
        }
        AssemblerMachineOptimizationReducerMemoryOptimizationReducer::bind_reachable(Self::asm(this), done);
        // Compute the new top and write it back.
        let obj_addr = V::<WordWithBits<64>>::from_op_index(VariableReducer::<
            MachineOptimizationReducerMemoryOptimizationReducer,
        >::get_variable(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut VariableReducer<MachineOptimizationReducerMemoryOptimizationReducer>,
            Self::top(this, type_),
        ));
        if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
            Self::set_last_young_allocation(this, type_, obj_addr);
        }
        VariableReducer::<MachineOptimizationReducerMemoryOptimizationReducer>::set_variable::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<MachineOptimizationReducerMemoryOptimizationReducer>, Self::top(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::word_ptr_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_op_index(VariableReducer::<MachineOptimizationReducerMemoryOptimizationReducer>::get_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<MachineOptimizationReducerMemoryOptimizationReducer>, Self::top(this, type_))), ConstOrVWord64::from_v(size)).base);
        AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, top_address.base, VariableReducer::<MachineOptimizationReducerMemoryOptimizationReducer>::get_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<MachineOptimizationReducerMemoryOptimizationReducer>, Self::top(this, type_)), MemoryRepresentation::uint_ptr(), 0);
        AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::bitcast_word_ptr_to_heap_object(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::word_ptr_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(obj_addr), ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::int_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, HEAP_OBJECT_TAG as isize))))
    }

    #[inline]
    pub unsafe fn reduce_load_external_pointer(
        this: *mut Self,
        handle: V<WordWithBits<32>>,
        tag_range: TagRange,
    ) -> V<WordWithBits<64>> {
        // Decode loaded external pointer.
        let table_address: V<WordWithBits<64>> = if is_shared_external_pointer_type(tag_range) {
            let table_address_address = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
            >::isolate_field(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                IsolateFieldId::SharedExternalPointerTable,
            ));
            V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
            >::load_off_heap(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                table_address_address.base,
                MemoryRepresentation::uint_ptr(),
            ))
        } else {
            V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
            >::isolate_field(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                IsolateFieldId::ExternalPointerTable,
            ))
        };
        let table = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
        >::load_off_heap_i32(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
            table_address.base,
            Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET,
            MemoryRepresentation::uint_ptr(),
        ));
        let index = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::word32_shift_right_logical(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, ConstOrVWord32::from_v(handle), ConstOrVWord32::new(EXTERNAL_POINTER_INDEX_SHIFT));
        let pointer = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::load_off_heap_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, table.base, OptionalOpIndex::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::change_uint32_to_uint64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, ConstOrVWord32::from_v(index)).base), 0, MemoryRepresentation::uint64()));
        // We don't expect to see empty fields here. If this is ever needed,
        // consider using an dedicated empty value entry for those tags instead
        // (i.e. an entry with the right tag and nullptr payload).
        let done = AssemblerMachineOptimizationReducerMemoryOptimizationReducer::new_block(Self::asm(this));
        if tag_range.size() == 1 {
            // The common and simple case: we expect a specific tag.
            let mut tag_bits = AssemblerOpInterface::<
                ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
            >::word64_bitwise_and(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                ConstOrVWord64::from_v(pointer),
                ConstOrVWord64::new(EXTERNAL_POINTER_TAG_MASK),
            );
            tag_bits = AssemblerOpInterface::<
                ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
            >::word64_shift_right_logical(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                ConstOrVWord64::from_v(tag_bits),
                ConstOrVWord32::new(EXTERNAL_POINTER_TAG_SHIFT as u32),
            );
            let tag = AssemblerOpInterface::<
                ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
            >::truncate_word64_to_word32(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                ConstOrVWord64::from_v(tag_bits),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::goto_if_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, ConstOrVWord32::from_v(tag), ConstOrVWord32::new(tag_range.first as u32)), done, BranchHint::True);
            // TODO(saelo): it would be nicer to abort here with
            // AbortReason::ExternalPointerTagMismatch. That might require adding a
            // builtin call here though, which is not currently available.
            AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::unreachable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>);
        } else {
            // Not currently supported. Implement once needed.
            unreachable!();
        }
        AssemblerMachineOptimizationReducerMemoryOptimizationReducer::bind_reachable(Self::asm(this), done);
        AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::word64_bitwise_and(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, ConstOrVWord64::from_v(pointer), ConstOrVWord64::new(EXTERNAL_POINTER_PAYLOAD_MASK))
    }

    #[inline]
    pub unsafe fn reduce_major_gc_for_compiler_testing(this: *mut Self) -> V<None_> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::call_runtime_major_gc_for_compiler_testing::<()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::no_context_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>), &NoArguments { _empty: 0 });
        V::invalid()
    }

    #[inline]
    pub unsafe fn top(this: *mut Self, type_: AllocationType) -> SnapshotTableKeyVariableData {
        if !(*(&raw mut (*this).top as *mut optional<SnapshotTableKeyVariableData>).offset(type_ as isize))
            .base
            .base
            .base
            .base
            .base
            .has_value()
        {
            optional::<SnapshotTableKeyVariableData>::emplace((&raw mut (*this).top as *mut optional<SnapshotTableKeyVariableData>).offset(type_ as isize), &mut VariableReducer::<MachineOptimizationReducerMemoryOptimizationReducer>::new_loop_invariant_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<MachineOptimizationReducerMemoryOptimizationReducer>, RegisterRepresentation::word_ptr().base));
        }
        *optional::<SnapshotTableKeyVariableData>::value_mut(
            (&raw mut (*this).top as *mut optional<SnapshotTableKeyVariableData>).offset(type_ as isize),
        )
    }

    #[inline]
    pub unsafe fn set_last_young_allocation(this: *mut Self, type_: AllocationType, obj: V<WordWithBits<64>>) {
        let last_value: V<WordWithBits<64>> = if matches!(type_, AllocationType::Young) {
            obj
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::int_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, 0)
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>::isolate_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>>, IsolateFieldId::LastYoungAllocation), last_value.base, MemoryRepresentation::uint_ptr(), 0);
    }

    #[inline]
    pub unsafe fn get_limit_address(this: *mut Self, type_: AllocationType) -> V<WordWithBits<64>> {
        V::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
        >::isolate_field(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
            if matches!(type_, AllocationType::Young) {
                IsolateFieldId::NewAllocationInfoLimit
            } else {
                IsolateFieldId::OldAllocationInfoLimit
            },
        ))
    }
}

impl MemoryOptimizationReducerStackBottom {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerIfElseCascadeToSwitchReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerIfElseCascadeToSwitchReducer
    }

    #[inline]
    pub unsafe fn reduce_input_graph_store(this: *mut Self, ig_index: V<None_>, store: *const StoreOp) -> V<None_> {
        if !matches!((*store).write_barrier, WriteBarrierKind::AssertNoWriteBarrier) {
            // We cannot skip this optimization if we have to eliminate a
            // {AssertNoWriteBarrier}.
            if should_skip_optimization_step() {
                return V::from_op_index(UniformReducerAdapter::<ValueNumberingReducerIfElseCascadeToSwitchReducer>::reduce_input_graph_store(this as *mut UniformReducerAdapter<ValueNumberingReducerIfElseCascadeToSwitchReducer>, ig_index.base, store));
            }
        }
        if RawHashSetNone::count::<V<None_>, V<None_>, FlatHashSetPolicy<V<None_>>>(
            &raw const (*optional_2::<MemoryAnalyzer, OptionalMoveBaseMemoryAnalyzer>::arrow_mut(
                &raw mut (*this).analyzer,
            ))
            .skipped_write_barriers
            .base
            .base,
            &raw const ig_index,
        ) != 0
        {
            AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::store_optional_op_index_atomic_memory_order(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, GraphVisitor::<IfElseCascadeToSwitchReducer>::map_to_new_graph_op_index_op_index_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_memory_optimization_reducer_late_escape_analysis_reducer_if_else_cascade_to_switch_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, StoreOp::base(store), -1), GraphVisitor::<IfElseCascadeToSwitchReducer>::map_to_new_graph_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack, StoreOp::index(store), -1), GraphVisitor::<IfElseCascadeToSwitchReducer>::map_to_new_graph_op_index_op_index_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_memory_optimization_reducer_late_escape_analysis_reducer_if_else_cascade_to_switch_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, StoreOp::value(store), -1), (*store).kind, (*store).stored_rep, (*this).skipped_write_barrier_kind, StoreOp::memory_order(store), (*store).offset, (*store).element_size_log2, (*store).maybe_initializing_or_transitioning, StoreOp::trusted_pointer_tag(store));
            return V::invalid();
        }
        // Checking if we can realx a FullWriteBarrier into a PointerWriteBarrier.
        // Note that it's important to do this here in REDUCE_INPUT_GRAPH rather
        // than in a REDUCE method, since this allows decide_object_is_smi to see
        // Allocates from the input_graph (which don't exist in the output graph
        // since the current reducer lowers them).
        if matches!((*store).write_barrier, WriteBarrierKind::FullWriteBarrier)
            && matches!(
                decide_object_is_smi(
                    AssemblerIfElseCascadeToSwitchReducer::input_graph(Self::asm(this)),
                    V::<Object>::from_op_index(StoreOp::value(store)),
                    0
                ),
                IsSmiDecision::False
            )
        {
            AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::store_optional_op_index_atomic_memory_order(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, GraphVisitor::<IfElseCascadeToSwitchReducer>::map_to_new_graph_op_index_op_index_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_memory_optimization_reducer_late_escape_analysis_reducer_if_else_cascade_to_switch_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, StoreOp::base(store), -1), GraphVisitor::<IfElseCascadeToSwitchReducer>::map_to_new_graph_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack, StoreOp::index(store), -1), GraphVisitor::<IfElseCascadeToSwitchReducer>::map_to_new_graph_op_index_op_index_assembler_op_interface_value_numbering_reducer_emit_projection_reducer_machine_optimization_reducer_memory_optimization_reducer_late_escape_analysis_reducer_if_else_cascade_to_switch_reducer_no_can_be_invalid(&raw mut (*Self::asm(this)).base_reducer_stack, StoreOp::value(store), -1), (*store).kind, (*store).stored_rep, WriteBarrierKind::PointerWriteBarrier, StoreOp::memory_order(store), (*store).offset, (*store).element_size_log2, (*store).maybe_initializing_or_transitioning, StoreOp::trusted_pointer_tag(store));
            return V::invalid();
        }
        V::from_op_index(
            UniformReducerAdapter::<ValueNumberingReducerIfElseCascadeToSwitchReducer>::reduce_input_graph_store(
                this as *mut UniformReducerAdapter<ValueNumberingReducerIfElseCascadeToSwitchReducer>,
                ig_index.base,
                store,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_allocate(
        this: *mut Self,
        size: V<WordWithBits<64>>,
        mut type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> V<HeapObject> {
        if matches!(type_, AllocationType::SharedOld) {
            let allocate_builtin = AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::number_constant_f64::<()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, builtin::WasmAllocateInSharedHeap as f64).base;
            let allocated = AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::call::<
                UntaggedUnion<Any, None_>,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                V::<UntaggedUnionWord64>::from_op_index(allocate_builtin),
                initializer_list::<OpIndex> {
                    __begin: &[
                        size.base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::smi_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                            Smi::from_int(alignment as i32),
                        )
                        .base,
                    ] as *const [OpIndex; 2] as *const OpIndex,
                    __size: 2,
                },
                Self::allocate_wasm_shared_builtin_descriptor::<AssemblerIfElseCascadeToSwitchReducer>(this),
                OpEffects::new().can_call_anything(),
            )
            .base;
            return V::from_op_index(allocated);
        }
        if FlagValues::SINGLE_GENERATION.to_bool() && matches!(type_, AllocationType::Young) {
            type_ = AllocationType::Old;
        }
        let top_address = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>,
        >::isolate_field(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
            if matches!(type_, AllocationType::Young) {
                IsolateFieldId::NewAllocationInfoTop
            } else {
                IsolateFieldId::OldAllocationInfoTop
            },
        ));
        if MemoryAnalyzer::is_folded_allocation(
            optional_2::<MemoryAnalyzer, OptionalMoveBaseMemoryAnalyzer>::arrow_mut(&raw mut (*this).analyzer),
            AssemblerIfElseCascadeToSwitchReducer::current_operation_origin(Self::asm(this)),
        ) {
            let obj_addr =
                V::<WordWithBits<64>>::from_op_index(VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut VariableReducer<IfElseCascadeToSwitchReducer>,
                    Self::top(this, type_),
                ));
            VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(
                &raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<IfElseCascadeToSwitchReducer>,
                Self::top(this, type_),
                AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::word_ptr_add(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                    ConstOrVWord64::from_op_index(VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut VariableReducer<IfElseCascadeToSwitchReducer>,
                        Self::top(this, type_),
                    )),
                    ConstOrVWord64::from_v(size),
                )
                .base,
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::store_off_heap(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                top_address.base,
                VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut VariableReducer<IfElseCascadeToSwitchReducer>,
                    Self::top(this, type_),
                ),
                MemoryRepresentation::uint_ptr(),
                0,
            );
            return AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::bitcast_word_ptr_to_heap_object(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::word_ptr_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, ConstOrVWord64::from_v(obj_addr), ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::int_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, HEAP_OBJECT_TAG as isize))));
        }
        VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<IfElseCascadeToSwitchReducer>,
            Self::top(this, type_),
            AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::load_off_heap(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                top_address.base,
                MemoryRepresentation::uint_ptr(),
            ),
        );
        let allocate_builtin: V<UntaggedUnionWord64> =
            if !(*optional_2::<MemoryAnalyzer, OptionalMoveBaseMemoryAnalyzer>::arrow_mut(&raw mut (*this).analyzer))
                .is_wasm
            {
                if matches!(type_, AllocationType::Young) {
                    V::<UntaggedUnionWord64>::from_v_code(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>,
                    >::builtin_code::<()>(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                        builtin::AllocateInYoungGeneration,
                        (*this).isolate,
                    ))
                } else {
                    V::<UntaggedUnionWord64>::from_v_code(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>,
                    >::builtin_code::<()>(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                        builtin::AllocateInOldGeneration,
                        (*this).isolate,
                    ))
                }
            } else {
                // This lowering is used by Wasm, where we compile isolate-independent
                // code. Builtin calls simply encode the target builtin ID, which will
                // be patched to the builtin's address later.
                if (*this).isolate.is_null() {
                    let builtin: Builtin = if matches!(type_, AllocationType::Young) {
                        builtin::WasmAllocateInYoungGeneration
                    } else {
                        builtin::WasmAllocateInOldGeneration
                    };
                    V::<UntaggedUnionWord64>::from_v_smi(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>,
                    >::smi_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                        Smi::from_enum_builtin(builtin),
                    ))
                } else if matches!(type_, AllocationType::Young) {
                    V::<UntaggedUnionWord64>::from_v_code(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>,
                    >::builtin_code::<()>(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                        builtin::WasmAllocateInYoungGeneration,
                        (*this).isolate,
                    ))
                } else {
                    V::<UntaggedUnionWord64>::from_v_code(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>,
                    >::builtin_code::<()>(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                        builtin::WasmAllocateInOldGeneration,
                        (*this).isolate,
                    ))
                }
            };
        let call_runtime = AssemblerIfElseCascadeToSwitchReducer::new_block(Self::asm(this));
        let done = AssemblerIfElseCascadeToSwitchReducer::new_block(Self::asm(this));
        let limit_address = Self::get_limit_address(this, type_);
        // If the allocation size is not statically known or is known to be larger
        // than MAX_REGULAR_HEAP_OBJECT_SIZE, do not update {top(type)} in case of a
        // runtime call. This is needed because we cannot allocation-fold large and
        // normal-sized objects.
        let mut constant_size: usize = 0;
        if !(*AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::matcher(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *const AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
        ))
        .match_integral_word_constant_usize(
            V::<Any>::from_v_word64_word_with_bits(size),
            WordRepresentation::word_ptr(),
            &raw mut constant_size,
            std::ptr::null_mut::<isize>(),
        ) || constant_size > MAX_REGULAR_HEAP_OBJECT_SIZE as usize
        {
            let result = VariableReducer::<IfElseCascadeToSwitchReducer>::new_loop_invariant_variable(
                &raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<IfElseCascadeToSwitchReducer>,
                RegisterRepresentation::tagged().base,
            );
            if constant_size == 0 {
                // Check if we can do bump pointer allocation here.
                let top_value = V::<WordWithBits<64>>::from_op_index(
                    VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut VariableReducer<IfElseCascadeToSwitchReducer>,
                        Self::top(this, type_),
                    ),
                );
                VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<IfElseCascadeToSwitchReducer>, result, AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::bitcast_word_ptr_to_heap_object(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::word_ptr_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, ConstOrVWord64::from_v(top_value), ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::int_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, HEAP_OBJECT_TAG as isize)))).base);
                let new_top =
                    AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::word_ptr_add(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                        ConstOrVWord64::from_v(top_value),
                        ConstOrVWord64::from_v(size),
                    );
                let limit = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>,
                >::load_off_heap(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                    limit_address.base,
                    MemoryRepresentation::uint_ptr(),
                ));
                AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::goto_if_not(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::uint_ptr_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, ConstOrVWord64::from_v(new_top), ConstOrVWord64::from_v(limit)), BranchHint::True), call_runtime);
                AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::goto_if_not(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::uint_ptr_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, ConstOrVWord64::from_v(size), ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::int_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, MAX_REGULAR_HEAP_OBJECT_SIZE as isize))), BranchHint::True), call_runtime);
                if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
                    Self::set_last_young_allocation(this, type_, top_value);
                }
                VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut VariableReducer<IfElseCascadeToSwitchReducer>,
                    Self::top(this, type_),
                    new_top.base,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::store_off_heap(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                    top_address.base,
                    new_top.base,
                    MemoryRepresentation::uint_ptr(),
                    0,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::goto(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                    done,
                );
            }
            if constant_size != 0 || AssemblerIfElseCascadeToSwitchReducer::bind(Self::asm(this), call_runtime) {
                VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut VariableReducer<IfElseCascadeToSwitchReducer>,
                    result,
                    AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::call::<HeapObject>(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                        allocate_builtin,
                        initializer_list::<OpIndex> {
                            __begin: &[size.base] as *const [OpIndex; 1] as *const OpIndex,
                            __size: 1,
                        },
                        Self::allocate_builtin_descriptor::<AssemblerIfElseCascadeToSwitchReducer>(this),
                        OpEffects::new().can_allocate(),
                    )
                    .base,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::goto(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                    done,
                );
            }
            AssemblerIfElseCascadeToSwitchReducer::bind_reachable(Self::asm(this), done);
            return V::from_op_index(VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                &raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<IfElseCascadeToSwitchReducer>,
                result,
            ));
        }
        let mut c = MemoryAnalyzer::reserved_size(
            optional_2::<MemoryAnalyzer, OptionalMoveBaseMemoryAnalyzer>::arrow_mut(&raw mut (*this).analyzer),
            AssemblerIfElseCascadeToSwitchReducer::current_operation_origin(Self::asm(this)),
        );
        let reservation_size: V<WordWithBits<64>> = if c.to_bool() {
            AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::uint_ptr_constant(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                *optional::<u32>::deref_mut(&raw mut c) as usize,
            )
        } else {
            size
        };
        // Check if we can do bump pointer allocation here.
        let reachable =
            AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::goto_if_not_word32(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::uint_ptr_less_than(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                    ConstOrVWord64::from_v(size),
                    ConstOrVWord64::from_v(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::int_ptr_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                            MAX_REGULAR_HEAP_OBJECT_SIZE as isize,
                        ),
                    ),
                ),
                call_runtime,
                BranchHint::True,
            ) != GOTO_DESTINATION;
        if reachable {
            let limit = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>,
            >::load_off_heap(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                limit_address.base,
                MemoryRepresentation::uint_ptr(),
            ));
            AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::branch_word32(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::uint_ptr_less_than(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                    ConstOrVWord64::from_v(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::word_ptr_add(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                            ConstOrVWord64::from_op_index(
                                VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut VariableReducer<IfElseCascadeToSwitchReducer>,
                                    Self::top(this, type_),
                                ),
                            ),
                            ConstOrVWord64::from_v(reservation_size),
                        ),
                    ),
                    ConstOrVWord64::from_v(limit),
                ),
                done,
                call_runtime,
                BranchHint::True,
            );
        }
        // Call the runtime if bump pointer area exhausted.
        if AssemblerIfElseCascadeToSwitchReducer::bind(Self::asm(this), call_runtime) {
            let allocated =
                AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::call::<HeapObject>(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                    allocate_builtin,
                    initializer_list::<OpIndex> {
                        __begin: &[reservation_size.base] as *const [OpIndex; 1] as *const OpIndex,
                        __size: 1,
                    },
                    Self::allocate_builtin_descriptor::<AssemblerIfElseCascadeToSwitchReducer>(this),
                    OpEffects::new().can_allocate(),
                );
            VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<IfElseCascadeToSwitchReducer>, Self::top(this, type_), AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::word_ptr_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::bitcast_heap_object_to_word_ptr(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, allocated)), ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::int_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, HEAP_OBJECT_TAG as isize))).base);
            AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::goto(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                done,
            );
        }
        AssemblerIfElseCascadeToSwitchReducer::bind_reachable(Self::asm(this), done);
        // Compute the new top and write it back.
        let obj_addr =
            V::<WordWithBits<64>>::from_op_index(VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                &raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<IfElseCascadeToSwitchReducer>,
                Self::top(this, type_),
            ));
        if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
            Self::set_last_young_allocation(this, type_, obj_addr);
        }
        VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<IfElseCascadeToSwitchReducer>,
            Self::top(this, type_),
            AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::word_ptr_add(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                ConstOrVWord64::from_op_index(VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut VariableReducer<IfElseCascadeToSwitchReducer>,
                    Self::top(this, type_),
                )),
                ConstOrVWord64::from_v(size),
            )
            .base,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::store_off_heap(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
            top_address.base,
            VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                &raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<IfElseCascadeToSwitchReducer>,
                Self::top(this, type_),
            ),
            MemoryRepresentation::uint_ptr(),
            0,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::bitcast_word_ptr_to_heap_object(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::word_ptr_add(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                ConstOrVWord64::from_v(obj_addr),
                ConstOrVWord64::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::int_ptr_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                        HEAP_OBJECT_TAG as isize,
                    ),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_load_external_pointer(
        this: *mut Self,
        handle: V<WordWithBits<32>>,
        tag_range: TagRange,
    ) -> V<WordWithBits<64>> {
        // Decode loaded external pointer.
        let table_address: V<WordWithBits<64>> = if is_shared_external_pointer_type(tag_range) {
            let table_address_address = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>,
            >::isolate_field(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                IsolateFieldId::SharedExternalPointerTable,
            ));
            V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>,
            >::load_off_heap(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                table_address_address.base,
                MemoryRepresentation::uint_ptr(),
            ))
        } else {
            V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>,
            >::isolate_field(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                IsolateFieldId::ExternalPointerTable,
            ))
        };
        let table = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>,
        >::load_off_heap_i32(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
            table_address.base,
            Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET,
            MemoryRepresentation::uint_ptr(),
        ));
        let index =
            AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::word32_shift_right_logical(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                ConstOrVWord32::from_v(handle),
                ConstOrVWord32::new(EXTERNAL_POINTER_INDEX_SHIFT),
            );
        let pointer = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>,
        >::load_off_heap_optional_op_index(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
            table.base,
            OptionalOpIndex::from_op_index(
                AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::change_uint32_to_uint64(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                    ConstOrVWord32::from_v(index),
                )
                .base,
            ),
            0,
            MemoryRepresentation::uint64(),
        ));
        // We don't expect to see empty fields here. If this is ever needed,
        // consider using an dedicated empty value entry for those tags instead
        // (i.e. an entry with the right tag and nullptr payload).
        let done = AssemblerIfElseCascadeToSwitchReducer::new_block(Self::asm(this));
        if tag_range.size() == 1 {
            // The common and simple case: we expect a specific tag.
            let mut tag_bits =
                AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::word64_bitwise_and(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                    ConstOrVWord64::from_v(pointer),
                    ConstOrVWord64::new(EXTERNAL_POINTER_TAG_MASK),
                );
            tag_bits = AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::word64_shift_right_logical(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, ConstOrVWord64::from_v(tag_bits), ConstOrVWord32::new(EXTERNAL_POINTER_TAG_SHIFT as u32));
            let tag = AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::truncate_word64_to_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, ConstOrVWord64::from_v(tag_bits));
            AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::goto_if_word32(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::word32_equal(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                    ConstOrVWord32::from_v(tag),
                    ConstOrVWord32::new(tag_range.first as u32),
                ),
                done,
                BranchHint::True,
            );
            // TODO(saelo): it would be nicer to abort here with
            // AbortReason::ExternalPointerTagMismatch. That might require adding a
            // builtin call here though, which is not currently available.
            AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::unreachable(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
            );
        } else {
            // Not currently supported. Implement once needed.
            unreachable!();
        }
        AssemblerIfElseCascadeToSwitchReducer::bind_reachable(Self::asm(this), done);
        AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::word64_bitwise_and(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
            ConstOrVWord64::from_v(pointer),
            ConstOrVWord64::new(EXTERNAL_POINTER_PAYLOAD_MASK),
        )
    }

    #[inline]
    pub unsafe fn reduce_major_gc_for_compiler_testing(this: *mut Self) -> V<None_> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::call_runtime_major_gc_for_compiler_testing::<()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::no_context_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>), &NoArguments { _empty: 0 });
        V::invalid()
    }

    #[inline]
    pub unsafe fn top(this: *mut Self, type_: AllocationType) -> SnapshotTableKeyVariableData {
        if !(*(&raw mut (*this).top as *mut optional<SnapshotTableKeyVariableData>).offset(type_ as isize))
            .base
            .base
            .base
            .base
            .base
            .has_value()
        {
            optional::<SnapshotTableKeyVariableData>::emplace(
                (&raw mut (*this).top as *mut optional<SnapshotTableKeyVariableData>).offset(type_ as isize),
                &mut VariableReducer::<IfElseCascadeToSwitchReducer>::new_loop_invariant_variable(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut VariableReducer<IfElseCascadeToSwitchReducer>,
                    RegisterRepresentation::word_ptr().base,
                ),
            );
        }
        *optional::<SnapshotTableKeyVariableData>::value_mut(
            (&raw mut (*this).top as *mut optional<SnapshotTableKeyVariableData>).offset(type_ as isize),
        )
    }

    #[inline]
    pub unsafe fn set_last_young_allocation(this: *mut Self, type_: AllocationType, obj: V<WordWithBits<64>>) {
        let last_value: V<WordWithBits<64>> = if matches!(type_, AllocationType::Young) {
            obj
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::int_ptr_constant(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                0,
            )
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::store_off_heap(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::isolate_field(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
                IsolateFieldId::LastYoungAllocation,
            ),
            last_value.base,
            MemoryRepresentation::uint_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn get_limit_address(this: *mut Self, type_: AllocationType) -> V<WordWithBits<64>> {
        V::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>::isolate_field(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterIfElseCascadeToSwitchReducer>>,
            if matches!(type_, AllocationType::Young) {
                IsolateFieldId::NewAllocationInfoLimit
            } else {
                IsolateFieldId::OldAllocationInfoLimit
            },
        ))
    }
}

pub trait Asm<T>: Sized {
    unsafe fn asm(this: *mut Self) -> *mut T;
}

impl Asm<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer> for MemoryOptimizationReducerReducerBase {
    #[inline(always)]
    unsafe fn asm(this: *mut Self) -> *mut AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer {
        MemoryOptimizationReducerReducerBase::asm(this)
    }
}

impl Asm<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>
    for MemoryOptimizationReducer<
        EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer>,
    >
{
    #[inline(always)]
    unsafe fn asm(this: *mut Self) -> *mut AssemblerMachineOptimizationReducerMemoryOptimizationReducer {
        MemoryOptimizationReducer::<
            EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer>,
        >::asm(this)
    }
}

impl Asm<AssemblerIfElseCascadeToSwitchReducer> for MemoryOptimizationReducerStackBottom {
    #[inline(always)]
    unsafe fn asm(this: *mut Self) -> *mut AssemblerIfElseCascadeToSwitchReducer {
        MemoryOptimizationReducerStackBottom::asm(this)
    }
}

pub trait Analyze: Sized {
    unsafe fn analyze(this: *mut Self);
}

impl Analyze for MemoryOptimizationReducerReducerBase {
    #[inline(always)]
    unsafe fn analyze(this: *mut Self) { MemoryOptimizationReducerReducerBase::analyze_reducer_base(this) }
}

impl Analyze
    for MemoryOptimizationReducer<
        EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer>,
    >
{
    #[inline(always)]
    unsafe fn analyze(this: *mut Self) {
        MemoryOptimizationReducer::<
            EmitProjectionReducer<ValueNumberingReducerMachineOptimizationReducerMemoryOptimizationReducer>,
        >::analyze::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)
    }
}

impl Analyze for MemoryOptimizationReducerStackBottom {
    #[inline(always)]
    unsafe fn analyze(this: *mut Self) {
        MemoryOptimizationReducerStackBottom::analyze::<AssemblerIfElseCascadeToSwitchReducer>(this)
    }
}

pub trait ReduceMajorGcForCompilerTesting<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>: Sized {
    unsafe fn reduce_major_gc_for_compiler_testing(this: *mut Self) -> T;
}

impl ReduceMajorGcForCompilerTesting<V<None_>, (), (), (), (), (), (), (), (), (), ()>
    for MemoryOptimizationReducerReducerBase
{
    #[inline(always)]
    unsafe fn reduce_major_gc_for_compiler_testing(this: *mut Self) -> V<None_> {
        MemoryOptimizationReducerReducerBase::reduce_major_gc_for_compiler_testing(this)
    }
}

pub unsafe fn create_allocate_builtin_descriptor(zone: *mut Zone, isolate: *mut Isolate) -> *const TSCallDescriptor {
    TSCallDescriptor::create(
        Linkage::get_stub_call_descriptor(
            zone,
            &AllocateDescriptor::new().base.base,
            StaticCallInterfaceDescriptor::<AllocateDescriptor>::get_stack_parameter_count::<
                1,
                FirstInvalidRegisterHelper_2<1>,
                (),
                0,
                (),
                0,
                (),
                0,
                (),
                0,
                (),
                0,
                AllocateDescriptor,
                { MAX_REGISTER_PARAMS },
            >(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            if !isolate.is_null() { StubCallMode::CallCodeObject } else { StubCallMode::CallBuiltinPointer },
        ),
        StrongAlias::<CanThrowTag, bool>::from_move(false),
        StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        zone,
        std::ptr::null::<JSWasmCallParameters>(),
    )
}

pub unsafe fn create_allocate_wasm_shared_builtin_descriptor(
    zone: *mut Zone,
    isolate: *mut Isolate,
) -> *const TSCallDescriptor {
    TSCallDescriptor::create(
        Linkage::get_stub_call_descriptor(
            zone,
            &WasmAllocateSharedDescriptor::new().base.base,
            StaticCallInterfaceDescriptor::<AllocateDescriptor>::get_stack_parameter_count::<
                1,
                FirstInvalidRegisterHelper_2<1>,
                (),
                0,
                (),
                0,
                (),
                0,
                (),
                0,
                (),
                0,
                AllocateDescriptor,
                { MAX_REGISTER_PARAMS },
            >(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            StubCallMode::CallBuiltinPointer,
        ),
        StrongAlias::<CanThrowTag, bool>::from_move(false),
        StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        zone,
        std::ptr::null::<JSWasmCallParameters>(),
    )
}

impl MemoryAnalyzer {
    pub unsafe fn run(this: *mut Self) {
        optional::<MemoryAnalyzerBlockState>::assign_v_3(
            FixedSidetableBlockState::index(&raw mut (*this).block_states.base, (*this).current_block),
            MemoryAnalyzerBlockState {
                last_allocation: std::ptr::null::<AllocateOp>(),
                reserved_size: optional::<u32>::from_nullopt_t_u32(NULLOPT),
            },
        );
        let end = BlockIndex::with_id(Graph::block_count((*this).input_graph));
        while (*this).current_block.lt(end) {
            (*this).state = *optional::<MemoryAnalyzerBlockState>::deref_mut_2(FixedSidetableBlockState::index(
                &raw mut (*this).block_states.base,
                (*this).current_block,
            ));
            let operations_range = Graph::operations_const(
                (*this).input_graph,
                Graph::get_block_index_const((*this).input_graph, (*this).current_block),
            );
            // Set the next block index here already, to allow it to be changed if
            // needed.
            (*this).current_block = BlockIndex::with_id((*this).current_block.id().wrapping_add(1));
            let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const operations_range);
            let end_2 = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const operations_range);
            while begin.ne(end_2) {
                let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
                Self::process(this, op);
                OperationIterator::<*const Graph>::inc(&raw mut begin);
            }
        }
    }

    pub unsafe fn process(this: *mut Self, op: *const Operation) {
        if should_skip_operation(op) {
            return;
        }
        let alloc_ = Operation::try_cast::<AllocateOp, { OperationT::<AllocateOp>::OPCODE as u8 }>(op);
        if !alloc_.is_null() {
            Self::process_allocation(this, alloc_);
            return;
        }
        let store = Operation::try_cast::<StoreOp, { OperationT::<StoreOp>::OPCODE as u8 }>(op);
        if !store.is_null() {
            Self::process_store(this, store);
            return;
        }
        let t = Operation::effects(op);
        if t.can_allocate_bit() {
            (*this).state = MemoryAnalyzerBlockState::new();
        }
        if Operation::is_block_terminator(op) {
            Self::process_block_terminator(this, op);
        }
    }

    /// Update the successor block states based on the state of the current block.
    /// For loop backedges, we need to re-start the analysis from the loop header
    /// unless the backedge state is unchanged.
    pub unsafe fn process_block_terminator(this: *mut Self, terminator: *const Operation) {
        let goto_op = Operation::try_cast::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>(terminator);
        if !goto_op.is_null() {
            if Graph::is_loop_backedge((*this).input_graph, goto_op) {
                let target_state = FixedSidetableBlockState::index(
                    &raw mut (*this).block_states.base,
                    Block::index((*goto_op).destination),
                );
                let mut old_state = *optional::<MemoryAnalyzerBlockState>::deref_mut_2(target_state);
                Self::merge_current_state_into_successor(this, (*goto_op).destination);
                if MemoryAnalyzerBlockState::ne(
                    &raw mut old_state,
                    optional::<MemoryAnalyzerBlockState>::deref_mut_2(target_state),
                ) {
                    // We can never fold allocations inside of the loop into an
                    // allocation before the loop, since this leads to unbounded
                    // allocation size. An unknown `reserved_size` will prevent adding
                    // allocations inside of the loop.
                    optional::<u32>::assign(
                        &raw mut (*optional::<MemoryAnalyzerBlockState>::arrow_mut(target_state)).reserved_size,
                        NULLOPT,
                    );
                    // Redo the analysis from the beginning of the loop.
                    (*this).current_block = Block::index((*goto_op).destination);
                }
                return;
            } else if Block::is_loop((*goto_op).destination) {
                // Look ahead to detect allocating loops earlier, avoiding a wrong
                // speculation resulting in processing the loop twice.
                let mut range = Graph::operations_const((*this).input_graph, (*goto_op).destination);
                let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
                let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
                while begin.ne(end) {
                    let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
                    let t = Operation::effects(op);
                    if t.can_allocate_bit() && !should_skip_operation(op) {
                        (*this).state = MemoryAnalyzerBlockState::new();
                        break;
                    }
                    OperationIterator::<*const Graph>::inc(&raw mut begin);
                }
            }
        }
        {
            let mut range = rt::room!(SmallVector<*mut Block, 4>);
            successor_blocks(&raw mut range, terminator);
            let _range = rt::guard(&raw mut range);
            for successor in rt::values(
                <SmallVector<*mut Block, 4>>::begin(&raw mut range),
                <SmallVector<*mut Block, 4>>::end(&raw mut range),
            ) {
                Self::merge_current_state_into_successor(this, successor);
            }
        }
    }

    /// We try to merge the new allocation into a previous dominating allocation.
    /// We also allow folding allocations across blocks, as long as there is a
    /// dominating relationship.
    pub unsafe fn process_allocation(this: *mut Self, alloc_: *const AllocateOp) {
        if should_skip_optimization_step() {
            return;
        }
        let mut new_size = optional::<usize>::new_2();
        let size = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(Graph::get(
            (*this).input_graph,
            AllocateOp::size(alloc_).base,
        ));
        if !size.is_null() {
            new_size = optional::<usize>::from_v(ConstantOp::integral(size));
        }
        // If the new allocation has a static size and is of the same type, then we
        // can fold it into the previous allocation unless the folded allocation would
        // exceed `MAX_REGULAR_HEAP_OBJECT_SIZE`.
        if matches!((*this).allocation_folding, AllocationFolding::DoAllocationFolding)
            && !(*this).state.last_allocation.is_null()
            && new_size.base.base.base.base.base.has_value()
            && (*this).state.reserved_size.base.base.base.base.base.has_value()
            && (*alloc_).type_ == (*(*this).state.last_allocation).type_
            && !matches!((*alloc_).type_, AllocationType::SharedOld)
            && *optional::<usize>::deref_mut(&raw mut new_size)
                <= (MAX_REGULAR_HEAP_OBJECT_SIZE as u32)
                    .wrapping_sub(*optional::<u32>::deref_mut(&raw mut (*this).state.reserved_size))
                    as usize
        {
            (*this).state.reserved_size = optional::<u32>::from_v(
                (*optional::<u32>::deref_mut(&raw mut (*this).state.reserved_size))
                    .wrapping_add(*optional::<usize>::deref_mut(&raw mut new_size) as u32),
            );
            *RawHashMapAllocateOpAllocateOp::index(&raw mut (*this).folded_into.base.base, &mut { alloc_ }) =
                (*this).state.last_allocation;
            let max_reserved_size = RawHashMapAllocateOpU32::index_ptr_ref(
                &raw mut (*this).reserved_size.base.base,
                &raw mut (*this).state.last_allocation,
            );
            *max_reserved_size =
                (*max_reserved_size).max(*optional::<u32>::deref_mut(&raw mut (*this).state.reserved_size));
            return;
        }
        (*this).state.last_allocation = alloc_;
        optional::<u32>::assign(&raw mut (*this).state.reserved_size, NULLOPT);
        if new_size.base.base.base.base.base.has_value()
            && *optional::<usize>::deref_mut(&raw mut new_size) <= MAX_REGULAR_HEAP_OBJECT_SIZE as usize
        {
            (*this).state.reserved_size =
                optional::<u32>::from_v(*optional::<usize>::deref_mut(&raw mut new_size) as u32);
        }
        // We might be re-visiting the current block. In this case, we need to remove
        // an allocation that can no longer be folded.
        RawHashSetAllocateOpU32::erase::<*const AllocateOp, map_slot_type<*const AllocateOp, u32>, FlatHashMapPolicyBase>(
            &raw mut (*this).reserved_size.base.base.base,
            &{ alloc_ },
        );
        RawHashSetAllocateOpAllocateOp::erase::<
            *const AllocateOp,
            map_slot_type<*const AllocateOp, *const AllocateOp>,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).folded_into.base.base.base, &{ alloc_ });
    }

    pub unsafe fn process_store(this: *mut Self, store: *const StoreOp) {
        let store_op_index =
            V::<None_>::from_op_index(Graph::index((*this).input_graph, &raw const (*store).base.base));
        if Self::skip_write_barrier(this, store) {
            RawHashSetNone::insert_value(&raw mut (*this).skipped_write_barriers.base.base, &raw const store_op_index);
        } else {
            // We might be re-visiting the current block. In this case, we need to
            // still update the information.
            RawHashSetNone::erase::<V<None_>, V<None_>, FlatHashSetPolicy<V<None_>>>(
                &raw mut (*this).skipped_write_barriers.base.base,
                &raw const store_op_index,
            );
        }
    }

    pub unsafe fn merge_current_state_into_successor(this: *mut Self, successor: *const Block) {
        let target_state = FixedSidetableBlockState::index(&raw mut (*this).block_states.base, Block::index(successor));
        if !OptionalStorageBaseBlockState_3::has_value_3(&raw const (*target_state).base.base.base.base.base) {
            optional::<MemoryAnalyzerBlockState>::assign_v_3(target_state, (*this).state);
            return;
        }
        // All predecessors need to have the same last allocation for us to continue
        // folding into it.
        if (*optional::<MemoryAnalyzerBlockState>::arrow_mut(target_state)).last_allocation
            != (*this).state.last_allocation
        {
            optional::<MemoryAnalyzerBlockState>::assign_v_3(target_state, MemoryAnalyzerBlockState::new());
            return;
        }
        // We take the maximum allocation size of all predecessors. If the size is
        // unknown because it is dynamic, we remember the allocation to eliminate
        // write barriers.
        if (*optional::<MemoryAnalyzerBlockState>::arrow_mut(target_state))
            .reserved_size
            .base
            .base
            .base
            .base
            .base
            .has_value()
            && (*this).state.reserved_size.base.base.base.base.base.has_value()
        {
            (*optional::<MemoryAnalyzerBlockState>::arrow_mut(target_state)).reserved_size = optional::<u32>::from_v_2(
                (*optional::<u32>::deref_mut(
                    &raw mut (*optional::<MemoryAnalyzerBlockState>::arrow_mut(target_state)).reserved_size,
                ))
                .max(*optional::<u32>::deref_mut(&raw mut (*this).state.reserved_size)),
            );
        } else {
            optional::<u32>::assign(
                &raw mut (*optional::<MemoryAnalyzerBlockState>::arrow_mut(target_state)).reserved_size,
                NULLOPT,
            );
        }
    }
}
