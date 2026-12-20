// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-loop-peeler.cc, src/maglev/maglev-loop-peeler.h

use crate::lib::__algorithm::ranges_sort::sort;
use crate::lib::__algorithm::ranges_transform::transform;
use crate::lib::__functional::identity::identity;
use crate::lib::__iterator::distance::distance_BasicBlock_ptr_ptr;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::src::base::functional::function_ref::base_FunctionRef_fn_a95f1;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::threaded_list::{ThreadedListBase_Phi_EmptyBase, ThreadedListBase_Phi_EmptyBase_Iterator_};
use crate::src::base::vector::Vector_ValueNode_ptr;
use crate::src::compiler::heap_refs::OptionalJSFunctionRef;
use crate::src::copies::base::logging::CmpNEImpl_5c58;
use crate::src::copies::lib::__algorithm::find::find_10f1;
use crate::src::copies::lib::__algorithm::find_if::find_if_MaglevLoopPeelInfo_ptr_Lambda;
use crate::src::copies::lib::__functional::operations::greater_i32;
use crate::src::copies::lib::__iterator::back_insert_iterator::back_inserter_IntVector;
use crate::src::copies::lib::__optional::optional::optional_LoopInfo;
use crate::src::copies::lib::__utility::pair::{
    get_0_const_Phi_ptr_Phi_ptr, get_1_const_Phi_ptr_Phi_ptr, pair_const_Phi_ptr_Phi_ptr,
};
use crate::src::copies::lib::tuple::{
    get_0_DeoptFrame_ptr_Register_i32, get_1_DeoptFrame_ptr_Register_i32, get_2_DeoptFrame_ptr_Register_i32,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    raw_hash_map_9039, raw_hash_map_9858, raw_hash_map_d3fc,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_const_iterator_ref_const_iterator_ref_ead9a,
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_6b7c6,
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_82fb9,
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_8eb08,
    container_internal_op_ne_iterator_ref_iterator_ref_52fa6, container_internal_op_ne_iterator_ref_iterator_ref_75597,
    container_internal_op_ne_iterator_ref_iterator_ref_9adcd, raw_hash_set_1ec0, raw_hash_set_1ec0_iterator,
    raw_hash_set_20a8, raw_hash_set_20a8_const_iterator, raw_hash_set_20a8_iterator, raw_hash_set_4215,
    raw_hash_set_80a2, raw_hash_set_80a2_const_iterator, raw_hash_set_8b9b, raw_hash_set_8b9b_const_iterator,
    raw_hash_set_b329, raw_hash_set_b329_iterator,
};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::{Graph, MaglevLoopPeelInfo};
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_interpreter_frame_state::{
    CompactInterpreterFrameState, LoopMergePointInterpreterFrameState, MergePointInterpreterFrameState,
};
use crate::src::maglev::maglev_ir::{
    AssertPeeled, BasicBlockRef, BranchControlNode, BuiltinContinuationDeoptFrame, ConstructInvokeStubDeoptFrame,
    ControlNode, DeoptFrame, DeoptInfo, EagerDeoptInfo, ExceptionHandlerInfo, InlinedArgumentsDeoptFrame,
    InterpretedDeoptFrame, Jump, LazyDeoptInfo, Node, NodeBase, OpcodeToString, Phi, Switch, UnconditionalControlNode,
    ValueNode, VirtualObjectList, deopt_frame_frame_type, opcode,
};
use crate::src::maglev::maglev_known_node_aspects::KnownNodeAspects;
use crate::src::maglev::maglev_tracer::{TraceLogger, Tracer, trace_color};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    IntVector, MaglevPeelableLoops, ZoneAbslFlatHashMap_BasicBlock_ptr_1757,
    ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq, ZoneAbslFlatHashMap_ValueNode_ptr_d2f7,
    ZoneAbslFlatHashMap_ValueNode_ptr_dbe6, ZoneAbslFlatHashSet_BasicBlock_ptr_Hash_Eq,
    ZoneAbslFlatHashSet_ValueNode_ptr_Hash_Eq, ZoneVector_ExitEdge, ZoneVector_ExitEdgeSplits, ZoneVector_PhiRewire,
    internal_ZoneVector_BasicBlock_ptr_8d3f0, internal_ZoneVector_Node_ptr_61005,
};

pub unsafe fn Remap(vmap: *const ZoneAbslFlatHashMap_ValueNode_ptr_dbe6, v: *mut ValueNode) -> *mut ValueNode {
    if v.is_null() {
        return std::ptr::null_mut::<ValueNode>();
    }
    let it = raw_hash_set_8b9b::find_ValueNode_ptr_const(&raw const (*vmap).base.base.base, &raw const v);
    if container_internal_op_ne_const_iterator_ref_const_iterator_ref_82fb9(
        &raw const it,
        &raw_hash_set_8b9b::end_const(&raw const (*vmap).base.base.base),
    ) {
        (*raw_hash_set_8b9b_const_iterator::op_arrow(&raw const it)).second
    } else {
        v
    }
}

pub unsafe fn RegisterIfLabelled(graph: *mut Graph, node: *mut NodeBase) {
    if Graph::has_graph_labeller(graph) {
        MaglevGraphLabeller::RegisterNode(Graph::graph_labeller(graph), node);
    }
}

pub unsafe fn RegisterClonedNode(graph: *mut Graph, clone: *mut NodeBase, src: *const NodeBase) {
    if Graph::has_graph_labeller(graph) {
        MaglevGraphLabeller::RegisterNode_Provenance_ptr(
            Graph::graph_labeller(graph),
            clone,
            MaglevGraphLabeller::GetNodeProvenance(Graph::graph_labeller(graph), src),
        );
    }
    // Register the cloned deopt top frame(s) so passes walking the graph's frame
    // sets (e.g. RecomputePhiUseHintsProcessor) see the peeled iteration.
    if NodeBase::properties(clone).has_eager_deopt_info() {
        Graph::AddEagerTopFrame(graph, DeoptInfo::top_frame(NodeBase::eager_deopt_info(clone) as *mut DeoptInfo));
    }
    if NodeBase::properties(clone).can_lazy_deopt() {
        let mut parts = LazyDeoptInfo::GetFrameForCloning(NodeBase::lazy_deopt_info(clone));
        let top_frame: *mut *mut DeoptFrame = get_0_DeoptFrame_ptr_Register_i32(&raw mut parts);
        let result_location: *mut Register = get_1_DeoptFrame_ptr_Register_i32(&raw mut parts);
        let result_size: *mut i32 = get_2_DeoptFrame_ptr_Register_i32(&raw mut parts);
        Graph::AddLazyTopFrame(graph, *top_frame, *result_location, *result_size);
    }
}

pub unsafe fn LoopHeaderBytecodeOffset(block: *mut BasicBlock) -> i32 {
    if !BasicBlock::has_state(block) {
        return -1;
    }
    MergePointInterpreterFrameState::merge_offset(BasicBlock::state(block))
}

// Bumps `node`'s deopt-use counter the same way the graph builder does when
// it stores a ValueNode into a deopt frame.
pub unsafe fn RemapAndAddDeoptUse(
    vmap: *const ZoneAbslFlatHashMap_ValueNode_ptr_dbe6,
    v: *mut ValueNode,
    virtual_objects: *const VirtualObjectList,
) -> *mut ValueNode {
    let mapped = Remap(vmap, v);
    if mapped.is_null() {
        return std::ptr::null_mut::<ValueNode>();
    }
    if NodeBase::Is_VirtualObject(&raw const (*mapped).base.base) {
        return mapped;
    }
    ValueNode::AddDeoptUse(mapped, virtual_objects);
    mapped
}

