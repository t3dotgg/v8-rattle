// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-gc-typed-optimization-reducer.cc, src/compiler/turboshaft/wasm-gc-typed-optimization-reducer.h

use crate::lib::algorithm::reverse;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ostream::{print_i8, print_str};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::unordered_map::UnorderedMapValueType;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::check;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::template_meta_programming::list::List1ReducerBase;
use crate::src::base::vector::{Vector, vector_of, vector_of_initializer_list};
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::trap_id;
use crate::src::compiler::turboshaft::analyzer_iterator::AnalyzerIterator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
    AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer, ConditionWithHint,
    ControlFlowHelperIfStateWasmLoadEliminationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{Any, ConstOrV, None_, OpIndex, OptionalV, V, Word32};
use crate::src::compiler::turboshaft::loop_finder::{ConfigFlags, LoopFinder};
use crate::src::compiler::turboshaft::operations::{
    AnyConvertExternOp, ArrayAtomicRMWOp, ArrayGetOp, ArrayLengthOp, AssertNotNullOp, BranchOp, ExternConvertAnyOp,
    GlobalGetOp, GotoOp, IsNullOp, LoadOpKind, NullOp, Opcode, Operation, OperationT, ParameterOp, PhiOp, RttCanonOp,
    StructAtomicRMWOp, StructGetOp, StructSetOp, WasmAllocateArrayOp, WasmAllocateStructOp, WasmRefFuncOp,
    WasmTypeAnnotationOp, WasmTypeCastOp, WasmTypeCheckOp, opcode_name,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::sidetable::FixedBlockSidetable;
use crate::src::compiler::turboshaft::snapshot_table::{
    MaybeSnapshot, NoChangeCallback, NoKeyData, SnapshotTableKey, SnapshotTableSnapshot,
};
use crate::src::compiler::turboshaft::snapshot_table_opindex::SparseOpIndexSnapshotTable;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::should_skip_optimization_step;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;
use crate::src::compiler::wasm_compiler_definitions::{
    CheckForNull, SubtypeCheckExactness, WasmTypeCheckConfig, get_exactness,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::utils::printf;
use crate::src::wasm::value_type::{Exactness, Nullability, RefTypeKind, ValueType, WASM_BOTTOM, generic_kind};
use crate::src::wasm::wasm_linkage::WASM_INSTANCE_DATA_PARAMETER_INDEX;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::wasm::wasm_subtyping::{
    TypeInModule, equivalent_indices, heap_types_unrelated, intersection, is_heap_subtype_of, is_same_type_hierarchy,
    is_subtype_of_value_type, to_null_sentinel, to_top_type, union_,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneUnorderedMapValueType;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::compiler::turboshaft::graph::BlockKind, src::compiler::turboshaft::phase::TurboshaftPipelineKind};

#[inline]
pub unsafe fn is_cast_to_custom_descriptor(module: Ptr<WasmModule>, config: WasmTypeCheckConfig) -> bool {
    config.to.has_index()
        && module.type_(config.to.ref_index()).has_descriptor()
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
    pub data: Ptr<PipelineData>,
    pub graph: Ptr<Graph>,
    pub phase_zone: Ptr<Zone>,
    pub module: Ptr<WasmModule>,
    pub signature: Ptr<FunctionSig>,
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
    pub current_block: Ptr<Block>,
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
    pub unsafe fn destroy(&self) {
        self.input_type_map.destroy();
        self.types_table.destroy::<42, 42>();
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        data: Ptr<PipelineData>,
        graph: Ptr<Graph>,
        zone: Ptr<Zone>,
        signature: Ptr<FunctionSig>,
    ) {
        self.m().data = data;
        self.m().graph = graph;
        self.m().phase_zone = zone;
        self.m().module = self.data.wasm_module();
        self.m().signature = signature;
        self.types_table.construct(self.phase_zone);
        self.m().block_to_snapshot =
            FixedBlockSidetable::<MaybeSnapshot<ValueType>>::new(self.graph.block_count() as usize, self.phase_zone);
        self.block_is_unreachable.construct_with_length(self.graph.block_count() as i32, self.phase_zone);
        self.m().current_block = Ptr::null();
        self.input_type_map.construct(self.phase_zone, 0);
        self.m().is_first_loop_header_evaluation = false;
        // If we ever want to run this analyzer for Wasm wrappers, we'll need
        // to make it handle their {CanonicalSig} signatures.
        // DCHECK(signature || v8_flags.wasm_in_js_inlining_opt);
    }

    /// Returns the input type for the operation or bottom if the operation shall
    /// always trap.
    #[inline]
    pub unsafe fn get_input_type_or_sentinel_type(&self, op: OpIndex) -> ValueType {
        let iter = UnorderedMapValueType::find_2(&self.input_type_map, op.p());
        // DCHECK_NE(iter, input_type_map.end());
        iter.second
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTypedOptimizationReducer {
    pub base: EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>,
    pub graph: Ptr<Graph>,
    pub module: Ptr<WasmModule>,
    pub analyzer: WasmGCTypeAnalyzer,
    pub instance_data: OptionalV<WasmTrustedInstanceData>,
}

rt::derives!(WasmGCTypedOptimizationReducer, base: EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>);

impl WasmGCTypedOptimizationReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>::construct(self);
        self.m().graph = self.asm().modifiable_input_graph();
        self.m().module = self.asm().data().wasm_module();
        self.analyzer.construct(
            self.asm().data(),
            self.graph,
            self.asm().phase_zone(),
            self.asm().data().wasm_module_sig(),
        );
        self.m().instance_data = OptionalV::<WasmTrustedInstanceData>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.analyzer.destroy();
        EmitProjectionReducer::<AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>::destroy(
            self,
        );
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn analyze(&self) { self.analyzer.run(); }

    #[inline]
    pub unsafe fn bind(&self, new_block: Ptr<Block>) {
        if V8_FLAGS.wasm_assert_types.to_value() && self.asm().output_graph().block_count() == 1 {
            // We are just starting the first block. The instance data parameter is
            // needed for loading the RTT types for the type assertions. All
            // parameters need to be emitted in the beginning of the first block.
            self.m().instance_data = OptionalV::from_v(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                )
                .wasm_instance_data(),
            );
        }
    }

    #[inline]
    pub unsafe fn assert_type(&self, object_in_old_graph: V<Object>, type_: Ptr<ValueType>) {
        if !V8_FLAGS.wasm_assert_types.to_value() || (*type_).eq(ValueType::new()) {
            return;
        }
        if *type_.is_shared().to_ref() {
            // TODO(mliedtke): Extend this for shared types.
            return;
        }
        if WASM_BOTTOM.eq(*type_) {
            // The analyzer uses WASM_BOTTOM as a sentinel to mark "this operation
            // shall always trap" Therefore, WASM_BOTTOM may indicate that the type is
            // only bottom *after* the operation.
            return;
        }
        // If the type is uninhabited, then simply reaching this code path is a
        // type confusion.
        if type_.is_uninhabited() {
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
            )
            .call_wasm_builtin(NoArguments { _empty: 0 });
            // Don't mark it as __ Unreachable() as that would require the caller to
            // handle the special case of reducing into unreachable code.
            return;
        }
        if type_.is_string_view() || (type_.is_ref() && matches!(type_.ref_type_kind(), RefTypeKind::Cont)) {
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
        if type_.has_index() {
            let rtts = V::<FixedArray>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                )
                .load(
                    self.instance_data.value().base,
                    LoadOpKind::tagged_base().immutable(),
                    MemoryRepresentation::tagged_pointer(),
                    WasmTrustedInstanceData::MANAGED_OBJECT_MAPS_OFFSET as i32,
                ),
            );
            rtt = OptionalV::from_v(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                )
                .rtt_canon(rtts, type_.ref_index()),
            );
        }
        let object = rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>)
            .map_to_new_graph_v::<false, _, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(
            object_in_old_graph,
            -1,
        );
        if type_.as_nullable(Nullability::Nullable).eq(top_type) {
            // Only check for null (the lowering doesn't support it otherwise).
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoadEliminationReducer);
            if rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
            )
            .control_flow_helper_bind_if(
                ConditionWithHint::new(
                    (*rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                    ))
                    .is_null(object, top_type),
                    BranchHint::False,
                ),
                state.p(),
            ) {
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                )
                .call_wasm_builtin(NoArguments { _empty: 0 });
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                )
                .unreachable();
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
            )
            .control_flow_helper_end_if(state.p());
        } else {
            // Emit full type check.
            let exactness = get_exactness(self.module, type_.heap_type());
            let config = WasmTypeCheckConfig { from: top_type, to: *type_, exactness };
            let is_valid = rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
            )
            .wasm_type_check(object, rtt, config);
            let mut state = rt::room!(ControlFlowHelperIfStateWasmLoadEliminationReducer);
            if rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
            )
            .control_flow_helper_bind_if_not(ConditionWithHint::new(is_valid, BranchHint::True), state.p())
            {
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                )
                .call_wasm_builtin(NoArguments { _empty: 0 });
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                )
                .unreachable();
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                )
                .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
            )
            .control_flow_helper_end_if(state.p());
        }
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_cast(
        &self,
        op_idx: V<Object>,
        cast_op: Ptr<WasmTypeCastOp>,
    ) -> V<Object> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let type_ = self.analyzer.get_input_type_or_sentinel_type(op_idx.base);
            // The static information should also be known to the analyzer. If this is
            // not the case, it indicates that the input operation was not properly
            // typed.
            // DCHECK(wasm::IsSubtypeOf(type, cast_op.config.from, module));
            self.assert_type(cast_op.object(), type_.p());
            if type_.is_uninhabited() {
                // We are either already in unreachable code (then this instruction isn't
                // even emitted) or the type analyzer inferred that this instruction will
                // always trap. In either case emitting an unconditional trap to increase
                // the chances of logic errors just leading to wrong behaviors but not
                // resulting in security issues.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer).wasm_trap_eager_frame_state(OptionalV::from_index(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_optional_op_index::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(cast_op.frame_state().base, -1)), trap_id::TRAP_ILLEGAL_CAST);
                return V::from_op_index(OpIndex::invalid());
            }
            if !type_.eq(ValueType::new()) {
                check!(!type_.is_uninhabited(), c"!type.is_uninhabited()");
                check!(
                    is_same_type_hierarchy(type_.heap_type(), cast_op.config.to.heap_type()),
                    c"wasm::IsSameTypeHierarchy(type.heap_type(), cast_op.config.to.heap_type())"
                );
                let to_nullable = cast_op.config.to.is_nullable();
                if is_heap_subtype_of(type_.heap_type(), cast_op.config.to.heap_type(), self.module)
                    && !is_cast_to_custom_descriptor(self.module, cast_op.config)
                {
                    if to_nullable || type_.is_non_nullable() {
                        // The inferred type is already as specific as the cast target, the
                        // cast is guaranteed to always succeed and can therefore be removed.
                        return rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_v::<false, _, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(cast_op.object(), -1);
                    } else {
                        // The inferred heap type is already as specific as the cast target,
                        // but the source can be nullable and the target cannot be, so a null
                        // check is still required.
                        return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer).assert_not_null_eager_frame_state(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_v::<false, _, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(cast_op.object(), -1), OptionalV::from_index(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_optional_op_index::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(cast_op.frame_state().base, -1)), type_, trap_id::TRAP_ILLEGAL_CAST);
                    }
                }
                if heap_types_unrelated(type_.heap_type(), cast_op.config.to.heap_type(), self.module) {
                    // A cast between unrelated types can only succeed if the argument is
                    // null. Otherwise, it always fails.
                    let non_trapping_condition: V<Word32> = if type_.is_nullable() && to_nullable {
                        (*rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer)).is_null(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_v::<false, _, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(cast_op.object(), -1), type_)
                    } else {
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                        )
                        .word32_constant_i32(0)
                    };
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer).trap_if_not_eager_frame_state(ConstOrV::from_v(non_trapping_condition), OptionalV::from_index(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_optional_op_index::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(cast_op.frame_state().base, -1)), trap_id::TRAP_ILLEGAL_CAST);
                    if !to_nullable {
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                        )
                        .unreachable();
                    }
                    return rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_v::<false, _, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(cast_op.object(), -1);
                }
                // If the cast resulted in an uninhabitable type, the analyzer should have
                // returned a sentinel (bottom) type as {type}.
                check!(
                    !intersection(type_, cast_op.config.to, self.module).type_.is_uninhabited(),
                    c"!wasm::Intersection(type, cast_op.config.to, module_) .type.is_uninhabited()"
                );
                // The cast cannot be replaced. Still, we can refine the source type, so
                // that the lowering could potentially skip null or smi checks.
                let from_type = intersection(type_, cast_op.config.from, self.module).type_;
                // DCHECK(!from_type.is_uninhabited());
                let config =
                    WasmTypeCheckConfig { from: from_type, to: cast_op.config.to, exactness: cast_op.config.exactness };
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer).wasm_type_cast_eager_frame_state(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_v::<false, _, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(cast_op.object(), -1), OptionalV::from_index(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_optional_op_index::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(cast_op.rtt().base, -1)), OptionalV::from_index(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_optional_op_index::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(cast_op.frame_state().base, -1)), config);
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
        >::reduce_input_graph_wasm_type_cast::<
            AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
            List1ReducerBase,
            WasmLoadEliminationReducer<Self>,
        >(self, op_idx.base, cast_op))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_check(
        &self,
        op_idx: V<Word32>,
        type_check: Ptr<WasmTypeCheckOp>,
    ) -> V<Word32> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let type_ = self.analyzer.get_input_type_or_sentinel_type(op_idx.base);
            // The static information should also be known to the analyzer. If this is
            // not the case, it indicates that the input operation was not properly
            // typed.
            // DCHECK(wasm::IsSubtypeOf(type, type_check.config.from, module));
            self.assert_type(type_check.object(), type_.p());
            if type_.is_uninhabited() {
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                )
                .unreachable();
                return V::from_op_index(OpIndex::invalid());
            }
            if !type_.eq(ValueType::new()) {
                check!(!type_.is_uninhabited(), c"!type.is_uninhabited()");
                check!(
                    is_same_type_hierarchy(type_.heap_type(), type_check.config.to.heap_type()),
                    c"wasm::IsSameTypeHierarchy(type.heap_type(), type_check.config.to.heap_type())"
                );
                let to_nullable = type_check.config.to.is_nullable();
                // When checking for a particular custom descriptor, static types
                // cannot guarantee success.
                if is_heap_subtype_of(type_.heap_type(), type_check.config.to.heap_type(), self.module)
                    && !is_cast_to_custom_descriptor(self.module, type_check.config)
                {
                    if to_nullable || type_.is_non_nullable() {
                        // The inferred type is guaranteed to be a subtype of the checked
                        // type.
                        return rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                        )
                        .word32_constant_i32(1);
                    } else if type_.is_none_type() {
                        // The value is known to be null, and {to_nullable} is false here, so
                        // the type check always fails.
                        return rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                        )
                        .word32_constant_i32(0);
                    } else {
                        // The inferred type is guaranteed to be a subtype of the checked
                        // type if it is not null.
                        return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer).word32_equal(ConstOrV::from_v((*rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer)).is_null(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_v::<false, _, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(type_check.object(), -1), type_)), <ConstOrV<Word32, u32>>::new(0));
                    }
                }
                if heap_types_unrelated(type_.heap_type(), type_check.config.to.heap_type(), self.module) {
                    if to_nullable && type_.is_nullable() {
                        return (*rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer)).is_null(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_v::<false, _, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(type_check.object(), -1), type_);
                    } else {
                        return rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                        )
                        .word32_constant_i32(0);
                    }
                }
                // If there isn't a type that matches our known input type and the
                // type_check.config.to type, the type check always fails.
                let true_type = intersection(type_, type_check.config.to, self.module).type_;
                if true_type.is_uninhabited() {
                    return rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                    )
                    .word32_constant_i32(0);
                }
                // The check cannot be replaced. Still, we can refine the source type, so
                // that the lowering could potentially skip null or smi checks.
                let from_type = intersection(type_, type_check.config.from, self.module).type_;
                // DCHECK(!from_type.is_uninhabited());
                let config = WasmTypeCheckConfig {
                    from: from_type,
                    to: type_check.config.to,
                    exactness: type_check.config.exactness,
                };
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer).wasm_type_check(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_v::<false, _, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(type_check.object(), -1), OptionalV::from_index(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_optional_op_index::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(type_check.rtt().base, -1)), config);
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
        >::reduce_input_graph_wasm_type_check::<
            AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
            List1ReducerBase,
            WasmLoadEliminationReducer<Self>,
        >(self, op_idx.base, type_check))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_assert_not_null(
        &self,
        op_idx: V<Object>,
        assert_not_null: Ptr<AssertNotNullOp>,
    ) -> V<Object> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let type_ = self.analyzer.get_input_type_or_sentinel_type(op_idx.base);
            self.assert_type(assert_not_null.object(), type_.p());
            if type_.is_uninhabited() {
                // We are either already in unreachable code (then this instruction isn't
                // even emitted) or the type analyzer inferred that this instruction will
                // always trap. In either case emitting an unconditional trap to increase
                // the chances of logic errors just leading to wrong behaviors but not
                // resulting in security issues.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer).wasm_trap_eager_frame_state(OptionalV::from_index(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_optional_op_index::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(assert_not_null.frame_state().base, -1)), assert_not_null.trap_id);
                return V::from_op_index(OpIndex::invalid());
            }
            if type_.is_non_nullable() {
                return rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>)
                    .map_to_new_graph_v::<false, _, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(
                    assert_not_null.object(),
                    -1,
                );
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
        >::reduce_input_graph_assert_not_null::<
            AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
            List1ReducerBase,
            WasmLoadEliminationReducer<Self>,
        >(self, op_idx.base, assert_not_null))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_is_null(&self, op_idx: V<Word32>, is_null: Ptr<IsNullOp>) -> V<Word32> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let type_ = self.analyzer.get_input_type_or_sentinel_type(op_idx.base);
            self.assert_type(is_null.object(), type_.p());
            if type_.is_uninhabited() {
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                )
                .unreachable();
                return V::from_op_index(OpIndex::invalid());
            }
            if type_.is_non_nullable() {
                return rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                )
                .word32_constant_i32(0);
            }
            if !type_.eq(ValueType::new()) && to_null_sentinel(TypeInModule::with_type(type_, self.module)).eq(type_) {
                return rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                )
                .word32_constant_i32(1);
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
        >::reduce_input_graph_is_null::<
            AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
            List1ReducerBase,
            WasmLoadEliminationReducer<Self>,
        >(self, op_idx.base, is_null))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_wasm_type_annotation(
        &self,
        op_idx: V<Object>,
        type_annotation: Ptr<WasmTypeAnnotationOp>,
    ) -> V<Object> {
        self.assert_type(type_annotation.value(), type_annotation.type_.p());
        // Remove type annotation operations as they are not needed any more.
        rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>)
            .map_to_new_graph_v::<false, _, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(
            type_annotation.value(),
            -1,
        )
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_get(&self, op_idx: V<Any>, struct_get: Ptr<StructGetOp>) -> V<Any> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let type_ = self.analyzer.get_input_type_or_sentinel_type(op_idx.base);
            self.assert_type(V::from_v_wasm_struct_union(struct_get.object()), type_.p());
            if type_.is_uninhabited() {
                // We are either already in unreachable code (then this instruction isn't
                // even emitted) or the type analyzer inferred that this instruction will
                // always trap. In either case emitting an unconditional trap to increase
                // the chances of logic errors just leading to wrong behaviors but not
                // resulting in security issues.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer).wasm_trap_eager_frame_state(OptionalV::from_index(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_optional_op_index::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(struct_get.frame_state().base, -1)), trap_id::TRAP_NULL_DEREFERENCE);
                return V::from_op_index(OpIndex::invalid());
            }
            // Remove the null check if it is known to be not null.
            if matches!(struct_get.null_check, CheckForNull::WithNullCheck) && type_.is_non_nullable() {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer).struct_get(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_v::<false, _, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(struct_get.object(), -1), struct_get.type_, struct_get.type_index, struct_get.field_index, struct_get.is_signed, CheckForNull::WithoutNullCheck, struct_get.memory_order);
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
        >::reduce_input_graph_struct_get::<
            AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
            List1ReducerBase,
            WasmLoadEliminationReducer<Self>,
        >(self, op_idx.base, struct_get))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_struct_set(&self, op_idx: V<None_>, struct_set: Ptr<StructSetOp>) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let type_ = self.analyzer.get_input_type_or_sentinel_type(op_idx.base);
            self.assert_type(V::from_v_wasm_struct_union(struct_set.object()), type_.p());
            if type_.is_uninhabited() {
                // We are either already in unreachable code (then this instruction isn't
                // even emitted) or the type analyzer inferred that this instruction will
                // always trap. In either case emitting an unconditional trap to increase
                // the chances of logic errors just leading to wrong behaviors but not
                // resulting in security issues.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer).wasm_trap_eager_frame_state(OptionalV::from_index(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_optional_op_index::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(struct_set.frame_state().base, -1)), trap_id::TRAP_NULL_DEREFERENCE);
                return V::from_op_index(OpIndex::invalid());
            }
            // Remove the null check if it is known to be not null.
            if matches!(struct_set.null_check(), CheckForNull::WithNullCheck) && type_.is_non_nullable() {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer).struct_set(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_v::<false, _, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(struct_set.object(), -1), rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_v::<false, _, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(struct_set.value(), -1), struct_set.type_, struct_set.type_index, struct_set.field_index, CheckForNull::WithoutNullCheck, struct_set.memory_order, struct_set.write_barrier, struct_set.kind());
                return V::from_op_index(OpIndex::invalid());
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
        >::reduce_input_graph_struct_set::<
            AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
            List1ReducerBase,
            WasmLoadEliminationReducer<Self>,
        >(self, op_idx.base, struct_set))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_array_length(
        &self,
        op_idx: V<Word32>,
        array_length: Ptr<ArrayLengthOp>,
    ) -> V<Word32> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let type_ = self.analyzer.get_input_type_or_sentinel_type(op_idx.base);
            self.assert_type(V::from_v_wasm_array_union(array_length.array()), type_.p());
            if type_.is_uninhabited() {
                // We are either already in unreachable code (then this instruction isn't
                // even emitted) or the type analyzer inferred that this instruction will
                // always trap. In either case emitting an unconditional trap to increase
                // the chances of logic errors just leading to wrong behaviors but not
                // resulting in security issues.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer).wasm_trap_eager_frame_state(OptionalV::from_index(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_optional_op_index::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(array_length.frame_state().base, -1)), trap_id::TRAP_NULL_DEREFERENCE);
                return V::from_op_index(OpIndex::invalid());
            }
            // Remove the null check if it is known to be not null.
            if matches!(array_length.null_check, CheckForNull::WithNullCheck) && type_.is_non_nullable() {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer).array_length_eager_frame_state(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_v::<false, _, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(array_length.array(), -1), OptionalV::from_index(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_optional_op_index::<AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(array_length.frame_state().base, -1)), CheckForNull::WithoutNullCheck, array_length.shared_base);
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
        >::reduce_input_graph_array_length::<
            AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
            List1ReducerBase,
            WasmLoadEliminationReducer<Self>,
        >(self, op_idx.base, array_length))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_any_convert_extern(
        &self,
        op_idx: V<Object>,
        any_convert_extern: Ptr<AnyConvertExternOp>,
    ) -> V<Object> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let type_ = self.analyzer.get_input_type_or_sentinel_type(op_idx.base);
            self.assert_type(any_convert_extern.object(), type_.p());
            if type_.is_uninhabited() {
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                )
                .unreachable();
                return V::from_op_index(OpIndex::invalid());
            }
            if any_convert_extern.is_nullable && type_.is_non_nullable() {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer).any_convert_extern(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_v::<false, _, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(any_convert_extern.object(), -1), any_convert_extern.is_shared, false);
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
        >::reduce_input_graph_any_convert_extern_any_convert_extern_op::<
            AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
            List1ReducerBase,
            WasmLoadEliminationReducer<Self>,
        >(self, op_idx.base, any_convert_extern))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_extern_convert_any(
        &self,
        op_idx: V<Object>,
        extern_convert_any: Ptr<ExternConvertAnyOp>,
    ) -> V<Object> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let type_ = self.analyzer.get_input_type_or_sentinel_type(op_idx.base);
            self.assert_type(extern_convert_any.object(), type_.p());
            if type_.is_uninhabited() {
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer
                )
                .unreachable();
                return V::from_op_index(OpIndex::invalid());
            }
            if extern_convert_any.is_nullable && type_.is_non_nullable() {
                return rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer).extern_convert_any(rt::base_after!(self.asm(), AssemblerData, GraphVisitor<WasmLoadEliminationReducer<Self>>).map_to_new_graph_v::<false, _, AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer>(extern_convert_any.object(), -1), false);
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
        >::reduce_input_graph_extern_convert_any::<
            AssemblerWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
            List1ReducerBase,
            WasmLoadEliminationReducer<Self>,
        >(self, op_idx.base, extern_convert_any))
    }

    /// TODO(14108): This isn't a type optimization and doesn't fit well into this
    /// reducer.
    #[inline]
    pub unsafe fn reduce_any_convert_extern(
        &self,
        object: V<Object>,
        is_shared: SharedFlag,
        is_nullable: bool,
    ) -> V<Object> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if object.valid() {
                let externalize = self
                    .asm()
                    .output_graph()
                    .get_mut(object.base)
                    .try_cast_mut::<ExternConvertAnyOp, { OperationT::<ExternConvertAnyOp>::OPCODE as u8 }>();
                if !externalize.is_null() {
                    // Directly return the object as
                    // any.convert_extern(extern.convert_any(x)) == x.
                    return externalize.object();
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceWasmLoadEliminationReducerWasmGCTypedOptimizationReducer,
        >::reduce_any_convert_extern::<V<Object>>(self, object, is_shared, is_nullable))
    }
}

