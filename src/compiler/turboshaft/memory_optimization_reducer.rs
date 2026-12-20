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
use crate::include::v8_maybe::Destroy;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, OptionalDestructBaseTrue, OptionalMemoryAnalyzer, __optional_storage_base, optional};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::tuple::tuple_2_2;
use crate::lib::utility::pair;
use crate::src::base::container_utils::any_of;
use crate::src::base::flags::Flags;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::{fatal, unreachable};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow};
use crate::src::base::template_meta_programming::list::{List1, List1GraphVisitor, List1_2};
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
use crate::src::compiler::turboshaft::{branch_elimination_reducer, index, utils};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerIfElseCascadeToSwitchReducer, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerMachineOptimizationReducerMemoryOptimizationReducer, AssemblerOpInterface,
    AssemblerOpInterfaceIfElseCascadeToSwitchReducer,
    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer, ConditionWithHint, Data,
    EmitProjectionReducer, ExternalConstant, GOTO_DESTINATION, GraphEmitter, GraphZone, InputGraph, ReducerBase,
    StackBottom, Store,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{BranchEliminationReducer, Construct, PhaseZone};
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::copying_phase::{
    Analyze, GraphVisitor, GraphVisitorMemoryOptimizationReducer, ReduceAllocate, ReduceLoadExternalPointer,
    ReduceMajorGcForCompilerTesting,
};
use crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::IntPtrConstant;
use crate::src::compiler::turboshaft::graph::{Block, Graph, OperationIterator};
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer;
use crate::src::compiler::turboshaft::index::{
    Any, AnyOrNone, BlockIndex, CallTarget, ConstOrV, None_, OpIndex, OptionalOpIndex, V, Word32, Word64,
};
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::LateEscapeAnalysisReducerValueNumberingReducer;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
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
use crate::src::compiler::turboshaft::sidetable::{FixedBlockSidetable, FixedSidetable};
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
use crate::src::objects::code::Code;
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
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetAllocateOp, RawHashSetIteratorAllocateOpAllocateOp, RawHashSetIteratorAllocateOpU32, RawHashSetNone,
    RawHashSetU32AllocateOp, ne_2,
};
use rt::offset_of;

#[inline]
pub unsafe fn value_needs_write_barrier(graph: *const Graph, value: *const Operation, isolate: *mut Isolate) -> bool {
    if Operation::is_op_mask_t::<
        { OP_MASK_T_MASK_72057589742960895 },
        { OpMaskT::<TaggedBitcastOp, 0xffffff000000ff, 1126999418470479>::VALUE },
    >(value)
    {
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
                        OperationT::<PhiOp>::inputs_2(phi as *const OperationT<PhiOp>),
                        move |input: OpIndex| -> bool {
                            let input_op = Graph::get(graph, input);
                            // If we have a Phi as the Phi's input, we give up to avoid infinite
                            // recursion.
                            if Operation::is::<{ OperationT::<PhiOp>::OPCODE as u8 }>(input_op) {
                                return true;
                            }
                            value_needs_write_barrier(graph, input_op, isolate)
                        },
                    );
                }
            }
        }
    }
    true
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
                        utils::any_of::<tuple_2_2<*const WordBinopOpKind, *const WordBinopOpKind>>::new(
                            &WordBinopOpKind::Add,
                            &WordBinopOpKind::Sub,
                        ),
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
        ZoneAbslFlatHashSetNone::destroy(&raw mut (*this).skipped_write_barriers);
        ZoneAbslFlatHashMapAllocateOp::destroy(&raw mut (*this).folded_into);
    }
}

