// Copyright 2025 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-kna-processor.cc, src/maglev/maglev-kna-processor.h

use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_3dab3;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBase_Iterator_};
use crate::src::codegen::bailout_reason::abort_reason;
use crate::src::common::globals::{MaybeAssignedFlag, kMaybeAssigned, kNotAssigned};
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason;
use crate::src::flags::flags::v8_flags;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, ProcessResult, ProcessingState, block_process_result, process_result,
};
use crate::src::maglev::maglev_interpreter_frame_state::{
    LoopMergePointInterpreterFrameState, MergePointInterpreterFrameState,
};
use crate::src::maglev::maglev_ir::{
    AssumeMap, AssumeType, BasicBlockRef, BranchControlNode, CallBuiltin, ChangeInt32ToFloat64,
    ChangeInt32ToHoleyFloat64, ChangeIntPtrToFloat64, CheckHoleyFloat64NotHoleOrUndefined, CheckInt32IsSmi, CheckMaps,
    CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, CheckNumber, CheckSmi, CheckString, CheckStringOrOddball,
    CheckStringOrStringWrapper, CheckSymbol, CheckedFloat64ToInt32, CheckedHoleyFloat64ToFloat64,
    CheckedHoleyFloat64ToInt32, CheckedIntPtrToInt32, CheckedNumberOrOddballToFloat64, CheckedNumberToFloat64,
    CheckedNumberToInt32, CheckedSmiTagFloat64, CheckedSmiTagInt32, CheckedSmiTagIntPtr, CheckedSmiTagUint32,
    CheckedSmiUntag, CheckedUint32ToInt32, CheckpointedJump, DeoptFrame, DeoptInfo, EnsureWritableFastElements,
    ExceptionHandlerInfo, Jump, JumpLoop, LoadContextSlot, LoadContextSlotNoCells, LoadDataViewByteLength,
    LoadDataViewDataPointer, LoadFixedArrayElement, LoadTaggedField, LoadTypedArrayLength, MaybeGrowFastElements,
    MigrateMapIfNeeded, Node, NodeBase, NodeTMixin_1007, NodeTMixin_7de0, Phi, PropertyKey,
    StoreContextSlotWithWriteBarrier, StoreFloat64ContextCell, StoreInt32ContextCell, StoreMap, StoreSmiContextCell,
    StoreTaggedFieldNoWriteBarrier, StoreTaggedFieldWithWriteBarrier, Switch, TerminalControlNode, Throw,
    ThrowReferenceErrorIfTdzHole, TransitionElementsKind, TransitionElementsKindOrCheckMap,
    TruncateCheckedNumberOrOddballToInt32, TruncateUnsafeNumberOrOddballToInt32, UnconditionalControlNode,
    UnsafeFloat64ToInt32, UnsafeHoleyFloat64ToFloat64, UnsafeHoleyFloat64ToInt32, UnsafeNumberOrOddballToFloat64,
    UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64, UnsafeSmiTagInt32, UnsafeSmiTagIntPtr,
    UnsafeSmiTagUint32, UnsafeSmiUntag, ValueNode, opcode,
};
use crate::src::maglev::maglev_kna_map::maglev_KnaMap_0a1cf;
use crate::src::maglev::maglev_known_node_aspects::{
    KnownMapsMerger, KnownNodeAspects, KnownNodeAspects_ContextStoreResult, KnownNodeAspects_Deleter, NodeInfo,
    NodeInfo_AlternativeNodes, ensure_type_result,
};
use crate::src::maglev::maglev_node_type::{
    NodeType, NodeTypeIs, StaticTypeForMap, UnionType, node_type, node_type_is_variant,
};
use crate::src::maglev::maglev_post_hoc_optimizations_processors::ReachableExceptionHandlerTracker;
use crate::src::maglev::maglev_reducer::{MaglevReducer_a3e4, ReduceResult};
use crate::src::maglev::maglev_tracer::{TraceLogger, TraceNewline, Tracer};
use crate::src::objects::elements_kind::IsRabGsabTypedArrayElementsKind;
use crate::src::objects::objects::object_conversion;
use crate::src::objects::property_details::{PropertyConstness, property_constness};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::ZoneVector;

impl RecomputeKnownNodeAspectsProcessor {
    pub unsafe fn OnContradiction(this: *mut Self) -> ProcessResult {
        let result: ReduceResult = if NodeBase::properties(Self::current_node(this)).can_eager_deopt() {
            // TODO(marja): Ideally, we would detect the empty type already when
            // MaglevGraphOptimizer processes the node and just insert an Abort here.
            // However, the current MaglevGraphOptimizer is incomplete, and sometimes
            // this is where empty types pop up the first time, thus we need to deopt
            // gracefully.
            MaglevReducer_a3e4::maglev_EmitUnconditionalDeopt_DeoptimizeReason_54354(
                &raw mut (*this).reducer_,
                deoptimize_reason::kWrongValue,
            )
        } else {
            // We should never produce an empty type here but still execute the
            // code we generate after. This can be reached from AssumeType and from
            // re-establishing recorded facts on loads and inlined-call-result
            // wrappers.
            rt::check!(NodeBase::opcode(Self::current_node(this)) == opcode::kAssumeType || NodeBase::opcode(Self::current_node(this)) == opcode::kAssumeMap || NodeBase::opcode(Self::current_node(this)) == opcode::kLoadTaggedField || NodeBase::opcode(Self::current_node(this)) == opcode::kStoreMap || NodeBase::opcode(Self::current_node(this)) == opcode::kReturnedValue || NodeBase::opcode(Self::current_node(this)) == opcode::kIdentity, V8_Fatal, c"current_node()->opcode() == Opcode::kAssumeType || current_node()->opcode() == Opcode::kAssumeMap || current_node()->opcode() == Opcode::kLoadTaggedField || current_node()->opcode() == Opcode::kStoreMap || current_node()->opcode() == Opcode::kReturnedValue || current_node()->opcode() == Opcode::kIdentity");
            MaglevReducer_a3e4::maglev_BuildAbort_AbortReason_344f1(
                &raw mut (*this).reducer_,
                abort_reason::kUnreachable,
            )
        };
        rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
        process_result::kTruncateBlock
    }

    pub unsafe fn RecordType(this: *mut Self, node: *mut ValueNode, type_: NodeType) -> ProcessResult {
        if KnownNodeAspects::EnsureType(
            Self::known_node_aspects(this),
            Self::broker(this),
            node,
            type_,
            std::ptr::null_mut::<NodeType>(),
        ) == ensure_type_result::kContradiction
        {
            return Self::OnContradiction(this);
        }
        process_result::kContinue
    }