impl WasmGCTypeAnalyzer {
    pub unsafe fn run(&self) {
        rt::object!(
            loop_finder = LoopFinder::construct(self.phase_zone, self.graph, EnumSet::<ConfigFlags, i8>::new())
        );
        rt::object!(iterator = AnalyzerIterator::construct(self.phase_zone, self.graph, loop_finder));
        while iterator.has_next() {
            let block = iterator.next();
            self.process_block(block);
            // Finish snapshot.
            *self.block_to_snapshot.index_mut(block.index()).m() =
                MaybeSnapshot::with_snapshot(self.types_table.seal());
            // Consider re-processing for loops.
            let last =
                block.last_operation_mut(self.graph).try_cast_mut::<GotoOp, { OperationT::<GotoOp>::OPCODE as u8 }>();
            if !last.is_null() {
                if self.is_reachable(block)
                    && last.destination.is_loop()
                    && last.destination.last_predecessor() == block
                {
                    if V8_FLAGS.trace_wasm_typer.to_value() {
                        printf(
                            c"[b%u] Reprocessing loop header b%u at backedge #%u\n".p(),
                            rt::va!(
                                block.index().id(),
                                last.destination.index().id(),
                                self.graph.index(block.last_operation_mut(self.graph)).id()
                            ),
                        );
                    }
                    let loop_header = last.destination;
                    // Create a merged snapshot state for the forward- and backedge and
                    // process all operations inside the loop header.
                    self.process_block(loop_header);
                    let old_snapshot = self.block_to_snapshot.index_mut(loop_header.index()).value();
                    let snapshot = self.types_table.seal();
                    // TODO(14108): The snapshot isn't needed at all, we only care about the
                    // information if two snapshots are equivalent. Unfortunately, currently
                    // this can only be answered by creating a merge snapshot.
                    let needs_revisit = self.create_merge_snapshot_snapshot_table_snapshot(
                        vector_of_initializer_list(initializer_list::of(&[old_snapshot, snapshot])),
                        vector_of_initializer_list(initializer_list::of(&[true, true])),
                    );
                    self.types_table.seal(); // Discard the snapshot.
                    if V8_FLAGS.trace_wasm_typer.to_value() {
                        printf(
                            c"[b%u] Loop header b%u reprocessed at backedge #%u: %s\n".p(),
                            rt::va!(
                                block.index().id(),
                                last.destination.index().id(),
                                self.graph.index(block.last_operation_mut(self.graph)).id(),
                                if needs_revisit {
                                    c"Scheduling loop body revisitation".p()
                                } else {
                                    c"No revisit of loop body needed".p()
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
                        *self.block_to_snapshot.index_mut(loop_header.index()).m() =
                            MaybeSnapshot::with_snapshot(snapshot);
                        if block.index().ne(loop_header.index()) {
                            // This will push the successors of the loop header to the iterator
                            // stack, so the loop body will be visited in the next iteration.
                            iterator.mark_loop_for_revisit_skip_header();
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
                            iterator.mark_loop_for_revisit();
                        }
                    }
                }
            }
        }
    }

    pub unsafe fn process_block(&self, block: Ptr<Block>) {
        rt::dcheck!(self.current_block.is_null());
        self.m().current_block = block;
        self.start_new_snapshot_for(block);
        self.process_operations(block);
        self.m().current_block = Ptr::null();
    }

    pub unsafe fn start_new_snapshot_for(&self, block: Ptr<Block>) {
        self.m().is_first_loop_header_evaluation = false;
        // Reset reachability information. This can be outdated in case of loop
        // revisits. Below the reachability is calculated again and potentially
        // re-added.
        let block_was_previously_reachable = self.is_reachable(block);
        if !block_was_previously_reachable {
            if V8_FLAGS.trace_wasm_typer.to_value() {
                printf(c"[b%u] Removing unreachable flag as block is re-evaluated\n".p(), rt::va!(block.index().id()));
            }
        }
        self.block_is_unreachable.remove(block.index().id() as i32);
        // Start new snapshot based on predecessor information.
        if block.has_predecessors() as i32 == 0 {
            // The first block just starts with an empty snapshot.
            rt::dcheck!(block.index().id() == 0);
            self.types_table.start_new_snapshot_initializer_list(
                initializer_list::<SnapshotTableSnapshot<ValueType>>::new(),
                Ptr::to(&mut NoChangeCallback { _empty: 0 }),
            );
        } else if block.is_loop() {
            let forward_predecessor = block.last_predecessor().neighboring_predecessor();
            if !self.is_reachable(forward_predecessor) {
                // If a loop isn't reachable through its forward edge, it can't possibly
                // become reachable via the backedge.
                if V8_FLAGS.trace_wasm_typer.to_value() {
                    printf(
                        c"[b%uu] Loop unreachable as forward predecessor b%u is unreachable\n".p(),
                        rt::va!(block.index().id(), forward_predecessor.index().id()),
                    );
                }
                self.block_is_unreachable.add(block.index().id() as i32);
            }
            let back_edge_snap = *self.block_to_snapshot.index_mut(block.last_predecessor().index());
            if back_edge_snap.has_value() && block_was_previously_reachable {
                // The loop was already visited at least once. In this case use the
                // available information from the backedge.
                // Note that we only do this if the loop wasn't marked as unreachable
                // before. This solves an issue where a single block loop would think the
                // backedge is reachable as we just removed the unreachable information
                // above. Once the analyzer hits the backedge, it will re-evaluate if the
                // backedge changes any analysis results and then potentially revisit
                // this loop with forward edge and backedge.
                self.create_merge_snapshot(block);
            } else {
                // The loop wasn't visited yet. There isn't any type information available
                // for the backedge.
                if V8_FLAGS.trace_wasm_typer.to_value() {
                    printf(
                        c"[b%u%s] First loop header evaluation: Ignoring all backedges on phis\n".p(),
                        rt::va!(
                            block.index().id(),
                            if !self.is_reachable(self.current_block) {
                                c"u".p()
                            } else {
                                Ptr::new(rt::EMPTY.as_ptr())
                            }
                        ),
                    );
                }
                self.m().is_first_loop_header_evaluation = true;
                let forward_edge_snap = self.block_to_snapshot.index_mut(forward_predecessor.index()).value();
                self.types_table.start_new_snapshot_snapshot_table_snapshot(
                    forward_edge_snap,
                    Ptr::to(&mut NoChangeCallback { _empty: 0 }),
                );
            }
        } else if block.is_branch_target() {
            rt::dcheck!(block.predecessor_count() == 1);
            let predecessor = block.last_predecessor();
            self.types_table.start_new_snapshot_snapshot_table_snapshot(
                self.block_to_snapshot.index_mut(predecessor.index()).value(),
                Ptr::to(&mut NoChangeCallback { _empty: 0 }),
            );
            if !self.is_reachable(predecessor) {
                if V8_FLAGS.trace_wasm_typer.to_value() {
                    printf(
                        c"[b%uu] Block unreachable as sole predecessor b%u is unreachable\n".p(),
                        rt::va!(block.index().id(), predecessor.index().id()),
                    );
                }
                self.block_is_unreachable.add(block.index().id() as i32);
            }
            let branch: Ptr<BranchOp> = {
                rt::object!(SmallVector<Ptr<Block>, 8>, t = block.predecessors());
                (*t.index_mut(0))
                    .last_operation_mut(self.graph)
                    .try_cast_mut::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>()
            };
            if !branch.is_null() {
                self.process_branch_on_target(branch, block);
            }
        } else {
            rt::dcheck!(matches!(block.kind(), BlockKind::Merge));
            self.create_merge_snapshot(block);
        }
    }

    pub unsafe fn process_operations(&self, block: Ptr<Block>) {
        let range = self.graph.operation_indices(block);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let op_idx = begin.deref();
            let op = self.graph.get_mut(op_idx);
            match op.opcode {
                Opcode::WasmTypeCast => {
                    self.process_type_cast((*op).cast_mut::<WasmTypeCastOp>());
                }
                Opcode::WasmTypeCheck => {
                    self.process_type_check((*op).cast_mut::<WasmTypeCheckOp>());
                }
                Opcode::AssertNotNull => {
                    self.process_assert_not_null((*op).cast_mut::<AssertNotNullOp>());
                }
                Opcode::Null => {
                    self.process_null((*op).cast_mut::<NullOp>());
                }
                Opcode::IsNull => {
                    self.process_is_null((*op).cast_mut::<IsNullOp>());
                }
                Opcode::AnyConvertExtern => {
                    self.process_any_convert_extern((*op).cast_mut::<AnyConvertExternOp>());
                }
                Opcode::ExternConvertAny => {
                    self.process_extern_convert_any((*op).cast_mut::<ExternConvertAnyOp>());
                }
                Opcode::Parameter => {
                    self.process_parameter((*op).cast_mut::<ParameterOp>());
                }
                Opcode::StructGet => {
                    self.process_struct_get((*op).cast_mut::<StructGetOp>());
                }
                Opcode::StructSet => {
                    self.process_struct_set((*op).cast_mut::<StructSetOp>());
                }
                Opcode::StructAtomicRMW => {
                    self.process_struct_atomic_rmw((*op).cast_mut::<StructAtomicRMWOp>());
                }
                Opcode::ArrayGet => {
                    self.process_array_get((*op).cast_mut::<ArrayGetOp>());
                }
                Opcode::ArrayLength => {
                    self.process_array_length((*op).cast_mut::<ArrayLengthOp>());
                }
                Opcode::ArrayAtomicRMW => {
                    self.process_array_atomic_rmw((*op).cast_mut::<ArrayAtomicRMWOp>());
                }
                Opcode::GlobalGet => {
                    self.process_global_get((*op).cast_mut::<GlobalGetOp>());
                }
                Opcode::WasmRefFunc => {
                    self.process_ref_func((*op).cast_mut::<WasmRefFuncOp>());
                }
                Opcode::WasmAllocateArray => {
                    self.process_allocate_array((*op).cast_mut::<WasmAllocateArrayOp>());
                }
                Opcode::WasmAllocateStruct => {
                    self.process_allocate_struct((*op).cast_mut::<WasmAllocateStructOp>());
                }
                Opcode::Phi => {
                    self.process_phi((*op).cast_mut::<PhiOp>());
                }
                Opcode::WasmTypeAnnotation => {
                    self.process_type_annotation((*op).cast_mut::<WasmTypeAnnotationOp>());
                }
                // Handling branch conditions implying special values is handled on the
                // beginning of the successor block.
                _ => {}
            }
            begin.inc();
        }
    }

    pub unsafe fn process_type_cast(&self, type_cast: Ptr<WasmTypeCastOp>) {
        let object = type_cast.object();
        let target_type = type_cast.config.to;
        let known_input_type = self.refine_type_knowledge(object.base, target_type, type_cast.base.base.p());
        *UnorderedMapValueType::index(&self.input_type_map, Ptr::to(&mut self.graph.index(type_cast.base.base.p())))
            .m() = known_input_type;
    }

    pub unsafe fn process_type_check(&self, type_check: Ptr<WasmTypeCheckOp>) {
        let type_ = self.get_resolved_type(type_check.object().base);
        *UnorderedMapValueType::index(&self.input_type_map, Ptr::to(&mut self.graph.index(type_check.base.base.p())))
            .m() = type_;
    }

    pub unsafe fn process_assert_not_null(&self, assert_not_null: Ptr<AssertNotNullOp>) {
        let object = assert_not_null.object();
        let new_type = assert_not_null.type_.as_non_null();
        let known_input_type = self.refine_type_knowledge(object.base, new_type, assert_not_null.base.base.p());
        *UnorderedMapValueType::index(
            &self.input_type_map,
            Ptr::to(&mut self.graph.index(assert_not_null.base.base.p())),
        )
        .m() = known_input_type;
    }

    pub unsafe fn process_is_null(&self, is_null: Ptr<IsNullOp>) {
        *UnorderedMapValueType::index(
            &self.input_type_map,
            Ptr::to(&mut self.graph.index(is_null.base.base.base.p())),
        )
        .m() = self.get_resolved_type(is_null.object().base);
    }

    pub unsafe fn process_any_convert_extern(&self, op: Ptr<AnyConvertExternOp>) {
        let input_type = self.get_resolved_type(op.object().base);
        *UnorderedMapValueType::index(&self.input_type_map, Ptr::to(&mut self.graph.index(op.base.base.base.p())))
            .m() = input_type;
        rt::dcheck!(input_type.base.is_ref() || input_type.base.is_bottom() || input_type.eq(ValueType::new()));
        if input_type.eq(ValueType::new()) {
            return;
        }
        let result_type: ValueType = if input_type.is_uninhabited() {
            WASM_BOTTOM.to_value_type()
        } else {
            ValueType::generic(generic_kind::ANY, input_type.nullability(), op.is_shared)
        };
        self.refine_type_knowledge(self.graph.index(op.base.base.base.p()), result_type, op.base.base.base.p());
    }

    pub unsafe fn process_extern_convert_any(&self, op: Ptr<ExternConvertAnyOp>) {
        let input_type = self.get_resolved_type(op.object().base);
        *UnorderedMapValueType::index(&self.input_type_map, Ptr::to(&mut self.graph.index(op.base.base.base.p())))
            .m() = input_type;
        rt::dcheck!(input_type.base.is_ref() || input_type.base.is_bottom() || input_type.eq(ValueType::new()));
        if input_type.eq(ValueType::new()) {
            return;
        }
        let result_type: ValueType = if input_type.is_uninhabited() {
            WASM_BOTTOM.to_value_type()
        } else {
            ValueType::generic(generic_kind::EXTERN, input_type.nullability(), input_type.is_shared())
        };
        self.refine_type_knowledge(self.graph.index(op.base.base.base.p()), result_type, op.base.base.base.p());
    }

    /// In the JS-to-Wasm inlining pipeline, the entry-point is a JS function, so
    /// `signature` (the Wasm signature of the compiled function) is null.
    /// The ParameterOp nodes represent the outer JS arguments, not the inlined
    /// Wasm function's parameters (which have been replaced by the arguments
    /// passed at the inlined call sites). Therefore, we cannot type the outer JS
    /// parameters using a Wasm signature, and we skip them. Type information
    /// will instead propagate from typed operations inside the inlined Wasm
    /// bodies (like casts, struct.get, etc.).
    pub unsafe fn process_parameter(&self, parameter: Ptr<ParameterOp>) {
        if self.signature.is_null() {
            rt::dcheck!(matches!(self.data.pipeline_kind(), TurboshaftPipelineKind::JS));
            // DCHECK(v8_flags.wasm_in_js_inlining_opt);
            return;
        }
        if parameter.parameter_index != WASM_INSTANCE_DATA_PARAMETER_INDEX {
            self.refine_type_knowledge(
                self.graph.index(parameter.base.base.base.p()),
                self.signature.get_param(parameter.parameter_index.wrapping_sub(1) as usize),
                parameter.base.base.base.p(),
            );
        }
    }

    pub unsafe fn process_struct_get(&self, struct_get: Ptr<StructGetOp>) {
        // struct.get performs a null check.
        let type_ = self.refine_type_knowledge_not_null(struct_get.object().base, struct_get.base.base.p());
        *UnorderedMapValueType::index(&self.input_type_map, Ptr::to(&mut self.graph.index(struct_get.base.base.p())))
            .m() = type_;
        let new_type: ValueType = if type_.is_uninhabited() {
            WASM_BOTTOM.to_value_type()
        } else if struct_get.is_get_desc() {
            // Descriptor load.
            let type_def = self.module.type_(struct_get.type_index);
            rt::dcheck!(type_def.has_descriptor());
            // Exactness is only propagated if the actual type of the struct
            // exactly matches the type immediate.
            let mut exactness = type_.exactness();
            if type_.is_none_or_bottom() {
                // Subsumption dictates that get_desc(none) <: get_desc(exact $s).
                exactness = Exactness::Exact;
            } else if type_.has_index() && !equivalent_indices(type_.ref_index(), struct_get.type_index, self.module) {
                exactness = Exactness::AnySubtype;
            }
            ValueType::ref_(self.module.heap_type(type_def.descriptor)).as_exact(exactness)
        } else {
            // Regular field load.
            struct_get.type_.field(struct_get.field_index as u32).unpacked()
        };
        self.refine_type_knowledge(self.graph.index(struct_get.base.base.p()), new_type, struct_get.base.base.p());
    }

    pub unsafe fn process_struct_set(&self, struct_set: Ptr<StructSetOp>) {
        // struct.set performs a null check.
        let type_ = self.refine_type_knowledge_not_null(struct_set.object().base, struct_set.base.base.p());
        *UnorderedMapValueType::index(&self.input_type_map, Ptr::to(&mut self.graph.index(struct_set.base.base.p())))
            .m() = type_;
    }

    pub unsafe fn process_struct_atomic_rmw(&self, struct_atomic_rmw: Ptr<StructAtomicRMWOp>) {
        // Struct atomic-rmw operations perform a null check.
        let type_ =
            self.refine_type_knowledge_not_null(struct_atomic_rmw.object().base, struct_atomic_rmw.base.base.p());
        *UnorderedMapValueType::index(
            &self.input_type_map,
            Ptr::to(&mut self.graph.index(struct_atomic_rmw.base.base.p())),
        )
        .m() = type_;
        let new_type: ValueType = if type_.is_uninhabited() {
            WASM_BOTTOM.to_value_type()
        } else {
            struct_atomic_rmw.type_.field(struct_atomic_rmw.field_index as u32).unpacked()
        };
        self.refine_type_knowledge(
            self.graph.index(struct_atomic_rmw.base.base.p()),
            new_type,
            struct_atomic_rmw.base.base.p(),
        );
    }

    pub unsafe fn process_array_get(&self, array_get: Ptr<ArrayGetOp>) {
        // array.get traps on null. (Typically already on the array length access
        // needed for the bounds check.)
        self.refine_type_knowledge_not_null(array_get.array().base, array_get.base.base.base.p());
        // The result type is at least the static array element type.
        self.refine_type_knowledge(
            self.graph.index(array_get.base.base.base.p()),
            array_get.array_type.element_type().unpacked(),
            array_get.base.base.base.p(),
        );
    }

    pub unsafe fn process_array_length(&self, array_length: Ptr<ArrayLengthOp>) {
        // array.len performs a null check.
        let type_ = self.refine_type_knowledge_not_null(array_length.array().base, array_length.base.base.p());
        *UnorderedMapValueType::index(
            &self.input_type_map,
            Ptr::to(&mut self.graph.index(array_length.base.base.p())),
        )
        .m() = type_;
    }

    pub unsafe fn process_array_atomic_rmw(&self, array_atomic_rmw: Ptr<ArrayAtomicRMWOp>) {
        // Array atomic-rmw operations trap on null. (Typically already on the array
        // length access needed for the bounds check.)
        self.refine_type_knowledge_not_null(array_atomic_rmw.array().base, array_atomic_rmw.base.base.p());
        // The result type is at least the static array element type.
        self.refine_type_knowledge(
            self.graph.index(array_atomic_rmw.base.base.p()),
            array_atomic_rmw.element_type.unpacked(),
            array_atomic_rmw.base.base.p(),
        );
    }

    pub unsafe fn process_global_get(&self, global_get: Ptr<GlobalGetOp>) {
        self.refine_type_knowledge(
            self.graph.index(global_get.base.base.base.p()),
            global_get.global.type_,
            global_get.base.base.base.p(),
        );
    }

    pub unsafe fn process_ref_func(&self, ref_func: Ptr<WasmRefFuncOp>) {
        let sig_index = self.module.functions.index(ref_func.function_index as usize).sig_index;
        let mut type_ = ValueType::ref_(self.module.heap_type(sig_index));
        if ref_func.function_index >= self.module.num_imported_functions
            || self.module.functions.index(ref_func.function_index as usize).exact
        {
            type_ = type_.as_exact(Exactness::Exact);
        }
        self.refine_type_knowledge(self.graph.index(ref_func.base.base.base.p()), type_, ref_func.base.base.base.p());
    }

    pub unsafe fn process_allocate_array(&self, allocate_array: Ptr<WasmAllocateArrayOp>) {
        let type_index = (*self.graph.get_mut(allocate_array.rtt().base)).cast_mut::<RttCanonOp>().type_index;
        self.refine_type_knowledge(
            self.graph.index(allocate_array.base.base.base.p()),
            ValueType::ref_(self.module.heap_type(type_index)).as_exact(Exactness::Exact),
            allocate_array.base.base.base.p(),
        );
    }

    pub unsafe fn process_allocate_struct(&self, allocate_struct: Ptr<WasmAllocateStructOp>) {
        self.refine_type_knowledge(
            self.graph.index(allocate_struct.base.base.base.p()),
            ValueType::ref_module_type_index(
                allocate_struct.type_index,
                allocate_struct.struct_type.is_shared(),
                RefTypeKind::Struct,
            )
            .as_exact(Exactness::Exact),
            allocate_struct.base.base.base.p(),
        );
    }

    pub unsafe fn get_type_for_phi_input(&self, phi: Ptr<PhiOp>, input_index: i32) -> ValueType {
        self.types_table.get_predecessor_value(self.resolve_aliases(phi.input(input_index as usize).base), input_index)
    }

    pub unsafe fn process_phi(&self, phi: Ptr<PhiOp>) {
        // The result type of a phi is the union of all its input types.
        // If any of the inputs is the default value ValueType(), there isn't any type
        // knowledge inferrable.
        rt::dcheck!(phi.input_count > 0);
        if self.is_first_loop_header_evaluation {
            // We don't know anything about the backedge yet, so we only use the
            // forward edge. We will revisit the loop header again once the block with
            // the back edge is evaluated.
            self.refine_type_knowledge(
                self.graph.index(phi.base.base.p()),
                self.get_resolved_type(phi.input(0).base),
                phi.base.base.p(),
            );
            return;
        }
        let mut union_type = self.get_type_for_phi_input(phi, 0);
        if union_type.eq(ValueType::new()) {
            return;
        }
        for i in 1..phi.input_count as i32 {
            let input_type = self.get_type_for_phi_input(phi, i);
            if input_type.eq(ValueType::new()) {
                return;
            }
            // <bottom> types have to be skipped as an unreachable predecessor doesn't
            // change our type knowledge.
            // TODO(mliedtke): Ideally, we'd skip unreachable predecessors here
            // completely, as we might loosen the known type due to an unreachable
            // predecessor.
            if input_type.is_uninhabited() {
                continue;
            }
            if union_type.is_uninhabited() {
                union_type = input_type;
            } else {
                union_type = union_(union_type, input_type, self.module).type_;
            }
        }
        self.refine_type_knowledge(self.graph.index(phi.base.base.p()), union_type, phi.base.base.p());
        if V8_FLAGS.trace_wasm_typer.to_value() {
            for i in 0..phi.input_count as i32 {
                let input = phi.input(i as usize).base;
                let type_ = self.get_type_for_phi_input(phi, i);
                if V8_FLAGS.trace_wasm_typer.to_value() {
                    let a = input.id();
                    let a_2 = opcode_name(self.graph.get_mut(input).opcode);
                    rt::temp!(t, string);
                    type_.name(t.p());
                    printf(c"- phi input %d: #%u(%s) -> %s\n".p(), rt::va!(i, a, a_2, t.live().c_str()));
                }
            }
        }
    }

    pub unsafe fn process_type_annotation(&self, type_annotation: Ptr<WasmTypeAnnotationOp>) {
        self.refine_type_knowledge(
            type_annotation.value().base,
            type_annotation.type_,
            type_annotation.base.base.base.p(),
        );
    }

    pub unsafe fn process_branch_on_target(&self, branch: Ptr<BranchOp>, target: Ptr<Block>) {
        rt::dcheck!(self.current_block == target);
        let condition = self.graph.get_mut(branch.condition().base);
        match condition.opcode {
            Opcode::WasmTypeCheck => {
                let check = (*condition).cast::<WasmTypeCheckOp>();
                if branch.if_true == target {
                    // It is known from now on that the type is at least the checked one.
                    self.refine_type_knowledge(check.object().base, check.config.to, branch.base.base.base.p());
                } else {
                    rt::dcheck!(branch.if_false == target);
                    let mut type_ = self.get_resolved_type(check.object().base);
                    // When checking for a particular custom descriptor, static types
                    // cannot predict the outcome.
                    if is_subtype_of_value_type(type_, check.config.to, self.module)
                        && !is_cast_to_custom_descriptor(self.module, check.config)
                    {
                        // The type check always succeeds, the target is impossible to be
                        // reached.
                        rt::dcheck!(target.predecessor_count() == 1);
                        self.block_is_unreachable.add(target.index().id() as i32);
                        if V8_FLAGS.trace_wasm_typer.to_value() {
                            printf(
                                c"[b%uu] Block unreachable as #%u(%s) used in #%u(%s) is always true\n".p(),
                                rt::va!(
                                    target.index().id(),
                                    branch.condition().id(),
                                    opcode_name(condition.opcode),
                                    self.graph.index(branch.base.base.base.p()).id(),
                                    opcode_name(OperationT::<BranchOp>::OPCODE)
                                ),
                            );
                        }
                        self.refine_type_knowledge(
                            check.object().base,
                            WASM_BOTTOM.to_value_type(),
                            branch.base.base.base.p(),
                        );
                        return;
                    }
                    if !type_.eq(ValueType::new()) && !type_.is_uninhabited() {
                        if check.config.to.is_nullable() {
                            type_ = type_.as_non_null();
                        }
                        if check.config.to.can_be_i31() {
                            type_ = type_.as_non_i31();
                        }
                        if !is_cast_to_custom_descriptor(self.module, check.config)
                            && is_heap_subtype_of(
                                type_.as_non_i31().heap_type(),
                                check.config.to.heap_type(),
                                self.module,
                            )
                        {
                            type_ = to_null_sentinel(TypeInModule::with_type(type_, self.module))
                                .as_nullable(type_.nullability())
                                .as_can_be_i31(type_.can_be_i31());
                        }
                        self.refine_type_knowledge(check.object().base, type_, branch.base.base.base.p());
                    }
                }
            }
            Opcode::IsNull => {
                let is_null = (*condition).cast::<IsNullOp>();
                if branch.if_true == target {
                    if self.get_resolved_type(is_null.object().base).is_non_nullable() {
                        // The target is impossible to be reached.
                        rt::dcheck!(target.predecessor_count() == 1);
                        self.block_is_unreachable.add(target.index().id() as i32);
                        if V8_FLAGS.trace_wasm_typer.to_value() {
                            printf(
                                c"[b%uu] Block unreachable as #%u(%s) used in #%u(%s) is always false\n".p(),
                                rt::va!(
                                    target.index().id(),
                                    branch.condition().id(),
                                    opcode_name(condition.opcode),
                                    self.graph.index(branch.base.base.base.p()).id(),
                                    opcode_name(OperationT::<BranchOp>::OPCODE)
                                ),
                            );
                        }
                        self.refine_type_knowledge(
                            is_null.object().base,
                            WASM_BOTTOM.to_value_type(),
                            branch.base.base.base.p(),
                        );
                        return;
                    }
                    self.refine_type_knowledge(
                        is_null.object().base,
                        to_null_sentinel(TypeInModule::with_type(is_null.type_, self.module)),
                        branch.base.base.base.p(),
                    );
                } else {
                    rt::dcheck!(branch.if_false == target);
                    self.refine_type_knowledge(
                        is_null.object().base,
                        is_null.type_.as_non_null(),
                        branch.base.base.base.p(),
                    );
                }
            }
            _ => {}
        }
    }

    pub unsafe fn process_null(&self, null: Ptr<NullOp>) {
        let null_type = to_null_sentinel(TypeInModule::with_type(null.type_, self.module));
        self.refine_type_knowledge(self.graph.index(null.base.base.base.p()), null_type, null.base.base.base.p());
    }

    pub unsafe fn create_merge_snapshot(&self, block: Ptr<Block>) {
        rt::object!(
            SmallVector<SnapshotTableSnapshot<ValueType>, 8>,
            snapshots = <SmallVector<SnapshotTableSnapshot<ValueType>, 8>>::construct()
        );
        // Unreachable predecessors should be ignored when merging but we can't remove
        // them from the predecessors as that would mess up the phi inputs. Therefore
        // the reachability of the predecessors is passed as a separate list.
        rt::object!(SmallVector<bool, 8>, reachable = <SmallVector<bool, 8>>::construct());
        let mut all_predecessors_unreachable = true;
        {
            let range = block.predecessors_iterable();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let predecessor = begin.deref();
                snapshots.push_back(self.block_to_snapshot.index_mut(predecessor.index()).value());
                let predecessor_reachable = self.is_reachable(predecessor);
                reachable.push_back(predecessor_reachable);
                all_predecessors_unreachable &= !predecessor_reachable;
                begin.inc();
            }
        }
        if all_predecessors_unreachable {
            if V8_FLAGS.trace_wasm_typer.to_value() {
                printf(
                    c"[b%u] Block unreachable as all predecessors are unreachable\n".p(),
                    rt::va!(block.index().id()),
                );
            }
            self.block_is_unreachable.add(block.index().id() as i32);
        } else if V8_FLAGS.trace_wasm_typer.to_value() {
            rt::object!(str_ = stringstream::construct());
            let mut i: usize = 0;
            let range = block.predecessors_iterable();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let predecessor = begin.deref();
                if i != 0 {
                    print_str(str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c", ".p());
                }
                print_str(
                    print_i8(str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), b'b' as i8)
                        .shl_u32(predecessor.index().id()),
                    if *reachable.index_mut(i) { Ptr::new(rt::EMPTY.as_ptr()) } else { c"u".p() },
                );
                i = i.wrapping_add(1);
                begin.inc();
            }
            if V8_FLAGS.trace_wasm_typer.to_value() {
                let a = block.index().id();
                rt::temp!(t, string);
                str_.str(t.p());
                printf(c"[b%u] Predecessors reachability: %s\n".p(), rt::va!(a, t.live().c_str()));
            }
        }
        // The predecessor snapshots need to be reversed to restore the "original"
        // order of predecessors. (This is used to map phi inputs to their
        // corresponding predecessor.)
        reverse(snapshots.begin_mut(), snapshots.end_mut());
        reverse(reachable.begin_mut(), reachable.end_mut());
        self.create_merge_snapshot_snapshot_table_snapshot(
            vector_of::<_, SnapshotTableSnapshot<ValueType>, SmallVector<SnapshotTableSnapshot<ValueType>, 8>>(
                snapshots,
            )
            .to_vector(),
            vector_of::<_, bool, SmallVector<bool, 8>>(reachable).to_vector(),
        );
    }

    pub unsafe fn create_merge_snapshot_snapshot_table_snapshot(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<ValueType>>,
        reachable: Vector<bool>,
    ) -> bool {
        // DCHECK_EQ(predecessors.size(), reachable.size());
        // The merging logic is also used to evaluate if two snapshots are
        // "identical", i.e. the known types for all operations are the same.
        let mut types_are_equivalent = true;
        self.types_table.start_new_snapshot_closure_no_change_callback(
            predecessors,
            {
                let types_are_equivalent = types_are_equivalent.p();
                move |_: SnapshotTableKey<ValueType, NoKeyData>, predecessors: Vector<ValueType>| -> ValueType {
                    // DCHECK_GT(predecessors.size(), 1);
                    let mut i: usize = 0;
                    // Initialize the type based on the first reachable predecessor.
                    let mut first = WASM_BOTTOM.to_value_type();
                    while i < reachable.size() {
                        // Uninhabitated types can only occur in unreachable code e.g. as a
                        // result of an always failing cast. Still reachability tracking might
                        // in some cases miss that a block becomes unreachable, so we still
                        // check for uninhabited in the if below.
                        // DCHECK_IMPLIES(reachable[i], !predecessors[i].is_uninhabited());
                        if *reachable.index(i) && !predecessors.index(i).is_uninhabited() {
                            first = *predecessors.index(i);
                            i += 1;
                            break;
                        }
                        i = i.wrapping_add(1);
                    }
                    let mut res = first;
                    while i < reachable.size() {
                        'next: {
                            if !*reachable.index(i) {
                                // Skip unreachable predecessors.
                                break 'next;
                            }
                            let type_ = *predecessors.index(i);
                            // Uninhabitated types can only occur in unreachable code e.g. as a
                            // result of an always failing cast. Still reachability tracking might
                            // in some cases miss that a block becomes unreachable, so we still
                            // check for uninhabited in the if below.
                            rt::dcheck!(!type_.base.is_uninhabited());
                            if type_.is_uninhabited() {
                                break 'next;
                            }
                            *types_are_equivalent.m() &= first.eq(type_);
                            if res.eq(ValueType::new()) || type_.eq(ValueType::new()) {
                                res = ValueType::new();
                            } else {
                                res = union_(res, type_, self.module).type_;
                            }
                        }
                        i += 1;
                    }
                    res
                }
            },
            Ptr::to(&mut NoChangeCallback { _empty: 0 }),
        );
        !types_are_equivalent
    }

    /// Updates the knowledge in the side table about the type of {object},
    /// returning the previous known type. Returns bottom if the refined type is
    /// uninhabited. In this case the operation shall always trap.
    pub unsafe fn refine_type_knowledge(
        &self,
        mut object: OpIndex,
        new_type: ValueType,
        op: Ptr<Operation>,
    ) -> ValueType {
        rt::dcheck!(!self.current_block.is_null());
        object = self.resolve_aliases(object);
        let previous_value = self.types_table.get(object);
        let intersection_type: ValueType = if previous_value.eq(ValueType::new()) {
            new_type
        } else {
            intersection(previous_value, new_type, self.module).type_
        };
        if intersection_type.eq(previous_value) {
            return previous_value;
        }
        if V8_FLAGS.trace_wasm_typer.to_value() {
            rt::temp!(t, string);
            printf(
                c"[b%u%s] #%u(%s): Refine type for object #%u(%s) -> %s%s\n".p(),
                rt::va!(
                    self.current_block.index().id(),
                    if !self.is_reachable(self.current_block) { c"u".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                    self.graph.index(op).id(),
                    opcode_name(op.opcode),
                    object.id(),
                    opcode_name(self.graph.get_mut(object).opcode),
                    ({
                        intersection_type.name(t.p());
                        t.live()
                    })
                    .c_str(),
                    if intersection_type.is_uninhabited() {
                        c" (unreachable!)".p()
                    } else {
                        Ptr::new(rt::EMPTY.as_ptr())
                    }
                ),
            );
        }
        self.types_table.set(object, intersection_type);
        if intersection_type.is_uninhabited() {
            // After this instruction all other instructions in the current block are
            // unreachable.
            self.block_is_unreachable.add(self.current_block.index().id() as i32);
            // Return bottom to indicate that the operation `op` shall always trap.
            return WASM_BOTTOM.to_value_type();
        }
        previous_value
    }

    /// Updates the knowledge in the side table to be a non-nullable type for
    /// {object}, returning the previous known type. Returns bottom if the refined
    /// type is uninhabited. In this case the operation shall always trap.
    pub unsafe fn refine_type_knowledge_not_null(&self, mut object: OpIndex, op: Ptr<Operation>) -> ValueType {
        object = self.resolve_aliases(object);
        let previous_value = self.types_table.get(object);
        if previous_value.is_non_nullable() {
            return previous_value;
        }
        let not_null_type = previous_value.as_non_null();
        if V8_FLAGS.trace_wasm_typer.to_value() {
            rt::temp!(t, string);
            printf(
                c"[b%u%s] #%u(%s): Refine type for object #%u(%s) -> %s%s\n".p(),
                rt::va!(
                    self.current_block.index().id(),
                    if !self.is_reachable(self.current_block) { c"u".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                    self.graph.index(op).id(),
                    opcode_name(op.opcode),
                    object.id(),
                    opcode_name(self.graph.get_mut(object).opcode),
                    ({
                        not_null_type.name(t.p());
                        t.live()
                    })
                    .c_str(),
                    if not_null_type.is_uninhabited() { c" (unreachable!)".p() } else { Ptr::new(rt::EMPTY.as_ptr()) }
                ),
            );
        }
        self.types_table.set(object, not_null_type);
        if not_null_type.is_uninhabited() {
            // After this instruction all other instructions in the current block are
            // unreachable.
            self.block_is_unreachable.add(self.current_block.index().id() as i32);
            // Return bottom to indicate that the operation `op` shall always trap.
            return WASM_BOTTOM.to_value_type();
        }
        previous_value
    }

    pub unsafe fn resolve_aliases(&self, mut object: OpIndex) -> OpIndex {
        loop {
            let op = self.graph.get_mut(object);
            match op.opcode {
                Opcode::WasmTypeCast => {
                    object = (*op).cast::<WasmTypeCastOp>().object().base;
                }
                Opcode::AssertNotNull => {
                    object = (*op).cast::<AssertNotNullOp>().object().base;
                }
                Opcode::WasmTypeAnnotation => {
                    object = (*op).cast::<WasmTypeAnnotationOp>().value().base;
                }
                _ => return object,
            }
        }
    }

    /// Returns the reachability status of a block. For any predecessor, this marks
    /// whether the *end* of the block is reachable, for the current block it marks
    /// whether the current instruction is reachable. (For successors the
    /// reachability is unknown.)
    pub unsafe fn is_reachable(&self, block: Ptr<Block>) -> bool {
        !self.block_is_unreachable.contains(block.index().id() as i32)
    }

    pub unsafe fn get_resolved_type(&self, object: OpIndex) -> ValueType {
        self.types_table.get(self.resolve_aliases(object))
    }
}