rt::forward!(MemoryAnalyzer as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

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
        let it = RawHashSetAllocateOp::find_mut::<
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
            &RawHashSetAllocateOp::end_mut::<map_slot_type<*const AllocateOp, *const AllocateOp>>(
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
            rt::object!(str_ = stringstream::construct());
            {
                rt::temp!(t, string);
                print_str(
                    print_string(
                        print_str(
                            print_op_index(
                                print_str(
                                    (str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            fatal!(
                t,
                c"%s".as_ptr(),
                string::c_str({
                    stringstream::str(t.p(), str_);
                    t.live()
                })
            );
        }
        false
    }

    #[inline]
    pub unsafe fn is_folded_allocation(this: *mut Self, op: V<AnyOrNone>) -> bool {
        RawHashSetAllocateOp::count::<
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
    pub unsafe fn reserved_size(this: *mut Self, alloc_: V<AnyOrNone>) -> optional<u32> {
        let it = RawHashSetU32AllocateOp::find_mut::<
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
        if ne_2::<
            FlatHashMapPolicy<*const AllocateOp, u32>,
            HashEqHash<*const AllocateOp>,
            HashEqEq<*const AllocateOp>,
            pair<*const AllocateOp, u32>,
            map_slot_type<*const AllocateOp, u32>,
        >(
            &raw const it,
            &RawHashSetU32AllocateOp::end_mut::<map_slot_type<*const AllocateOp, u32>>(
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
    pub analyzer: OptionalMemoryAnalyzer,
    pub isolate: *mut Isolate,
    pub allocate_builtin_descriptor: *const TSCallDescriptor,
    pub allocate_wasm_shared_builtin_descriptor: *const TSCallDescriptor,
    pub top: [optional<Variable>; 2],
    pub skipped_write_barrier_kind: WriteBarrierKind,
}

impl<Next: Copy> MemoryOptimizationReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy, U: Copy, V: Copy, W: Copy>(this: *mut Self)
    where
        Next: Construct<T, W, (), U, (), (), (), (), (), ()>,
        T: Data,
    {
        <Next as Construct<T, W, (), U, (), (), (), (), (), ()>>::construct(this as *mut Next);
        OptionalMemoryAnalyzer::construct(&raw mut (*this).analyzer);
        (*this).isolate = PipelineData::isolate(<T as Data>::data(Self::asm::<T>(this)));
        (*this).allocate_builtin_descriptor = std::ptr::null::<TSCallDescriptor>();
        (*this).allocate_wasm_shared_builtin_descriptor = std::ptr::null::<TSCallDescriptor>();
        rt::construct_array(&raw mut (*this).top as *mut optional<Variable>, rt::len(&raw const (*this).top), |e_1| {
            *e_1 = optional::<Variable>::new()
        });
        (*this).skipped_write_barrier_kind = if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
            WriteBarrierKind::SkippedWriteBarrier
        } else {
            WriteBarrierKind::NoWriteBarrier
        };
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: branch_elimination_reducer::Destroy,
    {
        OptionalMemoryAnalyzer::destroy(&raw mut (*this).analyzer);
        <Next as branch_elimination_reducer::Destroy>::destroy(this as *mut Next);
    }

    #[inline]
    pub unsafe fn asm<T: Copy>(this: *mut Self) -> *mut T {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut T
    }

    // TODO(dmercadier): Add static_assert that this is ran as part of a
    // CopyingPhase.

    #[inline]
    pub unsafe fn analyze<T: Copy>(this: *mut Self)
    where
        T: Data + PhaseZone + InputGraph,
    {
        let info = PipelineData::info(<T as Data>::data(Self::asm::<T>(this)));
        let mut is_wasm = OptimizedCompilationInfo::is_wasm(info) || OptimizedCompilationInfo::is_wasm_builtin(info);
        OptionalMemoryAnalyzer::emplace_pipeline_data(
            &raw mut (*this).analyzer,
            &mut <T as Data>::data(Self::asm::<T>(this)),
            &mut <T as PhaseZone>::phase_zone(Self::asm::<T>(this)),
            <T as InputGraph>::input_graph(Self::asm::<T>(this)),
            &mut if OptimizedCompilationInfo::allocation_folding(info) {
                AllocationFolding::DoAllocationFolding
            } else {
                AllocationFolding::DontAllocationFolding
            },
            &raw mut is_wasm,
        );
        MemoryAnalyzer::run(OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer));
    }

    #[inline]
    pub unsafe fn top<T: Copy, U: Copy>(this: *mut Self, type_: AllocationType) -> Variable {
        if !(*(&raw mut (*this).top as *mut optional<Variable>).offset(type_ as isize))
            .base
            .base
            .base
            .base
            .base
            .has_value()
        {
            optional::<Variable>::emplace(
                (&raw mut (*this).top as *mut optional<Variable>).offset(type_ as isize),
                &mut VariableReducer::<T>::new_loop_invariant_variable(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    RegisterRepresentation::word_ptr().base,
                ),
            );
        }
        *optional::<Variable>::value_mut((&raw mut (*this).top as *mut optional<Variable>).offset(type_ as isize))
    }

    #[inline]
    pub unsafe fn allocate_builtin_descriptor<T: Copy>(this: *mut Self) -> *const TSCallDescriptor
    where
        T: GraphZone,
    {
        if (*this).allocate_builtin_descriptor.is_null() {
            (*this).allocate_builtin_descriptor =
                create_allocate_builtin_descriptor(<T as GraphZone>::graph_zone(Self::asm::<T>(this)), (*this).isolate);
        }
        (*this).allocate_builtin_descriptor
    }

    #[inline]
    pub unsafe fn allocate_wasm_shared_builtin_descriptor<T: Copy>(this: *mut Self) -> *const TSCallDescriptor
    where
        T: GraphZone,
    {
        if (*this).allocate_wasm_shared_builtin_descriptor.is_null() {
            (*this).allocate_wasm_shared_builtin_descriptor = create_allocate_wasm_shared_builtin_descriptor(
                <T as GraphZone>::graph_zone(Self::asm::<T>(this)),
                (*this).isolate,
            );
        }
        (*this).allocate_wasm_shared_builtin_descriptor
    }

    #[inline]
    pub unsafe fn set_last_young_allocation<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        type_: AllocationType,
        obj: index::V<Word64>,
    ) where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            IntPtrConstant + ExternalConstant<V, W, X, Y> + Store,
    {
        let last_value: index::V<Word64> = if matches!(type_, AllocationType::Young) {
            obj
        } else {
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as IntPtrConstant>::int_ptr_constant(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                0,
            )
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::isolate_field::<V, W, X, Y>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                IsolateFieldId::LastYoungAllocation,
            ),
            last_value.base,
            MemoryRepresentation::uint_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn get_limit_address<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        type_: AllocationType,
    ) -> index::V<Word64>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ExternalConstant<V, W, X, Y>,
    {
        index::V::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::isolate_field::<
            V,
            W,
            X,
            Y,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
            if matches!(type_, AllocationType::Young) {
                IsolateFieldId::NewAllocationInfoLimit
            } else {
                IsolateFieldId::OldAllocationInfoLimit
            },
        ))
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy> Construct<T, U, V, W, (), (), (), (), (), ()>
    for MemoryOptimizationReducer<Next>
where
    Next: Construct<T, W, (), U, (), (), (), (), (), ()>,
    T: Data,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { MemoryOptimizationReducer::<Next>::construct::<T, U, V, W>(this) }
}

impl<Next: Copy> branch_elimination_reducer::Destroy for MemoryOptimizationReducer<Next>
where
    Next: branch_elimination_reducer::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MemoryOptimizationReducer::<Next>::destroy(this) }
}

impl MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>> {
    #[inline]
    pub unsafe fn analyze_reducer_base(this: *mut Self) {
        let info =
            PipelineData::info(AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::data(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)));
        let mut is_wasm = OptimizedCompilationInfo::is_wasm(info) || OptimizedCompilationInfo::is_wasm_builtin(info);
        OptionalMemoryAnalyzer::emplace_pipeline_data(
            &raw mut (*this).analyzer,
            &mut AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::data(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
            &mut AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::phase_zone(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::input_graph(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
            &mut if OptimizedCompilationInfo::allocation_folding(info) {
                AllocationFolding::DoAllocationFolding
            } else {
                AllocationFolding::DontAllocationFolding
            },
            &raw mut is_wasm,
        );
        MemoryAnalyzer::run(OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer));
        LateLoadEliminationReducer::<WasmCodeCoverageReducer>::analyze(
            this as *mut LateLoadEliminationReducer<WasmCodeCoverageReducer>,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_input_graph_store(this: *mut Self, ig_index: V<None_>, store: *const StoreOp) -> V<None_> {
        if !matches!((*store).write_barrier, WriteBarrierKind::AssertNoWriteBarrier) {
            // We cannot skip this optimization if we have to eliminate a
            // {AssertNoWriteBarrier}.
            if should_skip_optimization_step() {
                return V::from_op_index(UniformReducerAdapter::<
                    ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                >::reduce_input_graph_store(
                    this as *mut UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >,
                    ig_index.base,
                    store,
                ));
            }
        }
        if RawHashSetNone::count::<V<None_>, V<None_>, FlatHashSetPolicy<V<None_>>>(
            &raw const (*OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer)).skipped_write_barriers.base.base,
            &raw const ig_index,
        ) != 0
        {
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::store_optional_op_index_atomic_memory_order::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::map_to_new_graph_op_index_op_index::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), StoreOp::base(store), -1), GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::map_to_new_graph_optional_op_index::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), StoreOp::index(store), -1), GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::map_to_new_graph_op_index_op_index::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), StoreOp::value(store), -1), (*store).kind, (*store).stored_rep, (*this).skipped_write_barrier_kind, StoreOp::memory_order(store), (*store).offset, (*store).element_size_log2, (*store).maybe_initializing_or_transitioning, StoreOp::trusted_pointer_tag(store));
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
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::input_graph(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(
                        this
                    )),
                    V::<Object>::from_op_index(StoreOp::value(store)),
                    0
                ),
                IsSmiDecision::False
            )
        {
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::store_optional_op_index_atomic_memory_order::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>, ReducerBase<GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::map_to_new_graph_op_index_op_index::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), StoreOp::base(store), -1), GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::map_to_new_graph_optional_op_index::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), StoreOp::index(store), -1), GraphVisitor::<LateEscapeAnalysisReducerValueNumberingReducer>::map_to_new_graph_op_index_op_index::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), StoreOp::value(store), -1), (*store).kind, (*store).stored_rep, WriteBarrierKind::PointerWriteBarrier, StoreOp::memory_order(store), (*store).offset, (*store).element_size_log2, (*store).maybe_initializing_or_transitioning, StoreOp::trusted_pointer_tag(store));
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_input_graph_store(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            ig_index.base,
            store,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_allocate(
        this: *mut Self,
        size: V<Word64>,
        mut type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> V<HeapObject> {
        if matches!(type_, AllocationType::SharedOld) {
            let allocate_builtin =
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::number_constant_f64::<
                    ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                    >,
                    GraphEmitter<
                        StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                    >,
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    builtin::WasmAllocateInSharedHeap as f64,
                )
                .base;
            let allocated = AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::call::<AnyOrNone>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                V::<CallTarget>::from_op_index(allocate_builtin),
                initializer_list::of(&[
                    size.base,
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::smi_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        Smi::from_int(alignment as i32),
                    )
                    .base,
                ]),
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
        let top_address = V::<Word64>::from_op_index(
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::isolate_field::<(), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                if matches!(type_, AllocationType::Young) {
                    IsolateFieldId::NewAllocationInfoTop
                } else {
                    IsolateFieldId::OldAllocationInfoTop
                },
            ),
        );
        if MemoryAnalyzer::is_folded_allocation(
            OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer),
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::current_operation_origin(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
        ) {
            let obj_addr = V::<Word64>::from_op_index(
                VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::get_variable(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    Self::top::<
                        LateEscapeAnalysisReducerValueNumberingReducer,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this, type_),
                ),
            );
            VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::set_variable::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                Self::top::<
                    LateEscapeAnalysisReducerValueNumberingReducer,
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this, type_),
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word_ptr_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_op_index(VariableReducer::<
                        LateEscapeAnalysisReducerValueNumberingReducer,
                    >::get_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        Self::top::<
                            LateEscapeAnalysisReducerValueNumberingReducer,
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this, type_),
                    )),
                    ConstOrV::<Word64, usize>::from_v(size),
                )
                .base,
            );
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::store_off_heap(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                top_address.base,
                VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::get_variable(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    Self::top::<
                        LateEscapeAnalysisReducerValueNumberingReducer,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this, type_),
                ),
                MemoryRepresentation::uint_ptr(),
                0,
            );
            return AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::bitcast_word_ptr_to_heap_object::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_v(obj_addr), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::int_ptr_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), HEAP_OBJECT_TAG as isize))));
        }
        VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::set_variable::<
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
            Self::top::<
                LateEscapeAnalysisReducerValueNumberingReducer,
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this, type_),
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::load_off_heap(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                top_address.base,
                MemoryRepresentation::uint_ptr(),
            ),
        );
        let allocate_builtin: V<CallTarget> =
            if !(*OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer)).is_wasm {
                if matches!(type_, AllocationType::Young) {
                    V::<CallTarget>::from_v::<Code>(
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::builtin_code(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            builtin::AllocateInYoungGeneration,
                            (*this).isolate,
                        ),
                    )
                } else {
                    V::<CallTarget>::from_v::<Code>(
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::builtin_code(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            builtin::AllocateInOldGeneration,
                            (*this).isolate,
                        ),
                    )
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
                    V::<CallTarget>::from_v::<Smi>(
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::smi_constant_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            Smi::from_enum_builtin(builtin),
                        ),
                    )
                } else if matches!(type_, AllocationType::Young) {
                    V::<CallTarget>::from_v::<Code>(
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::builtin_code(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            builtin::WasmAllocateInYoungGeneration,
                            (*this).isolate,
                        ),
                    )
                } else {
                    V::<CallTarget>::from_v::<Code>(
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::builtin_code(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            builtin::WasmAllocateInOldGeneration,
                            (*this).isolate,
                        ),
                    )
                }
            };
        let call_runtime = AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::new_block(Self::asm::<
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
        >(this));
        let done = AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::new_block(Self::asm::<
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
        >(this));
        let limit_address = Self::get_limit_address::<
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            List1GraphVisitor,
            (),
            (),
            (),
            (),
        >(this, type_);
        // If the allocation size is not statically known or is known to be larger
        // than MAX_REGULAR_HEAP_OBJECT_SIZE, do not update {top(type)} in case of a
        // runtime call. This is needed because we cannot allocation-fold large and
        // normal-sized objects.
        let mut constant_size: usize = 0;
        if !(*AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::matcher(
            (Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this) as *const u8)
                .add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
        ))
        .match_integral_word_constant_usize(
            V::<Any>::from_v::<Word64>(size),
            WordRepresentation::word_ptr(),
            &raw mut constant_size,
            std::ptr::null_mut::<isize>(),
        ) || constant_size > MAX_REGULAR_HEAP_OBJECT_SIZE as usize
        {
            let result = VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::new_loop_invariant_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                RegisterRepresentation::tagged().base,
            );
            if constant_size == 0 {
                // Check if we can do bump pointer allocation here.
                let top_value = V::<Word64>::from_op_index(VariableReducer::<
                    LateEscapeAnalysisReducerValueNumberingReducer,
                >::get_variable(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    Self::top::<
                        LateEscapeAnalysisReducerValueNumberingReducer,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this, type_),
                ));
                VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::set_variable::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), result, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::bitcast_word_ptr_to_heap_object::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_v(top_value), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::int_ptr_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), HEAP_OBJECT_TAG as isize)))).base);
                let new_top = AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word_ptr_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_v(top_value),
                    ConstOrV::<Word64, usize>::from_v(size),
                );
                let limit = V::<Word64>::from_op_index(
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::load_off_heap(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        limit_address.base,
                        MemoryRepresentation::uint_ptr(),
                    ),
                );
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_if_not(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::uint_ptr_less_than(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            ConstOrV::<Word64, usize>::from_v(new_top),
                            ConstOrV::<Word64, usize>::from_v(limit),
                        ),
                        BranchHint::True,
                    ),
                    call_runtime,
                );
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), ConditionWithHint::new(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::uint_ptr_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_v(size), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::int_ptr_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), MAX_REGULAR_HEAP_OBJECT_SIZE as isize))), BranchHint::True), call_runtime);
                if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
                    Self::set_last_young_allocation::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        List1GraphVisitor,
                        (),
                        (),
                        (),
                        (),
                    >(this, type_, top_value);
                }
                VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::set_variable::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    Self::top::<
                        LateEscapeAnalysisReducerValueNumberingReducer,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this, type_),
                    new_top.base,
                );
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::store_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    top_address.base,
                    new_top.base,
                    MemoryRepresentation::uint_ptr(),
                    0,
                );
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_3::<
                    LateEscapeAnalysisReducerValueNumberingReducer,
                    BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    done,
                );
            }
            if constant_size != 0
                || AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::bind(
                    Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this),
                    call_runtime,
                )
            {
                VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::set_variable::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), result, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::call::<HeapObject>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), allocate_builtin, initializer_list::of(&[size.base]), Self::allocate_builtin_descriptor::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this), OpEffects::new().can_allocate()).base);
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_3::<
                    LateEscapeAnalysisReducerValueNumberingReducer,
                    BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    done,
                );
            }
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::bind_reachable(
                Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this),
                done,
            );
            return V::from_op_index(VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                result,
            ));
        }
        let mut c = MemoryAnalyzer::reserved_size(
            OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer),
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::current_operation_origin(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
        );
        let reservation_size: V<Word64> = if c.to_bool() {
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::uint_ptr_constant::<(), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                *optional::<u32>::deref_mut(&raw mut c) as usize,
            )
        } else {
            size
        };
        // Check if we can do bump pointer allocation here.
        let reachable = AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_if_not_word32(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::uint_ptr_less_than(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                ConstOrV::<Word64, usize>::from_v(size),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::int_ptr_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        MAX_REGULAR_HEAP_OBJECT_SIZE as isize,
                    ),
                ),
            ),
            call_runtime,
            BranchHint::True,
        ) != GOTO_DESTINATION;
        if reachable {
            let limit = V::<Word64>::from_op_index(
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::load_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    limit_address.base,
                    MemoryRepresentation::uint_ptr(),
                ),
            );
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::branch_word32_2::<
                MemoryOptimizationReducer<
                    BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                >,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::uint_ptr_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word_ptr_add(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            ConstOrV::<Word64, usize>::from_op_index(VariableReducer::<
                                LateEscapeAnalysisReducerValueNumberingReducer,
                            >::get_variable(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                                >(this)),
                                Self::top::<
                                    LateEscapeAnalysisReducerValueNumberingReducer,
                                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                                >(this, type_),
                            )),
                            ConstOrV::<Word64, usize>::from_v(reservation_size),
                        ),
                    ),
                    ConstOrV::<Word64, usize>::from_v(limit),
                ),
                done,
                call_runtime,
                BranchHint::True,
            );
        }
        // Call the runtime if bump pointer area exhausted.
        if AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::bind(
            Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this),
            call_runtime,
        ) {
            let allocated = AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::call::<HeapObject>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                allocate_builtin,
                initializer_list::of(&[reservation_size.base]),
                Self::allocate_builtin_descriptor::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this),
                OpEffects::new().can_allocate(),
            );
            VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::set_variable::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), Self::top::<LateEscapeAnalysisReducerValueNumberingReducer, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this, type_), AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word_ptr_sub(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::bitcast_heap_object_to_word_ptr::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), allocated)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::int_ptr_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), HEAP_OBJECT_TAG as isize))).base);
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_3::<
                LateEscapeAnalysisReducerValueNumberingReducer,
                BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                done,
            );
        }
        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::bind_reachable(
            Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this),
            done,
        );
        // Compute the new top and write it back.
        let obj_addr = V::<Word64>::from_op_index(
            VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                Self::top::<
                    LateEscapeAnalysisReducerValueNumberingReducer,
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this, type_),
            ),
        );
        if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
            Self::set_last_young_allocation::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                List1GraphVisitor,
                (),
                (),
                (),
                (),
            >(this, type_, obj_addr);
        }
        VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::set_variable::<
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
            Self::top::<
                LateEscapeAnalysisReducerValueNumberingReducer,
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this, type_),
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                ConstOrV::<Word64, usize>::from_op_index(VariableReducer::<
                    LateEscapeAnalysisReducerValueNumberingReducer,
                >::get_variable(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    Self::top::<
                        LateEscapeAnalysisReducerValueNumberingReducer,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this, type_),
                )),
                ConstOrV::<Word64, usize>::from_v(size),
            )
            .base,
        );
        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
            top_address.base,
            VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                Self::top::<
                    LateEscapeAnalysisReducerValueNumberingReducer,
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this, type_),
            ),
            MemoryRepresentation::uint_ptr(),
            0,
        );
        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::bitcast_word_ptr_to_heap_object::<
            MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                ConstOrV::<Word64, usize>::from_v(obj_addr),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::int_ptr_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        HEAP_OBJECT_TAG as isize,
                    ),
                ),
            ),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_load_external_pointer(
        this: *mut Self,
        handle: V<Word32>,
        tag_range: CppHeapPointerTagRange,
    ) -> V<Word64> {
        // Decode loaded external pointer.
        let table_address: V<Word64> = if is_shared_external_pointer_type(tag_range) {
            let table_address_address = V::<Word64>::from_op_index(
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::isolate_field::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    IsolateFieldId::SharedExternalPointerTable,
                ),
            );
            V::<Word64>::from_op_index(
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::load_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    table_address_address.base,
                    MemoryRepresentation::uint_ptr(),
                ),
            )
        } else {
            V::<Word64>::from_op_index(
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::isolate_field::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    IsolateFieldId::ExternalPointerTable,
                ),
            )
        };
        let table = V::<Word64>::from_op_index(
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::load_off_heap_i32(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                table_address.base,
                Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET,
                MemoryRepresentation::uint_ptr(),
            ),
        );
        let index = AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word32_shift_right_logical(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
            ConstOrV::<Word32, u32>::from_v(handle),
            ConstOrV::<Word32, u32>::new(EXTERNAL_POINTER_INDEX_SHIFT),
        );
        let pointer = V::<Word64>::from_op_index(
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::load_off_heap_optional_op_index(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                table.base,
                OptionalOpIndex::from_op_index(
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::change_uint32_to_uint64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        ConstOrV::<Word32, u32>::from_v(index),
                    )
                    .base,
                ),
                0,
                MemoryRepresentation::uint64(),
            ),
        );
        // We don't expect to see empty fields here. If this is ever needed,
        // consider using an dedicated empty value entry for those tags instead
        // (i.e. an entry with the right tag and nullptr payload).
        let done = AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::new_block(Self::asm::<
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
        >(this));
        if tag_range.size() == 1 {
            // The common and simple case: we expect a specific tag.
            let mut tag_bits =
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word64_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_v(pointer),
                    ConstOrV::<Word64, usize>::new(EXTERNAL_POINTER_TAG_MASK),
                );
            tag_bits =
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word64_shift_right_logical(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_v(tag_bits),
                    ConstOrV::<Word32, u32>::new(EXTERNAL_POINTER_TAG_SHIFT as u32),
                );
            let tag = AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::truncate_word64_to_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                ConstOrV::<Word64, usize>::from_v(tag_bits),
            );
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::goto_if_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word32, u32>::from_v(tag),
                    ConstOrV::<Word32, u32>::new(tag_range.first as u32),
                ),
                done,
                BranchHint::True,
            );
            // TODO(saelo): it would be nicer to abort here with
            // AbortReason::ExternalPointerTagMismatch. That might require adding a
            // builtin call here though, which is not currently available.
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::unreachable::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                >,
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                GraphEmitter<
                    StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                >,
                GraphEmitter<
                    StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                >,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)));
        } else {
            // Not currently supported. Implement once needed.
            unreachable!();
        }
        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer::bind_reachable(
            Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this),
            done,
        );
        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::word64_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            >(this)),
            ConstOrV::<Word64, usize>::from_v(pointer),
            ConstOrV::<Word64, usize>::new(EXTERNAL_POINTER_PAYLOAD_MASK),
        )
    }

    #[inline]
    pub unsafe fn reduce_major_gc_for_compiler_testing(this: *mut Self) -> V<None_> {
        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::call_runtime_major_gc_for_compiler_testing(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::no_context_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this))), &NoArguments { _empty: 0 });
        V::invalid()
    }
}

