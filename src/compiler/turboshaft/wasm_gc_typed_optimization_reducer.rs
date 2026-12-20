// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-gc-typed-optimization-reducer.cc, src/compiler/turboshaft/wasm-gc-typed-optimization-reducer.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::base::enum_set::EnumSet_ConfigFlags_i8;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{SmallVector_Block_ptr_8, SmallVector_Snapshot_8, SmallVector_bool_8};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::{
    VectorOf_SmallVector_Snapshot_8_ref, VectorOf_SmallVector_bool_8_ref, VectorOf_bool, Vector_const_ValueType,
    Vector_const_bool, base_VectorOf_Snapshot_initializer_list_Snapshot_265_f39b3, base_Vector_const_Snapshot_215e4,
};
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::branch_hint;
use crate::src::compiler::common_operator::trap_id;
use crate::src::compiler::turboshaft::analyzer_iterator::AnalyzerIterator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_09ac, AssemblerOpInterface_09ac_ControlFlowHelper_IfState, Assembler_GraphVisitor_a13d,
    ConditionWithHint, EmitProjectionReducer_18ee,
};
use crate::src::compiler::turboshaft::call_descriptors_util::CallDescriptorBuilder_NoArguments;
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor_2eb8;
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OpIndexIterator, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Word32_u32, OpIndex, OptionalV_EagerFrameState, OptionalV_Map, OptionalV_WasmTrustedInstanceData, V_Any,
    V_FixedArray, V_None_, V_Object, V_Word32,
};
use crate::src::compiler::turboshaft::loop_finder::LoopFinder;
use crate::src::compiler::turboshaft::operations::{
    AnyConvertExternOp, ArrayAtomicRMWOp, ArrayGetOp, ArrayLengthOp, AssertNotNullOp, BranchOp, ExternConvertAnyOp,
    GlobalGetOp, GotoOp, IsNullOp, LoadOp_Kind, NullOp, OpcodeName, Operation, OperationT_BranchOp, OperationT_PhiOp,
    ParameterOp, PhiOp, StructAtomicRMWOp, StructGetOp, StructSetOp, WasmAllocateArrayOp, WasmAllocateStructOp,
    WasmRefFuncOp, WasmTypeAnnotationOp, WasmTypeCastOp, WasmTypeCheckOp, opcode,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::sidetable::{
    FixedBlockSidetable_MaybeSnapshot, FixedSidetable_MaybeSnapshot_BlockIndex,
};
use crate::src::compiler::turboshaft::snapshot_table::{
    NoChangeCallback, SnapshotTableKey_ValueType_NoKeyData, SnapshotTable_ValueType,
    SnapshotTable_ValueType_MaybeSnapshot, SnapshotTable_ValueType_Snapshot,
};
use crate::src::compiler::turboshaft::snapshot_table_opindex::SparseOpIndexSnapshotTable_ValueType;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_5133;
use crate::src::compiler::turboshaft::utils::ShouldSkipOptimizationStep;
use crate::src::compiler::wasm_compiler_definitions::{
    GetExactness, WasmTypeCheckConfig, kExactMatchOnly, kWithNullCheck, kWithoutNullCheck,
};
use crate::src::copies::base::iterator::iterator_range_OpIndexIterator;
use crate::src::copies::lib::__algorithm::reverse::{
    __Cr_reverse_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_54_4e761, reverse_bool_ptr,
};
use crate::src::copies::lib::__vector::vector::vector_WasmFunction;
use crate::src::copies::lib::initializer_list::{initializer_list_bool, std__initializer_list_Snapshot_e85c6};
use crate::src::copies::lib::unordered_map::unordered_map_OpIndex_5fec;
use crate::src::flags::flags::v8_flags;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::utils::PrintF;
use crate::src::wasm::struct_types::{StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    Exactness, ValueType, ValueTypeBase, generic_kind, kAnySubtype, kExact, kNullable, kWasmBottom, ref_type_kind,
};
use crate::src::wasm::wasm_linkage::kWasmInstanceDataParameterIndex;
use crate::src::wasm::wasm_module::{TypeDefinition, WasmModule};
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::wasm::wasm_subtyping::{
    EquivalentIndices, HeapTypesUnrelated, Intersection, IsHeapSubtypeOf, IsSameTypeHierarchy,
    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr, ToNullSentinel, ToTopType, TypeInModule, Union,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneUnorderedMap_OpIndex_ValueType;

impl WasmGCTypeAnalyzer {
    pub unsafe fn Run(this: *mut Self) {
        rt::large!(loop_finder, LoopFinder);
        LoopFinder::ctor(loop_finder, (*this).phase_zone_, (*this).graph_, EnumSet_ConfigFlags_i8::new());
        let _loop_finder = rt::guard(loop_finder);
        let mut iterator = rt::room!(AnalyzerIterator);
        AnalyzerIterator::ctor(&raw mut iterator, (*this).phase_zone_, (*this).graph_, loop_finder);
        let _iterator = rt::guard(&raw mut iterator);
        while AnalyzerIterator::HasNext(&raw const iterator) {
            let block: *const Block = AnalyzerIterator::Next(&raw mut iterator);
            Self::ProcessBlock(this, block);
            // Finish snapshot.
            *FixedSidetable_MaybeSnapshot_BlockIndex::op_index(
                &raw mut (*this).block_to_snapshot_.base,
                Block::index(block),
            ) = SnapshotTable_ValueType_MaybeSnapshot::new_Snapshot(SnapshotTable_ValueType::Seal(
                &raw mut (*this).types_table_.base,
            ));
            // Consider re-processing for loops.
            let last =
                Operation::TryCast_GotoOp(Block::turboshaft_LastOperation_Graph_ref_const_70277(block, (*this).graph_))
                    as *const GotoOp;
            if !last.is_null() {
                if Self::IsReachable(this, block)
                    && Block::IsLoop((*last).destination)
                    && Block::LastPredecessor((*last).destination) as *const Block == block
                {
                    if (*v8_flags.p()).trace_wasm_typer.to_bool() {
                        PrintF(
                            c"[b%u] Reprocessing loop header b%u at backedge #%u\n".as_ptr(),
                            rt::va!(
                                Block::index(block).id(),
                                Block::index((*last).destination).id(),
                                Graph::Index(
                                    (*this).graph_,
                                    Block::turboshaft_LastOperation_Graph_ref_const_70277(block, (*this).graph_)
                                )
                                .id()
                            ),
                        );
                    }
                    let loop_header: *const Block = (*last).destination;
                    // Create a merged snapshot state for the forward- and backedge and
                    // process all operations inside the loop header.
                    Self::ProcessBlock(this, loop_header);
                    let old_snapshot: SnapshotTable_ValueType_Snapshot =
                        (*FixedSidetable_MaybeSnapshot_BlockIndex::op_index(
                            &raw mut (*this).block_to_snapshot_.base,
                            Block::index(loop_header),
                        ))
                        .value();
                    let snapshot = SnapshotTable_ValueType::Seal(&raw mut (*this).types_table_.base);
                    // TODO(14108): The snapshot isn't needed at all, we only care about the
                    // information if two snapshots are equivalent. Unfortunately, currently
                    // this can only be answered by creating a merge snapshot.
                    let needs_revisit = Self::CreateMergeSnapshot_Vector_const_Snapshot(
                        this,
                        base_VectorOf_Snapshot_initializer_list_Snapshot_265_f39b3(
                            std__initializer_list_Snapshot_e85c6 {
                                __begin_: &[old_snapshot, snapshot] as *const [SnapshotTable_ValueType_Snapshot; 2]
                                    as *const SnapshotTable_ValueType_Snapshot,
                                __size_: 2,
                            },
                        ),
                        VectorOf_bool(initializer_list_bool {
                            __begin_: &[true, true] as *const [bool; 2] as *const bool,
                            __size_: 2,
                        }),
                    );
                    SnapshotTable_ValueType::Seal(&raw mut (*this).types_table_.base);
                    if (*v8_flags.p()).trace_wasm_typer.to_bool() {
                        PrintF(
                            c"[b%u] Loop header b%u reprocessed at backedge #%u: %s\n".as_ptr(),
                            rt::va!(
                                Block::index(block).id(),
                                Block::index((*last).destination).id(),
                                Graph::Index(
                                    (*this).graph_,
                                    Block::turboshaft_LastOperation_Graph_ref_const_70277(block, (*this).graph_)
                                )
                                .id(),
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
                        *FixedSidetable_MaybeSnapshot_BlockIndex::op_index(
                            &raw mut (*this).block_to_snapshot_.base,
                            Block::index(loop_header),
                        ) = SnapshotTable_ValueType_MaybeSnapshot::new_Snapshot(snapshot);
                        if Block::index(block).op_ne(Block::index(loop_header)) {
                            // This will push the successors of the loop header to the iterator
                            // stack, so the loop body will be visited in the next iteration.
                            AnalyzerIterator::MarkLoopForRevisitSkipHeader(&raw mut iterator);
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
                            AnalyzerIterator::MarkLoopForRevisit(&raw mut iterator);
                        }
                    }
                }
            }
        }
    }

    pub unsafe fn ProcessBlock(this: *mut Self, block: *const Block) {
        (*this).current_block_ = block;
        Self::StartNewSnapshotFor(this, block);
        Self::ProcessOperations(this, block);
        (*this).current_block_ = std::ptr::null::<Block>();
    }

    pub unsafe fn StartNewSnapshotFor(this: *mut Self, block: *const Block) {
        (*this).is_first_loop_header_evaluation_ = false;
        // Reset reachability information. This can be outdated in case of loop
        // revisits. Below the reachability is calculated again and potentially
        // re-added.
        let block_was_previously_reachable = Self::IsReachable(this, block);
        if !block_was_previously_reachable {
            if (*v8_flags.p()).trace_wasm_typer.to_bool() {
                PrintF(
                    c"[b%u] Removing unreachable flag as block is re-evaluated\n".as_ptr(),
                    rt::va!(Block::index(block).id()),
                );
            }
        }
        BitVector::Remove(&raw mut (*this).block_is_unreachable_, Block::index(block).id() as i32);
        // Start new snapshot based on predecessor information.
        if Block::HasPredecessors(block) as i32 == 0 {
            SnapshotTable_ValueType::StartNewSnapshot_NoChangeCallback_initializer_list_Snapshot(
                &raw mut (*this).types_table_.base,
                std__initializer_list_Snapshot_e85c6::new(),
                &NoChangeCallback { _empty: 0 },
            );
        } else if Block::IsLoop(block) {
            let forward_predecessor: *const Block = Block::NeighboringPredecessor(Block::LastPredecessor(block));
            if !Self::IsReachable(this, forward_predecessor) {
                if (*v8_flags.p()).trace_wasm_typer.to_bool() {
                    PrintF(
                        c"[b%uu] Loop unreachable as forward predecessor b%u is unreachable\n".as_ptr(),
                        rt::va!(Block::index(block).id(), Block::index(forward_predecessor).id()),
                    );
                }
                BitVector::Add(&raw mut (*this).block_is_unreachable_, Block::index(block).id() as i32);
            }
            let back_edge_snap = *FixedSidetable_MaybeSnapshot_BlockIndex::op_index(
                &raw mut (*this).block_to_snapshot_.base,
                Block::index(Block::LastPredecessor(block)),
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
                Self::CreateMergeSnapshot(this, block);
            } else {
                if (*v8_flags.p()).trace_wasm_typer.to_bool() {
                    PrintF(
                        c"[b%u%s] First loop header evaluation: Ignoring all backedges on phis\n".as_ptr(),
                        rt::va!(
                            Block::index(block).id(),
                            if !Self::IsReachable(this, (*this).current_block_) {
                                c"u".as_ptr()
                            } else {
                                rt::EMPTY.as_ptr()
                            }
                        ),
                    );
                }
                (*this).is_first_loop_header_evaluation_ = true;
                let forward_edge_snap: SnapshotTable_ValueType_Snapshot =
                    (*FixedSidetable_MaybeSnapshot_BlockIndex::op_index(
                        &raw mut (*this).block_to_snapshot_.base,
                        Block::index(forward_predecessor),
                    ))
                    .value();
                SnapshotTable_ValueType::StartNewSnapshot_NoChangeCallback(
                    &raw mut (*this).types_table_.base,
                    forward_edge_snap,
                    &NoChangeCallback { _empty: 0 },
                );
            }
        } else if Block::IsBranchTarget(block) {
            let predecessor: *const Block = Block::LastPredecessor(block);
            SnapshotTable_ValueType::StartNewSnapshot_NoChangeCallback(
                &raw mut (*this).types_table_.base,
                (*FixedSidetable_MaybeSnapshot_BlockIndex::op_index(
                    &raw mut (*this).block_to_snapshot_.base,
                    Block::index(predecessor),
                ))
                .value(),
                &NoChangeCallback { _empty: 0 },
            );
            if !Self::IsReachable(this, predecessor) {
                if (*v8_flags.p()).trace_wasm_typer.to_bool() {
                    PrintF(
                        c"[b%uu] Block unreachable as sole predecessor b%u is unreachable\n".as_ptr(),
                        rt::va!(Block::index(block).id(), Block::index(predecessor).id()),
                    );
                }
                BitVector::Add(&raw mut (*this).block_is_unreachable_, Block::index(block).id() as i32);
            }
            let branch: *const BranchOp = {
                rt::large_temp!(t_1, SmallVector_Block_ptr_8);
                Block::Predecessors(t_1.p(), block);
                Operation::TryCast_BranchOp(Block::turboshaft_LastOperation_Graph_ref_const_70277(
                    *SmallVector_Block_ptr_8::op_index(t_1.live(), 0),
                    (*this).graph_,
                ))
            };
            if !branch.is_null() {
                Self::ProcessBranchOnTarget(this, branch, block);
            }
        } else {
            Self::CreateMergeSnapshot(this, block);
        }
    }

    pub unsafe fn ProcessOperations(this: *mut Self, block: *const Block) {
        let range_1 = Graph::OperationIndices((*this).graph_, block);
        let mut begin_1 = iterator_range_OpIndexIterator::begin(&raw const range_1);
        let end_1 = iterator_range_OpIndexIterator::end(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op_idx: OpIndex = begin_1.op_deref();
            let op: *mut Operation = Graph::Get((*this).graph_, op_idx);
            match (*op).opcode {
                opcode::kWasmTypeCast => {
                    Self::ProcessTypeCast(this, Operation::Cast_WasmTypeCastOp(op));
                }
                opcode::kWasmTypeCheck => {
                    Self::ProcessTypeCheck(this, Operation::Cast_WasmTypeCheckOp(op));
                }
                opcode::kAssertNotNull => {
                    Self::ProcessAssertNotNull(this, Operation::Cast_AssertNotNullOp(op));
                }
                opcode::kNull => {
                    Self::ProcessNull(this, Operation::Cast_NullOp(op));
                }
                opcode::kIsNull => {
                    Self::ProcessIsNull(this, Operation::Cast_IsNullOp(op));
                }
                opcode::kAnyConvertExtern => {
                    Self::ProcessAnyConvertExtern(this, Operation::Cast_AnyConvertExternOp(op));
                }
                opcode::kExternConvertAny => {
                    Self::ProcessExternConvertAny(this, Operation::Cast_ExternConvertAnyOp(op));
                }
                opcode::kParameter => {
                    Self::ProcessParameter(this, Operation::Cast_ParameterOp(op));
                }
                opcode::kStructGet => {
                    Self::ProcessStructGet(this, Operation::Cast_StructGetOp(op));
                }
                opcode::kStructSet => {
                    Self::ProcessStructSet(this, Operation::Cast_StructSetOp(op));
                }
                opcode::kStructAtomicRMW => {
                    Self::ProcessStructAtomicRMW(this, Operation::Cast_StructAtomicRMWOp(op));
                }
                opcode::kArrayGet => {
                    Self::ProcessArrayGet(this, Operation::Cast_ArrayGetOp(op));
                }
                opcode::kArrayLength => {
                    Self::ProcessArrayLength(this, Operation::Cast_ArrayLengthOp(op));
                }
                opcode::kArrayAtomicRMW => {
                    Self::ProcessArrayAtomicRMW(this, Operation::Cast_ArrayAtomicRMWOp(op));
                }
                opcode::kGlobalGet => {
                    Self::ProcessGlobalGet(this, Operation::Cast_GlobalGetOp(op));
                }
                opcode::kWasmRefFunc => {
                    Self::ProcessRefFunc(this, Operation::Cast_WasmRefFuncOp(op));
                }
                opcode::kWasmAllocateArray => {
                    Self::ProcessAllocateArray(this, Operation::Cast_WasmAllocateArrayOp(op));
                }
                opcode::kWasmAllocateStruct => {
                    Self::ProcessAllocateStruct(this, Operation::Cast_WasmAllocateStructOp(op));
                }
                opcode::kPhi => {
                    Self::ProcessPhi(this, Operation::Cast_PhiOp(op));
                }
                opcode::kWasmTypeAnnotation => {
                    Self::ProcessTypeAnnotation(this, Operation::Cast_WasmTypeAnnotationOp(op));
                }
                _ => {}
            }
            Graph_OpIndexIterator::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn ProcessTypeCast(this: *mut Self, type_cast: *const WasmTypeCastOp) {
        let object = WasmTypeCastOp::object(type_cast);
        let target_type = (*type_cast).config.to;
        let known_input_type =
            Self::RefineTypeKnowledge(this, object.base, target_type, &raw const (*type_cast).base.base);
        *unordered_map_OpIndex_5fec::op_index(
            &raw mut (*this).input_type_map_.base,
            &mut Graph::Index((*this).graph_, &raw const (*type_cast).base.base),
        ) = known_input_type;
    }

    pub unsafe fn ProcessTypeCheck(this: *mut Self, type_check: *const WasmTypeCheckOp) {
        let type_ = Self::GetResolvedType(this, WasmTypeCheckOp::object(type_check).base);
        *unordered_map_OpIndex_5fec::op_index(
            &raw mut (*this).input_type_map_.base,
            &mut Graph::Index((*this).graph_, &raw const (*type_check).base.base),
        ) = type_;
    }

    pub unsafe fn ProcessAssertNotNull(this: *mut Self, assert_not_null: *const AssertNotNullOp) {
        let object = AssertNotNullOp::object(assert_not_null);
        let new_type: ValueType = (*assert_not_null).type_.AsNonNull();
        let known_input_type =
            Self::RefineTypeKnowledge(this, object.base, new_type, &raw const (*assert_not_null).base.base);
        *unordered_map_OpIndex_5fec::op_index(
            &raw mut (*this).input_type_map_.base,
            &mut Graph::Index((*this).graph_, &raw const (*assert_not_null).base.base),
        ) = known_input_type;
    }

    pub unsafe fn ProcessIsNull(this: *mut Self, is_null: *const IsNullOp) {
        *unordered_map_OpIndex_5fec::op_index(
            &raw mut (*this).input_type_map_.base,
            &mut Graph::Index((*this).graph_, &raw const (*is_null).base.base.base),
        ) = Self::GetResolvedType(this, IsNullOp::object(is_null).base);
    }

    pub unsafe fn ProcessAnyConvertExtern(this: *mut Self, op: *const AnyConvertExternOp) {
        let input_type = Self::GetResolvedType(this, AnyConvertExternOp::object(op).base);
        *unordered_map_OpIndex_5fec::op_index(
            &raw mut (*this).input_type_map_.base,
            &mut Graph::Index((*this).graph_, &raw const (*op).base.base.base),
        ) = input_type;
        if input_type.op_eq(ValueType::new()) {
            return;
        }
        let result_type: ValueType = if input_type.base.is_uninhabited() {
            kWasmBottom.base.to_ValueType()
        } else {
            ValueType::Generic(generic_kind::kAny, input_type.base.nullability(), (*op).is_shared)
        };
        Self::RefineTypeKnowledge(
            this,
            Graph::Index((*this).graph_, &raw const (*op).base.base.base),
            result_type,
            &raw const (*op).base.base.base,
        );
    }

    pub unsafe fn ProcessExternConvertAny(this: *mut Self, op: *const ExternConvertAnyOp) {
        let input_type = Self::GetResolvedType(this, ExternConvertAnyOp::object(op).base);
        *unordered_map_OpIndex_5fec::op_index(
            &raw mut (*this).input_type_map_.base,
            &mut Graph::Index((*this).graph_, &raw const (*op).base.base.base),
        ) = input_type;
        if input_type.op_eq(ValueType::new()) {
            return;
        }
        let result_type: ValueType = if input_type.base.is_uninhabited() {
            kWasmBottom.base.to_ValueType()
        } else {
            ValueType::Generic(generic_kind::kExtern, input_type.base.nullability(), input_type.base.is_shared())
        };
        Self::RefineTypeKnowledge(
            this,
            Graph::Index((*this).graph_, &raw const (*op).base.base.base),
            result_type,
            &raw const (*op).base.base.base,
        );
    }

    // In the JS-to-Wasm inlining pipeline, the entry-point is a JS function, so
    // `signature_` (the Wasm signature of the compiled function) is null.
    // The ParameterOp nodes represent the outer JS arguments, not the inlined
    // Wasm function's parameters (which have been replaced by the arguments
    // passed at the inlined call sites). Therefore, we cannot type the outer JS
    // parameters using a Wasm signature, and we skip them. Type information
    // will instead propagate from typed operations inside the inlined Wasm
    // bodies (like casts, struct.get, etc.).
    pub unsafe fn ProcessParameter(this: *mut Self, parameter: *const ParameterOp) {
        if (*this).signature_.is_null() {
            return;
        }
        if (*parameter).parameter_index != kWasmInstanceDataParameterIndex {
            Self::RefineTypeKnowledge(
                this,
                Graph::Index((*this).graph_, &raw const (*parameter).base.base.base),
                FunctionSig::GetParam((*this).signature_, (*parameter).parameter_index.wrapping_sub(1) as usize),
                &raw const (*parameter).base.base.base,
            );
        }
    }

    pub unsafe fn ProcessStructGet(this: *mut Self, struct_get: *const StructGetOp) {
        // struct.get performs a null check.
        let type_ = Self::RefineTypeKnowledgeNotNull(
            this,
            StructGetOp::object(struct_get).base,
            &raw const (*struct_get).base.base,
        );
        *unordered_map_OpIndex_5fec::op_index(
            &raw mut (*this).input_type_map_.base,
            &mut Graph::Index((*this).graph_, &raw const (*struct_get).base.base),
        ) = type_;
        let mut new_type = ValueType::new();
        if type_.base.is_uninhabited() {
            new_type = kWasmBottom.base.to_ValueType();
        } else if StructGetOp::is_get_desc(struct_get) {
            // Descriptor load.
            let type_def: *const TypeDefinition = WasmModule::type_((*this).module_, (*struct_get).type_index);
            // Exactness is only propagated if the actual type of the struct
            // exactly matches the type immediate.
            let mut exactness: Exactness = type_.base.exactness();
            if type_.base.is_none_or_bottom() {
                // Subsumption dictates that get_desc(none) <: get_desc(exact $s).
                exactness = kExact;
            } else if type_.base.has_index()
                && !EquivalentIndices(type_.ref_index(), (*struct_get).type_index, (*this).module_)
            {
                exactness = kAnySubtype;
            }
            new_type =
                ValueType::Ref(WasmModule::heap_type((*this).module_, (*type_def).descriptor)).AsExact(exactness);
        } else {
            // Regular field load.
            new_type = StructType::field((*struct_get).type_, (*struct_get).field_index as u32).Unpacked();
        }
        Self::RefineTypeKnowledge(
            this,
            Graph::Index((*this).graph_, &raw const (*struct_get).base.base),
            new_type,
            &raw const (*struct_get).base.base,
        );
    }

    pub unsafe fn ProcessStructSet(this: *mut Self, struct_set: *const StructSetOp) {
        // struct.set performs a null check.
        let type_ = Self::RefineTypeKnowledgeNotNull(
            this,
            StructSetOp::object(struct_set).base,
            &raw const (*struct_set).base.base,
        );
        *unordered_map_OpIndex_5fec::op_index(
            &raw mut (*this).input_type_map_.base,
            &mut Graph::Index((*this).graph_, &raw const (*struct_set).base.base),
        ) = type_;
    }

    pub unsafe fn ProcessStructAtomicRMW(this: *mut Self, struct_atomic_rmw: *const StructAtomicRMWOp) {
        // Struct atomic-rmw operations perform a null check.
        let type_ = Self::RefineTypeKnowledgeNotNull(
            this,
            StructAtomicRMWOp::object(struct_atomic_rmw).base,
            &raw const (*struct_atomic_rmw).base.base,
        );
        *unordered_map_OpIndex_5fec::op_index(
            &raw mut (*this).input_type_map_.base,
            &mut Graph::Index((*this).graph_, &raw const (*struct_atomic_rmw).base.base),
        ) = type_;
        let mut new_type = ValueType::new();
        if type_.base.is_uninhabited() {
            new_type = kWasmBottom.base.to_ValueType();
        } else {
            new_type =
                StructType::field((*struct_atomic_rmw).type_, (*struct_atomic_rmw).field_index as u32).Unpacked();
        }
        Self::RefineTypeKnowledge(
            this,
            Graph::Index((*this).graph_, &raw const (*struct_atomic_rmw).base.base),
            new_type,
            &raw const (*struct_atomic_rmw).base.base,
        );
    }

    pub unsafe fn ProcessArrayGet(this: *mut Self, array_get: *const ArrayGetOp) {
        // array.get traps on null. (Typically already on the array length access
        // needed for the bounds check.)
        Self::RefineTypeKnowledgeNotNull(
            this,
            ArrayGetOp::array(array_get).base,
            &raw const (*array_get).base.base.base,
        );
        // The result type is at least the static array element type.
        Self::RefineTypeKnowledge(
            this,
            Graph::Index((*this).graph_, &raw const (*array_get).base.base.base),
            (*(*array_get).array_type).element_type().Unpacked(),
            &raw const (*array_get).base.base.base,
        );
    }

    pub unsafe fn ProcessArrayLength(this: *mut Self, array_length: *const ArrayLengthOp) {
        // array.len performs a null check.
        let type_ = Self::RefineTypeKnowledgeNotNull(
            this,
            ArrayLengthOp::array(array_length).base,
            &raw const (*array_length).base.base,
        );
        *unordered_map_OpIndex_5fec::op_index(
            &raw mut (*this).input_type_map_.base,
            &mut Graph::Index((*this).graph_, &raw const (*array_length).base.base),
        ) = type_;
    }

    pub unsafe fn ProcessArrayAtomicRMW(this: *mut Self, array_atomic_rmw: *const ArrayAtomicRMWOp) {
        // Array atomic-rmw operations trap on null. (Typically already on the array
        // length access needed for the bounds check.)
        Self::RefineTypeKnowledgeNotNull(
            this,
            ArrayAtomicRMWOp::array(array_atomic_rmw).base,
            &raw const (*array_atomic_rmw).base.base,
        );
        // The result type is at least the static array element type.
        Self::RefineTypeKnowledge(
            this,
            Graph::Index((*this).graph_, &raw const (*array_atomic_rmw).base.base),
            (*array_atomic_rmw).element_type.Unpacked(),
            &raw const (*array_atomic_rmw).base.base,
        );
    }

    pub unsafe fn ProcessGlobalGet(this: *mut Self, global_get: *const GlobalGetOp) {
        Self::RefineTypeKnowledge(
            this,
            Graph::Index((*this).graph_, &raw const (*global_get).base.base.base),
            (*(*global_get).global).type_,
            &raw const (*global_get).base.base.base,
        );
    }

    pub unsafe fn ProcessRefFunc(this: *mut Self, ref_func: *const WasmRefFuncOp) {
        let sig_index = (*vector_WasmFunction::op_index_const(
            &raw const (*(*this).module_).functions,
            (*ref_func).function_index as usize,
        ))
        .sig_index;
        let mut type_ = ValueType::Ref(WasmModule::heap_type((*this).module_, sig_index));
        if (*ref_func).function_index >= (*(*this).module_).num_imported_functions
            || (*vector_WasmFunction::op_index_const(
                &raw const (*(*this).module_).functions,
                (*ref_func).function_index as usize,
            ))
            .exact
        {
            type_ = type_.AsExact(kExact);
        }
        Self::RefineTypeKnowledge(
            this,
            Graph::Index((*this).graph_, &raw const (*ref_func).base.base.base),
            type_,
            &raw const (*ref_func).base.base.base,
        );
    }

    pub unsafe fn ProcessAllocateArray(this: *mut Self, allocate_array: *const WasmAllocateArrayOp) {
        let type_index =
            (*Operation::Cast_RttCanonOp(Graph::Get((*this).graph_, WasmAllocateArrayOp::rtt(allocate_array).base)))
                .type_index;
        Self::RefineTypeKnowledge(
            this,
            Graph::Index((*this).graph_, &raw const (*allocate_array).base.base.base),
            ValueType::Ref(WasmModule::heap_type((*this).module_, type_index)).AsExact(kExact),
            &raw const (*allocate_array).base.base.base,
        );
    }

    pub unsafe fn ProcessAllocateStruct(this: *mut Self, allocate_struct: *const WasmAllocateStructOp) {
        Self::RefineTypeKnowledge(
            this,
            Graph::Index((*this).graph_, &raw const (*allocate_struct).base.base.base),
            ValueType::Ref_ModuleTypeIndex(
                (*allocate_struct).type_index,
                StructTypeBase::is_shared((*allocate_struct).struct_type as *const StructTypeBase),
                ref_type_kind::kStruct,
            )
            .AsExact(kExact),
            &raw const (*allocate_struct).base.base.base,
        );
    }

    pub unsafe fn GetTypeForPhiInput(this: *mut Self, phi: *const PhiOp, input_index: i32) -> ValueType {
        SparseOpIndexSnapshotTable_ValueType::GetPredecessorValue(
            &raw mut (*this).types_table_,
            Self::ResolveAliases(
                this,
                OperationT_PhiOp::input(phi as *const OperationT_PhiOp, input_index as usize).base,
            ),
            input_index,
        )
    }

    pub unsafe fn ProcessPhi(this: *mut Self, phi: *const PhiOp) {
        if (*this).is_first_loop_header_evaluation_ {
            // We don't know anything about the backedge yet, so we only use the
            // forward edge. We will revisit the loop header again once the block with
            // the back edge is evaluated.
            Self::RefineTypeKnowledge(
                this,
                Graph::Index((*this).graph_, &raw const (*phi).base.base),
                Self::GetResolvedType(this, OperationT_PhiOp::input(phi as *const OperationT_PhiOp, 0).base),
                &raw const (*phi).base.base,
            );
            return;
        }
        let mut union_type = Self::GetTypeForPhiInput(this, phi, 0);
        if union_type.op_eq(ValueType::new()) {
            return;
        }
        for i in 1..(*phi).base.base.input_count as i32 {
            let input_type = Self::GetTypeForPhiInput(this, phi, i);
            if input_type.op_eq(ValueType::new()) {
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
                union_type = Union(union_type, input_type, (*this).module_).type_;
            }
        }
        Self::RefineTypeKnowledge(
            this,
            Graph::Index((*this).graph_, &raw const (*phi).base.base),
            union_type,
            &raw const (*phi).base.base,
        );
        if (*v8_flags.p()).trace_wasm_typer.to_bool() {
            for i in 0..(*phi).base.base.input_count as i32 {
                let input = OperationT_PhiOp::input(phi as *const OperationT_PhiOp, i as usize).base;
                let type_ = Self::GetTypeForPhiInput(this, phi, i);
                if (*v8_flags.p()).trace_wasm_typer.to_bool() {
                    {
                        rt::temp!(t_1, string);
                        PrintF(
                            c"- phi input %d: #%u(%s) -> %s\n".as_ptr(),
                            rt::va!(
                                i,
                                input.id(),
                                OpcodeName((*Graph::Get((*this).graph_, input)).opcode),
                                string::c_str({
                                    ValueTypeBase::name(t_1.p(), &raw const type_.base);
                                    t_1.live()
                                })
                            ),
                        );
                    }
                }
            }
        }
    }

    pub unsafe fn ProcessTypeAnnotation(this: *mut Self, type_annotation: *const WasmTypeAnnotationOp) {
        Self::RefineTypeKnowledge(
            this,
            WasmTypeAnnotationOp::value(type_annotation).base,
            (*type_annotation).type_,
            &raw const (*type_annotation).base.base.base,
        );
    }

    pub unsafe fn ProcessBranchOnTarget(this: *mut Self, branch: *const BranchOp, target: *const Block) {
        let condition: *const Operation = Graph::Get((*this).graph_, BranchOp::condition(branch).base);
        match (*condition).opcode {
            opcode::kWasmTypeCheck => {
                let check: *const WasmTypeCheckOp = Operation::Cast_WasmTypeCheckOp_const(condition);
                if (*branch).if_true as *const Block == target {
                    // It is known from now on that the type is at least the checked one.
                    Self::RefineTypeKnowledge(
                        this,
                        WasmTypeCheckOp::object(check).base,
                        (*check).config.to,
                        &raw const (*branch).base.base.base,
                    );
                } else {
                    let mut type_ = Self::GetResolvedType(this, WasmTypeCheckOp::object(check).base);
                    if IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(type_, (*check).config.to, (*this).module_)
                        && !IsCastToCustomDescriptor((*this).module_, (*check).config)
                    {
                        BitVector::Add(&raw mut (*this).block_is_unreachable_, Block::index(target).id() as i32);
                        if (*v8_flags.p()).trace_wasm_typer.to_bool() {
                            PrintF(
                                c"[b%uu] Block unreachable as #%u(%s) used in #%u(%s) is always true\n".as_ptr(),
                                rt::va!(
                                    Block::index(target).id(),
                                    BranchOp::condition(branch).base.id(),
                                    OpcodeName((*condition).opcode),
                                    Graph::Index((*this).graph_, &raw const (*branch).base.base.base).id(),
                                    OpcodeName(OperationT_BranchOp::opcode)
                                ),
                            );
                        }
                        Self::RefineTypeKnowledge(
                            this,
                            WasmTypeCheckOp::object(check).base,
                            kWasmBottom.base.to_ValueType(),
                            &raw const (*branch).base.base.base,
                        );
                        return;
                    }
                    if !type_.op_eq(ValueType::new()) && !type_.base.is_uninhabited() {
                        if (*check).config.to.base.is_nullable() {
                            type_ = type_.AsNonNull();
                        }
                        if (*check).config.to.base.can_be_i31() {
                            type_ = type_.AsNonI31();
                        }
                        if !IsCastToCustomDescriptor((*this).module_, (*check).config)
                            && IsHeapSubtypeOf(
                                type_.AsNonI31().heap_type(),
                                (*check).config.to.heap_type(),
                                (*this).module_,
                            )
                        {
                            type_ = ToNullSentinel(TypeInModule::new_ValueType(type_, (*this).module_))
                                .AsNullable(type_.base.nullability())
                                .AsCanBeI31(type_.base.can_be_i31());
                        }
                        Self::RefineTypeKnowledge(
                            this,
                            WasmTypeCheckOp::object(check).base,
                            type_,
                            &raw const (*branch).base.base.base,
                        );
                    }
                }
            }
            opcode::kIsNull => {
                let is_null: *const IsNullOp = Operation::Cast_IsNullOp_const(condition);
                if (*branch).if_true as *const Block == target {
                    if Self::GetResolvedType(this, IsNullOp::object(is_null).base).base.is_non_nullable() {
                        BitVector::Add(&raw mut (*this).block_is_unreachable_, Block::index(target).id() as i32);
                        if (*v8_flags.p()).trace_wasm_typer.to_bool() {
                            PrintF(
                                c"[b%uu] Block unreachable as #%u(%s) used in #%u(%s) is always false\n".as_ptr(),
                                rt::va!(
                                    Block::index(target).id(),
                                    BranchOp::condition(branch).base.id(),
                                    OpcodeName((*condition).opcode),
                                    Graph::Index((*this).graph_, &raw const (*branch).base.base.base).id(),
                                    OpcodeName(OperationT_BranchOp::opcode)
                                ),
                            );
                        }
                        Self::RefineTypeKnowledge(
                            this,
                            IsNullOp::object(is_null).base,
                            kWasmBottom.base.to_ValueType(),
                            &raw const (*branch).base.base.base,
                        );
                        return;
                    }
                    Self::RefineTypeKnowledge(
                        this,
                        IsNullOp::object(is_null).base,
                        ToNullSentinel(TypeInModule::new_ValueType((*is_null).type_, (*this).module_)),
                        &raw const (*branch).base.base.base,
                    );
                } else {
                    Self::RefineTypeKnowledge(
                        this,
                        IsNullOp::object(is_null).base,
                        (*is_null).type_.AsNonNull(),
                        &raw const (*branch).base.base.base,
                    );
                }
            }
            _ => {}
        }
    }

    pub unsafe fn ProcessNull(this: *mut Self, null: *const NullOp) {
        let null_type = ToNullSentinel(TypeInModule::new_ValueType((*null).type_, (*this).module_));
        Self::RefineTypeKnowledge(
            this,
            Graph::Index((*this).graph_, &raw const (*null).base.base.base),
            null_type,
            &raw const (*null).base.base.base,
        );
    }

    pub unsafe fn CreateMergeSnapshot(this: *mut Self, block: *const Block) {
        rt::large!(snapshots, SmallVector_Snapshot_8);
        SmallVector_Snapshot_8::ctor(snapshots);
        let _snapshots = rt::guard(snapshots);
        // Unreachable predecessors should be ignored when merging but we can't remove
        // them from the predecessors as that would mess up the phi inputs. Therefore
        // the reachability of the predecessors is passed as a separate list.
        rt::large!(reachable, SmallVector_bool_8);
        SmallVector_bool_8::ctor(reachable);
        let _reachable = rt::guard(reachable);
        let mut all_predecessors_unreachable: bool = true;
        let range_1 = Block::PredecessorsIterable(block);
        let mut begin_1: PredecessorIterator = range_1.begin();
        let end_1: PredecessorIterator = range_1.end();
        while begin_1.op_ne(end_1) {
            let predecessor: *const Block = begin_1.op_deref();
            SmallVector_Snapshot_8::push_back(
                snapshots,
                (*FixedSidetable_MaybeSnapshot_BlockIndex::op_index(
                    &raw mut (*this).block_to_snapshot_.base,
                    Block::index(predecessor),
                ))
                .value(),
            );
            let predecessor_reachable = Self::IsReachable(this, predecessor);
            SmallVector_bool_8::push_back(reachable, predecessor_reachable);
            all_predecessors_unreachable &= !predecessor_reachable;
            PredecessorIterator::op_inc(&raw mut begin_1);
        }
        if all_predecessors_unreachable {
            if (*v8_flags.p()).trace_wasm_typer.to_bool() {
                PrintF(
                    c"[b%u] Block unreachable as all predecessors are unreachable\n".as_ptr(),
                    rt::va!(Block::index(block).id()),
                );
            }
            BitVector::Add(&raw mut (*this).block_is_unreachable_, Block::index(block).id() as i32);
        } else if (*v8_flags.p()).trace_wasm_typer.to_bool() {
            rt::large!(str_, stringstream);
            stringstream::ctor(str_);
            let _str = rt::guard(str_);
            let mut i: usize = 0;
            let range_2 = Block::PredecessorsIterable(block);
            let mut begin_2: PredecessorIterator = range_2.begin();
            let end_2: PredecessorIterator = range_2.end();
            while begin_2.op_ne(end_2) {
                let predecessor: *const Block = begin_2.op_deref();
                if i != 0 {
                    op_shl_char_traits_i8_i8_ptr((str_ as *mut u8).add(16) as *mut ostream, c", ".as_ptr());
                }
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(
                        op_shl_char_traits_i8((str_ as *mut u8).add(16) as *mut ostream, b'b' as i8),
                        Block::index(predecessor).id(),
                    ),
                    if *SmallVector_bool_8::op_index(reachable, i) { rt::EMPTY.as_ptr() } else { c"u".as_ptr() },
                );
                i = i.wrapping_add(1);
                PredecessorIterator::op_inc(&raw mut begin_2);
            }
            if (*v8_flags.p()).trace_wasm_typer.to_bool() {
                {
                    rt::temp!(t_1, string);
                    PrintF(
                        c"[b%u] Predecessors reachability: %s\n".as_ptr(),
                        rt::va!(
                            Block::index(block).id(),
                            string::c_str({
                                stringstream::str__const(t_1.p(), str_);
                                t_1.live()
                            })
                        ),
                    );
                }
            }
        }
        // The predecessor snapshots need to be reversed to restore the "original"
        // order of predecessors. (This is used to map phi inputs to their
        // corresponding predecessor.)
        __Cr_reverse_Snapshot_ptr_Snapshot_ptr_Snapshot_ptr_54_4e761(
            SmallVector_Snapshot_8::begin(snapshots),
            SmallVector_Snapshot_8::end(snapshots),
        );
        reverse_bool_ptr(SmallVector_bool_8::begin(reachable), SmallVector_bool_8::end(reachable));
        Self::CreateMergeSnapshot_Vector_const_Snapshot(
            this,
            VectorOf_SmallVector_Snapshot_8_ref(snapshots).to_Vector_const_Snapshot_Snapshot(),
            VectorOf_SmallVector_bool_8_ref(reachable).to_Vector_const_bool_bool(),
        );
    }

    pub unsafe fn CreateMergeSnapshot_Vector_const_Snapshot(
        this: *mut Self,
        predecessors: base_Vector_const_Snapshot_215e4,
        reachable: Vector_const_bool,
    ) -> bool {
        // The merging logic is also used to evaluate if two snapshots are
        // "identical", i.e. the known types for all operations are the same.
        let mut types_are_equivalent: bool = true;
        SnapshotTable_ValueType::StartNewSnapshot_Lambda_NoChangeCallback(
            &raw mut (*this).types_table_.base,
            predecessors,
            &WasmGCTypeAnalyzer_CreateMergeSnapshot_Lambda {
                this_: this,
                types_are_equivalent: &raw mut types_are_equivalent,
                reachable,
            },
            &NoChangeCallback { _empty: 0 },
        );
        !types_are_equivalent
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTypeAnalyzer_CreateMergeSnapshot_Lambda {
    pub this_: *mut WasmGCTypeAnalyzer,
    pub types_are_equivalent: *mut bool,
    pub reachable: Vector_const_bool,
}

impl WasmGCTypeAnalyzer_CreateMergeSnapshot_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: SnapshotTableKey_ValueType_NoKeyData,
        predecessors: Vector_const_ValueType,
    ) -> ValueType {
        let mut i: usize = 0;
        // Initialize the type based on the first reachable predecessor.
        let mut first: ValueType = kWasmBottom.base.to_ValueType();
        while i < (*this).reachable.size() {
            if *(*this).reachable.op_index(i) && !(*predecessors.op_index(i)).base.is_uninhabited() {
                first = *predecessors.op_index(i);
                i = i.wrapping_add(1);
                break;
            }
            i = i.wrapping_add(1);
        }
        let mut res = first;
        while i < (*this).reachable.size() {
            'next: {
                if !*(*this).reachable.op_index(i) {
                    break 'next;
                }
                let type_ = *predecessors.op_index(i);
                if type_.base.is_uninhabited() {
                    break 'next;
                }
                *(*this).types_are_equivalent &= first.op_eq(type_);
                if res.op_eq(ValueType::new()) || type_.op_eq(ValueType::new()) {
                    res = ValueType::new();
                } else {
                    res = Union(res, type_, (*(*this).this_).module_).type_;
                }
            }
            i = i.wrapping_add(1);
        }
        res
    }
}

impl WasmGCTypeAnalyzer {
    pub unsafe fn RefineTypeKnowledge(
        this: *mut Self,
        mut object: OpIndex,
        new_type: ValueType,
        op: *const Operation,
    ) -> ValueType {
        object = Self::ResolveAliases(this, object);
        let previous_value = SparseOpIndexSnapshotTable_ValueType::Get(&raw const (*this).types_table_, object);
        let intersection_type: ValueType = if previous_value.op_eq(ValueType::new()) {
            new_type
        } else {
            Intersection(previous_value, new_type, (*this).module_).type_
        };
        if intersection_type.op_eq(previous_value) {
            return previous_value;
        }
        if (*v8_flags.p()).trace_wasm_typer.to_bool() {
            {
                rt::temp!(t_1, string);
                PrintF(
                    c"[b%u%s] #%u(%s): Refine type for object #%u(%s) -> %s%s\n".as_ptr(),
                    rt::va!(
                        Block::index((*this).current_block_).id(),
                        if !Self::IsReachable(this, (*this).current_block_) {
                            c"u".as_ptr()
                        } else {
                            rt::EMPTY.as_ptr()
                        },
                        Graph::Index((*this).graph_, op).id(),
                        OpcodeName((*op).opcode),
                        object.id(),
                        OpcodeName((*Graph::Get((*this).graph_, object)).opcode),
                        string::c_str({
                            ValueTypeBase::name(t_1.p(), &raw const intersection_type.base);
                            t_1.live()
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
        SparseOpIndexSnapshotTable_ValueType::Set(&raw mut (*this).types_table_, object, intersection_type);
        if intersection_type.base.is_uninhabited() {
            // After this instruction all other instructions in the current block are
            // unreachable.
            BitVector::Add(&raw mut (*this).block_is_unreachable_, Block::index((*this).current_block_).id() as i32);
            // Return bottom to indicate that the operation `op` shall always trap.
            return kWasmBottom.base.to_ValueType();
        }
        previous_value
    }

    pub unsafe fn RefineTypeKnowledgeNotNull(this: *mut Self, mut object: OpIndex, op: *const Operation) -> ValueType {
        object = Self::ResolveAliases(this, object);
        let previous_value = SparseOpIndexSnapshotTable_ValueType::Get(&raw const (*this).types_table_, object);
        if previous_value.base.is_non_nullable() {
            return previous_value;
        }
        let not_null_type: ValueType = previous_value.AsNonNull();
        if (*v8_flags.p()).trace_wasm_typer.to_bool() {
            {
                rt::temp!(t_1, string);
                PrintF(
                    c"[b%u%s] #%u(%s): Refine type for object #%u(%s) -> %s%s\n".as_ptr(),
                    rt::va!(
                        Block::index((*this).current_block_).id(),
                        if !Self::IsReachable(this, (*this).current_block_) {
                            c"u".as_ptr()
                        } else {
                            rt::EMPTY.as_ptr()
                        },
                        Graph::Index((*this).graph_, op).id(),
                        OpcodeName((*op).opcode),
                        object.id(),
                        OpcodeName((*Graph::Get((*this).graph_, object)).opcode),
                        string::c_str({
                            ValueTypeBase::name(t_1.p(), &raw const not_null_type.base);
                            t_1.live()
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
        SparseOpIndexSnapshotTable_ValueType::Set(&raw mut (*this).types_table_, object, not_null_type);
        if not_null_type.base.is_uninhabited() {
            // After this instruction all other instructions in the current block are
            // unreachable.
            BitVector::Add(&raw mut (*this).block_is_unreachable_, Block::index((*this).current_block_).id() as i32);
            // Return bottom to indicate that the operation `op` shall always trap.
            return kWasmBottom.base.to_ValueType();
        }
        previous_value
    }

    pub unsafe fn ResolveAliases(this: *const Self, mut object: OpIndex) -> OpIndex {
        loop {
            let op = Graph::Get((*this).graph_, object) as *const Operation;
            match (*op).opcode {
                opcode::kWasmTypeCast => {
                    object = WasmTypeCastOp::object(Operation::Cast_WasmTypeCastOp_const(op)).base;
                }
                opcode::kAssertNotNull => {
                    object = AssertNotNullOp::object(Operation::Cast_AssertNotNullOp_const(op)).base;
                }
                opcode::kWasmTypeAnnotation => {
                    object = WasmTypeAnnotationOp::value(Operation::Cast_WasmTypeAnnotationOp_const(op)).base;
                }
                _ => return object,
            }
        }
    }

    pub unsafe fn IsReachable(this: *const Self, block: *const Block) -> bool {
        !BitVector::Contains(&raw const (*this).block_is_unreachable_, Block::index(block).id() as i32)
    }

    pub unsafe fn GetResolvedType(this: *const Self, object: OpIndex) -> ValueType {
        SparseOpIndexSnapshotTable_ValueType::Get(&raw const (*this).types_table_, Self::ResolveAliases(this, object))
    }
}

#[inline]
pub unsafe fn IsCastToCustomDescriptor(module: *const WasmModule, config: WasmTypeCheckConfig) -> bool {
    config.to.base.has_index()
        && TypeDefinition::has_descriptor(WasmModule::type_(module, config.to.ref_index()))
        && config.exactness == kExactMatchOnly
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTypeAnalyzer {
    pub data_: *mut PipelineData,
    pub graph_: *mut Graph,
    pub phase_zone_: *mut Zone,
    pub module_: *const WasmModule,
    pub signature_: *const FunctionSig,
    // Contains the snapshots for all blocks in the CFG.
    pub types_table_: SparseOpIndexSnapshotTable_ValueType,
    // Maps the block id to a snapshot in the table defining the type knowledge
    // at the end of the block.
    pub block_to_snapshot_: FixedBlockSidetable_MaybeSnapshot,
    // Tracks reachability of blocks throughout the analysis. Marking a block as
    // unreachable means that the block in question is unreachable from the
    // current "point of view" of the analysis, e.g. marking the current block as
    // "unreachable" means that from "now on" all succeeding statements can treat
    // it as unreachable, not that the beginning of the block was unreachable.
    pub block_is_unreachable_: BitVector,
    pub current_block_: *const Block,
    // For any operation that could potentially refined, this map stores an entry
    // to the inferred input type based on the analysis.
    pub input_type_map_: ZoneUnorderedMap_OpIndex_ValueType,
    // Marker wheteher it is the first time visiting a loop header. In that case,
    // loop phis can only use type information based on the forward edge of the
    // loop. The value is false outside of loop headers.
    pub is_first_loop_header_evaluation_: bool,
}

impl WasmGCTypeAnalyzer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneUnorderedMap_OpIndex_ValueType::dtor(&raw mut (*this).input_type_map_);
        SparseOpIndexSnapshotTable_ValueType::dtor(&raw mut (*this).types_table_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        data: *mut PipelineData,
        graph: *mut Graph,
        zone: *mut Zone,
        signature: *const FunctionSig,
    ) {
        (*this).data_ = data;
        (*this).graph_ = graph;
        (*this).phase_zone_ = zone;
        (*this).module_ = PipelineData::wasm_module((*this).data_);
        (*this).signature_ = signature;
        SparseOpIndexSnapshotTable_ValueType::ctor(&raw mut (*this).types_table_, (*this).phase_zone_);
        (*this).block_to_snapshot_ =
            FixedBlockSidetable_MaybeSnapshot::new(Graph::block_count((*this).graph_) as usize, (*this).phase_zone_);
        BitVector::ctor_i32(
            &raw mut (*this).block_is_unreachable_,
            Graph::block_count((*this).graph_) as i32,
            (*this).phase_zone_,
        );
        (*this).current_block_ = std::ptr::null::<Block>();
        ZoneUnorderedMap_OpIndex_ValueType::ctor(&raw mut (*this).input_type_map_, (*this).phase_zone_, 0);
        (*this).is_first_loop_header_evaluation_ = false;
    }

    // Returns the input type for the operation or bottom if the operation shall
    // always trap.
    #[inline]
    pub unsafe fn GetInputTypeOrSentinelType(this: *const Self, op: OpIndex) -> ValueType {
        let iter = unordered_map_OpIndex_5fec::find(&raw const (*this).input_type_map_.base, &raw const op);
        (*iter.op_arrow()).second
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCTypedOptimizationReducer_50fe {
    pub base: EmitProjectionReducer_18ee,
    pub graph_: *mut Graph,
    pub module_: *const WasmModule,
    pub analyzer_: WasmGCTypeAnalyzer,
    pub instance_data_: OptionalV_WasmTrustedInstanceData,
}

impl WasmGCTypedOptimizationReducer_50fe {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EmitProjectionReducer_18ee::ctor(this as *mut EmitProjectionReducer_18ee);
        (*this).graph_ = Assembler_GraphVisitor_a13d::modifiable_input_graph(Self::Asm(this));
        (*this).module_ = PipelineData::wasm_module(Assembler_GraphVisitor_a13d::data(Self::Asm(this)));
        WasmGCTypeAnalyzer::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_a13d::data(Self::Asm(this)),
            (*this).graph_,
            Assembler_GraphVisitor_a13d::phase_zone(Self::Asm(this)),
            PipelineData::wasm_module_sig(Assembler_GraphVisitor_a13d::data(Self::Asm(this))),
        );
        (*this).instance_data_ = OptionalV_WasmTrustedInstanceData::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmGCTypeAnalyzer::dtor(&raw mut (*this).analyzer_);
        EmitProjectionReducer_18ee::dtor(this as *mut EmitProjectionReducer_18ee);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_a13d {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_a13d
    }

    #[inline]
    pub unsafe fn Analyze(this: *mut Self) { WasmGCTypeAnalyzer::Run(&raw mut (*this).analyzer_); }

    #[inline]
    pub unsafe fn Bind(this: *mut Self, new_block: *mut Block) {
        if (*v8_flags.p()).wasm_assert_types.to_bool()
            && Graph::block_count(Assembler_GraphVisitor_a13d::output_graph(Self::Asm(this))) == 1
        {
            // We are just starting the first block. The instance data parameter is
            // needed for loading the RTT types for the type assertions. All
            // parameters need to be emitted in the beginning of the first block.
            (*this).instance_data_ = OptionalV_WasmTrustedInstanceData::new_WasmTrustedInstanceData(
                AssemblerOpInterface_09ac::WasmInstanceData(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn AssertType(this: *mut Self, object_in_old_graph: V_Object, type_: *const ValueType) {
        if !(*v8_flags.p()).wasm_assert_types.to_bool() || (*type_).op_eq(ValueType::new()) {
            return;
        }
        if *SharedFlag::to_bool_ref(&(*type_).base.is_shared()) {
            // TODO(mliedtke): Extend this for shared types.
            return;
        }
        if kWasmBottom.base.op_eq(*type_) {
            // The analyzer uses kWasmBottom as a sentinel to mark "this operation
            // shall always trap" Therefore, kWasmBottom may indicate that the type is
            // only bottom *after* the operation.
            return;
        }
        // If the type is uninhabited, then simply reaching this code path is a
        // type confusion.
        if (*type_).base.is_uninhabited() {
            AssemblerOpInterface_09ac::CallWasmBuiltin_WasmTypeAssertionFailed(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                &CallDescriptorBuilder_NoArguments { _empty: 0 },
            );
            // Don't mark it as __ Unreachable() as that would require the caller to
            // handle the special case of reducing into unreachable code.
            return;
        }
        if (*type_).base.is_string_view()
            || ((*type_).base.is_ref() && (*type_).base.ref_type_kind() == ref_type_kind::kCont)
        {
            // String views and continuation types aren't castable.
            return;
        }
        // Use the top type (e.g. so that for anyref we always emit a smi check.)
        let top_type = ToTopType(*type_);
        if top_type.op_eq(*type_) {
            // TODO(mliedtke): For kWasmFuncRef we could still check if it is a
            // function reference.
            return;
        }
        let mut rtt = OptionalV_Map::new();
        if (*type_).base.has_index() {
            let rtts = V_FixedArray::new_OpIndex(AssemblerOpInterface_09ac::Load(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                (*this).instance_data_.value().base,
                LoadOp_Kind::TaggedBase().Immutable(),
                MemoryRepresentation::TaggedPointer(),
                WasmTrustedInstanceData::kManagedObjectMapsOffset as i32,
            ));
            rtt = OptionalV_Map::new_Map(AssemblerOpInterface_09ac::RttCanon(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                rtts,
                (*type_).ref_index(),
            ));
        }
        let object = GraphVisitor_2eb8::MapToNewGraph_0_Object(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
            object_in_old_graph,
            -1,
        );
        if (*type_).AsNullable(kNullable).op_eq(top_type) {
            {
                let mut state = rt::room!(AssemblerOpInterface_09ac_ControlFlowHelper_IfState);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface_09ac::ControlFlowHelper_EndIf(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterface_09ac::ControlFlowHelper_BindIf(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                            ConditionWithHint::new(
                                AssemblerOpInterface_09ac::IsNull(
                                    &raw mut (*Self::Asm(this))
                                        .base_GraphVisitor_2eb8
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    object,
                                    top_type,
                                ),
                                branch_hint::kFalse,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        AssemblerOpInterface_09ac::CallWasmBuiltin_WasmTypeAssertionFailed(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                            &CallDescriptorBuilder_NoArguments { _empty: 0 },
                        );
                        AssemblerOpInterface_09ac::Unreachable(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterface_09ac::ControlFlowHelper_FinishIfBlock(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
        } else {
            // Emit full type check.
            let exactness = GetExactness((*this).module_, (*type_).heap_type());
            let config = WasmTypeCheckConfig { from: top_type, to: *type_, exactness };
            let is_valid = AssemblerOpInterface_09ac::WasmTypeCheck(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                object,
                rtt,
                config,
            );
            {
                let mut state = rt::room!(AssemblerOpInterface_09ac_ControlFlowHelper_IfState);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface_09ac::ControlFlowHelper_EndIf(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterface_09ac::ControlFlowHelper_BindIfNot(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                            ConditionWithHint::new(is_valid, branch_hint::kTrue),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        AssemblerOpInterface_09ac::CallWasmBuiltin_WasmTypeAssertionFailed(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                            &CallDescriptorBuilder_NoArguments { _empty: 0 },
                        );
                        AssemblerOpInterface_09ac::Unreachable(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterface_09ac::ControlFlowHelper_FinishIfBlock(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ReduceInputGraphWasmTypeCast(
        this: *mut Self,
        op_idx: V_Object,
        cast_op: *const WasmTypeCastOp,
    ) -> V_Object {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let type_ = WasmGCTypeAnalyzer::GetInputTypeOrSentinelType(&raw const (*this).analyzer_, op_idx.base);
            Self::AssertType(this, WasmTypeCastOp::object(cast_op), &raw const type_);
            if type_.base.is_uninhabited() {
                AssemblerOpInterface_09ac::WasmTrap(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                    OptionalV_EagerFrameState::new_OptionalOpIndex(GraphVisitor_2eb8::MapToNewGraph_0_OptionalOpIndex(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                        WasmTypeCastOp::frame_state(cast_op).base,
                        -1,
                    )),
                    trap_id::kTrapIllegalCast,
                );
                return V_Object::new_OpIndex(OpIndex::Invalid());
            }
            if !type_.op_eq(ValueType::new()) {
                rt::check!(!type_.base.is_uninhabited(), V8_Fatal, c"!type.is_uninhabited()");
                rt::check!(
                    IsSameTypeHierarchy(type_.heap_type(), (*cast_op).config.to.heap_type()),
                    V8_Fatal,
                    c"wasm::IsSameTypeHierarchy(type.heap_type(), cast_op.config.to.heap_type())"
                );
                let to_nullable: bool = (*cast_op).config.to.base.is_nullable();
                if IsHeapSubtypeOf(type_.heap_type(), (*cast_op).config.to.heap_type(), (*this).module_)
                    && !IsCastToCustomDescriptor((*this).module_, (*cast_op).config)
                {
                    if to_nullable || type_.base.is_non_nullable() {
                        // The inferred type is already as specific as the cast target, the
                        // cast is guaranteed to always succeed and can therefore be removed.
                        return GraphVisitor_2eb8::MapToNewGraph_0_Object(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                            WasmTypeCastOp::object(cast_op),
                            -1,
                        );
                    } else {
                        // The inferred heap type is already as specific as the cast target,
                        // but the source can be nullable and the target cannot be, so a null
                        // check is still required.
                        return AssemblerOpInterface_09ac::AssertNotNull(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                            GraphVisitor_2eb8::MapToNewGraph_0_Object(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                                WasmTypeCastOp::object(cast_op),
                                -1,
                            ),
                            OptionalV_EagerFrameState::new_OptionalOpIndex(
                                GraphVisitor_2eb8::MapToNewGraph_0_OptionalOpIndex(
                                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                                    WasmTypeCastOp::frame_state(cast_op).base,
                                    -1,
                                ),
                            ),
                            type_,
                            trap_id::kTrapIllegalCast,
                        );
                    }
                }
                if HeapTypesUnrelated(type_.heap_type(), (*cast_op).config.to.heap_type(), (*this).module_) {
                    // A cast between unrelated types can only succeed if the argument is
                    // null. Otherwise, it always fails.
                    let non_trapping_condition: V_Word32 = if type_.base.is_nullable() && to_nullable {
                        AssemblerOpInterface_09ac::IsNull(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                            GraphVisitor_2eb8::MapToNewGraph_0_Object(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                                WasmTypeCastOp::object(cast_op),
                                -1,
                            ),
                            type_,
                        )
                    } else {
                        AssemblerOpInterface_09ac::Word32Constant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                            0,
                        )
                    };
                    AssemblerOpInterface_09ac::TrapIfNot(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                        ConstOrV_Word32_u32::new_Word32(non_trapping_condition),
                        OptionalV_EagerFrameState::new_OptionalOpIndex(
                            GraphVisitor_2eb8::MapToNewGraph_0_OptionalOpIndex(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                                WasmTypeCastOp::frame_state(cast_op).base,
                                -1,
                            ),
                        ),
                        trap_id::kTrapIllegalCast,
                    );
                    if !to_nullable {
                        AssemblerOpInterface_09ac::Unreachable(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                        );
                    }
                    return GraphVisitor_2eb8::MapToNewGraph_0_Object(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                        WasmTypeCastOp::object(cast_op),
                        -1,
                    );
                }
                rt::check!(
                    !Intersection(type_, (*cast_op).config.to, (*this).module_).type_.base.is_uninhabited(),
                    V8_Fatal,
                    c"!wasm::Intersection(type, cast_op.config.to, module_) .type.is_uninhabited()"
                );
                // The cast cannot be replaced. Still, we can refine the source type, so
                // that the lowering could potentially skip null or smi checks.
                let from_type = Intersection(type_, (*cast_op).config.from, (*this).module_).type_;
                let config = WasmTypeCheckConfig {
                    from: from_type,
                    to: (*cast_op).config.to,
                    exactness: (*cast_op).config.exactness,
                };
                return AssemblerOpInterface_09ac::WasmTypeCast(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                    GraphVisitor_2eb8::MapToNewGraph_0_Object(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                        WasmTypeCastOp::object(cast_op),
                        -1,
                    ),
                    OptionalV_Map::new_OptionalOpIndex(GraphVisitor_2eb8::MapToNewGraph_0_OptionalOpIndex(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                        WasmTypeCastOp::rtt(cast_op).base,
                        -1,
                    )),
                    OptionalV_EagerFrameState::new_OptionalOpIndex(GraphVisitor_2eb8::MapToNewGraph_0_OptionalOpIndex(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                        WasmTypeCastOp::frame_state(cast_op).base,
                        -1,
                    )),
                    config,
                );
            }
        }
        V_Object::new_OpIndex(UniformReducerAdapter_5133::ReduceInputGraphWasmTypeCast(
            this as *mut UniformReducerAdapter_5133,
            op_idx.base,
            cast_op,
        ))
    }

    #[inline]
    pub unsafe fn ReduceInputGraphWasmTypeCheck(
        this: *mut Self,
        op_idx: V_Word32,
        type_check: *const WasmTypeCheckOp,
    ) -> V_Word32 {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let type_ = WasmGCTypeAnalyzer::GetInputTypeOrSentinelType(&raw const (*this).analyzer_, op_idx.base);
            Self::AssertType(this, WasmTypeCheckOp::object(type_check), &raw const type_);
            if type_.base.is_uninhabited() {
                AssemblerOpInterface_09ac::Unreachable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                );
                return V_Word32::new_OpIndex(OpIndex::Invalid());
            }
            if !type_.op_eq(ValueType::new()) {
                rt::check!(!type_.base.is_uninhabited(), V8_Fatal, c"!type.is_uninhabited()");
                rt::check!(
                    IsSameTypeHierarchy(type_.heap_type(), (*type_check).config.to.heap_type()),
                    V8_Fatal,
                    c"wasm::IsSameTypeHierarchy(type.heap_type(), type_check.config.to.heap_type())"
                );
                let to_nullable: bool = (*type_check).config.to.base.is_nullable();
                if IsHeapSubtypeOf(type_.heap_type(), (*type_check).config.to.heap_type(), (*this).module_)
                    && !IsCastToCustomDescriptor((*this).module_, (*type_check).config)
                {
                    if to_nullable || type_.base.is_non_nullable() {
                        // The inferred type is guaranteed to be a subtype of the checked
                        // type.
                        return AssemblerOpInterface_09ac::Word32Constant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                            1,
                        );
                    } else if type_.base.is_none_type() {
                        // The value is known to be null, and {to_nullable} is false here, so
                        // the type check always fails.
                        return AssemblerOpInterface_09ac::Word32Constant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                            0,
                        );
                    } else {
                        // The inferred type is guaranteed to be a subtype of the checked
                        // type if it is not null.
                        return AssemblerOpInterface_09ac::Word32Equal(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_09ac::IsNull(
                                &raw mut (*Self::Asm(this))
                                    .base_GraphVisitor_2eb8
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                GraphVisitor_2eb8::MapToNewGraph_0_Object(
                                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                                    WasmTypeCheckOp::object(type_check),
                                    -1,
                                ),
                                type_,
                            )),
                            ConstOrV_Word32_u32::new(0),
                        );
                    }
                }
                if HeapTypesUnrelated(type_.heap_type(), (*type_check).config.to.heap_type(), (*this).module_) {
                    if to_nullable && type_.base.is_nullable() {
                        return AssemblerOpInterface_09ac::IsNull(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                            GraphVisitor_2eb8::MapToNewGraph_0_Object(
                                &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                                WasmTypeCheckOp::object(type_check),
                                -1,
                            ),
                            type_,
                        );
                    } else {
                        return AssemblerOpInterface_09ac::Word32Constant(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                            0,
                        );
                    }
                }
                // If there isn't a type that matches our known input type and the
                // type_check.config.to type, the type check always fails.
                let true_type = Intersection(type_, (*type_check).config.to, (*this).module_).type_;
                if true_type.base.is_uninhabited() {
                    return AssemblerOpInterface_09ac::Word32Constant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                        0,
                    );
                }
                // The check cannot be replaced. Still, we can refine the source type, so
                // that the lowering could potentially skip null or smi checks.
                let from_type = Intersection(type_, (*type_check).config.from, (*this).module_).type_;
                let config = WasmTypeCheckConfig {
                    from: from_type,
                    to: (*type_check).config.to,
                    exactness: (*type_check).config.exactness,
                };
                return AssemblerOpInterface_09ac::WasmTypeCheck(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                    GraphVisitor_2eb8::MapToNewGraph_0_Object(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                        WasmTypeCheckOp::object(type_check),
                        -1,
                    ),
                    OptionalV_Map::new_OptionalOpIndex(GraphVisitor_2eb8::MapToNewGraph_0_OptionalOpIndex(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                        WasmTypeCheckOp::rtt(type_check).base,
                        -1,
                    )),
                    config,
                );
            }
        }
        V_Word32::new_OpIndex(UniformReducerAdapter_5133::ReduceInputGraphWasmTypeCheck(
            this as *mut UniformReducerAdapter_5133,
            op_idx.base,
            type_check,
        ))
    }

    #[inline]
    pub unsafe fn ReduceInputGraphAssertNotNull(
        this: *mut Self,
        op_idx: V_Object,
        assert_not_null: *const AssertNotNullOp,
    ) -> V_Object {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let type_ = WasmGCTypeAnalyzer::GetInputTypeOrSentinelType(&raw const (*this).analyzer_, op_idx.base);
            Self::AssertType(this, AssertNotNullOp::object(assert_not_null), &raw const type_);
            if type_.base.is_uninhabited() {
                AssemblerOpInterface_09ac::WasmTrap(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                    OptionalV_EagerFrameState::new_OptionalOpIndex(GraphVisitor_2eb8::MapToNewGraph_0_OptionalOpIndex(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                        AssertNotNullOp::frame_state(assert_not_null).base,
                        -1,
                    )),
                    (*assert_not_null).trap_id,
                );
                return V_Object::new_OpIndex(OpIndex::Invalid());
            }
            if type_.base.is_non_nullable() {
                return GraphVisitor_2eb8::MapToNewGraph_0_Object(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                    AssertNotNullOp::object(assert_not_null),
                    -1,
                );
            }
        }
        V_Object::new_OpIndex(UniformReducerAdapter_5133::ReduceInputGraphAssertNotNull(
            this as *mut UniformReducerAdapter_5133,
            op_idx.base,
            assert_not_null,
        ))
    }

    #[inline]
    pub unsafe fn ReduceInputGraphIsNull(this: *mut Self, op_idx: V_Word32, is_null: *const IsNullOp) -> V_Word32 {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let type_ = WasmGCTypeAnalyzer::GetInputTypeOrSentinelType(&raw const (*this).analyzer_, op_idx.base);
            Self::AssertType(this, IsNullOp::object(is_null), &raw const type_);
            if type_.base.is_uninhabited() {
                AssemblerOpInterface_09ac::Unreachable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                );
                return V_Word32::new_OpIndex(OpIndex::Invalid());
            }
            if type_.base.is_non_nullable() {
                return AssemblerOpInterface_09ac::Word32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                    0,
                );
            }
            if !type_.op_eq(ValueType::new())
                && ToNullSentinel(TypeInModule::new_ValueType(type_, (*this).module_)).op_eq(type_)
            {
                return AssemblerOpInterface_09ac::Word32Constant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                    1,
                );
            }
        }
        V_Word32::new_OpIndex(UniformReducerAdapter_5133::ReduceInputGraphIsNull(
            this as *mut UniformReducerAdapter_5133,
            op_idx.base,
            is_null,
        ))
    }

    #[inline]
    pub unsafe fn ReduceInputGraphWasmTypeAnnotation(
        this: *mut Self,
        op_idx: V_Object,
        type_annotation: *const WasmTypeAnnotationOp,
    ) -> V_Object {
        Self::AssertType(this, WasmTypeAnnotationOp::value(type_annotation), &raw const (*type_annotation).type_);
        // Remove type annotation operations as they are not needed any more.
        GraphVisitor_2eb8::MapToNewGraph_0_Object(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
            WasmTypeAnnotationOp::value(type_annotation),
            -1,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphStructGet(this: *mut Self, op_idx: V_Any, struct_get: *const StructGetOp) -> V_Any {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let type_ = WasmGCTypeAnalyzer::GetInputTypeOrSentinelType(&raw const (*this).analyzer_, op_idx.base);
            Self::AssertType(this, V_Object::new_3e32(StructGetOp::object(struct_get)), &raw const type_);
            if type_.base.is_uninhabited() {
                AssemblerOpInterface_09ac::WasmTrap(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                    OptionalV_EagerFrameState::new_OptionalOpIndex(GraphVisitor_2eb8::MapToNewGraph_0_OptionalOpIndex(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                        StructGetOp::frame_state(struct_get).base,
                        -1,
                    )),
                    trap_id::kTrapNullDereference,
                );
                return V_Any::new_OpIndex(OpIndex::Invalid());
            }
            // Remove the null check if it is known to be not null.
            if (*struct_get).null_check == kWithNullCheck && type_.base.is_non_nullable() {
                return AssemblerOpInterface_09ac::StructGet(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                    GraphVisitor_2eb8::MapToNewGraph_0_a6ea(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                        StructGetOp::object(struct_get),
                        -1,
                    ),
                    (*struct_get).type_,
                    (*struct_get).type_index,
                    (*struct_get).field_index,
                    (*struct_get).is_signed,
                    kWithoutNullCheck,
                    (*struct_get).memory_order,
                );
            }
        }
        V_Any::new_OpIndex(UniformReducerAdapter_5133::ReduceInputGraphStructGet(
            this as *mut UniformReducerAdapter_5133,
            op_idx.base,
            struct_get,
        ))
    }

    #[inline]
    pub unsafe fn ReduceInputGraphStructSet(
        this: *mut Self,
        op_idx: V_None_,
        struct_set: *const StructSetOp,
    ) -> V_None_ {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let type_ = WasmGCTypeAnalyzer::GetInputTypeOrSentinelType(&raw const (*this).analyzer_, op_idx.base);
            Self::AssertType(this, V_Object::new_3e32(StructSetOp::object(struct_set)), &raw const type_);
            if type_.base.is_uninhabited() {
                AssemblerOpInterface_09ac::WasmTrap(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                    OptionalV_EagerFrameState::new_OptionalOpIndex(GraphVisitor_2eb8::MapToNewGraph_0_OptionalOpIndex(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                        StructSetOp::frame_state(struct_set).base,
                        -1,
                    )),
                    trap_id::kTrapNullDereference,
                );
                return V_None_::new_OpIndex(OpIndex::Invalid());
            }
            // Remove the null check if it is known to be not null.
            if (*struct_set).null_check() == kWithNullCheck && type_.base.is_non_nullable() {
                AssemblerOpInterface_09ac::StructSet(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                    GraphVisitor_2eb8::MapToNewGraph_0_a6ea(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                        StructSetOp::object(struct_set),
                        -1,
                    ),
                    GraphVisitor_2eb8::MapToNewGraph_0_Any(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                        StructSetOp::value(struct_set),
                        -1,
                    ),
                    (*struct_set).type_,
                    (*struct_set).type_index,
                    (*struct_set).field_index,
                    kWithoutNullCheck,
                    (*struct_set).memory_order,
                    (*struct_set).write_barrier,
                    (*struct_set).kind(),
                );
                return V_None_::new_OpIndex(OpIndex::Invalid());
            }
        }
        V_None_::new_OpIndex(UniformReducerAdapter_5133::ReduceInputGraphStructSet(
            this as *mut UniformReducerAdapter_5133,
            op_idx.base,
            struct_set,
        ))
    }

    #[inline]
    pub unsafe fn ReduceInputGraphArrayLength(
        this: *mut Self,
        op_idx: V_Word32,
        array_length: *const ArrayLengthOp,
    ) -> V_Word32 {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let type_ = WasmGCTypeAnalyzer::GetInputTypeOrSentinelType(&raw const (*this).analyzer_, op_idx.base);
            Self::AssertType(
                this,
                V_Object::new_Union_WasmArray_WasmNull(ArrayLengthOp::array(array_length)),
                &raw const type_,
            );
            if type_.base.is_uninhabited() {
                AssemblerOpInterface_09ac::WasmTrap(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                    OptionalV_EagerFrameState::new_OptionalOpIndex(GraphVisitor_2eb8::MapToNewGraph_0_OptionalOpIndex(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                        ArrayLengthOp::frame_state(array_length).base,
                        -1,
                    )),
                    trap_id::kTrapNullDereference,
                );
                return V_Word32::new_OpIndex(OpIndex::Invalid());
            }
            // Remove the null check if it is known to be not null.
            if (*array_length).null_check == kWithNullCheck && type_.base.is_non_nullable() {
                return AssemblerOpInterface_09ac::ArrayLength(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                    GraphVisitor_2eb8::MapToNewGraph_0_Union_WasmArray_WasmNull(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                        ArrayLengthOp::array(array_length),
                        -1,
                    ),
                    OptionalV_EagerFrameState::new_OptionalOpIndex(GraphVisitor_2eb8::MapToNewGraph_0_OptionalOpIndex(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                        ArrayLengthOp::frame_state(array_length).base,
                        -1,
                    )),
                    kWithoutNullCheck,
                    (*array_length).shared_base,
                );
            }
        }
        V_Word32::new_OpIndex(UniformReducerAdapter_5133::ReduceInputGraphArrayLength(
            this as *mut UniformReducerAdapter_5133,
            op_idx.base,
            array_length,
        ))
    }

    #[inline]
    pub unsafe fn ReduceInputGraphAnyConvertExtern(
        this: *mut Self,
        op_idx: V_Object,
        any_convert_extern: *const AnyConvertExternOp,
    ) -> V_Object {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let type_ = WasmGCTypeAnalyzer::GetInputTypeOrSentinelType(&raw const (*this).analyzer_, op_idx.base);
            Self::AssertType(this, AnyConvertExternOp::object(any_convert_extern), &raw const type_);
            if type_.base.is_uninhabited() {
                AssemblerOpInterface_09ac::Unreachable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                );
                return V_Object::new_OpIndex(OpIndex::Invalid());
            }
            if (*any_convert_extern).is_nullable && type_.base.is_non_nullable() {
                return AssemblerOpInterface_09ac::AnyConvertExtern(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                    GraphVisitor_2eb8::MapToNewGraph_0_Object(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                        AnyConvertExternOp::object(any_convert_extern),
                        -1,
                    ),
                    (*any_convert_extern).is_shared,
                    false,
                );
            }
        }
        V_Object::new_OpIndex(UniformReducerAdapter_5133::ReduceInputGraphAnyConvertExtern(
            this as *mut UniformReducerAdapter_5133,
            op_idx.base,
            any_convert_extern,
        ))
    }

    #[inline]
    pub unsafe fn ReduceInputGraphExternConvertAny(
        this: *mut Self,
        op_idx: V_Object,
        extern_convert_any: *const ExternConvertAnyOp,
    ) -> V_Object {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let type_ = WasmGCTypeAnalyzer::GetInputTypeOrSentinelType(&raw const (*this).analyzer_, op_idx.base);
            Self::AssertType(this, ExternConvertAnyOp::object(extern_convert_any), &raw const type_);
            if type_.base.is_uninhabited() {
                AssemblerOpInterface_09ac::Unreachable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                );
                return V_Object::new_OpIndex(OpIndex::Invalid());
            }
            if (*extern_convert_any).is_nullable && type_.base.is_non_nullable() {
                return AssemblerOpInterface_09ac::ExternConvertAny(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8.base.base.base.base.base.base.base.base,
                    GraphVisitor_2eb8::MapToNewGraph_0_Object(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_2eb8,
                        ExternConvertAnyOp::object(extern_convert_any),
                        -1,
                    ),
                    false,
                );
            }
        }
        V_Object::new_OpIndex(UniformReducerAdapter_5133::ReduceInputGraphExternConvertAny(
            this as *mut UniformReducerAdapter_5133,
            op_idx.base,
            extern_convert_any,
        ))
    }

    // TODO(14108): This isn't a type optimization and doesn't fit well into this
    // reducer.
    #[inline]
    pub unsafe fn ReduceAnyConvertExtern(
        this: *mut Self,
        object: V_Object,
        is_shared: SharedFlag,
        is_nullable: bool,
    ) -> V_Object {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if object.base.valid() {
                let externalize = Operation::TryCast_ExternConvertAnyOp(Graph::Get(
                    Assembler_GraphVisitor_a13d::output_graph(Self::Asm(this)),
                    object.base,
                )) as *const ExternConvertAnyOp;
                if !externalize.is_null() {
                    // Directly return the object as
                    // any.convert_extern(extern.convert_any(x)) == x.
                    return ExternConvertAnyOp::object(externalize);
                }
            }
        }
        V_Object::new_OpIndex(UniformReducerAdapter_5133::ReduceAnyConvertExtern_V_Object_SharedFlag_bool(
            this as *mut UniformReducerAdapter_5133,
            object,
            is_shared,
            is_nullable,
        ))
    }
}