    pub unsafe fn RecordMaps(
        this: *mut Self,
        object: *mut ValueNode,
        maps: *const ZoneCompactSet<MapRef>,
    ) -> ProcessResult {
        let mut merger = KnownMapsMerger::<ZoneCompactSet<MapRef>>::new(Self::broker(this), Self::zone(this), maps);
        KnownMapsMerger::<ZoneCompactSet<MapRef>>::maglev_IntersectWithKnownNodeAspects_ValueNode_ptr_KnownNodeAspects_ref_98794(&raw mut merger, object, Self::known_node_aspects(this));
        if (*KnownMapsMerger::<ZoneCompactSet<MapRef>>::intersect_set(&raw const merger)).is_empty() {
            return Self::OnContradiction(this);
        }
        if !KnownMapsMerger::<ZoneCompactSet<MapRef>>::UpdateKnownNodeAspects(
            &raw mut merger,
            object,
            Self::known_node_aspects(this),
        ) {
            return Self::OnContradiction(this);
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_AssumeMap_ptr(this: *mut Self, node: *mut AssumeMap) -> ProcessResult {
        Self::RecordMaps(this, AssumeMap::ObjectInput(node).node(), AssumeMap::maps(node))
    }
}

pub unsafe fn AssumedOrStaticInputType<NodeT: Copy>(node: *mut NodeT, default_type: NodeType) -> NodeType {
    default_type
}

pub unsafe fn AssumedOrStaticInputType_9f25(
    node: *mut TruncateCheckedNumberOrOddballToInt32,
    default_type: NodeType,
) -> NodeType {
    TruncateCheckedNumberOrOddballToInt32::assumed_input_type(node)
}

impl RecomputeKnownNodeAspectsProcessor {
    pub unsafe fn ProcessNode_CheckedSmiTagInt32_ptr(this: *mut Self, node: *mut CheckedSmiTagInt32) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_tagged(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType::<CheckedSmiTagInt32>(node, node_type::kSmi));
        if NodeInfo::type_(info) == node_type::kNone {
            let result = MaglevReducer_a3e4::maglev_EmitUnconditionalDeopt_DeoptimizeReason_54354(
                &raw mut (*this).reducer_,
                deoptimize_reason::kWrongValue,
            );
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedHoleyFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::int32(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_int32(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType::<CheckedHoleyFloat64ToInt32>(node, node_type::kNumber));
        if NodeInfo::type_(info) == node_type::kNone {
            let result = MaglevReducer_a3e4::maglev_EmitUnconditionalDeopt_DeoptimizeReason_54354(
                &raw mut (*this).reducer_,
                deoptimize_reason::kWrongValue,
            );
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_ChangeInt32ToHoleyFloat64_ptr(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::holey_float64(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_holey_float64(
                NodeInfo::alternative(info),
                &raw mut (*node).base.base.base.base,
            );
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType::<ChangeInt32ToHoleyFloat64>(node, node_type::kNumber));
        if NodeInfo::type_(info) == node_type::kNone {
            rt::check!(NodeTMixin_7de0::opcode::<{ NodeBase::opcode_of_ChangeInt32ToHoleyFloat64 }>(&raw const (*node).base.base) == opcode::kChangeInt32ToFloat64 || NodeTMixin_7de0::opcode::<{ NodeBase::opcode_of_ChangeInt32ToHoleyFloat64 }>(&raw const (*node).base.base) == opcode::kChangeInt32ToHoleyFloat64, V8_Fatal, c"node->opcode() == Opcode::kChangeInt32ToFloat64 || node->opcode() == Opcode::kChangeInt32ToHoleyFloat64");
            let result = MaglevReducer_a3e4::maglev_BuildAbort_AbortReason_344f1(
                &raw mut (*this).reducer_,
                abort_reason::kUnreachable,
            );
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedNumberToFloat64_ptr(
        this: *mut Self,
        node: *mut CheckedNumberToFloat64,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::float64(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_float64(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType::<CheckedNumberToFloat64>(node, node_type::kNumber));
        if NodeInfo::type_(info) == node_type::kNone {
            let result = MaglevReducer_a3e4::maglev_EmitUnconditionalDeopt_DeoptimizeReason_54354(
                &raw mut (*this).reducer_,
                deoptimize_reason::kWrongValue,
            );
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedSmiTagFloat64_ptr(
        this: *mut Self,
        node: *mut CheckedSmiTagFloat64,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_tagged(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType::<CheckedSmiTagFloat64>(node, node_type::kSmi));
        if NodeInfo::type_(info) == node_type::kNone {
            let result = MaglevReducer_a3e4::maglev_EmitUnconditionalDeopt_DeoptimizeReason_54354(
                &raw mut (*this).reducer_,
                deoptimize_reason::kWrongValue,
            );
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedUint32ToInt32_ptr(
        this: *mut Self,
        node: *mut CheckedUint32ToInt32,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::int32(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_int32(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType::<CheckedUint32ToInt32>(node, node_type::kNumber));
        if NodeInfo::type_(info) == node_type::kNone {
            let result = MaglevReducer_a3e4::maglev_EmitUnconditionalDeopt_DeoptimizeReason_54354(
                &raw mut (*this).reducer_,
                deoptimize_reason::kWrongValue,
            );
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedNumberToInt32_ptr(
        this: *mut Self,
        node: *mut CheckedNumberToInt32,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::int32(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_int32(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType::<CheckedNumberToInt32>(node, node_type::kNumber));
        if NodeInfo::type_(info) == node_type::kNone {
            let result = MaglevReducer_a3e4::maglev_EmitUnconditionalDeopt_DeoptimizeReason_54354(
                &raw mut (*this).reducer_,
                deoptimize_reason::kWrongValue,
            );
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedSmiTagIntPtr_ptr(
        this: *mut Self,
        node: *mut CheckedSmiTagIntPtr,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_tagged(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType::<CheckedSmiTagIntPtr>(node, node_type::kSmi));
        if NodeInfo::type_(info) == node_type::kNone {
            let result = MaglevReducer_a3e4::maglev_EmitUnconditionalDeopt_DeoptimizeReason_54354(
                &raw mut (*this).reducer_,
                deoptimize_reason::kWrongValue,
            );
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedIntPtrToInt32_ptr(
        this: *mut Self,
        node: *mut CheckedIntPtrToInt32,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::int32(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_int32(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType::<CheckedIntPtrToInt32>(node, node_type::kNumber));
        if NodeInfo::type_(info) == node_type::kNone {
            let result = MaglevReducer_a3e4::maglev_EmitUnconditionalDeopt_DeoptimizeReason_54354(
                &raw mut (*this).reducer_,
                deoptimize_reason::kWrongValue,
            );
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut CheckedFloat64ToInt32,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::int32(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_int32(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType::<CheckedFloat64ToInt32>(node, node_type::kNumber));
        if NodeInfo::type_(info) == node_type::kNone {
            let result = MaglevReducer_a3e4::maglev_EmitUnconditionalDeopt_DeoptimizeReason_54354(
                &raw mut (*this).reducer_,
                deoptimize_reason::kWrongValue,
            );
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedSmiTagUint32_ptr(
        this: *mut Self,
        node: *mut CheckedSmiTagUint32,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_tagged(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType::<CheckedSmiTagUint32>(node, node_type::kSmi));
        if NodeInfo::type_(info) == node_type::kNone {
            let result = MaglevReducer_a3e4::maglev_EmitUnconditionalDeopt_DeoptimizeReason_54354(
                &raw mut (*this).reducer_,
                deoptimize_reason::kWrongValue,
            );
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedSmiUntag_ptr(this: *mut Self, node: *mut CheckedSmiUntag) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::int32(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_int32(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType::<CheckedSmiUntag>(node, node_type::kSmi));
        if NodeInfo::type_(info) == node_type::kNone {
            let result = MaglevReducer_a3e4::maglev_EmitUnconditionalDeopt_DeoptimizeReason_54354(
                &raw mut (*this).reducer_,
                deoptimize_reason::kWrongValue,
            );
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_TruncateCheckedNumberOrOddballToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateCheckedNumberOrOddballToInt32,
    ) -> ProcessResult {
        let info = Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base, 0));
        if NodeInfo_AlternativeNodes::truncated_int32_to_number(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_truncated_int32_to_number(
                NodeInfo::alternative(info),
                node as *mut ValueNode,
            );
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType_9f25(node, node_type::kNumberOrOddball));
        if NodeInfo::type_(info) == node_type::kNone {
            let result = MaglevReducer_a3e4::maglev_EmitUnconditionalDeopt_DeoptimizeReason_54354(
                &raw mut (*this).reducer_,
                deoptimize_reason::kWrongValue,
            );
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedHoleyFloat64ToFloat64_ptr(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::float64(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_float64(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(
            info,
            AssumedOrStaticInputType::<CheckedHoleyFloat64ToFloat64>(node, node_type::kNumber),
        );
        if NodeInfo::type_(info) == node_type::kNone {
            let result = MaglevReducer_a3e4::maglev_EmitUnconditionalDeopt_DeoptimizeReason_54354(
                &raw mut (*this).reducer_,
                deoptimize_reason::kWrongValue,
            );
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_ChangeInt32ToFloat64_ptr(
        this: *mut Self,
        node: *mut ChangeInt32ToFloat64,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::float64(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_float64(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        NodeInfo::IntersectType(info, AssumedOrStaticInputType::<ChangeInt32ToFloat64>(node, node_type::kNumber));
        if NodeInfo::type_(info) == node_type::kNone {
            rt::check!(NodeTMixin_1007::opcode::<{ NodeBase::opcode_of_ChangeInt32ToFloat64 }>(&raw const (*node).base.base) == opcode::kChangeInt32ToFloat64 || NodeTMixin_1007::opcode::<{ NodeBase::opcode_of_ChangeInt32ToFloat64 }>(&raw const (*node).base.base) == opcode::kChangeInt32ToHoleyFloat64, V8_Fatal, c"node->opcode() == Opcode::kChangeInt32ToFloat64 || node->opcode() == Opcode::kChangeInt32ToHoleyFloat64");
            let result = MaglevReducer_a3e4::maglev_BuildAbort_AbortReason_344f1(
                &raw mut (*this).reducer_,
                abort_reason::kUnreachable,
            );
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_CheckedNumberOrOddballToFloat64_ptr(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
    ) -> ProcessResult {
        let info = Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base, 0));
        NodeInfo::IntersectType(info, CheckedNumberOrOddballToFloat64::assumed_input_type(node));
        if NodeInfo_AlternativeNodes::float64(NodeInfo::alternative(info)).is_null()
            && NodeTypeIs(NodeInfo::type_(info), node_type::kNumber, node_type_is_variant::kAllowNone)
        {
            NodeInfo_AlternativeNodes::set_float64(NodeInfo::alternative(info), node as *mut ValueNode);
        }
        if NodeInfo::type_(info) == node_type::kNone {
            let result = MaglevReducer_a3e4::maglev_EmitUnconditionalDeopt_DeoptimizeReason_54354(
                &raw mut (*this).reducer_,
                deoptimize_reason::kWrongValue,
            );
            rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
            return process_result::kTruncateBlock;
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_UnsafeNumberOrOddballToFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
    ) -> ProcessResult {
        let info = Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base, 0));
        if NodeInfo_AlternativeNodes::float64(NodeInfo::alternative(info)).is_null()
            && NodeTypeIs(NodeInfo::type_(info), node_type::kNumber, node_type_is_variant::kAllowNone)
        {
            NodeInfo_AlternativeNodes::set_float64(NodeInfo::alternative(info), node as *mut ValueNode);
        }
        process_result::kContinue
    }

    pub unsafe fn ProcessNode_UnsafeHoleyFloat64ToFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::float64(NodeInfo::alternative(info)).is_null()
            && NodeTypeIs(NodeInfo::type_(info), node_type::kNumber, node_type_is_variant::kAllowNone)
        {
            NodeInfo_AlternativeNodes::set_float64(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }
}

/// Recomputes the Known Node Aspects (KNA) for the entire graph. KNA tracks
/// information about nodes that can be used for optimizations, such as
/// eliminating redundant checks or loads.
///
/// It performs a forward data-flow analysis over the graph. Starting with
/// empty KNA, it iterates through nodes in each basic block. When it
/// encounters a node with potential side effects (e.g., writing to an array or
/// field), it updates the KNA to reflect that some previously known information
/// may no longer be valid. This updated information is then merged into
/// successor basic blocks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecomputeKnownNodeAspectsProcessor {
    pub graph_: *mut Graph,
    pub known_node_aspects_: __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter>,
    pub tracker_: *mut ReachableExceptionHandlerTracker,
    pub tracer_: Tracer,
    pub reducer_: MaglevReducer_a3e4,
    pub current_node_: *mut NodeBase,
}

impl rt::Destroy for RecomputeKnownNodeAspectsProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecomputeKnownNodeAspectsProcessor) { RecomputeKnownNodeAspectsProcessor::dtor(this) }
}

impl RecomputeKnownNodeAspectsProcessor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MaglevReducer_a3e4::dtor(&raw mut (*this).reducer_);
        Tracer::dtor(&raw mut (*this).tracer_);
        __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::__Cr_dtor_4000d(
            &raw mut (*this).known_node_aspects_,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *mut Graph, tracker: *mut ReachableExceptionHandlerTracker) {
        (*this).graph_ = graph;
        (*this).known_node_aspects_ =
            __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::new_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >());
        (*this).tracker_ = tracker;
        Tracer::ctor_MaglevCompilationInfo_ptr(&raw mut (*this).tracer_, Graph::compilation_info(graph));
        MaglevReducer_a3e4::ctor(&raw mut (*this).reducer_, this, graph, std::ptr::null_mut::<MaglevCompilationUnit>());
        (*this).current_node_ = std::ptr::null_mut::<NodeBase>();
    }

    #[inline]
    pub unsafe fn PreProcessGraph(this: *mut Self, graph: *mut Graph) {
        __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(&raw mut (*this).known_node_aspects_, &mut rt::scoped(KnownNodeAspects::New(Graph::kna_pool(graph))).0);
        let range_1 = Graph::blocks(graph);
        for block in
            rt::values(ZoneVector::<*mut BasicBlock>::begin(range_1), ZoneVector::<*mut BasicBlock>::end(range_1))
        {
            if BasicBlock::has_state(block) {
                MergePointInterpreterFrameState::ClearKnownNodeAspects(BasicBlock::state(block));
            }
        }
    }

    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn current_node(this: *const Self) -> *mut NodeBase { (*this).current_node_ }

    #[inline]
    pub unsafe fn CanEagerDeopt(this: *const Self) -> bool {
        NodeBase::properties(Self::current_node(this)).has_eager_deopt_info()
    }

    #[inline]
    pub unsafe fn GetDeoptFrameForEagerDeopt(this: *mut Self) -> *mut DeoptFrame {
        rt::check!(Self::CanEagerDeopt(this), V8_Fatal, c"CanEagerDeopt()");
        DeoptInfo::top_frame(NodeBase::eager_deopt_info(Self::current_node(this)) as *mut DeoptInfo)
    }

    #[inline]
    pub unsafe fn SkipEdgeSplits(mut block: *mut BasicBlock) -> *mut BasicBlock {
        while BasicBlock::is_edge_split_block(block) {
            block = UnconditionalControlNode::target(NodeBase::Cast::<Jump>(
                BasicBlock::control_node(block) as *mut NodeBase
            ) as *const UnconditionalControlNode);
        }
        block
    }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        // TODO(victorgomes): Clean up set_current_block usage; now both
        // MaglevGraphOptimizer and RecomputeKnownNodeAspectsProcessor set it.
        MaglevReducer_a3e4::set_current_block(&raw mut (*this).reducer_, block);
        let mut is_fallthrough = false;
        if BasicBlock::is_loop(block) && MergePointInterpreterFrameState::is_resumable_loop(BasicBlock::state(block)) {
            // TODO(victorgomes): Ideally, we should use the loop backedge KNA cache
            // for all loops.
            MergePointInterpreterFrameState::ClearKnownNodeAspects(BasicBlock::state(block));
            __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(&raw mut (*this).known_node_aspects_, &mut rt::scoped(KnownNodeAspects::New(Graph::kna_pool((*this).graph_))).0);
        } else if BasicBlock::is_loop(block) {
            __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(&raw mut (*this).known_node_aspects_, &mut rt::scoped(MergePointInterpreterFrameState::TakeKnownNodeAspects(BasicBlock::state(block))).0);
            let backedge_known_node_aspects = LoopMergePointInterpreterFrameState::backedge_known_node_aspects(
                MergePointInterpreterFrameState::AsLoopHeader(BasicBlock::state(block)),
            );
            // Merge saved backedge KNA to the forward one.
            if Self::is_tracing(this) {
                {
                    rt::temp!(t_1, TraceLogger);
                    TraceLogger::ctor(t_1.p(), &raw const (*this).tracer_);
                    TraceLogger::op_shl_KnownNodeAspects(
                        TraceLogger::op_shl_TraceNewline_ref(
                            TraceLogger::op_shl_i8_array_ref::<17>(
                                TraceLogger::op_shl_TraceNewline_ref(
                                    TraceLogger::op_shl_KnownNodeAspects(
                                        TraceLogger::op_shl_TraceNewline_ref(
                                            TraceLogger::op_shl_i8_array_ref::<16>(
                                                TraceLogger::op_shl_TraceNewline_ref(
                                                    TraceLogger::op_shl_i8_array_ref::<2>(
                                                        TraceLogger::op_shl_u32(
                                                            TraceLogger::op_shl_i8_array_ref::<29>(
                                                                t_1.live(),
                                                                c"Merging KNA at loop header B".as_ptr()
                                                                    as *const [i8; 29],
                                                            ),
                                                            BasicBlock::id(block),
                                                        ),
                                                        c":".as_ptr() as *const [i8; 2],
                                                    ),
                                                    TraceNewline { _empty: 0 },
                                                ),
                                                c"## Forward KNA:".as_ptr() as *const [i8; 16],
                                            ),
                                            TraceNewline { _empty: 0 },
                                        ),
                                        (*this).known_node_aspects_.op_deref(),
                                    ),
                                    TraceNewline { _empty: 0 },
                                ),
                                c"## Backward KNA:".as_ptr() as *const [i8; 17],
                            ),
                            TraceNewline { _empty: 0 },
                        ),
                        backedge_known_node_aspects,
                    );
                }
            }
            KnownNodeAspects::UnwrapIdentitiesAndPhisInKeys(backedge_known_node_aspects);
            KnownNodeAspects::MergeForLoop(
                (*this).known_node_aspects_.op_arrow(),
                backedge_known_node_aspects,
                Self::zone(this),
                LoopMergePointInterpreterFrameState::loop_effects(MergePointInterpreterFrameState::AsLoopHeader(
                    BasicBlock::state(block),
                )),
                LoopMergePointInterpreterFrameState::loop_has_effects(MergePointInterpreterFrameState::AsLoopHeader(
                    BasicBlock::state(block),
                )),
            );
        } else if BasicBlock::has_state(block) {
            __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(&raw mut (*this).known_node_aspects_, &mut rt::scoped(MergePointInterpreterFrameState::TakeKnownNodeAspects(BasicBlock::state(block))).0);
        } else if BasicBlock::is_edge_split_block(block) {
            // Clone the next available KNA.
            __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(&raw mut (*this).known_node_aspects_, &mut rt::scoped(MergePointInterpreterFrameState::CloneKnownNodeAspects(BasicBlock::state(Self::SkipEdgeSplits(block)))).0);
        } else {
            is_fallthrough = true;
        }
        if BasicBlock::is_exception_handler_block(block) {
            KnownNodeAspects::ClearAvailableExpressions((*this).known_node_aspects_.op_arrow());
            KnownNodeAspects::ClearTaggedKeyedProperties((*this).known_node_aspects_.op_arrow());
        }
        // We might now have more accurate types for phi inputs; recompute the phi
        // types based on them.
        Self::RecomputePhiTypes(this, block);
        if !is_fallthrough {
            if Self::is_tracing(this) {
                {
                    rt::temp!(t_3, TraceLogger);
                    TraceLogger::ctor(t_3.p(), &raw const (*this).tracer_);
                    TraceLogger::op_shl_KnownNodeAspects(
                        TraceLogger::op_shl_TraceNewline_ref(
                            TraceLogger::op_shl_i8_array_ref::<2>(
                                TraceLogger::op_shl_u32(
                                    TraceLogger::op_shl_i8_array_ref::<24>(
                                        t_3.live(),
                                        c"KNA at entry of block B".as_ptr() as *const [i8; 24],
                                    ),
                                    BasicBlock::id(block),
                                ),
                                c":".as_ptr() as *const [i8; 2],
                            ),
                            TraceNewline { _empty: 0 },
                        ),
                        (*this).known_node_aspects_.op_deref(),
                    );
                }
            }
        }
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn RecomputePhiTypes(this: *mut Self, block: *mut BasicBlock) {
        if !BasicBlock::has_state(block) {
            return;
        }
        if BasicBlock::is_exception_handler_block(block) {
            return;
        }
        if !BasicBlock::has_phi(block) {
            return;
        }
        // Loop-header phis can use other phis of the same block
        // as input, so we iterate until we reach a fixpoint.
        let mut changed = false;
        loop {
            changed = false;
            let range_1 = MergePointInterpreterFrameState::phis(BasicBlock::state(block));
            let mut begin_1 = <ThreadedListBase<Phi>>::base_begin_1acd5(range_1);
            let end_1 = <ThreadedListBase<Phi>>::end(range_1);
            while !begin_1.op_eq(end_1) {
                let phi = *<ThreadedListBase_Iterator_<Phi>>::op_deref(&raw mut begin_1);
                let mut new_type = node_type::kNone;
                let mut i: i32 = 0;
                while i < NodeBase::input_count(&raw const (*phi).base.base) {
                    let input = ValueNode::UnwrapIdentities(NodeBase::input_node(&raw mut (*phi).base.base, i));
                    let input_type = KnownNodeAspects::GetTypeUnchecked(
                        (*this).known_node_aspects_.op_arrow(),
                        Self::broker(this),
                        input,
                    );
                    new_type = UnionType(new_type, input_type);
                    i = i.wrapping_add(1);
                }
                let info = KnownNodeAspects::GetOrCreateInfoFor(
                    (*this).known_node_aspects_.op_arrow(),
                    Self::broker(this),
                    phi as *mut ValueNode,
                );
                let old_type = NodeInfo::type_(info);
                NodeInfo::IntersectType(info, new_type);
                changed |= NodeInfo::type_(info) != old_type;
                Phi::set_type(phi, NodeInfo::type_(info));
                <ThreadedListBase_Iterator_<Phi>>::base_op_inc_d23b0(&raw mut begin_1);
            }
            if !(changed && BasicBlock::is_loop(block)) {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn ProcessThrowingNode(this: *mut Self, node: *mut NodeBase, mark_handler_reachable: bool) {
        let info = NodeBase::exception_handler_info(node);
        if ExceptionHandlerInfo::HasExceptionHandler(info) && !ExceptionHandlerInfo::ShouldLazyDeopt(info) {
            let exception_handler = ExceptionHandlerInfo::catch_block(info);
            if mark_handler_reachable {
                ReachableExceptionHandlerTracker::MarkReachable((*this).tracker_, exception_handler);
            }
            // Temporarily clear the cached constant value before merging into the
            // exception handler so that the catch block does not cache this load. On
            // the exception path, the value is guaranteed to be the_hole, and the
            // catch block may resume a generator that initializes the variable.
            // Restore the cached value afterward for the non-throwing fallthrough
            // path where the value is known not to be the_hole.
            // TODO(verwaest): Look into making loaded_context_constants_ monotonic,
            // e.g. by folding the hole check into the context load rather than
            // temporarily clearing the cached constant here.
            let mut cached_load: *mut LoadContextSlotNoCells = std::ptr::null_mut::<LoadContextSlotNoCells>();
            let throw_if_hole = NodeBase::TryCast::<
                ThrowReferenceErrorIfTdzHole,
                { NodeBase::opcode_of_ThrowReferenceErrorIfTdzHole },
            >(node);
            if !throw_if_hole.is_null() {
                let value = ThrowReferenceErrorIfTdzHole::ValueInput(throw_if_hole).node();
                let load = NodeBase::TryCast::<LoadContextSlotNoCells, { NodeBase::opcode_of_LoadContextSlotNoCells }>(
                    &raw mut (*value).base.base,
                );
                if !load.is_null() && LoadContextSlotNoCells::maybe_assigned(load) == kNotAssigned {
                    let slot = KnownNodeAspects::GetContextCachedValue(
                        Self::known_node_aspects(this),
                        NodeBase::input(&raw mut (*load).base.base, 0).node(),
                        LoadContextSlotNoCells::offset(load),
                        kNotAssigned,
                    );
                    if *slot == value {
                        cached_load = load;
                        *slot = std::ptr::null_mut::<ValueNode>();
                    }
                }
            }
            Self::Merge(this, exception_handler);
            if !cached_load.is_null() {
                *KnownNodeAspects::GetContextCachedValue(
                    Self::known_node_aspects(this),
                    NodeBase::input(&raw mut (*cached_load).base.base, 0).node(),
                    LoadContextSlotNoCells::offset(cached_load),
                    kNotAssigned,
                ) = cached_load as *mut ValueNode;
            }
        }
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_213_5a383<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<NodeT>(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_213_f466f<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::ProcessThrowingNode(this, node as *mut NodeBase, true);
        Self::maglev_MarkPossibleSideEffect_T_325_def07::<NodeT>(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_213_2c179<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::ProcessThrowingNode(this, node as *mut NodeBase, true);
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<NodeT>(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_213_3c1ef<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_def07::<NodeT>(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_213_a8c85<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_5e49b::<NodeT>(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_213_4999f<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_b9e35::<NodeT>(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn maglev_MarkPossibleSideEffect_T_325_cd72d<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        KnownNodeAspects::maglev_MarkPossibleSideEffect_T_JSHeapBroker_ptr_bool_834_2f281::<NodeT>(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn maglev_MarkPossibleSideEffect_T_325_def07<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        KnownNodeAspects::maglev_MarkPossibleSideEffect_T_JSHeapBroker_ptr_bool_834_5aae9::<NodeT>(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn maglev_MarkPossibleSideEffect_T_325_5e49b<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        KnownNodeAspects::maglev_MarkPossibleSideEffect_T_JSHeapBroker_ptr_bool_834_40737::<NodeT>(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn maglev_MarkPossibleSideEffect_T_325_b9e35<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        KnownNodeAspects::maglev_MarkPossibleSideEffect_T_JSHeapBroker_ptr_bool_834_46983::<NodeT>(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn Process_AssumeMap(
        this: *mut Self,
        node: *mut AssumeMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<AssumeMap>(this, node);
        Self::ProcessNode_AssumeMap_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_AssumeType(
        this: *mut Self,
        node: *mut AssumeType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<AssumeType>(this, node);
        Self::ProcessNode_AssumeType_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CallBuiltin(
        this: *mut Self,
        node: *mut CallBuiltin,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::ProcessThrowingNode(this, node as *mut NodeBase, true);
        Self::MarkPossibleSideEffect_CallBuiltin(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<ChangeInt32ToFloat64>(this, node);
        Self::ProcessNode_ChangeInt32ToFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<ChangeInt32ToHoleyFloat64>(this, node);
        Self::ProcessNode_ChangeInt32ToHoleyFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_ChangeIntPtrToFloat64(
        this: *mut Self,
        node: *mut ChangeIntPtrToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<ChangeIntPtrToFloat64>(this, node);
        Self::ProcessNode_ChangeIntPtrToFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_1638(
        this: *mut Self,
        node: *mut CheckHoleyFloat64NotHoleOrUndefined,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckHoleyFloat64NotHoleOrUndefined>(this, node);
        Self::ProcessNode_CheckHoleyFloat64NotHoleOrUndefined_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckInt32IsSmi(
        this: *mut Self,
        node: *mut CheckInt32IsSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckInt32IsSmi>(this, node);
        Self::ProcessNode_CheckInt32IsSmi_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckMaps(
        this: *mut Self,
        node: *mut CheckMaps,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckMaps>(this, node);
        Self::ProcessNode_CheckMaps_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigration(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::MarkPossibleSideEffect_CheckMapsWithMigration(this, node);
        Self::ProcessNode_CheckMapsWithMigration_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigrationAndDeopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::MarkPossibleSideEffect_CheckMapsWithMigrationAndDeopt(this, node);
        Self::ProcessNode_CheckMapsWithMigrationAndDeopt_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckNumber(
        this: *mut Self,
        node: *mut CheckNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckNumber>(this, node);
        Self::ProcessNode_CheckNumber_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckSmi(
        this: *mut Self,
        node: *mut CheckSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckSmi>(this, node);
        Self::ProcessNode_CheckSmi_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckString(
        this: *mut Self,
        node: *mut CheckString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckString>(this, node);
        Self::ProcessNode_CheckString_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrOddball(
        this: *mut Self,
        node: *mut CheckStringOrOddball,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckStringOrOddball>(this, node);
        Self::ProcessNode_CheckStringOrOddball_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrStringWrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckStringOrStringWrapper>(this, node);
        Self::ProcessNode_CheckStringOrStringWrapper_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckSymbol(
        this: *mut Self,
        node: *mut CheckSymbol,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckSymbol>(this, node);
        Self::ProcessNode_CheckSymbol_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckedFloat64ToInt32>(this, node);
        Self::ProcessNode_CheckedFloat64ToInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckedHoleyFloat64ToFloat64>(this, node);
        Self::ProcessNode_CheckedHoleyFloat64ToFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckedHoleyFloat64ToInt32>(this, node);
        Self::ProcessNode_CheckedHoleyFloat64ToInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToInt32(
        this: *mut Self,
        node: *mut CheckedIntPtrToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckedIntPtrToInt32>(this, node);
        Self::ProcessNode_CheckedIntPtrToInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckedNumberOrOddballToFloat64>(this, node);
        Self::ProcessNode_CheckedNumberOrOddballToFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckedNumberToFloat64>(this, node);
        Self::ProcessNode_CheckedNumberToFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToInt32(
        this: *mut Self,
        node: *mut CheckedNumberToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckedNumberToInt32>(this, node);
        Self::ProcessNode_CheckedNumberToInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckedSmiTagFloat64>(this, node);
        Self::ProcessNode_CheckedSmiTagFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagInt32(
        this: *mut Self,
        node: *mut CheckedSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckedSmiTagInt32>(this, node);
        Self::ProcessNode_CheckedSmiTagInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagIntPtr(
        this: *mut Self,
        node: *mut CheckedSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckedSmiTagIntPtr>(this, node);
        Self::ProcessNode_CheckedSmiTagIntPtr_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagUint32(
        this: *mut Self,
        node: *mut CheckedSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckedSmiTagUint32>(this, node);
        Self::ProcessNode_CheckedSmiTagUint32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiUntag(
        this: *mut Self,
        node: *mut CheckedSmiUntag,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckedSmiUntag>(this, node);
        Self::ProcessNode_CheckedSmiUntag_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_CheckedUint32ToInt32(
        this: *mut Self,
        node: *mut CheckedUint32ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<CheckedUint32ToInt32>(this, node);
        Self::ProcessNode_CheckedUint32ToInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_EnsureWritableFastElements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::MarkPossibleSideEffect_EnsureWritableFastElements(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlot(
        this: *mut Self,
        node: *mut LoadContextSlot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<LoadContextSlot>(this, node);
        Self::ProcessNode_LoadContextSlot_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlotNoCells(
        this: *mut Self,
        node: *mut LoadContextSlotNoCells,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<LoadContextSlotNoCells>(this, node);
        Self::ProcessNode_LoadContextSlotNoCells_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewByteLength(
        this: *mut Self,
        node: *mut LoadDataViewByteLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<LoadDataViewByteLength>(this, node);
        Self::ProcessNode_LoadDataViewByteLength_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewDataPointer(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<LoadDataViewDataPointer>(this, node);
        Self::ProcessNode_LoadDataViewDataPointer_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_LoadFixedArrayElement(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<LoadFixedArrayElement>(this, node);
        Self::ProcessNode_LoadFixedArrayElement_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedField(
        this: *mut Self,
        node: *mut LoadTaggedField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<LoadTaggedField>(this, node);
        Self::ProcessNode_LoadTaggedField_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_LoadTypedArrayLength(
        this: *mut Self,
        node: *mut LoadTypedArrayLength,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<LoadTypedArrayLength>(this, node);
        Self::ProcessNode_LoadTypedArrayLength_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_MaybeGrowFastElements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::MarkPossibleSideEffect_MaybeGrowFastElements(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_MigrateMapIfNeeded(
        this: *mut Self,
        node: *mut MigrateMapIfNeeded,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::MarkPossibleSideEffect_MigrateMapIfNeeded(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_StoreContextSlotWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_5e49b::<StoreContextSlotWithWriteBarrier>(this, node);
        Self::ProcessNode_StoreContextSlotWithWriteBarrier_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64ContextCell(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_5e49b::<StoreFloat64ContextCell>(this, node);
        Self::ProcessNode_StoreFloat64ContextCell_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_StoreInt32ContextCell(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_5e49b::<StoreInt32ContextCell>(this, node);
        Self::ProcessNode_StoreInt32ContextCell_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_StoreMap(
        this: *mut Self,
        node: *mut StoreMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::MarkPossibleSideEffect_StoreMap(this, node);
        Self::ProcessNode_StoreMap_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_StoreSmiContextCell(
        this: *mut Self,
        node: *mut StoreSmiContextCell,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_5e49b::<StoreSmiContextCell>(this, node);
        Self::ProcessNode_StoreSmiContextCell_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldNoWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_5e49b::<StoreTaggedFieldNoWriteBarrier>(this, node);
        Self::ProcessNode_StoreTaggedFieldNoWriteBarrier_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_5e49b::<StoreTaggedFieldWithWriteBarrier>(this, node);
        Self::ProcessNode_StoreTaggedFieldWithWriteBarrier_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKind(
        this: *mut Self,
        node: *mut TransitionElementsKind,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::MarkPossibleSideEffect_TransitionElementsKind(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKindOrCheckMap(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::MarkPossibleSideEffect_TransitionElementsKindOrCheckMap(this, node);
        Self::ProcessNode(this, node as *mut Node)
    }

    #[inline]
    pub unsafe fn Process_4428(
        this: *mut Self,
        node: *mut TruncateCheckedNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<TruncateCheckedNumberOrOddballToInt32>(this, node);
        Self::ProcessNode_TruncateCheckedNumberOrOddballToInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_697a(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberOrOddballToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<TruncateUnsafeNumberOrOddballToInt32>(this, node);
        Self::ProcessNode_TruncateUnsafeNumberOrOddballToInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToInt32(
        this: *mut Self,
        node: *mut UnsafeFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<UnsafeFloat64ToInt32>(this, node);
        Self::ProcessNode_UnsafeFloat64ToInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<UnsafeHoleyFloat64ToFloat64>(this, node);
        Self::ProcessNode_UnsafeHoleyFloat64ToFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<UnsafeHoleyFloat64ToInt32>(this, node);
        Self::ProcessNode_UnsafeHoleyFloat64ToInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<UnsafeNumberOrOddballToFloat64>(this, node);
        Self::ProcessNode_UnsafeNumberOrOddballToFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberToFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<UnsafeNumberToFloat64>(this, node);
        Self::ProcessNode_UnsafeNumberToFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<UnsafeSmiTagFloat64>(this, node);
        Self::ProcessNode_UnsafeSmiTagFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<UnsafeSmiTagHoleyFloat64>(this, node);
        Self::ProcessNode_UnsafeSmiTagHoleyFloat64_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagInt32(
        this: *mut Self,
        node: *mut UnsafeSmiTagInt32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<UnsafeSmiTagInt32>(this, node);
        Self::ProcessNode_UnsafeSmiTagInt32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagIntPtr(
        this: *mut Self,
        node: *mut UnsafeSmiTagIntPtr,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<UnsafeSmiTagIntPtr>(this, node);
        Self::ProcessNode_UnsafeSmiTagIntPtr_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagUint32(
        this: *mut Self,
        node: *mut UnsafeSmiTagUint32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<UnsafeSmiTagUint32>(this, node);
        Self::ProcessNode_UnsafeSmiTagUint32_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiUntag(
        this: *mut Self,
        node: *mut UnsafeSmiUntag,
        state: *const ProcessingState,
    ) -> ProcessResult {
        (*this).current_node_ = node as *mut NodeBase;
        Self::maglev_MarkPossibleSideEffect_T_325_cd72d::<UnsafeSmiUntag>(this, node);
        Self::ProcessNode_UnsafeSmiUntag_ptr(this, node)
    }

    #[inline]
    pub unsafe fn Process_Switch_ptr(
        this: *mut Self,
        node: *mut Switch,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let mut i: i32 = 0;
        while i < Switch::size(node) {
            Self::Merge(this, BasicBlockRef::block_ptr(Switch::targets(node).offset(i as isize)));
            i = i.wrapping_add(1);
        }
        if Switch::has_fallthrough(node) {
            Self::Merge(this, Switch::fallthrough(node));
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchControlNode_ptr(
        this: *mut Self,
        node: *mut BranchControlNode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::Merge(this, BranchControlNode::if_true(node));
        Self::Merge(this, BranchControlNode::if_false(node));
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process(this: *mut Self, node: *mut Jump, state: *const ProcessingState) -> ProcessResult {
        Self::MergeFromDeadSource(this, UnconditionalControlNode::target(&raw const (*node).base.base.base.base));
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckpointedJump_ptr(
        this: *mut Self,
        node: *mut CheckpointedJump,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::MergeFromDeadSource(this, UnconditionalControlNode::target(&raw const (*node).base.base.base.base));
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_JumpLoop_ptr(
        this: *mut Self,
        node: *mut JumpLoop,
        state: *const ProcessingState,
    ) -> ProcessResult {
        __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::__Cr_op_assign_mutrtcvoid_da811(
            &raw mut (*this).known_node_aspects_,
            std::ptr::null_mut::<rt::c_void>(),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Throw_ptr(this: *mut Self, node: *mut Throw, state: *const ProcessingState) -> ProcessResult {
        Self::ProcessThrowingNode(this, &raw mut (*node).base.base.base.base.base.base, true);
        __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::__Cr_op_assign_mutrtcvoid_da811(
            &raw mut (*this).known_node_aspects_,
            std::ptr::null_mut::<rt::c_void>(),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TerminalControlNode_ptr(
        this: *mut Self,
        node: *mut TerminalControlNode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::__Cr_op_assign_mutrtcvoid_da811(
            &raw mut (*this).known_node_aspects_,
            std::ptr::null_mut::<rt::c_void>(),
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn known_node_aspects(this: *mut Self) -> *mut KnownNodeAspects {
        (*this).known_node_aspects_.op_deref()
    }

    /// Move or replace the active KNA pointer. Used by
    /// Subgraph<MaglevGraphOptimizer> to maintain a per-branch KNA snapshot during
    /// off-graph subgraph construction.
    #[inline]
    pub unsafe fn TakeKnownNodeAspects(
        this: *mut Self,
    ) -> __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter> {
        __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::new(&raw mut (*this).known_node_aspects_)
    }

    #[inline]
    pub unsafe fn set_known_node_aspects(
        this: *mut Self,
        mut known_node_aspects: __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter>,
    ) {
        let _known_node_aspects = rt::guard(&raw mut known_node_aspects);
        __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::op_assign_unique_ptr_KnownNodeAspects_Deleter_ref(&raw mut (*this).known_node_aspects_, &raw mut known_node_aspects);
    }

    #[inline]
    pub unsafe fn is_tracing(this: *const Self) -> bool {
        (*v8_flags.p()).trace_maglev_kna_processor.to_bool()
            && MaglevCompilationInfo::is_tracing_enabled(Graph::compilation_info((*this).graph_))
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { Graph::zone((*this).graph_) }

    #[inline]
    pub unsafe fn broker(this: *mut Self) -> *mut JSHeapBroker { Graph::broker((*this).graph_) }

    #[inline]
    pub unsafe fn GetOrCreateInfoFor(this: *mut Self, node: *mut ValueNode) -> *mut NodeInfo {
        KnownNodeAspects::GetOrCreateInfoFor(Self::known_node_aspects(this), Self::broker(this), node)
    }

    #[inline]
    pub unsafe fn Merge(this: *mut Self, mut block: *mut BasicBlock) {
        block = Self::SkipEdgeSplits(block);
        // If we don't have state, this must be a fallthrough basic block.
        if !BasicBlock::has_state(block) {
            return;
        }
        MergePointInterpreterFrameState::MergeNodeAspects(
            BasicBlock::state(block),
            Self::zone(this),
            (*this).known_node_aspects_.op_deref(),
        );
    }

    /// Like Merge, but consume known_node_aspects_ instead of copying it.
    #[inline]
    pub unsafe fn MergeFromDeadSource(this: *mut Self, mut block: *mut BasicBlock) {
        block = Self::SkipEdgeSplits(block);
        // If we don't have state, this must be a fallthrough basic block.
        if !BasicBlock::has_state(block) {
            return;
        }
        MergePointInterpreterFrameState::MergeNodeAspects_unique_ptr_KnownNodeAspects_Deleter(
            BasicBlock::state(block),
            Self::zone(this),
            __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::new(
                &raw mut (*this).known_node_aspects_,
            ),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CallBuiltin(this: *mut Self, node: *mut CallBuiltin) {
        KnownNodeAspects::MarkPossibleSideEffect_CallBuiltin(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckMapsWithMigration(this: *mut Self, node: *mut CheckMapsWithMigration) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckMapsWithMigration(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckMapsWithMigrationAndDeopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_CheckMapsWithMigrationAndDeopt(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_EnsureWritableFastElements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_EnsureWritableFastElements(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_MaybeGrowFastElements(this: *mut Self, node: *mut MaybeGrowFastElements) {
        KnownNodeAspects::MarkPossibleSideEffect_MaybeGrowFastElements(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_MigrateMapIfNeeded(this: *mut Self, node: *mut MigrateMapIfNeeded) {
        KnownNodeAspects::MarkPossibleSideEffect_MigrateMapIfNeeded(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StoreMap(this: *mut Self, node: *mut StoreMap) {
        KnownNodeAspects::MarkPossibleSideEffect_StoreMap(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_TransitionElementsKind(this: *mut Self, node: *mut TransitionElementsKind) {
        KnownNodeAspects::MarkPossibleSideEffect_TransitionElementsKind(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_TransitionElementsKindOrCheckMap(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
    ) {
        KnownNodeAspects::MarkPossibleSideEffect_TransitionElementsKindOrCheckMap(
            Self::known_node_aspects(this),
            node,
            Self::broker(this),
            Graph::is_tracing_enabled((*this).graph_),
        );
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckSmi_ptr(this: *mut Self, node: *mut CheckSmi) -> ProcessResult {
        Self::RecordType(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0), node_type::kSmi)
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckString_ptr(this: *mut Self, node: *mut CheckString) -> ProcessResult {
        Self::RecordType(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0), node_type::kString)
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckStringOrStringWrapper_ptr(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
    ) -> ProcessResult {
        Self::RecordType(
            this,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            node_type::kStringOrStringWrapper,
        )
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckStringOrOddball_ptr(
        this: *mut Self,
        node: *mut CheckStringOrOddball,
    ) -> ProcessResult {
        Self::RecordType(
            this,
            NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
            node_type::kStringOrOddball,
        )
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckSymbol_ptr(this: *mut Self, node: *mut CheckSymbol) -> ProcessResult {
        Self::RecordType(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0), node_type::kSymbol)
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckNumber_ptr(this: *mut Self, node: *mut CheckNumber) -> ProcessResult {
        match CheckNumber::mode(node) {
            object_conversion::kToNumber => {
                return Self::RecordType(
                    this,
                    NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
                    node_type::kNumber,
                );
            }
            object_conversion::kToNumeric => {
                // Smi, HeapNumber or BigInt.
                return Self::RecordType(
                    this,
                    NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0),
                    node_type::kNumeric,
                );
            }
            _ => {}
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckHoleyFloat64NotHoleOrUndefined_ptr(
        this: *mut Self,
        node: *mut CheckHoleyFloat64NotHoleOrUndefined,
    ) -> ProcessResult {
        Self::RecordType(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0), node_type::kNumber)
    }

    #[inline]
    pub unsafe fn ProcessNode_UnsafeSmiUntag_ptr(this: *mut Self, node: *mut UnsafeSmiUntag) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::int32(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_int32(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_UnsafeSmiTagInt32_ptr(this: *mut Self, node: *mut UnsafeSmiTagInt32) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_tagged(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_UnsafeSmiTagUint32_ptr(this: *mut Self, node: *mut UnsafeSmiTagUint32) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_tagged(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_UnsafeSmiTagIntPtr_ptr(this: *mut Self, node: *mut UnsafeSmiTagIntPtr) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_tagged(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_UnsafeSmiTagFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiTagFloat64,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_tagged(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_UnsafeSmiTagHoleyFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_tagged(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_TruncateUnsafeNumberOrOddballToInt32_ptr(
        this: *mut Self,
        node: *mut TruncateUnsafeNumberOrOddballToInt32,
    ) -> ProcessResult {
        let info = Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base, 0));
        if NodeInfo_AlternativeNodes::truncated_int32_to_number(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_truncated_int32_to_number(
                NodeInfo::alternative(info),
                node as *mut ValueNode,
            );
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_UnsafeFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut UnsafeFloat64ToInt32,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::int32(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_int32(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_UnsafeHoleyFloat64ToInt32_ptr(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::int32(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_int32(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_ChangeIntPtrToFloat64_ptr(
        this: *mut Self,
        node: *mut ChangeIntPtrToFloat64,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::float64(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_float64(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_UnsafeNumberToFloat64_ptr(
        this: *mut Self,
        node: *mut UnsafeNumberToFloat64,
    ) -> ProcessResult {
        let info =
            Self::GetOrCreateInfoFor(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base.base, 0));
        if NodeInfo_AlternativeNodes::float64(NodeInfo::alternative(info)).is_null() {
            NodeInfo_AlternativeNodes::set_float64(NodeInfo::alternative(info), &raw mut (*node).base.base.base.base);
        }
        process_result::kContinue
    }

    // Note: NumberOrOddball->Float64 conversions (such as
    // UnsafeNumberOrOddballToFloat64 and UnsafeHoleyFloat64ToFloat64) lose
    // oddball identity and are promoted to float64 alternative by explicit
    // handlers if and only if KNA has statically proven the input is strictly
    // NodeType::kNumber without oddballs.

    #[inline]
    pub unsafe fn ProcessNode_CheckMaps_ptr(this: *mut Self, node: *mut CheckMaps) -> ProcessResult {
        // Re-establish map knowledge implied by an emitted check, so that later
        // phases re-running check building (e.g. the graph optimizer) do not
        // pessimize checks that the graph builder could fold.
        Self::RecordMaps(this, CheckMaps::ReceiverInput(node).node(), CheckMaps::maps(node))
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckMapsWithMigration_ptr(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
    ) -> ProcessResult {
        Self::RecordMaps(this, CheckMapsWithMigration::ReceiverInput(node).node(), CheckMapsWithMigration::maps(node))
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckMapsWithMigrationAndDeopt_ptr(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
    ) -> ProcessResult {
        Self::RecordMaps(
            this,
            CheckMapsWithMigrationAndDeopt::ReceiverInput(node).node(),
            CheckMapsWithMigrationAndDeopt::maps(node),
        )
    }

    #[inline]
    pub unsafe fn ProcessNode_StoreMap_ptr(this: *mut Self, node: *mut StoreMap) -> ProcessResult {
        let map = StoreMap::map(node);
        let object = StoreMap::ValueInput(node).node();
        if !NodeInfo::SetPossibleMaps(
            Self::GetOrCreateInfoFor(this, object),
            &ZoneCompactSet::<MapRef>::new_MapRef(map),
            !MapRef::is_stable(&raw const map),
            StaticTypeForMap(map, Self::broker(this)),
            Self::broker(this),
            Self::known_node_aspects(this),
        ) {
            return Self::OnContradiction(this);
        }
        if !MapRef::is_stable(&raw const map) {
            KnownNodeAspects::MarkSideEffectsRequireInvalidation(Self::known_node_aspects(this));
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_LoadTaggedField_ptr(this: *mut Self, node: *mut LoadTaggedField) -> ProcessResult {
        // Re-establish the static type recorded at graph building time (field
        // representation / stable field map derived).
        if LoadTaggedField::type_(node) != node_type::kUnknown {
            let result = Self::RecordType(this, node as *mut ValueNode, LoadTaggedField::type_(node));
            if result != process_result::kContinue {
                return result;
            }
        }
        if LoadTaggedField::stable_field_map(node).has_value() {
            let map = LoadTaggedField::stable_field_map(node).compiler_value_const_c8d05();
            if !NodeInfo::SetPossibleMaps(
                Self::GetOrCreateInfoFor(this, node as *mut ValueNode),
                &ZoneCompactSet::<MapRef>::new_MapRef(map),
                false,
                StaticTypeForMap(map, Self::broker(this)),
                Self::broker(this),
                Self::known_node_aspects(this),
            ) {
                return Self::OnContradiction(this);
            }
        }
        if !LoadTaggedField::property_key(node).is_none() {
            let props_for_key = KnownNodeAspects::GetLoadedPropertiesForKey(
                Self::known_node_aspects(this),
                LoadTaggedField::constness(node),
                LoadTaggedField::property_key(node),
            );
            *<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_index(
                props_for_key,
                &LoadTaggedField::ValueInput(node).node(),
            ) = node as *mut ValueNode;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_LoadFixedArrayElement_ptr(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
    ) -> ProcessResult {
        KnownNodeAspects::RecordTaggedKeyedProperty(
            Self::known_node_aspects(this),
            LoadFixedArrayElement::ElementsInput(node).node(),
            LoadFixedArrayElement::IndexInput(node).node(),
            node,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_LoadDataViewByteLength_ptr(
        this: *mut Self,
        node: *mut LoadDataViewByteLength,
    ) -> ProcessResult {
        let constness: PropertyConstness = if (*v8_flags.p()).track_array_buffer_views.to_bool() {
            property_constness::kMutable
        } else {
            property_constness::kConst
        };
        let props_for_key = KnownNodeAspects::GetLoadedPropertiesForKey(
            Self::known_node_aspects(this),
            constness,
            PropertyKey::ArrayBufferViewByteLength(),
        );
        *<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_index(
            props_for_key,
            &LoadDataViewByteLength::ValueInput(node).node(),
        ) = &raw mut (*node).base.base.base.base;
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_LoadDataViewDataPointer_ptr(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
    ) -> ProcessResult {
        let constness: PropertyConstness = if (*v8_flags.p()).track_array_buffer_views.to_bool() {
            property_constness::kMutable
        } else {
            property_constness::kConst
        };
        let props_for_key = KnownNodeAspects::GetLoadedPropertiesForKey(
            Self::known_node_aspects(this),
            constness,
            PropertyKey::ArrayBufferViewDataPointer(),
        );
        *<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_index(
            props_for_key,
            &LoadDataViewDataPointer::ValueInput(node).node(),
        ) = &raw mut (*node).base.base.base.base;
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_LoadTypedArrayLength_ptr(
        this: *mut Self,
        node: *mut LoadTypedArrayLength,
    ) -> ProcessResult {
        if !IsRabGsabTypedArrayElementsKind(LoadTypedArrayLength::elements_kind(node)) {
            let constness: PropertyConstness = if (*v8_flags.p()).track_array_buffer_views.to_bool() {
                property_constness::kMutable
            } else {
                property_constness::kConst
            };
            let props_for_key = KnownNodeAspects::GetLoadedPropertiesForKey(
                Self::known_node_aspects(this),
                constness,
                PropertyKey::TypedArrayLength(),
            );
            *<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_index(
                props_for_key,
                &LoadTypedArrayLength::ValueInput(node).node(),
            ) = node as *mut ValueNode;
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessStoreContextSlot(
        this: *mut Self,
        context: *mut ValueNode,
        value: *mut ValueNode,
        offset: i32,
        maybe_assigned: MaybeAssignedFlag,
    ) {
        {
            rt::local!(t_1, KnownNodeAspects_ContextStoreResult);
            KnownNodeAspects::RecordContextSlotStore(
                t_1,
                Self::known_node_aspects(this),
                (*this).graph_,
                context,
                offset,
                value,
                maybe_assigned,
            );
        }
    }

    #[inline]
    pub unsafe fn ProcessStoreTaggedField_StoreTaggedFieldNoWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
    ) {
        // If a store to a context, we use the specialized context slot cache.
        if StoreTaggedFieldNoWriteBarrier::is_store_to_context(node) {
            Self::ProcessStoreContextSlot(
                this,
                StoreTaggedFieldNoWriteBarrier::ObjectInput(node).node(),
                StoreTaggedFieldNoWriteBarrier::ValueInput(node).node(),
                StoreTaggedFieldNoWriteBarrier::offset(node),
                StoreTaggedFieldNoWriteBarrier::maybe_assigned(node),
            );
            return;
        }
        // ... otherwise we try the properties cache.
        if StoreTaggedFieldNoWriteBarrier::property_key(node).is_none() {
            return;
        }
        // Transitioning stores only mark maps as stale without clearing
        // loaded_properties_, so a store to a tagged field must also invalidate
        // any cached double-field HeapNumber box for the same property name (and
        // vice versa for transitioning double-field box stores).
        if StoreTaggedFieldNoWriteBarrier::property_key(node).type_() == PropertyKey::kName {
            KnownNodeAspects::ClearLoadedPropertiesForKey(
                Self::known_node_aspects(this),
                PropertyKey::DoubleField(StoreTaggedFieldNoWriteBarrier::property_key(node).name()),
            );
        } else if StoreTaggedFieldNoWriteBarrier::property_key(node).type_() == PropertyKey::kDoubleField {
            KnownNodeAspects::ClearLoadedPropertiesForKey(
                Self::known_node_aspects(this),
                PropertyKey::new_NameRef(StoreTaggedFieldNoWriteBarrier::property_key(node).name()),
            );
        }
        let props_for_key = KnownNodeAspects::GetLoadedPropertiesForKey(
            Self::known_node_aspects(this),
            property_constness::kMutable,
            StoreTaggedFieldNoWriteBarrier::property_key(node),
        );
        // We don't do any aliasing analysis, so stores clobber all other cached
        // loads of a property with that key. We only need to do this for
        // non-constant properties, since constant properties are known not to
        // change and therefore can't be clobbered.
        // TODO(leszeks): Do some light aliasing analysis here, e.g. checking
        // whether there's an intersection of known maps.
        <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::maglev_clear_7782b(props_for_key);
        *<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_index(
            props_for_key,
            &StoreTaggedFieldNoWriteBarrier::ObjectInput(node).node(),
        ) = StoreTaggedFieldNoWriteBarrier::ValueInput(node).node();
    }

    #[inline]
    pub unsafe fn ProcessStoreTaggedField_StoreTaggedFieldWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
    ) {
        // If a store to a context, we use the specialized context slot cache.
        if StoreTaggedFieldWithWriteBarrier::is_store_to_context(node) {
            Self::ProcessStoreContextSlot(
                this,
                StoreTaggedFieldWithWriteBarrier::ObjectInput(node).node(),
                StoreTaggedFieldWithWriteBarrier::ValueInput(node).node(),
                StoreTaggedFieldWithWriteBarrier::offset(node),
                StoreTaggedFieldWithWriteBarrier::maybe_assigned(node),
            );
            return;
        }
        // ... otherwise we try the properties cache.
        if StoreTaggedFieldWithWriteBarrier::property_key(node).is_none() {
            return;
        }
        // Transitioning stores only mark maps as stale without clearing
        // loaded_properties_, so a store to a tagged field must also invalidate
        // any cached double-field HeapNumber box for the same property name (and
        // vice versa for transitioning double-field box stores).
        if StoreTaggedFieldWithWriteBarrier::property_key(node).type_() == PropertyKey::kName {
            KnownNodeAspects::ClearLoadedPropertiesForKey(
                Self::known_node_aspects(this),
                PropertyKey::DoubleField(StoreTaggedFieldWithWriteBarrier::property_key(node).name()),
            );
        } else if StoreTaggedFieldWithWriteBarrier::property_key(node).type_() == PropertyKey::kDoubleField {
            KnownNodeAspects::ClearLoadedPropertiesForKey(
                Self::known_node_aspects(this),
                PropertyKey::new_NameRef(StoreTaggedFieldWithWriteBarrier::property_key(node).name()),
            );
        }
        let props_for_key = KnownNodeAspects::GetLoadedPropertiesForKey(
            Self::known_node_aspects(this),
            property_constness::kMutable,
            StoreTaggedFieldWithWriteBarrier::property_key(node),
        );
        // We don't do any aliasing analysis, so stores clobber all other cached
        // loads of a property with that key. We only need to do this for
        // non-constant properties, since constant properties are known not to
        // change and therefore can't be clobbered.
        // TODO(leszeks): Do some light aliasing analysis here, e.g. checking
        // whether there's an intersection of known maps.
        <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::maglev_clear_7782b(props_for_key);
        *<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_index(
            props_for_key,
            &StoreTaggedFieldWithWriteBarrier::ObjectInput(node).node(),
        ) = StoreTaggedFieldWithWriteBarrier::ValueInput(node).node();
    }

    #[inline]
    pub unsafe fn ProcessNode_StoreTaggedFieldNoWriteBarrier_ptr(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
    ) -> ProcessResult {
        Self::ProcessStoreTaggedField_StoreTaggedFieldNoWriteBarrier(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_StoreTaggedFieldWithWriteBarrier_ptr(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
    ) -> ProcessResult {
        Self::ProcessStoreTaggedField_StoreTaggedFieldWithWriteBarrier(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessLoadContextSlot_LoadContextSlot(this: *mut Self, node: *mut LoadContextSlot) {
        let context = NodeBase::input_node(node as *mut NodeBase, 0);
        let assigned = LoadContextSlot::maybe_assigned(node);
        let cached_value = KnownNodeAspects::GetContextCachedValue(
            Self::known_node_aspects(this),
            context,
            LoadContextSlot::offset(node),
            assigned,
        );
        if (*cached_value).is_null() {
            *cached_value = node as *mut ValueNode;
        }
        if assigned == kMaybeAssigned {
            KnownNodeAspects::UpdateMayHaveAliasingContexts(
                Self::known_node_aspects(this),
                Self::broker(this),
                JSHeapBroker::local_isolate(Self::broker(this)),
                context,
            );
        }
    }

    #[inline]
    pub unsafe fn ProcessLoadContextSlot_LoadContextSlotNoCells(this: *mut Self, node: *mut LoadContextSlotNoCells) {
        let context = NodeBase::input_node(node as *mut NodeBase, 0);
        let assigned = LoadContextSlotNoCells::maybe_assigned(node);
        let cached_value = KnownNodeAspects::GetContextCachedValue(
            Self::known_node_aspects(this),
            context,
            LoadContextSlotNoCells::offset(node),
            assigned,
        );
        if (*cached_value).is_null() {
            *cached_value = node as *mut ValueNode;
        }
        if assigned == kMaybeAssigned {
            KnownNodeAspects::UpdateMayHaveAliasingContexts(
                Self::known_node_aspects(this),
                Self::broker(this),
                JSHeapBroker::local_isolate(Self::broker(this)),
                context,
            );
        }
    }

    #[inline]
    pub unsafe fn ProcessNode_LoadContextSlot_ptr(this: *mut Self, node: *mut LoadContextSlot) -> ProcessResult {
        Self::ProcessLoadContextSlot_LoadContextSlot(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_LoadContextSlotNoCells_ptr(
        this: *mut Self,
        node: *mut LoadContextSlotNoCells,
    ) -> ProcessResult {
        Self::ProcessLoadContextSlot_LoadContextSlotNoCells(this, node);
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_StoreContextSlotWithWriteBarrier_ptr(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
    ) -> ProcessResult {
        Self::ProcessStoreContextSlot(
            this,
            StoreContextSlotWithWriteBarrier::ContextInput(node).node(),
            StoreContextSlotWithWriteBarrier::NewValueInput(node).node(),
            StoreContextSlotWithWriteBarrier::offset(node),
            kMaybeAssigned,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_StoreSmiContextCell_ptr(
        this: *mut Self,
        node: *mut StoreSmiContextCell,
    ) -> ProcessResult {
        Self::ProcessStoreContextSlot(
            this,
            Graph::GetConstant((*this).graph_, StoreSmiContextCell::context(node).base.base),
            StoreSmiContextCell::ValueInput(node).node(),
            StoreSmiContextCell::slot_offset(node),
            kMaybeAssigned,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_StoreInt32ContextCell_ptr(
        this: *mut Self,
        node: *mut StoreInt32ContextCell,
    ) -> ProcessResult {
        Self::ProcessStoreContextSlot(
            this,
            Graph::GetConstant((*this).graph_, StoreInt32ContextCell::context(node).base.base),
            StoreInt32ContextCell::ValueInput(node).node(),
            StoreInt32ContextCell::slot_offset(node),
            kMaybeAssigned,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_StoreFloat64ContextCell_ptr(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
    ) -> ProcessResult {
        Self::ProcessStoreContextSlot(
            this,
            Graph::GetConstant((*this).graph_, StoreFloat64ContextCell::context(node).base.base),
            StoreFloat64ContextCell::ValueInput(node).node(),
            StoreFloat64ContextCell::slot_offset(node),
            kMaybeAssigned,
        );
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn ProcessNode_AssumeType_ptr(this: *mut Self, node: *mut AssumeType) -> ProcessResult {
        Self::RecordType(
            this,
            NodeBase::input_node(&raw mut (*node).base.base.base, 0),
            AssumeType::asserted_type(node),
        )
    }

    #[inline]
    pub unsafe fn ProcessNode_CheckInt32IsSmi_ptr(this: *mut Self, node: *mut CheckInt32IsSmi) -> ProcessResult {
        Self::RecordType(this, NodeBase::input_node(&raw mut (*node).base.base.base.base.base, 0), node_type::kSmi)
    }

    #[inline]
    pub unsafe fn ProcessNode(this: *mut Self, node: *mut Node) -> ProcessResult { process_result::kContinue }
}