impl
    MemoryOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >,
    >
{
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_input_graph_store(this: *mut Self, ig_index: V<None_>, store: *const StoreOp) -> V<None_> {
        if !matches!((*store).write_barrier, WriteBarrierKind::AssertNoWriteBarrier) {
            // We cannot skip this optimization if we have to eliminate a
            // {AssertNoWriteBarrier}.
            if should_skip_optimization_step() {
                return V::from_op_index(UniformReducerAdapter::<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >::reduce_input_graph_store(
                    this as *mut UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                    ig_index.base,
                    store,
                ));
            }
        }
        if RawHashSetNone::count::<V<None_>, V<None_>, FlatHashSetPolicy<V<None_>>>(
            &raw const (*OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer)).skipped_write_barriers.base.base,
            &raw const ig_index,
        ) != 0
        {
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::store_optional_op_index_atomic_memory_order::<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), GraphVisitorMemoryOptimizationReducer::map_to_new_graph_op_index_op_index::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), StoreOp::base(store), -1), GraphVisitorMemoryOptimizationReducer::map_to_new_graph_optional_op_index::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), StoreOp::index(store), -1), GraphVisitorMemoryOptimizationReducer::map_to_new_graph_op_index_op_index::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), StoreOp::value(store), -1), (*store).kind, (*store).stored_rep, (*this).skipped_write_barrier_kind, StoreOp::memory_order(store), (*store).offset, (*store).element_size_log2, (*store).maybe_initializing_or_transitioning, StoreOp::trusted_pointer_tag(store));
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
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer::input_graph(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(
                        this
                    )),
                    V::<Object>::from_op_index(StoreOp::value(store)),
                    0
                ),
                IsSmiDecision::False
            )
        {
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::store_optional_op_index_atomic_memory_order::<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), GraphVisitorMemoryOptimizationReducer::map_to_new_graph_op_index_op_index::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), StoreOp::base(store), -1), GraphVisitorMemoryOptimizationReducer::map_to_new_graph_optional_op_index::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), StoreOp::index(store), -1), GraphVisitorMemoryOptimizationReducer::map_to_new_graph_op_index_op_index::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), StoreOp::value(store), -1), (*store).kind, (*store).stored_rep, WriteBarrierKind::PointerWriteBarrier, StoreOp::memory_order(store), (*store).offset, (*store).element_size_log2, (*store).maybe_initializing_or_transitioning, StoreOp::trusted_pointer_tag(store));
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >::reduce_input_graph_store(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >,
            ig_index.base,
            store,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_allocate(
        this: *mut Self,
        size: V<Word64>,
        mut type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> V<HeapObject> {
        if matches!(type_, AllocationType::SharedOld) {
            let allocate_builtin =
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::number_constant_f64::<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                    GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    builtin::WasmAllocateInSharedHeap as f64,
                )
                .base;
            let allocated = AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::call::<AnyOrNone>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                V::<CallTarget>::from_op_index(allocate_builtin),
                initializer_list::of(&[
                    size.base,
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::smi_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        Smi::from_int(alignment as i32),
                    )
                    .base,
                ]),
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
        let top_address = V::<Word64>::from_op_index(
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::isolate_field::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                if matches!(type_, AllocationType::Young) {
                    IsolateFieldId::NewAllocationInfoTop
                } else {
                    IsolateFieldId::OldAllocationInfoTop
                },
            ),
        );
        if MemoryAnalyzer::is_folded_allocation(
            OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer),
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer::current_operation_origin(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
        ) {
            let obj_addr = V::<Word64>::from_op_index(VariableReducerMemoryOptimizationReducer::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                Self::top::<
                    MachineOptimizationReducer<
                        MemoryOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                >,
                            >,
                        >,
                    >,
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this, type_),
            ));
            VariableReducerMemoryOptimizationReducer::set_variable::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                Self::top::<
                    MachineOptimizationReducer<
                        MemoryOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                >,
                            >,
                        >,
                    >,
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this, type_),
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word_ptr_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_op_index(VariableReducerMemoryOptimizationReducer::get_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        Self::top::<
                            MachineOptimizationReducer<
                                MemoryOptimizationReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                        >,
                                    >,
                                >,
                            >,
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this, type_),
                    )),
                    ConstOrV::<Word64, usize>::from_v(size),
                )
                .base,
            );
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::store_off_heap(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                top_address.base,
                VariableReducerMemoryOptimizationReducer::get_variable(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    Self::top::<
                        MachineOptimizationReducer<
                            MemoryOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                    >,
                                >,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this, type_),
                ),
                MemoryRepresentation::uint_ptr(),
                0,
            );
            return AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::bitcast_word_ptr_to_heap_object::<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_v(obj_addr), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::int_ptr_constant_2(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), HEAP_OBJECT_TAG as isize))));
        }
        VariableReducerMemoryOptimizationReducer::set_variable::<
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
            Self::top::<
                MachineOptimizationReducer<
                    MemoryOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                    >,
                >,
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this, type_),
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::load_off_heap(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                top_address.base,
                MemoryRepresentation::uint_ptr(),
            ),
        );
        let allocate_builtin: V<CallTarget> =
            if !(*OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer)).is_wasm {
                if matches!(type_, AllocationType::Young) {
                    V::<CallTarget>::from_v::<Code>(
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::builtin_code(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                            >(this)),
                            builtin::AllocateInYoungGeneration,
                            (*this).isolate,
                        ),
                    )
                } else {
                    V::<CallTarget>::from_v::<Code>(
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::builtin_code(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                            >(this)),
                            builtin::AllocateInOldGeneration,
                            (*this).isolate,
                        ),
                    )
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
                    V::<CallTarget>::from_v::<Smi>(
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::smi_constant_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                            >(this)),
                            Smi::from_enum_builtin(builtin),
                        ),
                    )
                } else if matches!(type_, AllocationType::Young) {
                    V::<CallTarget>::from_v::<Code>(
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::builtin_code(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                            >(this)),
                            builtin::WasmAllocateInYoungGeneration,
                            (*this).isolate,
                        ),
                    )
                } else {
                    V::<CallTarget>::from_v::<Code>(
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::builtin_code(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                            >(this)),
                            builtin::WasmAllocateInOldGeneration,
                            (*this).isolate,
                        ),
                    )
                }
            };
        let call_runtime = AssemblerMachineOptimizationReducerMemoryOptimizationReducer::new_block(Self::asm::<
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
        >(this));
        let done = AssemblerMachineOptimizationReducerMemoryOptimizationReducer::new_block(Self::asm::<
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
        >(this));
        let limit_address = Self::get_limit_address::<
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            List1,
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
        >(this, type_);
        // If the allocation size is not statically known or is known to be larger
        // than MAX_REGULAR_HEAP_OBJECT_SIZE, do not update {top(type)} in case of a
        // runtime call. This is needed because we cannot allocation-fold large and
        // normal-sized objects.
        let mut constant_size: usize = 0;
        if !(*AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::matcher(
            (Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this) as *const u8)
                .add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
        ))
        .match_integral_word_constant_usize(
            V::<Any>::from_v::<Word64>(size),
            WordRepresentation::word_ptr(),
            &raw mut constant_size,
            std::ptr::null_mut::<isize>(),
        ) || constant_size > MAX_REGULAR_HEAP_OBJECT_SIZE as usize
        {
            let result = VariableReducerMemoryOptimizationReducer::new_loop_invariant_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                RegisterRepresentation::tagged().base,
            );
            if constant_size == 0 {
                // Check if we can do bump pointer allocation here.
                let top_value = V::<Word64>::from_op_index(VariableReducerMemoryOptimizationReducer::get_variable(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    Self::top::<
                        MachineOptimizationReducer<
                            MemoryOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                    >,
                                >,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this, type_),
                ));
                VariableReducerMemoryOptimizationReducer::set_variable::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), result, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::bitcast_word_ptr_to_heap_object::<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_v(top_value), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::int_ptr_constant_2(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), HEAP_OBJECT_TAG as isize)))).base);
                let new_top = AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word_ptr_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_v(top_value),
                    ConstOrV::<Word64, usize>::from_v(size),
                );
                let limit = V::<Word64>::from_op_index(
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::load_off_heap(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        limit_address.base,
                        MemoryRepresentation::uint_ptr(),
                    ),
                );
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::goto_if_not(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::uint_ptr_less_than(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                            >(this)),
                            ConstOrV::<Word64, usize>::from_v(new_top),
                            ConstOrV::<Word64, usize>::from_v(limit),
                        ),
                        BranchHint::True,
                    ),
                    call_runtime,
                );
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::goto_if_not(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), ConditionWithHint::new(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::uint_ptr_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_v(size), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::int_ptr_constant_2(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), MAX_REGULAR_HEAP_OBJECT_SIZE as isize))), BranchHint::True), call_runtime);
                if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
                    Self::set_last_young_allocation::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        List1,
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                        GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this, type_, top_value);
                }
                VariableReducerMemoryOptimizationReducer::set_variable::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    Self::top::<
                        MachineOptimizationReducer<
                            MemoryOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                    >,
                                >,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this, type_),
                    new_top.base,
                );
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::store_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    top_address.base,
                    new_top.base,
                    MemoryRepresentation::uint_ptr(),
                    0,
                );
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::goto::<
                    MachineOptimizationReducer<
                        MemoryOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                >,
                            >,
                        >,
                    >,
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                    GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    done,
                );
            }
            if constant_size != 0
                || AssemblerMachineOptimizationReducerMemoryOptimizationReducer::bind(
                    Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this),
                    call_runtime,
                )
            {
                VariableReducerMemoryOptimizationReducer::set_variable::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), result, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::call::<HeapObject>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), allocate_builtin, initializer_list::of(&[size.base]), Self::allocate_builtin_descriptor::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this), OpEffects::new().can_allocate()).base);
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::goto::<
                    MachineOptimizationReducer<
                        MemoryOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                >,
                            >,
                        >,
                    >,
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                    GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    done,
                );
            }
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer::bind_reachable(
                Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this),
                done,
            );
            return V::from_op_index(VariableReducerMemoryOptimizationReducer::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                result,
            ));
        }
        let mut c = MemoryAnalyzer::reserved_size(
            OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer),
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer::current_operation_origin(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
        );
        let reservation_size: V<Word64> = if c.to_bool() {
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::uint_ptr_constant::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                *optional::<u32>::deref_mut(&raw mut c) as usize,
            )
        } else {
            size
        };
        // Check if we can do bump pointer allocation here.
        let reachable = AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::goto_if_not_word32(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::uint_ptr_less_than(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                ConstOrV::<Word64, usize>::from_v(size),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::int_ptr_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        MAX_REGULAR_HEAP_OBJECT_SIZE as isize,
                    ),
                ),
            ),
            call_runtime,
            BranchHint::True,
        ) != GOTO_DESTINATION;
        if reachable {
            let limit = V::<Word64>::from_op_index(
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::load_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    limit_address.base,
                    MemoryRepresentation::uint_ptr(),
                ),
            );
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::branch_word32_2::<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>, ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::uint_ptr_less_than(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_op_index(VariableReducerMemoryOptimizationReducer::get_variable(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), Self::top::<MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this, type_))), ConstOrV::<Word64, usize>::from_v(reservation_size))), ConstOrV::<Word64, usize>::from_v(limit)), done, call_runtime, BranchHint::True);
        }
        // Call the runtime if bump pointer area exhausted.
        if AssemblerMachineOptimizationReducerMemoryOptimizationReducer::bind(
            Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this),
            call_runtime,
        ) {
            let allocated = AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::call::<HeapObject>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                allocate_builtin,
                initializer_list::of(&[reservation_size.base]),
                Self::allocate_builtin_descriptor::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this),
                OpEffects::new().can_allocate(),
            );
            VariableReducerMemoryOptimizationReducer::set_variable::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), Self::top::<MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this, type_), AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word_ptr_sub(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::bitcast_heap_object_to_word_ptr::<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), allocated)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::int_ptr_constant_2(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), HEAP_OBJECT_TAG as isize))).base);
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::goto::<
                MachineOptimizationReducer<
                    MemoryOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                    >,
                >,
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                done,
            );
        }
        AssemblerMachineOptimizationReducerMemoryOptimizationReducer::bind_reachable(
            Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this),
            done,
        );
        // Compute the new top and write it back.
        let obj_addr = V::<Word64>::from_op_index(VariableReducerMemoryOptimizationReducer::get_variable(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
            Self::top::<
                MachineOptimizationReducer<
                    MemoryOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                    >,
                >,
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this, type_),
        ));
        if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
            Self::set_last_young_allocation::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                List1,
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this, type_, obj_addr);
        }
        VariableReducerMemoryOptimizationReducer::set_variable::<
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
            Self::top::<
                MachineOptimizationReducer<
                    MemoryOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                    >,
                >,
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this, type_),
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                ConstOrV::<Word64, usize>::from_op_index(VariableReducerMemoryOptimizationReducer::get_variable(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    Self::top::<
                        MachineOptimizationReducer<
                            MemoryOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                    >,
                                >,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this, type_),
                )),
                ConstOrV::<Word64, usize>::from_v(size),
            )
            .base,
        );
        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
            top_address.base,
            VariableReducerMemoryOptimizationReducer::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                Self::top::<
                    MachineOptimizationReducer<
                        MemoryOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                >,
                            >,
                        >,
                    >,
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this, type_),
            ),
            MemoryRepresentation::uint_ptr(),
            0,
        );
        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::bitcast_word_ptr_to_heap_object::<
            MemoryOptimizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
            >,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                ConstOrV::<Word64, usize>::from_v(obj_addr),
                ConstOrV::<Word64, usize>::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::int_ptr_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        HEAP_OBJECT_TAG as isize,
                    ),
                ),
            ),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_load_external_pointer(
        this: *mut Self,
        handle: V<Word32>,
        tag_range: CppHeapPointerTagRange,
    ) -> V<Word64> {
        // Decode loaded external pointer.
        let table_address: V<Word64> = if is_shared_external_pointer_type(tag_range) {
            let table_address_address = V::<Word64>::from_op_index(
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::isolate_field::<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                    GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    IsolateFieldId::SharedExternalPointerTable,
                ),
            );
            V::<Word64>::from_op_index(
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::load_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    table_address_address.base,
                    MemoryRepresentation::uint_ptr(),
                ),
            )
        } else {
            V::<Word64>::from_op_index(
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::isolate_field::<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                    GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    IsolateFieldId::ExternalPointerTable,
                ),
            )
        };
        let table = V::<Word64>::from_op_index(
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::load_off_heap_i32(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                table_address.base,
                Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET,
                MemoryRepresentation::uint_ptr(),
            ),
        );
        let index = AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word32_shift_right_logical(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
            ConstOrV::<Word32, u32>::from_v(handle),
            ConstOrV::<Word32, u32>::new(EXTERNAL_POINTER_INDEX_SHIFT),
        );
        let pointer = V::<Word64>::from_op_index(
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::load_off_heap_optional_op_index(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                table.base,
                OptionalOpIndex::from_op_index(
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::change_uint32_to_uint64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        ConstOrV::<Word32, u32>::from_v(index),
                    )
                    .base,
                ),
                0,
                MemoryRepresentation::uint64(),
            ),
        );
        // We don't expect to see empty fields here. If this is ever needed,
        // consider using an dedicated empty value entry for those tags instead
        // (i.e. an entry with the right tag and nullptr payload).
        let done = AssemblerMachineOptimizationReducerMemoryOptimizationReducer::new_block(Self::asm::<
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
        >(this));
        if tag_range.size() == 1 {
            // The common and simple case: we expect a specific tag.
            let mut tag_bits =
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word64_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_v(pointer),
                    ConstOrV::<Word64, usize>::new(EXTERNAL_POINTER_TAG_MASK),
                );
            tag_bits =
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word64_shift_right_logical(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_v(tag_bits),
                    ConstOrV::<Word32, u32>::new(EXTERNAL_POINTER_TAG_SHIFT as u32),
                );
            let tag =
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::truncate_word64_to_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_v(tag_bits),
                );
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::goto_if_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word32, u32>::from_v(tag),
                    ConstOrV::<Word32, u32>::new(tag_range.first as u32),
                ),
                done,
                BranchHint::True,
            );
            // TODO(saelo): it would be nicer to abort here with
            // AbortReason::ExternalPointerTagMismatch. That might require adding a
            // builtin call here though, which is not currently available.
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::unreachable::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)));
        } else {
            // Not currently supported. Implement once needed.
            unreachable!();
        }
        AssemblerMachineOptimizationReducerMemoryOptimizationReducer::bind_reachable(
            Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this),
            done,
        );
        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::word64_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            >(this)),
            ConstOrV::<Word64, usize>::from_v(pointer),
            ConstOrV::<Word64, usize>::new(EXTERNAL_POINTER_PAYLOAD_MASK),
        )
    }

    #[inline]
    pub unsafe fn reduce_major_gc_for_compiler_testing(this: *mut Self) -> V<None_> {
        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::call_runtime_major_gc_for_compiler_testing(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::no_context_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this))), &NoArguments { _empty: 0 });
        V::invalid()
    }
}

