// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-gc-typed-optimization-reducer.cc, src/compiler/turboshaft/wasm-gc-typed-optimization-reducer.h

use crate::lib::algorithm::reverse;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ostream::{basic_ostream, print_i8, print_str};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use crate::lib::unordered_map::UnorderedMapValueType;
use crate::lib::vector::VectorWasmFunction;
use crate::opaque::SharedFlagTag;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::check;
use crate::src::base::small_vector::{SmallVector, SmallVectorSnapshotTableSnapshot8};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, vector_of, vector_of_initializer_list};
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::trap_id;
use crate::src::compiler::turboshaft::analyzer_iterator::AnalyzerIterator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    ConditionWithHint, Construct, ControlFlowHelperIfState, Destroy,
    EmitProjectionReducerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::WasmTypeAssertionFailed;
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::{Block, Graph, OpIndexIterator, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrVWord32, EagerFrameState, None_, OpIndex, OptionalV, V, WordWithBits,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::Call_2;
use crate::src::compiler::turboshaft::loop_finder::{ConfigFlags, LoopFinder};
use crate::src::compiler::turboshaft::operations::{
    AnyConvertExternOp, ArrayAtomicRMWOp, ArrayGetOp, ArrayLengthOp, AssertNotNullOp, BranchOp, ExternConvertAnyOp,
    GlobalGetOp, GotoOp, IsNullOp, LoadOpKind, NullOp, Opcode, Operation, OperationT, ParameterOp, PhiOp, RttCanonOp,
    StructAtomicRMWOp, StructGetOp, StructSetOp, WasmAllocateArrayOp, WasmAllocateStructOp, WasmRefFuncOp,
    WasmTypeAnnotationOp, WasmTypeCastOp, WasmTypeCheckOp, opcode_name,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::sidetable::{FixedBlockSidetable, FixedSidetableMaybeSnapshot};
use crate::src::compiler::turboshaft::snapshot_table::{
    MaybeSnapshot, NoChangeCallback, NoKeyData, SnapshotTable, SnapshotTableKey, SnapshotTableSnapshot,
};
use crate::src::compiler::turboshaft::snapshot_table_opindex::SparseOpIndexSnapshotTable;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::compiler::wasm_compiler_definitions::{
    CheckForNull, SubtypeCheckExactness, WasmTypeCheckConfig, get_exactness,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::utils::print_f;
use crate::src::wasm::struct_types::{StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    Exactness, Nullability, RefTypeKind, ValueType, ValueTypeBase, WASM_BOTTOM, generic_kind,
};
use crate::src::wasm::wasm_linkage::WASM_INSTANCE_DATA_PARAMETER_INDEX;
use crate::src::wasm::wasm_module::{TypeDefinition, WasmModule};
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::wasm::wasm_subtyping::{
    TypeInModule, equivalent_indices, heap_types_unrelated, intersection, is_heap_subtype_of, is_same_type_hierarchy,
    is_subtype_of_value_type, to_null_sentinel, to_top_type, union_,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneUnorderedMapValueType;
use rt::offset_of;

#[inline]
pub unsafe fn is_cast_to_custom_descriptor(module: *const WasmModule, config: WasmTypeCheckConfig) -> bool {
    config.to.base.has_index()
        && TypeDefinition::has_descriptor(WasmModule::type_(module, config.to.ref_index()))
        && matches!(config.exactness, SubtypeCheckExactness::ExactMatchOnly)
}

// The WasmGCTypedOptimizationReducer infers type information based on the input
// graph and reduces type checks and casts based on that information.
//
// This is done in two steps:
// 1) The WasmGCTypeAnalyzer infers the types based on the input graph, e.g.:
//    func (param anyref) (result i32)
//      local.get 0
//      ref.test $MyType
//      if                     // local 0 is known to be (a subtype of) $MyType
//        local.get 0
//        ref.cast $MyType     // the input of this cast is a subtype of $MyType
//                             // it can be removed during reduction
//        struct.get $MyType 0
//        return
//      end                    // local 0 is still anyref
//        i32.const 0
//
// 2) The WasmGCTypedOptimizationReducer reduces the graph to a new graph
//    potentially removing, simplifying (e.g. replacing a cast with a null
//    check) or refining (setting the from type to a more specific type) type
//    operations.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTypeAnalyzer {
    pub data: *mut PipelineData,
    pub graph: *mut Graph,
    pub phase_zone: *mut Zone,
    pub module: *const WasmModule,
    pub signature: *const Signature<ValueType>,
    /// Contains the snapshots for all blocks in the CFG.
    pub types_table: SparseOpIndexSnapshotTable<ValueType>,
    /// Maps the block id to a snapshot in the table defining the type knowledge
    /// at the end of the block.
    pub block_to_snapshot: FixedBlockSidetable<MaybeSnapshot<ValueType>>,
    /// Tracks reachability of blocks throughout the analysis. Marking a block as
    /// unreachable means that the block in question is unreachable from the
    /// current "point of view" of the analysis, e.g. marking the current block as
    /// "unreachable" means that from "now on" all succeeding statements can treat
    /// it as unreachable, not that the beginning of the block was unreachable.
    pub block_is_unreachable: BitVector,
    pub current_block: *const Block,
    /// For any operation that could potentially refined, this map stores an entry
    /// to the inferred input type based on the analysis.
    pub input_type_map: ZoneUnorderedMapValueType,
    /// Marker wheteher it is the first time visiting a loop header. In that case,
    /// loop phis can only use type information based on the forward edge of the
    /// loop. The value is false outside of loop headers.
    pub is_first_loop_header_evaluation: bool,
}

impl WasmGCTypeAnalyzer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneUnorderedMapValueType::destroy(&raw mut (*this).input_type_map);
        SparseOpIndexSnapshotTable::<ValueType>::destroy::<42, 42>(&raw mut (*this).types_table);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        graph: *mut Graph,
        zone: *mut Zone,
        signature: *const Signature<ValueType>,
    ) {
        (*this).data = data;
        (*this).graph = graph;
        (*this).phase_zone = zone;
        (*this).module = PipelineData::wasm_module((*this).data);
        (*this).signature = signature;
        SparseOpIndexSnapshotTable::<ValueType>::construct(&raw mut (*this).types_table, (*this).phase_zone);
        (*this).block_to_snapshot = FixedBlockSidetable::<MaybeSnapshot<ValueType>>::new(
            Graph::block_count((*this).graph) as usize,
            (*this).phase_zone,
        );
        BitVector::construct_with_length(
            &raw mut (*this).block_is_unreachable,
            Graph::block_count((*this).graph) as i32,
            (*this).phase_zone,
        );
        (*this).current_block = std::ptr::null::<Block>();
        ZoneUnorderedMapValueType::construct(&raw mut (*this).input_type_map, (*this).phase_zone, 0);
        (*this).is_first_loop_header_evaluation = false;
        // If we ever want to run this analyzer for Wasm wrappers, we'll need
        // to make it handle their {CanonicalSig} signatures.
    }

    /// Returns the input type for the operation or bottom if the operation shall
    /// always trap.
    #[inline]
    pub unsafe fn get_input_type_or_sentinel_type(this: *const Self, op: OpIndex) -> ValueType {
        let iter = UnorderedMapValueType::find_const(&raw const (*this).input_type_map.base, &raw const op);
        (*iter.arrow()).second
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTypedOptimizationReducer {
    pub base: EmitProjectionReducerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    pub graph: *mut Graph,
    pub module: *const WasmModule,
    pub analyzer: WasmGCTypeAnalyzer,
    pub instance_data: OptionalV<WasmTrustedInstanceData>,
}

impl WasmGCTypedOptimizationReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EmitProjectionReducerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::construct::<(), ()>(
            this as *mut EmitProjectionReducerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
        );
        (*this).graph =
            AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::modifiable_input_graph(Self::asm(this));
        (*this).module = PipelineData::wasm_module(
            AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::data(Self::asm(this)),
        );
        WasmGCTypeAnalyzer::construct(
            &raw mut (*this).analyzer,
            AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::data(Self::asm(this)),
            (*this).graph,
            AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::phase_zone(Self::asm(this)),
            PipelineData::wasm_module_sig(AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::data(
                Self::asm(this),
            )),
        );
        (*this).instance_data = OptionalV::<WasmTrustedInstanceData>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmGCTypeAnalyzer::destroy(&raw mut (*this).analyzer);
        EmitProjectionReducerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::destroy(
            this as *mut EmitProjectionReducerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
    }

    #[inline]
    pub unsafe fn analyze(this: *mut Self) { WasmGCTypeAnalyzer::run(&raw mut (*this).analyzer); }

    #[inline]
    pub unsafe fn bind(this: *mut Self, new_block: *mut Block) {
        if (*V8_FLAGS.p()).wasm_assert_types.to_bool()
            && Graph::block_count(AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::output_graph(
                Self::asm(this),
            )) == 1
        {
            // We are just starting the first block. The instance data parameter is
            // needed for loading the RTT types for the type assertions. All
            // parameters need to be emitted in the beginning of the first block.
            (*this).instance_data = OptionalV::<WasmTrustedInstanceData>::from_v(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
            >::wasm_instance_data(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                    >,
            ));
        }
    }

    #[inline]
    pub unsafe fn assert_type(this: *mut Self, object_in_old_graph: V<Object>, type_: *const ValueType) {
        if !(*V8_FLAGS.p()).wasm_assert_types.to_bool() || (*type_).eq(ValueType::new()) {
            return;
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool(&(*type_).base.is_shared()) {
            // TODO(mliedtke): Extend this for shared types.
            return;
        }
        if WASM_BOTTOM.base.eq(*type_) {
            // The analyzer uses WASM_BOTTOM as a sentinel to mark "this operation
            // shall always trap" Therefore, WASM_BOTTOM may indicate that the type is
            // only bottom *after* the operation.
            return;
        }
        // If the type is uninhabited, then simply reaching this code path is a
        // type confusion.
        if (*type_).base.is_uninhabited() {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>::call_wasm_builtin::<NoArguments, UnionHeapNumberBigInt, WasmTypeAssertionFailed>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>, NoArguments { _empty: 0 });
            // Don't mark it as __ Unreachable() as that would require the caller to
            // handle the special case of reducing into unreachable code.
            return;
        }
        if (*type_).base.is_string_view()
            || ((*type_).base.is_ref() && matches!((*type_).base.ref_type_kind(), RefTypeKind::Cont))
        {
            // String views and continuation types aren't castable.
            return;
        }
        // Use the top type (e.g. so that for anyref we always emit a smi check.)
        let top_type = to_top_type(*type_);
        if top_type.eq(*type_) {
            // TODO(mliedtke): For WASM_FUNC_REF we could still check if it is a
            // function reference.
            return;
        }
        let mut rtt = OptionalV::<Map>::new();
        if (*type_).base.has_index() {
            let rtts = V::<FixedArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
            >::load(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                    >,
                (*this).instance_data.value().base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTrustedInstanceData::MANAGED_OBJECT_MAPS_OFFSET as i32,
            ));
            rtt = OptionalV::<Map>::from_v(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
            >::rtt_canon(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                    >,
                rtts,
                (*type_).ref_index(),
            ));
        }
        let object = GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_v_object(
            &raw mut (*Self::asm(this)).base_reducer_stack,
            object_in_old_graph,
            -1,
        );
        if (*type_).as_nullable(Nullability::Nullable).eq(top_type) {
            // Only check for null (the lowering doesn't support it otherwise).
            {
                let mut state = rt::room!(
                    ControlFlowHelperIfState<
                        ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                    >
                );
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >::control_flow_helper_end_if_wasm_load_elimination_reducer(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                                >,
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >::control_flow_helper_bind_if(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                                >,
                            ConditionWithHint::new(
                                AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                                >::is_null(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<
                                                GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
                                            >,
                                        >,
                                    object,
                                    top_type,
                                ),
                                BranchHint::False,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >::call_wasm_builtin::<NoArguments, UnionHeapNumberBigInt, WasmTypeAssertionFailed>(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                                >,
                            NoArguments { _empty: 0 },
                        );
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >::unreachable(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                                >,
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >::control_flow_helper_finish_if_block_wasm_load_elimination_reducer(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                                >,
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        } else {
            // Emit full type check.
            let exactness = get_exactness((*this).module, (*type_).heap_type());
            let config = WasmTypeCheckConfig { from: top_type, to: *type_, exactness };
            let is_valid = AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
            >::wasm_type_check(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                    >,
                object,
                rtt,
                config,
            );
            {
                let mut state = rt::room!(
                    ControlFlowHelperIfState<
                        ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                    >
                );
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >::control_flow_helper_end_if_wasm_load_elimination_reducer(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                                >,
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >::control_flow_helper_bind_if_not(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                                >,
                            ConditionWithHint::new(is_valid, BranchHint::True),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >::call_wasm_builtin::<NoArguments, UnionHeapNumberBigInt, WasmTypeAssertionFailed>(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                                >,
                            NoArguments { _empty: 0 },
                        );
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >::unreachable(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                                >,
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >::control_flow_helper_finish_if_block_wasm_load_elimination_reducer(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                                >,
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_cast(
        this: *mut Self,
        op_idx: V<Object>,
        cast_op: *const WasmTypeCastOp,
    ) -> V<Object> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let type_ = WasmGCTypeAnalyzer::get_input_type_or_sentinel_type(&raw const (*this).analyzer, op_idx.base);
            // The static information should also be known to the analyzer. If this is
            // not the case, it indicates that the input operation was not properly
            // typed.
            Self::assert_type(this, WasmTypeCastOp::object(cast_op), &raw const type_);
            if type_.base.is_uninhabited() {
                // We are either already in unreachable code (then this instruction isn't
                // even emitted) or the type analyzer inferred that this instruction will
                // always trap. In either case emitting an unconditional trap to increase
                // the chances of logic errors just leading to wrong behaviors but not
                // resulting in security issues.
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>::wasm_trap_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>, OptionalV::<EagerFrameState>::from_index(GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack, WasmTypeCastOp::frame_state(cast_op).base, -1)), trap_id::TRAP_ILLEGAL_CAST);
                return V::from_op_index(OpIndex::invalid());
            }
            if !type_.eq(ValueType::new()) {
                check!(!type_.base.is_uninhabited(), c"!type.is_uninhabited()");
                check!(
                    is_same_type_hierarchy(type_.heap_type(), (*cast_op).config.to.heap_type()),
                    c"wasm::IsSameTypeHierarchy(type.heap_type(), cast_op.config.to.heap_type())"
                );
                let to_nullable = (*cast_op).config.to.base.is_nullable();
                if is_heap_subtype_of(type_.heap_type(), (*cast_op).config.to.heap_type(), (*this).module)
                    && !is_cast_to_custom_descriptor((*this).module, (*cast_op).config)
                {
                    if to_nullable || type_.base.is_non_nullable() {
                        // The inferred type is already as specific as the cast target, the
                        // cast is guaranteed to always succeed and can therefore be removed.
                        return GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_v_object(
                            &raw mut (*Self::asm(this)).base_reducer_stack,
                            WasmTypeCastOp::object(cast_op),
                            -1,
                        );
                    } else {
                        // The inferred heap type is already as specific as the cast target,
                        // but the source can be nullable and the target cannot be, so a null
                        // check is still required.
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >::assert_not_null_eager_frame_state(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                                >,
                            GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_v_object(
                                &raw mut (*Self::asm(this)).base_reducer_stack,
                                WasmTypeCastOp::object(cast_op),
                                -1,
                            ),
                            OptionalV::<EagerFrameState>::from_index(
                                GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_optional_op_index(
                                    &raw mut (*Self::asm(this)).base_reducer_stack,
                                    WasmTypeCastOp::frame_state(cast_op).base,
                                    -1,
                                ),
                            ),
                            type_,
                            trap_id::TRAP_ILLEGAL_CAST,
                        );
                    }
                }
                if heap_types_unrelated(type_.heap_type(), (*cast_op).config.to.heap_type(), (*this).module) {
                    // A cast between unrelated types can only succeed if the argument is
                    // null. Otherwise, it always fails.
                    let non_trapping_condition: V<WordWithBits<32>> = if type_.base.is_nullable() && to_nullable {
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >::is_null(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                                >,
                            GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_v_object(
                                &raw mut (*Self::asm(this)).base_reducer_stack,
                                WasmTypeCastOp::object(cast_op),
                                -1,
                            ),
                            type_,
                        )
                    } else {
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >::word32_constant_i32(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                                >,
                            0,
                        )
                    };
                    AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                    >::trap_if_not_eager_frame_state(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                            >,
                        ConstOrVWord32::from_v(non_trapping_condition),
                        OptionalV::<EagerFrameState>::from_index(
                            GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_optional_op_index(
                                &raw mut (*Self::asm(this)).base_reducer_stack,
                                WasmTypeCastOp::frame_state(cast_op).base,
                                -1,
                            ),
                        ),
                        trap_id::TRAP_ILLEGAL_CAST,
                    );
                    if !to_nullable {
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >::unreachable(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                                >,
                        );
                    }
                    return GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_v_object(
                        &raw mut (*Self::asm(this)).base_reducer_stack,
                        WasmTypeCastOp::object(cast_op),
                        -1,
                    );
                }
                // If the cast resulted in an uninhabitable type, the analyzer should have
                // returned a sentinel (bottom) type as {type}.
                check!(
                    !intersection(type_, (*cast_op).config.to, (*this).module).type_.base.is_uninhabited(),
                    c"!wasm::Intersection(type, cast_op.config.to, module_) .type.is_uninhabited()"
                );
                // The cast cannot be replaced. Still, we can refine the source type, so
                // that the lowering could potentially skip null or smi checks.
                let from_type = intersection(type_, (*cast_op).config.from, (*this).module).type_;
                let config = WasmTypeCheckConfig {
                    from: from_type,
                    to: (*cast_op).config.to,
                    exactness: (*cast_op).config.exactness,
                };
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                >::wasm_type_cast_eager_frame_state(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >,
                    GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_v_object(
                        &raw mut (*Self::asm(this)).base_reducer_stack,
                        WasmTypeCastOp::object(cast_op),
                        -1,
                    ),
                    OptionalV::<Map>::from_index(
                        GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_optional_op_index(
                            &raw mut (*Self::asm(this)).base_reducer_stack,
                            WasmTypeCastOp::rtt(cast_op).base,
                            -1,
                        ),
                    ),
                    OptionalV::<EagerFrameState>::from_index(
                        GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_optional_op_index(
                            &raw mut (*Self::asm(this)).base_reducer_stack,
                            WasmTypeCastOp::frame_state(cast_op).base,
                            -1,
                        ),
                    ),
                    config,
                );
            }
        }
        V::from_op_index(UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::reduce_input_graph_wasm_type_cast(this as *mut UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, op_idx.base, cast_op))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_check(
        this: *mut Self,
        op_idx: V<WordWithBits<32>>,
        type_check: *const WasmTypeCheckOp,
    ) -> V<WordWithBits<32>> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let type_ = WasmGCTypeAnalyzer::get_input_type_or_sentinel_type(&raw const (*this).analyzer, op_idx.base);
            // The static information should also be known to the analyzer. If this is
            // not the case, it indicates that the input operation was not properly
            // typed.
            Self::assert_type(this, WasmTypeCheckOp::object(type_check), &raw const type_);
            if type_.base.is_uninhabited() {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>::unreachable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>);
                return V::from_op_index(OpIndex::invalid());
            }
            if !type_.eq(ValueType::new()) {
                check!(!type_.base.is_uninhabited(), c"!type.is_uninhabited()");
                check!(
                    is_same_type_hierarchy(type_.heap_type(), (*type_check).config.to.heap_type()),
                    c"wasm::IsSameTypeHierarchy(type.heap_type(), type_check.config.to.heap_type())"
                );
                let to_nullable = (*type_check).config.to.base.is_nullable();
                // When checking for a particular custom descriptor, static types
                // cannot guarantee success.
                if is_heap_subtype_of(type_.heap_type(), (*type_check).config.to.heap_type(), (*this).module)
                    && !is_cast_to_custom_descriptor((*this).module, (*type_check).config)
                {
                    if to_nullable || type_.base.is_non_nullable() {
                        // The inferred type is guaranteed to be a subtype of the checked
                        // type.
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >::word32_constant_i32(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                                >,
                            1,
                        );
                    } else if type_.base.is_none_type() {
                        // The value is known to be null, and {to_nullable} is false here, so
                        // the type check always fails.
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >::word32_constant_i32(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                                >,
                            0,
                        );
                    } else {
                        // The inferred type is guaranteed to be a subtype of the checked
                        // type if it is not null.
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >::word32_equal(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                                >,
                            ConstOrVWord32::from_v(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                            >::is_null(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<
                                            GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
                                        >,
                                    >,
                                GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_v_object(
                                    &raw mut (*Self::asm(this)).base_reducer_stack,
                                    WasmTypeCheckOp::object(type_check),
                                    -1,
                                ),
                                type_,
                            )),
                            ConstOrVWord32::new(0),
                        );
                    }
                }
                if heap_types_unrelated(type_.heap_type(), (*type_check).config.to.heap_type(), (*this).module) {
                    if to_nullable && type_.base.is_nullable() {
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >::is_null(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                                >,
                            GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_v_object(
                                &raw mut (*Self::asm(this)).base_reducer_stack,
                                WasmTypeCheckOp::object(type_check),
                                -1,
                            ),
                            type_,
                        );
                    } else {
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >::word32_constant_i32(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                                >,
                            0,
                        );
                    }
                }
                // If there isn't a type that matches our known input type and the
                // type_check.config.to type, the type check always fails.
                let true_type = intersection(type_, (*type_check).config.to, (*this).module).type_;
                if true_type.base.is_uninhabited() {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                    >::word32_constant_i32(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                            >,
                        0,
                    );
                }
                // The check cannot be replaced. Still, we can refine the source type, so
                // that the lowering could potentially skip null or smi checks.
                let from_type = intersection(type_, (*type_check).config.from, (*this).module).type_;
                let config = WasmTypeCheckConfig {
                    from: from_type,
                    to: (*type_check).config.to,
                    exactness: (*type_check).config.exactness,
                };
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                >::wasm_type_check(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >,
                    GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_v_object(
                        &raw mut (*Self::asm(this)).base_reducer_stack,
                        WasmTypeCheckOp::object(type_check),
                        -1,
                    ),
                    OptionalV::<Map>::from_index(
                        GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_optional_op_index(
                            &raw mut (*Self::asm(this)).base_reducer_stack,
                            WasmTypeCheckOp::rtt(type_check).base,
                            -1,
                        ),
                    ),
                    config,
                );
            }
        }
        V::from_op_index(UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::reduce_input_graph_wasm_type_check(this as *mut UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, op_idx.base, type_check))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_assert_not_null(
        this: *mut Self,
        op_idx: V<Object>,
        assert_not_null: *const AssertNotNullOp,
    ) -> V<Object> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let type_ = WasmGCTypeAnalyzer::get_input_type_or_sentinel_type(&raw const (*this).analyzer, op_idx.base);
            Self::assert_type(this, AssertNotNullOp::object(assert_not_null), &raw const type_);
            if type_.base.is_uninhabited() {
                // We are either already in unreachable code (then this instruction isn't
                // even emitted) or the type analyzer inferred that this instruction will
                // always trap. In either case emitting an unconditional trap to increase
                // the chances of logic errors just leading to wrong behaviors but not
                // resulting in security issues.
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>::wasm_trap_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>, OptionalV::<EagerFrameState>::from_index(GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack, AssertNotNullOp::frame_state(assert_not_null).base, -1)), (*assert_not_null).trap_id);
                return V::from_op_index(OpIndex::invalid());
            }
            if type_.base.is_non_nullable() {
                return GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_v_object(
                    &raw mut (*Self::asm(this)).base_reducer_stack,
                    AssertNotNullOp::object(assert_not_null),
                    -1,
                );
            }
        }
        V::from_op_index(UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::reduce_input_graph_assert_not_null(this as *mut UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, op_idx.base, assert_not_null))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_is_null(
        this: *mut Self,
        op_idx: V<WordWithBits<32>>,
        is_null: *const IsNullOp,
    ) -> V<WordWithBits<32>> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let type_ = WasmGCTypeAnalyzer::get_input_type_or_sentinel_type(&raw const (*this).analyzer, op_idx.base);
            Self::assert_type(this, IsNullOp::object(is_null), &raw const type_);
            if type_.base.is_uninhabited() {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>::unreachable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>);
                return V::from_op_index(OpIndex::invalid());
            }
            if type_.base.is_non_nullable() {
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                >::word32_constant_i32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >,
                    0,
                );
            }
            if !type_.eq(ValueType::new()) && to_null_sentinel(TypeInModule::with_type(type_, (*this).module)).eq(type_)
            {
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                >::word32_constant_i32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >,
                    1,
                );
            }
        }
        V::from_op_index(
            UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::reduce_input_graph_is_null(
                this as *mut UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
                op_idx.base,
                is_null,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_annotation(
        this: *mut Self,
        op_idx: V<Object>,
        type_annotation: *const WasmTypeAnnotationOp,
    ) -> V<Object> {
        Self::assert_type(this, WasmTypeAnnotationOp::value(type_annotation), &raw const (*type_annotation).type_);
        // Remove type annotation operations as they are not needed any more.
        GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_v_object(
            &raw mut (*Self::asm(this)).base_reducer_stack,
            WasmTypeAnnotationOp::value(type_annotation),
            -1,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_get(
        this: *mut Self,
        op_idx: V<Any>,
        struct_get: *const StructGetOp,
    ) -> V<Any> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let type_ = WasmGCTypeAnalyzer::get_input_type_or_sentinel_type(&raw const (*this).analyzer, op_idx.base);
            Self::assert_type(
                this,
                V::<Object>::from_v_wasm_struct_union(StructGetOp::object(struct_get)),
                &raw const type_,
            );
            if type_.base.is_uninhabited() {
                // We are either already in unreachable code (then this instruction isn't
                // even emitted) or the type analyzer inferred that this instruction will
                // always trap. In either case emitting an unconditional trap to increase
                // the chances of logic errors just leading to wrong behaviors but not
                // resulting in security issues.
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>::wasm_trap_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>, OptionalV::<EagerFrameState>::from_index(GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack, StructGetOp::frame_state(struct_get).base, -1)), trap_id::TRAP_NULL_DEREFERENCE);
                return V::from_op_index(OpIndex::invalid());
            }
            // Remove the null check if it is known to be not null.
            if matches!((*struct_get).null_check, CheckForNull::WithNullCheck) && type_.base.is_non_nullable() {
                return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>::struct_get(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>, GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_v_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_gc_typed_optimization_reducer_wasm_load_elimination_reducer_wasm_struct(&raw mut (*Self::asm(this)).base_reducer_stack, StructGetOp::object(struct_get), -1), (*struct_get).type_, (*struct_get).type_index, (*struct_get).field_index, (*struct_get).is_signed, CheckForNull::WithoutNullCheck, (*struct_get).memory_order);
            }
        }
        V::from_op_index(UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::reduce_input_graph_struct_get(this as *mut UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, op_idx.base, struct_get))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_set(
        this: *mut Self,
        op_idx: V<None_>,
        struct_set: *const StructSetOp,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let type_ = WasmGCTypeAnalyzer::get_input_type_or_sentinel_type(&raw const (*this).analyzer, op_idx.base);
            Self::assert_type(
                this,
                V::<Object>::from_v_wasm_struct_union(StructSetOp::object(struct_set)),
                &raw const type_,
            );
            if type_.base.is_uninhabited() {
                // We are either already in unreachable code (then this instruction isn't
                // even emitted) or the type analyzer inferred that this instruction will
                // always trap. In either case emitting an unconditional trap to increase
                // the chances of logic errors just leading to wrong behaviors but not
                // resulting in security issues.
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>::wasm_trap_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>, OptionalV::<EagerFrameState>::from_index(GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack, StructSetOp::frame_state(struct_set).base, -1)), trap_id::TRAP_NULL_DEREFERENCE);
                return V::from_op_index(OpIndex::invalid());
            }
            // Remove the null check if it is known to be not null.
            if matches!((*struct_set).null_check(), CheckForNull::WithNullCheck) && type_.base.is_non_nullable() {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>::struct_set(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>, GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_v_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_gc_typed_optimization_reducer_wasm_load_elimination_reducer_wasm_struct(&raw mut (*Self::asm(this)).base_reducer_stack, StructSetOp::object(struct_set), -1), GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_v_any(&raw mut (*Self::asm(this)).base_reducer_stack, StructSetOp::value(struct_set), -1), (*struct_set).type_, (*struct_set).type_index, (*struct_set).field_index, CheckForNull::WithoutNullCheck, (*struct_set).memory_order, (*struct_set).write_barrier, (*struct_set).kind());
                return V::from_op_index(OpIndex::invalid());
            }
        }
        V::from_op_index(UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::reduce_input_graph_struct_set(this as *mut UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, op_idx.base, struct_set))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_length(
        this: *mut Self,
        op_idx: V<WordWithBits<32>>,
        array_length: *const ArrayLengthOp,
    ) -> V<WordWithBits<32>> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let type_ = WasmGCTypeAnalyzer::get_input_type_or_sentinel_type(&raw const (*this).analyzer, op_idx.base);
            Self::assert_type(
                this,
                V::<Object>::from_v_wasm_array_union(ArrayLengthOp::array(array_length)),
                &raw const type_,
            );
            if type_.base.is_uninhabited() {
                // We are either already in unreachable code (then this instruction isn't
                // even emitted) or the type analyzer inferred that this instruction will
                // always trap. In either case emitting an unconditional trap to increase
                // the chances of logic errors just leading to wrong behaviors but not
                // resulting in security issues.
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>::wasm_trap_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>, OptionalV::<EagerFrameState>::from_index(GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack, ArrayLengthOp::frame_state(array_length).base, -1)), trap_id::TRAP_NULL_DEREFERENCE);
                return V::from_op_index(OpIndex::invalid());
            }
            // Remove the null check if it is known to be not null.
            if matches!((*array_length).null_check, CheckForNull::WithNullCheck) && type_.base.is_non_nullable() {
                return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>::array_length_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>, GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_v_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer_wasm_gc_typed_optimization_reducer_wasm_load_elimination_reducer_wasm_array(&raw mut (*Self::asm(this)).base_reducer_stack, ArrayLengthOp::array(array_length), -1), OptionalV::<EagerFrameState>::from_index(GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack, ArrayLengthOp::frame_state(array_length).base, -1)), CheckForNull::WithoutNullCheck, (*array_length).shared_base);
            }
        }
        V::from_op_index(UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::reduce_input_graph_array_length(this as *mut UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, op_idx.base, array_length))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_any_convert_extern(
        this: *mut Self,
        op_idx: V<Object>,
        any_convert_extern: *const AnyConvertExternOp,
    ) -> V<Object> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let type_ = WasmGCTypeAnalyzer::get_input_type_or_sentinel_type(&raw const (*this).analyzer, op_idx.base);
            Self::assert_type(this, AnyConvertExternOp::object(any_convert_extern), &raw const type_);
            if type_.base.is_uninhabited() {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>::unreachable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>);
                return V::from_op_index(OpIndex::invalid());
            }
            if (*any_convert_extern).is_nullable && type_.base.is_non_nullable() {
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                >::any_convert_extern(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >,
                    GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_v_object(
                        &raw mut (*Self::asm(this)).base_reducer_stack,
                        AnyConvertExternOp::object(any_convert_extern),
                        -1,
                    ),
                    (*any_convert_extern).is_shared,
                    false,
                );
            }
        }
        V::from_op_index(UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::reduce_input_graph_any_convert_extern(this as *mut UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, op_idx.base, any_convert_extern))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_extern_convert_any(
        this: *mut Self,
        op_idx: V<Object>,
        extern_convert_any: *const ExternConvertAnyOp,
    ) -> V<Object> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let type_ = WasmGCTypeAnalyzer::get_input_type_or_sentinel_type(&raw const (*this).analyzer, op_idx.base);
            Self::assert_type(this, ExternConvertAnyOp::object(extern_convert_any), &raw const type_);
            if type_.base.is_uninhabited() {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>::unreachable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>>);
                return V::from_op_index(OpIndex::invalid());
            }
            if (*extern_convert_any).is_nullable && type_.base.is_non_nullable() {
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                >::extern_convert_any(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
                        >,
                    GraphVisitor::<WasmLoadEliminationReducer<Self>>::map_to_new_graph_v_object(
                        &raw mut (*Self::asm(this)).base_reducer_stack,
                        ExternConvertAnyOp::object(extern_convert_any),
                        -1,
                    ),
                    false,
                );
            }
        }
        V::from_op_index(UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::reduce_input_graph_extern_convert_any(this as *mut UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, op_idx.base, extern_convert_any))
    }

    /// TODO(14108): This isn't a type optimization and doesn't fit well into this
    /// reducer.
    #[inline]
    pub unsafe fn reduce_any_convert_extern(
        this: *mut Self,
        object: V<Object>,
        is_shared: StrongAlias<SharedFlagTag, bool>,
        is_nullable: bool,
    ) -> V<Object> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if object.base.valid() {
                let externalize = Operation::try_cast_mut::<
                    ExternConvertAnyOp,
                    { OperationT::<ExternConvertAnyOp>::OPCODE as u8 },
                >(Graph::get_mut(
                    AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::output_graph(Self::asm(this)),
                    object.base,
                )) as *const ExternConvertAnyOp;
                if !externalize.is_null() {
                    // Directly return the object as
                    // any.convert_extern(extern.convert_any(x)) == x.
                    return ExternConvertAnyOp::object(externalize);
                }
            }
        }
        V::from_op_index(
            UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer::reduce_any_convert_extern::<
                V<Object>,
                EmitProjectionReducerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
                (),
                (),
                (),
                (),
                (),
                (),
            >(
                this as *mut UniformReducerAdapterWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
                object,
                is_shared,
                is_nullable,
            ),
        )
    }
}