// Recursively clone a DeoptFrame, remapping ValueNode references through
// `vmap`. Frame-state values not in `vmap` are kept as-is (they're loop-
// invariant relative to the body we're peeling). Bumps the use-count of
// every ValueNode referenced by the cloned frame so subsequent dead-node
// sweeping doesn't drop them.
pub unsafe fn CloneDeoptFrame(
    src: *mut DeoptFrame,
    vmap: *const ZoneAbslFlatHashMap_ValueNode_ptr_dbe6,
    zone: *mut Zone,
) -> *mut DeoptFrame {
    if src.is_null() {
        return std::ptr::null_mut::<DeoptFrame>();
    }
    let mut parent_clone = CloneDeoptFrame(DeoptFrame::parent(src), vmap, zone);
    let remapped_vos: VirtualObjectList =
        if !parent_clone.is_null() { DeoptFrame::GetVirtualObjects(parent_clone) } else { VirtualObjectList::new() };
    match DeoptFrame::type_(src) {
        deopt_frame_frame_type::kInterpretedFrame => {
            let f: *mut InterpretedDeoptFrame = DeoptFrame::as_interpreted(src);
            let info: *const MaglevCompilationUnit = InterpretedDeoptFrame::unit(f);
            let mut lvo = InterpretedDeoptFrame::last_virtual_object(f);
            if !lvo.is_null() {
                lvo = NodeBase::Cast_VirtualObject(&raw mut (*Remap(vmap, lvo as *mut ValueNode)).base.base);
            }
            let mut frame_vos = VirtualObjectList::new_VirtualObject_ptr(lvo);
            let mut new_fs = Zone::New_7d5a(
                zone,
                info,
                &mut CompactInterpreterFrameState::liveness(InterpretedDeoptFrame::frame_state(f)),
            );
            CompactInterpreterFrameState::maglev_ForEachValue_Lambda_MaglevCompilationUnit_ref_Lambda_ref_181_6f62c(
                new_fs,
                info,
                &mut CloneDeoptFrame_Lambda { f, info, vmap, frame_vos: &raw mut frame_vos },
            );
            let mut closure = RemapAndAddDeoptUse(vmap, *InterpretedDeoptFrame::closure(f), &raw const frame_vos);
            return Zone::New_d46a(
                zone,
                info,
                &raw mut new_fs,
                &raw mut closure,
                &raw mut lvo,
                &mut InterpretedDeoptFrame::bytecode_position(f),
                &mut InterpretedDeoptFrame::source_position(f),
                &raw mut parent_clone,
            ) as *mut DeoptFrame;
        }
        deopt_frame_frame_type::kInlinedArgumentsFrame => {
            let f: *mut InlinedArgumentsDeoptFrame = DeoptFrame::as_inlined_arguments(src);
            let mut closure =
                RemapAndAddDeoptUse(vmap, *InlinedArgumentsDeoptFrame::closure(f), &raw const remapped_vos);
            let args = Zone::AllocateArray_ValueNode_ptr_4166(zone, InlinedArgumentsDeoptFrame::arguments(f).size());
            let mut i: usize = 0;
            while i < InlinedArgumentsDeoptFrame::arguments(f).size() {
                *args.add(i) = RemapAndAddDeoptUse(
                    vmap,
                    *InlinedArgumentsDeoptFrame::arguments(f).op_index(i),
                    &raw const remapped_vos,
                );
                i = i.wrapping_add(1);
            }
            return Zone::New_1360(
                zone,
                InlinedArgumentsDeoptFrame::unit(f),
                &mut InlinedArgumentsDeoptFrame::bytecode_position(f),
                &raw mut closure,
                &mut Vector_ValueNode_ptr::new_ValueNode_ptr_ptr(args, InlinedArgumentsDeoptFrame::arguments(f).size()),
                &raw mut parent_clone,
            ) as *mut DeoptFrame;
        }
        deopt_frame_frame_type::kConstructInvokeStubFrame => {
            let f: *mut ConstructInvokeStubDeoptFrame = DeoptFrame::as_construct_stub(src);
            return Zone::New_556b(
                zone,
                ConstructInvokeStubDeoptFrame::unit(f),
                &mut ConstructInvokeStubDeoptFrame::source_position(f),
                &mut RemapAndAddDeoptUse(vmap, *ConstructInvokeStubDeoptFrame::receiver(f), &raw const remapped_vos),
                &mut RemapAndAddDeoptUse(vmap, *ConstructInvokeStubDeoptFrame::context(f), &raw const remapped_vos),
                &raw mut parent_clone,
            ) as *mut DeoptFrame;
        }
        deopt_frame_frame_type::kBuiltinContinuationFrame => {
            let f: *mut BuiltinContinuationDeoptFrame = DeoptFrame::as_builtin_continuation(src);
            let params =
                Zone::AllocateArray_ValueNode_ptr_4166(zone, BuiltinContinuationDeoptFrame::parameters(f).size());
            let mut i: usize = 0;
            while i < BuiltinContinuationDeoptFrame::parameters(f).size() {
                *params.add(i) = RemapAndAddDeoptUse(
                    vmap,
                    *BuiltinContinuationDeoptFrame::parameters(f).op_index(i),
                    &raw const remapped_vos,
                );
                i = i.wrapping_add(1);
            }
            let mut js_target = OptionalJSFunctionRef::new();
            if BuiltinContinuationDeoptFrame::is_javascript(f) {
                js_target =
                    OptionalJSFunctionRef::new_JSFunctionRef(BuiltinContinuationDeoptFrame::javascript_target(f));
            }
            return Zone::New_f814(
                zone,
                BuiltinContinuationDeoptFrame::builtin_id(f),
                &mut Vector_ValueNode_ptr::new_ValueNode_ptr_ptr(
                    params,
                    BuiltinContinuationDeoptFrame::parameters(f).size(),
                ),
                &mut RemapAndAddDeoptUse(vmap, *BuiltinContinuationDeoptFrame::context(f), &raw const remapped_vos),
                &raw mut js_target,
                &raw mut parent_clone,
            ) as *mut DeoptFrame;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CloneDeoptFrame_Lambda {
    pub f: *mut InterpretedDeoptFrame,
    pub info: *const MaglevCompilationUnit,
    pub vmap: *const ZoneAbslFlatHashMap_ValueNode_ptr_dbe6,
    pub frame_vos: *mut VirtualObjectList,
}

impl CloneDeoptFrame_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, dst: *mut *mut ValueNode, reg: Register) {
        let src_val =
            CompactInterpreterFrameState::GetValueOf(InterpretedDeoptFrame::frame_state((*this).f), reg, (*this).info);
        *dst = RemapAndAddDeoptUse((*this).vmap, src_val, (*this).frame_vos);
    }
}

pub unsafe fn RemapClonedDeoptInfo(
    src: *mut NodeBase,
    clone: *mut NodeBase,
    vmap: *const ZoneAbslFlatHashMap_ValueNode_ptr_dbe6,
    zone: *mut Zone,
) {
    if NodeBase::properties(clone).has_eager_deopt_info() {
        let cloned_top =
            CloneDeoptFrame(DeoptInfo::top_frame(NodeBase::eager_deopt_info(src) as *mut DeoptInfo), vmap, zone);
        DeoptInfo::set_top_frame(NodeBase::eager_deopt_info(clone) as *mut DeoptInfo, cloned_top);
    }
    if NodeBase::properties(clone).can_lazy_deopt() {
        let cloned_top =
            CloneDeoptFrame(DeoptInfo::top_frame(NodeBase::lazy_deopt_info(src) as *mut DeoptInfo), vmap, zone);
        DeoptInfo::set_top_frame(NodeBase::lazy_deopt_info(clone) as *mut DeoptInfo, cloned_top);
    }
}

pub unsafe fn RemapClonedExceptionHandlerInfo(src: *mut NodeBase, clone: *mut NodeBase) {
    if !NodeBase::properties(clone).can_throw() {
        return;
    }
    let src_info = NodeBase::exception_handler_info(src);
    if ExceptionHandlerInfo::ShouldLazyDeopt(src_info) {
        rt::new_at(
            NodeBase::exception_handler_info(clone),
            ExceptionHandlerInfo::new(ExceptionHandlerInfo::kLazyDeopt),
        );
    } else {
        rt::new_at(
            NodeBase::exception_handler_info(clone),
            ExceptionHandlerInfo::new(ExceptionHandlerInfo::kNoExceptionHandler),
        );
    }
}

// Clone a single non-phi, non-control Node by raw byte copy; rewires its
// inputs via vmap; for nodes carrying eager/lazy deopt info, also clones the
// deopt frame chain in-place.
pub unsafe fn CloneNodeWithRemap(
    src: *mut Node,
    vmap: *const ZoneAbslFlatHashMap_ValueNode_ptr_dbe6,
    zone: *mut Zone,
) -> *mut Node {
    let mut clone: *mut Node = std::ptr::null_mut::<Node>();
    match NodeBase::opcode(src as *const NodeBase) {
        opcode::kAssertInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_AssertInt32(NodeBase::Cast_AssertInt32(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kAssertRangeInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_AssertRangeInt32(
                NodeBase::Cast_AssertRangeInt32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kAssertRangeFloat64 => {
            clone = &raw mut (*NodeBase::CloneRaw_AssertRangeFloat64(
                NodeBase::Cast_AssertRangeFloat64(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckDynamicValue => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckDynamicValue(
                NodeBase::Cast_CheckDynamicValue(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckInt32IsSmi => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckInt32IsSmi(
                NodeBase::Cast_CheckInt32IsSmi(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckUint32IsSmi => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckUint32IsSmi(
                NodeBase::Cast_CheckUint32IsSmi(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckIntPtrIsSmi => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckIntPtrIsSmi(
                NodeBase::Cast_CheckIntPtrIsSmi(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckFloat64IsSmi => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckFloat64IsSmi(
                NodeBase::Cast_CheckFloat64IsSmi(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckHoleyFloat64IsSmi => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckHoleyFloat64IsSmi(
                NodeBase::Cast_CheckHoleyFloat64IsSmi(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckHeapObject => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckHeapObject(
                NodeBase::Cast_CheckHeapObject(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckInt32Condition => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckInt32Condition(
                NodeBase::Cast_CheckInt32Condition(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckCacheIndicesNotCleared => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckCacheIndicesNotCleared(
                NodeBase::Cast_CheckCacheIndicesNotCleared(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckJSDataViewBounds => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckJSDataViewBounds(
                NodeBase::Cast_CheckJSDataViewBounds(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckTypedArrayBounds => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckTypedArrayBounds(
                NodeBase::Cast_CheckTypedArrayBounds(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckTypedArrayValid => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckTypedArrayValid(
                NodeBase::Cast_CheckTypedArrayValid(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckMaps => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckMaps(NodeBase::Cast_CheckMaps(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kCheckHomomorphicMap => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckHomomorphicMap(
                NodeBase::Cast_CheckHomomorphicMap(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckMapsWithMigrationAndDeopt => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckMapsWithMigrationAndDeopt(
                NodeBase::Cast_CheckMapsWithMigrationAndDeopt(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckMapsWithMigration => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckMapsWithMigration(
                NodeBase::Cast_CheckMapsWithMigration(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckMapsWithAlreadyLoadedMap => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckMapsWithAlreadyLoadedMap(
                NodeBase::Cast_CheckMapsWithAlreadyLoadedMap(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckDetectableCallable => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckDetectableCallable(
                NodeBase::Cast_CheckDetectableCallable(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckJSReceiverOrNullOrUndefined => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckJSReceiverOrNullOrUndefined(
                NodeBase::Cast_CheckJSReceiverOrNullOrUndefined(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckNotHole => {
            clone =
                &raw mut (*NodeBase::CloneRaw_CheckNotHole(NodeBase::Cast_CheckNotHole(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kCheckNotUndefined => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckNotUndefined(
                NodeBase::Cast_CheckNotUndefined(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckHoleyFloat64NotHoleOrUndefined => {
            clone = &raw mut (*NodeBase::CloneRaw_c26e(NodeBase::Cast_cec3(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kCheckNumber => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckNumber(NodeBase::Cast_CheckNumber(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kCheckSmi => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckSmi(NodeBase::Cast_CheckSmi(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kCheckString => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckString(NodeBase::Cast_CheckString(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kCheckStringOrStringWrapper => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckStringOrStringWrapper(
                NodeBase::Cast_CheckStringOrStringWrapper(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckStringOrOddball => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckStringOrOddball(
                NodeBase::Cast_CheckStringOrOddball(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckSymbol => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckSymbol(NodeBase::Cast_CheckSymbol(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kCheckValue => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckValue(NodeBase::Cast_CheckValue(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kCheckValueEqualsInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckValueEqualsInt32(
                NodeBase::Cast_CheckValueEqualsInt32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckFloat64SameValue => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckFloat64SameValue(
                NodeBase::Cast_CheckFloat64SameValue(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckValueEqualsString => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckValueEqualsString(
                NodeBase::Cast_CheckValueEqualsString(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckInstanceType => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckInstanceType(
                NodeBase::Cast_CheckInstanceType(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kDead => {
            clone = &raw mut (*NodeBase::CloneRaw_Dead(NodeBase::Cast_Dead(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kDebugBreak => {
            clone = &raw mut (*NodeBase::CloneRaw_DebugBreak(NodeBase::Cast_DebugBreak(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kRetain => {
            clone = &raw mut (*NodeBase::CloneRaw_Retain(NodeBase::Cast_Retain(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kMajorGCForCompilerTesting => {
            clone = &raw mut (*NodeBase::CloneRaw_MajorGCForCompilerTesting(
                NodeBase::Cast_MajorGCForCompilerTesting(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kFunctionEntryStackCheck => {
            clone = &raw mut (*NodeBase::CloneRaw_FunctionEntryStackCheck(
                NodeBase::Cast_FunctionEntryStackCheck(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kGeneratorStore => {
            clone = &raw mut (*NodeBase::CloneRaw_GeneratorStore(
                NodeBase::Cast_GeneratorStore(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kStoreMap => {
            clone = &raw mut (*NodeBase::CloneRaw_StoreMap(NodeBase::Cast_StoreMap(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kStoreFixedArrayElementWithWriteBarrier => {
            clone = &raw mut (*NodeBase::CloneRaw_53ef(NodeBase::Cast_2e22(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kStoreFixedArrayElementNoWriteBarrier => {
            clone = &raw mut (*NodeBase::CloneRaw_e624(NodeBase::Cast_cc72(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kStoreFixedDoubleArrayElement => {
            clone = &raw mut (*NodeBase::CloneRaw_StoreFixedDoubleArrayElement(
                NodeBase::Cast_StoreFixedDoubleArrayElement(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kStoreFixedDoubleArrayHole => {
            clone = &raw mut (*NodeBase::CloneRaw_StoreFixedDoubleArrayHole(
                NodeBase::Cast_StoreFixedDoubleArrayHole(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kStoreFixedHoleyDoubleArrayElement => {
            clone = &raw mut (*NodeBase::CloneRaw_d2ef(NodeBase::Cast_d9ad(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kStoreInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_StoreInt32(NodeBase::Cast_StoreInt32(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kStoreFloat64 => {
            clone =
                &raw mut (*NodeBase::CloneRaw_StoreFloat64(NodeBase::Cast_StoreFloat64(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kStoreIntTypedArrayElement => {
            clone = &raw mut (*NodeBase::CloneRaw_StoreIntTypedArrayElement(
                NodeBase::Cast_StoreIntTypedArrayElement(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kStoreDoubleTypedArrayElement => {
            clone = &raw mut (*NodeBase::CloneRaw_StoreDoubleTypedArrayElement(
                NodeBase::Cast_StoreDoubleTypedArrayElement(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kStoreIntConstantTypedArrayElement => {
            clone = &raw mut (*NodeBase::CloneRaw_880f(NodeBase::Cast_fb3d(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kStoreDoubleConstantTypedArrayElement => {
            clone = &raw mut (*NodeBase::CloneRaw_b0fd(NodeBase::Cast_c0da(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kStoreInt32DataViewElement => {
            clone = &raw mut (*NodeBase::CloneRaw_StoreInt32DataViewElement(
                NodeBase::Cast_StoreInt32DataViewElement(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kStoreDoubleDataViewElement => {
            clone = &raw mut (*NodeBase::CloneRaw_StoreDoubleDataViewElement(
                NodeBase::Cast_StoreDoubleDataViewElement(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kStoreTaggedFieldNoWriteBarrier => {
            clone = &raw mut (*NodeBase::CloneRaw_StoreTaggedFieldNoWriteBarrier(
                NodeBase::Cast_StoreTaggedFieldNoWriteBarrier(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kStoreTaggedFieldWithWriteBarrier => {
            clone = &raw mut (*NodeBase::CloneRaw_StoreTaggedFieldWithWriteBarrier(
                NodeBase::Cast_StoreTaggedFieldWithWriteBarrier(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kStoreSmiContextCell => {
            clone = &raw mut (*NodeBase::CloneRaw_StoreSmiContextCell(
                NodeBase::Cast_StoreSmiContextCell(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kStoreInt32ContextCell => {
            clone = &raw mut (*NodeBase::CloneRaw_StoreInt32ContextCell(
                NodeBase::Cast_StoreInt32ContextCell(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kStoreFloat64ContextCell => {
            clone = &raw mut (*NodeBase::CloneRaw_StoreFloat64ContextCell(
                NodeBase::Cast_StoreFloat64ContextCell(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kStoreContextSlotWithWriteBarrier => {
            clone = &raw mut (*NodeBase::CloneRaw_StoreContextSlotWithWriteBarrier(
                NodeBase::Cast_StoreContextSlotWithWriteBarrier(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kStoreTrustedPointerFieldWithWriteBarrier => {
            clone = &raw mut (*NodeBase::CloneRaw_bcf0(NodeBase::Cast_0e83(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kHandleNoHeapWritesInterrupt => {
            clone = &raw mut (*NodeBase::CloneRaw_HandleNoHeapWritesInterrupt(
                NodeBase::Cast_HandleNoHeapWritesInterrupt(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kReduceInterruptBudgetForLoop => {
            clone = &raw mut (*NodeBase::CloneRaw_ReduceInterruptBudgetForLoop(
                NodeBase::Cast_ReduceInterruptBudgetForLoop(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kReduceInterruptBudgetForReturn => {
            clone = &raw mut (*NodeBase::CloneRaw_ReduceInterruptBudgetForReturn(
                NodeBase::Cast_ReduceInterruptBudgetForReturn(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kThrowReferenceErrorIfTdzHole => {
            clone = &raw mut (*NodeBase::CloneRaw_ThrowReferenceErrorIfTdzHole(
                NodeBase::Cast_ThrowReferenceErrorIfTdzHole(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kThrowSuperNotCalledIfTdzHole => {
            clone = &raw mut (*NodeBase::CloneRaw_ThrowSuperNotCalledIfTdzHole(
                NodeBase::Cast_ThrowSuperNotCalledIfTdzHole(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kThrowSuperAlreadyCalledIfNotTdzHole => {
            clone = &raw mut (*NodeBase::CloneRaw_e7c4(NodeBase::Cast_3764(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kThrowIfNotCallable => {
            clone = &raw mut (*NodeBase::CloneRaw_ThrowIfNotCallable(
                NodeBase::Cast_ThrowIfNotCallable(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kThrowIfNotSuperConstructor => {
            clone = &raw mut (*NodeBase::CloneRaw_ThrowIfNotSuperConstructor(
                NodeBase::Cast_ThrowIfNotSuperConstructor(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kTransitionElementsKindOrCheckMap => {
            clone = &raw mut (*NodeBase::CloneRaw_TransitionElementsKindOrCheckMap(
                NodeBase::Cast_TransitionElementsKindOrCheckMap(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kSetContinuationPreservedEmbedderData => {
            clone = &raw mut (*NodeBase::CloneRaw_78aa(NodeBase::Cast_eb2d(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kFulfillPromise => {
            clone = &raw mut (*NodeBase::CloneRaw_FulfillPromise(
                NodeBase::Cast_FulfillPromise(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckMaglevType => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckMaglevType(
                NodeBase::Cast_CheckMaglevType(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kTrap => {
            clone = &raw mut (*NodeBase::CloneRaw_Trap(NodeBase::Cast_Trap(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kConstantGapMove => {
            clone = &raw mut (*NodeBase::CloneRaw_ConstantGapMove(
                NodeBase::Cast_ConstantGapMove(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kGapMove => {
            clone = &raw mut (*NodeBase::CloneRaw_GapMove(NodeBase::Cast_GapMove(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kTransitionAndStoreArrayElement => {
            clone = &raw mut (*NodeBase::CloneRaw_TransitionAndStoreArrayElement(
                NodeBase::Cast_TransitionAndStoreArrayElement(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kTurbofanStaticAssert => {
            clone = &raw mut (*NodeBase::CloneRaw_TurbofanStaticAssert(
                NodeBase::Cast_TurbofanStaticAssert(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kAssertPeeled => {
            clone =
                &raw mut (*NodeBase::CloneRaw_AssertPeeled(NodeBase::Cast_AssertPeeled(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kAssertEscapeAnalysisElided => {
            clone = &raw mut (*NodeBase::CloneRaw_AssertEscapeAnalysisElided(
                NodeBase::Cast_AssertEscapeAnalysisElided(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base;
        }
        opcode::kAssumeMap => {
            clone = &raw mut (*NodeBase::CloneRaw_AssumeMap(NodeBase::Cast_AssumeMap(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base;
        }
        opcode::kAssumeType => {
            clone = &raw mut (*NodeBase::CloneRaw_AssumeType(NodeBase::Cast_AssumeType(src as *mut NodeBase), zone))
                .base
                .base;
        }
        opcode::kIdentity => {
            clone = &raw mut (*NodeBase::CloneRaw_Identity(NodeBase::Cast_Identity(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kDeadValue => {
            clone = &raw mut (*NodeBase::CloneRaw_DeadValue(NodeBase::Cast_DeadValue(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kAllocationBlock => {
            clone = NodeBase::CloneRaw_AllocationBlock(NodeBase::Cast_AllocationBlock(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kArgumentsElements => {
            clone = NodeBase::CloneRaw_ArgumentsElements(NodeBase::Cast_ArgumentsElements(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kArgumentsLength => {
            clone = &raw mut (*NodeBase::CloneRaw_ArgumentsLength(
                NodeBase::Cast_ArgumentsLength(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kRestLength => {
            clone = NodeBase::CloneRaw_RestLength(NodeBase::Cast_RestLength(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kCall => {
            clone = NodeBase::CloneRaw_Call(NodeBase::Cast_Call(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kCallBuiltin => {
            clone = NodeBase::CloneRaw_CallBuiltin(NodeBase::Cast_CallBuiltin(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kCallForwardVarargs => {
            clone = NodeBase::CloneRaw_CallForwardVarargs(NodeBase::Cast_CallForwardVarargs(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kCallRuntime => {
            clone = NodeBase::CloneRaw_CallRuntime(NodeBase::Cast_CallRuntime(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kCallWithArrayLike => {
            clone = &raw mut (*NodeBase::CloneRaw_CallWithArrayLike(
                NodeBase::Cast_CallWithArrayLike(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCallWithSpread => {
            clone = &raw mut (*NodeBase::CloneRaw_CallWithSpread(
                NodeBase::Cast_CallWithSpread(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCallKnownApiFunction => {
            clone = &raw mut (*NodeBase::CloneRaw_CallKnownApiFunction(
                NodeBase::Cast_CallKnownApiFunction(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCallKnownBuiltin => {
            clone = NodeBase::CloneRaw_CallKnownBuiltin(NodeBase::Cast_CallKnownBuiltin(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kCallKnownJSFunction => {
            clone =
                NodeBase::CloneRaw_CallKnownJSFunction(NodeBase::Cast_CallKnownJSFunction(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kCallSelf => {
            clone = NodeBase::CloneRaw_CallSelf(NodeBase::Cast_CallSelf(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kConstruct => {
            clone = &raw mut (*NodeBase::CloneRaw_Construct(NodeBase::Cast_Construct(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kConstructForwardVarargs => {
            clone = NodeBase::CloneRaw_ConstructForwardVarargs(
                NodeBase::Cast_ConstructForwardVarargs(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckConstructResult => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckConstructResult(
                NodeBase::Cast_CheckConstructResult(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckDerivedConstructResult => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckDerivedConstructResult(
                NodeBase::Cast_CheckDerivedConstructResult(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kConstructWithSpread => {
            clone = &raw mut (*NodeBase::CloneRaw_ConstructWithSpread(
                NodeBase::Cast_ConstructWithSpread(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kConvertReceiver => {
            clone = &raw mut (*NodeBase::CloneRaw_ConvertReceiver(
                NodeBase::Cast_ConvertReceiver(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kConvertHoleToUndefined => {
            clone = &raw mut (*NodeBase::CloneRaw_ConvertHoleToUndefined(
                NodeBase::Cast_ConvertHoleToUndefined(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCreateArrayLiteral => {
            clone = &raw mut (*NodeBase::CloneRaw_CreateArrayLiteral(
                NodeBase::Cast_CreateArrayLiteral(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCreateShallowArrayLiteral => {
            clone = &raw mut (*NodeBase::CloneRaw_CreateShallowArrayLiteral(
                NodeBase::Cast_CreateShallowArrayLiteral(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCreateObjectLiteral => {
            clone = &raw mut (*NodeBase::CloneRaw_CreateObjectLiteral(
                NodeBase::Cast_CreateObjectLiteral(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCreateShallowObjectLiteral => {
            clone = &raw mut (*NodeBase::CloneRaw_CreateShallowObjectLiteral(
                NodeBase::Cast_CreateShallowObjectLiteral(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCreateFunctionContext => {
            clone = &raw mut (*NodeBase::CloneRaw_CreateFunctionContext(
                NodeBase::Cast_CreateFunctionContext(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCreateClosure => {
            clone =
                &raw mut (*NodeBase::CloneRaw_CreateClosure(NodeBase::Cast_CreateClosure(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kFastCreateClosure => {
            clone = &raw mut (*NodeBase::CloneRaw_FastCreateClosure(
                NodeBase::Cast_FastCreateClosure(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCreateRegExpLiteral => {
            clone = &raw mut (*NodeBase::CloneRaw_CreateRegExpLiteral(
                NodeBase::Cast_CreateRegExpLiteral(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kDeleteProperty => {
            clone = NodeBase::CloneRaw_DeleteProperty(NodeBase::Cast_DeleteProperty(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kEnsureWritableFastElements => {
            clone = &raw mut (*NodeBase::CloneRaw_EnsureWritableFastElements(
                NodeBase::Cast_EnsureWritableFastElements(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kExtendPropertiesBackingStore => {
            clone = &raw mut (*NodeBase::CloneRaw_ExtendPropertiesBackingStore(
                NodeBase::Cast_ExtendPropertiesBackingStore(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInlinedAllocation => {
            clone = &raw mut (*NodeBase::CloneRaw_InlinedAllocation(
                NodeBase::Cast_InlinedAllocation(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kForInPrepare => {
            clone =
                &raw mut (*NodeBase::CloneRaw_ForInPrepare(NodeBase::Cast_ForInPrepare(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kForInNext => {
            clone = &raw mut (*NodeBase::CloneRaw_ForInNext(NodeBase::Cast_ForInNext(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kGeneratorRestoreRegister => {
            clone = NodeBase::CloneRaw_GeneratorRestoreRegister(
                NodeBase::Cast_GeneratorRestoreRegister(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kGetIterator => {
            clone = NodeBase::CloneRaw_GetIterator(NodeBase::Cast_GetIterator(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kGetSecondReturnedValue => {
            clone = &raw mut (*NodeBase::CloneRaw_GetSecondReturnedValue(
                NodeBase::Cast_GetSecondReturnedValue(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kGetTemplateObject => {
            clone = &raw mut (*NodeBase::CloneRaw_GetTemplateObject(
                NodeBase::Cast_GetTemplateObject(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kHasInPrototypeChain => {
            clone = &raw mut (*NodeBase::CloneRaw_HasInPrototypeChain(
                NodeBase::Cast_HasInPrototypeChain(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInitialValue => {
            clone =
                NodeBase::CloneRaw_InitialValue(NodeBase::Cast_InitialValue(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kLoadTaggedField => {
            clone = NodeBase::CloneRaw_LoadTaggedField(NodeBase::Cast_LoadTaggedField(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kLoadContextSlotNoCells => {
            clone = NodeBase::CloneRaw_LoadContextSlotNoCells(
                NodeBase::Cast_LoadContextSlotNoCells(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadContextSlot => {
            clone = NodeBase::CloneRaw_LoadContextSlot(NodeBase::Cast_LoadContextSlot(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kLoadFloat64 => {
            clone = NodeBase::CloneRaw_LoadFloat64(NodeBase::Cast_LoadFloat64(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kLoadInt32 => {
            clone = NodeBase::CloneRaw_LoadInt32(NodeBase::Cast_LoadInt32(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kLoadTaggedFieldByFieldIndex => {
            clone = &raw mut (*NodeBase::CloneRaw_LoadTaggedFieldByFieldIndex(
                NodeBase::Cast_LoadTaggedFieldByFieldIndex(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kLoadFixedArrayElement => {
            clone = &raw mut (*NodeBase::CloneRaw_LoadFixedArrayElement(
                NodeBase::Cast_LoadFixedArrayElement(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kLoadFixedDoubleArrayElement => {
            clone = &raw mut (*NodeBase::CloneRaw_LoadFixedDoubleArrayElement(
                NodeBase::Cast_LoadFixedDoubleArrayElement(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kLoadHoleyFixedDoubleArrayElement => {
            clone = &raw mut (*NodeBase::CloneRaw_LoadHoleyFixedDoubleArrayElement(
                NodeBase::Cast_LoadHoleyFixedDoubleArrayElement(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kLoadInt32DataViewElement => {
            clone = &raw mut (*NodeBase::CloneRaw_LoadInt32DataViewElement(
                NodeBase::Cast_LoadInt32DataViewElement(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kLoadUint32DataViewElement => {
            clone = &raw mut (*NodeBase::CloneRaw_LoadUint32DataViewElement(
                NodeBase::Cast_LoadUint32DataViewElement(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kLoadDoubleDataViewElement => {
            clone = &raw mut (*NodeBase::CloneRaw_LoadDoubleDataViewElement(
                NodeBase::Cast_LoadDoubleDataViewElement(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kLoadTypedArrayLength => {
            clone = NodeBase::CloneRaw_LoadTypedArrayLength(
                NodeBase::Cast_LoadTypedArrayLength(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadDataViewByteLength => {
            clone = &raw mut (*NodeBase::CloneRaw_LoadDataViewByteLength(
                NodeBase::Cast_LoadDataViewByteLength(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kLoadDataViewDataPointer => {
            clone = &raw mut (*NodeBase::CloneRaw_LoadDataViewDataPointer(
                NodeBase::Cast_LoadDataViewDataPointer(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kLoadSignedIntTypedArrayElement => {
            clone = NodeBase::CloneRaw_LoadSignedIntTypedArrayElement(
                NodeBase::Cast_LoadSignedIntTypedArrayElement(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadUnsignedIntTypedArrayElement => {
            clone = NodeBase::CloneRaw_LoadUnsignedIntTypedArrayElement(
                NodeBase::Cast_LoadUnsignedIntTypedArrayElement(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadDoubleTypedArrayElement => {
            clone = NodeBase::CloneRaw_LoadDoubleTypedArrayElement(
                NodeBase::Cast_LoadDoubleTypedArrayElement(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kLoadSignedIntConstantTypedArrayElement => {
            clone = &raw mut (*NodeBase::CloneRaw_1515(NodeBase::Cast_cb01(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kLoadUnsignedIntConstantTypedArrayElement => {
            clone = &raw mut (*NodeBase::CloneRaw_7181(NodeBase::Cast_8f37(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kLoadDoubleConstantTypedArrayElement => {
            clone = &raw mut (*NodeBase::CloneRaw_47fd(NodeBase::Cast_f090(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kLoadEnumCacheLength => {
            clone = &raw mut (*NodeBase::CloneRaw_LoadEnumCacheLength(
                NodeBase::Cast_LoadEnumCacheLength(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kLoadGlobal => {
            clone = &raw mut (*NodeBase::CloneRaw_LoadGlobal(NodeBase::Cast_LoadGlobal(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kLoadNamedGeneric => {
            clone = &raw mut (*NodeBase::CloneRaw_LoadNamedGeneric(
                NodeBase::Cast_LoadNamedGeneric(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kLoadNamedFromSuperGeneric => {
            clone = &raw mut (*NodeBase::CloneRaw_LoadNamedFromSuperGeneric(
                NodeBase::Cast_LoadNamedFromSuperGeneric(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kLoadDictionaryField => {
            clone = &raw mut (*NodeBase::CloneRaw_LoadDictionaryField(
                NodeBase::Cast_LoadDictionaryField(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kMaybeGrowFastElements => {
            clone = NodeBase::CloneRaw_MaybeGrowFastElements(
                NodeBase::Cast_MaybeGrowFastElements(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kMigrateMapIfNeeded => {
            clone = &raw mut (*NodeBase::CloneRaw_MigrateMapIfNeeded(
                NodeBase::Cast_MigrateMapIfNeeded(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kSetNamedGeneric => {
            clone = &raw mut (*NodeBase::CloneRaw_SetNamedGeneric(
                NodeBase::Cast_SetNamedGeneric(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kDefineNamedOwnGeneric => {
            clone = &raw mut (*NodeBase::CloneRaw_DefineNamedOwnGeneric(
                NodeBase::Cast_DefineNamedOwnGeneric(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kStoreInArrayLiteralGeneric => {
            clone = &raw mut (*NodeBase::CloneRaw_StoreInArrayLiteralGeneric(
                NodeBase::Cast_StoreInArrayLiteralGeneric(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kStoreGlobal => {
            clone = &raw mut (*NodeBase::CloneRaw_StoreGlobal(NodeBase::Cast_StoreGlobal(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kGetKeyedGeneric => {
            clone = &raw mut (*NodeBase::CloneRaw_GetKeyedGeneric(
                NodeBase::Cast_GetKeyedGeneric(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kSetKeyedGeneric => {
            clone = &raw mut (*NodeBase::CloneRaw_SetKeyedGeneric(
                NodeBase::Cast_SetKeyedGeneric(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kDefineKeyedOwnGeneric => {
            clone = &raw mut (*NodeBase::CloneRaw_DefineKeyedOwnGeneric(
                NodeBase::Cast_DefineKeyedOwnGeneric(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kPhi => {}
        opcode::kRegisterInput => {
            clone =
                NodeBase::CloneRaw_RegisterInput(NodeBase::Cast_RegisterInput(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kCheckedInternalizedString => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedInternalizedString(
                NodeBase::Cast_CheckedInternalizedString(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kTruncateCheckedNumberAsSafeIntToInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_5a5a(NodeBase::Cast_306d(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kTruncateUnsafeNumberAsSafeIntToInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_ad4f(NodeBase::Cast_e430(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kTruncateFloat64AsSafeIntToInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_TruncateFloat64AsSafeIntToInt32(
                NodeBase::Cast_TruncateFloat64AsSafeIntToInt32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kTruncateHoleyFloat64AsSafeIntToInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_e0d2(NodeBase::Cast_3515(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kTruncateCheckedNumberOrOddballToInt32 => {
            clone = NodeBase::CloneRaw_b47e(NodeBase::Cast_1d04(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kTruncateUnsafeNumberOrOddballToInt32 => {
            clone = NodeBase::CloneRaw_8ba3(NodeBase::Cast_a046(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kTruncateFloat64ToInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_TruncateFloat64ToInt32(
                NodeBase::Cast_TruncateFloat64ToInt32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kTruncateHoleyFloat64ToInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_TruncateHoleyFloat64ToInt32(
                NodeBase::Cast_TruncateHoleyFloat64ToInt32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kTruncateUint32ToInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_TruncateUint32ToInt32(
                NodeBase::Cast_TruncateUint32ToInt32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32ToUint8Clamped => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32ToUint8Clamped(
                NodeBase::Cast_Int32ToUint8Clamped(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kUint32ToUint8Clamped => {
            clone = &raw mut (*NodeBase::CloneRaw_Uint32ToUint8Clamped(
                NodeBase::Cast_Uint32ToUint8Clamped(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kFloat64ToUint8Clamped => {
            clone = &raw mut (*NodeBase::CloneRaw_Float64ToUint8Clamped(
                NodeBase::Cast_Float64ToUint8Clamped(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedNumberOrOddballToUint8Clamped => {
            clone = &raw mut (*NodeBase::CloneRaw_39f0(NodeBase::Cast_bd4c(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kInt32CountLeadingZeros => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32CountLeadingZeros(
                NodeBase::Cast_Int32CountLeadingZeros(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kTaggedCountLeadingZeros => {
            clone = &raw mut (*NodeBase::CloneRaw_TaggedCountLeadingZeros(
                NodeBase::Cast_TaggedCountLeadingZeros(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kFloat64CountLeadingZeros => {
            clone = &raw mut (*NodeBase::CloneRaw_Float64CountLeadingZeros(
                NodeBase::Cast_Float64CountLeadingZeros(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kIntPtrToBoolean => {
            clone = &raw mut (*NodeBase::CloneRaw_IntPtrToBoolean(
                NodeBase::Cast_IntPtrToBoolean(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedNumberOrOddballToFloat64 => {
            clone = NodeBase::CloneRaw_CheckedNumberOrOddballToFloat64(
                NodeBase::Cast_CheckedNumberOrOddballToFloat64(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kCheckedNumberOrOddballToHoleyFloat64 => {
            clone = NodeBase::CloneRaw_9cec(NodeBase::Cast_8383(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kUnsafeNumberOrOddballToFloat64 => {
            clone = NodeBase::CloneRaw_UnsafeNumberOrOddballToFloat64(
                NodeBase::Cast_UnsafeNumberOrOddballToFloat64(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kUnsafeNumberOrOddballToHoleyFloat64 => {
            clone = NodeBase::CloneRaw_653f(NodeBase::Cast_7d6e(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kUnsafeHoleyFloat64ToFloat64 => {
            clone = &raw mut (*NodeBase::CloneRaw_UnsafeHoleyFloat64ToFloat64(
                NodeBase::Cast_UnsafeHoleyFloat64ToFloat64(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kUnsafeFloat64ToHoleyFloat64 => {
            clone = &raw mut (*NodeBase::CloneRaw_UnsafeFloat64ToHoleyFloat64(
                NodeBase::Cast_UnsafeFloat64ToHoleyFloat64(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kFloat64ToSilencedFloat64 => {
            clone = &raw mut (*NodeBase::CloneRaw_Float64ToSilencedFloat64(
                NodeBase::Cast_Float64ToSilencedFloat64(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kHoleyFloat64IsUndefinedOrHole => {
            clone = &raw mut (*NodeBase::CloneRaw_HoleyFloat64IsUndefinedOrHole(
                NodeBase::Cast_HoleyFloat64IsUndefinedOrHole(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kLogicalNot => {
            clone = &raw mut (*NodeBase::CloneRaw_LogicalNot(NodeBase::Cast_LogicalNot(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kSetPendingMessage => {
            clone = &raw mut (*NodeBase::CloneRaw_SetPendingMessage(
                NodeBase::Cast_SetPendingMessage(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kStringAt => {
            clone = &raw mut (*NodeBase::CloneRaw_StringAt(NodeBase::Cast_StringAt(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kStringEqual => {
            clone = NodeBase::CloneRaw_StringEqual(NodeBase::Cast_StringEqual(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kStringLength => {
            clone =
                &raw mut (*NodeBase::CloneRaw_StringLength(NodeBase::Cast_StringLength(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kStringConcat => {
            clone =
                &raw mut (*NodeBase::CloneRaw_StringConcat(NodeBase::Cast_StringConcat(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kStringIndexOf => {
            clone =
                &raw mut (*NodeBase::CloneRaw_StringIndexOf(NodeBase::Cast_StringIndexOf(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kStringLocaleCompareIntl => {
            clone = &raw mut (*NodeBase::CloneRaw_StringLocaleCompareIntl(
                NodeBase::Cast_StringLocaleCompareIntl(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kConsStringMap => {
            clone =
                &raw mut (*NodeBase::CloneRaw_ConsStringMap(NodeBase::Cast_ConsStringMap(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kUnwrapStringWrapper => {
            clone = &raw mut (*NodeBase::CloneRaw_UnwrapStringWrapper(
                NodeBase::Cast_UnwrapStringWrapper(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kToBoolean => {
            clone = &raw mut (*NodeBase::CloneRaw_ToBoolean(NodeBase::Cast_ToBoolean(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kToBooleanLogicalNot => {
            clone = &raw mut (*NodeBase::CloneRaw_ToBooleanLogicalNot(
                NodeBase::Cast_ToBooleanLogicalNot(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kAllocateElementsArray => {
            clone = NodeBase::CloneRaw_AllocateElementsArray(
                NodeBase::Cast_AllocateElementsArray(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kTaggedEqual => {
            clone = &raw mut (*NodeBase::CloneRaw_TaggedEqual(NodeBase::Cast_TaggedEqual(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kTaggedNotEqual => {
            clone = &raw mut (*NodeBase::CloneRaw_TaggedNotEqual(
                NodeBase::Cast_TaggedNotEqual(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kTestInstanceOf => {
            clone = &raw mut (*NodeBase::CloneRaw_TestInstanceOf(
                NodeBase::Cast_TestInstanceOf(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kTestUndetectable => {
            clone = &raw mut (*NodeBase::CloneRaw_TestUndetectable(
                NodeBase::Cast_TestUndetectable(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kTestTypeOf => {
            clone = NodeBase::CloneRaw_TestTypeOf(NodeBase::Cast_TestTypeOf(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kToName => {
            clone = &raw mut (*NodeBase::CloneRaw_ToName(NodeBase::Cast_ToName(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kToNumberOrNumeric => {
            clone = NodeBase::CloneRaw_ToNumberOrNumeric(NodeBase::Cast_ToNumberOrNumeric(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kToObject => {
            clone = &raw mut (*NodeBase::CloneRaw_ToObject(NodeBase::Cast_ToObject(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kToString => {
            clone = &raw mut (*NodeBase::CloneRaw_ToString(NodeBase::Cast_ToString(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kTransitionElementsKind => {
            clone = &raw mut (*NodeBase::CloneRaw_TransitionElementsKind(
                NodeBase::Cast_TransitionElementsKind(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32ToString => {
            clone =
                &raw mut (*NodeBase::CloneRaw_Int32ToString(NodeBase::Cast_Int32ToString(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kFloat64ToString => {
            clone = &raw mut (*NodeBase::CloneRaw_Float64ToString(
                NodeBase::Cast_Float64ToString(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kSmiToString => {
            clone = &raw mut (*NodeBase::CloneRaw_SmiToString(NodeBase::Cast_SmiToString(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kNumberToString => {
            clone = &raw mut (*NodeBase::CloneRaw_NumberToString(
                NodeBase::Cast_NumberToString(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kUpdateJSArrayLength => {
            clone = &raw mut (*NodeBase::CloneRaw_UpdateJSArrayLength(
                NodeBase::Cast_UpdateJSArrayLength(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kVirtualObject => {
            clone =
                NodeBase::CloneRaw_VirtualObject(NodeBase::Cast_VirtualObject(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kGetContinuationPreservedEmbedderData => {
            clone = &raw mut (*NodeBase::CloneRaw_a3b1(NodeBase::Cast_27d1(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kReturnedValue => {
            clone =
                &raw mut (*NodeBase::CloneRaw_ReturnedValue(NodeBase::Cast_ReturnedValue(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base;
        }
        opcode::kStringSlice => {
            clone = &raw mut (*NodeBase::CloneRaw_StringSlice(NodeBase::Cast_StringSlice(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kStringSubstring => {
            clone = &raw mut (*NodeBase::CloneRaw_StringSubstring(
                NodeBase::Cast_StringSubstring(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kHeapConstant => {
            clone =
                &raw mut (*NodeBase::CloneRaw_HeapConstant(NodeBase::Cast_HeapConstant(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kFloat64Constant => {
            clone = &raw mut (*NodeBase::CloneRaw_Float64Constant(
                NodeBase::Cast_Float64Constant(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kHoleyFloat64Constant => {
            clone = &raw mut (*NodeBase::CloneRaw_HoleyFloat64Constant(
                NodeBase::Cast_HoleyFloat64Constant(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32Constant => {
            clone =
                NodeBase::CloneRaw_Int32Constant(NodeBase::Cast_Int32Constant(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kUint32Constant => {
            clone = NodeBase::CloneRaw_Uint32Constant(NodeBase::Cast_Uint32Constant(src as *mut NodeBase), zone)
                as *mut Node;
        }
        opcode::kIntPtrConstant => {
            clone = &raw mut (*NodeBase::CloneRaw_IntPtrConstant(
                NodeBase::Cast_IntPtrConstant(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kRootConstant => {
            clone =
                NodeBase::CloneRaw_RootConstant(NodeBase::Cast_RootConstant(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kSmiConstant => {
            clone = &raw mut (*NodeBase::CloneRaw_SmiConstant(NodeBase::Cast_SmiConstant(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kTaggedIndexConstant => {
            clone = &raw mut (*NodeBase::CloneRaw_TaggedIndexConstant(
                NodeBase::Cast_TaggedIndexConstant(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kTrustedConstant => {
            clone = &raw mut (*NodeBase::CloneRaw_TrustedConstant(
                NodeBase::Cast_TrustedConstant(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kChangeInt32ToFloat64 => {
            clone = &raw mut (*NodeBase::CloneRaw_ChangeInt32ToFloat64(
                NodeBase::Cast_ChangeInt32ToFloat64(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kChangeInt32ToHoleyFloat64 => {
            clone = &raw mut (*NodeBase::CloneRaw_ChangeInt32ToHoleyFloat64(
                NodeBase::Cast_ChangeInt32ToHoleyFloat64(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kChangeIntPtrToFloat64 => {
            clone = &raw mut (*NodeBase::CloneRaw_ChangeIntPtrToFloat64(
                NodeBase::Cast_ChangeIntPtrToFloat64(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kChangeUint32ToFloat64 => {
            clone = &raw mut (*NodeBase::CloneRaw_ChangeUint32ToFloat64(
                NodeBase::Cast_ChangeUint32ToFloat64(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kChangeUint32ToHoleyFloat64 => {
            clone = &raw mut (*NodeBase::CloneRaw_ChangeUint32ToHoleyFloat64(
                NodeBase::Cast_ChangeUint32ToHoleyFloat64(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kChangeFloat64ToHoleyFloat64 => {
            clone = &raw mut (*NodeBase::CloneRaw_ChangeFloat64ToHoleyFloat64(
                NodeBase::Cast_ChangeFloat64ToHoleyFloat64(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedFloat64ToInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedFloat64ToInt32(
                NodeBase::Cast_CheckedFloat64ToInt32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedFloat64ToUint32 => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedFloat64ToUint32(
                NodeBase::Cast_CheckedFloat64ToUint32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedFloat64ToSmiSizedInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedFloat64ToSmiSizedInt32(
                NodeBase::Cast_CheckedFloat64ToSmiSizedInt32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedHoleyFloat64ToSmiSizedInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_d0cf(NodeBase::Cast_3490(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kCheckedHoleyFloat64ToInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedHoleyFloat64ToInt32(
                NodeBase::Cast_CheckedHoleyFloat64ToInt32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedHoleyFloat64ToUint32 => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedHoleyFloat64ToUint32(
                NodeBase::Cast_CheckedHoleyFloat64ToUint32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedHoleyFloat64ToFloat64 => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedHoleyFloat64ToFloat64(
                NodeBase::Cast_CheckedHoleyFloat64ToFloat64(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedInt32ToUint32 => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedInt32ToUint32(
                NodeBase::Cast_CheckedInt32ToUint32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedIntPtrToInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedIntPtrToInt32(
                NodeBase::Cast_CheckedIntPtrToInt32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedIntPtrToUint32 => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedIntPtrToUint32(
                NodeBase::Cast_CheckedIntPtrToUint32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedObjectToIndex => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedObjectToIndex(
                NodeBase::Cast_CheckedObjectToIndex(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedNumberToInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedNumberToInt32(
                NodeBase::Cast_CheckedNumberToInt32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedNumberToFloat64 => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedNumberToFloat64(
                NodeBase::Cast_CheckedNumberToFloat64(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedSmiSizedInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedSmiSizedInt32(
                NodeBase::Cast_CheckedSmiSizedInt32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedSmiTagFloat64 => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedSmiTagFloat64(
                NodeBase::Cast_CheckedSmiTagFloat64(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedSmiTagHoleyFloat64 => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedSmiTagHoleyFloat64(
                NodeBase::Cast_CheckedSmiTagHoleyFloat64(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedSmiTagInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedSmiTagInt32(
                NodeBase::Cast_CheckedSmiTagInt32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedSmiTagIntPtr => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedSmiTagIntPtr(
                NodeBase::Cast_CheckedSmiTagIntPtr(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedSmiTagUint32 => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedSmiTagUint32(
                NodeBase::Cast_CheckedSmiTagUint32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedSmiUntag => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedSmiUntag(
                NodeBase::Cast_CheckedSmiUntag(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedUint32ToInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedUint32ToInt32(
                NodeBase::Cast_CheckedUint32ToInt32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kFloat64ToTagged => {
            clone = &raw mut (*NodeBase::CloneRaw_Float64ToTagged(
                NodeBase::Cast_Float64ToTagged(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kHoleyFloat64ToTagged => {
            clone = &raw mut (*NodeBase::CloneRaw_HoleyFloat64ToTagged(
                NodeBase::Cast_HoleyFloat64ToTagged(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32ToNumber => {
            clone =
                &raw mut (*NodeBase::CloneRaw_Int32ToNumber(NodeBase::Cast_Int32ToNumber(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kIntPtrToNumber => {
            clone = &raw mut (*NodeBase::CloneRaw_IntPtrToNumber(
                NodeBase::Cast_IntPtrToNumber(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kUint32ToNumber => {
            clone = &raw mut (*NodeBase::CloneRaw_Uint32ToNumber(
                NodeBase::Cast_Uint32ToNumber(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kUnsafeFloat64ToInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_UnsafeFloat64ToInt32(
                NodeBase::Cast_UnsafeFloat64ToInt32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kUnsafeHoleyFloat64ToInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_UnsafeHoleyFloat64ToInt32(
                NodeBase::Cast_UnsafeHoleyFloat64ToInt32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kUnsafeInt32ToUint32 => {
            clone = &raw mut (*NodeBase::CloneRaw_UnsafeInt32ToUint32(
                NodeBase::Cast_UnsafeInt32ToUint32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kUnsafeNumberToFloat64 => {
            clone = &raw mut (*NodeBase::CloneRaw_UnsafeNumberToFloat64(
                NodeBase::Cast_UnsafeNumberToFloat64(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kUnsafeSmiTagInt32 => {
            clone = &raw mut (*NodeBase::CloneRaw_UnsafeSmiTagInt32(
                NodeBase::Cast_UnsafeSmiTagInt32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kUnsafeSmiTagFloat64 => {
            clone = &raw mut (*NodeBase::CloneRaw_UnsafeSmiTagFloat64(
                NodeBase::Cast_UnsafeSmiTagFloat64(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kUnsafeSmiTagHoleyFloat64 => {
            clone = &raw mut (*NodeBase::CloneRaw_UnsafeSmiTagHoleyFloat64(
                NodeBase::Cast_UnsafeSmiTagHoleyFloat64(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kUnsafeSmiTagIntPtr => {
            clone = &raw mut (*NodeBase::CloneRaw_UnsafeSmiTagIntPtr(
                NodeBase::Cast_UnsafeSmiTagIntPtr(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kUnsafeSmiTagUint32 => {
            clone = &raw mut (*NodeBase::CloneRaw_UnsafeSmiTagUint32(
                NodeBase::Cast_UnsafeSmiTagUint32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kUnsafeSmiUntag => {
            clone = &raw mut (*NodeBase::CloneRaw_UnsafeSmiUntag(
                NodeBase::Cast_UnsafeSmiUntag(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32BitwiseAnd => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32BitwiseAnd(
                NodeBase::Cast_Int32BitwiseAnd(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32BitwiseOr => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32BitwiseOr(
                NodeBase::Cast_Int32BitwiseOr(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32BitwiseXor => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32BitwiseXor(
                NodeBase::Cast_Int32BitwiseXor(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32ShiftLeft => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32ShiftLeft(
                NodeBase::Cast_Int32ShiftLeft(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32ShiftRight => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32ShiftRight(
                NodeBase::Cast_Int32ShiftRight(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32ShiftRightLogical => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32ShiftRightLogical(
                NodeBase::Cast_Int32ShiftRightLogical(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32AbsWithOverflow => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32AbsWithOverflow(
                NodeBase::Cast_Int32AbsWithOverflow(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32Add => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32Add(NodeBase::Cast_Int32Add(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kInt32Subtract => {
            clone =
                &raw mut (*NodeBase::CloneRaw_Int32Subtract(NodeBase::Cast_Int32Subtract(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kInt32Multiply => {
            clone =
                &raw mut (*NodeBase::CloneRaw_Int32Multiply(NodeBase::Cast_Int32Multiply(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kInt32MultiplyOverflownBits => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32MultiplyOverflownBits(
                NodeBase::Cast_Int32MultiplyOverflownBits(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32Divide => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32Divide(NodeBase::Cast_Int32Divide(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kInt32Increment => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32Increment(
                NodeBase::Cast_Int32Increment(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32Decrement => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32Decrement(
                NodeBase::Cast_Int32Decrement(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32AddWithOverflow => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32AddWithOverflow(
                NodeBase::Cast_Int32AddWithOverflow(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32SubtractWithOverflow => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32SubtractWithOverflow(
                NodeBase::Cast_Int32SubtractWithOverflow(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32MultiplyWithOverflow => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32MultiplyWithOverflow(
                NodeBase::Cast_Int32MultiplyWithOverflow(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32DivideWithOverflow => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32DivideWithOverflow(
                NodeBase::Cast_Int32DivideWithOverflow(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32ModulusWithOverflow => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32ModulusWithOverflow(
                NodeBase::Cast_Int32ModulusWithOverflow(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32BitwiseNot => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32BitwiseNot(
                NodeBase::Cast_Int32BitwiseNot(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32NegateWithOverflow => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32NegateWithOverflow(
                NodeBase::Cast_Int32NegateWithOverflow(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32IncrementWithOverflow => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32IncrementWithOverflow(
                NodeBase::Cast_Int32IncrementWithOverflow(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32DecrementWithOverflow => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32DecrementWithOverflow(
                NodeBase::Cast_Int32DecrementWithOverflow(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kInt32Compare => {
            clone =
                &raw mut (*NodeBase::CloneRaw_Int32Compare(NodeBase::Cast_Int32Compare(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kInt32ToBoolean => {
            clone = &raw mut (*NodeBase::CloneRaw_Int32ToBoolean(
                NodeBase::Cast_Int32ToBoolean(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kFloat64Abs => {
            clone = &raw mut (*NodeBase::CloneRaw_Float64Abs(NodeBase::Cast_Float64Abs(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kFloat64Add => {
            clone = &raw mut (*NodeBase::CloneRaw_Float64Add(NodeBase::Cast_Float64Add(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kFloat64SpeculateSafeAdd => {
            clone = &raw mut (*NodeBase::CloneRaw_Float64SpeculateSafeAdd(
                NodeBase::Cast_Float64SpeculateSafeAdd(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kFloat64Subtract => {
            clone = &raw mut (*NodeBase::CloneRaw_Float64Subtract(
                NodeBase::Cast_Float64Subtract(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kFloat64Multiply => {
            clone = &raw mut (*NodeBase::CloneRaw_Float64Multiply(
                NodeBase::Cast_Float64Multiply(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kFloat64Divide => {
            clone =
                &raw mut (*NodeBase::CloneRaw_Float64Divide(NodeBase::Cast_Float64Divide(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kFloat64Exponentiate => {
            clone = &raw mut (*NodeBase::CloneRaw_Float64Exponentiate(
                NodeBase::Cast_Float64Exponentiate(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kFloat64Modulus => {
            clone = &raw mut (*NodeBase::CloneRaw_Float64Modulus(
                NodeBase::Cast_Float64Modulus(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kFloat64Negate => {
            clone =
                &raw mut (*NodeBase::CloneRaw_Float64Negate(NodeBase::Cast_Float64Negate(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kFloat64Max => {
            clone = &raw mut (*NodeBase::CloneRaw_Float64Max(NodeBase::Cast_Float64Max(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kFloat64Min => {
            clone = &raw mut (*NodeBase::CloneRaw_Float64Min(NodeBase::Cast_Float64Min(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kFloat64RoundToFloat32 => {
            clone = &raw mut (*NodeBase::CloneRaw_Float64RoundToFloat32(
                NodeBase::Cast_Float64RoundToFloat32(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kFloat64Round => {
            clone =
                NodeBase::CloneRaw_Float64Round(NodeBase::Cast_Float64Round(src as *mut NodeBase), zone) as *mut Node;
        }
        opcode::kFloat64Compare => {
            clone = &raw mut (*NodeBase::CloneRaw_Float64Compare(
                NodeBase::Cast_Float64Compare(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kFloat64SameValue => {
            clone = &raw mut (*NodeBase::CloneRaw_Float64SameValue(
                NodeBase::Cast_Float64SameValue(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kFloat64ToBoolean => {
            clone = &raw mut (*NodeBase::CloneRaw_Float64ToBoolean(
                NodeBase::Cast_Float64ToBoolean(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kFloat64Ieee754Unary => {
            clone =
                NodeBase::CloneRaw_Float64Ieee754Unary(NodeBase::Cast_Float64Ieee754Unary(src as *mut NodeBase), zone)
                    as *mut Node;
        }
        opcode::kFloat64Ieee754Binary => {
            clone = NodeBase::CloneRaw_Float64Ieee754Binary(
                NodeBase::Cast_Float64Ieee754Binary(src as *mut NodeBase),
                zone,
            ) as *mut Node;
        }
        opcode::kFloat64Sqrt => {
            clone = &raw mut (*NodeBase::CloneRaw_Float64Sqrt(NodeBase::Cast_Float64Sqrt(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kCheckedSmiIncrement => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedSmiIncrement(
                NodeBase::Cast_CheckedSmiIncrement(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kCheckedSmiDecrement => {
            clone = &raw mut (*NodeBase::CloneRaw_CheckedSmiDecrement(
                NodeBase::Cast_CheckedSmiDecrement(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kGenericAdd => {
            clone = &raw mut (*NodeBase::CloneRaw_GenericAdd(NodeBase::Cast_GenericAdd(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kGenericSubtract => {
            clone = &raw mut (*NodeBase::CloneRaw_GenericSubtract(
                NodeBase::Cast_GenericSubtract(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kGenericMultiply => {
            clone = &raw mut (*NodeBase::CloneRaw_GenericMultiply(
                NodeBase::Cast_GenericMultiply(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kGenericDivide => {
            clone =
                &raw mut (*NodeBase::CloneRaw_GenericDivide(NodeBase::Cast_GenericDivide(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kGenericModulus => {
            clone = &raw mut (*NodeBase::CloneRaw_GenericModulus(
                NodeBase::Cast_GenericModulus(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kGenericExponentiate => {
            clone = &raw mut (*NodeBase::CloneRaw_GenericExponentiate(
                NodeBase::Cast_GenericExponentiate(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kGenericBitwiseAnd => {
            clone = &raw mut (*NodeBase::CloneRaw_GenericBitwiseAnd(
                NodeBase::Cast_GenericBitwiseAnd(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kGenericBitwiseOr => {
            clone = &raw mut (*NodeBase::CloneRaw_GenericBitwiseOr(
                NodeBase::Cast_GenericBitwiseOr(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kGenericBitwiseXor => {
            clone = &raw mut (*NodeBase::CloneRaw_GenericBitwiseXor(
                NodeBase::Cast_GenericBitwiseXor(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kGenericShiftLeft => {
            clone = &raw mut (*NodeBase::CloneRaw_GenericShiftLeft(
                NodeBase::Cast_GenericShiftLeft(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kGenericShiftRight => {
            clone = &raw mut (*NodeBase::CloneRaw_GenericShiftRight(
                NodeBase::Cast_GenericShiftRight(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kGenericShiftRightLogical => {
            clone = &raw mut (*NodeBase::CloneRaw_GenericShiftRightLogical(
                NodeBase::Cast_GenericShiftRightLogical(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kGenericBitwiseNot => {
            clone = &raw mut (*NodeBase::CloneRaw_GenericBitwiseNot(
                NodeBase::Cast_GenericBitwiseNot(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kGenericNegate => {
            clone =
                &raw mut (*NodeBase::CloneRaw_GenericNegate(NodeBase::Cast_GenericNegate(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kGenericIncrement => {
            clone = &raw mut (*NodeBase::CloneRaw_GenericIncrement(
                NodeBase::Cast_GenericIncrement(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kGenericDecrement => {
            clone = &raw mut (*NodeBase::CloneRaw_GenericDecrement(
                NodeBase::Cast_GenericDecrement(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kGenericEqual => {
            clone =
                &raw mut (*NodeBase::CloneRaw_GenericEqual(NodeBase::Cast_GenericEqual(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kGenericStrictEqual => {
            clone = &raw mut (*NodeBase::CloneRaw_GenericStrictEqual(
                NodeBase::Cast_GenericStrictEqual(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kGenericLessThan => {
            clone = &raw mut (*NodeBase::CloneRaw_GenericLessThan(
                NodeBase::Cast_GenericLessThan(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kGenericLessThanOrEqual => {
            clone = &raw mut (*NodeBase::CloneRaw_GenericLessThanOrEqual(
                NodeBase::Cast_GenericLessThanOrEqual(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kGenericGreaterThan => {
            clone = &raw mut (*NodeBase::CloneRaw_GenericGreaterThan(
                NodeBase::Cast_GenericGreaterThan(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kGenericGreaterThanOrEqual => {
            clone = &raw mut (*NodeBase::CloneRaw_GenericGreaterThanOrEqual(
                NodeBase::Cast_GenericGreaterThanOrEqual(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kBigIntBinaryOperation => {
            clone = &raw mut (*NodeBase::CloneRaw_BigIntBinaryOperation(
                NodeBase::Cast_BigIntBinaryOperation(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kBigIntCompare => {
            clone =
                &raw mut (*NodeBase::CloneRaw_BigIntCompare(NodeBase::Cast_BigIntCompare(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kBigIntNegate => {
            clone =
                &raw mut (*NodeBase::CloneRaw_BigIntNegate(NodeBase::Cast_BigIntNegate(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kBuiltinStringFromCharCode => {
            clone = &raw mut (*NodeBase::CloneRaw_BuiltinStringFromCharCode(
                NodeBase::Cast_BuiltinStringFromCharCode(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kBuiltinStringPrototypeCharCodeOrCodePointAt => {
            clone = &raw mut (*NodeBase::CloneRaw_c380(NodeBase::Cast_9129(src as *mut NodeBase), zone))
                .base
                .base
                .base
                .base
                .base;
        }
        opcode::kCreateFastArrayElements => {
            clone = &raw mut (*NodeBase::CloneRaw_CreateFastArrayElements(
                NodeBase::Cast_CreateFastArrayElements(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kNewConsString => {
            clone =
                &raw mut (*NodeBase::CloneRaw_NewConsString(NodeBase::Cast_NewConsString(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kMapPrototypeGet => {
            clone = &raw mut (*NodeBase::CloneRaw_MapPrototypeGet(
                NodeBase::Cast_MapPrototypeGet(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kMapPrototypeGetInt32Key => {
            clone = &raw mut (*NodeBase::CloneRaw_MapPrototypeGetInt32Key(
                NodeBase::Cast_MapPrototypeGetInt32Key(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kSetPrototypeHas => {
            clone = &raw mut (*NodeBase::CloneRaw_SetPrototypeHas(
                NodeBase::Cast_SetPrototypeHas(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kWeakMapPrototypeGet => {
            clone = &raw mut (*NodeBase::CloneRaw_WeakMapPrototypeGet(
                NodeBase::Cast_WeakMapPrototypeGet(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        opcode::kObjectIsArray => {
            clone =
                &raw mut (*NodeBase::CloneRaw_ObjectIsArray(NodeBase::Cast_ObjectIsArray(src as *mut NodeBase), zone))
                    .base
                    .base
                    .base
                    .base
                    .base;
        }
        opcode::kProcessWasmArgument => {
            clone = &raw mut (*NodeBase::CloneRaw_ProcessWasmArgument(
                NodeBase::Cast_ProcessWasmArgument(src as *mut NodeBase),
                zone,
            ))
            .base
            .base
            .base
            .base
            .base;
        }
        _ => {}
    }
    rt::check!(!clone.is_null(), V8_Fatal, c"(clone) != nullptr");
    let mut i: i32 = 0;
    while i < NodeBase::input_count(clone as *const NodeBase) {
        'next: {
            let in_: *mut ValueNode = NodeBase::input(src as *mut NodeBase, i).node();
            if in_.is_null() {
                break 'next;
            }
            NodeBase::set_input(clone as *mut NodeBase, i, Remap(vmap, in_));
        }
        i = i.wrapping_add(1);
    }
    // Patch eager/lazy deopt info: clone the deopt frame chain.
    RemapClonedDeoptInfo(src as *mut NodeBase, clone as *mut NodeBase, vmap, zone);
    clone
}

// Returns true if the node is safe to omit from the peeled iteration.
// These nodes (loop-interrupt + OSR triggers) are only meaningful at the
// loop's back-edge and produce no value used elsewhere.
pub unsafe fn IsSkippableInPeel(node: *mut Node) -> bool {
    NodeBase::Is_HandleNoHeapWritesInterrupt(node as *const NodeBase)
        || NodeBase::Is_ReduceInterruptBudgetForLoop(node as *const NodeBase)
}

// TODO(victorgomes): This might be too conservative. To investigate.
// Returns true if cloning `node` would corrupt graph-level bookkeeping that
// the peeler cannot replicate (escape/elide maps for allocations, context
// allocation tracking, etc.). Conservative; opcodes get added here as their
// side tables are understood.
pub unsafe fn NodeHasUntrackableSideState(node: *mut Node) -> bool {
    match NodeBase::opcode(node as *const NodeBase) {
        opcode::kInlinedAllocation
        | opcode::kAllocationBlock
        | opcode::kAllocateElementsArray
        | opcode::kCreateFunctionContext => true,
        _ => false,
    }
}

// Substitutes Phi references inside a deopt-info's frame chain. For each
// ValueNode reference that is a key in `replacements` (the keys are always
// Phis), replaces it with the mapped value, updating use counts. Used by the
// peeler to redirect downstream deopt-frame references from loop header
// phis to the peel-exit-merge (PEM) phis. Goes through every input the
// visitor exposes — closure, frame_state values, inlined arguments,
// stub-frame receiver/context, builtin-continuation parameters/context —
// so the rewire covers all four DeoptFrame::FrameType variants.
pub unsafe fn RewireDeoptFramePhiRefs_EagerDeoptInfo(
    info: *mut EagerDeoptInfo,
    replacements: *const ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq,
) {
    EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_ab856(
        info,
        &mut RewireDeoptFramePhiRefs_EagerDeoptInfo_Lambda { replacements },
    );
}

pub unsafe fn RewireDeoptFramePhiRefs_LazyDeoptInfo(
    info: *mut LazyDeoptInfo,
    replacements: *const ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq,
) {
    LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_e1000(
        info,
        &mut RewireDeoptFramePhiRefs_LazyDeoptInfo_Lambda { replacements },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RewireDeoptFramePhiRefs_LazyDeoptInfo_Lambda {
    pub replacements: *const ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RewireDeoptFramePhiRefs_EagerDeoptInfo_Lambda {
    pub replacements: *const ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq,
}

impl RewireDeoptFramePhiRefs_EagerDeoptInfo_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut ValueNode) {
        let phi = NodeBase::TryCast_Phi(&raw mut (**slot).base.base);
        if phi.is_null() {
            return;
        }
        let it =
            raw_hash_set_20a8::find_Phi_ptr_const(&raw const (*(*this).replacements).base.base.base, &raw const phi);
        if container_internal_op_eq_const_iterator_ref_const_iterator_ref_ead9a(
            &raw const it,
            &raw_hash_set_20a8::end_const(&raw const (*(*this).replacements).base.base.base),
        ) {
            return;
        }
        *slot = (*raw_hash_set_20a8_const_iterator::op_arrow(&raw const it)).second as *mut ValueNode;
        ValueNode::remove_use(phi as *mut ValueNode);
        ValueNode::add_use(*slot);
    }
}

impl RewireDeoptFramePhiRefs_LazyDeoptInfo_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut ValueNode) {
        let phi = NodeBase::TryCast_Phi(&raw mut (**slot).base.base);
        if phi.is_null() {
            return;
        }
        let it =
            raw_hash_set_20a8::find_Phi_ptr_const(&raw const (*(*this).replacements).base.base.base, &raw const phi);
        if container_internal_op_eq_const_iterator_ref_const_iterator_ref_ead9a(
            &raw const it,
            &raw_hash_set_20a8::end_const(&raw const (*(*this).replacements).base.base.base),
        ) {
            return;
        }
        *slot = (*raw_hash_set_20a8_const_iterator::op_arrow(&raw const it)).second as *mut ValueNode;
        ValueNode::remove_use(phi as *mut ValueNode);
        ValueNode::add_use(*slot);
    }
}

// Rewrites a node's input references that match the replacements map.
pub unsafe fn RewireNodeInputs(node: *mut NodeBase, replacements: *const ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq) {
    let mut i: i32 = 0;
    while i < NodeBase::input_count(node) {
        'next: {
            let in_: *mut ValueNode = NodeBase::input(node, i).node();
            if in_.is_null() {
                break 'next;
            }
            let in_phi = NodeBase::TryCast_Phi(&raw mut (*in_).base.base);
            if !in_phi.is_null() {
                let it =
                    raw_hash_set_20a8::find_Phi_ptr_const(&raw const (*replacements).base.base.base, &raw const in_phi);
                if container_internal_op_ne_const_iterator_ref_const_iterator_ref_8eb08(
                    &raw const it,
                    &raw_hash_set_20a8::end_const(&raw const (*replacements).base.base.base),
                ) {
                    NodeBase::change_input(
                        node,
                        i,
                        (*raw_hash_set_20a8_const_iterator::op_arrow(&raw const it)).second as *mut ValueNode,
                    );
                }
            }
        }
        i = i.wrapping_add(1);
    }
}

// Rewrites every successor target of `control` from `from` to `to` in place.
// Returns the number of edges retargeted.
pub unsafe fn RetargetControlSuccessors(control: *mut ControlNode, from: *mut BasicBlock, to: *mut BasicBlock) {
    let uc = NodeBase::TryCast_UnconditionalControlNode(control as *mut NodeBase);
    if !uc.is_null() {
        if UnconditionalControlNode::target(uc) == from {
            UnconditionalControlNode::set_target(uc, to);
        }
    } else {
        let br = NodeBase::TryCast_BranchControlNode(control as *mut NodeBase);
        if !br.is_null() {
            if BranchControlNode::if_true(br) == from {
                BranchControlNode::set_if_true(br, to);
            }
            if BranchControlNode::if_false(br) == from {
                BranchControlNode::set_if_false(br, to);
            }
        } else {
            let sw = NodeBase::TryCast_Switch(control as *mut NodeBase);
            if !sw.is_null() {
                let mut i: i32 = 0;
                while i < Switch::size(sw) {
                    if BasicBlockRef::block_ptr(Switch::targets(sw).offset(i as isize)) == from {
                        BasicBlockRef::set_block_ptr(Switch::targets(sw).offset(i as isize), to);
                    }
                    i = i.wrapping_add(1);
                }
                if Switch::has_fallthrough(sw) && Switch::fallthrough(sw) == from {
                    Switch::set_fallthrough(sw, to);
                }
            }
        }
    }
}

impl MaglevLoopPeeler {
    // Matches each recorded peelable loop (identified during graph building by its
    // owning compilation unit and loop-header bytecode offset) to its loop-header
    // BasicBlock in the final, post-inlining graph, caching it in info.header.
    pub unsafe fn ResolveLoopHeader(this: *mut Self) {
        let range_1: *mut internal_ZoneVector_BasicBlock_ptr_8d3f0 = Graph::blocks((*this).graph_);
        for block in rt::values(
            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(range_1),
            internal_ZoneVector_BasicBlock_ptr_8d3f0::end(range_1),
        ) {
            if !BasicBlock::is_loop(block) {
                continue;
            }
            if !BasicBlock::is_dead(block)
                && !MergePointInterpreterFrameState::is_resumable_loop(BasicBlock::state(block))
            {
                internal_ZoneVector_BasicBlock_ptr_8d3f0::push_back(&raw mut (*this).loop_headers_, &raw const block);
            }
            let header_offset = LoopHeaderBytecodeOffset(block);
            let unit: *const MaglevCompilationUnit = MergePointInterpreterFrameState::unit(BasicBlock::state(block));
            let it = find_if_MaglevLoopPeelInfo_ptr_Lambda(
                MaglevPeelableLoops::begin(Graph::peelable_loops((*this).graph_)),
                MaglevPeelableLoops::end(Graph::peelable_loops((*this).graph_)),
                MaglevLoopPeeler_ResolveLoopHeader_Lambda { unit, header_offset },
            );
            if it != MaglevPeelableLoops::end(Graph::peelable_loops((*this).graph_)) {
                (*it).header = block;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_ResolveLoopHeader_Lambda {
    pub unit: *const MaglevCompilationUnit,
    pub header_offset: i32,
}

impl MaglevLoopPeeler_ResolveLoopHeader_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, info: *const MaglevLoopPeelInfo) -> bool {
        (*info).unit == (*this).unit && (*info).loop_header_offset == (*this).header_offset
    }
}

impl MaglevLoopPeeler {
    // Walks the graph in RPO from `header` to the back-edge to compute the
    // natural-loop body. A block belongs to the loop iff it lies on the RPO
    // segment between the header and the (unique) back-edge predecessor and is
    // reducible-entry (all of its predecessors are already in the body). On the
    // way, the function collects:
    //   - body blocks in RPO with the back-edge cut,
    //   - the unique back-edge predecessor (block whose JumpLoop targets header),
    //   - one ExitEdge per body-block successor that leaves body_set, walking
    //     past any existing kEdgeSplit pass-through to find the real downstream
    //     block and recording the absorbed edge-split as `original_es`.
    // TODO(victorgomes): finding the body by walking backward from the back-edge
    // (à la Turboshaft's LoopFinder) is more precise than this forward RPO walk
    // (e.g. it wouldn't count a block reached only via a `break` as in-loop);
    // switch to it in a follow-up.
    // Bails on:
    //   - a nested loop in the body (a body block that is itself a loop header);
    //     this is what restricts peeling to innermost loops,
    //   - a body block with attached exception handlers.
    pub unsafe fn BuildLoopInfo(ret: *mut optional_LoopInfo, this: *mut Self, header: *mut BasicBlock) {
        let header_offset = LoopHeaderBytecodeOffset(header);
        let mut loop_ = rt::room!(MaglevLoopPeeler_LoopInfo);
        MaglevLoopPeeler_LoopInfo::ctor(&raw mut loop_, Self::zone(this));
        let _loop = rt::guard(&raw mut loop_);
        loop_.preheader = BasicBlock::forward_predecessor(header);
        let backedge = BasicBlock::backedge_predecessor(header);
        // Walk RPO from header to backedge inclusive. For a reducible innermost
        // loop, body == RPO[header..backedge]. Build body and body_set in one
        // pass; bail on nested loops and irreducible entry blocks. After the
        // walk, body.front() == header and body.back() == backedge.
        let mut it = find_10f1(
            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(Graph::blocks((*this).graph_)),
            internal_ZoneVector_BasicBlock_ptr_8d3f0::end(Graph::blocks((*this).graph_)),
            &raw const header,
        );
        internal_ZoneVector_BasicBlock_ptr_8d3f0::push_back(&raw mut loop_.body, &raw const header);
        raw_hash_set_4215::insert_BasicBlock_ptr_0(&raw mut loop_.body_set.base.base, &raw const header);
        if header == backedge {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                && Tracer::IsEnabled(&raw const (*this).tracer_)
            {
                {
                    rt::large_temp!(t_1, TraceLogger);
                    TraceLogger::ctor(t_1.p(), &raw const (*this).tracer_);
                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_49acb(
                        TraceLogger::op_shl_i32(
                            TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_4c2ea(
                                TraceLogger::op_shl_TraceColor(
                                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_e5e97(
                                        t_1.live(),
                                        c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                    ),
                                    trace_color::kDarkRed,
                                ),
                                c"@".as_ptr() as *const [i8; 2],
                            ),
                            header_offset,
                        ),
                        c": skip (infinite loop)".as_ptr() as *const [i8; 23],
                    )
                };
            }
            *ret = optional_LoopInfo::new(nullopt);
            return;
        }
        it = it.add(1);
        loop {
            let mut b = *it;
            if BasicBlock::is_loop(b) {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                    && Tracer::IsEnabled(&raw const (*this).tracer_)
                {
                    {
                        rt::large_temp!(t_2, TraceLogger);
                        TraceLogger::ctor(t_2.p(), &raw const (*this).tracer_);
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_49acb(
                            TraceLogger::op_shl_i32(
                                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_4c2ea(
                                    TraceLogger::op_shl_TraceColor(
                                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_e5e97(
                                            t_2.live(),
                                            c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                        ),
                                        trace_color::kDarkRed,
                                    ),
                                    c"@".as_ptr() as *const [i8; 2],
                                ),
                                header_offset,
                            ),
                            c": skip (not innermost)".as_ptr() as *const [i8; 23],
                        )
                    };
                }
                *ret = optional_LoopInfo::new(nullopt);
                return;
            }
            internal_ZoneVector_BasicBlock_ptr_8d3f0::push_back(&raw mut loop_.body, &raw const b);
            raw_hash_set_4215::insert_BasicBlock_ptr_0(&raw mut loop_.body_set.base.base, &raw const b);
            let is_3 = *it != backedge;
            it = it.add(1);
            if !is_3 {
                break;
            }
        }
        // Classify out-of-body successor edges and collect exit edges.
        for mut b in rt::values(
            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(&raw mut loop_.body),
            internal_ZoneVector_BasicBlock_ptr_8d3f0::end(&raw mut loop_.body),
        ) {
            // TODO(victorgomes): support a catch block inside the loop body; its
            // exception merge state needs cloning support in CloneBodySubgraph.
            if BasicBlock::has_state(b) && MergePointInterpreterFrameState::is_exception_handler(BasicBlock::state(b)) {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                    && Tracer::IsEnabled(&raw const (*this).tracer_)
                {
                    {
                        rt::large_temp!(t_4, TraceLogger);
                        TraceLogger::ctor(t_4.p(), &raw const (*this).tracer_);
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_20acb(
                            TraceLogger::op_shl_i32(
                                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_4c2ea(
                                    TraceLogger::op_shl_TraceColor(
                                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_e5e97(
                                            t_4.live(),
                                            c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                        ),
                                        trace_color::kDarkRed,
                                    ),
                                    c"@".as_ptr() as *const [i8; 2],
                                ),
                                header_offset,
                            ),
                            c": skip (catch block in loop body)".as_ptr() as *const [i8; 34],
                        )
                    };
                }
                *ret = optional_LoopInfo::new(nullopt);
                return;
            }
            // For each successor outside the body, record an ExitEdge.
            // If the exit edge is already an edge split, then the original iteration
            // has to funnel through the PEM after peeling. So instead of later
            // inserting a second edge-split, walk past the existing one to the real
            // downstream target and absorb it as `original_es` (its Jump gets
            // retargeted to the PEM in WireExitControl).
            BasicBlock::maglev_ForEachSuccessor_Lambda_Lambda_ref_const_266_32d9b(
                b,
                &mut MaglevLoopPeeler_BuildLoopInfo_Lambda { loop_: &raw mut loop_, b: &raw mut b },
            );
        }
        // A loop with no exit edges never leaves via a forward edge: either a truly
        // infinite loop (e.g. `while (true)` with no break/return), or a loop whose
        // only way out is terminal control (return/throw/deopt, which isn't a
        // successor edge leaving the body).
        if ZoneVector_ExitEdge::empty(&raw const loop_.exits) {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                && Tracer::IsEnabled(&raw const (*this).tracer_)
            {
                {
                    rt::large_temp!(t_5, TraceLogger);
                    TraceLogger::ctor(t_5.p(), &raw const (*this).tracer_);
                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_49acb(
                        TraceLogger::op_shl_i32(
                            TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_4c2ea(
                                TraceLogger::op_shl_TraceColor(
                                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_e5e97(
                                        t_5.live(),
                                        c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                    ),
                                    trace_color::kDarkRed,
                                ),
                                c"@".as_ptr() as *const [i8; 2],
                            ),
                            header_offset,
                        ),
                        c": skip (no exit edges)".as_ptr() as *const [i8; 23],
                    )
                };
            }
            *ret = optional_LoopInfo::new(nullopt);
            return;
        }
        // TODO(victorgomes): we only support exits whose target has no phi nodes,
        // and all no-phi exits must share the same downstream target. A
        // phi-bearing target or multiple distinct no-phi targets would each
        // require their own PEM with its own header-phi → pem-phi map, which
        // makes the downstream rewire walk ambiguous.
        // loop.exits is non-empty (checked above), so seed from the first target and
        // require every exit to share it.
        for e in
            rt::each(ZoneVector_ExitEdge::begin(&raw mut loop_.exits), ZoneVector_ExitEdge::end(&raw mut loop_.exits))
        {
            if BasicBlock::has_phi((*e).target) {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                    && Tracer::IsEnabled(&raw const (*this).tracer_)
                {
                    {
                        rt::large_temp!(t_6, TraceLogger);
                        TraceLogger::ctor(t_6.p(), &raw const (*this).tracer_);
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_a3353(
                            TraceLogger::op_shl_i32(
                                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_4c2ea(
                                    TraceLogger::op_shl_TraceColor(
                                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_e5e97(
                                            t_6.live(),
                                            c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                        ),
                                        trace_color::kDarkRed,
                                    ),
                                    c"@".as_ptr() as *const [i8; 2],
                                ),
                                header_offset,
                            ),
                            c": skip (exit target has phis)".as_ptr() as *const [i8; 30],
                        )
                    };
                }
                *ret = optional_LoopInfo::new(nullopt);
                return;
            }
            if (*ZoneVector_ExitEdge::front(&raw mut loop_.exits)).target != (*e).target {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                    && Tracer::IsEnabled(&raw const (*this).tracer_)
                {
                    {
                        rt::large_temp!(t_7, TraceLogger);
                        TraceLogger::ctor(t_7.p(), &raw const (*this).tracer_);
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_840f6(
                            TraceLogger::op_shl_i32(
                                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_4c2ea(
                                    TraceLogger::op_shl_TraceColor(
                                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_e5e97(
                                            t_7.live(),
                                            c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                        ),
                                        trace_color::kDarkRed,
                                    ),
                                    c"@".as_ptr() as *const [i8; 2],
                                ),
                                header_offset,
                            ),
                            c": skip (multiple distinct no-phi exit targets)".as_ptr() as *const [i8; 47],
                        )
                    };
                }
                *ret = optional_LoopInfo::new(nullopt);
                return;
            }
        }
        optional_LoopInfo::ctor_LoopInfo_0(ret, &raw mut loop_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_BuildLoopInfo_Lambda {
    pub loop_: *mut MaglevLoopPeeler_LoopInfo,
    pub b: *mut *mut BasicBlock,
}

impl MaglevLoopPeeler_BuildLoopInfo_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, succ: *mut BasicBlock) {
        if raw_hash_set_4215::contains_BasicBlock_ptr(&raw const (*(*this).loop_).body_set.base.base, &raw const succ) {
            return;
        }
        let mut edge = MaglevLoopPeeler_ExitEdge::new();
        edge.src = *(*this).b;
        if BasicBlock::is_edge_split_block(succ) {
            edge.original_es = succ;
            edge.target = UnconditionalControlNode::target(
                &raw const (*NodeBase::Cast_Jump(BasicBlock::control_node(succ) as *mut NodeBase)).base.base.base.base,
            );
        } else {
            edge.original_es = std::ptr::null_mut::<BasicBlock>();
            edge.target = succ;
        }
        if BasicBlock::has_state(edge.target) && BasicBlock::is_merge_block(edge.target) {
            // Record the exit's slot in the merge target's predecessor array:
            // RewireLoopConnections anchors the PEM at the lowest such slot and
            // removes the others; BuildPeelExitMerge folds it into pem_pred_id.
            let immediate_pred: *mut BasicBlock =
                if !edge.original_es.is_null() { edge.original_es } else { *(*this).b };
            let predecessor_id = BasicBlock::get_predecessor_index(edge.target, immediate_pred);
            edge.predecessor_id = predecessor_id;
        } else {
            edge.predecessor_id = -1;
        }
        ZoneVector_ExitEdge::push_back(&raw mut (*(*this).loop_).exits, &raw const edge);
    }
}

impl MaglevLoopPeeler {
    pub unsafe fn IsCloneable(this: *const Self, loop_: *mut MaglevLoopPeeler_LoopInfo) -> bool {
        let header_offset = LoopHeaderBytecodeOffset(MaglevLoopPeeler_LoopInfo::header(loop_));
        for block in rt::values(
            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(&raw mut (*loop_).body),
            internal_ZoneVector_BasicBlock_ptr_8d3f0::end(&raw mut (*loop_).body),
        ) {
            if !BasicBlock::is_loop(block) && BasicBlock::has_phi(block) {
                let range_2: *mut ThreadedListBase_Phi_EmptyBase = BasicBlock::phis(block);
                let mut begin_2 = ThreadedListBase_Phi_EmptyBase::begin(range_2);
                let end_2 = ThreadedListBase_Phi_EmptyBase::end(range_2);
                while !begin_2.op_eq(end_2) {
                    let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_2);
                    raw_hash_set_80a2::insert_Phi_ptr_0(&raw mut (*loop_).body_values.base.base, &raw const phi);
                    ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut begin_2);
                }
            }
            let range_3: *mut internal_ZoneVector_Node_ptr_61005 = BasicBlock::nodes(block);
            for node in rt::values(
                internal_ZoneVector_Node_ptr_61005::begin(range_3),
                internal_ZoneVector_Node_ptr_61005::end(range_3),
            ) {
                if node.is_null() {
                    continue;
                }
                if IsSkippableInPeel(node) {
                    continue;
                }
                // TODO(victorgomes): support throwable nodes with a live catch block;
                // cloning one means cloning/sharing the catch block and its exception
                // merge state. Nodes with no live catch edge (no handler / lazy-deopt)
                // are cloned; see RemapClonedExceptionHandlerInfo.
                if NodeBase::properties(node as *const NodeBase).can_throw() {
                    let info = NodeBase::exception_handler_info(node as *mut NodeBase);
                    if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
                        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                            && Tracer::IsEnabled(&raw const (*this).tracer_)
                        {
                            {
                                rt::large_temp!(t_1, TraceLogger);
                                TraceLogger::ctor(t_1.p(), &raw const (*this).tracer_);
                                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_4c2ea(
                                    TraceLogger::op_shl_const_i8_ptr(
                                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_2f686(
                                            TraceLogger::op_shl_i32(
                                                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_4c2ea(
                                                    TraceLogger::op_shl_TraceColor(
                                                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_e5e97(
                                                            t_1.live(),
                                                            c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                                        ),
                                                        trace_color::kDarkRed,
                                                    ),
                                                    c"@".as_ptr() as *const [i8; 2],
                                                ),
                                                header_offset,
                                            ),
                                            c": skip (throwable node with live catch block ".as_ptr()
                                                as *const [i8; 46],
                                        ),
                                        OpcodeToString(NodeBase::opcode(node as *const NodeBase)),
                                    ),
                                    c")".as_ptr() as *const [i8; 2],
                                )
                            };
                        }
                        return false;
                    }
                }
                if NodeHasUntrackableSideState(node) {
                    if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                        && Tracer::IsEnabled(&raw const (*this).tracer_)
                    {
                        {
                            rt::large_temp!(t_3, TraceLogger);
                            TraceLogger::ctor(t_3.p(), &raw const (*this).tracer_);
                            TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_6aff1(
                                TraceLogger::op_shl_const_i8_ptr(
                                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_bcb58(
                                        TraceLogger::op_shl_i32(
                                            TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_4c2ea(
                                                TraceLogger::op_shl_TraceColor(
                                                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_e5e97(
                                                        t_3.live(),
                                                        c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                                    ),
                                                    trace_color::kDarkRed,
                                                ),
                                                c"@".as_ptr() as *const [i8; 2],
                                            ),
                                            header_offset,
                                        ),
                                        c": skip (uncloneable node ".as_ptr() as *const [i8; 26],
                                    ),
                                    OpcodeToString(NodeBase::opcode(node as *const NodeBase)),
                                ),
                                c"untrackable side state)".as_ptr() as *const [i8; 24],
                            )
                        };
                    }
                    return false;
                }
                let v = NodeBase::TryCast_ValueNode(node as *mut NodeBase);
                if !v.is_null() {
                    raw_hash_set_80a2::insert_ValueNode_ptr_0(&raw mut (*loop_).body_values.base.base, &raw const v);
                }
            }
            let control = BasicBlock::control_node(block);
            if block != MaglevLoopPeeler_LoopInfo::backedge(loop_) {
                if NodeBase::Is_Switch(control as *const NodeBase) {
                    if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                        && Tracer::IsEnabled(&raw const (*this).tracer_)
                    {
                        {
                            rt::large_temp!(t_5, TraceLogger);
                            TraceLogger::ctor(t_5.p(), &raw const (*this).tracer_);
                            TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_c6f7c(
                                TraceLogger::op_shl_i32(
                                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_4c2ea(
                                        TraceLogger::op_shl_TraceColor(
                                            TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_e5e97(
                                                t_5.live(),
                                                c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                            ),
                                            trace_color::kDarkRed,
                                        ),
                                        c"@".as_ptr() as *const [i8; 2],
                                    ),
                                    header_offset,
                                ),
                                c": skip (unsupported switch control node)".as_ptr() as *const [i8; 41],
                            )
                        };
                    }
                    return false;
                }
                if NodeBase::Is_Throw(control as *const NodeBase)
                    && ExceptionHandlerInfo::HasExceptionHandler(NodeBase::exception_handler_info(
                        control as *mut NodeBase,
                    ))
                    && !ExceptionHandlerInfo::ShouldLazyDeopt(NodeBase::exception_handler_info(
                        control as *mut NodeBase,
                    ))
                {
                    if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                        && Tracer::IsEnabled(&raw const (*this).tracer_)
                    {
                        {
                            rt::large_temp!(t_6, TraceLogger);
                            TraceLogger::ctor(t_6.p(), &raw const (*this).tracer_);
                            TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_a8634(
                                TraceLogger::op_shl_i32(
                                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_4c2ea(
                                        TraceLogger::op_shl_TraceColor(
                                            TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_e5e97(
                                                t_6.live(),
                                                c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                            ),
                                            trace_color::kDarkRed,
                                        ),
                                        c"@".as_ptr() as *const [i8; 2],
                                    ),
                                    header_offset,
                                ),
                                c": skip (unsupported throw with live catch block)".as_ptr() as *const [i8; 49],
                            )
                        };
                    }
                    return false;
                }
            }
        }
        // TODO(victorgomes): bail if any non-header-phi body value has an use
        // outside the loop body. After peeling, body values are defined only
        // on the body-ran path (through the original header); body-skipped
        // paths go through PEM and bypass the body. A downstream use of a
        // non-phi body value would no longer be dominated by its definition
        // on the body-skipped path. Header phis are exempt because the
        // peeler rewires their downstream uses to the matching PEM phi.
        // Follow-up work: we could use Identities to relax this invariant and
        // avoid iterating the entire graph.
        if raw_hash_set_80a2::empty(&raw const (*loop_).body_values.base.base) {
            return true;
        }
        let mut is_body_value = MaglevLoopPeeler_IsCloneable_Lambda_527 { loop_ };
        let range_4: *mut internal_ZoneVector_BasicBlock_ptr_8d3f0 = Graph::blocks((*this).graph_);
        for b in rt::values(
            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(range_4),
            internal_ZoneVector_BasicBlock_ptr_8d3f0::end(range_4),
        ) {
            if raw_hash_set_4215::contains_BasicBlock_ptr(&raw const (*loop_).body_set.base.base, &raw const b) {
                continue;
            }
            if BasicBlock::is_dead(b) {
                continue;
            }
            let mut uses_body_value: bool = false;
            BasicBlock::maglev_ForEachNodeAndControl_Lambda_Lambda_ref_275_9eb96(
                b,
                &mut MaglevLoopPeeler_IsCloneable_Lambda_537 {
                    is_body_value: &raw mut is_body_value,
                    uses_body_value: &raw mut uses_body_value,
                },
            );
            if uses_body_value {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                    && Tracer::IsEnabled(&raw const (*this).tracer_)
                {
                    {
                        rt::large_temp!(t_7, TraceLogger);
                        TraceLogger::ctor(t_7.p(), &raw const (*this).tracer_);
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_049eb(
                            TraceLogger::op_shl_i32(
                                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_4c2ea(
                                    TraceLogger::op_shl_TraceColor(
                                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_e5e97(
                                            t_7.live(),
                                            c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                        ),
                                        trace_color::kDarkRed,
                                    ),
                                    c"@".as_ptr() as *const [i8; 2],
                                ),
                                header_offset,
                            ),
                            c": skip (body value used downstream)".as_ptr() as *const [i8; 36],
                        )
                    };
                }
                return false;
            }
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_IsCloneable_Lambda_527 {
    pub loop_: *mut MaglevLoopPeeler_LoopInfo,
}

impl MaglevLoopPeeler_IsCloneable_Lambda_527 {
    #[inline]
    pub unsafe fn call(this: *const Self, in_: *mut ValueNode) -> bool {
        if in_.is_null() {
            return false;
        }
        raw_hash_set_80a2::contains_ValueNode_ptr(&raw const (*(*this).loop_).body_values.base.base, &raw const in_)
            || raw_hash_set_80a2::contains_ValueNode_ptr(
                &raw const (*(*this).loop_).body_values.base.base,
                &ValueNode::UnwrapIdentitiesAndPhis(in_),
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_IsCloneable_Lambda_537 {
    pub is_body_value: *mut MaglevLoopPeeler_IsCloneable_Lambda_527,
    pub uses_body_value: *mut bool,
}

impl MaglevLoopPeeler_IsCloneable_Lambda_537 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut NodeBase) {
        let mut i: i32 = 0;
        while i < NodeBase::input_count(n) {
            if MaglevLoopPeeler_IsCloneable_Lambda_527::call((*this).is_body_value, NodeBase::input(n, i).node()) {
                *(*this).uses_body_value = true;
            }
            i = i.wrapping_add(1);
        }
        // Deopt frames also reference body values; a downstream frame-state
        // reference to a body value breaks dominance on the body-skipped path
        // just like a regular input would.
        if NodeBase::properties(n).has_eager_deopt_info() {
            EagerDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_108_b3201(
                NodeBase::eager_deopt_info(n),
                &mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545 {
                    is_body_value: (*this).is_body_value,
                    uses_body_value: (*this).uses_body_value,
                },
            );
        }
        if NodeBase::properties(n).can_lazy_deopt() {
            LazyDeoptInfo::maglev_ForEachInput_Lambda_Lambda_ref_118_f4042(
                NodeBase::lazy_deopt_info(n),
                &mut MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550 {
                    is_body_value: (*this).is_body_value,
                    uses_body_value: (*this).uses_body_value,
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545 {
    pub is_body_value: *mut MaglevLoopPeeler_IsCloneable_Lambda_527,
    pub uses_body_value: *mut bool,
}

impl MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_545 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut ValueNode) {
        if MaglevLoopPeeler_IsCloneable_Lambda_527::call((*this).is_body_value, slot) {
            *(*this).uses_body_value = true;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550 {
    pub is_body_value: *mut MaglevLoopPeeler_IsCloneable_Lambda_527,
    pub uses_body_value: *mut bool,
}

impl MaglevLoopPeeler_IsCloneable_Lambda_call_Lambda_550 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut ValueNode) {
        if MaglevLoopPeeler_IsCloneable_Lambda_527::call((*this).is_body_value, slot) {
            *(*this).uses_body_value = true;
        }
    }
}

impl MaglevLoopPeeler {
    // Peels the first iteration of a loop. For every control transfer leaving
    // the loop body (the "exit edge"), the peeler joins the *cloned* (peeled)
    // and the *original* iteration's exit-side at a dedicated Peel Exit Merge
    // (PEM) block before reaching the original target.
    //
    // ─────────────────── Before peeling ───────────────────
    //
    //                ┌─────────────┐
    //                │  Preheader  │
    //                └──────┬──────┘
    //                       │
    //                       ▼
    //                ┌─────────────┐   ◄────┐
    //                │    Header   │        │
    //                └──┬───────┬──┘        │
    //             body  │       │ exit      │
    //                   ▼       ▼           │  backedge
    //                ┌──────┐  ┌─────────┐  │
    //                │ Body │  │ LoopExit│  │
    //                └──┬───┘  └─────────┘  │
    //                   │                   │
    //                   ▼                   │
    //                ┌──────────┐           │
    //                │ Backedge ├───────────┘
    //                └──────────┘
    //
    // ─────────────────── After peeling ────────────────────
    //
    // (The diagram below shows the single-exit case for clarity. For a
    //  multi-exit loop, the same per-exit structure repeats independently
    //  for each exit edge. See note below.)
    //
    //          ┌─────────────┐
    //          │  Preheader  │
    //          └──────┬──────┘
    //                 │
    //                 ▼
    //          ┌─────────────────┐
    //          │  Cloned Header  │  (the peeled iteration)
    //          └──┬───────────┬──┘
    //       body  │           │ exit
    //             ▼           ▼
    //        ┌────────┐  ┌─────────┐
    //        │ Cloned │  │  Edge   │
    //        │  Body  │  │ Split A │
    //        └────┬───┘  └────┬────┘
    //             │           |
    //             ▼           |
    //        ┌──────────┐     └─────────┐
    //        │  Cloned  │               |
    //        │ Backedge │               |
    //        └────┬─────┘               |
    //             │                     |
    //             ▼                     |
    //  ┌────►┌─────────────┐            |
    //  |     │    Header   │   (the original loop;
    //  |     └──┬───────┬──┘    runs at most N - 1 more times)
    //  |  body  │       │ exit          |
    //  |        ▼       ▼               |
    //  |      ┌──────┐  ┌─────────┐     |
    //  |      │ Body │  │  Edge   │     |
    //  |      └──┬───┘  │ Split B │     |
    //  | back    │      └────┬────┘     |
    //  | edge    ▼           |          |
    //  |      ┌──────────┐   |          |
    //  └──────┤ Backedge │   |          |
    //         └──────────┘   |          |
    //                        |          |
    //                        ▼          ▼
    //                ┌──────────────────────────┐
    //                │            PEM           │ ◄─── 2-pred merge.
    //                │  pred 0 ← Edge Split A   │      Phis merge
    //                │  pred 1 ← Edge Split B   │      values from
    //                └────────────┬─────────────┘      both paths.
    //                             │
    //                             ▼
    //                        ┌──────────┐
    //                        │ LoopExit │
    //                        └──────────┘
    //
    // Multi-exit note: exits that share the same downstream target SHARE
    // a PEM. For K exits all going to the same merge target T, the peeler
    // builds ONE PEM with 2K predecessors and 2K-input phis.
    pub unsafe fn PeelLoop(this: *mut Self, loop_: *const MaglevLoopPeeler_LoopInfo) {
        rt::large!(ctx, MaglevLoopPeeler_PeelContext);
        MaglevLoopPeeler_PeelContext::ctor(ctx, loop_, Self::zone(this));
        let _ctx = rt::guard(ctx);
        Self::CloneBodySubgraph(this, ctx);
        Self::BuildPeelExitMerge(this, ctx);
        Self::WireExitControl(this, ctx);
        Self::CloneLoopBodyControl(this, ctx);
        Self::RewireDownstreamPhiRefs(this, ctx);
        Self::RetargetOriginalLoopExits(this, ctx);
        Self::RewireLoopConnections(this, ctx);
        Self::SplicePeeledBlocks(this, ctx);
        if Graph::may_have_unreachable_blocks((*this).graph_) {
            Graph::RemoveUnreachableBlocks((*this).graph_);
        }
        let mut begin_1 = raw_hash_set_80a2::begin_const(&raw const (*loop_).body_values.base.base);
        let end_1 = raw_hash_set_80a2::end_const(&raw const (*loop_).body_values.base.base);
        while container_internal_op_ne_const_iterator_ref_const_iterator_ref_6b7c6(&raw const begin_1, &raw const end_1)
        {
            let mut v = *raw_hash_set_80a2_const_iterator::op_deref(&raw const begin_1);
            raw_hash_set_b329::emplace_2fc8(
                &raw mut (*this).peeled_body_values_.base.base.base,
                &raw mut v,
                &mut MaglevLoopPeeler_LoopInfo::header(loop_),
            );
            raw_hash_set_80a2_const_iterator::op_inc(&raw mut begin_1);
        }
        MergePointInterpreterFrameState::set_is_loop_with_peeled_iteration(BasicBlock::state(
            MaglevLoopPeeler_LoopInfo::header(loop_),
        ));
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
            && Tracer::IsEnabled(&raw const (*this).tracer_)
        {
            {
                rt::large_temp!(t_1, TraceLogger);
                TraceLogger::ctor(t_1.p(), &raw const (*this).tracer_);
                TraceLogger::op_shl_usize(
                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_68bfa(
                        TraceLogger::op_shl_usize(
                            TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_e5e97(
                                TraceLogger::op_shl_i32(
                                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_4c2ea(
                                        TraceLogger::op_shl_TraceColor(
                                            TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_e5e97(
                                                t_1.live(),
                                                c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                            ),
                                            trace_color::kDarkGreen,
                                        ),
                                        c"@".as_ptr() as *const [i8; 2],
                                    ),
                                    LoopHeaderBytecodeOffset(MaglevLoopPeeler_LoopInfo::header(loop_)),
                                ),
                                c": peeled (body=".as_ptr() as *const [i8; 16],
                            ),
                            internal_ZoneVector_BasicBlock_ptr_8d3f0::size(&raw const (*loop_).body),
                        ),
                        c" block(s), exits=".as_ptr() as *const [i8; 18],
                    ),
                    ZoneVector_ExitEdge::size(&raw const (*loop_).exits),
                )
            };
        }
    }

    // Allocate one cloned BB per body block, then clone internal merge-block phis
    // and non-control nodes. Populates ctx.block_map and ctx.value_map (with header
    // phis pre-seeded to their pre-header inputs).
    pub unsafe fn CloneBodySubgraph(this: *mut Self, ctx: *mut MaglevLoopPeeler_PeelContext) {
        // Header phis resolve to their pre-header input.
        if BasicBlock::has_phi(MaglevLoopPeeler_LoopInfo::header((*ctx).loop_)) {
            let range_1: *mut ThreadedListBase_Phi_EmptyBase =
                BasicBlock::phis(MaglevLoopPeeler_LoopInfo::header((*ctx).loop_));
            let mut begin_1 = ThreadedListBase_Phi_EmptyBase::begin(range_1);
            let end_1 = ThreadedListBase_Phi_EmptyBase::end(range_1);
            while !begin_1.op_eq(end_1) {
                let mut phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                *raw_hash_map_d3fc::op_index_Phi_ptr_ref_8bae(&raw mut (*ctx).value_map.base.base, &raw mut phi) =
                    Phi::forward_edge(phi);
                ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
            }
        }
        // Allocate one cloned block per body block, in RPO order.
        let range_2: *const internal_ZoneVector_BasicBlock_ptr_8d3f0 = &raw const (*(*ctx).loop_).body;
        for mut block in rt::values(
            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin_const(range_2),
            internal_ZoneVector_BasicBlock_ptr_8d3f0::end_const(range_2),
        ) {
            if block == MaglevLoopPeeler_LoopInfo::header((*ctx).loop_) {
                let preds = Zone::AllocateArray_BasicBlock_ptr_89d3(Self::zone(this), 1);
                *preds.add(0) = (*(*ctx).loop_).preheader;
                let mut state = MergePointInterpreterFrameState::NewForPeel(
                    MergePointInterpreterFrameState::unit(BasicBlock::state(block)),
                    BasicBlock::state(block),
                    preds,
                    1,
                );
                let cloned_block = Zone::New_BasicBlock_9440(Self::zone(this), &raw mut state, &mut Self::zone(this));
                *raw_hash_map_9858::op_index_23dd(&raw mut (*ctx).block_map.base.base, &raw mut block) = cloned_block;
            } else if BasicBlock::is_merge_block(block) {
                let predecessor_count = BasicBlock::predecessor_count(block);
                let preds = Zone::AllocateArray_BasicBlock_ptr_89d3(Self::zone(this), predecessor_count as usize);
                for i in 0..predecessor_count {
                    *preds.offset(i as isize) = *raw_hash_map_9858::at_BasicBlock_ptr_c26f(
                        &raw mut (*ctx).block_map.base.base,
                        &BasicBlock::predecessor_at(block, i),
                    );
                }
                let mut state = MergePointInterpreterFrameState::NewForPeel(
                    MergePointInterpreterFrameState::unit(BasicBlock::state(block)),
                    BasicBlock::state(block),
                    preds,
                    predecessor_count,
                );
                *raw_hash_map_9858::op_index_23dd(&raw mut (*ctx).block_map.base.base, &raw mut block) =
                    Zone::New_BasicBlock_9440(Self::zone(this), &raw mut state, &mut Self::zone(this));
            } else {
                // kOther or kEdgeSplit: single predecessor.
                let cloned_block = Zone::New_BasicBlock_mutrtcvoid_Zone_ptr(
                    Self::zone(this),
                    &mut std::ptr::null_mut::<rt::c_void>(),
                    &mut Self::zone(this),
                );
                let pred = BasicBlock::predecessor(block);
                BasicBlock::set_predecessor(
                    cloned_block,
                    *raw_hash_map_9858::at_BasicBlock_ptr_c26f(&raw mut (*ctx).block_map.base.base, &raw const pred),
                );
                *raw_hash_map_9858::op_index_23dd(&raw mut (*ctx).block_map.base.base, &raw mut block) = cloned_block;
            }
        }
        // Clone nodes per block.
        let range_3: *const internal_ZoneVector_BasicBlock_ptr_8d3f0 = &raw const (*(*ctx).loop_).body;
        for mut block in rt::values(
            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin_const(range_3),
            internal_ZoneVector_BasicBlock_ptr_8d3f0::end_const(range_3),
        ) {
            let dst_block = *raw_hash_map_9858::op_index_23dd(&raw mut (*ctx).block_map.base.base, &raw mut block);
            // Clone phis at internal merge blocks.
            if block != MaglevLoopPeeler_LoopInfo::header((*ctx).loop_) && BasicBlock::has_phi(block) {
                let range_4: *mut ThreadedListBase_Phi_EmptyBase = BasicBlock::phis(block);
                let mut begin_4 = ThreadedListBase_Phi_EmptyBase::begin(range_4);
                let end_4 = ThreadedListBase_Phi_EmptyBase::end(range_4);
                while !begin_4.op_eq(end_4) {
                    let mut phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_4);
                    let input_count = NodeBase::input_count(&raw const (*phi).base.base);
                    let clone_phi = NodeBase::New_Phi_2af3(
                        Self::zone(this),
                        input_count as usize,
                        &mut BasicBlock::state(dst_block),
                        &mut Phi::owner(phi),
                        &mut Phi::type_(phi),
                    );
                    for i in 0..input_count {
                        NodeBase::set_input(
                            &raw mut (*clone_phi).base.base,
                            i,
                            Remap(&raw const (*ctx).value_map, NodeBase::input(&raw mut (*phi).base.base, i).node()),
                        );
                    }
                    ThreadedListBase_Phi_EmptyBase::Add(
                        MergePointInterpreterFrameState::phis(BasicBlock::state(dst_block)),
                        clone_phi,
                    );
                    *raw_hash_map_d3fc::op_index_Phi_ptr_ref_8bae(&raw mut (*ctx).value_map.base.base, &raw mut phi) =
                        clone_phi as *mut ValueNode;
                    RegisterClonedNode((*this).graph_, &raw mut (*clone_phi).base.base, &raw const (*phi).base.base);
                    ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut begin_4);
                }
            }
            internal_ZoneVector_Node_ptr_61005::reserve(
                BasicBlock::nodes(dst_block),
                internal_ZoneVector_Node_ptr_61005::size(BasicBlock::nodes(block)),
            );
            let range_5: *mut internal_ZoneVector_Node_ptr_61005 = BasicBlock::nodes(block);
            for node in rt::each(
                internal_ZoneVector_Node_ptr_61005::begin(range_5),
                internal_ZoneVector_Node_ptr_61005::end(range_5),
            ) {
                if (*node).is_null() {
                    continue;
                }
                // This loop is being peeled now. A %AssertPeeled marker asserts exactly
                // that, so drop it from the original body (so it never reaches the
                // Turbolev backend) and don't clone it into the peeled iteration. A
                // %AssertNotPeeled marker asserts the opposite, so peeling violates it.
                let assert_peeled = NodeBase::TryCast_AssertPeeled(*node as *mut NodeBase);
                if !assert_peeled.is_null() {
                    if !AssertPeeled::expect_peeled(assert_peeled) {
                        rt::fatal!(V8_Fatal, c"%%AssertNotPeeled: loop was peeled");
                    }
                    *node = std::ptr::null_mut::<Node>();
                    continue;
                }
                if IsSkippableInPeel(*node) {
                    continue;
                }
                // Don't clone Identity nodes; fold each one away by mapping it to its
                // underlying value. That value may itself be defined earlier in the body
                // and thus already cloned, so Remap it to the clone (Remap leaves
                // loop-invariant values unchanged).
                if NodeBase::Is_Identity(*node as *const NodeBase) {
                    let mut identity = NodeBase::Cast_ValueNode(*node as *mut NodeBase);
                    *raw_hash_map_d3fc::op_index_3149(&raw mut (*ctx).value_map.base.base, &raw mut identity) =
                        Remap(&raw const (*ctx).value_map, ValueNode::UnwrapIdentities(identity));
                    continue;
                }
                let cloned = CloneNodeWithRemap(*node, &raw const (*ctx).value_map, Self::zone(this));
                NodeBase::set_owner(cloned as *mut NodeBase, dst_block);
                RemapClonedExceptionHandlerInfo(*node as *mut NodeBase, cloned as *mut NodeBase);
                internal_ZoneVector_Node_ptr_61005::internal_push_back_Node_ptr_ref_49493(
                    BasicBlock::nodes(dst_block),
                    &raw const cloned,
                );
                let vn = NodeBase::TryCast_ValueNode(cloned as *mut NodeBase);
                if !vn.is_null() {
                    *raw_hash_map_d3fc::op_index_ValueNode_ptr_2e69(
                        &raw mut (*ctx).value_map.base.base,
                        &mut NodeBase::Cast_ValueNode(*node as *mut NodeBase),
                    ) = vn;
                }
                RegisterClonedNode((*this).graph_, cloned as *mut NodeBase, *node as *const NodeBase);
            }
        }
    }

    // For each exit edge, allocate edge-split blocks (Branch sources only) and a
    // single shared PEM. The PEM gets one phi per loop-header phi, with the same
    // owner: for every exit it merges the loop-entry value (the header phi's
    // pre-header input, on the peeled path) with the header phi itself (on the
    // original path). Mirroring the header phis this way lets the downstream rewire
    // redirect each header-phi use to its PEM phi. All exits target the same no-phi
    // block (BuildLoopInfo guarantees this). Populates ctx.exit_edge_splits,
    // ctx.pem and ctx.exit_target.
    //
    //                     PEM (Peel Exit Merge) block
    //             ┌────────────────────────────────────────┐
    //             │  Predecessors:                         │
    //             │  [0]: Cloned ES 0 (or Cloned Src 0)    │ ◄── peeled path
    //             │  [1]: Original ES 0 (or Original Src 0)│ ◄── original path
    //             │  [2]: Cloned ES 1 (or Cloned Src 1)    │ ◄── peeled path
    //             │  [3]: Original ES 1 (or Original Src 1)│ ◄── original path
    //             │  ...                                   │
    //             ├────────────────────────────────────────┤
    //             │  Phis (pem_phi):                       │
    //             │  inputs matching above predecessors:   │
    //             │  [2*idx]:   loop-entry value (input 0) │
    //             │  [2*idx+1]: loop phi value             │
    //             └────────────────────────────────────────┘
    pub unsafe fn BuildPeelExitMerge(this: *mut Self, ctx: *mut MaglevLoopPeeler_PeelContext) {
        // Allocate cloned_es / original_es per exit and classify the original side.
        let mut i: usize = 0;
        while i < ZoneVector_ExitEdge::size(&raw const (*(*ctx).loop_).exits) {
            'next: {
                let exit_edge: *const MaglevLoopPeeler_ExitEdge =
                    ZoneVector_ExitEdge::op_index(&raw const (*(*ctx).loop_).exits, i);
                let cloned_src = *raw_hash_map_9858::op_index_BasicBlock_ptr_5c63(
                    &raw mut (*ctx).block_map.base.base,
                    &raw const (*exit_edge).src,
                );
                let src_is_branch =
                    NodeBase::Is_BranchControlNode(BasicBlock::control_node((*exit_edge).src) as *const NodeBase);
                let splits: *mut MaglevLoopPeeler_ExitEdgeSplits =
                    ZoneVector_ExitEdgeSplits::op_index(&raw mut (*ctx).exit_edge_splits, i);
                if !src_is_branch {
                    // Jump source: no edge split; the original Jump retargets to the PEM.
                    (*splits).kind = maglev_loop_peeler_original_split_kind::kNone;
                    break 'next;
                }
                (*splits).cloned_es = Zone::New_BasicBlock_mutrtcvoid_Zone_ptr(
                    Self::zone(this),
                    &mut std::ptr::null_mut::<rt::c_void>(),
                    &mut Self::zone(this),
                );
                BasicBlock::set_predecessor((*splits).cloned_es, cloned_src);
                if !(*exit_edge).original_es.is_null() {
                    // Absorb the pre-existing kEdgeSplit on the original side.
                    (*splits).kind = maglev_loop_peeler_original_split_kind::kExisting;
                    (*splits).original_es = (*exit_edge).original_es;
                } else {
                    (*splits).kind = maglev_loop_peeler_original_split_kind::kNew;
                    (*splits).original_es = Zone::New_BasicBlock_mutrtcvoid_Zone_ptr(
                        Self::zone(this),
                        &mut std::ptr::null_mut::<rt::c_void>(),
                        &mut Self::zone(this),
                    );
                    BasicBlock::set_predecessor((*splits).original_es, (*exit_edge).src);
                }
            }
            i = i.wrapping_add(1);
        }
        (*ctx).exit_target = (*ZoneVector_ExitEdge::op_index(&raw const (*(*ctx).loop_).exits, 0)).target;
        // Build the PEM with header-phi-mirror phis.
        let exit_edge_count = ZoneVector_ExitEdge::size(&raw const (*(*ctx).loop_).exits) as i32;
        let pem_preds =
            Zone::AllocateArray_BasicBlock_ptr_89d3(Self::zone(this), 2i32.wrapping_mul(exit_edge_count) as usize);
        // The PEM's predecessors alternate per exit: slot 2*idx is the peeled side,
        // 2*idx+1 the original side. pem_pred_id tracks the lowest slot the exits
        // occupy in a (merge) exit target; that becomes the PEM's anchor slot.
        let mut pem_pred_id: i32 = i32::MAX;
        for idx in 0..exit_edge_count {
            let exit_edge: *const MaglevLoopPeeler_ExitEdge =
                ZoneVector_ExitEdge::op_index(&raw const (*(*ctx).loop_).exits, idx as usize);
            let exit_splits: *const MaglevLoopPeeler_ExitEdgeSplits =
                ZoneVector_ExitEdgeSplits::op_index(&raw mut (*ctx).exit_edge_splits, idx as usize);
            if (*exit_splits).kind == maglev_loop_peeler_original_split_kind::kNone {
                *pem_preds.offset(2i32.wrapping_mul(idx) as isize) = *raw_hash_map_9858::op_index_BasicBlock_ptr_5c63(
                    &raw mut (*ctx).block_map.base.base,
                    &raw const (*exit_edge).src,
                );
                *pem_preds.offset(2i32.wrapping_mul(idx).wrapping_add(1) as isize) = (*exit_edge).src;
            } else {
                *pem_preds.offset(2i32.wrapping_mul(idx) as isize) = (*exit_splits).cloned_es;
                *pem_preds.offset(2i32.wrapping_mul(idx).wrapping_add(1) as isize) = (*exit_splits).original_es;
            }
            if (*exit_edge).predecessor_id >= 0 {
                pem_pred_id = pem_pred_id.min((*exit_edge).predecessor_id);
            }
        }
        // The PEM mirrors the loop header's frame layout: its phis must line up with
        // the header phis so a downstream use redirected from a header phi to its PEM
        // phi resolves to the same owner. The values copied from the header are valid
        // at the exit too — phi'd registers are overwritten by the pem_phis below,
        // and non-phi registers are loop-invariant (same value at header and exit).
        // Liveness is copied from the header, a conservative superset of the exit's
        // (it may over-extend a few lifetimes but is never wrong).
        let mut pem_state = MergePointInterpreterFrameState::NewForPeel(
            MergePointInterpreterFrameState::unit(BasicBlock::state(MaglevLoopPeeler_LoopInfo::header((*ctx).loop_))),
            BasicBlock::state(MaglevLoopPeeler_LoopInfo::header((*ctx).loop_)),
            pem_preds,
            2i32.wrapping_mul(exit_edge_count),
        );
        (*ctx).pem = Zone::New_BasicBlock_9440(Self::zone(this), &raw mut pem_state, &mut Self::zone(this));
        (*ctx).pem_pred_id = if BasicBlock::has_state((*ctx).exit_target) { pem_pred_id } else { 0 };
        if BasicBlock::has_phi(MaglevLoopPeeler_LoopInfo::header((*ctx).loop_)) {
            let range_1: *mut ThreadedListBase_Phi_EmptyBase =
                BasicBlock::phis(MaglevLoopPeeler_LoopInfo::header((*ctx).loop_));
            let mut begin_1 = ThreadedListBase_Phi_EmptyBase::begin(range_1);
            let end_1 = ThreadedListBase_Phi_EmptyBase::end(range_1);
            while !begin_1.op_eq(end_1) {
                let mut phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                let pem_phi = NodeBase::New_Phi_4318(
                    Self::zone(this),
                    2i32.wrapping_mul(exit_edge_count) as usize,
                    &raw mut pem_state,
                    &mut Phi::owner(phi),
                    &mut Phi::type_(phi),
                );
                for idx in 0..exit_edge_count {
                    NodeBase::set_input(&raw mut (*pem_phi).base.base, 2i32.wrapping_mul(idx), Phi::forward_edge(phi));
                    NodeBase::set_input(
                        &raw mut (*pem_phi).base.base,
                        2i32.wrapping_mul(idx).wrapping_add(1),
                        phi as *mut ValueNode,
                    );
                }
                ThreadedListBase_Phi_EmptyBase::Add(MergePointInterpreterFrameState::phis(pem_state), pem_phi);
                RegisterIfLabelled((*this).graph_, &raw mut (*pem_phi).base.base);
                *raw_hash_map_9039::op_index_Phi_ptr_ref_0490(
                    &raw mut (*ctx).header_phi_to_pem_phi.base.base,
                    &raw mut phi,
                ) = pem_phi;
                ThreadedListBase_Phi_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
            }
        }
    }

    // Emit Jumps that wire each edge-split into the PEM, and emit the
    // PEM's outgoing Jump to its target.
    //
    //  Peeled (Cloned) iteration       Original iteration
    //     ┌──────────────┐             ┌──────────────┐
    //     │  Cloned Src  │             │ Original Src │
    //     └──────┬───────┘             └──────┬───────┘
    //            │ (Branch)                   │ (Branch)
    //            ▼                            ▼
    //     ┌──────────────┐             ┌──────────────┐
    //     │  Cloned ES   │             │ Original ES  │
    //     └──────┬───────┘             └──────┬───────┘
    //            │                            │
    //            │ Jump (pred 2*idx)          │ Jump (pred 2*idx + 1)
    //            └─────────────┐  ┌───────────┘
    //                          ▼  ▼
    //                    ┌────────────┐
    //                    │    PEM     │
    //                    └─────┬──────┘
    //                          │ Jump (pred pem_pred_id)
    //                          ▼
    //                    ┌────────────┐
    //                    │Exit Target │
    //                    └────────────┘
    pub unsafe fn WireExitControl(this: *mut Self, ctx: *mut MaglevLoopPeeler_PeelContext) {
        let build_jump = MaglevLoopPeeler_WireExitControl_Lambda { this_: this };
        // Wire the per-exit edge-splits into the PEM. Predecessor slots alternate:
        // the peeled side at 2*i, the original side at 2*i + 1. kNone (Jump source)
        // has no edge split here; its original Jump is retargeted to the PEM in
        // RetargetOriginalLoopExits.
        let mut i: usize = 0;
        while i < ZoneVector_ExitEdge::size(&raw const (*(*ctx).loop_).exits) {
            'next: {
                let exit_edge: *const MaglevLoopPeeler_ExitEdge =
                    ZoneVector_ExitEdge::op_index(&raw const (*(*ctx).loop_).exits, i);
                let exit_splits: *const MaglevLoopPeeler_ExitEdgeSplits =
                    ZoneVector_ExitEdgeSplits::op_index(&raw mut (*ctx).exit_edge_splits, i);
                if (*exit_splits).kind == maglev_loop_peeler_original_split_kind::kNone {
                    break 'next;
                }
                let peeled_slot: i32 = 2i32.wrapping_mul(i as i32);
                let cloned_src = *raw_hash_map_9858::op_index_BasicBlock_ptr_5c63(
                    &raw mut (*ctx).block_map.base.base,
                    &raw const (*exit_edge).src,
                );
                // Peeled side: cloned_es -> PEM at peeled_slot.
                MaglevLoopPeeler_WireExitControl_Lambda::call(
                    &raw const build_jump,
                    (*exit_splits).cloned_es,
                    (*ctx).pem,
                    peeled_slot,
                );
                BasicBlock::set_edge_split_block((*exit_splits).cloned_es, cloned_src);
                // Original side: original_es -> PEM at peeled_slot + 1. For a freshly
                // allocated split (kNew) emit the Jump now; for an absorbed existing
                // kEdgeSplit (kExisting) retarget its Jump. (Mutations of the ORIGINAL
                // Branch's exit-side are deferred to RetargetOriginalLoopExits.)
                if (*exit_splits).kind == maglev_loop_peeler_original_split_kind::kNew {
                    MaglevLoopPeeler_WireExitControl_Lambda::call(
                        &raw const build_jump,
                        (*exit_splits).original_es,
                        (*ctx).pem,
                        peeled_slot.wrapping_add(1),
                    );
                    BasicBlock::set_edge_split_block((*exit_splits).original_es, (*exit_edge).src);
                } else {
                    let existing_jmp =
                        NodeBase::Cast_Jump(BasicBlock::control_node((*exit_splits).original_es) as *mut NodeBase);
                    UnconditionalControlNode::set_target(&raw mut (*existing_jmp).base.base.base.base, (*ctx).pem);
                    UnconditionalControlNode::set_predecessor_id(
                        &raw mut (*existing_jmp).base.base.base.base,
                        peeled_slot.wrapping_add(1),
                    );
                }
            }
            i = i.wrapping_add(1);
        }
        // PEM → target Jump. predecessor_id is 0 for kEdgeSplit/kOther targets,
        // and the group's pem_pred_id for kMerge no-phi targets (after
        // compaction the PEM occupies that slot).
        MaglevLoopPeeler_WireExitControl_Lambda::call(
            &raw const build_jump,
            (*ctx).pem,
            (*ctx).exit_target,
            if BasicBlock::has_state((*ctx).exit_target) { (*ctx).pem_pred_id } else { 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_WireExitControl_Lambda {
    pub this_: *mut MaglevLoopPeeler,
}

impl MaglevLoopPeeler_WireExitControl_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        from: *mut BasicBlock,
        to: *mut BasicBlock,
        predecessor_id: i32,
    ) -> *mut Jump {
        let mut ref_ = Zone::New_BasicBlockRef(MaglevLoopPeeler::zone((*this).this_));
        let jmp = NodeBase::New_Jump_BasicBlockRef_ptr_ref(MaglevLoopPeeler::zone((*this).this_), 0, &raw mut ref_);
        BasicBlockRef::Bind(ref_, to);
        NodeBase::set_owner(&raw mut (*jmp).base.base.base.base.base.base, from);
        UnconditionalControlNode::set_predecessor_id(&raw mut (*jmp).base.base.base.base, predecessor_id);
        BasicBlock::set_control_node(from, &raw mut (*jmp).base.base.base.base.base);
        RegisterIfLabelled((*(*this).this_).graph_, &raw mut (*jmp).base.base.base.base.base.base);
        jmp
    }
}

impl MaglevLoopPeeler {
    // Clone the control nodes of all body blocks in the cloned body, and
    // apply the deferred original-source retargets so that the original
    // exits now point to original_es / PEM.
    pub unsafe fn CloneLoopBodyControl(this: *mut Self, ctx: *mut MaglevLoopPeeler_PeelContext) {
        let clone_control_and_remap_inputs = MaglevLoopPeeler_CloneLoopBodyControl_Lambda_985 { this_: this, ctx };
        let mut find_exit_target = MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1012 { ctx };
        let retarget_successors =
            MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1032 { ctx, find_exit_target: &raw mut find_exit_target };
        // Emit control for each cloned body block. We do this after node-cloning
        // because the cloned body's control may reference the tail merge.
        let range_1: *const internal_ZoneVector_BasicBlock_ptr_8d3f0 = &raw const (*(*ctx).loop_).body;
        for mut block in rt::values(
            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin_const(range_1),
            internal_ZoneVector_BasicBlock_ptr_8d3f0::end_const(range_1),
        ) {
            let cloned_block = *raw_hash_map_9858::op_index_23dd(&raw mut (*ctx).block_map.base.base, &raw mut block);
            let control = BasicBlock::control_node(block);
            let mut cloned_control: *mut ControlNode = std::ptr::null_mut::<ControlNode>();
            if block == MaglevLoopPeeler_LoopInfo::backedge((*ctx).loop_) {
                // Back-edge: original is JumpLoop. Replace with a CheckpointedJump (not a
                // plain Jump) targeting the original loop header directly at predecessor
                // slot 0 (the forward pre-header slot). The header's pre-header phi
                // inputs get rewired below to consume the cloned-backedge values. It must
                // stay checkpointed: JumpLoop carries a deopt checkpoint that phi
                // untagging depends on -- MaglevPhiRepresentationSelector hoists loop-phi
                // untagging onto the forward predecessor and unconditionally casts its
                // control node to CheckpointedJump. Clone the JumpLoop's checkpoint frame
                // (remapped to the peeled values) into the new node.
                let orig = NodeBase::Cast_JumpLoop(control as *mut NodeBase);
                let mut ref_ = Zone::New_BasicBlockRef(Self::zone(this));
                let jump = NodeBase::New_CheckpointedJump_d4cf(Self::zone(this), 0, &raw mut ref_);
                BasicBlockRef::Bind(ref_, MaglevLoopPeeler_LoopInfo::header((*ctx).loop_));
                UnconditionalControlNode::set_predecessor_id(&raw mut (*jump).base.base.base.base, 0);
                let top = CloneDeoptFrame(
                    DeoptInfo::top_frame(
                        NodeBase::eager_deopt_info(&raw mut (*orig).base.base.base.base.base.base) as *mut DeoptInfo
                    ),
                    &raw const (*ctx).value_map,
                    Self::zone(this),
                );
                NodeBase::SetEagerDeoptInfo(
                    &raw mut (*jump).base.base.base.base.base.base,
                    Self::zone(this),
                    top,
                    *DeoptInfo::feedback_to_update(NodeBase::eager_deopt_info(
                        &raw mut (*orig).base.base.base.base.base.base,
                    ) as *const DeoptInfo),
                );
                cloned_control = &raw mut (*jump).base.base.base.base.base;
            } else {
                cloned_control = MaglevLoopPeeler_CloneLoopBodyControl_Lambda_985::call(
                    &raw const clone_control_and_remap_inputs,
                    control,
                );
                MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1032::call(
                    &raw const retarget_successors,
                    block,
                    control,
                    cloned_control,
                );
            }
            NodeBase::set_owner(cloned_control as *mut NodeBase, cloned_block);
            BasicBlock::set_control_node(cloned_block, cloned_control);
            // The clone was allocated as a plain kOther block; restore edge-split-ness
            // now that its Jump control is set.
            if BasicBlock::is_edge_split_block(block) {
                BasicBlock::set_edge_split_block(cloned_block, BasicBlock::predecessor(cloned_block));
            }
            RegisterClonedNode((*this).graph_, cloned_control as *mut NodeBase, control as *const NodeBase);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_CloneLoopBodyControl_Lambda_985 {
    pub this_: *mut MaglevLoopPeeler,
    pub ctx: *mut MaglevLoopPeeler_PeelContext,
}

impl MaglevLoopPeeler_CloneLoopBodyControl_Lambda_985 {
    #[inline]
    pub unsafe fn call(this: *const Self, control: *mut ControlNode) -> *mut ControlNode {
        let mut clone: *mut ControlNode = std::ptr::null_mut::<ControlNode>();
        match NodeBase::opcode(control as *const NodeBase) {
            opcode::kSwitch => {
                clone = &raw mut (*NodeBase::CloneRaw_Switch(
                    NodeBase::Cast_Switch(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base;
            }
            opcode::kBranchIfSmi => {
                clone = &raw mut (*NodeBase::CloneRaw_BranchIfSmi(
                    NodeBase::Cast_BranchIfSmi(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kBranchIfRootConstant => {
                clone = &raw mut (*NodeBase::CloneRaw_BranchIfRootConstant(
                    NodeBase::Cast_BranchIfRootConstant(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kBranchIfToBooleanTrue => {
                clone = &raw mut (*NodeBase::CloneRaw_BranchIfToBooleanTrue(
                    NodeBase::Cast_BranchIfToBooleanTrue(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kBranchIfInt32ToBooleanTrue => {
                clone = &raw mut (*NodeBase::CloneRaw_BranchIfInt32ToBooleanTrue(
                    NodeBase::Cast_BranchIfInt32ToBooleanTrue(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kBranchIfInt32BitwiseAndNonZero => {
                clone = &raw mut (*NodeBase::CloneRaw_BranchIfInt32BitwiseAndNonZero(
                    NodeBase::Cast_BranchIfInt32BitwiseAndNonZero(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kBranchIfIntPtrToBooleanTrue => {
                clone = &raw mut (*NodeBase::CloneRaw_BranchIfIntPtrToBooleanTrue(
                    NodeBase::Cast_BranchIfIntPtrToBooleanTrue(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kBranchIfFloat64ToBooleanTrue => {
                clone = &raw mut (*NodeBase::CloneRaw_BranchIfFloat64ToBooleanTrue(
                    NodeBase::Cast_BranchIfFloat64ToBooleanTrue(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kBranchIfHoleyFloat64ToBooleanTrue => {
                clone = &raw mut (*NodeBase::CloneRaw_8d6c(
                    NodeBase::Cast_fbe2(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kBranchIfFloat64IsHole => {
                clone = &raw mut (*NodeBase::CloneRaw_BranchIfFloat64IsHole(
                    NodeBase::Cast_BranchIfFloat64IsHole(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kBranchIfFloat64IsUndefinedOrHole => {
                clone = &raw mut (*NodeBase::CloneRaw_BranchIfFloat64IsUndefinedOrHole(
                    NodeBase::Cast_BranchIfFloat64IsUndefinedOrHole(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kBranchIfReferenceEqual => {
                clone = &raw mut (*NodeBase::CloneRaw_BranchIfReferenceEqual(
                    NodeBase::Cast_BranchIfReferenceEqual(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kBranchIfInt32Compare => {
                clone = &raw mut (*NodeBase::CloneRaw_BranchIfInt32Compare(
                    NodeBase::Cast_BranchIfInt32Compare(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kBranchIfUint32Compare => {
                clone = &raw mut (*NodeBase::CloneRaw_BranchIfUint32Compare(
                    NodeBase::Cast_BranchIfUint32Compare(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kBranchIfFloat64Compare => {
                clone = &raw mut (*NodeBase::CloneRaw_BranchIfFloat64Compare(
                    NodeBase::Cast_BranchIfFloat64Compare(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kBranchIfUndefinedOrNull => {
                clone = &raw mut (*NodeBase::CloneRaw_BranchIfUndefinedOrNull(
                    NodeBase::Cast_BranchIfUndefinedOrNull(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kBranchIfUndetectable => {
                clone = &raw mut (*NodeBase::CloneRaw_BranchIfUndetectable(
                    NodeBase::Cast_BranchIfUndetectable(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kBranchIfJSReceiver => {
                clone = &raw mut (*NodeBase::CloneRaw_BranchIfJSReceiver(
                    NodeBase::Cast_BranchIfJSReceiver(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kBranchIfTypedArrayBounds => {
                clone = &raw mut (*NodeBase::CloneRaw_BranchIfTypedArrayBounds(
                    NodeBase::Cast_BranchIfTypedArrayBounds(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kJump => {
                clone = &raw mut (*NodeBase::CloneRaw_Jump(
                    NodeBase::Cast_Jump(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kCheckpointedJump => {
                clone = &raw mut (*NodeBase::CloneRaw_CheckpointedJump(
                    NodeBase::Cast_CheckpointedJump(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kJumpLoop => {
                clone = &raw mut (*NodeBase::CloneRaw_JumpLoop(
                    NodeBase::Cast_JumpLoop(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kAbort => {
                clone = &raw mut (*NodeBase::CloneRaw_Abort(
                    NodeBase::Cast_Abort(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kReturn => {
                clone = &raw mut (*NodeBase::CloneRaw_Return(
                    NodeBase::Cast_Return(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kDeopt => {
                clone = &raw mut (*NodeBase::CloneRaw_Deopt(
                    NodeBase::Cast_Deopt(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base;
            }
            opcode::kThrow => {
                clone = &raw mut (*NodeBase::CloneRaw_Throw(
                    NodeBase::Cast_Throw(control as *mut NodeBase),
                    MaglevLoopPeeler::zone((*this).this_),
                ))
                .base
                .base
                .base
                .base
                .base;
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        rt::check!(!clone.is_null(), V8_Fatal, c"(clone) != nullptr");
        let mut i: i32 = 0;
        while i < NodeBase::input_count(clone as *const NodeBase) {
            NodeBase::set_input(
                clone as *mut NodeBase,
                i,
                Remap(&raw const (*(*this).ctx).value_map, NodeBase::input(control as *mut NodeBase, i).node()),
            );
            i = i.wrapping_add(1);
        }
        RemapClonedDeoptInfo(
            control as *mut NodeBase,
            clone as *mut NodeBase,
            &raw const (*(*this).ctx).value_map,
            MaglevLoopPeeler::zone((*this).this_),
        );
        RemapClonedExceptionHandlerInfo(control as *mut NodeBase, clone as *mut NodeBase);
        clone
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_CloneLoopBodyControl_ClonedExit {
    pub target: *mut BasicBlock,
    pub predecessor_id: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1012 {
    pub ctx: *mut MaglevLoopPeeler_PeelContext,
}

impl MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1012 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        block: *mut BasicBlock,
        original_target: *mut BasicBlock,
    ) -> MaglevLoopPeeler_CloneLoopBodyControl_ClonedExit {
        for i in 0..ZoneVector_ExitEdge::size(&raw const (*(*(*this).ctx).loop_).exits) {
            let exit_edge: *const MaglevLoopPeeler_ExitEdge =
                ZoneVector_ExitEdge::op_index(&raw const (*(*(*this).ctx).loop_).exits, i);
            if (*exit_edge).src == block {
                let immediate_orig_target: *mut BasicBlock =
                    if !(*exit_edge).original_es.is_null() { (*exit_edge).original_es } else { (*exit_edge).target };
                if immediate_orig_target == original_target {
                    let exit_splits: *const MaglevLoopPeeler_ExitEdgeSplits =
                        ZoneVector_ExitEdgeSplits::op_index(&raw mut (*(*this).ctx).exit_edge_splits, i);
                    if (*exit_splits).kind != maglev_loop_peeler_original_split_kind::kNone {
                        return MaglevLoopPeeler_CloneLoopBodyControl_ClonedExit {
                            target: (*exit_splits).cloned_es,
                            predecessor_id: 0,
                        };
                    }
                    return MaglevLoopPeeler_CloneLoopBodyControl_ClonedExit {
                        target: (*(*this).ctx).pem,
                        predecessor_id: 2i32.wrapping_mul(i as i32),
                    };
                }
            }
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1032 {
    pub ctx: *mut MaglevLoopPeeler_PeelContext,
    pub find_exit_target: *mut MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1012,
}

impl MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1032 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut block: *mut BasicBlock,
        control: *mut ControlNode,
        cloned_control: *mut ControlNode,
    ) {
        let target_for = MaglevLoopPeeler_CloneLoopBodyControl_Lambda_call_Lambda {
            ctx: (*this).ctx,
            find_exit_target: (*this).find_exit_target,
            block: &raw mut block,
        };
        if NodeBase::Is_BranchControlNode(control as *const NodeBase) {
            let original_br = NodeBase::Cast_BranchControlNode(control as *mut NodeBase);
            let cloned_br = NodeBase::Cast_BranchControlNode(cloned_control as *mut NodeBase);
            BranchControlNode::set_if_true(
                cloned_br,
                MaglevLoopPeeler_CloneLoopBodyControl_Lambda_call_Lambda::call(
                    &raw const target_for,
                    BranchControlNode::if_true(original_br),
                ),
            );
            BranchControlNode::set_if_false(
                cloned_br,
                MaglevLoopPeeler_CloneLoopBodyControl_Lambda_call_Lambda::call(
                    &raw const target_for,
                    BranchControlNode::if_false(original_br),
                ),
            );
        } else if NodeBase::Is_UnconditionalControlNode(control as *const NodeBase) {
            let uc = NodeBase::Cast_UnconditionalControlNode(control as *mut NodeBase);
            let clone_uc = NodeBase::Cast_UnconditionalControlNode(cloned_control as *mut NodeBase);
            let it = raw_hash_set_1ec0::find_BasicBlock_ptr(
                &raw mut (*(*this).ctx).block_map.base.base.base,
                &UnconditionalControlNode::target(uc),
            );
            if container_internal_op_ne_iterator_ref_iterator_ref_75597(
                &raw const it,
                &raw_hash_set_1ec0::end(&raw mut (*(*this).ctx).block_map.base.base.base),
            ) {
                UnconditionalControlNode::set_target(
                    clone_uc,
                    (*raw_hash_set_1ec0_iterator::op_arrow(&raw const it)).second,
                );
            } else {
                // Exit edge: target the PEM/edge-split at this exit's slot, not slot 0.
                let cloned_exit = MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1012::call(
                    (*this).find_exit_target,
                    block,
                    UnconditionalControlNode::target(uc),
                );
                UnconditionalControlNode::set_target(clone_uc, cloned_exit.target);
                UnconditionalControlNode::set_predecessor_id(clone_uc, cloned_exit.predecessor_id);
            }
        } else if !NodeBase::Is_TerminalControlNode(control as *const NodeBase) {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_CloneLoopBodyControl_Lambda_call_Lambda {
    pub ctx: *mut MaglevLoopPeeler_PeelContext,
    pub find_exit_target: *mut MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1012,
    pub block: *mut *mut BasicBlock,
}

impl MaglevLoopPeeler_CloneLoopBodyControl_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, original_target: *mut BasicBlock) -> *mut BasicBlock {
        let it = raw_hash_set_1ec0::find_BasicBlock_ptr(
            &raw mut (*(*this).ctx).block_map.base.base.base,
            &raw const original_target,
        );
        if container_internal_op_ne_iterator_ref_iterator_ref_75597(
            &raw const it,
            &raw_hash_set_1ec0::end(&raw mut (*(*this).ctx).block_map.base.base.base),
        ) {
            return (*raw_hash_set_1ec0_iterator::op_arrow(&raw const it)).second;
        }
        MaglevLoopPeeler_CloneLoopBodyControl_Lambda_1012::call(
            (*this).find_exit_target,
            *(*this).block,
            original_target,
        )
        .target
    }
}

impl MaglevLoopPeeler {
    // Apply deferred mutations to the original loop's exit control nodes (original
    // Jumps and Branches) now that all cloned body blocks and their control nodes
    // have been fully emitted. We must defer these mutations until this point so
    // that CloneLoopBodyControl reads the original control flow topology instead
    // of the mutated exit topology.
    //
    // Before retargeting:
    //   Branch case:                 Jump case:
    //     [Src] ──► [Target]           [Src] ──► [Target] (Jump)
    //
    // After retargeting:
    //   Branch case (with fresh ES):  Jump case (retarget to PEM):
    //     [Src] ──► [Original ES]      [Src] ──► [PEM] (Jump)
    pub unsafe fn RetargetOriginalLoopExits(this: *mut Self, ctx: *mut MaglevLoopPeeler_PeelContext) {
        let mut i: usize = 0;
        while i < ZoneVector_ExitEdge::size(&raw const (*(*ctx).loop_).exits) {
            let exit_edge: *const MaglevLoopPeeler_ExitEdge =
                ZoneVector_ExitEdge::op_index(&raw const (*(*ctx).loop_).exits, i);
            let edge_splits: *const MaglevLoopPeeler_ExitEdgeSplits =
                ZoneVector_ExitEdgeSplits::op_index(&raw mut (*ctx).exit_edge_splits, i);
            match (*edge_splits).kind {
                maglev_loop_peeler_original_split_kind::kNew => {
                    RetargetControlSuccessors(
                        BasicBlock::control_node((*exit_edge).src),
                        (*exit_edge).target,
                        (*edge_splits).original_es,
                    );
                }
                maglev_loop_peeler_original_split_kind::kNone => {
                    // Jump source: retarget the original Jump from exit_edge.target (or
                    // exit_edge.original_es) to the PEM at its original-side slot
                    // (2*i + 1).
                    let uc = NodeBase::Cast_UnconditionalControlNode(
                        BasicBlock::control_node((*exit_edge).src) as *mut NodeBase
                    );
                    UnconditionalControlNode::set_target(uc, (*ctx).pem);
                    UnconditionalControlNode::set_predecessor_id(uc, 2i32.wrapping_mul(i as i32).wrapping_add(1));
                    if !(*exit_edge).original_es.is_null() {
                        BasicBlock::set_predecessor((*exit_edge).original_es, std::ptr::null_mut::<BasicBlock>());
                        Graph::set_may_have_unreachable_blocks((*this).graph_, true);
                    }
                }
                maglev_loop_peeler_original_split_kind::kExisting => {
                    // The absorbed kEdgeSplit's Jump was already retargeted to the PEM in
                    // WireExitControl; the original Branch's exit-side still points at the
                    // kEdgeSplit, which is correct. Nothing to do.
                }
                _ => {}
            }
            i = i.wrapping_add(1);
        }
    }

    // Rewire connections from the original loop to the new peeled loop structure:
    // 1. Connect the cloned backedge block to predecessor slot 0 of the original
    // loop header.
    // 2. Funnel all exiting edges to the Peeled Exit Merge (PEM) block at the exit
    // target.
    // 3. Retarget the pre-header block's control flow to the cloned loop header.
    //
    // Before rewiring:
    //      ┌─────────────┐
    //      │  Preheader  │────────┐
    //      └─────────────┘        │
    //                             ▼
    //                      ┌─────────────┐
    //                      │   Header    │
    //                      └─────────────┘
    //
    // After rewiring:
    //      ┌─────────────┐
    //      │  Preheader  │
    //      └──────┬──────┘
    //             │
    //             ▼
    //      ┌─────────────┐
    //      │Cloned Header│
    //      └─────────────┘
    //            ...
    //      ┌─────────────┐
    //      │ Cloned Back │────────┐
    //      └─────────────┘        │
    //                             ▼ (slot 0)
    //                      ┌─────────────┐
    //                      │   Header    │
    //                      └─────────────┘
    pub unsafe fn RewireLoopConnections(this: *mut Self, ctx: *mut MaglevLoopPeeler_PeelContext) {
        let clone_back = *raw_hash_map_9858::op_index_BasicBlock_ptr_6d9a(
            &raw mut (*ctx).block_map.base.base,
            &mut MaglevLoopPeeler_LoopInfo::backedge((*ctx).loop_),
        );
        MergePointInterpreterFrameState::set_predecessor_at(
            BasicBlock::state(MaglevLoopPeeler_LoopInfo::header((*ctx).loop_)),
            0,
            clone_back,
        );
        // Update the no-phi target (at most one target block):
        //   - kEdgeSplit/kOther (no merge state): set_predecessor(PEM).
        //   - kMerge: We replace the multiple original loop-exit predecessors
        //     with the single funneling PEM block. To avoid index shifting issues
        //     when calling `RemovePredecessorAt`, we sort the slots in descending
        //     order and anchor the PEM at the lowest predecessor ID (pem_pred_id).
        if !BasicBlock::has_state((*ctx).exit_target) {
            BasicBlock::set_predecessor((*ctx).exit_target, (*ctx).pem);
        } else {
            let mut exit_slots = IntVector::new(Self::zone(this));
            IntVector::reserve(&raw mut exit_slots, ZoneVector_ExitEdge::size(&raw const (*(*ctx).loop_).exits));
            transform.call_bf38(
                &raw const (*(*ctx).loop_).exits,
                back_inserter_IntVector(&raw mut exit_slots),
                MaglevLoopPeeler_RewireLoopConnections_Lambda { _empty: 0 },
                identity { _empty: 0 },
            );
            sort.call_IntVector_ref_a983(&raw mut exit_slots, rt::zeroed!(greater_i32), identity { _empty: 0 });
            MergePointInterpreterFrameState::set_predecessor_at(
                BasicBlock::state((*ctx).exit_target),
                (*ctx).pem_pred_id,
                (*ctx).pem,
            );
            for pred_id in rt::values(IntVector::begin(&raw mut exit_slots), IntVector::end(&raw mut exit_slots)) {
                if pred_id != (*ctx).pem_pred_id {
                    MergePointInterpreterFrameState::RemovePredecessorAt(
                        BasicBlock::state((*ctx).exit_target),
                        pred_id,
                    );
                }
            }
        }
        // Retarget the pre-header's control flow to the cloned loop header block.
        RetargetControlSuccessors(
            BasicBlock::control_node((*(*ctx).loop_).preheader),
            MaglevLoopPeeler_LoopInfo::header((*ctx).loop_),
            *raw_hash_map_9858::op_index_BasicBlock_ptr_6d9a(
                &raw mut (*ctx).block_map.base.base,
                &mut MaglevLoopPeeler_LoopInfo::header((*ctx).loop_),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_RewireLoopConnections_Lambda {
    pub _empty: u8,
}

impl MaglevLoopPeeler_RewireLoopConnections_Lambda {
    #[inline]
    pub unsafe fn call_ExitEdge(this: *const Self, e: *const MaglevLoopPeeler_ExitEdge) -> i32 { (*e).predecessor_id }
}

impl MaglevLoopPeeler {
    // Swaps downstream references to the original loop header phis with the
    // corresponding Peeled Exit Merge (PEM) phis. We skip the original loop
    // body blocks because they must continue to reference local values. (Cloned
    // body blocks and the PEM are not yet spliced into the graph, so they are
    // naturally skipped).
    //
    // Before rewiring:
    //
    //      [Preheader]           [Backedge]
    //           │                    │
    //           ▼                    ▼
    //     ┌────────────────────────────────┐
    //     │ Loop Header                    │
    //     │  old_phi = Phi(pre_val, back) ◄┼─── Used inside loop body and
    //     └────────────────────────────────┘    downstream.
    //
    // After rewiring:
    //
    //     ┌────────────────────────────────┐
    //     │ Loop Header                    │
    //     │  loop_phi = Phi(cloned, back) ◄┼─── Used only inside loop body
    //     └────────────────────────────────┘
    //
    //     ┌────────────────────────────────────┐
    //     │ PEM Block                          │
    //     │  pem_phi = Phi(pre_val, loop_phi) ◄┼─ Merges peeled and loop values
    //     │  old_phi = Identity(pem_phi)      ◄┼─── Satisfies all downstream
    //     └────────────────────────────────────┘    uses of old_phi.
    //
    // TODO(victorgomes): Investigate whether we might want to change Maglev (or
    // loop peeling) to use LCSSA, which would avoid downstream uses of loop phis
    // and body values and eliminate this in-place Identity/KNA rewiring.
    pub unsafe fn RewireDownstreamPhiRefs(this: *mut Self, ctx: *mut MaglevLoopPeeler_PeelContext) {
        if raw_hash_set_20a8::empty(&raw const (*ctx).header_phi_to_pem_phi.base.base.base) {
            return;
        }
        let mut rewires = ZoneVector_PhiRewire::new(Self::zone(this));
        ZoneVector_PhiRewire::reserve(
            &raw mut rewires,
            raw_hash_set_20a8::size(&raw const (*ctx).header_phi_to_pem_phi.base.base.base),
        );
        let mut replacements = rt::room!(ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq);
        ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq::ctor(&raw mut replacements, Self::zone(this), 0);
        let _replacements = rt::guard(&raw mut replacements);
        // After peeling, the loop header's only predecessors are the peeled back-edge
        // (slot 0) and the original back-edge (slot 1). Every loop phi therefore has
        // two inputs after peeling.
        // Create a new loop phi for each header phi and collect the rewires.
        let mut begin_1 = raw_hash_set_20a8::begin(&raw mut (*ctx).header_phi_to_pem_phi.base.base.base);
        let end_1 = raw_hash_set_20a8::end(&raw mut (*ctx).header_phi_to_pem_phi.base.base.base);
        while container_internal_op_ne_iterator_ref_iterator_ref_52fa6(&raw const begin_1, &raw const end_1) {
            let parts: *mut pair_const_Phi_ptr_Phi_ptr = raw_hash_set_20a8_iterator::op_deref(&raw const begin_1);
            let old_phi: *const *mut Phi = get_0_const_Phi_ptr_Phi_ptr(parts);
            let pem_phi: *mut *mut Phi = get_1_const_Phi_ptr_Phi_ptr(parts);
            let loop_phi = NodeBase::New_Phi_2af3(
                Self::zone(this),
                MaglevLoopPeeler_RewireDownstreamPhiRefs_kPhiInputCount as usize,
                &mut Phi::merge_state(*old_phi),
                &mut Phi::owner(*old_phi),
                &mut Phi::type_(*old_phi),
            );
            // Slot 0 takes the peeled clone of the back-edge value (via value_map);
            // slot 1 the original back-edge value. If the back-edge value is itself a
            // header phi (a recursive loop phi), slot 1 still points at the old phi
            // here; it is rewired to the matching loop phi in the cross-reference pass
            // below, once every old->loop phi mapping has been recorded.
            NodeBase::set_input(
                &raw mut (*loop_phi).base.base,
                0,
                Remap(&raw const (*ctx).value_map, Phi::backedge(*old_phi)),
            );
            NodeBase::set_input(&raw mut (*loop_phi).base.base, Phi::backedge_index(loop_phi), Phi::backedge(*old_phi));
            RegisterIfLabelled((*this).graph_, &raw mut (*loop_phi).base.base);
            *raw_hash_map_9039::op_index_Phi_ptr_6e0c(&raw mut replacements.base.base, old_phi) = loop_phi;
            ZoneVector_PhiRewire::push_back(
                &raw mut rewires,
                &mut MaglevLoopPeeler_RewireDownstreamPhiRefs_PhiRewire {
                    old_phi: *old_phi,
                    pem_phi: *pem_phi,
                    loop_phi,
                },
            );
            raw_hash_set_20a8_iterator::op_inc(&raw mut begin_1);
        }
        // Fix loop-phi cross-references (including self-references) now that the
        // combined map is complete.
        for r in rt::each(ZoneVector_PhiRewire::begin(&raw mut rewires), ZoneVector_PhiRewire::end(&raw mut rewires)) {
            RewireNodeInputs(&raw mut (*(*r).loop_phi).base.base, &raw const replacements);
        }
        // Rewrite references to the old header phis in the loop's saved backedge KNA
        // before the old phis are overwritten with identities to the PEM phis.
        KnownNodeAspects::RemapLoopHeaderPhis(
            LoopMergePointInterpreterFrameState::backedge_known_node_aspects(
                MergePointInterpreterFrameState::AsLoopHeader(BasicBlock::state(MaglevLoopPeeler_LoopInfo::header(
                    (*ctx).loop_,
                ))),
            ),
            &raw const replacements,
        );
        // Rewrite all references inside the loop body blocks from the old header
        // phis to their loop phis in a single walk. Body blocks are never dead:
        // CloneBodySubgraph and CloneLoopBodyControl already clone every body block
        // unconditionally, so a dead one would have broken earlier.
        let range_3: *const internal_ZoneVector_BasicBlock_ptr_8d3f0 = &raw const (*(*ctx).loop_).body;
        for block in rt::values(
            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin_const(range_3),
            internal_ZoneVector_BasicBlock_ptr_8d3f0::end_const(range_3),
        ) {
            BasicBlock::maglev_ForEachNodeAndControl_Lambda_Lambda_ref_275_9b5e1(
                block,
                &mut MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1313 { replacements: &raw mut replacements },
            );
        }
        // Downstream deopt frames reference the old header phi (soon an Identity to
        // the PEM phi). Later passes can't move deopt-frame uses off an Identity, so
        // point them straight at the PEM phi to keep it live.
        let range_4: *mut internal_ZoneVector_BasicBlock_ptr_8d3f0 = Graph::blocks((*this).graph_);
        for block in rt::values(
            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(range_4),
            internal_ZoneVector_BasicBlock_ptr_8d3f0::end(range_4),
        ) {
            if BasicBlock::is_dead(block)
                || raw_hash_set_4215::contains_BasicBlock_ptr(
                    &raw const (*(*ctx).loop_).body_set.base.base,
                    &raw const block,
                )
            {
                continue;
            }
            BasicBlock::maglev_ForEachNodeAndControl_Lambda_Lambda_ref_275_ae20d(
                block,
                &mut MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1329 { ctx },
            );
        }
        // Every header phi is being replaced, so drop them all at once rather than
        // removing each one individually (which would be O(n^2)).
        ThreadedListBase_Phi_EmptyBase::Clear(MergePointInterpreterFrameState::phis(BasicBlock::state(
            MaglevLoopPeeler_LoopInfo::header((*ctx).loop_),
        )));
        // Finalize each rewire: redirect the PEM phi, turn the old header phi into
        // an Identity to the PEM phi, move it into the PEM block, and install the new
        // loop phi on the header.
        for r in rt::each(ZoneVector_PhiRewire::begin(&raw mut rewires), ZoneVector_PhiRewire::end(&raw mut rewires)) {
            // Rewrite the PEM phi's inputs to point to loop_phi instead of old_phi.
            let mut i: i32 = 0;
            while i < NodeBase::input_count(&raw const (*(*r).pem_phi).base.base) {
                if NodeBase::input(&raw mut (*(*r).pem_phi).base.base, i).node() == (*r).old_phi as *mut ValueNode {
                    NodeBase::change_input(&raw mut (*(*r).pem_phi).base.base, i, (*r).loop_phi as *mut ValueNode);
                }
                i = i.wrapping_add(1);
            }
            // Overwrite old_phi with an Identity node pointing to pem_phi. The PEM has
            // no nodes yet, so append at the back (cheaper than inserting at the
            // front).
            NodeBase::OverwriteWithIdentityTo(&raw mut (*(*r).old_phi).base.base, (*r).pem_phi as *mut ValueNode);
            NodeBase::set_owner(&raw mut (*(*r).old_phi).base.base, (*ctx).pem);
            internal_ZoneVector_Node_ptr_61005::internal_push_back_Node_ptr_ref_06c63(
                BasicBlock::nodes((*ctx).pem),
                &mut ((*r).old_phi as *mut Node),
            );
            // Add loop_phi to the loop header phis list.
            BasicBlock::AddPhi(MaglevLoopPeeler_LoopInfo::header((*ctx).loop_), (*r).loop_phi);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_RewireDownstreamPhiRefs_PhiRewire {
    pub old_phi: *mut Phi,
    pub pem_phi: *mut Phi,
    pub loop_phi: *mut Phi,
}

// After peeling, the loop header's only predecessors are the peeled back-edge
// (slot 0) and the original back-edge (slot 1). Every loop phi therefore has
// two inputs after peeling.
pub const MaglevLoopPeeler_RewireDownstreamPhiRefs_kPhiInputCount: i32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1313 {
    pub replacements: *mut ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq,
}

impl MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1313 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut NodeBase) {
        RewireNodeInputs(n, (*this).replacements);
        if NodeBase::properties(n).has_eager_deopt_info() {
            RewireDeoptFramePhiRefs_EagerDeoptInfo(NodeBase::eager_deopt_info(n), (*this).replacements);
        }
        if NodeBase::properties(n).can_lazy_deopt() {
            RewireDeoptFramePhiRefs_LazyDeoptInfo(NodeBase::lazy_deopt_info(n), (*this).replacements);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1329 {
    pub ctx: *mut MaglevLoopPeeler_PeelContext,
}

impl MaglevLoopPeeler_RewireDownstreamPhiRefs_Lambda_1329 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut NodeBase) {
        if NodeBase::properties(n).has_eager_deopt_info() {
            RewireDeoptFramePhiRefs_EagerDeoptInfo(
                NodeBase::eager_deopt_info(n),
                &raw const (*(*this).ctx).header_phi_to_pem_phi,
            );
        }
        if NodeBase::properties(n).can_lazy_deopt() {
            RewireDeoptFramePhiRefs_LazyDeoptInfo(
                NodeBase::lazy_deopt_info(n),
                &raw const (*(*this).ctx).header_phi_to_pem_phi,
            );
        }
    }
}

impl MaglevLoopPeeler {
    // Before peeling, any path exiting an inner loop had to enter its body first.
    // After peeling, the cloned first iteration can exit straight to the PEM
    // without entering the remaining loop body, so non-header values defined in
    // that body no longer dominate code after the loop. Remove them from other
    // loops' saved backedge KNAs.
    pub unsafe fn RemovePeeledBodyValuesFromBackedgeKNAs(this: *mut Self) {
        if raw_hash_set_b329::empty(&raw const (*this).peeled_body_values_.base.base.base)
            || internal_ZoneVector_BasicBlock_ptr_8d3f0::size(&raw const (*this).loop_headers_) <= 1
        {
            return;
        }
        // TODO(victorgomes): Only loops whose backedge is dominated by a peeled
        // loop's header can reference that loop's body values in their backedge KNA.
        for mut block in rt::values(
            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(&raw mut (*this).loop_headers_),
            internal_ZoneVector_BasicBlock_ptr_8d3f0::end(&raw mut (*this).loop_headers_),
        ) {
            if BasicBlock::is_dead(block) || !BasicBlock::is_loop(block) {
                continue;
            }
            KnownNodeAspects::RemoveBackedgeNodesIf(
                LoopMergePointInterpreterFrameState::backedge_known_node_aspects(
                    MergePointInterpreterFrameState::AsLoopHeader(BasicBlock::state(block)),
                ),
                base_FunctionRef_fn_a95f1::new_Lambda(
                    &MaglevLoopPeeler_RemovePeeledBodyValuesFromBackedgeKNAs_Lambda {
                        this_: this,
                        block: &raw mut block,
                    },
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_RemovePeeledBodyValuesFromBackedgeKNAs_Lambda {
    pub this_: *mut MaglevLoopPeeler,
    pub block: *mut *mut BasicBlock,
}

impl MaglevLoopPeeler_RemovePeeledBodyValuesFromBackedgeKNAs_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) -> bool {
        let it = raw_hash_set_b329::find_ValueNode_ptr(
            &raw mut (*(*this).this_).peeled_body_values_.base.base.base,
            &raw const node,
        );
        container_internal_op_ne_iterator_ref_iterator_ref_9adcd(
            &raw const it,
            &raw_hash_set_b329::end(&raw mut (*(*this).this_).peeled_body_values_.base.base.base),
        ) && (*raw_hash_set_b329_iterator::op_arrow(&raw const it)).second != *(*this).block
    }
}

impl MaglevLoopPeeler {
    // Splice cloned body / edge-splits / PEM into graph_->blocks().
    // Cloned body and cloned_es blocks go immediately before the original
    // loop header. Freshly-allocated original_es and the PEM go before the
    // exit's target.
    pub unsafe fn SplicePeeledBlocks(this: *mut Self, ctx: *mut MaglevLoopPeeler_PeelContext) {
        let mut new_blocks_before_header = internal_ZoneVector_BasicBlock_ptr_8d3f0::new(Self::zone(this));
        internal_ZoneVector_BasicBlock_ptr_8d3f0::reserve(
            &raw mut new_blocks_before_header,
            internal_ZoneVector_BasicBlock_ptr_8d3f0::size(&raw const (*(*ctx).loop_).body)
                .wrapping_add(ZoneVector_ExitEdge::size(&raw const (*(*ctx).loop_).exits)),
        );
        // Cloned body for peeled iteration.
        let range_1: *const internal_ZoneVector_BasicBlock_ptr_8d3f0 = &raw const (*(*ctx).loop_).body;
        for mut b in rt::values(
            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin_const(range_1),
            internal_ZoneVector_BasicBlock_ptr_8d3f0::end_const(range_1),
        ) {
            internal_ZoneVector_BasicBlock_ptr_8d3f0::push_back(
                &raw mut new_blocks_before_header,
                raw_hash_map_9858::op_index_23dd(&raw mut (*ctx).block_map.base.base, &raw mut b),
            );
        }
        // Cloned exit edge split blocks.
        for w in rt::each(
            ZoneVector_ExitEdgeSplits::begin(&raw mut (*ctx).exit_edge_splits),
            ZoneVector_ExitEdgeSplits::end(&raw mut (*ctx).exit_edge_splits),
        ) {
            if !(*w).cloned_es.is_null() {
                internal_ZoneVector_BasicBlock_ptr_8d3f0::push_back(
                    &raw mut new_blocks_before_header,
                    &raw const (*w).cloned_es,
                );
            }
        }
        // Freshly-allocated original_es blocks (kNew) aren't in the graph yet; splice
        // them before ctx.exit_target. (kExisting absorbed splits are already in the
        // graph; kNone has no original_es.)
        let mut new_blocks_before_exit_target = internal_ZoneVector_BasicBlock_ptr_8d3f0::new(Self::zone(this));
        for w in rt::each(
            ZoneVector_ExitEdgeSplits::begin(&raw mut (*ctx).exit_edge_splits),
            ZoneVector_ExitEdgeSplits::end(&raw mut (*ctx).exit_edge_splits),
        ) {
            if (*w).kind == maglev_loop_peeler_original_split_kind::kNew {
                internal_ZoneVector_BasicBlock_ptr_8d3f0::push_back(
                    &raw mut new_blocks_before_exit_target,
                    &raw const (*w).original_es,
                );
            }
        }
        // ... and PEM.
        internal_ZoneVector_BasicBlock_ptr_8d3f0::push_back(
            &raw mut new_blocks_before_exit_target,
            &raw const (*ctx).pem,
        );
        let blocks: *mut internal_ZoneVector_BasicBlock_ptr_8d3f0 = Graph::blocks((*this).graph_);
        let header_it = find_10f1(
            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(blocks),
            internal_ZoneVector_BasicBlock_ptr_8d3f0::end(blocks),
            &MaglevLoopPeeler_LoopInfo::header((*ctx).loop_),
        );
        let _cmp = CmpNEImpl_5c58(header_it, internal_ZoneVector_BasicBlock_ptr_8d3f0::end(blocks));
        rt::check!(_cmp, V8_Fatal, c"header_it != blocks.end()");
        let header_idx =
            distance_BasicBlock_ptr_ptr(internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(blocks), header_it) as usize;
        let preheader_it = find_10f1(
            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(blocks),
            internal_ZoneVector_BasicBlock_ptr_8d3f0::end(blocks),
            &raw const (*(*ctx).loop_).preheader,
        );
        let _cmp = CmpNEImpl_5c58(preheader_it, internal_ZoneVector_BasicBlock_ptr_8d3f0::end(blocks));
        rt::check!(_cmp, V8_Fatal, c"preheader_it != blocks.end()");
        let preheader_idx =
            distance_BasicBlock_ptr_ptr(internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(blocks), preheader_it) as usize;
        Graph::AddBlocksAt((*this).graph_, &raw mut new_blocks_before_header, preheader_idx);
        // Find the exit target in the updated blocks vector. The search can start
        // after the newly inserted blocks.
        let exit_target_it = find_10f1(
            internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(blocks)
                .add(header_idx)
                .add(internal_ZoneVector_BasicBlock_ptr_8d3f0::size(&raw const new_blocks_before_header)),
            internal_ZoneVector_BasicBlock_ptr_8d3f0::end(blocks),
            &raw const (*ctx).exit_target,
        );
        let _cmp = CmpNEImpl_5c58(exit_target_it, internal_ZoneVector_BasicBlock_ptr_8d3f0::end(blocks));
        rt::check!(_cmp, V8_Fatal, c"exit_target_it != blocks.end()");
        let exit_target_idx =
            distance_BasicBlock_ptr_ptr(internal_ZoneVector_BasicBlock_ptr_8d3f0::begin(blocks), exit_target_it)
                as usize;
        Graph::AddBlocksAt((*this).graph_, &raw mut new_blocks_before_exit_target, exit_target_idx.wrapping_sub(1));
    }

    pub unsafe fn Run(this: *mut Self) -> bool {
        let mut mutated: bool = false;
        Self::ResolveLoopHeader(this);
        while !MaglevPeelableLoops::empty(Graph::peelable_loops((*this).graph_)) {
            let info = *MaglevPeelableLoops::back(Graph::peelable_loops((*this).graph_));
            MaglevPeelableLoops::pop_back(Graph::peelable_loops((*this).graph_));
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                && Tracer::IsEnabled(&raw const (*this).tracer_)
            {
                {
                    rt::large_temp!(t_1, TraceLogger);
                    TraceLogger::ctor(t_1.p(), &raw const (*this).tracer_);
                    TraceLogger::op_shl_i32(
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_a01b7(
                            TraceLogger::op_shl_i32(
                                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_68bfa(
                                    TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_e5e97(
                                        t_1.live(),
                                        c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                    ),
                                    c"candidate offset=".as_ptr() as *const [i8; 18],
                                ),
                                info.loop_header_offset,
                            ),
                            c" size=".as_ptr() as *const [i8; 7],
                        ),
                        info.bytecode_size,
                    )
                };
            }
            if info.header.is_null() || BasicBlock::is_dead(info.header) {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer_))).trace_loop_peeling
                    && Tracer::IsEnabled(&raw const (*this).tracer_)
                {
                    {
                        rt::large_temp!(t_2, TraceLogger);
                        TraceLogger::ctor(t_2.p(), &raw const (*this).tracer_);
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_2aa48(
                            TraceLogger::op_shl_i32(
                                TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_4c2ea(
                                    TraceLogger::op_shl_TraceColor(
                                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_e5e97(
                                            t_2.live(),
                                            c"[loop-peeling] ".as_ptr() as *const [i8; 16],
                                        ),
                                        trace_color::kDarkRed,
                                    ),
                                    c"@".as_ptr() as *const [i8; 2],
                                ),
                                info.loop_header_offset,
                            ),
                            c": skip (no matching loop header in post-inlining graph)".as_ptr() as *const [i8; 56],
                        )
                    };
                }
                continue;
            }
            let mut loop_ = rt::room!(optional_LoopInfo);
            Self::BuildLoopInfo(&raw mut loop_, this, info.header);
            let _loop = rt::guard(&raw mut loop_);
            if !optional_LoopInfo::to_bool(&raw const loop_) {
                continue;
            }
            if !Self::IsCloneable(this, optional_LoopInfo::op_deref(&raw mut loop_)) {
                continue;
            }
            Self::PeelLoop(this, optional_LoopInfo::op_deref(&raw mut loop_));
            mutated = true;
        }
        if mutated {
            Self::RemovePeeledBodyValuesFromBackedgeKNAs(this);
        }
        mutated
    }
}

// Performs non-eager loop peeling on a fully built Maglev graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler {
    pub graph_: *mut Graph,
    pub tracer_: Tracer,
    pub loop_headers_: internal_ZoneVector_BasicBlock_ptr_8d3f0,
    pub peeled_body_values_: ZoneAbslFlatHashMap_ValueNode_ptr_d2f7,
}

impl rt::Destroy for MaglevLoopPeeler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevLoopPeeler) { MaglevLoopPeeler::dtor(this) }
}

impl MaglevLoopPeeler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashMap_ValueNode_ptr_d2f7::dtor(&raw mut (*this).peeled_body_values_);
        Tracer::dtor(&raw mut (*this).tracer_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *mut Graph) {
        (*this).graph_ = graph;
        Tracer::ctor_MaglevCompilationInfo_ptr(&raw mut (*this).tracer_, Graph::compilation_info(graph));
        (*this).loop_headers_ = internal_ZoneVector_BasicBlock_ptr_8d3f0::new(Graph::zone(graph));
        ZoneAbslFlatHashMap_ValueNode_ptr_d2f7::ctor(&raw mut (*this).peeled_body_values_, Graph::zone(graph), 0);
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { Graph::zone((*this).graph_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_ExitEdge {
    pub src: *mut BasicBlock,
    pub target: *mut BasicBlock,
    pub predecessor_id: i32,
    pub original_es: *mut BasicBlock,
}

impl MaglevLoopPeeler_ExitEdge {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            src: std::ptr::null_mut::<BasicBlock>(),
            target: std::ptr::null_mut::<BasicBlock>(),
            predecessor_id: -1,
            original_es: std::ptr::null_mut::<BasicBlock>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_LoopInfo {
    pub preheader: *mut BasicBlock,
    pub body: internal_ZoneVector_BasicBlock_ptr_8d3f0,
    pub body_set: ZoneAbslFlatHashSet_BasicBlock_ptr_Hash_Eq,
    pub body_values: ZoneAbslFlatHashSet_ValueNode_ptr_Hash_Eq,
    pub exits: ZoneVector_ExitEdge,
}

impl rt::Destroy for MaglevLoopPeeler_LoopInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevLoopPeeler_LoopInfo) { MaglevLoopPeeler_LoopInfo::dtor(this) }
}

impl MaglevLoopPeeler_LoopInfo {
    #[inline]
    pub unsafe fn ctor_LoopInfo_ref(this: *mut Self, p1: *mut Self) {
        (*this).preheader = (*p1).preheader;
        internal_ZoneVector_BasicBlock_ptr_8d3f0::internal_ctor_ZoneVector_BasicBlock_ptr_ref_5fec9(
            &raw mut (*this).body,
            &raw mut (*p1).body,
        );
        (*this).body_set = ZoneAbslFlatHashSet_BasicBlock_ptr_Hash_Eq::new(&raw mut (*p1).body_set);
        (*this).body_values = ZoneAbslFlatHashSet_ValueNode_ptr_Hash_Eq::new(&raw mut (*p1).body_values);
        ZoneVector_ExitEdge::ctor(&raw mut (*this).exits, &raw mut (*p1).exits);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashSet_ValueNode_ptr_Hash_Eq::dtor(&raw mut (*this).body_values);
        ZoneAbslFlatHashSet_BasicBlock_ptr_Hash_Eq::dtor(&raw mut (*this).body_set);
    }

    // block to a block outside the body
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).preheader = std::ptr::null_mut::<BasicBlock>();
        (*this).body = internal_ZoneVector_BasicBlock_ptr_8d3f0::new(zone);
        ZoneAbslFlatHashSet_BasicBlock_ptr_Hash_Eq::ctor(&raw mut (*this).body_set, zone, 0);
        ZoneAbslFlatHashSet_ValueNode_ptr_Hash_Eq::ctor(&raw mut (*this).body_values, zone, 0);
        (*this).exits = ZoneVector_ExitEdge::new(zone);
    }

    #[inline]
    pub unsafe fn header(this: *const Self) -> *mut BasicBlock {
        *internal_ZoneVector_BasicBlock_ptr_8d3f0::front_const(&raw const (*this).body)
    }

    #[inline]
    pub unsafe fn backedge(this: *const Self) -> *mut BasicBlock {
        *internal_ZoneVector_BasicBlock_ptr_8d3f0::back_const(&raw const (*this).body)
    }
}

// How the original (non-peeled) side of an exit edge reaches the PEM.
pub type MaglevLoopPeeler_OriginalSplitKind = i32;
pub mod maglev_loop_peeler_original_split_kind {
    pub const kNone: i32 = 0;
    pub const kExisting: i32 = 1;
    pub const kNew: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_ExitEdgeSplits {
    pub cloned_es: *mut BasicBlock,
    pub original_es: *mut BasicBlock,
    pub kind: MaglevLoopPeeler_OriginalSplitKind,
}

impl MaglevLoopPeeler_ExitEdgeSplits {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            cloned_es: std::ptr::null_mut::<BasicBlock>(),
            original_es: std::ptr::null_mut::<BasicBlock>(),
            kind: maglev_loop_peeler_original_split_kind::kNone,
        }
    }
}

// Shared state threaded through the per-phase helpers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevLoopPeeler_PeelContext {
    pub loop_: *const MaglevLoopPeeler_LoopInfo,
    pub block_map: ZoneAbslFlatHashMap_BasicBlock_ptr_1757,
    pub value_map: ZoneAbslFlatHashMap_ValueNode_ptr_dbe6,
    pub exit_edge_splits: ZoneVector_ExitEdgeSplits,
    // Flattened Peel-Exit-Merge (PEM) state.
    pub pem: *mut BasicBlock,
    pub exit_target: *mut BasicBlock,
    pub header_phi_to_pem_phi: ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq,
    // Predecessor slot the PEM occupies in the (merge) exit target's state:
    // the lowest of the original exit edges' predecessor ids. After
    // RewireLoopConnections anchors the PEM there and removes the other exit
    // slots, this is the slot the PEM->target Jump uses. 0 for non-merge
    // targets.
    pub pem_pred_id: i32,
}

impl rt::Destroy for MaglevLoopPeeler_PeelContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevLoopPeeler_PeelContext) { MaglevLoopPeeler_PeelContext::dtor(this) }
}

impl MaglevLoopPeeler_PeelContext {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq::dtor(&raw mut (*this).header_phi_to_pem_phi);
        ZoneAbslFlatHashMap_ValueNode_ptr_dbe6::dtor(&raw mut (*this).value_map);
        ZoneAbslFlatHashMap_BasicBlock_ptr_1757::dtor(&raw mut (*this).block_map);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, loop_: *const MaglevLoopPeeler_LoopInfo, zone: *mut Zone) {
        (*this).loop_ = loop_;
        ZoneAbslFlatHashMap_BasicBlock_ptr_1757::ctor(&raw mut (*this).block_map, zone, 0);
        ZoneAbslFlatHashMap_ValueNode_ptr_dbe6::ctor(&raw mut (*this).value_map, zone, 0);
        (*this).exit_edge_splits =
            ZoneVector_ExitEdgeSplits::new(ZoneVector_ExitEdge::size(&raw const (*loop_).exits), zone);
        (*this).pem = std::ptr::null_mut::<BasicBlock>();
        (*this).exit_target = std::ptr::null_mut::<BasicBlock>();
        ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq::ctor(&raw mut (*this).header_phi_to_pem_phi, zone, 0);
        (*this).pem_pred_id = 0;
    }
}