impl
    MemoryOptimizationReducer<
        MachineOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
        >,
    >
{
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_input_graph_store(this: *mut Self, ig_index: V<None_>, store: *const StoreOp) -> V<None_> {
        if !matches!((*store).write_barrier, WriteBarrierKind::AssertNoWriteBarrier) {
            // We cannot skip this optimization if we have to eliminate a
            // {AssertNoWriteBarrier}.
            if should_skip_optimization_step() {
                return V::from_op_index(UniformReducerAdapter::<
                    ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                >::reduce_input_graph_store(
                    this as *mut UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                    >,
                    ig_index.base,
                    store,
                ));
            }
        }
        if RawHashSetNone::count::<V<None_>, V<None_>, FlatHashSetPolicy<V<None_>>>(
            &raw const (*OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer)).skipped_write_barriers.base.base,
            &raw const ig_index,
        ) != 0
        {
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::store_optional_op_index_atomic_memory_order::<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                AssemblerIfElseCascadeToSwitchReducer,
                GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>,
                GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                GraphVisitor::<IfElseCascadeToSwitchReducer>::map_to_new_graph_op_index_op_index::<
                    AssemblerIfElseCascadeToSwitchReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    StoreOp::base(store),
                    -1,
                ),
                GraphVisitor::<IfElseCascadeToSwitchReducer>::map_to_new_graph_optional_op_index::<
                    AssemblerIfElseCascadeToSwitchReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    StoreOp::index(store),
                    -1,
                ),
                GraphVisitor::<IfElseCascadeToSwitchReducer>::map_to_new_graph_op_index_op_index::<
                    AssemblerIfElseCascadeToSwitchReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    StoreOp::value(store),
                    -1,
                ),
                (*store).kind,
                (*store).stored_rep,
                (*this).skipped_write_barrier_kind,
                StoreOp::memory_order(store),
                (*store).offset,
                (*store).element_size_log2,
                (*store).maybe_initializing_or_transitioning,
                StoreOp::trusted_pointer_tag(store),
            );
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
                    AssemblerIfElseCascadeToSwitchReducer::input_graph(Self::asm::<
                        AssemblerIfElseCascadeToSwitchReducer,
                    >(this)),
                    V::<Object>::from_op_index(StoreOp::value(store)),
                    0
                ),
                IsSmiDecision::False
            )
        {
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::store_optional_op_index_atomic_memory_order::<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                AssemblerIfElseCascadeToSwitchReducer,
                GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>>,
                GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                GraphVisitor::<IfElseCascadeToSwitchReducer>::map_to_new_graph_op_index_op_index::<
                    AssemblerIfElseCascadeToSwitchReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    StoreOp::base(store),
                    -1,
                ),
                GraphVisitor::<IfElseCascadeToSwitchReducer>::map_to_new_graph_optional_op_index::<
                    AssemblerIfElseCascadeToSwitchReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    StoreOp::index(store),
                    -1,
                ),
                GraphVisitor::<IfElseCascadeToSwitchReducer>::map_to_new_graph_op_index_op_index::<
                    AssemblerIfElseCascadeToSwitchReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    StoreOp::value(store),
                    -1,
                ),
                (*store).kind,
                (*store).stored_rep,
                WriteBarrierKind::PointerWriteBarrier,
                StoreOp::memory_order(store),
                (*store).offset,
                (*store).element_size_log2,
                (*store).maybe_initializing_or_transitioning,
                StoreOp::trusted_pointer_tag(store),
            );
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::reduce_input_graph_store(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>, ig_index.base, store))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_allocate(
        this: *mut Self,
        size: V<Word64>,
        mut type_: AllocationType,
        alignment: AllocationAlignment,
    ) -> V<HeapObject> {
        if matches!(type_, AllocationType::SharedOld) {
            let allocate_builtin = AssemblerOpInterfaceIfElseCascadeToSwitchReducer::number_constant_f64::<
                ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                AssemblerIfElseCascadeToSwitchReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                builtin::WasmAllocateInSharedHeap as f64,
            )
            .base;
            let allocated = AssemblerOpInterfaceIfElseCascadeToSwitchReducer::call::<AnyOrNone>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                V::<CallTarget>::from_op_index(allocate_builtin),
                initializer_list::of(&[
                    size.base,
                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer::smi_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        Smi::from_int(alignment as i32),
                    )
                    .base,
                ]),
                Self::allocate_wasm_shared_builtin_descriptor::<AssemblerIfElseCascadeToSwitchReducer>(this),
                OpEffects::new().can_call_anything(),
            )
            .base;
            return V::from_op_index(allocated);
        }
        if FlagValues::SINGLE_GENERATION.to_bool() && matches!(type_, AllocationType::Young) {
            type_ = AllocationType::Old;
        }
        let top_address = V::<Word64>::from_op_index(
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::isolate_field::<(), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                if matches!(type_, AllocationType::Young) {
                    IsolateFieldId::NewAllocationInfoTop
                } else {
                    IsolateFieldId::OldAllocationInfoTop
                },
            ),
        );
        if MemoryAnalyzer::is_folded_allocation(
            OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer),
            AssemblerIfElseCascadeToSwitchReducer::current_operation_origin(Self::asm::<
                AssemblerIfElseCascadeToSwitchReducer,
            >(this)),
        ) {
            let obj_addr = V::<Word64>::from_op_index(VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
            ));
            VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word_ptr_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    ConstOrV::<Word64, usize>::from_op_index(
                        VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                                this,
                            )),
                            Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(
                                this, type_,
                            ),
                        ),
                    ),
                    ConstOrV::<Word64, usize>::from_v(size),
                )
                .base,
            );
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::store_off_heap(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                top_address.base,
                VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
                ),
                MemoryRepresentation::uint_ptr(),
                0,
            );
            return AssemblerOpInterfaceIfElseCascadeToSwitchReducer::bitcast_word_ptr_to_heap_object::<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word_ptr_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    ConstOrV::<Word64, usize>::from_v(obj_addr),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::int_ptr_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                                this,
                            )),
                            HEAP_OBJECT_TAG as isize,
                        ),
                    ),
                ),
            );
        }
        VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
            Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::load_off_heap(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                top_address.base,
                MemoryRepresentation::uint_ptr(),
            ),
        );
        let allocate_builtin: V<CallTarget> =
            if !(*OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer)).is_wasm {
                if matches!(type_, AllocationType::Young) {
                    V::<CallTarget>::from_v::<Code>(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::builtin_code(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        builtin::AllocateInYoungGeneration,
                        (*this).isolate,
                    ))
                } else {
                    V::<CallTarget>::from_v::<Code>(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::builtin_code(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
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
                    V::<CallTarget>::from_v::<Smi>(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::smi_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        Smi::from_enum_builtin(builtin),
                    ))
                } else if matches!(type_, AllocationType::Young) {
                    V::<CallTarget>::from_v::<Code>(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::builtin_code(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        builtin::WasmAllocateInYoungGeneration,
                        (*this).isolate,
                    ))
                } else {
                    V::<CallTarget>::from_v::<Code>(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::builtin_code(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        builtin::WasmAllocateInOldGeneration,
                        (*this).isolate,
                    ))
                }
            };
        let call_runtime =
            AssemblerIfElseCascadeToSwitchReducer::new_block(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this));
        let done =
            AssemblerIfElseCascadeToSwitchReducer::new_block(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this));
        let limit_address =
            Self::get_limit_address::<AssemblerIfElseCascadeToSwitchReducer, List1_2, (), (), (), ()>(this, type_);
        // If the allocation size is not statically known or is known to be larger
        // than MAX_REGULAR_HEAP_OBJECT_SIZE, do not update {top(type)} in case of a
        // runtime call. This is needed because we cannot allocation-fold large and
        // normal-sized objects.
        let mut constant_size: usize = 0;
        if !(*AssemblerOpInterfaceIfElseCascadeToSwitchReducer::matcher(
            (Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this) as *const u8).add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceIfElseCascadeToSwitchReducer,
        ))
        .match_integral_word_constant_usize(
            V::<Any>::from_v::<Word64>(size),
            WordRepresentation::word_ptr(),
            &raw mut constant_size,
            std::ptr::null_mut::<isize>(),
        ) || constant_size > MAX_REGULAR_HEAP_OBJECT_SIZE as usize
        {
            let result = VariableReducer::<IfElseCascadeToSwitchReducer>::new_loop_invariant_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                RegisterRepresentation::tagged().base,
            );
            if constant_size == 0 {
                // Check if we can do bump pointer allocation here.
                let top_value =
                    V::<Word64>::from_op_index(VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
                    ));
                VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    result,
                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer::bitcast_word_ptr_to_heap_object::<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                        GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word_ptr_add(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                                this,
                            )),
                            ConstOrV::<Word64, usize>::from_v(top_value),
                            ConstOrV::<Word64, usize>::from_v(
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::int_ptr_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerIfElseCascadeToSwitchReducer,
                                    >(this)),
                                    HEAP_OBJECT_TAG as isize,
                                ),
                            ),
                        ),
                    )
                    .base,
                );
                let new_top = AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word_ptr_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    ConstOrV::<Word64, usize>::from_v(top_value),
                    ConstOrV::<Word64, usize>::from_v(size),
                );
                let limit =
                    V::<Word64>::from_op_index(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::load_off_heap(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        limit_address.base,
                        MemoryRepresentation::uint_ptr(),
                    ));
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::goto_if_not(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::uint_ptr_less_than(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                                this,
                            )),
                            ConstOrV::<Word64, usize>::from_v(new_top),
                            ConstOrV::<Word64, usize>::from_v(limit),
                        ),
                        BranchHint::True,
                    ),
                    call_runtime,
                );
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::goto_if_not(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    ConditionWithHint::new(
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::uint_ptr_less_than(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                                this,
                            )),
                            ConstOrV::<Word64, usize>::from_v(size),
                            ConstOrV::<Word64, usize>::from_v(
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::int_ptr_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerIfElseCascadeToSwitchReducer,
                                    >(this)),
                                    MAX_REGULAR_HEAP_OBJECT_SIZE as isize,
                                ),
                            ),
                        ),
                        BranchHint::True,
                    ),
                    call_runtime,
                );
                if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
                    Self::set_last_young_allocation::<AssemblerIfElseCascadeToSwitchReducer, List1_2, (), (), (), ()>(
                        this, type_, top_value,
                    );
                }
                VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
                    new_top.base,
                );
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::store_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    top_address.base,
                    new_top.base,
                    MemoryRepresentation::uint_ptr(),
                    0,
                );
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::goto::<
                    IfElseCascadeToSwitchReducer,
                    ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                    GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                    AssemblerIfElseCascadeToSwitchReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    done,
                );
            }
            if constant_size != 0
                || AssemblerIfElseCascadeToSwitchReducer::bind(
                    Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
                    call_runtime,
                )
            {
                VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    result,
                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer::call::<HeapObject>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        allocate_builtin,
                        initializer_list::of(&[size.base]),
                        Self::allocate_builtin_descriptor::<AssemblerIfElseCascadeToSwitchReducer>(this),
                        OpEffects::new().can_allocate(),
                    )
                    .base,
                );
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::goto::<
                    IfElseCascadeToSwitchReducer,
                    ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                    GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                    AssemblerIfElseCascadeToSwitchReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    done,
                );
            }
            AssemblerIfElseCascadeToSwitchReducer::bind_reachable(
                Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
                done,
            );
            return V::from_op_index(VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                result,
            ));
        }
        let mut c = MemoryAnalyzer::reserved_size(
            OptionalMemoryAnalyzer::arrow_mut(&raw mut (*this).analyzer),
            AssemblerIfElseCascadeToSwitchReducer::current_operation_origin(Self::asm::<
                AssemblerIfElseCascadeToSwitchReducer,
            >(this)),
        );
        let reservation_size: V<Word64> = if c.to_bool() {
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::uint_ptr_constant::<(), (), (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                *optional::<u32>::deref_mut(&raw mut c) as usize,
            )
        } else {
            size
        };
        // Check if we can do bump pointer allocation here.
        let reachable = AssemblerOpInterfaceIfElseCascadeToSwitchReducer::goto_if_not_word32(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::uint_ptr_less_than(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                ConstOrV::<Word64, usize>::from_v(size),
                ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::int_ptr_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    MAX_REGULAR_HEAP_OBJECT_SIZE as isize,
                )),
            ),
            call_runtime,
            BranchHint::True,
        ) != GOTO_DESTINATION;
        if reachable {
            let limit = V::<Word64>::from_op_index(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::load_off_heap(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                limit_address.base,
                MemoryRepresentation::uint_ptr(),
            ));
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::branch_word32_2::<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::uint_ptr_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word_ptr_add(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        ConstOrV::<Word64, usize>::from_op_index(
                            VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
                                ),
                                Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(
                                    this, type_,
                                ),
                            ),
                        ),
                        ConstOrV::<Word64, usize>::from_v(reservation_size),
                    )),
                    ConstOrV::<Word64, usize>::from_v(limit),
                ),
                done,
                call_runtime,
                BranchHint::True,
            );
        }
        // Call the runtime if bump pointer area exhausted.
        if AssemblerIfElseCascadeToSwitchReducer::bind(
            Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
            call_runtime,
        ) {
            let allocated = AssemblerOpInterfaceIfElseCascadeToSwitchReducer::call::<HeapObject>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                allocate_builtin,
                initializer_list::of(&[reservation_size.base]),
                Self::allocate_builtin_descriptor::<AssemblerIfElseCascadeToSwitchReducer>(this),
                OpEffects::new().can_allocate(),
            );
            VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word_ptr_sub(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::bitcast_heap_object_to_word_ptr::<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                            >,
                            GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                                this,
                            )),
                            allocated,
                        ),
                    ),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::int_ptr_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                                this,
                            )),
                            HEAP_OBJECT_TAG as isize,
                        ),
                    ),
                )
                .base,
            );
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::goto::<
                IfElseCascadeToSwitchReducer,
                ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                AssemblerIfElseCascadeToSwitchReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)), done
            );
        }
        AssemblerIfElseCascadeToSwitchReducer::bind_reachable(
            Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
            done,
        );
        // Compute the new top and write it back.
        let obj_addr = V::<Word64>::from_op_index(VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
            Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
        ));
        if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
            Self::set_last_young_allocation::<AssemblerIfElseCascadeToSwitchReducer, List1_2, (), (), (), ()>(
                this, type_, obj_addr,
            );
        }
        VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<AssemblerIfElseCascadeToSwitchReducer>(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
            Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                ConstOrV::<Word64, usize>::from_op_index(
                    VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
                    ),
                ),
                ConstOrV::<Word64, usize>::from_v(size),
            )
            .base,
        );
        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
            top_address.base,
            VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                Self::top::<IfElseCascadeToSwitchReducer, AssemblerIfElseCascadeToSwitchReducer>(this, type_),
            ),
            MemoryRepresentation::uint_ptr(),
            0,
        );
        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::bitcast_word_ptr_to_heap_object::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
            GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                ConstOrV::<Word64, usize>::from_v(obj_addr),
                ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::int_ptr_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    HEAP_OBJECT_TAG as isize,
                )),
            ),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_load_external_pointer(
        this: *mut Self,
        handle: V<Word32>,
        tag_range: CppHeapPointerTagRange,
    ) -> V<Word64> {
        // Decode loaded external pointer.
        let table_address: V<Word64> = if is_shared_external_pointer_type(tag_range) {
            let table_address_address =
                V::<Word64>::from_op_index(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::isolate_field::<
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    IsolateFieldId::SharedExternalPointerTable,
                ));
            V::<Word64>::from_op_index(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::load_off_heap(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                table_address_address.base,
                MemoryRepresentation::uint_ptr(),
            ))
        } else {
            V::<Word64>::from_op_index(
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::isolate_field::<(), (), (), ()>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    IsolateFieldId::ExternalPointerTable,
                ),
            )
        };
        let table = V::<Word64>::from_op_index(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::load_off_heap_i32(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
            table_address.base,
            Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET,
            MemoryRepresentation::uint_ptr(),
        ));
        let index = AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word32_shift_right_logical(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
            ConstOrV::<Word32, u32>::from_v(handle),
            ConstOrV::<Word32, u32>::new(EXTERNAL_POINTER_INDEX_SHIFT),
        );
        let pointer = V::<Word64>::from_op_index(
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::load_off_heap_optional_op_index(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                table.base,
                OptionalOpIndex::from_op_index(
                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer::change_uint32_to_uint64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        ConstOrV::<Word32, u32>::from_v(index),
                    )
                    .base,
                ),
                0,
                MemoryRepresentation::uint64(),
            ),
        );
        // We don't expect to see empty fields here. If this is ever needed,
        // consider using an dedicated empty value entry for those tags instead
        // (i.e. an entry with the right tag and nullptr payload).
        let done =
            AssemblerIfElseCascadeToSwitchReducer::new_block(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this));
        if tag_range.size() == 1 {
            // The common and simple case: we expect a specific tag.
            let mut tag_bits = AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word64_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                ConstOrV::<Word64, usize>::from_v(pointer),
                ConstOrV::<Word64, usize>::new(EXTERNAL_POINTER_TAG_MASK),
            );
            tag_bits = AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word64_shift_right_logical(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                ConstOrV::<Word64, usize>::from_v(tag_bits),
                ConstOrV::<Word32, u32>::new(EXTERNAL_POINTER_TAG_SHIFT as u32),
            );
            let tag = AssemblerOpInterfaceIfElseCascadeToSwitchReducer::truncate_word64_to_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                ConstOrV::<Word64, usize>::from_v(tag_bits),
            );
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::goto_if_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    ConstOrV::<Word32, u32>::from_v(tag),
                    ConstOrV::<Word32, u32>::new(tag_range.first as u32),
                ),
                done,
                BranchHint::True,
            );
            // TODO(saelo): it would be nicer to abort here with
            // AbortReason::ExternalPointerTagMismatch. That might require adding a
            // builtin call here though, which is not currently available.
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::unreachable::<
                ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                AssemblerIfElseCascadeToSwitchReducer,
                GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                this,
            )));
        } else {
            // Not currently supported. Implement once needed.
            unreachable!();
        }
        AssemblerIfElseCascadeToSwitchReducer::bind_reachable(
            Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
            done,
        );
        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::word64_bitwise_and(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
            ConstOrV::<Word64, usize>::from_v(pointer),
            ConstOrV::<Word64, usize>::new(EXTERNAL_POINTER_PAYLOAD_MASK),
        )
    }

    #[inline]
    pub unsafe fn reduce_major_gc_for_compiler_testing(this: *mut Self) -> V<None_> {
        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::call_runtime_major_gc_for_compiler_testing(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::no_context_constant(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
            ),
            &NoArguments { _empty: 0 },
        );
        V::invalid()
    }
}