impl Construct<(), (), (), (), (), ()> for WasmGCTypedOptimizationReducer {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { WasmGCTypedOptimizationReducer::construct(this) }
}

impl Destroy for WasmGCTypedOptimizationReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WasmGCTypedOptimizationReducer::destroy(this) }
}

impl WasmGCTypeAnalyzer {
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            loop_finder = LoopFinder::construct((*this).phase_zone, (*this).graph, EnumSet::<ConfigFlags, i8>::new_2())
        );
        rt::object!(iterator = AnalyzerIterator::construct((*this).phase_zone, (*this).graph, loop_finder));
        while AnalyzerIterator::has_next(iterator) {
            let block = AnalyzerIterator::next(iterator);
            Self::process_block(this, block);
            // Finish snapshot.
            *FixedSidetableMaybeSnapshot::index(&raw mut (*this).block_to_snapshot.base, Block::index(block)) =
                <MaybeSnapshot<ValueType>>::with_snapshot(<SnapshotTable<ValueType>>::seal(
                    &raw mut (*this).types_table.base,
                ));
            // Consider re-processing for loops.
            let last = Operation::try_cast_mut::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>(
                Block::last_operation_ref(block, (*this).graph),
            ) as *const GotoOp;
            if !last.is_null() {
                if Self::is_reachable(this, block)
                    && Block::is_loop((*last).destination)
                    && Block::last_predecessor((*last).destination) as *const Block == block
                {
                    if (*V8_FLAGS.p()).trace_wasm_typer.to_bool() {
                        print_f(
                            c"[b%u] Reprocessing loop header b%u at backedge #%u\n".as_ptr(),
                            rt::va!(
                                Block::index(block).id(),
                                Block::index((*last).destination).id(),
                                Graph::index((*this).graph, Block::last_operation_ref(block, (*this).graph)).id()
                            ),
                        );
                    }
                    let loop_header = (*last).destination as *const Block;
                    // Create a merged snapshot state for the forward- and backedge and
                    // process all operations inside the loop header.
                    Self::process_block(this, loop_header);
                    let old_snapshot = (*FixedSidetableMaybeSnapshot::index(
                        &raw mut (*this).block_to_snapshot.base,
                        Block::index(loop_header),
                    ))
                    .value();
                    let snapshot = <SnapshotTable<ValueType>>::seal(&raw mut (*this).types_table.base);
                    // TODO(14108): The snapshot isn't needed at all, we only care about the
                    // information if two snapshots are equivalent. Unfortunately, currently
                    // this can only be answered by creating a merge snapshot.
                    let needs_revisit = Self::create_merge_snapshot_snapshot_table_snapshot(
                        this,
                        vector_of_initializer_list::<SnapshotTableSnapshot<ValueType>>(initializer_list::<
                            SnapshotTableSnapshot<ValueType>,
                        > {
                            __begin: &[old_snapshot, snapshot] as *const [SnapshotTableSnapshot<ValueType>; 2]
                                as *const SnapshotTableSnapshot<ValueType>,
                            __size: 2,
                        }),
                        vector_of_initializer_list::<bool>(initializer_list::<bool> {
                            __begin: &[true, true] as *const [bool; 2] as *const bool,
                            __size: 2,
                        }),
                    );
                    <SnapshotTable<ValueType>>::seal(&raw mut (*this).types_table.base); // Discard the snapshot.
                    if (*V8_FLAGS.p()).trace_wasm_typer.to_bool() {
                        print_f(
                            c"[b%u] Loop header b%u reprocessed at backedge #%u: %s\n".as_ptr(),
                            rt::va!(
                                Block::index(block).id(),
                                Block::index((*last).destination).id(),
                                Graph::index((*this).graph, Block::last_operation_ref(block, (*this).graph)).id(),
                                if needs_revisit {
                                    c"Scheduling loop body revisitation".as_ptr()
                                } else {
                                    c"No revisit of loop body needed".as_ptr()
                                }
                            ),
                        );
                    }
                    // TODO(14108): This currently encodes a fixed point analysis where the
                    // analysis is finished once the backedge doesn't provide updated type
                    // information any more compared to the previous iteration. This could
                    // be stopped in cases where the backedge only refines types (i.e. only
                    // defines more precise types than the previous iteration).
                    if needs_revisit {
                        *FixedSidetableMaybeSnapshot::index(
                            &raw mut (*this).block_to_snapshot.base,
                            Block::index(loop_header),
                        ) = <MaybeSnapshot<ValueType>>::with_snapshot(snapshot);
                        if Block::index(block).ne(Block::index(loop_header)) {
                            // This will push the successors of the loop header to the iterator
                            // stack, so the loop body will be visited in the next iteration.
                            AnalyzerIterator::mark_loop_for_revisit_skip_header(iterator);
                        } else {
                            // A single-block loop doesn't have any successors which would be
                            // re-evaluated and which might trigger another re-evaluation of the
                            // loop header.
                            // TODO(mliedtke): This is not a great design: We don't just
                            // schedule revisiting the loop header but afterwards we revisit it
                            // once again to evaluate whether we need to revisit it more times,
                            // so for single block loops the revisitation count will always be a
                            // multiple of 2. While this is inefficient, single-block loops are
                            // rare and are either endless loops or need to trigger an exception
                            // (e.g. a wasm trap) to terminate.
                            AnalyzerIterator::mark_loop_for_revisit(iterator);
                        }
                    }
                }
            }
        }
    }

    pub unsafe fn process_block(this: *mut Self, block: *const Block) {
        (*this).current_block = block;
        Self::start_new_snapshot_for(this, block);
        Self::process_operations(this, block);
        (*this).current_block = std::ptr::null::<Block>();
    }

    pub unsafe fn start_new_snapshot_for(this: *mut Self, block: *const Block) {
        (*this).is_first_loop_header_evaluation = false;
        // Reset reachability information. This can be outdated in case of loop
        // revisits. Below the reachability is calculated again and potentially
        // re-added.
        let block_was_previously_reachable = Self::is_reachable(this, block);
        if !block_was_previously_reachable {
            if (*V8_FLAGS.p()).trace_wasm_typer.to_bool() {
                print_f(
                    c"[b%u] Removing unreachable flag as block is re-evaluated\n".as_ptr(),
                    rt::va!(Block::index(block).id()),
                );
            }
        }
        BitVector::remove(&raw mut (*this).block_is_unreachable, Block::index(block).id() as i32);
        // Start new snapshot based on predecessor information.
        if Block::has_predecessors(block) as i32 == 0 {
            // The first block just starts with an empty snapshot.
            <SnapshotTable<ValueType>>::start_new_snapshot_initializer_list::<NoChangeCallback>(
                &raw mut (*this).types_table.base,
                initializer_list::<SnapshotTableSnapshot<ValueType>>::new(),
                &NoChangeCallback { _empty: 0 },
            );
        } else if Block::is_loop(block) {
            let forward_predecessor = Block::neighboring_predecessor(Block::last_predecessor(block)) as *const Block;
            if !Self::is_reachable(this, forward_predecessor) {
                // If a loop isn't reachable through its forward edge, it can't possibly
                // become reachable via the backedge.
                if (*V8_FLAGS.p()).trace_wasm_typer.to_bool() {
                    print_f(
                        c"[b%uu] Loop unreachable as forward predecessor b%u is unreachable\n".as_ptr(),
                        rt::va!(Block::index(block).id(), Block::index(forward_predecessor).id()),
                    );
                }
                BitVector::add(&raw mut (*this).block_is_unreachable, Block::index(block).id() as i32);
            }
            let back_edge_snap = *FixedSidetableMaybeSnapshot::index(
                &raw mut (*this).block_to_snapshot.base,
                Block::index(Block::last_predecessor(block)),
            );
            if back_edge_snap.has_value() && block_was_previously_reachable {
                // The loop was already visited at least once. In this case use the
                // available information from the backedge.
                // Note that we only do this if the loop wasn't marked as unreachable
                // before. This solves an issue where a single block loop would think the
                // backedge is reachable as we just removed the unreachable information
                // above. Once the analyzer hits the backedge, it will re-evaluate if the
                // backedge changes any analysis results and then potentially revisit
                // this loop with forward edge and backedge.
                Self::create_merge_snapshot(this, block);
            } else {
                // The loop wasn't visited yet. There isn't any type information available
                // for the backedge.
                if (*V8_FLAGS.p()).trace_wasm_typer.to_bool() {
                    print_f(
                        c"[b%u%s] First loop header evaluation: Ignoring all backedges on phis\n".as_ptr(),
                        rt::va!(
                            Block::index(block).id(),
                            if !Self::is_reachable(this, (*this).current_block) {
                                c"u".as_ptr()
                            } else {
                                rt::EMPTY.as_ptr()
                            }
                        ),
                    );
                }
                (*this).is_first_loop_header_evaluation = true;
                let forward_edge_snap = (*FixedSidetableMaybeSnapshot::index(
                    &raw mut (*this).block_to_snapshot.base,
                    Block::index(forward_predecessor),
                ))
                .value();
                <SnapshotTable<ValueType>>::start_new_snapshot_snapshot_table_snapshot(
                    &raw mut (*this).types_table.base,
                    forward_edge_snap,
                    &NoChangeCallback { _empty: 0 },
                );
            }
        } else if Block::is_branch_target(block) {
            let predecessor = Block::last_predecessor(block) as *const Block;
            <SnapshotTable<ValueType>>::start_new_snapshot_snapshot_table_snapshot(
                &raw mut (*this).types_table.base,
                (*FixedSidetableMaybeSnapshot::index(
                    &raw mut (*this).block_to_snapshot.base,
                    Block::index(predecessor),
                ))
                .value(),
                &NoChangeCallback { _empty: 0 },
            );
            if !Self::is_reachable(this, predecessor) {
                if (*V8_FLAGS.p()).trace_wasm_typer.to_bool() {
                    print_f(
                        c"[b%uu] Block unreachable as sole predecessor b%u is unreachable\n".as_ptr(),
                        rt::va!(Block::index(block).id(), Block::index(predecessor).id()),
                    );
                }
                BitVector::add(&raw mut (*this).block_is_unreachable, Block::index(block).id() as i32);
            }
            let branch: *const BranchOp = {
                rt::temp!(t, SmallVector<*mut Block, 8>);
                Block::predecessors(t.p(), block);
                Operation::try_cast_mut::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>(
                    Block::last_operation_ref(*<SmallVector<*mut Block, 8>>::index(t.live(), 0), (*this).graph),
                )
            };
            if !branch.is_null() {
                Self::process_branch_on_target(this, branch, block);
            }
        } else {
            Self::create_merge_snapshot(this, block);
        }
    }

    pub unsafe fn process_operations(this: *mut Self, block: *const Block) {
        let range = Graph::operation_indices((*this).graph, block);
        let mut begin = iterator_range::<OpIndexIterator>::begin_2(&raw const range);
        let end = iterator_range::<OpIndexIterator>::end_2(&raw const range);
        while begin.ne(end) {
            let op_idx = begin.deref();
            let op = Graph::get_mut((*this).graph, op_idx);
            match (*op).opcode {
                Opcode::WasmTypeCast => {
                    Self::process_type_cast(this, Operation::cast::<WasmTypeCastOp>(op));
                }
                Opcode::WasmTypeCheck => {
                    Self::process_type_check(this, Operation::cast::<WasmTypeCheckOp>(op));
                }
                Opcode::AssertNotNull => {
                    Self::process_assert_not_null(this, Operation::cast::<AssertNotNullOp>(op));
                }
                Opcode::Null => {
                    Self::process_null(this, Operation::cast::<NullOp>(op));
                }
                Opcode::IsNull => {
                    Self::process_is_null(this, Operation::cast::<IsNullOp>(op));
                }
                Opcode::AnyConvertExtern => {
                    Self::process_any_convert_extern(this, Operation::cast::<AnyConvertExternOp>(op));
                }
                Opcode::ExternConvertAny => {
                    Self::process_extern_convert_any(this, Operation::cast::<ExternConvertAnyOp>(op));
                }
                Opcode::Parameter => {
                    Self::process_parameter(this, Operation::cast::<ParameterOp>(op));
                }
                Opcode::StructGet => {
                    Self::process_struct_get(this, Operation::cast::<StructGetOp>(op));
                }
                Opcode::StructSet => {
                    Self::process_struct_set(this, Operation::cast::<StructSetOp>(op));
                }
                Opcode::StructAtomicRMW => {
                    Self::process_struct_atomic_rmw(this, Operation::cast::<StructAtomicRMWOp>(op));
                }
                Opcode::ArrayGet => {
                    Self::process_array_get(this, Operation::cast::<ArrayGetOp>(op));
                }
                Opcode::ArrayLength => {
                    Self::process_array_length(this, Operation::cast::<ArrayLengthOp>(op));
                }
                Opcode::ArrayAtomicRMW => {
                    Self::process_array_atomic_rmw(this, Operation::cast::<ArrayAtomicRMWOp>(op));
                }
                Opcode::GlobalGet => {
                    Self::process_global_get(this, Operation::cast::<GlobalGetOp>(op));
                }
                Opcode::WasmRefFunc => {
                    Self::process_ref_func(this, Operation::cast::<WasmRefFuncOp>(op));
                }
                Opcode::WasmAllocateArray => {
                    Self::process_allocate_array(this, Operation::cast::<WasmAllocateArrayOp>(op));
                }
                Opcode::WasmAllocateStruct => {
                    Self::process_allocate_struct(this, Operation::cast::<WasmAllocateStructOp>(op));
                }
                Opcode::Phi => {
                    Self::process_phi(this, Operation::cast::<PhiOp>(op));
                }
                Opcode::WasmTypeAnnotation => {
                    Self::process_type_annotation(this, Operation::cast::<WasmTypeAnnotationOp>(op));
                }
                // Handling branch conditions implying special values is handled on the
                // beginning of the successor block.
                _ => {}
            }
            OpIndexIterator::inc(&raw mut begin);
        }
    }

    pub unsafe fn process_type_cast(this: *mut Self, type_cast: *const WasmTypeCastOp) {
        let object = WasmTypeCastOp::object(type_cast);
        let target_type = (*type_cast).config.to;
        let known_input_type =
            Self::refine_type_knowledge(this, object.base, target_type, &raw const (*type_cast).base.base);
        *UnorderedMapValueType::index_move(
            &raw mut (*this).input_type_map.base,
            &mut Graph::index((*this).graph, &raw const (*type_cast).base.base),
        ) = known_input_type;
    }

    pub unsafe fn process_type_check(this: *mut Self, type_check: *const WasmTypeCheckOp) {
        let type_ = Self::get_resolved_type(this, WasmTypeCheckOp::object(type_check).base);
        *UnorderedMapValueType::index_move(
            &raw mut (*this).input_type_map.base,
            &mut Graph::index((*this).graph, &raw const (*type_check).base.base),
        ) = type_;
    }

    pub unsafe fn process_assert_not_null(this: *mut Self, assert_not_null: *const AssertNotNullOp) {
        let object = AssertNotNullOp::object(assert_not_null);
        let new_type = (*assert_not_null).type_.as_non_null();
        let known_input_type =
            Self::refine_type_knowledge(this, object.base, new_type, &raw const (*assert_not_null).base.base);
        *UnorderedMapValueType::index_move(
            &raw mut (*this).input_type_map.base,
            &mut Graph::index((*this).graph, &raw const (*assert_not_null).base.base),
        ) = known_input_type;
    }

    pub unsafe fn process_is_null(this: *mut Self, is_null: *const IsNullOp) {
        *UnorderedMapValueType::index_move(
            &raw mut (*this).input_type_map.base,
            &mut Graph::index((*this).graph, &raw const (*is_null).base.base.base),
        ) = Self::get_resolved_type(this, IsNullOp::object(is_null).base);
    }

    pub unsafe fn process_any_convert_extern(this: *mut Self, op: *const AnyConvertExternOp) {
        let input_type = Self::get_resolved_type(this, AnyConvertExternOp::object(op).base);
        *UnorderedMapValueType::index_move(
            &raw mut (*this).input_type_map.base,
            &mut Graph::index((*this).graph, &raw const (*op).base.base.base),
        ) = input_type;
        if input_type.eq(ValueType::new()) {
            return;
        }
        let result_type: ValueType = if input_type.base.is_uninhabited() {
            WASM_BOTTOM.base.to_value_type()
        } else {
            ValueType::generic(generic_kind::ANY, input_type.base.nullability(), (*op).is_shared)
        };
        Self::refine_type_knowledge(
            this,
            Graph::index((*this).graph, &raw const (*op).base.base.base),
            result_type,
            &raw const (*op).base.base.base,
        );
    }

    pub unsafe fn process_extern_convert_any(this: *mut Self, op: *const ExternConvertAnyOp) {
        let input_type = Self::get_resolved_type(this, ExternConvertAnyOp::object(op).base);
        *UnorderedMapValueType::index_move(
            &raw mut (*this).input_type_map.base,
            &mut Graph::index((*this).graph, &raw const (*op).base.base.base),
        ) = input_type;
        if input_type.eq(ValueType::new()) {
            return;
        }
        let result_type: ValueType = if input_type.base.is_uninhabited() {
            WASM_BOTTOM.base.to_value_type()
        } else {
            ValueType::generic(generic_kind::EXTERN, input_type.base.nullability(), input_type.base.is_shared())
        };
        Self::refine_type_knowledge(
            this,
            Graph::index((*this).graph, &raw const (*op).base.base.base),
            result_type,
            &raw const (*op).base.base.base,
        );
    }

    /// In the JS-to-Wasm inlining pipeline, the entry-point is a JS function, so
    /// `signature` (the Wasm signature of the compiled function) is null.
    /// The ParameterOp nodes represent the outer JS arguments, not the inlined
    /// Wasm function's parameters (which have been replaced by the arguments
    /// passed at the inlined call sites). Therefore, we cannot type the outer JS
    /// parameters using a Wasm signature, and we skip them. Type information
    /// will instead propagate from typed operations inside the inlined Wasm
    /// bodies (like casts, struct.get, etc.).
    pub unsafe fn process_parameter(this: *mut Self, parameter: *const ParameterOp) {
        if (*this).signature.is_null() {
            return;
        }
        if (*parameter).parameter_index != WASM_INSTANCE_DATA_PARAMETER_INDEX {
            Self::refine_type_knowledge(
                this,
                Graph::index((*this).graph, &raw const (*parameter).base.base.base),
                Signature::<ValueType>::get_param(
                    (*this).signature,
                    (*parameter).parameter_index.wrapping_sub(1) as usize,
                ),
                &raw const (*parameter).base.base.base,
            );
        }
    }

    pub unsafe fn process_struct_get(this: *mut Self, struct_get: *const StructGetOp) {
        // struct.get performs a null check.
        let type_ = Self::refine_type_knowledge_not_null(
            this,
            StructGetOp::object(struct_get).base,
            &raw const (*struct_get).base.base,
        );
        *UnorderedMapValueType::index_move(
            &raw mut (*this).input_type_map.base,
            &mut Graph::index((*this).graph, &raw const (*struct_get).base.base),
        ) = type_;
        let new_type: ValueType = if type_.base.is_uninhabited() {
            WASM_BOTTOM.base.to_value_type()
        } else if StructGetOp::is_get_desc(struct_get) {
            // Descriptor load.
            let type_def = WasmModule::type_((*this).module, (*struct_get).type_index);
            // Exactness is only propagated if the actual type of the struct
            // exactly matches the type immediate.
            let mut exactness = type_.base.exactness();
            if type_.base.is_none_or_bottom() {
                // Subsumption dictates that get_desc(none) <: get_desc(exact $s).
                exactness = Exactness::Exact;
            } else if type_.base.has_index()
                && !equivalent_indices(type_.ref_index(), (*struct_get).type_index, (*this).module)
            {
                exactness = Exactness::AnySubtype;
            }
            ValueType::ref_(WasmModule::heap_type((*this).module, (*type_def).descriptor)).as_exact(exactness)
        } else {
            // Regular field load.
            StructType::field((*struct_get).type_, (*struct_get).field_index as u32).unpacked()
        };
        Self::refine_type_knowledge(
            this,
            Graph::index((*this).graph, &raw const (*struct_get).base.base),
            new_type,
            &raw const (*struct_get).base.base,
        );
    }

    pub unsafe fn process_struct_set(this: *mut Self, struct_set: *const StructSetOp) {
        // struct.set performs a null check.
        let type_ = Self::refine_type_knowledge_not_null(
            this,
            StructSetOp::object(struct_set).base,
            &raw const (*struct_set).base.base,
        );
        *UnorderedMapValueType::index_move(
            &raw mut (*this).input_type_map.base,
            &mut Graph::index((*this).graph, &raw const (*struct_set).base.base),
        ) = type_;
    }

    pub unsafe fn process_struct_atomic_rmw(this: *mut Self, struct_atomic_rmw: *const StructAtomicRMWOp) {
        // Struct atomic-rmw operations perform a null check.
        let type_ = Self::refine_type_knowledge_not_null(
            this,
            StructAtomicRMWOp::object(struct_atomic_rmw).base,
            &raw const (*struct_atomic_rmw).base.base,
        );
        *UnorderedMapValueType::index_move(
            &raw mut (*this).input_type_map.base,
            &mut Graph::index((*this).graph, &raw const (*struct_atomic_rmw).base.base),
        ) = type_;
        let new_type: ValueType = if type_.base.is_uninhabited() {
            WASM_BOTTOM.base.to_value_type()
        } else {
            StructType::field((*struct_atomic_rmw).type_, (*struct_atomic_rmw).field_index as u32).unpacked()
        };
        Self::refine_type_knowledge(
            this,
            Graph::index((*this).graph, &raw const (*struct_atomic_rmw).base.base),
            new_type,
            &raw const (*struct_atomic_rmw).base.base,
        );
    }

    pub unsafe fn process_array_get(this: *mut Self, array_get: *const ArrayGetOp) {
        // array.get traps on null. (Typically already on the array length access
        // needed for the bounds check.)
        Self::refine_type_knowledge_not_null(
            this,
            ArrayGetOp::array(array_get).base,
            &raw const (*array_get).base.base.base,
        );
        // The result type is at least the static array element type.
        Self::refine_type_knowledge(
            this,
            Graph::index((*this).graph, &raw const (*array_get).base.base.base),
            (*(*array_get).array_type).element_type().unpacked(),
            &raw const (*array_get).base.base.base,
        );
    }

    pub unsafe fn process_array_length(this: *mut Self, array_length: *const ArrayLengthOp) {
        // array.len performs a null check.
        let type_ = Self::refine_type_knowledge_not_null(
            this,
            ArrayLengthOp::array(array_length).base,
            &raw const (*array_length).base.base,
        );
        *UnorderedMapValueType::index_move(
            &raw mut (*this).input_type_map.base,
            &mut Graph::index((*this).graph, &raw const (*array_length).base.base),
        ) = type_;
    }

    pub unsafe fn process_array_atomic_rmw(this: *mut Self, array_atomic_rmw: *const ArrayAtomicRMWOp) {
        // Array atomic-rmw operations trap on null. (Typically already on the array
        // length access needed for the bounds check.)
        Self::refine_type_knowledge_not_null(
            this,
            ArrayAtomicRMWOp::array(array_atomic_rmw).base,
            &raw const (*array_atomic_rmw).base.base,
        );
        // The result type is at least the static array element type.
        Self::refine_type_knowledge(
            this,
            Graph::index((*this).graph, &raw const (*array_atomic_rmw).base.base),
            (*array_atomic_rmw).element_type.unpacked(),
            &raw const (*array_atomic_rmw).base.base,
        );
    }

    pub unsafe fn process_global_get(this: *mut Self, global_get: *const GlobalGetOp) {
        Self::refine_type_knowledge(
            this,
            Graph::index((*this).graph, &raw const (*global_get).base.base.base),
            (*(*global_get).global).type_,
            &raw const (*global_get).base.base.base,
        );
    }

    pub unsafe fn process_ref_func(this: *mut Self, ref_func: *const WasmRefFuncOp) {
        let sig_index = (*VectorWasmFunction::index_const(
            &raw const (*(*this).module).functions,
            (*ref_func).function_index as usize,
        ))
        .sig_index;
        let mut type_ = ValueType::ref_(WasmModule::heap_type((*this).module, sig_index));
        if (*ref_func).function_index >= (*(*this).module).num_imported_functions
            || (*VectorWasmFunction::index_const(
                &raw const (*(*this).module).functions,
                (*ref_func).function_index as usize,
            ))
            .exact
        {
            type_ = type_.as_exact(Exactness::Exact);
        }
        Self::refine_type_knowledge(
            this,
            Graph::index((*this).graph, &raw const (*ref_func).base.base.base),
            type_,
            &raw const (*ref_func).base.base.base,
        );
    }

    pub unsafe fn process_allocate_array(this: *mut Self, allocate_array: *const WasmAllocateArrayOp) {
        let type_index = (*Operation::cast::<RttCanonOp>(Graph::get_mut(
            (*this).graph,
            WasmAllocateArrayOp::rtt(allocate_array).base,
        )))
        .type_index;
        Self::refine_type_knowledge(
            this,
            Graph::index((*this).graph, &raw const (*allocate_array).base.base.base),
            ValueType::ref_(WasmModule::heap_type((*this).module, type_index)).as_exact(Exactness::Exact),
            &raw const (*allocate_array).base.base.base,
        );
    }

    pub unsafe fn process_allocate_struct(this: *mut Self, allocate_struct: *const WasmAllocateStructOp) {
        Self::refine_type_knowledge(
            this,
            Graph::index((*this).graph, &raw const (*allocate_struct).base.base.base),
            ValueType::ref_module_type_index(
                (*allocate_struct).type_index,
                StructTypeBase::is_shared((*allocate_struct).struct_type as *const StructTypeBase),
                RefTypeKind::Struct,
            )
            .as_exact(Exactness::Exact),
            &raw const (*allocate_struct).base.base.base,
        );
    }

    pub unsafe fn get_type_for_phi_input(this: *mut Self, phi: *const PhiOp, input_index: i32) -> ValueType {
        SparseOpIndexSnapshotTable::<ValueType>::get_predecessor_value(
            &raw mut (*this).types_table,
            Self::resolve_aliases(
                this,
                OperationT::<PhiOp>::input_const_usize_2(phi as *const OperationT<PhiOp>, input_index as usize).base,
            ),
            input_index,
        )
    }

    pub unsafe fn process_phi(this: *mut Self, phi: *const PhiOp) {
        // The result type of a phi is the union of all its input types.
        // If any of the inputs is the default value ValueType(), there isn't any type
        // knowledge inferrable.
        if (*this).is_first_loop_header_evaluation {
            // We don't know anything about the backedge yet, so we only use the
            // forward edge. We will revisit the loop header again once the block with
            // the back edge is evaluated.
            Self::refine_type_knowledge(
                this,
                Graph::index((*this).graph, &raw const (*phi).base.base),
                Self::get_resolved_type(
                    this,
                    OperationT::<PhiOp>::input_const_usize_2(phi as *const OperationT<PhiOp>, 0).base,
                ),
                &raw const (*phi).base.base,
            );
            return;
        }
        let mut union_type = Self::get_type_for_phi_input(this, phi, 0);
        if union_type.eq(ValueType::new()) {
            return;
        }
        for i in 1..(*phi).base.base.input_count as i32 {
            let input_type = Self::get_type_for_phi_input(this, phi, i);
            if input_type.eq(ValueType::new()) {
                return;
            }
            // <bottom> types have to be skipped as an unreachable predecessor doesn't
            // change our type knowledge.
            // TODO(mliedtke): Ideally, we'd skip unreachable predecessors here
            // completely, as we might loosen the known type due to an unreachable
            // predecessor.
            if input_type.base.is_uninhabited() {
                continue;
            }
            if union_type.base.is_uninhabited() {
                union_type = input_type;
            } else {
                union_type = union_(union_type, input_type, (*this).module).type_;
            }
        }
        Self::refine_type_knowledge(
            this,
            Graph::index((*this).graph, &raw const (*phi).base.base),
            union_type,
            &raw const (*phi).base.base,
        );
        if (*V8_FLAGS.p()).trace_wasm_typer.to_bool() {
            for i in 0..(*phi).base.base.input_count as i32 {
                let input = OperationT::<PhiOp>::input_const_usize_2(phi as *const OperationT<PhiOp>, i as usize).base;
                let type_ = Self::get_type_for_phi_input(this, phi, i);
                if (*V8_FLAGS.p()).trace_wasm_typer.to_bool() {
                    {
                        rt::temp!(t, basic_string<i8>);
                        print_f(
                            c"- phi input %d: #%u(%s) -> %s\n".as_ptr(),
                            rt::va!(
                                i,
                                input.id(),
                                opcode_name((*Graph::get_mut((*this).graph, input)).opcode),
                                <basic_string<i8>>::c_str({
                                    ValueTypeBase::name(t.p(), &raw const type_.base);
                                    t.live()
                                })
                            ),
                        );
                    }
                }
            }
        }
    }

    pub unsafe fn process_type_annotation(this: *mut Self, type_annotation: *const WasmTypeAnnotationOp) {
        Self::refine_type_knowledge(
            this,
            WasmTypeAnnotationOp::value(type_annotation).base,
            (*type_annotation).type_,
            &raw const (*type_annotation).base.base.base,
        );
    }

    pub unsafe fn process_branch_on_target(this: *mut Self, branch: *const BranchOp, target: *const Block) {
        let condition = Graph::get_mut((*this).graph, BranchOp::condition(branch).base) as *const Operation;
        match (*condition).opcode {
            Opcode::WasmTypeCheck => {
                let check = Operation::cast_const::<WasmTypeCheckOp>(condition);
                if (*branch).if_true as *const Block == target {
                    // It is known from now on that the type is at least the checked one.
                    Self::refine_type_knowledge(
                        this,
                        WasmTypeCheckOp::object(check).base,
                        (*check).config.to,
                        &raw const (*branch).base.base.base,
                    );
                } else {
                    let mut type_ = Self::get_resolved_type(this, WasmTypeCheckOp::object(check).base);
                    // When checking for a particular custom descriptor, static types
                    // cannot predict the outcome.
                    if is_subtype_of_value_type(type_, (*check).config.to, (*this).module)
                        && !is_cast_to_custom_descriptor((*this).module, (*check).config)
                    {
                        // The type check always succeeds, the target is impossible to be
                        // reached.
                        BitVector::add(&raw mut (*this).block_is_unreachable, Block::index(target).id() as i32);
                        if (*V8_FLAGS.p()).trace_wasm_typer.to_bool() {
                            print_f(
                                c"[b%uu] Block unreachable as #%u(%s) used in #%u(%s) is always true\n".as_ptr(),
                                rt::va!(
                                    Block::index(target).id(),
                                    BranchOp::condition(branch).base.id(),
                                    opcode_name((*condition).opcode),
                                    Graph::index((*this).graph, &raw const (*branch).base.base.base).id(),
                                    opcode_name(OperationT::<BranchOp>::OPCODE)
                                ),
                            );
                        }
                        Self::refine_type_knowledge(
                            this,
                            WasmTypeCheckOp::object(check).base,
                            WASM_BOTTOM.base.to_value_type(),
                            &raw const (*branch).base.base.base,
                        );
                        return;
                    }
                    if !type_.eq(ValueType::new()) && !type_.base.is_uninhabited() {
                        if (*check).config.to.base.is_nullable() {
                            type_ = type_.as_non_null();
                        }
                        if (*check).config.to.base.can_be_i31() {
                            type_ = type_.as_non_i31();
                        }
                        if !is_cast_to_custom_descriptor((*this).module, (*check).config)
                            && is_heap_subtype_of(
                                type_.as_non_i31().heap_type(),
                                (*check).config.to.heap_type(),
                                (*this).module,
                            )
                        {
                            type_ = to_null_sentinel(TypeInModule::with_type(type_, (*this).module))
                                .as_nullable(type_.base.nullability())
                                .as_can_be_i31(type_.base.can_be_i31());
                        }
                        Self::refine_type_knowledge(
                            this,
                            WasmTypeCheckOp::object(check).base,
                            type_,
                            &raw const (*branch).base.base.base,
                        );
                    }
                }
            }
            Opcode::IsNull => {
                let is_null = Operation::cast_const::<IsNullOp>(condition);
                if (*branch).if_true as *const Block == target {
                    if Self::get_resolved_type(this, IsNullOp::object(is_null).base).base.is_non_nullable() {
                        // The target is impossible to be reached.
                        BitVector::add(&raw mut (*this).block_is_unreachable, Block::index(target).id() as i32);
                        if (*V8_FLAGS.p()).trace_wasm_typer.to_bool() {
                            print_f(
                                c"[b%uu] Block unreachable as #%u(%s) used in #%u(%s) is always false\n".as_ptr(),
                                rt::va!(
                                    Block::index(target).id(),
                                    BranchOp::condition(branch).base.id(),
                                    opcode_name((*condition).opcode),
                                    Graph::index((*this).graph, &raw const (*branch).base.base.base).id(),
                                    opcode_name(OperationT::<BranchOp>::OPCODE)
                                ),
                            );
                        }
                        Self::refine_type_knowledge(
                            this,
                            IsNullOp::object(is_null).base,
                            WASM_BOTTOM.base.to_value_type(),
                            &raw const (*branch).base.base.base,
                        );
                        return;
                    }
                    Self::refine_type_knowledge(
                        this,
                        IsNullOp::object(is_null).base,
                        to_null_sentinel(TypeInModule::with_type((*is_null).type_, (*this).module)),
                        &raw const (*branch).base.base.base,
                    );
                } else {
                    Self::refine_type_knowledge(
                        this,
                        IsNullOp::object(is_null).base,
                        (*is_null).type_.as_non_null(),
                        &raw const (*branch).base.base.base,
                    );
                }
            }
            _ => {}
        }
    }

    pub unsafe fn process_null(this: *mut Self, null: *const NullOp) {
        let null_type = to_null_sentinel(TypeInModule::with_type((*null).type_, (*this).module));
        Self::refine_type_knowledge(
            this,
            Graph::index((*this).graph, &raw const (*null).base.base.base),
            null_type,
            &raw const (*null).base.base.base,
        );
    }

    pub unsafe fn create_merge_snapshot(this: *mut Self, block: *const Block) {
        rt::object!(snapshots = SmallVectorSnapshotTableSnapshot8::construct_3());
        // Unreachable predecessors should be ignored when merging but we can't remove
        // them from the predecessors as that would mess up the phi inputs. Therefore
        // the reachability of the predecessors is passed as a separate list.
        rt::object!(SmallVector<bool, 8>, reachable = <SmallVector<bool, 8>>::construct_3());
        let mut all_predecessors_unreachable = true;
        {
            let range = Block::predecessors_iterable(block);
            let mut begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let predecessor = begin.deref();
                SmallVectorSnapshotTableSnapshot8::push_back(
                    snapshots,
                    (*FixedSidetableMaybeSnapshot::index(
                        &raw mut (*this).block_to_snapshot.base,
                        Block::index(predecessor),
                    ))
                    .value(),
                );
                let predecessor_reachable = Self::is_reachable(this, predecessor);
                <SmallVector<bool, 8>>::push_back_2(reachable, predecessor_reachable);
                all_predecessors_unreachable &= !predecessor_reachable;
                PredecessorIterator::inc(&raw mut begin);
            }
        }
        if all_predecessors_unreachable {
            if (*V8_FLAGS.p()).trace_wasm_typer.to_bool() {
                print_f(
                    c"[b%u] Block unreachable as all predecessors are unreachable\n".as_ptr(),
                    rt::va!(Block::index(block).id()),
                );
            }
            BitVector::add(&raw mut (*this).block_is_unreachable, Block::index(block).id() as i32);
        } else if (*V8_FLAGS.p()).trace_wasm_typer.to_bool() {
            rt::object!(str_ = basic_stringstream::construct());
            let mut i: usize = 0;
            let range = Block::predecessors_iterable(block);
            let mut begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let predecessor = begin.deref();
                if i != 0 {
                    print_str(
                        (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c", ".as_ptr(),
                    );
                }
                print_str(
                    basic_ostream::shl_u32(
                        print_i8(
                            (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            b'b' as i8,
                        ),
                        Block::index(predecessor).id(),
                    ),
                    if *<SmallVector<bool, 8>>::index(reachable, i) { rt::EMPTY.as_ptr() } else { c"u".as_ptr() },
                );
                i = i.wrapping_add(1);
                PredecessorIterator::inc(&raw mut begin);
            }
            if (*V8_FLAGS.p()).trace_wasm_typer.to_bool() {
                {
                    rt::temp!(t, basic_string<i8>);
                    print_f(
                        c"[b%u] Predecessors reachability: %s\n".as_ptr(),
                        rt::va!(
                            Block::index(block).id(),
                            <basic_string<i8>>::c_str({
                                basic_stringstream::str(t.p(), str_);
                                t.live()
                            })
                        ),
                    );
                }
            }
        }
        // The predecessor snapshots need to be reversed to restore the "original"
        // order of predecessors. (This is used to map phi inputs to their
        // corresponding predecessor.)
        reverse::<*mut SnapshotTableSnapshot<ValueType>, 0>(
            SmallVectorSnapshotTableSnapshot8::begin(snapshots),
            SmallVectorSnapshotTableSnapshot8::end(snapshots),
        );
        reverse::<*mut bool, 0>(<SmallVector<bool, 8>>::begin(reachable), <SmallVector<bool, 8>>::end(reachable));
        Self::create_merge_snapshot_snapshot_table_snapshot(
            this,
            vector_of::<SmallVectorSnapshotTableSnapshot8, SnapshotTableSnapshot<ValueType>>(snapshots)
                .to_snapshot_table_snapshot_vector(),
            vector_of::<SmallVector<bool, 8>, bool>(reachable).to_bool_vector(),
        );
    }

    pub unsafe fn create_merge_snapshot_snapshot_table_snapshot(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<ValueType>>,
        reachable: ConstVector<bool>,
    ) -> bool {
        // The merging logic is also used to evaluate if two snapshots are
        // "identical", i.e. the known types for all operations are the same.
        let mut types_are_equivalent = true;
        <SnapshotTable<ValueType>>::start_new_snapshot_with_change_callback::<
            CreateMergeSnapshotClosure,
            NoChangeCallback,
            (),
        >(
            &raw mut (*this).types_table.base,
            predecessors,
            &CreateMergeSnapshotClosure { this_: this, types_are_equivalent: &raw mut types_are_equivalent, reachable },
            &NoChangeCallback { _empty: 0 },
        );
        !types_are_equivalent
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateMergeSnapshotClosure {
    pub this_: *mut WasmGCTypeAnalyzer,
    pub types_are_equivalent: *mut bool,
    pub reachable: ConstVector<bool>,
}

impl CreateMergeSnapshotClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: SnapshotTableKey<ValueType, NoKeyData>,
        predecessors: ConstVector<ValueType>,
    ) -> ValueType {
        let mut i: usize = 0;
        // Initialize the type based on the first reachable predecessor.
        let mut first = WASM_BOTTOM.base.to_value_type();
        while i < (*this).reachable.size() {
            // Uninhabitated types can only occur in unreachable code e.g. as a
            // result of an always failing cast. Still reachability tracking might
            // in some cases miss that a block becomes unreachable, so we still
            // check for uninhabited in the if below.
            if *(*this).reachable.index(i) && !(*predecessors.index(i)).base.is_uninhabited() {
                first = *predecessors.index(i);
                i += 1;
                break;
            }
            i = i.wrapping_add(1);
        }
        let mut res = first;
        while i < (*this).reachable.size() {
            'next: {
                if !*(*this).reachable.index(i) {
                    // Skip unreachable predecessors.
                    break 'next;
                }
                let type_ = *predecessors.index(i);
                // Uninhabitated types can only occur in unreachable code e.g. as a
                // result of an always failing cast. Still reachability tracking might
                // in some cases miss that a block becomes unreachable, so we still
                // check for uninhabited in the if below.
                if type_.base.is_uninhabited() {
                    break 'next;
                }
                *(*this).types_are_equivalent &= first.eq(type_);
                if res.eq(ValueType::new()) || type_.eq(ValueType::new()) {
                    res = ValueType::new();
                } else {
                    res = union_(res, type_, (*(*this).this_).module).type_;
                }
            }
            i += 1;
        }
        res
    }
}