rt::forward!(MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>> as Analyze<()>: analyze(this: *mut Self) = MemoryOptimizationReducer::<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>::analyze_reducer_base);
rt::forward!(MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>> as Analyze<()>: analyze(this: *mut Self) = Self::analyze::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>);
rt::forward!(MemoryOptimizationReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>>> as Analyze<()>: analyze(this: *mut Self) = Self::analyze::<AssemblerIfElseCascadeToSwitchReducer>);
rt::forward!(MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>> as ReduceAllocate: reduce_allocate(this: *mut Self, size: V<Word64>, type_: AllocationType, alignment: AllocationAlignment) -> V<HeapObject> = MemoryOptimizationReducer::<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>::reduce_allocate);
rt::forward!(MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>> as ReduceAllocate: reduce_allocate(this: *mut Self, size: V<Word64>, type_: AllocationType, alignment: AllocationAlignment) -> V<HeapObject> = MemoryOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>::reduce_allocate);
rt::forward!(MemoryOptimizationReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>>> as ReduceAllocate: reduce_allocate(this: *mut Self, size: V<Word64>, type_: AllocationType, alignment: AllocationAlignment) -> V<HeapObject> = MemoryOptimizationReducer::<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>>>::reduce_allocate);
rt::forward!(MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>> as ReduceLoadExternalPointer: reduce_load_external_pointer(this: *mut Self, handle: V<Word32>, tag_range: CppHeapPointerTagRange) -> V<Word64> = MemoryOptimizationReducer::<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>::reduce_load_external_pointer);
rt::forward!(MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>> as ReduceLoadExternalPointer: reduce_load_external_pointer(this: *mut Self, handle: V<Word32>, tag_range: CppHeapPointerTagRange) -> V<Word64> = MemoryOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>::reduce_load_external_pointer);
rt::forward!(MemoryOptimizationReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>>> as ReduceLoadExternalPointer: reduce_load_external_pointer(this: *mut Self, handle: V<Word32>, tag_range: CppHeapPointerTagRange) -> V<Word64> = MemoryOptimizationReducer::<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>>>::reduce_load_external_pointer);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>> as ReduceMajorGcForCompilerTesting<V<None_>, (), (), (), (), (), (), (), ()>: reduce_major_gc_for_compiler_testing(this: *mut Self) -> V<None_> = MemoryOptimizationReducer::<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>::reduce_major_gc_for_compiler_testing);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>> as ReduceMajorGcForCompilerTesting<V<None_>, (), (), (), (), (), (), (), ()>: reduce_major_gc_for_compiler_testing(this: *mut Self) -> V<None_> = MemoryOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>::reduce_major_gc_for_compiler_testing);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(MemoryOptimizationReducer<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>>> as ReduceMajorGcForCompilerTesting<V<None_>, (), (), (), (), (), (), (), ()>: reduce_major_gc_for_compiler_testing(this: *mut Self) -> V<None_> = MemoryOptimizationReducer::<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>>>::reduce_major_gc_for_compiler_testing);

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
        CanThrow::new(false),
        LazyDeoptOnThrow::new(false),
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
        CanThrow::new(false),
        LazyDeoptOnThrow::new(false),
        zone,
        std::ptr::null::<JSWasmCallParameters>(),
    )
}

impl MemoryAnalyzer {
    pub unsafe fn run(this: *mut Self) {
        optional::<MemoryAnalyzerBlockState>::assign_v_2(
            FixedSidetable::<optional<MemoryAnalyzerBlockState>, BlockIndex>::index_mut(
                &raw mut (*this).block_states.base,
                (*this).current_block,
            ),
            MemoryAnalyzerBlockState {
                last_allocation: std::ptr::null::<AllocateOp>(),
                reserved_size: optional::<u32>::from_nullopt_t_u32(NULLOPT),
            },
        );
        let end = BlockIndex::with_id(Graph::block_count((*this).input_graph));
        while (*this).current_block.lt(end) {
            (*this).state = *optional::<MemoryAnalyzerBlockState>::deref_mut_2(FixedSidetable::<
                optional<MemoryAnalyzerBlockState>,
                BlockIndex,
            >::index_mut(
                &raw mut (*this).block_states.base,
                (*this).current_block,
            ));
            let operations_range = Graph::operations(
                (*this).input_graph,
                Graph::get_block_index((*this).input_graph, (*this).current_block),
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
                let target_state = FixedSidetable::<optional<MemoryAnalyzerBlockState>, BlockIndex>::index_mut(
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
                let mut range = Graph::operations((*this).input_graph, (*goto_op).destination);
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
                <SmallVector<*mut Block, 4>>::begin_mut(&raw mut range),
                <SmallVector<*mut Block, 4>>::end_mut(&raw mut range),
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
            *raw_hash_map::<RawHashSetAllocateOp>::index::<
                *const AllocateOp,
                *const AllocateOp,
                *const AllocateOp,
                RawHashSetIteratorAllocateOpAllocateOp,
                *const AllocateOp,
            >(&raw mut (*this).folded_into.base.base, &mut { alloc_ }) = (*this).state.last_allocation;
            let max_reserved_size =
                raw_hash_map::<RawHashSetU32AllocateOp>::index::<
                    *const AllocateOp,
                    u32,
                    *const AllocateOp,
                    RawHashSetIteratorAllocateOpU32,
                    *mut *const AllocateOp,
                >(&raw mut (*this).reserved_size.base.base, &raw mut (*this).state.last_allocation);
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
        RawHashSetU32AllocateOp::erase::<*const AllocateOp, map_slot_type<*const AllocateOp, u32>, FlatHashMapPolicyBase>(
            &raw mut (*this).reserved_size.base.base.base,
            &{ alloc_ },
        );
        RawHashSetAllocateOp::erase::<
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
        let target_state = FixedSidetable::<optional<MemoryAnalyzerBlockState>, BlockIndex>::index_mut(
            &raw mut (*this).block_states.base,
            Block::index(successor),
        );
        if !__optional_storage_base::<MemoryAnalyzerBlockState, OptionalDestructBaseTrue<MemoryAnalyzerBlockState>>::has_value_2(&raw const (*target_state).base.base.base.base.base) {
            optional::<MemoryAnalyzerBlockState>::assign_v_2(target_state, (*this).state);
            return;
        }
        // All predecessors need to have the same last allocation for us to continue
        // folding into it.
        if (*optional::<MemoryAnalyzerBlockState>::arrow_mut(target_state)).last_allocation
            != (*this).state.last_allocation
        {
            optional::<MemoryAnalyzerBlockState>::assign_v_2(target_state, MemoryAnalyzerBlockState::new());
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

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/memory_optimization_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