impl Call_2<ValueType, ()> for CreateMergeSnapshotClosure {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        p1: SnapshotTableKey<ValueType, NoKeyData>,
        predecessors: ConstVector<ValueType>,
    ) -> ValueType {
        CreateMergeSnapshotClosure::call(this, p1, predecessors)
    }
}

impl WasmGCTypeAnalyzer {
    /// Updates the knowledge in the side table about the type of {object},
    /// returning the previous known type. Returns bottom if the refined type is
    /// uninhabited. In this case the operation shall always trap.
    pub unsafe fn refine_type_knowledge(
        this: *mut Self,
        mut object: OpIndex,
        new_type: ValueType,
        op: *const Operation,
    ) -> ValueType {
        object = Self::resolve_aliases(this, object);
        let previous_value = SparseOpIndexSnapshotTable::<ValueType>::get(&raw const (*this).types_table, object);
        let intersection_type: ValueType = if previous_value.eq(ValueType::new()) {
            new_type
        } else {
            intersection(previous_value, new_type, (*this).module).type_
        };
        if intersection_type.eq(previous_value) {
            return previous_value;
        }
        if (*V8_FLAGS.p()).trace_wasm_typer.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                print_f(
                    c"[b%u%s] #%u(%s): Refine type for object #%u(%s) -> %s%s\n".as_ptr(),
                    rt::va!(
                        Block::index((*this).current_block).id(),
                        if !Self::is_reachable(this, (*this).current_block) {
                            c"u".as_ptr()
                        } else {
                            rt::EMPTY.as_ptr()
                        },
                        Graph::index((*this).graph, op).id(),
                        opcode_name((*op).opcode),
                        object.id(),
                        opcode_name((*Graph::get_mut((*this).graph, object)).opcode),
                        <basic_string<i8>>::c_str({
                            ValueTypeBase::name(t.p(), &raw const intersection_type.base);
                            t.live()
                        }),
                        if intersection_type.base.is_uninhabited() {
                            c" (unreachable!)".as_ptr()
                        } else {
                            rt::EMPTY.as_ptr()
                        }
                    ),
                );
            }
        }
        SparseOpIndexSnapshotTable::<ValueType>::set(&raw mut (*this).types_table, object, intersection_type);
        if intersection_type.base.is_uninhabited() {
            // After this instruction all other instructions in the current block are
            // unreachable.
            BitVector::add(&raw mut (*this).block_is_unreachable, Block::index((*this).current_block).id() as i32);
            // Return bottom to indicate that the operation `op` shall always trap.
            return WASM_BOTTOM.base.to_value_type();
        }
        previous_value
    }

    /// Updates the knowledge in the side table to be a non-nullable type for
    /// {object}, returning the previous known type. Returns bottom if the refined
    /// type is uninhabited. In this case the operation shall always trap.
    pub unsafe fn refine_type_knowledge_not_null(
        this: *mut Self,
        mut object: OpIndex,
        op: *const Operation,
    ) -> ValueType {
        object = Self::resolve_aliases(this, object);
        let previous_value = SparseOpIndexSnapshotTable::<ValueType>::get(&raw const (*this).types_table, object);
        if previous_value.base.is_non_nullable() {
            return previous_value;
        }
        let not_null_type = previous_value.as_non_null();
        if (*V8_FLAGS.p()).trace_wasm_typer.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                print_f(
                    c"[b%u%s] #%u(%s): Refine type for object #%u(%s) -> %s%s\n".as_ptr(),
                    rt::va!(
                        Block::index((*this).current_block).id(),
                        if !Self::is_reachable(this, (*this).current_block) {
                            c"u".as_ptr()
                        } else {
                            rt::EMPTY.as_ptr()
                        },
                        Graph::index((*this).graph, op).id(),
                        opcode_name((*op).opcode),
                        object.id(),
                        opcode_name((*Graph::get_mut((*this).graph, object)).opcode),
                        <basic_string<i8>>::c_str({
                            ValueTypeBase::name(t.p(), &raw const not_null_type.base);
                            t.live()
                        }),
                        if not_null_type.base.is_uninhabited() {
                            c" (unreachable!)".as_ptr()
                        } else {
                            rt::EMPTY.as_ptr()
                        }
                    ),
                );
            }
        }
        SparseOpIndexSnapshotTable::<ValueType>::set(&raw mut (*this).types_table, object, not_null_type);
        if not_null_type.base.is_uninhabited() {
            // After this instruction all other instructions in the current block are
            // unreachable.
            BitVector::add(&raw mut (*this).block_is_unreachable, Block::index((*this).current_block).id() as i32);
            // Return bottom to indicate that the operation `op` shall always trap.
            return WASM_BOTTOM.base.to_value_type();
        }
        previous_value
    }

    pub unsafe fn resolve_aliases(this: *const Self, mut object: OpIndex) -> OpIndex {
        loop {
            let op = Graph::get_mut((*this).graph, object) as *const Operation;
            match (*op).opcode {
                Opcode::WasmTypeCast => {
                    object = WasmTypeCastOp::object(Operation::cast_const::<WasmTypeCastOp>(op)).base;
                }
                Opcode::AssertNotNull => {
                    object = AssertNotNullOp::object(Operation::cast_const::<AssertNotNullOp>(op)).base;
                }
                Opcode::WasmTypeAnnotation => {
                    object = WasmTypeAnnotationOp::value(Operation::cast_const::<WasmTypeAnnotationOp>(op)).base;
                }
                _ => return object,
            }
        }
    }

    /// Returns the reachability status of a block. For any predecessor, this marks
    /// whether the *end* of the block is reachable, for the current block it marks
    /// whether the current instruction is reachable. (For successors the
    /// reachability is unknown.)
    pub unsafe fn is_reachable(this: *const Self, block: *const Block) -> bool {
        !BitVector::contains(&raw const (*this).block_is_unreachable, Block::index(block).id() as i32)
    }

    pub unsafe fn get_resolved_type(this: *const Self, object: OpIndex) -> ValueType {
        SparseOpIndexSnapshotTable::<ValueType>::get(
            &raw const (*this).types_table,
            Self::resolve_aliases(this, object),
        )
    }
}
