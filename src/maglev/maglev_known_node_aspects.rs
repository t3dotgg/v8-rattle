// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-known-node-aspects.cc, src/maglev/maglev-known-node-aspects.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::cout;
use crate::lib::__algorithm::any_of::{
    __Cr_any_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_35_e5dab,
    __Cr_any_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_35_ea0aa, any_of_const_MapRef_ptr_Lambda,
};
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_3dab3;
use crate::lib::__optional::optional::{
    __Cr_optional_695cf, __optional_move_base_LoopInvariantPropertyFilter_1,
    __optional_storage_base_LoopInvariantPropertyFilter, __optional_storage_base_b722, optional_c414,
};
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_07227, __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator, __tree_const_iterator_9905,
    __tree_const_iterator_PropertyKey_d7fb, __tree_const_iterator_ValueNode_ptr_3da6,
};
use crate::lib::__utility::pair::{
    __Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, __Cr_get_T_610_04e97, __Cr_get_T_610_8d36b,
    __Cr_make_pair_T_T_525_9be21, pair,
};
use crate::lib::array::{__Cr_array_92459, __Cr_array_b7f31, op_eq};
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{dec, hex};
use crate::lib::set::{set, set_3e82, set_PropertyKey_060a, set_ValueNode_ptr_02b1};
use crate::lib::tuple::{
    __Cr_forward_as_tuple_T_1154_3845f, __Cr_forward_as_tuple_T_1154_70407, __Cr_op_eq_T_T_1165_2de97,
    __Cr_op_eq_T_T_1165_361cb, __Cr_op_eq_T_T_1165_49d13, __Cr_op_eq_T_T_1165_781c5, __Cr_op_eq_T_T_1165_dc5ed,
    __Cr_op_eq_T_T_1165_e6113, forward_as_tuple, forward_as_tuple_AssertCondition_ref, forward_as_tuple_Float64_ref,
    forward_as_tuple_HeapObjectRef_ref, forward_as_tuple_InternalizedStringRef_ref,
    forward_as_tuple_i32_ref_DeoptimizeReason_ref_1154,
    forward_as_tuple_i32_ref_NodeType_ref_PropertyConstness_ref_Prop, op_eq_tuple_AssertCondition_DeoptimizeReason_ref,
    op_eq_tuple_HeapObjectRef_DeoptimizeReason_ref, op_eq_tuple_Register_NodeType_ref,
    op_eq_tuple_i32_MaybeAssignedFlag_ref, op_eq_tuple_i32_NodeType_3e5d_ref, tuple_ValueNode_ptr_i32,
};
use crate::opaque::UpdateTypeOnContradictionTag;
use crate::src::base::functional::function_ref::base_FunctionRef_fn_a95f1;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{SmallVector_8e18, SmallVector_MapRef_1, base_kInlineSize_ff5f3};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::globals::{
    ExternalArrayType, MaybeAssignedFlag, TypedArrayAccessMode, kMaybeAssigned, kNotAssigned,
};
use crate::src::common::operation::Operation;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::heap_refs::{
    HeapObjectRef, InternalizedStringRef, JSTypedArrayRef, MapRef, NameRef, ObjectData, ObjectRef, OptionalRef,
    ScopeInfoRef, WeakHomomorphicFixedArrayRef,
};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::copies::lib::__algorithm::find::{find_const_MapRef_ptr_MapRef, find_const_iterator_MapRef};
use crate::src::copies::lib::tuple::{
    __Cr_op_eq_NameRef_NameRef_ref_tuple_NameRef_ref_tuple_NameRef_ref_ref_1165_21352,
    __Cr_op_eq_NameRef_NameRef_ref_tuple_NameRef_ref_tuple_NameRef_ref_ref_1165_ad141,
    __Cr_op_eq_bool_bool_ref_tuple_bool_ref_tuple_bool_ref_ref_1165_35576,
    __Cr_op_eq_bool_bool_ref_tuple_bool_ref_tuple_bool_ref_ref_1165_98a48, forward_as_tuple_1da2,
    forward_as_tuple_9917, forward_as_tuple_AssertCondition_AbortReason,
    forward_as_tuple_AssertCondition_DeoptimizeReason, forward_as_tuple_CheckType_9040,
    forward_as_tuple_CheckType_ref_4363, forward_as_tuple_HeapObjectRef_DeoptimizeReason,
    forward_as_tuple_NameRef_0991, forward_as_tuple_Register_NodeType, forward_as_tuple_Register_ref_NodeType_ref,
    forward_as_tuple_i32_ref_MaybeAssignedFlag, forward_as_tuple_i32_ref_MaybeAssignedFlag_ref,
    forward_as_tuple_u32_ref_3252, get_0_ValueNode_ptr_i32_1094, get_1_ValueNode_ptr_i32_1094,
    get_ValueNode_ptr_ValueNode_ptr_i32, get_i32_ValueNode_ptr_i32, op_cmp_ValueNode_ptr_3f89, op_eq_30a3, op_eq_339f,
    op_eq_97dc, op_eq_AssertCondition_5410, op_eq_AssertCondition_9ab8, op_eq_AssertCondition_d658,
    op_eq_CheckType_090f, op_eq_CheckType_5550, op_eq_Float64_276c, op_eq_Float64_7ffe, op_eq_HeapObjectRef_ce3c,
    op_eq_JSTypedArrayRef_0a2d, op_eq_NameRef_f06d, op_eq_ValueNode_ptr_51f4, op_eq_b9d1, op_eq_i32_3b68,
    op_eq_i32_NodeType_efec, op_eq_i32_ae9c,
};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::interpreter::bytecode_flags_and_tokens::TestTypeOfFlags_LiteralFlag;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder;
use crate::src::maglev::maglev_graph_labeller::{PrintNode, PrintNodeLabel, op_shl_PrintNodeLabel_ref};
use crate::src::maglev::maglev_graph_optimizer::{MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer};
use crate::src::maglev::maglev_interpreter_frame_state::{LoopEffects, MergePointInterpreterFrameState};
use crate::src::maglev::maglev_ir::{
    AssertCondition, AssertInt32, AssertPeeled, AssumeMap, BigIntBinaryOperation, BigIntCompare,
    BuiltinStringPrototypeCharCodeOrCodePointAt, BuiltinStringPrototypeCharCodeOrCodePointAt_Mode, CallBuiltin,
    CheckDetectableCallable, CheckDynamicValue, CheckFloat64SameValue, CheckHomomorphicMap, CheckInstanceType,
    CheckInt32Condition, CheckJSDataViewBounds, CheckJSReceiverOrNullOrUndefined, CheckMaglevType,
    CheckMapsWithAlreadyLoadedMap, CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, CheckNumber, CheckString,
    CheckStringOrOddball, CheckStringOrStringWrapper, CheckSymbol, CheckType, CheckTypedArrayValid, CheckValue,
    CheckValueEqualsInt32, CheckValueEqualsString, CheckedInternalizedString, CheckedNumberOrOddballToFloat64,
    CheckedNumberOrOddballToHoleyFloat64, CheckedObjectToIndex, EnsureWritableFastElements, Float64Compare,
    Float64Ieee754Binary, Float64Ieee754Binary_Ieee754Function, Float64Ieee754Unary,
    Float64Ieee754Unary_Ieee754Function, Float64Round, Float64Round_Kind, Float64ToBoolean, Float64ToSilencedFloat64,
    Float64ToTagged, GetContinuationPreservedEmbedderData, HoleyFloat64ToTagged, InitialValue, Int32Compare,
    Int32ToBoolean, Int32ToNumber, IntPtrToBoolean, IsArrayLength, LoadContextSlot, LoadContextSlotNoCells,
    LoadDataViewByteLength, LoadDataViewDataPointer, LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement,
    LoadDoubleTypedArrayElement, LoadFixedArrayElement, LoadFloat64, LoadInt32, LoadInt32DataViewElement,
    LoadSignedIntConstantTypedArrayElement, LoadSignedIntTypedArrayElement, LoadTaggedField, LoadType,
    LoadTypedArrayLength, LoadUint32DataViewElement, LoadUnsignedIntConstantTypedArrayElement,
    LoadUnsignedIntTypedArrayElement, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, Node, NodeBase,
    NumberConversionMode, Opcode, Phi, PropertyKey, RestLength, RootConstant, StoreMap, StringEqual,
    StringEqualInputMode, TestTypeOf, TestUndetectable, ThrowReferenceErrorIfTdzHole, ToBoolean, ToBooleanLogicalNot,
    TransitionElementsKind, TransitionElementsKindOrCheckMap, TruncateCheckedNumberOrOddballToInt32,
    TruncateUnsafeNumberOrOddballToInt32, UnsafeNumberOrOddballToFloat64, UnsafeNumberOrOddballToHoleyFloat64,
    UseRepresentation, ValueNode, VirtualObjectList, op_shl_PropertyKey, opcode, use_representation,
};
use crate::src::maglev::maglev_kna_map::{
    DefaultMergeFunc, KnaMap_0f6e_Pool, KnaMap_0f6e_const_iterator, KnaMap_58f6, KnaMap_58f6_InternalNode,
    KnaMap_58f6_Pool, KnaMap_58f6_const_iterator, KnaMap_PropertyKey_959f, KnaMap_PropertyKey_959f_Pool,
    KnaMap_PropertyKey_959f_const_iterator, KnaMap_ValueNode_ptr_NodeInfo, KnaMap_ValueNode_ptr_NodeInfo_Pool,
    KnaMap_ValueNode_ptr_NodeInfo_const_iterator, KnaMap_ValueNode_ptr_ValueNode_ptr_Pool,
    KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator, KnaMap_iterator, KnaMap_u32_AvailableExpression_Pool,
    KnaMap_u32_AvailableExpression_const_iterator, NeverKeepLhsOnly, maglev_KnaMap_0a1cf, maglev_KnaMap_49a03,
    maglev_KnaMap_4b547, maglev_KnaMap_InternalNode_12389,
};
use crate::src::maglev::maglev_node_type::{
    EmptyNodeType, IntersectType, IsEmptyNodeType, IsInstanceOfNodeType, NodeType, NodeTypeCanBe, NodeTypeIs,
    NodeTypeIsSmi, NodeTypeMayBeNullOrUndefined, StaticTypeForMap, UnionType, node_type, node_type_is_variant,
};
use crate::src::maglev::maglev_reducer::MaglevReducer_GetInt32ElementIndex_Lambda;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::objects::{Brief, Object_Conversion};
use crate::src::objects::property_details::{PropertyConstness, property_constness};
use crate::src::roots::roots::root_index;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSet_MapRef_const_iterator};
use crate::src::zone::zone_containers::{
    SmallZoneVector_tuple_ValueNode_ptr_i32_8, ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq, ZoneSet, ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEq_Eq, HashEq_Hash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_const_iterator_ref_const_iterator_ref_646c5, raw_hash_set_20a8,
    raw_hash_set_20a8_const_iterator,
};

pub static kRed: rt::Global<*const i8> = rt::Global::new(c"\x1b[31m".as_ptr());

pub static kGreen: rt::Global<*const i8> = rt::Global::new(c"\x1b[32m".as_ptr());

pub static kYellow: rt::Global<*const i8> = rt::Global::new(c"\x1b[33m".as_ptr());

pub static kCyan: rt::Global<*const i8> = rt::Global::new(c"\x1b[36m".as_ptr());

pub static kReset: rt::Global<*const i8> = rt::Global::new(c"\x1b[0m".as_ptr());

pub static kBold: rt::Global<*const i8> = rt::Global::new(c"\x1b[1m".as_ptr());

pub unsafe fn PrintPossibleMaps(os: *mut ostream, maps: *const ZoneCompactSet<MapRef>) {
    op_shl_char_traits_i8_i8_ptr(os, c"{ ".as_ptr());
    let mut first = true;
    let mut begin_1 = ZoneCompactSet::<MapRef>::begin(maps);
    let end_1 = ZoneCompactSet::<MapRef>::end(maps);
    while begin_1.op_ne(end_1) {
        let map = begin_1.op_deref();
        if !first {
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
        }
        first = false;
        crate::src::objects::objects::op_shl(
            os,
            &Brief::new::<1>(MapRef::object(&raw const map).internal_op_deref_const_a21ff().base.base),
        );
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
    }
    op_shl_char_traits_i8_i8_ptr(os, c" }".as_ptr());
}

pub unsafe fn TraceMerge(node: *mut ValueNode, lhs: *mut NodeInfo, rhs: *const NodeInfo) {
    // Only print if there is something interesting to merge.
    if !NodeInfo::possible_maps_are_known(lhs) && !NodeInfo::possible_maps_are_known(rhs) {
        return;
    }
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_PrintNodeLabel_ref(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(cout.p(), *kYellow.p()),
                    c"[KNA] Merge: ".as_ptr(),
                ),
                &PrintNodeLabel::new(&raw const (*node).base.base),
            ),
            c" ".as_ptr(),
        ),
        *kReset.p(),
    );
    if NodeInfo::possible_maps_are_known(lhs) {
        PrintPossibleMaps(cout.p(), NodeInfo::possible_maps(lhs));
    } else {
        op_shl_char_traits_i8_i8_ptr(cout.p(), c"<unknown>".as_ptr());
    }
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_bool(
            op_shl_char_traits_i8_i8_ptr(cout.p(), c" (stale=".as_ptr()),
            NodeInfo::maps_are_stale(lhs),
        ),
        c") U ".as_ptr(),
    );
    if NodeInfo::possible_maps_are_known(rhs) {
        PrintPossibleMaps(cout.p(), NodeInfo::possible_maps(rhs));
    } else {
        op_shl_char_traits_i8_i8_ptr(cout.p(), c"<unknown>".as_ptr());
    }
    ostream::__Cr_op_shl_fn_54236(
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_bool(
                op_shl_char_traits_i8_i8_ptr(cout.p(), c" (stale=".as_ptr()),
                NodeInfo::maps_are_stale(rhs),
            ),
            c")".as_ptr(),
        ),
        Some(endl_i8_char_traits_i8),
    );
}

/// Destructively merges the right map into the left map, such that the left
/// map is mutated to become the result. Values that are in both maps are
/// passed to `merge` to be merged with each other -- the LHS here is expected
/// to be mutated. Entries only in the left map are passed to `keep_lhs_only`,
/// which may also mutate the value and decides whether the entry survives;
/// entries only in the right map are dropped. Both functors see keys in
/// ascending order.
pub unsafe fn DestructivelyMerge_e25d(
    lhs_map: *mut KnaMap_58f6,
    rhs_map: *const KnaMap_58f6,
    merge: *mut DefaultMergeFunc,
    keep_lhs_only: *mut NeverKeepLhsOnly,
) {
    KnaMap_58f6::DestructivelyMergeWith_DefaultMergeFunc_882d(lhs_map, rhs_map, merge, keep_lhs_only);
}

pub unsafe fn DestructivelyMerge_17d8(
    lhs_map: *mut maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    rhs_map: *const maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    merge: *mut KnownNodeAspects_MergeForLoop_Lambda_407,
    keep_lhs_only: *mut NeverKeepLhsOnly,
) {
    maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::maglev_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_KnaMap_0f6e_ref_Lambda_ref_NeverKeepLhsOnly_ref_4b5e9(lhs_map, rhs_map, merge, keep_lhs_only);
}

pub unsafe fn DestructivelyMerge_3cac(
    lhs_map: *mut maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    rhs_map: *const maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    merge: *mut KnownNodeAspects_MergeForLoop_Lambda_431,
    keep_lhs_only: *mut NeverKeepLhsOnly,
) {
    maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::maglev_DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_KnaMap_0f6e_ref_Lambda_ref_NeverKeepLhsOnly_ref_b91e0(lhs_map, rhs_map, merge, keep_lhs_only);
}

pub unsafe fn DestructivelyMerge_cf87(
    lhs_map: *mut maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    rhs_map: *const maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    merge: *mut DefaultMergeFunc,
    keep_lhs_only: *mut NeverKeepLhsOnly,
) {
    maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::DestructivelyMergeWith_DefaultMergeFunc_99da(
        lhs_map,
        rhs_map,
        merge,
        keep_lhs_only,
    );
}

pub unsafe fn DestructivelyMerge_u32_8d12(
    lhs_map: *mut maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>,
    rhs_map: *const maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>,
    merge: *mut KnownNodeAspects_Merge_Lambda_274,
    keep_lhs_only: *mut NeverKeepLhsOnly,
) {
    <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_KnaMap_u32_AvailableExpression_ref(lhs_map, rhs_map, merge, keep_lhs_only);
}

pub unsafe fn DestructivelyMerge_PropertyKey_cccc(
    lhs_map: *mut KnaMap_PropertyKey_959f,
    rhs_map: *const KnaMap_PropertyKey_959f,
    merge: *mut KnownNodeAspects_Merge_Lambda_289,
    keep_lhs_only: *mut NeverKeepLhsOnly,
) {
    KnaMap_PropertyKey_959f::maglev_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_KnaMap_PropertyKey_959f_ref_Lambda_ref_NeverKee_5653c(lhs_map, rhs_map, merge, keep_lhs_only);
}

pub unsafe fn DestructivelyMerge_PropertyKey_ee32(
    lhs_map: *mut KnaMap_PropertyKey_959f,
    rhs_map: *const KnaMap_PropertyKey_959f,
    merge: *mut KnownNodeAspects_MergeForLoop_Lambda_350,
    keep_lhs_only: *mut NeverKeepLhsOnly,
) {
    KnaMap_PropertyKey_959f::maglev_DestructivelyMergeWith_Lambda_ref_NeverKeepLhsOnly_KnaMap_PropertyKey_959f_ref_Lambda_ref_NeverKee_30c0e(lhs_map, rhs_map, merge, keep_lhs_only);
}

pub unsafe fn DestructivelyMerge_PropertyKey_0894(
    lhs_map: *mut KnaMap_PropertyKey_959f,
    rhs_map: *const KnaMap_PropertyKey_959f,
    merge: *mut KnownNodeAspects_MergeForLoop_Lambda_381,
    keep_lhs_only: *mut KnownNodeAspects_MergeForLoop_Lambda_387,
) {
    KnaMap_PropertyKey_959f::DestructivelyMergeWith_Lambda_ref_Lambda_ref(lhs_map, rhs_map, merge, keep_lhs_only);
}

pub unsafe fn DestructivelyMerge_ValueNode_ptr_a4fd(
    lhs_map: *mut KnaMap_ValueNode_ptr_NodeInfo,
    rhs_map: *const KnaMap_ValueNode_ptr_NodeInfo,
    merge: *mut KnownNodeAspects_Merge_Lambda_261,
    keep_lhs_only: *mut NeverKeepLhsOnly,
) {
    KnaMap_ValueNode_ptr_NodeInfo::DestructivelyMergeWith_Lambda_NeverKeepLhsOnly(
        lhs_map,
        rhs_map,
        merge,
        keep_lhs_only,
    );
}

pub unsafe fn DestructivelyMerge_ValueNode_ptr_d820(
    lhs_map: *mut maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    rhs_map: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    merge: *mut KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353,
    keep_lhs_only: *mut NeverKeepLhsOnly,
) {
    <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::DestructivelyMergeWith_Lambda_NeverKeepLhsOnly_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(lhs_map, rhs_map, merge, keep_lhs_only);
}

pub unsafe fn DestructivelyMerge_ValueNode_ptr_6cba(
    lhs_map: *mut maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    rhs_map: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    merge: *mut KnownNodeAspects_MergeForLoop_Lambda_375,
    keep_lhs_only: *mut KnownNodeAspects_MergeForLoop_Lambda_371,
) {
    <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::DestructivelyMergeWith_Lambda_ref_Lambda_ref_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(lhs_map, rhs_map, merge, keep_lhs_only);
}

pub unsafe fn DestructivelyMerge_ValueNode_ptr_8217(
    lhs_map: *mut maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    rhs_map: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    merge: *mut DefaultMergeFunc,
    keep_lhs_only: *mut NeverKeepLhsOnly,
) {
    <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::DestructivelyMergeWith_DefaultMergeFunc_a509(
        lhs_map,
        rhs_map,
        merge,
        keep_lhs_only,
    );
}

/// Destructively intersects the right map into the left map, such that the
/// left map is mutated to become the result of the intersection. Values that
/// are in both maps are passed to the merging function to be merged with each
/// other -- again, the LHS here is expected to be mutated.
pub unsafe fn DestructivelyIntersect_c5de(
    lhs_map: *mut KnaMap_58f6,
    rhs_map: *const KnaMap_58f6,
    func: *mut DefaultMergeFunc,
) {
    DestructivelyMerge_e25d(lhs_map, rhs_map, func, &mut rt::zeroed!(NeverKeepLhsOnly));
}

pub unsafe fn DestructivelyIntersect_448f(
    lhs_map: *mut maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    rhs_map: *const maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    func: *mut KnownNodeAspects_MergeForLoop_Lambda_407,
) {
    DestructivelyMerge_17d8(lhs_map, rhs_map, func, &mut rt::zeroed!(NeverKeepLhsOnly));
}

pub unsafe fn DestructivelyIntersect_4239(
    lhs_map: *mut maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    rhs_map: *const maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    func: *mut KnownNodeAspects_MergeForLoop_Lambda_431,
) {
    DestructivelyMerge_3cac(lhs_map, rhs_map, func, &mut rt::zeroed!(NeverKeepLhsOnly));
}

pub unsafe fn DestructivelyIntersect_af34(
    lhs_map: *mut maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    rhs_map: *const maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    func: *mut DefaultMergeFunc,
) {
    DestructivelyMerge_cf87(lhs_map, rhs_map, func, &mut rt::zeroed!(NeverKeepLhsOnly));
}

pub unsafe fn DestructivelyIntersect_u32_AvailableExpression_Lambda(
    lhs_map: *mut maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>,
    rhs_map: *const maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>,
    func: *mut KnownNodeAspects_Merge_Lambda_274,
) {
    DestructivelyMerge_u32_8d12(lhs_map, rhs_map, func, &mut rt::zeroed!(NeverKeepLhsOnly));
}

pub unsafe fn DestructivelyIntersect_PropertyKey_8150(
    lhs_map: *mut KnaMap_PropertyKey_959f,
    rhs_map: *const KnaMap_PropertyKey_959f,
    func: *mut KnownNodeAspects_Merge_Lambda_289,
) {
    DestructivelyMerge_PropertyKey_cccc(lhs_map, rhs_map, func, &mut rt::zeroed!(NeverKeepLhsOnly));
}

pub unsafe fn DestructivelyIntersect_PropertyKey_c8c3(
    lhs_map: *mut KnaMap_PropertyKey_959f,
    rhs_map: *const KnaMap_PropertyKey_959f,
    func: *mut KnownNodeAspects_MergeForLoop_Lambda_350,
) {
    DestructivelyMerge_PropertyKey_ee32(lhs_map, rhs_map, func, &mut rt::zeroed!(NeverKeepLhsOnly));
}

pub unsafe fn DestructivelyIntersect_ValueNode_ptr_NodeInfo_Lambda(
    lhs_map: *mut KnaMap_ValueNode_ptr_NodeInfo,
    rhs_map: *const KnaMap_ValueNode_ptr_NodeInfo,
    func: *mut KnownNodeAspects_Merge_Lambda_261,
) {
    DestructivelyMerge_ValueNode_ptr_a4fd(lhs_map, rhs_map, func, &mut rt::zeroed!(NeverKeepLhsOnly));
}

pub unsafe fn DestructivelyIntersect_ValueNode_ptr_4ba3(
    lhs_map: *mut maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    rhs_map: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    func: *mut KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353,
) {
    DestructivelyMerge_ValueNode_ptr_d820(lhs_map, rhs_map, func, &mut rt::zeroed!(NeverKeepLhsOnly));
}

pub unsafe fn DestructivelyIntersect_ValueNode_ptr_a57b(
    lhs_map: *mut maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    rhs_map: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    func: *mut DefaultMergeFunc,
) {
    DestructivelyMerge_ValueNode_ptr_8217(lhs_map, rhs_map, func, &mut rt::zeroed!(NeverKeepLhsOnly));
}

// LINT.IfChange(LoopInvariantFacts)

/// Membership queries against a sorted ZoneSet, advanced in lock step with a
/// caller iterating its own sorted container: between Resets, keys must be
/// queried in ascending order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IgnoreListCursor<Key> {
    pub set_: *const ZoneSet<Key>,
    pub it_: __tree_const_iterator<Key, *mut __Cr___tree_node_c55ed<Key, Key>>,
    pub _of: std::marker::PhantomData<Key>,
}

impl<Key: Copy> IgnoreListCursor<Key> {
    #[inline]
    pub unsafe fn new(set: *const ZoneSet<Key>) -> Self {
        Self {
            set_: set,
            it_: set::<
                Key,
                __Cr_less_755af<Key>,
                ZoneAllocator<Key>,
                __Cr___tree_07227<
                    Key,
                    __Cr_less_755af<Key>,
                    ZoneAllocator<Key>,
                    ZoneAllocator<__Cr___tree_node_c55ed<Key, Key>>,
                >,
            >::__Cr_begin_const_02dad(
                set as *const set<
                    Key,
                    __Cr_less_755af<Key>,
                    ZoneAllocator<Key>,
                    __Cr___tree_07227<
                        Key,
                        __Cr_less_755af<Key>,
                        ZoneAllocator<Key>,
                        ZoneAllocator<__Cr___tree_node_c55ed<Key, Key>>,
                    >,
                >,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl IgnoreListCursor<tuple_ValueNode_ptr_i32> {
    #[inline]
    pub unsafe fn Contains_tuple_ValueNode_ptr_i32_ref(this: *mut Self, key: *const tuple_ValueNode_ptr_i32) -> bool {
        while __Cr_op_ne_T_T_76893::<
            tuple_ValueNode_ptr_i32,
            __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>,
        >((*this).it_, set_3e82::__Cr_end_const_c1a97((*this).set_ as *const set_3e82))
            && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                op_cmp_ValueNode_ptr_3f89(
                    __tree_const_iterator_9905::__Cr_op_deref_const_5e1ef(&raw const (*this).it_),
                    key,
                ),
                _CmpUnspecifiedParam { _empty: 0 },
            )
        {
            __tree_const_iterator_9905::op_inc(&raw mut (*this).it_);
        }
        __Cr_op_ne_T_T_76893::<
            tuple_ValueNode_ptr_i32,
            __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>,
        >((*this).it_, set_3e82::__Cr_end_const_c1a97((*this).set_ as *const set_3e82))
            && op_eq_ValueNode_ptr_51f4(
                __tree_const_iterator_9905::__Cr_op_deref_const_5e1ef(&raw const (*this).it_),
                key,
            )
    }
}

impl IgnoreListCursor<PropertyKey> {
    #[inline]
    pub unsafe fn Contains(this: *mut Self, key: *const PropertyKey) -> bool {
        while __Cr_op_ne_T_T_76893::<PropertyKey, __Cr___tree_node_c55ed<PropertyKey, PropertyKey>>(
            (*this).it_,
            set_PropertyKey_060a::__Cr_end_const_c1a97((*this).set_ as *const set_PropertyKey_060a),
        ) && (*__tree_const_iterator_PropertyKey_d7fb::__Cr_op_deref_const_5e1ef(&raw const (*this).it_))
            .op_lt(*key)
        {
            __tree_const_iterator_PropertyKey_d7fb::op_inc(&raw mut (*this).it_);
        }
        __Cr_op_ne_T_T_76893::<PropertyKey, __Cr___tree_node_c55ed<PropertyKey, PropertyKey>>(
            (*this).it_,
            set_PropertyKey_060a::__Cr_end_const_c1a97((*this).set_ as *const set_PropertyKey_060a),
        ) && (*__tree_const_iterator_PropertyKey_d7fb::__Cr_op_deref_const_5e1ef(&raw const (*this).it_)).op_eq(*key)
    }
}

impl IgnoreListCursor<*mut ValueNode> {
    #[inline]
    pub unsafe fn Contains_ValueNode_ptr_ref(this: *mut Self, key: *const *mut ValueNode) -> bool {
        while __Cr_op_ne_T_T_76893::<*mut ValueNode, __Cr___tree_node_c55ed<*mut ValueNode, *mut ValueNode>>(
            (*this).it_,
            set_ValueNode_ptr_02b1::__Cr_end_const_c1a97((*this).set_ as *const set_ValueNode_ptr_02b1),
        ) && *__tree_const_iterator_ValueNode_ptr_3da6::__Cr_op_deref_const_5e1ef(&raw const (*this).it_) < *key
        {
            __tree_const_iterator_ValueNode_ptr_3da6::op_inc(&raw mut (*this).it_);
        }
        __Cr_op_ne_T_T_76893::<*mut ValueNode, __Cr___tree_node_c55ed<*mut ValueNode, *mut ValueNode>>(
            (*this).it_,
            set_ValueNode_ptr_02b1::__Cr_end_const_c1a97((*this).set_ as *const set_ValueNode_ptr_02b1),
        ) && *__tree_const_iterator_ValueNode_ptr_3da6::__Cr_op_deref_const_5e1ef(&raw const (*this).it_) == *key
    }

    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        (*this).it_ = set_ValueNode_ptr_02b1::__Cr_begin_const_02dad((*this).set_ as *const set_ValueNode_ptr_02b1);
    }
}

/// Decides whether a cached property fact provably survives a loop whose
/// writes are summarized by `loop_effects`. StartKey must be called with
/// ascending keys, and ObjectInvariant with ascending objects per key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopInvariantPropertyFilter {
    pub loop_effects_: *const LoopEffects,
    pub keys_cleared_: IgnoreListCursor<PropertyKey>,
    pub objects_written_: IgnoreListCursor<*mut ValueNode>,
    pub aspects_: *const KnownNodeAspects,
    pub key_cleared_: bool,
    pub check_elements_transition_: bool,
}

impl LoopInvariantPropertyFilter {
    #[inline]
    pub unsafe fn new(
        loop_effects: *const LoopEffects,
        objects_written: *const ZoneSet<*mut ValueNode>,
        aspects: *const KnownNodeAspects,
    ) -> Self {
        Self {
            loop_effects_: loop_effects,
            keys_cleared_: IgnoreListCursor::<PropertyKey>::new(&raw const (*loop_effects).keys_cleared),
            objects_written_: IgnoreListCursor::<*mut ValueNode>::new(objects_written),
            aspects_: aspects,
            key_cleared_: false,
            check_elements_transition_: false,
        }
    }

    #[inline]
    pub unsafe fn StartKey(this: *mut Self, key: PropertyKey) -> bool {
        (*this).key_cleared_ =
            IgnoreListCursor::<PropertyKey>::Contains(&raw mut (*this).keys_cleared_, &raw const key);
        (*this).check_elements_transition_ =
            (*(*this).loop_effects_).elements_kind_transitioned && key.op_eq(PropertyKey::Elements());
        IgnoreListCursor::<*mut ValueNode>::Reset(&raw mut (*this).objects_written_);
        !(*this).key_cleared_
    }

    #[inline]
    pub unsafe fn ObjectInvariant(this: *mut Self, obj: *mut ValueNode) -> bool {
        if (*this).key_cleared_ {
            return false;
        }
        if IgnoreListCursor::<*mut ValueNode>::Contains_ValueNode_ptr_ref(
            &raw mut (*this).objects_written_,
            &raw const obj,
        ) {
            return false;
        }
        if (*this).check_elements_transition_
            && KnownNodeAspects::TryGetInfoWithFreshMaps((*this).aspects_, obj).is_null()
        {
            return false;
        }
        true
    }
}

// LINT.ThenChange(:IsCompatibleWithLoopHeader)

/// Takes two ordered maps and ensures that every element in `as` is
///  * also present in `bs` and
///  * `Compare(a, b)` holds for each value.
pub unsafe fn AspectIncludes_1b66(
    as_: *const maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    bs: *const maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    Compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>,
    IsEmpty: MaybeNullAspectIncludes_20ac_Lambda,
) -> bool {
    maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::Includes_fn_Lambda(as_, bs, Compare, IsEmpty)
}

pub unsafe fn AspectIncludes_9d3c(
    as_: *const KnaMap_PropertyKey_959f,
    bs: *const KnaMap_PropertyKey_959f,
    Compare: *const KnownNodeAspects_IsCompatibleWithLoopHeader_Lambda,
    IsEmpty: MaybeEmptyAspectIncludes_4200_Lambda,
) -> bool {
    KnaMap_PropertyKey_959f::Includes_Lambda_Lambda(as_, bs, Compare, IsEmpty)
}

pub unsafe fn AspectIncludes_40e9(
    as_: *const KnaMap_ValueNode_ptr_NodeInfo,
    bs: *const KnaMap_ValueNode_ptr_NodeInfo,
    Compare: Option<unsafe fn(*const NodeInfo, *const NodeInfo) -> bool>,
    IsEmpty: Option<unsafe fn(*const NodeInfo) -> bool>,
) -> bool {
    KnaMap_ValueNode_ptr_NodeInfo::Includes_fn_fn(as_, bs, Compare, IsEmpty)
}

pub unsafe fn AspectIncludes_fd87(
    as_: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    bs: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    Compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>,
    IsEmpty: *mut rt::c_void,
) -> bool {
    <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::Includes_fn_mutrtcvoid(
        as_,
        bs,
        Compare,
        std::ptr::null_mut::<rt::c_void>(),
    )
}

/// Same as above but allows `as` to contain empty collections as values, which
/// do not need to be present in `bs`.
pub unsafe fn MaybeEmptyAspectIncludes_4200(
    as_: *const KnaMap_PropertyKey_959f,
    bs: *const KnaMap_PropertyKey_959f,
    Compare: *const KnownNodeAspects_IsCompatibleWithLoopHeader_Lambda,
) -> bool {
    AspectIncludes_9d3c(as_, bs, Compare, MaybeEmptyAspectIncludes_4200_Lambda { _empty: 0 })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeEmptyAspectIncludes_4200_Lambda {
    pub _empty: u8,
}

impl MaybeEmptyAspectIncludes_4200_Lambda {
    #[inline]
    pub unsafe fn call_17b0(this: *const Self, x: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>) -> bool {
        <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::empty(x)
    }
}

pub unsafe fn MaybeNullAspectIncludes_20ac(
    as_: *const maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    bs: *const maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    Compare: Option<unsafe fn(*mut ValueNode, *mut ValueNode) -> bool>,
) -> bool {
    AspectIncludes_1b66(as_, bs, Compare, MaybeNullAspectIncludes_20ac_Lambda { _empty: 0 })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeNullAspectIncludes_20ac_Lambda {
    pub _empty: u8,
}

impl MaybeNullAspectIncludes_20ac_Lambda {
    #[inline]
    pub unsafe fn call_ValueNode_ptr(this: *const Self, x: *mut ValueNode) -> bool { x.is_null() }
}

pub unsafe fn LoopHeaderCompatibleWithBackEdge(loop_header: *const NodeInfo, backedge: *const NodeInfo) -> bool {
    // TODO(428667907): Ideally we should bail out early for the kNone type.
    if !NodeTypeIs(NodeInfo::type_(backedge), NodeInfo::type_(loop_header), node_type_is_variant::kAllowNone) {
        return false;
    }
    if NodeInfo::possible_maps_are_known(loop_header) && NodeInfo::any_map_is_unstable(loop_header) {
        if !NodeInfo::possible_maps_are_known(backedge) {
            return false;
        }
        if !NodeInfo::maps_are_stale(loop_header) && NodeInfo::maps_are_stale(backedge) {
            return false;
        }
        if !(*NodeInfo::possible_maps(loop_header)).contains::<ObjectData>(*NodeInfo::possible_maps(backedge)) {
            return false;
        }
    }
    true
}

pub unsafe fn NodeInfoIsEmpty(info: *const NodeInfo) -> bool {
    NodeInfo::type_(info) == node_type::kUnknown && !NodeInfo::possible_maps_are_known(info)
}

pub unsafe fn NodeInfoTypeIs(before: *const NodeInfo, after: *const NodeInfo) -> bool {
    // TODO(428667907): Ideally we should bail out early for the kNone type.
    NodeTypeIs(NodeInfo::type_(after), NodeInfo::type_(before), node_type_is_variant::kAllowNone)
}

pub unsafe fn SameValue(before: *mut ValueNode, after: *mut ValueNode) -> bool {
    // Nodes from loop headers can contain identities since the KnownNodeAspects
    // constructor used in CloneForLoopHeader does not unwrap them.
    before == after || (!before.is_null() && ValueNode::UnwrapIdentities(before) == after)
}

impl NodeInfo {
    pub unsafe fn TraceSetPossibleMaps(
        known_node_aspects: *const KnownNodeAspects,
        node_info: *const Self,
        possible_maps: *const ZoneCompactSet<MapRef>,
    ) {
        rt::check!((*v8_flags.p()).trace_maglev_kna.to_bool(), V8_Fatal, c"v8_flags.trace_maglev_kna");
        let node = KnownNodeAspects::FindNode(known_node_aspects, node_info);
        rt::check!(!node.is_null(), V8_Fatal, c"(node) != nullptr");
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_PrintNodeLabel_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(cout.p(), *kGreen.p()),
                        c"[KNA] Set maps: ".as_ptr(),
                    ),
                    &PrintNodeLabel::new(&raw const (*node).base.base),
                ),
                c" ".as_ptr(),
            ),
            *kReset.p(),
        );
        PrintPossibleMaps(cout.p(), possible_maps);
        ostream::__Cr_op_shl_fn_54236(cout.p(), Some(endl_i8_char_traits_i8));
    }
}

impl KnownNodeAspects {
    /// Note: `KnaMap::CanSkipSharedRange` skips shared roots and leaves during
    /// `DestructivelyIntersect` based on the survival and side-effect invariants of
    /// the merge callbacks below; keep `CanSkipSharedRange` in sync if these
    /// callbacks change.
    /// LINT.IfChange(KnaMergeSkipShared)
    pub unsafe fn Merge(this: *mut Self, other: *const Self, mut zone: *mut Zone) {
        let mut side_effects_require_invalidation = false;
        DestructivelyIntersect_ValueNode_ptr_NodeInfo_Lambda(
            &raw mut (*this).node_infos_,
            &raw const (*other).node_infos_,
            &mut KnownNodeAspects_Merge_Lambda_261 {
                zone: &raw mut zone,
                side_effects_require_invalidation: &raw mut side_effects_require_invalidation,
            },
        );
        if (*this).effect_epoch_ != (*other).effect_epoch_ {
            (*this).effect_epoch_ = (*this).effect_epoch_.max((*other).effect_epoch_).wrapping_add(1);
        }
        DestructivelyIntersect_u32_AvailableExpression_Lambda(
            &raw mut (*this).available_expressions_,
            &raw const (*other).available_expressions_,
            &mut KnownNodeAspects_Merge_Lambda_274 { this_: this },
        );
        (*this).side_effects_require_invalidation_ = side_effects_require_invalidation;
        let mut merge_loaded_properties = KnownNodeAspects_Merge_Lambda_289 { _empty: 0 };
        DestructivelyIntersect_PropertyKey_8150(
            &raw mut (*this).loaded_constant_properties_,
            &raw const (*other).loaded_constant_properties_,
            &raw mut merge_loaded_properties,
        );
        DestructivelyIntersect_PropertyKey_8150(
            &raw mut (*this).loaded_properties_,
            &raw const (*other).loaded_properties_,
            &raw mut merge_loaded_properties,
        );
        DestructivelyIntersect_c5de(
            &raw mut (*this).loaded_tagged_keyed_properties_,
            &raw const (*other).loaded_tagged_keyed_properties_,
            &mut rt::zeroed!(DefaultMergeFunc),
        );
        DestructivelyIntersect_af34(
            &raw mut (*this).loaded_context_constants_,
            &raw const (*other).loaded_context_constants_,
            &mut rt::zeroed!(DefaultMergeFunc),
        );
        (*this).may_have_aliasing_contexts_ = Self::ContextSlotLoadsAliasMerge(
            (*this).may_have_aliasing_contexts_,
            Self::may_have_aliasing_contexts(other),
        );
        DestructivelyIntersect_af34(
            &raw mut (*this).loaded_context_slots_,
            &raw const (*other).loaded_context_slots_,
            &mut rt::zeroed!(DefaultMergeFunc),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_Merge_Lambda_261 {
    pub zone: *mut *mut Zone,
    pub side_effects_require_invalidation: *mut bool,
}

impl KnownNodeAspects_Merge_Lambda_261 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode, lhs: *mut NodeInfo, rhs: *const NodeInfo) -> bool {
        if (*v8_flags.p()).trace_maglev_kna.to_bool() {
            TraceMerge(node, lhs, rhs);
        }
        NodeInfo::MergeWith(lhs, rhs, *(*this).zone, (*this).side_effects_require_invalidation);
        !NodeInfo::no_info_available(lhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_Merge_Lambda_274 {
    pub this_: *mut KnownNodeAspects,
}

impl KnownNodeAspects_Merge_Lambda_274 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        hash: u32,
        lhs: KnownNodeAspects_AvailableExpression,
        rhs: *const KnownNodeAspects_AvailableExpression,
    ) -> bool {
        !NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(lhs.node)
            && lhs.node == (*rhs).node
            && lhs.effect_epoch >= (*(*this).this_).effect_epoch_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_Merge_Lambda_289 {
    pub _empty: u8,
}

impl KnownNodeAspects_Merge_Lambda_289 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: PropertyKey,
        lhs: *mut maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        rhs: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    ) -> bool {
        // Loaded properties are maps of maps, so just do the destructive
        // intersection recursively.
        DestructivelyIntersect_ValueNode_ptr_a57b(lhs, rhs, &mut rt::zeroed!(DefaultMergeFunc));
        !<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::empty(lhs)
    }
}

impl KnownNodeAspects {
    // LINT.ThenChange(maglev-kna-map.h:KnaMergeSkipShared)

    /// Loop-header variant of Merge. The forward (LHS) predecessor dominates the
    /// loop body, so its facts hold throughout the loop: keep them instead of
    /// intersecting with the backedge by pointer equality (which drops the
    /// loop-invariant values the peeler cloned), invalidating only what the loop
    /// body can change.
    pub unsafe fn MergeForLoop(
        this: *mut Self,
        backedge: *const Self,
        zone: *mut Zone,
        mut loop_effects: *const LoopEffects,
        mut loop_has_effects: bool,
    ) {
        if (*this).side_effects_require_invalidation_
            && (loop_effects.is_null()
                || (*loop_effects).unstable_aspects_cleared
                || (*loop_effects).elements_kind_transitioned)
        {
            Self::OnSideEffect(this);
        }
        // TODO(jgruber): Recompute loop effects after lazy inlining, which can
        // replace effectful calls with pure operations.
        if loop_has_effects {
            Self::increment_effect_epoch(this);
        }
        <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::maglev_EraseIf_Lambda_Lambda_ref_382_0561e(
            &raw mut (*this).available_expressions_,
            &mut KnownNodeAspects_MergeForLoop_Lambda_329 { loop_has_effects: &raw mut loop_has_effects, this_: this },
        );
        let keep_invariant_loads = !loop_effects.is_null() && !(*loop_effects).unstable_aspects_cleared;
        let mut same_load = KnownNodeAspects_MergeForLoop_Lambda_345 { _empty: 0 };
        let mut merge_constant_properties = KnownNodeAspects_MergeForLoop_Lambda_350 { same_load: &raw mut same_load };
        rt::local!(objects_written, ZoneSet<*mut ValueNode>);
        <ZoneSet<*mut ValueNode>>::ctor(objects_written, zone);
        let _objects_written = rt::guard(objects_written);
        if keep_invariant_loads {
            let mut begin_1 =
                set_ValueNode_ptr_02b1::__Cr_begin_const_02dad(&raw const (*loop_effects).objects_written.base);
            let end_1 = set_ValueNode_ptr_02b1::__Cr_end_const_c1a97(&raw const (*loop_effects).objects_written.base);
            while __Cr_op_ne_T_T_76893::<*mut ValueNode, __Cr___tree_node_c55ed<*mut ValueNode, *mut ValueNode>>(
                begin_1, end_1,
            ) {
                let obj = *__tree_const_iterator_ValueNode_ptr_3da6::__Cr_op_deref_const_5e1ef(&raw const begin_1);
                set_ValueNode_ptr_02b1::insert_ValueNode_ptr_ref(
                    objects_written as *mut set_ValueNode_ptr_02b1,
                    &mut ValueNode::UnwrapIdentities(obj),
                );
                __tree_const_iterator_ValueNode_ptr_3da6::op_inc(&raw mut begin_1);
            }
        }
        let mut filter = __Cr_optional_695cf::<
            LoopInvariantPropertyFilter,
            __optional_move_base_LoopInvariantPropertyFilter_1,
        >::__Cr_new_9b70d();
        if keep_invariant_loads {
            __Cr_optional_695cf::<LoopInvariantPropertyFilter, __optional_move_base_LoopInvariantPropertyFilter_1>::emplace_daf2(&raw mut filter, &raw mut loop_effects, objects_written, &mut { this });
        }
        let mut entry_invariant = KnownNodeAspects_MergeForLoop_Lambda_368 { filter: &raw mut filter };
        let mut keep_forward_fact =
            KnownNodeAspects_MergeForLoop_Lambda_371 { entry_invariant: &raw mut entry_invariant };
        let mut merge_object_fact = KnownNodeAspects_MergeForLoop_Lambda_375 {
            entry_invariant: &raw mut entry_invariant,
            same_load: &raw mut same_load,
        };
        let mut merge_properties_of_key = KnownNodeAspects_MergeForLoop_Lambda_381 {
            filter: &raw mut filter,
            merge_object_fact: &raw mut merge_object_fact,
            keep_forward_fact: &raw mut keep_forward_fact,
        };
        let mut keep_forward_properties_of_key = KnownNodeAspects_MergeForLoop_Lambda_387 {
            filter: &raw mut filter,
            keep_forward_fact: &raw mut keep_forward_fact,
        };
        DestructivelyIntersect_PropertyKey_c8c3(
            &raw mut (*this).loaded_constant_properties_,
            &raw const (*backedge).loaded_constant_properties_,
            &raw mut merge_constant_properties,
        );
        // The forward predecessor dominates the loop body and the loop effects
        // summarize every write in the body, so a forward fact provably untouched
        // by the loop is kept even without a matching backedge entry.
        DestructivelyMerge_PropertyKey_0894(
            &raw mut (*this).loaded_properties_,
            &raw const (*backedge).loaded_properties_,
            &raw mut merge_properties_of_key,
            &raw mut keep_forward_properties_of_key,
        );
        DestructivelyIntersect_c5de(
            &raw mut (*this).loaded_tagged_keyed_properties_,
            &raw const (*backedge).loaded_tagged_keyed_properties_,
            &mut rt::zeroed!(DefaultMergeFunc),
        );
        DestructivelyIntersect_448f(
            &raw mut (*this).loaded_context_constants_,
            &raw const (*backedge).loaded_context_constants_,
            &mut KnownNodeAspects_MergeForLoop_Lambda_407 { same_load: &raw mut same_load },
        );
        (*this).may_have_aliasing_contexts_ = Self::ContextSlotLoadsAliasMerge(
            (*this).may_have_aliasing_contexts_,
            Self::may_have_aliasing_contexts(backedge),
        );
        let context_stores_may_alias =
            (*this).may_have_aliasing_contexts_ != known_node_aspects_context_slot_loads_alias::kNever;
        let mut slot_written = optional_c414::__Cr_new_9b70d();
        if keep_invariant_loads && !(*loop_effects).may_have_aliasing_contexts {
            optional_c414::emplace_f74f(&raw mut slot_written, &raw const (*loop_effects).context_slot_written);
        }
        let mut context_slot_invariant = KnownNodeAspects_MergeForLoop_Lambda_418 {
            slot_written: &raw mut slot_written,
            context_stores_may_alias: &raw const context_stores_may_alias,
            loop_effects: &raw mut loop_effects,
        };
        // TODO(victorgomes): Like loaded_properties_ above, an invariant forward
        // context slot could be kept without a backedge witness.
        DestructivelyIntersect_4239(
            &raw mut (*this).loaded_context_slots_,
            &raw const (*backedge).loaded_context_slots_,
            &mut KnownNodeAspects_MergeForLoop_Lambda_431 {
                context_slot_invariant: &raw mut context_slot_invariant,
                same_load: &raw mut same_load,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_MergeForLoop_Lambda_329 {
    pub loop_has_effects: *mut bool,
    pub this_: *mut KnownNodeAspects,
}

impl KnownNodeAspects_MergeForLoop_Lambda_329 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: u32, expr: KnownNodeAspects_AvailableExpression) -> bool {
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(expr.node) {
            return true;
        }
        if expr.effect_epoch == KnownNodeAspects::kEffectEpochForPureInstructions {
            return false;
        }
        // The graph builder's backedge epoch is not comparable with the recomputed
        // forward epoch. loop_has_effects was determined during graph building.
        if *(*this).loop_has_effects {
            return true;
        }
        expr.effect_epoch < (*(*this).this_).effect_epoch_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_MergeForLoop_Lambda_345 {
    pub _empty: u8,
}

impl KnownNodeAspects_MergeForLoop_Lambda_345 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: *mut ValueNode, rhs: *mut ValueNode) -> bool {
        !lhs.is_null()
            && !rhs.is_null()
            && NodeBase::IsStructurallyEqualTo(
                &raw const (*ValueNode::UnwrapIdentities(lhs)).base.base,
                &raw const (*ValueNode::UnwrapIdentities(rhs)).base.base,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_MergeForLoop_Lambda_350 {
    pub same_load: *mut KnownNodeAspects_MergeForLoop_Lambda_345,
}

impl KnownNodeAspects_MergeForLoop_Lambda_350 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: PropertyKey,
        lhs: *mut maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        rhs: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    ) -> bool {
        DestructivelyIntersect_ValueNode_ptr_4ba3(
            lhs,
            rhs,
            &mut KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353 { same_load: (*this).same_load },
        );
        !<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::empty(lhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353 {
    pub same_load: *mut KnownNodeAspects_MergeForLoop_Lambda_345,
}

impl KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_353 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, l: *mut ValueNode, r: *mut ValueNode) -> bool {
        l == r || KnownNodeAspects_MergeForLoop_Lambda_345::call((*this).same_load, l, r)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_MergeForLoop_Lambda_368 {
    pub filter:
        *mut __Cr_optional_695cf<LoopInvariantPropertyFilter, __optional_move_base_LoopInvariantPropertyFilter_1>,
}

impl KnownNodeAspects_MergeForLoop_Lambda_368 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode) -> bool {
        __optional_storage_base_LoopInvariantPropertyFilter::__Cr_has_value_const_8f61d(&raw const (*(*this).filter).base.base.base.base.base) && LoopInvariantPropertyFilter::ObjectInvariant(__Cr_optional_695cf::<LoopInvariantPropertyFilter, __optional_move_base_LoopInvariantPropertyFilter_1>::__Cr_op_arrow_27cff((*this).filter), obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_MergeForLoop_Lambda_371 {
    pub entry_invariant: *mut KnownNodeAspects_MergeForLoop_Lambda_368,
}

impl KnownNodeAspects_MergeForLoop_Lambda_371 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, l: *mut *mut ValueNode) -> bool {
        if !(*l).is_null() {
            *l = ValueNode::UnwrapIdentities(*l);
        }
        !(*l).is_null() && KnownNodeAspects_MergeForLoop_Lambda_368::call((*this).entry_invariant, obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_MergeForLoop_Lambda_375 {
    pub entry_invariant: *mut KnownNodeAspects_MergeForLoop_Lambda_368,
    pub same_load: *mut KnownNodeAspects_MergeForLoop_Lambda_345,
}

impl KnownNodeAspects_MergeForLoop_Lambda_375 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, l: *mut *mut ValueNode, mut r: *mut ValueNode) -> bool {
        if !(*l).is_null() {
            *l = ValueNode::UnwrapIdentities(*l);
        }
        if !r.is_null() {
            r = ValueNode::UnwrapIdentities(r);
        }
        if r.is_null() {
            return !(*l).is_null() && KnownNodeAspects_MergeForLoop_Lambda_368::call((*this).entry_invariant, obj);
        }
        *l == r
            || (KnownNodeAspects_MergeForLoop_Lambda_368::call((*this).entry_invariant, obj)
                && KnownNodeAspects_MergeForLoop_Lambda_345::call((*this).same_load, *l, r))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_MergeForLoop_Lambda_381 {
    pub filter:
        *mut __Cr_optional_695cf<LoopInvariantPropertyFilter, __optional_move_base_LoopInvariantPropertyFilter_1>,
    pub merge_object_fact: *mut KnownNodeAspects_MergeForLoop_Lambda_375,
    pub keep_forward_fact: *mut KnownNodeAspects_MergeForLoop_Lambda_371,
}

impl KnownNodeAspects_MergeForLoop_Lambda_381 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: PropertyKey,
        lhs: *mut maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        rhs: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    ) -> bool {
        if __Cr_optional_695cf::<LoopInvariantPropertyFilter, __optional_move_base_LoopInvariantPropertyFilter_1>::__Cr_to_bool_const_f2ef7((*this).filter) {
            LoopInvariantPropertyFilter::StartKey(__Cr_optional_695cf::<LoopInvariantPropertyFilter, __optional_move_base_LoopInvariantPropertyFilter_1>::__Cr_op_arrow_27cff((*this).filter), key);
        }
        DestructivelyMerge_ValueNode_ptr_6cba(lhs, rhs, (*this).merge_object_fact, (*this).keep_forward_fact);
        !<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::empty(lhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_MergeForLoop_Lambda_387 {
    pub filter:
        *mut __Cr_optional_695cf<LoopInvariantPropertyFilter, __optional_move_base_LoopInvariantPropertyFilter_1>,
    pub keep_forward_fact: *mut KnownNodeAspects_MergeForLoop_Lambda_371,
}

impl KnownNodeAspects_MergeForLoop_Lambda_387 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: PropertyKey,
        lhs: *mut maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    ) -> bool {
        if !__Cr_optional_695cf::<LoopInvariantPropertyFilter, __optional_move_base_LoopInvariantPropertyFilter_1>::__Cr_to_bool_const_f2ef7((*this).filter) || !LoopInvariantPropertyFilter::StartKey(__Cr_optional_695cf::<LoopInvariantPropertyFilter, __optional_move_base_LoopInvariantPropertyFilter_1>::__Cr_op_arrow_27cff((*this).filter), key) {
            return false;
        }
        <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::maglev_EraseIf_Lambda_Lambda_ref_382_ceac1(
            lhs,
            &mut KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_390 { keep_forward_fact: (*this).keep_forward_fact },
        );
        !<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::empty(lhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_390 {
    pub keep_forward_fact: *mut KnownNodeAspects_MergeForLoop_Lambda_371,
}

impl KnownNodeAspects_MergeForLoop_Lambda_call_Lambda_390 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, val: *mut *mut ValueNode) -> bool {
        !KnownNodeAspects_MergeForLoop_Lambda_371::call((*this).keep_forward_fact, obj, val)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_MergeForLoop_Lambda_407 {
    pub same_load: *mut KnownNodeAspects_MergeForLoop_Lambda_345,
}

impl KnownNodeAspects_MergeForLoop_Lambda_407 {
    #[inline]
    pub unsafe fn call_tuple_ValueNode_ptr_i32(
        this: *const Self,
        key: tuple_ValueNode_ptr_i32,
        l: *mut ValueNode,
        r: *mut ValueNode,
    ) -> bool {
        l == r || KnownNodeAspects_MergeForLoop_Lambda_345::call((*this).same_load, l, r)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_MergeForLoop_Lambda_418 {
    pub slot_written: *mut optional_c414,
    pub context_stores_may_alias: *const bool,
    pub loop_effects: *mut *const LoopEffects,
}

impl KnownNodeAspects_MergeForLoop_Lambda_418 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *const tuple_ValueNode_ptr_i32) -> bool {
        if !__optional_storage_base_b722::__Cr_has_value_const_8f61d(
            &raw const (*(*this).slot_written).base.base.base.base.base,
        ) {
            return false;
        }
        if IgnoreListCursor::<tuple_ValueNode_ptr_i32>::Contains_tuple_ValueNode_ptr_i32_ref(
            optional_c414::__Cr_op_arrow_27cff((*this).slot_written),
            key,
        ) {
            return false;
        }
        if *(*this).context_stores_may_alias
            && LoopEffects::WritesContextSlotOffset(*(*this).loop_effects, *get_i32_ValueNode_ptr_i32(key))
        {
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_MergeForLoop_Lambda_431 {
    pub context_slot_invariant: *mut KnownNodeAspects_MergeForLoop_Lambda_418,
    pub same_load: *mut KnownNodeAspects_MergeForLoop_Lambda_345,
}

impl KnownNodeAspects_MergeForLoop_Lambda_431 {
    #[inline]
    pub unsafe fn call_tuple_ValueNode_ptr_i32(
        this: *const Self,
        key: tuple_ValueNode_ptr_i32,
        l: *mut ValueNode,
        r: *mut ValueNode,
    ) -> bool {
        l == r
            || (KnownNodeAspects_MergeForLoop_Lambda_418::call((*this).context_slot_invariant, &raw const key)
                && KnownNodeAspects_MergeForLoop_Lambda_345::call((*this).same_load, l, r))
    }
}

impl KnownNodeAspects {
    pub unsafe fn RemapPropertyAndContextNodes_0_Lambda_ref(
        this: *mut Self,
        remap: *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
    ) {
        let remap_loaded_properties = KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_442 { remap };
        KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_442::call(
            &raw const remap_loaded_properties,
            &raw mut (*this).loaded_properties_,
        );
        KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_442::call(
            &raw const remap_loaded_properties,
            &raw mut (*this).loaded_constant_properties_,
        );
        KnaMap_58f6::maglev_RemapKeys_Lambda_Lambda_ref_372_37bb0(
            &raw mut (*this).loaded_tagged_keyed_properties_,
            &mut KnownNodeAspects_RemapPropertyAndContextNodes_Lambda::<
                false,
                *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
            > {
                remap,
            },
        );
        let remap_context_slots = KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_459 { remap };
        KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_459::call(
            &raw const remap_context_slots,
            &raw mut (*this).loaded_context_constants_,
        );
        KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_459::call(
            &raw const remap_context_slots,
            &raw mut (*this).loaded_context_slots_,
        );
    }

    pub unsafe fn RemapPropertyAndContextNodes_1_Lambda_ref(
        this: *mut Self,
        remap: *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
    ) {
        let mut remap_value = KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438 { remap };
        let remap_loaded_properties = KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_442 {
            remap,
            remap_value: &raw mut remap_value,
        };
        KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_442::call(
            &raw const remap_loaded_properties,
            &raw mut (*this).loaded_properties_,
        );
        KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_442::call(
            &raw const remap_loaded_properties,
            &raw mut (*this).loaded_constant_properties_,
        );
        KnaMap_58f6::maglev_RemapKeys_Lambda_Lambda_ref_372_498c6(
            &raw mut (*this).loaded_tagged_keyed_properties_,
            &mut KnownNodeAspects_RemapPropertyAndContextNodes_Lambda::<
                true,
                *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
            > {
                remap,
            },
        );
        KnaMap_58f6::MutateValues(&raw mut (*this).loaded_tagged_keyed_properties_, &raw mut remap_value);
        let remap_context_slots = KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_459 {
            remap,
            remap_value: &raw mut remap_value,
        };
        KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_459::call(
            &raw const remap_context_slots,
            &raw mut (*this).loaded_context_constants_,
        );
        KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_459::call(
            &raw const remap_context_slots,
            &raw mut (*this).loaded_context_slots_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438 {
    pub remap: *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
}

impl KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438 {
    #[inline]
    pub unsafe fn call<auto_1: Copy>(this: *const Self, p1: *const auto_1, value: *mut *mut ValueNode) {
        *value = KnownNodeAspects_RemapLoopHeaderPhis_Lambda::call((*this).remap, *value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_442 {
    pub remap: *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_442 {
    pub remap: *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
    pub remap_value: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438,
}

impl KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_442 {
    #[inline]
    pub unsafe fn call(this: *const Self, map: *mut KnaMap_PropertyKey_959f) {
        KnaMap_PropertyKey_959f::maglev_MutateValues_Lambda_Lambda_ref_340_23dc9(
            map,
            &mut KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_call_Lambda { remap: (*this).remap },
        );
    }
}

impl KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_442 {
    #[inline]
    pub unsafe fn call(this: *const Self, map: *mut KnaMap_PropertyKey_959f) {
        KnaMap_PropertyKey_959f::maglev_MutateValues_Lambda_Lambda_ref_340_16bf1(
            map,
            &mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_call_Lambda {
                remap: (*this).remap,
                remap_value: (*this).remap_value,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_call_Lambda {
    pub remap: *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_call_Lambda {
    pub remap: *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
    pub remap_value: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438,
}

impl KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: PropertyKey,
        objects: *mut maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    ) {
        <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::maglev_RemapKeys_Lambda_ref_Lambda_ref_372_904ab(
            objects,
            (*this).remap,
        );
    }
}

impl KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: PropertyKey,
        objects: *mut maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    ) {
        <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::maglev_RemapKeys_Lambda_ref_Lambda_ref_372_d2d46(
            objects,
            (*this).remap,
        );
        <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::MutateValues_Lambda_ref(objects, (*this).remap_value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_RemapPropertyAndContextNodes_Lambda<const kRemapValues: bool, RemapFn> {
    pub remap: RemapFn,
}

impl
    KnownNodeAspects_RemapPropertyAndContextNodes_Lambda<
        false,
        *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
    >
{
    #[inline]
    pub unsafe fn maglev_call_pair_ValueNode_ptr_ValueNode_ptr_const_06934(
        this: *const Self,
        key: pair<*mut ValueNode, *mut ValueNode>,
    ) -> pair<*mut ValueNode, *mut ValueNode> {
        __Cr_make_pair_T_T_525_9be21::<*mut ValueNode, *mut ValueNode>(
            KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470::call((*this).remap, key.first),
            KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470::call((*this).remap, key.second),
        )
    }
}

impl KnownNodeAspects_RemapPropertyAndContextNodes_Lambda<true, *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda> {
    #[inline]
    pub unsafe fn maglev_call_pair_ValueNode_ptr_ValueNode_ptr_const_a6e81(
        this: *const Self,
        key: pair<*mut ValueNode, *mut ValueNode>,
    ) -> pair<*mut ValueNode, *mut ValueNode> {
        __Cr_make_pair_T_T_525_9be21::<*mut ValueNode, *mut ValueNode>(
            KnownNodeAspects_RemapLoopHeaderPhis_Lambda::call((*this).remap, key.first),
            KnownNodeAspects_RemapLoopHeaderPhis_Lambda::call((*this).remap, key.second),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_459 {
    pub remap: *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_459 {
    pub remap: *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
    pub remap_value: *mut KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_438,
}

impl KnownNodeAspects_RemapPropertyAndContextNodes_0_Lambda_ref_Lambda_459 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *mut maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>) {
        maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::maglev_RemapKeys_Lambda_Lambda_ref_372_aba25(
            m,
            &mut KnownNodeAspects_RemapPropertyAndContextNodes_Lambda_call_Lambda::<
                false,
                *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
            > {
                remap: (*this).remap,
            },
        );
    }
}

impl KnownNodeAspects_RemapPropertyAndContextNodes_1_Lambda_ref_Lambda_459 {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *mut maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>) {
        maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::maglev_RemapKeys_Lambda_Lambda_ref_372_7a633(
            m,
            &mut KnownNodeAspects_RemapPropertyAndContextNodes_Lambda_call_Lambda::<
                true,
                *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
            > {
                remap: (*this).remap,
            },
        );
        maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::MutateValues(m, (*this).remap_value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_RemapPropertyAndContextNodes_Lambda_call_Lambda<const kRemapValues: bool, RemapFn> {
    pub remap: RemapFn,
}

impl
    KnownNodeAspects_RemapPropertyAndContextNodes_Lambda_call_Lambda<
        false,
        *mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470,
    >
{
    #[inline]
    pub unsafe fn maglev_call_tuple_ValueNode_ptr_i32_ref_const_55323(
        this: *const Self,
        key: *const tuple_ValueNode_ptr_i32,
    ) -> tuple_ValueNode_ptr_i32 {
        tuple_ValueNode_ptr_i32::new_ValueNode_ptr_ref(
            KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470::call(
                (*this).remap,
                *get_0_ValueNode_ptr_i32_1094(key),
            ),
            *get_1_ValueNode_ptr_i32_1094(key),
        )
    }
}

impl
    KnownNodeAspects_RemapPropertyAndContextNodes_Lambda_call_Lambda<
        true,
        *mut KnownNodeAspects_RemapLoopHeaderPhis_Lambda,
    >
{
    #[inline]
    pub unsafe fn maglev_call_tuple_ValueNode_ptr_i32_ref_const_02170(
        this: *const Self,
        key: *const tuple_ValueNode_ptr_i32,
    ) -> tuple_ValueNode_ptr_i32 {
        tuple_ValueNode_ptr_i32::new_ValueNode_ptr_ref(
            KnownNodeAspects_RemapLoopHeaderPhis_Lambda::call((*this).remap, *get_0_ValueNode_ptr_i32_1094(key)),
            *get_1_ValueNode_ptr_i32_1094(key),
        )
    }
}

impl KnownNodeAspects {
    /// Unwraps identities and single-input phis in the node-valued keys of the
    /// aspect maps (node_infos_ keys, loaded-property object keys and context-slot
    /// context keys), rebuilding them and combining node_infos entries whose keys
    /// collide afterwards. Used at loop headers to normalize the cached backedge
    /// KNA before merging it into the forward KNA.
    pub unsafe fn UnwrapIdentitiesAndPhisInKeys(this: *mut Self) {
        let mut unwrap = KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470 { _empty: 0 };
        // node_infos_ is keyed by value node.
        // TODO(victorgomes): MergeForLoop no longer reads backedge node_infos_.
        // Remove this in a follow-up along with an invariant check (e.g. drop
        // node_infos_ and available_expressions_ from the saved backedge KNA and
        // DCHECK it in MergeForLoop).
        KnaMap_ValueNode_ptr_NodeInfo::maglev_RemapKeys_Lambda_ref_Lambda_Lambda_ref_Lambda_ref_351_13298(
            &raw mut (*this).node_infos_,
            &raw mut unwrap,
            &mut KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_479 { _empty: 0 },
        );
        // Values are left as-is (the merge already unwraps identities on value
        // comparison, and available_expressions_ is not remapped at all).
        // kRemapValues=
        Self::RemapPropertyAndContextNodes_0_Lambda_ref(this, &raw mut unwrap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470 {
    pub _empty: u8,
}

impl KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_470 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) -> *mut ValueNode {
        if node.is_null() { std::ptr::null_mut::<ValueNode>() } else { ValueNode::UnwrapIdentitiesAndPhis(node) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_479 {
    pub _empty: u8,
}

impl KnownNodeAspects_UnwrapIdentitiesAndPhisInKeys_Lambda_479 {
    #[inline]
    pub unsafe fn call(this: *const Self, dst: *mut NodeInfo, src: *const NodeInfo) {
        // A phi and its single input normalize to the same node; both entries
        // then describe the same value, so combine their facts.
        NodeInfo::CombineSameValueFrom(dst, src);
    }
}

impl KnownNodeAspects {
    /// Rewrites references to replaced loop-header phis (keys and cached values)
    /// in a peeled loop's saved backedge KNA before the old phis are overwritten
    /// with identities to the peel-exit-merge phis.
    pub unsafe fn RemapLoopHeaderPhis(
        this: *mut Self,
        replacements: *const ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq,
    ) {
        if raw_hash_set_20a8::empty(&raw const (*replacements).base.base.base) {
            return;
        }
        let mut remap = KnownNodeAspects_RemapLoopHeaderPhis_Lambda { replacements };
        // MergeForLoop only reads the property and context maps from the saved
        // backedge KNA (not node_infos_ or available_expressions_).
        // kRemapValues=
        Self::RemapPropertyAndContextNodes_1_Lambda_ref(this, &raw mut remap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_RemapLoopHeaderPhis_Lambda {
    pub replacements: *const ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq,
}

impl KnownNodeAspects_RemapLoopHeaderPhis_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) -> *mut ValueNode {
        if node.is_null() {
            return std::ptr::null_mut::<ValueNode>();
        }
        let unwrapped = ValueNode::UnwrapIdentitiesAndPhis(node);
        let phi = NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (*unwrapped).base.base);
        if !phi.is_null() {
            let it = raw_hash_set_20a8::container_internal_find_T_const_3522_104d1(
                &raw const (*(*this).replacements).base.base.base,
                &raw const phi,
            );
            if container_internal_op_ne_const_iterator_ref_const_iterator_ref_646c5::<
                FlatHashMapPolicy<*mut Phi, *mut Phi>,
                HashEq_Hash<*mut Phi>,
                HashEq_Eq<*mut Phi>,
                pair<*mut Phi, *mut Phi>,
                map_slot_type<*mut Phi, *mut Phi>,
            >(
                &raw const it,
                &raw_hash_set_20a8::end_const::<map_slot_type<*mut Phi, *mut Phi>>(
                    &raw const (*(*this).replacements).base.base.base,
                ),
            ) {
                return (*raw_hash_set_20a8_const_iterator::op_arrow(&raw const it)).second as *mut ValueNode;
            }
        }
        node
    }
}

impl KnownNodeAspects {
    /// Removes entries from a saved backedge KNA that reference any node matching
    /// `should_remove_node` (directly or along `Unwrap()` chains).
    pub unsafe fn RemoveBackedgeNodesIf(this: *mut Self, mut should_remove_node: base_FunctionRef_fn_a95f1) {
        let mut is_wrapper = KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_509 { _empty: 0 };
        let mut should_remove_slow = KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_521 {
            should_remove_node: &raw mut should_remove_node,
            is_wrapper: &raw mut is_wrapper,
        };
        let mut should_remove = KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_532 {
            is_wrapper: &raw mut is_wrapper,
            should_remove_slow: &raw mut should_remove_slow,
            should_remove_node: &raw mut should_remove_node,
        };
        let erase_loaded_properties =
            KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_540 { should_remove: &raw mut should_remove };
        KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_540::call(
            &raw const erase_loaded_properties,
            &raw mut (*this).loaded_properties_,
        );
        KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_540::call(
            &raw const erase_loaded_properties,
            &raw mut (*this).loaded_constant_properties_,
        );
        KnaMap_58f6::maglev_EraseIf_Lambda_Lambda_ref_382_a8077(
            &raw mut (*this).loaded_tagged_keyed_properties_,
            &mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_552 { should_remove: &raw mut should_remove },
        );
        let erase_context_slots =
            KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_557 { should_remove: &raw mut should_remove };
        KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_557::call(
            &raw const erase_context_slots,
            &raw mut (*this).loaded_context_constants_,
        );
        KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_557::call(
            &raw const erase_context_slots,
            &raw mut (*this).loaded_context_slots_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_509 {
    pub _empty: u8,
}

impl KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_509 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) -> bool {
        if NodeBase::is_conversion(&raw const (*node).base.base)
            || NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(&raw const (*node).base.base)
            || NodeBase::Is::<{ NodeBase::opcode_of_ReturnedValue }>(&raw const (*node).base.base)
        {
            return true;
        }
        if NodeBase::Is::<{ NodeBase::opcode_of_Phi }>(&raw const (*node).base.base)
            && NodeBase::input_count(&raw const (*node).base.base) == 1
        {
            let phi = NodeBase::Cast::<Phi>(&raw mut (*node).base.base);
            return !Phi::is_exception_phi(phi)
                && !(Phi::is_loop_phi(phi)
                    && MergePointInterpreterFrameState::is_resumable_loop(Phi::merge_state(phi)));
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_521 {
    pub should_remove_node: *mut base_FunctionRef_fn_a95f1,
    pub is_wrapper: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_509,
}

impl KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_521 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut node: *mut ValueNode) -> bool {
        while !node.is_null() {
            if (*(*this).should_remove_node).call_T(node) {
                return true;
            }
            if KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_509::call((*this).is_wrapper, node) {
                node = NodeBase::input_node(&raw mut (*node).base.base, 0);
            } else {
                return false;
            }
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_532 {
    pub is_wrapper: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_509,
    pub should_remove_slow: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_521,
    pub should_remove_node: *mut base_FunctionRef_fn_a95f1,
}

impl KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_532 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) -> bool {
        if node.is_null() {
            return false;
        }
        if KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_509::call((*this).is_wrapper, node) {
            return KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_521::call((*this).should_remove_slow, node);
        }
        (*(*this).should_remove_node).call_T(node)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_540 {
    pub should_remove: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_532,
}

impl KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_540 {
    #[inline]
    pub unsafe fn call(this: *const Self, map: *mut KnaMap_PropertyKey_959f) {
        KnaMap_PropertyKey_959f::maglev_EraseIf_Lambda_Lambda_ref_382_f02d9(
            map,
            &mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_541 { should_remove: (*this).should_remove },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_541 {
    pub should_remove: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_532,
}

impl KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_541 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        p1: PropertyKey,
        objects: *mut maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    ) -> bool {
        <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::maglev_EraseIf_Lambda_Lambda_ref_382_8d5af(
            objects,
            &mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_call_Lambda {
                should_remove: (*this).should_remove,
            },
        );
        <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::empty(objects)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_call_Lambda {
    pub should_remove: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_532,
}

impl KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, val: *mut ValueNode) -> bool {
        KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_532::call((*this).should_remove, obj)
            || KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_532::call((*this).should_remove, val)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_552 {
    pub should_remove: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_532,
}

impl KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_552 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: *const pair<*mut ValueNode, *mut ValueNode>,
        val: *mut ValueNode,
    ) -> bool {
        KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_532::call((*this).should_remove, (*key).first)
            || KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_532::call((*this).should_remove, (*key).second)
            || KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_532::call((*this).should_remove, val)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_557 {
    pub should_remove: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_532,
}

impl KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_557 {
    #[inline]
    pub unsafe fn call(this: *const Self, map: *mut maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>) {
        maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::maglev_EraseIf_Lambda_Lambda_ref_382_05eb1(
            map,
            &mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_558 { should_remove: (*this).should_remove },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_558 {
    pub should_remove: *mut KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_532,
}

impl KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_call_Lambda_558 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *const tuple_ValueNode_ptr_i32, val: *mut ValueNode) -> bool {
        KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_532::call(
            (*this).should_remove,
            *get_0_ValueNode_ptr_i32_1094(key),
        ) || KnownNodeAspects_RemoveBackedgeNodesIf_Lambda_532::call((*this).should_remove, val)
    }
}

impl KnownNodeAspects {
    pub unsafe fn UpdateMayHaveAliasingContexts(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        local_isolate: *mut LocalIsolate,
        mut context: *mut ValueNode,
    ) {
        if (*this).may_have_aliasing_contexts_ == known_node_aspects_context_slot_loads_alias::kAlways {
            return;
        }
        let on_2 = NodeBase::opcode(&raw const (*context).base.base);
        match on_2 {
            opcode::kLoadContextSlotNoCells | opcode::kInitialValue => 'switch: {
                if on_2 == opcode::kLoadContextSlotNoCells {
                    loop {
                        let load_prev_ctxt = NodeBase::Cast::<LoadContextSlotNoCells>(&raw mut (*context).base.base);
                        context = NodeBase::input(&raw mut (*load_prev_ctxt).base.base, 0).node();
                        if !NodeBase::Is::<{ NodeBase::opcode_of_LoadContextSlotNoCells }>(
                            &raw const (*context).base.base,
                        ) {
                            break;
                        }
                    }
                    // Walking PREVIOUS_INDEX loads is only non-aliasing if rooted at the
                    // incoming context InitialValue, since any other root (such as an
                    // allocated context or a HeapConstant) can have its parent context
                    // represented directly by a distinct ValueNode in the graph.
                    if !NodeBase::Is::<{ NodeBase::opcode_of_InitialValue }>(&raw const (*context).base.base) {
                        (*this).may_have_aliasing_contexts_ = known_node_aspects_context_slot_loads_alias::kAlways;
                        break 'switch;
                    }
                }
                // In OSR, local registers also start as InitialValues and may hold outer
                // contexts saved by PushContext, which can alias PREVIOUS_INDEX loads
                // from the incoming context.
                if InitialValue::source(NodeBase::Cast::<InitialValue>(&raw mut (*context).base.base))
                    .op_eq(Register::current_context())
                {
                    (*this).may_have_aliasing_contexts_ = Self::ContextSlotLoadsAliasMerge(
                        (*this).may_have_aliasing_contexts_,
                        known_node_aspects_context_slot_loads_alias::kOnlyLoadsRelativeToCurrentContext,
                    );
                } else {
                    (*this).may_have_aliasing_contexts_ = known_node_aspects_context_slot_loads_alias::kAlways;
                }
            }
            opcode::kHeapConstant => {
                (*this).may_have_aliasing_contexts_ = Self::ContextSlotLoadsAliasMerge(
                    (*this).may_have_aliasing_contexts_,
                    known_node_aspects_context_slot_loads_alias::kOnlyLoadsRelativeToConstant,
                );
            }
            opcode::kCreateFunctionContext | opcode::kInlinedAllocation => {
                // These can be precisely tracked.
            }
            opcode::kLoadTaggedField => {
                // Currently, the only way to leak a context via load tagged field is with
                // JSFunction or JSGeneratorObject.
                (*this).may_have_aliasing_contexts_ = known_node_aspects_context_slot_loads_alias::kAlways;
            }
            opcode::kCallRuntime => {
                (*this).may_have_aliasing_contexts_ = known_node_aspects_context_slot_loads_alias::kAlways;
            }
            opcode::kGeneratorRestoreRegister => {
                (*this).may_have_aliasing_contexts_ = known_node_aspects_context_slot_loads_alias::kAlways;
            }
            opcode::kPhi => {
                (*this).may_have_aliasing_contexts_ = known_node_aspects_context_slot_loads_alias::kAlways;
            }
            _ => {
                // This DCHECK only shows which kind of nodes can be a context, even if
                // this DCHECK fails, it is always safe to set aliasing context mode to
                // kAlways.
                (*this).may_have_aliasing_contexts_ = known_node_aspects_context_slot_loads_alias::kAlways;
            }
        }
    }

    pub unsafe fn ClearUnstableNodeAspectsForStoreMap(this: *mut Self, node: *mut StoreMap, is_tracing_enabled: bool) {
        if !StoreMap::is_transitioning(node) {
            return;
        }
        if Self::MarkSingleMapAsStale(this, StoreMap::ValueInput(node).node(), is_tracing_enabled) {
            return;
        }
        // TODO(olivf): Only invalidate nodes with the same type.
        Self::OnSideEffect(this);
        if (*v8_flags.p()).trace_maglev_kna.to_bool() && is_tracing_enabled {
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(cout.p(), *kRed.p()),
                        c"[KNA] StoreMap: Invalidate all unstable maps".as_ptr(),
                    ),
                    *kReset.p(),
                ),
                Some(endl_i8_char_traits_i8),
            );
        }
    }

    pub unsafe fn ClearUnstableNodeAspectsForMigration(
        this: *mut Self,
        object: *mut ValueNode,
        is_tracing_enabled: bool,
    ) {
        if Self::MarkSingleMapAsStale(this, object, is_tracing_enabled) {
            return;
        }
        // TODO(olivf): Only invalidate nodes with the same type.
        Self::OnSideEffect(this);
        if (*v8_flags.p()).trace_maglev_kna.to_bool() && is_tracing_enabled {
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(cout.p(), *kRed.p()),
                        c"[KNA] StoreMap: Invalidate all unstable maps".as_ptr(),
                    ),
                    *kReset.p(),
                ),
                Some(endl_i8_char_traits_i8),
            );
        }
    }

    pub unsafe fn ClearUnstableNodeAspectsForElementsTransition(
        this: *mut Self,
        transition_sources: *const ZoneVector<MapRef>,
        is_tracing_enabled: bool,
    ) {
        // The transition only fires on objects whose current map is one of the
        // sources, so only facts about nodes that may hold such an object can go
        // stale; everything else survives.
        let mut MaybeAliases =
            KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680 { transition_sources };
        if Self::maglev_MarkMapsStaleIfAny_Lambda_Lambda_ref_457_dfe19(this, &raw const MaybeAliases) {
            if (*v8_flags.p()).trace_maglev_kna.to_bool() && is_tracing_enabled {
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(cout.p(), *kRed.p()),
                            c"[KNA] ElementsTransition: Invalidate source-map aliases".as_ptr(),
                        ),
                        *kReset.p(),
                    ),
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        // A transitioning object's elements store may be reallocated; drop cached
        // elements for any node that may alias a source-mapped object (including
        // nodes whose map is unknown or already stale).
        let const_it =
            KnaMap_PropertyKey_959f::find_const(&raw const (*this).loaded_properties_, &PropertyKey::Elements());
        if KnaMap_PropertyKey_959f_const_iterator::op_eq(
            &raw const const_it,
            &KnaMap_PropertyKey_959f::end(&raw const (*this).loaded_properties_),
        ) || <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::empty(
            &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const const_it)).second,
        ) {
            return;
        }
        let it = KnaMap_PropertyKey_959f::find(&raw mut (*this).loaded_properties_, &PropertyKey::Elements());
        let dropped_any =
            <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::maglev_EraseIf_Lambda_Lambda_ref_382_df26d(
                &raw mut (*it.op_arrow()).second,
                &mut KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_700 {
                    this_: this,
                    MaybeAliases: &raw mut MaybeAliases,
                },
            ) > 0;
        if dropped_any && ((*v8_flags.p()).trace_maglev_kna.to_bool() && is_tracing_enabled) {
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(cout.p(), *kRed.p()),
                        c"[KNA] ElementsTransition: Drop aliased [Elements]".as_ptr(),
                    ),
                    *kReset.p(),
                ),
                Some(endl_i8_char_traits_i8),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680 {
    pub transition_sources: *const ZoneVector<MapRef>,
}

impl KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680 {
    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool {
        for source in rt::values(
            ZoneVector::<MapRef>::begin_const((*this).transition_sources),
            ZoneVector::<MapRef>::end_const((*this).transition_sources),
        ) {
            if ObjectRef::equals(&raw const source.base.base, map.base.base) {
                return true;
            }
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_700 {
    pub this_: *mut KnownNodeAspects,
    pub MaybeAliases: *mut KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680,
}

impl KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_700 {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, p2: *const *mut ValueNode) -> bool {
        let info = KnownNodeAspects::TryGetInfoWithFreshMaps((*this).this_, obj);
        if info.is_null() {
            return true;
        }
        let maps = NodeInfo::possible_maps(info);
        __Cr_any_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_35_ea0aa(
            ZoneCompactSet::<MapRef>::begin(maps),
            ZoneCompactSet::<MapRef>::end(maps),
            *(*this).MaybeAliases,
        )
    }
}

impl KnownNodeAspects {
    /// Returns the node info for `object` if its possible maps are known and not
    /// stale, otherwise nullptr. Cached [Elements] facts survive an elements-kind
    /// transition only for such objects: stale or unknown maps mean the object
    /// may alias a transition source, whose elements store can be reallocated.
    pub unsafe fn TryGetInfoWithFreshMaps(this: *const Self, object: *mut ValueNode) -> *const NodeInfo {
        let info = Self::TryGetInfoFor(this, object);
        if info.is_null() || !NodeInfo::possible_maps_are_known(info) || NodeInfo::maps_are_stale(info) {
            return std::ptr::null::<NodeInfo>();
        }
        info
    }

    pub unsafe fn ClearUnstableNodeAspects(this: *mut Self, is_tracing_enabled: bool) {
        if (*v8_flags.p()).trace_maglev_kna.to_bool() {
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(cout.p(), *kRed.p()),
                        c"[KNA] Invalidate: all unstable aspects".as_ptr(),
                    ),
                    *kReset.p(),
                ),
                Some(endl_i8_char_traits_i8),
            );
        }
        Self::OnSideEffect(this);
        // Side-effects can change object contents, so we have to clear
        // our known loaded properties -- however, constant properties are known
        // to not change (and we added a dependency on this), so we don't have to
        // clear those.
        KnaMap_PropertyKey_959f::maglev_clear_2ddf5(&raw mut (*this).loaded_properties_);
        KnaMap_58f6::clear(&raw mut (*this).loaded_tagged_keyed_properties_);
        maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::clear(&raw mut (*this).loaded_context_slots_);
        (*this).may_have_aliasing_contexts_ = known_node_aspects_context_slot_loads_alias::kNever;
    }

    /// Loop headers can safely clone the node types, since those won't be
    /// invalidated in the loop body, and similarly stable maps will have
    /// dependencies installed. Unstable maps however might be invalidated by
    /// calls, and we don't know about these until it's too late.
    pub unsafe fn CloneForLoopHeader(
        this: *const Self,
        mut optimistic: bool,
        mut loop_effects: *mut LoopEffects,
    ) -> __Cr_unique_ptr_3dab3<Self, KnownNodeAspects_Deleter> {
        KnownNodeAspects_KNAPool::New_db45((*this).pool_, this, &raw mut optimistic, &raw mut loop_effects)
    }

    /// Copy constructor for CloneForLoopHeader.
    pub unsafe fn ctor_KnownNodeAspects_ref_bool_LoopEffects_ptr(
        this: *mut Self,
        other: *const Self,
        optimistic_initial_state: bool,
        loop_effects: *mut LoopEffects,
    ) {
        (*this).pool_ = (*other).pool_;
        (*this).loaded_constant_properties_ =
            KnaMap_PropertyKey_959f::new(&raw const (*other).loaded_constant_properties_);
        (*this).loaded_properties_ =
            KnaMap_PropertyKey_959f::new_Pool_ptr(&raw mut (*(*this).pool_).loaded_property_pool);
        (*this).loaded_tagged_keyed_properties_ =
            KnaMap_58f6::new_Pool_ptr(&raw mut (*(*this).pool_).tagged_keyed_pool);
        (*this).loaded_context_constants_ =
            maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::new(&raw const (*other).loaded_context_constants_);
        (*this).loaded_context_slots_ =
            maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::new_Pool_ptr(&raw mut (*(*this).pool_).context_slots_pool);
        (*this).available_expressions_ = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::new(
            &raw mut (*(*this).pool_).available_expressions_pool,
        );
        (*this).side_effects_require_invalidation_ = false;
        (*this).may_have_aliasing_contexts_ = known_node_aspects_context_slot_loads_alias::kNever;
        (*this).effect_epoch_ = (*other).effect_epoch_;
        (*this).node_infos_ = KnaMap_ValueNode_ptr_NodeInfo::new_Pool_ptr(&raw mut (*(*this).pool_).node_infos_pool);
        (*this).virtual_objects_ = (*other).virtual_objects_;
        if !(*other).side_effects_require_invalidation_ {
            KnaMap_ValueNode_ptr_NodeInfo::op_assign_KnaMap_ValueNode_ptr_NodeInfo_ref(
                &raw mut (*this).node_infos_,
                &raw const (*other).node_infos_,
            );
        } else if optimistic_initial_state
            && !(*loop_effects).unstable_aspects_cleared
            && !(*loop_effects).elements_kind_transitioned
        {
            KnaMap_ValueNode_ptr_NodeInfo::op_assign_KnaMap_ValueNode_ptr_NodeInfo_ref(
                &raw mut (*this).node_infos_,
                &raw const (*other).node_infos_,
            );
            (*this).side_effects_require_invalidation_ = (*other).side_effects_require_invalidation_;
        } else {
            {
                let mut t_2 = rt::room!(KnownNodeAspects_ctor_Lambda_773);
                rt::temp!(t_1, KnaMap_ValueNode_ptr_NodeInfo);
                KnaMap_ValueNode_ptr_NodeInfo::ctor_Lambda(t_1.p(), &raw const (*other).node_infos_, {
                    t_2 = KnownNodeAspects_ctor_Lambda_773 { _empty: 0 };
                    &raw mut t_2
                });
                KnaMap_ValueNode_ptr_NodeInfo::op_assign(&raw mut (*this).node_infos_, t_1.live());
            }
        }
        // LINT.IfChange(CloneForLoopHeader)
        if optimistic_initial_state && !(*loop_effects).unstable_aspects_cleared {
            // IMPORTANT: Whatever we clone here needs to be checked for consistency
            // in when we try to terminate the loop in `IsCompatibleWithLoopHeader`.
            if set_ValueNode_ptr_02b1::__Cr_empty_const_455a9(&raw const (*loop_effects).objects_written.base)
                && set_PropertyKey_060a::__Cr_empty_const_455a9(&raw const (*loop_effects).keys_cleared.base)
                && !(*loop_effects).elements_kind_transitioned
            {
                KnaMap_PropertyKey_959f::op_assign_KnaMap_PropertyKey_959f_ref(
                    &raw mut (*this).loaded_properties_,
                    &raw const (*other).loaded_properties_,
                );
            } else {
                let mut filter =
                    LoopInvariantPropertyFilter::new(loop_effects, &raw const (*loop_effects).objects_written, this);
                KnaMap_PropertyKey_959f::op_assign_KnaMap_PropertyKey_959f_ref(
                    &raw mut (*this).loaded_properties_,
                    &raw const (*other).loaded_properties_,
                );
                KnaMap_PropertyKey_959f::maglev_EraseIf_Lambda_Lambda_ref_382_e3643(
                    &raw mut (*this).loaded_properties_,
                    &mut KnownNodeAspects_ctor_Lambda_790 { filter: &raw mut filter },
                );
            }
            if set_3e82::__Cr_empty_const_455a9(&raw const (*loop_effects).context_slot_written.base) {
                maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::op_assign_KnaMap_0f6e_ref(
                    &raw mut (*this).loaded_context_slots_,
                    &raw const (*other).loaded_context_slots_,
                );
            } else {
                let mut slot_written =
                    IgnoreListCursor::<tuple_ValueNode_ptr_i32>::new(&raw const (*loop_effects).context_slot_written);
                let mut begin_1 =
                    maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::begin(&raw const (*other).loaded_context_slots_);
                let end_1 =
                    maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::end(&raw const (*other).loaded_context_slots_);
                while KnaMap_0f6e_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
                    'next: {
                        let mut loaded = *KnaMap_0f6e_const_iterator::op_deref(&raw const begin_1);
                        if loaded.second.is_null() {
                            break 'next;
                        }
                        loaded.second = ValueNode::UnwrapIdentities(loaded.second);
                        if !IgnoreListCursor::<tuple_ValueNode_ptr_i32>::Contains_tuple_ValueNode_ptr_i32_ref(
                            &raw mut slot_written,
                            &raw const loaded.first,
                        ) {
                            maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::emplace(
                                &raw mut (*this).loaded_context_slots_,
                                &raw const loaded,
                            );
                        }
                    }
                    KnaMap_0f6e_const_iterator::maglev_op_inc_3243d(&raw mut begin_1);
                }
            }
            if !maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::empty(&raw const (*this).loaded_context_slots_) {
                if (*loop_effects).may_have_aliasing_contexts {
                    (*this).may_have_aliasing_contexts_ = known_node_aspects_context_slot_loads_alias::kAlways;
                } else {
                    (*this).may_have_aliasing_contexts_ = Self::may_have_aliasing_contexts(other);
                }
            }
        }
        // LINT.ThenChange(:IsCompatibleWithLoopHeader)

        // To account for the back-jump we must not allow effects to be reshuffled
        // across loop headers.
        // TODO(olivf): Only do this if the loop contains write effects.
        Self::increment_effect_epoch(this);
        let mut begin_2 = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::begin(
            &raw const (*other).available_expressions_,
        );
        let end_2 = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
            &raw const (*other).available_expressions_,
        );
        while KnaMap_u32_AvailableExpression_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
            let e = KnaMap_u32_AvailableExpression_const_iterator::op_deref(&raw const begin_2);
            if (*e).second.effect_epoch >= (*this).effect_epoch_ {
                <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::emplace(
                    &raw mut (*this).available_expressions_,
                    e,
                );
            }
            KnaMap_u32_AvailableExpression_const_iterator::maglev_op_inc_d4afb(&raw mut begin_2);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_ctor_Lambda_773 {
    pub _empty: u8,
}

impl KnownNodeAspects_ctor_Lambda_773 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ValueNode, info: *mut NodeInfo) { NodeInfo::OnSideEffect(info); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_ctor_Lambda_790 {
    pub filter: *mut LoopInvariantPropertyFilter,
}

impl KnownNodeAspects_ctor_Lambda_790 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: PropertyKey,
        props_for_key: *mut maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    ) -> bool {
        if !LoopInvariantPropertyFilter::StartKey((*this).filter, key) {
            return true;
        }
        <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::maglev_EraseIf_Lambda_Lambda_ref_382_9c65f(
            props_for_key,
            &mut KnownNodeAspects_ctor_Lambda_call_Lambda { filter: (*this).filter },
        );
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_ctor_Lambda_call_Lambda {
    pub filter: *mut LoopInvariantPropertyFilter,
}

impl KnownNodeAspects_ctor_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut ValueNode, val: *mut ValueNode) -> bool {
        !LoopInvariantPropertyFilter::ObjectInvariant((*this).filter, obj)
    }
}

impl KnownNodeAspects {
    /// If IsCompatibleWithLoopHeader(other) returns true, it means that
    /// Merge(other) would not remove any information from `this`.
    /// LINT.IfChange(IsCompatibleWithLoopHeader)
    pub unsafe fn IsCompatibleWithLoopHeader(this: *const Self, loop_header: *const Self) -> bool {
        // Analysis state can change with loads.
        if !maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::empty(&raw const (*loop_header).loaded_context_slots_)
            && Self::may_have_aliasing_contexts(loop_header) != known_node_aspects_context_slot_loads_alias::kAlways
            && Self::may_have_aliasing_contexts(loop_header) != Self::may_have_aliasing_contexts(this)
            && Self::may_have_aliasing_contexts(this) != known_node_aspects_context_slot_loads_alias::kNever
        {
            if (*v8_flags.p()).trace_maglev_loop_speeling.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    cout.p(),
                    c"KNA after loop has incompatible loop_header.may_have_aliasing_contexts\n".as_ptr(),
                );
            }
            return false;
        }
        let had_effects = (*this).effect_epoch_ != (*loop_header).effect_epoch_;
        if !had_effects {
            if !AspectIncludes_40e9(
                &raw const (*loop_header).node_infos_,
                &raw const (*this).node_infos_,
                Some(NodeInfoTypeIs),
                Some(NodeInfoIsEmpty),
            ) {
                if (*v8_flags.p()).trace_maglev_loop_speeling.to_bool() {
                    op_shl_char_traits_i8_i8_ptr(
                        cout.p(),
                        c"KNA after effectless loop has incompatible node_infos\n".as_ptr(),
                    );
                }
                return false;
            }
            // In debug builds we do a full comparison to ensure that without an effect
            // epoch change all unstable properties still hold.

            return true;
        }
        if !AspectIncludes_40e9(
            &raw const (*loop_header).node_infos_,
            &raw const (*this).node_infos_,
            Some(LoopHeaderCompatibleWithBackEdge),
            Some(NodeInfoIsEmpty),
        ) {
            if (*v8_flags.p()).trace_maglev_loop_speeling.to_bool() {
                op_shl_char_traits_i8_i8_ptr(cout.p(), c"KNA after loop has incompatible node_infos\n".as_ptr());
            }
            // When `!had_effects`, LoopHeaderCompatibleWithBackEdge only runs as
            // debug-mode verification of effect_epoch_ maintenance. However, there are
            // semantic differences between the epoch and NodeInfo, which means that the
            // two can occasionally disagree and *both are correct*.
            //
            // * The maps in NodeInfo are collected by lower tiers and reflect all
            // knowledge for a bytecode position.
            // * The epoch is maintained by maglev compilation; in particular, this
            // means that due to things like loop peeling and deopts, semantics may
            // differ from NodeInfo.
            //   * Loop peeling: the peeled iteration may generate specialized code and
            //   thus contain no side effects whereas the actual loop code does.
            //   * Deopts: Maglev may emit unconditional deopts, marking all successors
            //   of the deopts dead from the Maglev perspective while they are not
            //   actually dead in lower tiers. Side effects in such zombie blocks will
            //   not be considered in the epoch, but are considered in NodeInfo.
            //
            // That means the following check, which we originally had here, does not
            // hold in general wrt the expectation that `!had_effects ->
            // LoopHeaderCompatibleWithBackEdge`. It *is* possible for the latter to be
            // `false`, while the epoch says "no side effects occurred".
            //
            // Disable this check for now, BUT come back soon and find a better
            // solution.
            //
            // Note that when `had_effects == true`, LoopHeaderCompatibleWithBackEdge
            // is NOT just for verification. Instead, it detects when node_infos_
            // indicate relevant side effects.
            //
            // TODO(jgruber,olivf): Investigate further what an appropriate check could
            // look like here.
            //
            // DCHECK(had_effects);
            return false;
        }
        if !MaybeEmptyAspectIncludes_4200(
            &raw const (*loop_header).loaded_properties_,
            &raw const (*this).loaded_properties_,
            &KnownNodeAspects_IsCompatibleWithLoopHeader_Lambda { _empty: 0 },
        ) {
            if (*v8_flags.p()).trace_maglev_loop_speeling.to_bool() {
                op_shl_char_traits_i8_i8_ptr(cout.p(), c"KNA after loop has incompatible loaded_properties\n".as_ptr());
            }
            return false;
        }
        if !MaybeNullAspectIncludes_20ac(
            &raw const (*loop_header).loaded_context_slots_,
            &raw const (*this).loaded_context_slots_,
            Some(SameValue),
        ) {
            if (*v8_flags.p()).trace_maglev_loop_speeling.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    cout.p(),
                    c"KNA after loop has incompatible loaded_context_slots\n".as_ptr(),
                );
            }
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_IsCompatibleWithLoopHeader_Lambda {
    pub _empty: u8,
}

impl KnownNodeAspects_IsCompatibleWithLoopHeader_Lambda {
    #[inline]
    pub unsafe fn call_051c(
        this: *const Self,
        a: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
        b: *const maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>,
    ) -> bool {
        AspectIncludes_fd87(a, b, Some(SameValue), std::ptr::null_mut::<rt::c_void>())
    }
}

impl KnownNodeAspects {
    // LINT.ThenChange(:LoopInvariantFacts, :CloneForLoopHeader)

    pub unsafe fn ClearAliasedContextSlotsFor(
        ret: *mut SmallZoneVector_tuple_ValueNode_ptr_i32_8,
        this: *mut Self,
        mut graph: *mut Graph,
        mut context: *mut ValueNode,
        mut offset: i32,
        mut value: *mut ValueNode,
    ) {
        SmallZoneVector_tuple_ValueNode_ptr_i32_8::ctor::<{ base_kInlineSize_ff5f3 }>(ret, Graph::zone(graph));
        Self::UpdateMayHaveAliasingContexts(
            this,
            Graph::broker(graph),
            JSHeapBroker::local_isolate(Graph::broker(graph)),
            context,
        );
        if Self::may_have_aliasing_contexts(this) == known_node_aspects_context_slot_loads_alias::kAlways {
            maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::MutateValues_Lambda(
                &raw mut (*this).loaded_context_slots_,
                &mut KnownNodeAspects_ClearAliasedContextSlotsFor_Lambda {
                    offset: &raw mut offset,
                    context: &raw mut context,
                    value: &raw mut value,
                    graph: &raw mut graph,
                    aliased_slots_: ret,
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_ClearAliasedContextSlotsFor_Lambda {
    pub offset: *mut i32,
    pub context: *mut *mut ValueNode,
    pub value: *mut *mut ValueNode,
    pub graph: *mut *mut Graph,
    pub aliased_slots_: *mut SmallZoneVector_tuple_ValueNode_ptr_i32_8,
}

impl KnownNodeAspects_ClearAliasedContextSlotsFor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *const tuple_ValueNode_ptr_i32, cached_val: *mut *mut ValueNode) {
        let cached_offset = *get_i32_ValueNode_ptr_i32(key);
        let cached_context = *get_ValueNode_ptr_ValueNode_ptr_i32(key);
        if cached_offset == *(*this).offset
            && cached_context != *(*this).context
            && *cached_val != *(*this).value
            && Graph::ContextMayAlias(*(*this).graph, cached_context, OptionalRef::<ScopeInfoRef>::new())
        {
            if (*v8_flags.p()).trace_maglev_kna.to_bool() {
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_char_traits_i8_i8_ptr(
                        crate::src::maglev::maglev_graph_labeller::op_shl(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_PrintNodeLabel_ref(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(cout.p(), *kRed.p()),
                                                c"[KNA] Clear context slot: ".as_ptr(),
                                            ),
                                            &PrintNodeLabel::new(&raw const (*cached_context).base.base),
                                        ),
                                        c"[".as_ptr(),
                                    ),
                                    *(*this).offset,
                                ),
                                c"] alias ".as_ptr(),
                            ),
                            &PrintNode::new(&raw const (**(*this).value).base.base, false, false),
                        ),
                        *kReset.p(),
                    ),
                    Some(endl_i8_char_traits_i8),
                );
            }
            *cached_val = std::ptr::null_mut::<ValueNode>();
            SmallVector_8e18::push_back((*this).aliased_slots_ as *mut SmallVector_8e18, *key);
        }
    }
}

impl KnownNodeAspects {
    pub unsafe fn SetContextCachedValue(
        this: *mut Self,
        context: *mut ValueNode,
        offset: i32,
        mut value: *mut ValueNode,
        assigned: MaybeAssignedFlag,
    ) -> bool {
        value = ValueNode::UnwrapIdentities(value);
        if assigned == kNotAssigned {
            let root_const =
                NodeBase::TryCast::<RootConstant, { NodeBase::opcode_of_RootConstant }>(&raw mut (*value).base.base);
            if !root_const.is_null() {
                if RootConstant::index(root_const) == root_index::kTdzHoleValue {
                    maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::erase(
                        &raw mut (*this).loaded_context_constants_,
                        &tuple_ValueNode_ptr_i32::new_ValueNode_ptr_ref(context, offset),
                    );
                    return false;
                }
            }
        }
        let target_map: *mut maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32> = if assigned == kMaybeAssigned {
            &raw mut (*this).loaded_context_slots_
        } else {
            &raw mut (*this).loaded_context_constants_
        };
        let mut parts = maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::insert(
            target_map,
            &pair::<tuple_ValueNode_ptr_i32, *mut ValueNode>::__Cr_new_T_T_141_d5787(
                tuple_ValueNode_ptr_i32::new_ValueNode_ptr_ref(context, offset),
                value,
            ),
        );
        let it = __Cr_get_T_610_8d36b::<KnaMap_iterator<tuple_ValueNode_ptr_i32, *mut ValueNode>, bool>(&raw mut parts);
        let inserted =
            __Cr_get_T_610_04e97::<KnaMap_iterator<tuple_ValueNode_ptr_i32, *mut ValueNode>, bool>(&raw mut parts);
        if !*inserted {
            (*(*it).op_arrow()).second = value;
            return false;
        }
        true
    }

    pub unsafe fn RecordContextSlotStore(
        ret: *mut KnownNodeAspects_ContextStoreResult,
        this: *mut Self,
        graph: *mut Graph,
        context: *mut ValueNode,
        offset: i32,
        value: *mut ValueNode,
        assigned: MaybeAssignedFlag,
    ) {
        rt::local!(aliased_slots, SmallZoneVector_tuple_ValueNode_ptr_i32_8);
        Self::ClearAliasedContextSlotsFor(aliased_slots, this, graph, context, offset, value);
        let inserted_or_updated = Self::SetContextCachedValue(this, context, offset, value, assigned);
        if !inserted_or_updated {
            (*ret).type_ = KnownNodeAspects_ContextStoreResult::kNone;
            SmallZoneVector_tuple_ValueNode_ptr_i32_8::ctor_SmallZoneVector_tuple_ValueNode_ptr_i32_8_ref(
                &raw mut (*ret).aliased_slots,
                aliased_slots,
            );
            return;
        }
        (*ret).type_ = KnownNodeAspects_ContextStoreResult::kSetNewValue;
        SmallZoneVector_tuple_ValueNode_ptr_i32_8::ctor_SmallZoneVector_tuple_ValueNode_ptr_i32_8_ref(
            &raw mut (*ret).aliased_slots,
            aliased_slots,
        );
    }

    pub unsafe fn MarkSingleMapAsStale(this: *mut Self, node: *mut ValueNode, is_tracing_enabled: bool) -> bool {
        let node_info = Self::TryGetInfoFor(this, node);
        if !node_info.is_null() {
            if NodeInfo::possible_maps_are_known(node_info)
                && !NodeInfo::maps_are_stale(node_info)
                && (*NodeInfo::possible_maps(node_info)).size::<ObjectData>() == 1
            {
                let mut old_map = (*NodeInfo::possible_maps(node_info)).internal_at_usize_const_2c610(0);
                let MaybeAliases = KnownNodeAspects_MarkSingleMapAsStale_Lambda { old_map: &raw mut old_map };
                // Mark aliasing maps as stale.
                if Self::maglev_MarkMapsStaleIfAny_Lambda_Lambda_ref_457_1e733(this, &raw const MaybeAliases) {
                    if (*v8_flags.p()).trace_maglev_kna.to_bool() && is_tracing_enabled {
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_char_traits_i8_i8_ptr(
                                crate::src::objects::objects::op_shl(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(cout.p(), *kRed.p()),
                                        c"[KNA]: MarkSingleMapAsStale: Invalidate alias ".as_ptr(),
                                    ),
                                    &Brief::new::<1>(
                                        MapRef::object(&raw const old_map).internal_op_deref_const_a21ff().base.base,
                                    ),
                                ),
                                *kReset.p(),
                            ),
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
                return true;
            }
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_MarkSingleMapAsStale_Lambda {
    pub old_map: *mut MapRef,
}

impl KnownNodeAspects_MarkSingleMapAsStale_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool {
        ObjectRef::equals(&raw const map.base.base, (*(*this).old_map).base.base)
    }
}

impl KnownNodeAspects {
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_bool(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_u32(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(os, *kBold.p()),
                                                *kCyan.p(),
                                            ),
                                            c"=== KnownNodeAspects (epoch: ".as_ptr(),
                                        ),
                                        (*this).effect_epoch_,
                                    ),
                                    c", side_effects_require_invalidation: ".as_ptr(),
                                ),
                                (*this).side_effects_require_invalidation_,
                            ),
                            c", aliasing_contexts: ".as_ptr(),
                        ),
                        (*this).may_have_aliasing_contexts_ as i32,
                    ),
                    c") ===".as_ptr(),
                ),
                *kReset.p(),
            ),
            c"\n".as_ptr(),
        );
        if !KnaMap_ValueNode_ptr_NodeInfo::empty(&raw const (*this).node_infos_) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, *kBold.p()), c"Node Infos:".as_ptr()),
                    *kReset.p(),
                ),
                c"\n".as_ptr(),
            );
            let mut begin_1 = KnaMap_ValueNode_ptr_NodeInfo::begin(&raw const (*this).node_infos_);
            let end_1 = KnaMap_ValueNode_ptr_NodeInfo::end(&raw const (*this).node_infos_);
            while KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
                let parts = KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_deref(&raw const begin_1);
                let node = __Cr_get_T_604_b0417::<*mut ValueNode, NodeInfo>(parts);
                let info = __Cr_get_T_604_94f2d::<*mut ValueNode, NodeInfo>(parts);
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::maglev::maglev_node_type::op_shl(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_PrintNodeLabel_ref(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(os, c"  - ".as_ptr()),
                                            *kGreen.p(),
                                        ),
                                        &PrintNodeLabel::new(&raw const (**node).base.base),
                                    ),
                                    *kReset.p(),
                                ),
                                c": type=".as_ptr(),
                            ),
                            *kYellow.p(),
                        ),
                        &NodeInfo::type_(info),
                    ),
                    *kReset.p(),
                );
                if NodeInfo::possible_maps_are_known(info) {
                    op_shl_char_traits_i8_i8_ptr(os, c", maps=".as_ptr());
                    PrintPossibleMaps(os, NodeInfo::possible_maps(info));
                    if NodeInfo::maps_are_stale(info) {
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(os, c" ".as_ptr()),
                                    *kRed.p(),
                                ),
                                c"[stale]".as_ptr(),
                            ),
                            *kReset.p(),
                        );
                    }
                }
                if NodeInfo::any_map_is_unstable(info) {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, c" ".as_ptr()), *kRed.p()),
                            c"[unstable]".as_ptr(),
                        ),
                        *kReset.p(),
                    );
                }
                if !NodeInfo_AlternativeNodes::has_none(NodeInfo::alternative_const(info)) {
                    op_shl_char_traits_i8_i8_ptr(os, c", alternatives={".as_ptr());
                    let mut first_alt = true;
                    let print_alt = KnownNodeAspects_Print_Lambda_1059 { first_alt: &raw mut first_alt, os };
                    KnownNodeAspects_Print_Lambda_1059::call(
                        &raw const print_alt,
                        c"tagged".as_ptr(),
                        NodeInfo_AlternativeNodes::tagged(NodeInfo::alternative_const(info)),
                    );
                    KnownNodeAspects_Print_Lambda_1059::call(
                        &raw const print_alt,
                        c"int32".as_ptr(),
                        NodeInfo_AlternativeNodes::int32(NodeInfo::alternative_const(info)),
                    );
                    KnownNodeAspects_Print_Lambda_1059::call(
                        &raw const print_alt,
                        c"truncated_int32_to_number".as_ptr(),
                        NodeInfo_AlternativeNodes::truncated_int32_to_number(NodeInfo::alternative_const(info)),
                    );
                    KnownNodeAspects_Print_Lambda_1059::call(
                        &raw const print_alt,
                        c"float64".as_ptr(),
                        NodeInfo_AlternativeNodes::float64(NodeInfo::alternative_const(info)),
                    );
                    KnownNodeAspects_Print_Lambda_1059::call(
                        &raw const print_alt,
                        c"holey_float64".as_ptr(),
                        NodeInfo_AlternativeNodes::holey_float64(NodeInfo::alternative_const(info)),
                    );
                    KnownNodeAspects_Print_Lambda_1059::call(
                        &raw const print_alt,
                        c"checked_value".as_ptr(),
                        NodeInfo_AlternativeNodes::checked_value(NodeInfo::alternative_const(info)),
                    );
                    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
                }
                op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
                KnaMap_ValueNode_ptr_NodeInfo_const_iterator::maglev_op_inc_c8a69(&raw mut begin_1);
            }
        }
        let print_properties = KnownNodeAspects_Print_Lambda_1079 { os };
        KnownNodeAspects_Print_Lambda_1079::call(
            &raw const print_properties,
            c"Loaded Constant Properties".as_ptr(),
            &raw const (*this).loaded_constant_properties_,
        );
        KnownNodeAspects_Print_Lambda_1079::call(
            &raw const print_properties,
            c"Loaded Properties".as_ptr(),
            &raw const (*this).loaded_properties_,
        );
        let print_context_slots = KnownNodeAspects_Print_Lambda_1099 { os };
        KnownNodeAspects_Print_Lambda_1099::call(
            &raw const print_context_slots,
            c"Loaded Context Constants".as_ptr(),
            &raw const (*this).loaded_context_constants_,
        );
        KnownNodeAspects_Print_Lambda_1099::call(
            &raw const print_context_slots,
            c"Loaded Context Slots".as_ptr(),
            &raw const (*this).loaded_context_slots_,
        );
        if !<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::empty(
            &raw const (*this).available_expressions_,
        ) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(os, *kBold.p()),
                        c"Available Expressions:".as_ptr(),
                    ),
                    *kReset.p(),
                ),
                c"\n".as_ptr(),
            );
            let mut begin_2 = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::begin(
                &raw const (*this).available_expressions_,
            );
            let end_2 = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            );
            while KnaMap_u32_AvailableExpression_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
                let parts_2 = KnaMap_u32_AvailableExpression_const_iterator::op_deref(&raw const begin_2);
                let hash = __Cr_get_T_604_b0417::<u32, KnownNodeAspects_AvailableExpression>(parts_2);
                let expr = __Cr_get_T_604_94f2d::<u32, KnownNodeAspects_AvailableExpression>(parts_2);
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_PrintNodeLabel_ref(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(
                                                ostream::__Cr_op_shl_fn_912af(
                                                    ostream::op_shl_u32(
                                                        ostream::__Cr_op_shl_fn_912af(
                                                            op_shl_char_traits_i8_i8_ptr(
                                                                op_shl_char_traits_i8_i8_ptr(
                                                                    op_shl_char_traits_i8_i8_ptr(os, c"  - ".as_ptr()),
                                                                    *kYellow.p(),
                                                                ),
                                                                c"0x".as_ptr(),
                                                            ),
                                                            Some(hex),
                                                        ),
                                                        *hash,
                                                    ),
                                                    Some(dec),
                                                ),
                                                *kReset.p(),
                                            ),
                                            c": ".as_ptr(),
                                        ),
                                        *kGreen.p(),
                                    ),
                                    &PrintNodeLabel::new((*expr).node),
                                ),
                                *kReset.p(),
                            ),
                            c" (epoch: ".as_ptr(),
                        ),
                        (*expr).effect_epoch,
                    ),
                    c")\n".as_ptr(),
                );
                KnaMap_u32_AvailableExpression_const_iterator::maglev_op_inc_d4afb(&raw mut begin_2);
            }
        }
        if !(*this).virtual_objects_.is_empty() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(os, *kBold.p()),
                        c"Virtual Objects:".as_ptr(),
                    ),
                    *kReset.p(),
                ),
                c"\n".as_ptr(),
            );
            VirtualObjectList::Print(&raw const (*this).virtual_objects_, os, c"  ".as_ptr());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_Print_Lambda_1059 {
    pub first_alt: *mut bool,
    pub os: *mut ostream,
}

impl KnownNodeAspects_Print_Lambda_1059 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8, alt_node: *mut ValueNode) {
        if !alt_node.is_null() {
            if !*(*this).first_alt {
                op_shl_char_traits_i8_i8_ptr((*this).os, c", ".as_ptr());
            }
            *(*this).first_alt = false;
            op_shl_char_traits_i8_i8_ptr(
                op_shl_PrintNodeLabel_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr((*this).os, name), c": ".as_ptr()),
                        *kGreen.p(),
                    ),
                    &PrintNodeLabel::new(&raw const (*alt_node).base.base),
                ),
                *kReset.p(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_Print_Lambda_1079 {
    pub os: *mut ostream,
}

impl KnownNodeAspects_Print_Lambda_1079 {
    #[inline]
    pub unsafe fn call(this: *const Self, label: *const i8, properties: *const KnaMap_PropertyKey_959f) {
        if KnaMap_PropertyKey_959f::empty(properties) {
            return;
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr((*this).os, *kBold.p()), label),
                    c":".as_ptr(),
                ),
                *kReset.p(),
            ),
            c"\n".as_ptr(),
        );
        let mut begin_1 = KnaMap_PropertyKey_959f::begin(properties);
        let end_1 = KnaMap_PropertyKey_959f::end(properties);
        while KnaMap_PropertyKey_959f_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let parts = KnaMap_PropertyKey_959f_const_iterator::op_deref(&raw const begin_1);
            let key = __Cr_get_T_604_b0417::<PropertyKey, maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>(parts);
            let map = __Cr_get_T_604_94f2d::<PropertyKey, maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>(parts);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_PropertyKey(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr((*this).os, c"  - ".as_ptr()),
                            *kYellow.p(),
                        ),
                        *key,
                    ),
                    *kReset.p(),
                ),
                c": { ".as_ptr(),
            );
            let mut is_first = true;
            let mut begin_2 = <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::begin(map);
            let end_2 = <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::end(map);
            while KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_ne(&raw const begin_2, &raw const end_2) {
                let parts_2 = KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_deref(&raw const begin_2);
                let object = __Cr_get_T_604_b0417::<*mut ValueNode, *mut ValueNode>(parts_2);
                let value = __Cr_get_T_604_94f2d::<*mut ValueNode, *mut ValueNode>(parts_2);
                if !is_first {
                    op_shl_char_traits_i8_i8_ptr((*this).os, c", ".as_ptr());
                }
                is_first = false;
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_PrintNodeLabel_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_PrintNodeLabel_ref(
                                        op_shl_char_traits_i8_i8_ptr((*this).os, *kGreen.p()),
                                        &PrintNodeLabel::new(&raw const (**object).base.base),
                                    ),
                                    *kReset.p(),
                                ),
                                c" => ".as_ptr(),
                            ),
                            *kGreen.p(),
                        ),
                        &PrintNodeLabel::new(&raw const (**value).base.base),
                    ),
                    *kReset.p(),
                );
                KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::maglev_op_inc_c8a69(&raw mut begin_2);
            }
            op_shl_char_traits_i8_i8_ptr((*this).os, c" }\n".as_ptr());
            KnaMap_PropertyKey_959f_const_iterator::maglev_op_inc_c8a69(&raw mut begin_1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_Print_Lambda_1099 {
    pub os: *mut ostream,
}

impl KnownNodeAspects_Print_Lambda_1099 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        label: *const i8,
        slots: *const maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    ) {
        if maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::empty(slots) {
            return;
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr((*this).os, *kBold.p()), label),
                    c":".as_ptr(),
                ),
                *kReset.p(),
            ),
            c"\n".as_ptr(),
        );
        let mut begin_1 = maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::begin(slots);
        let end_1 = maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::end(slots);
        while KnaMap_0f6e_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            'next: {
                let parts = KnaMap_0f6e_const_iterator::op_deref(&raw const begin_1);
                let key = __Cr_get_T_604_b0417::<tuple_ValueNode_ptr_i32, *mut ValueNode>(parts);
                let object = __Cr_get_T_604_94f2d::<tuple_ValueNode_ptr_i32, *mut ValueNode>(parts);
                if (*object).is_null() {
                    break 'next;
                }
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_PrintNodeLabel_ref(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_i32(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_PrintNodeLabel_ref(
                                                    op_shl_char_traits_i8_i8_ptr(
                                                        op_shl_char_traits_i8_i8_ptr((*this).os, c"  - ".as_ptr()),
                                                        *kGreen.p(),
                                                    ),
                                                    &PrintNodeLabel::new(
                                                        &raw const (**get_ValueNode_ptr_ValueNode_ptr_i32(key))
                                                            .base
                                                            .base,
                                                    ),
                                                ),
                                                *kReset.p(),
                                            ),
                                            c"@".as_ptr(),
                                        ),
                                        *get_i32_ValueNode_ptr_i32(key),
                                    ),
                                    c" => ".as_ptr(),
                                ),
                                *kGreen.p(),
                            ),
                            &PrintNodeLabel::new(&raw const (**object).base.base),
                        ),
                        *kReset.p(),
                    ),
                    c"\n".as_ptr(),
                );
            }
            KnaMap_0f6e_const_iterator::maglev_op_inc_3243d(&raw mut begin_1);
        }
    }
}

pub unsafe fn op_shl(os: *mut ostream, aspects: *const KnownNodeAspects) -> *mut ostream {
    KnownNodeAspects::Print(aspects, os);
    os
}

pub type EnsureTypeResult = i32;
pub mod ensure_type_result {
    pub const kAlreadyHadType: i32 = 0;
    pub const kTypeUpdated: i32 = 1;
    pub const kContradiction: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeInfo {
    pub type_: NodeType,
    pub any_map_is_unstable_: bool,
    pub maps_are_stale_: bool,
    /// Maps for a node. Sets of maps that only contain stable maps are valid
    /// across side-effecting calls, as long as we install a dependency, otherwise
    /// they are cleared on side-effects.
    /// TODO(v8:7700): Investigate a better data structure to use than ZoneMap.
    pub possible_maps_are_known_: bool,
    pub possible_maps_: ZoneCompactSet<MapRef>,
    pub alternative_: NodeInfo_AlternativeNodes,
}

impl NodeInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).type_ = node_type::kUnknown;
        (*this).any_map_is_unstable_ = false;
        (*this).maps_are_stale_ = false;
        (*this).possible_maps_are_known_ = false;
        (*this).possible_maps_ = ZoneCompactSet::<MapRef>::new();
        NodeInfo_AlternativeNodes::ctor(&raw mut (*this).alternative_);
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> NodeType { (*this).type_ }

    #[inline]
    pub unsafe fn set_type(this: *mut Self, type_: NodeType) { (*this).type_ = type_; }

    #[inline]
    pub unsafe fn IntersectType(this: *mut Self, other: NodeType) -> NodeType {
        (*this).type_ = IntersectType((*this).type_, other);
        (*this).type_
    }

    #[inline]
    pub unsafe fn UnionType(this: *mut Self, other: NodeType) -> NodeType {
        (*this).type_ = UnionType((*this).type_, other);
        (*this).type_
    }
}

/// Optional alternative nodes with the equivalent value but a different
/// representation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeInfo_AlternativeNodes {
    /// TODO(leszeks): At least one of these is redundant for every node,
    /// consider a more compressed form or even linked list.
    pub store_: __Cr_array_b7f31<*mut ValueNode, 6>,
}

impl NodeInfo_AlternativeNodes {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __Cr_array_b7f31::<*mut ValueNode, 6>::fill(&raw mut (*this).store_, &std::ptr::null_mut::<ValueNode>());
    }
}

pub type NodeInfo_AlternativeNodes_Kind = u32;
impl NodeInfo_AlternativeNodes {
    pub const kTagged: NodeInfo_AlternativeNodes_Kind = 0;
    pub const kInt32: NodeInfo_AlternativeNodes_Kind = 1;
    pub const kTruncatedInt32ToNumber: NodeInfo_AlternativeNodes_Kind = 2;
    pub const kFloat64: NodeInfo_AlternativeNodes_Kind = 3;
    pub const kHoleyFloat64: NodeInfo_AlternativeNodes_Kind = 4;
    pub const kCheckedValue: NodeInfo_AlternativeNodes_Kind = 5;
    pub const kNumberOfAlternatives: NodeInfo_AlternativeNodes_Kind = 6;

    #[inline]
    pub unsafe fn DCheckAlternativeOverwrite(
        kind: NodeInfo_AlternativeNodes_Kind,
        old_alt: *mut ValueNode,
        new_alt: *mut ValueNode,
    ) {
    }

    #[inline]
    pub unsafe fn checked_value(this: *const Self) -> *mut ValueNode {
        if (*__Cr_array_b7f31::<*mut ValueNode, 6>::op_index_const(
            &raw const (*this).store_,
            Self::kCheckedValue as usize,
        ))
        .is_null()
        {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::UnwrapIdentities(*__Cr_array_b7f31::<*mut ValueNode, 6>::op_index_const(
            &raw const (*this).store_,
            Self::kCheckedValue as usize,
        ))
    }

    #[inline]
    pub unsafe fn float64(this: *const Self) -> *mut ValueNode {
        if (*__Cr_array_b7f31::<*mut ValueNode, 6>::op_index_const(&raw const (*this).store_, Self::kFloat64 as usize))
            .is_null()
        {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::UnwrapIdentities(*__Cr_array_b7f31::<*mut ValueNode, 6>::op_index_const(
            &raw const (*this).store_,
            Self::kFloat64 as usize,
        ))
    }

    #[inline]
    pub unsafe fn maglev_get_or_set_int32_Lambda_Lambda_169_5c2ba(
        this: *mut Self,
        create: MaglevReducer_GetInt32ElementIndex_Lambda<MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer>,
    ) -> *mut ValueNode {
        let existing_alt = Self::int32(this);
        if !existing_alt.is_null() {
            return existing_alt;
        }
        let new_alt = MaglevReducer_GetInt32ElementIndex_Lambda::<MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer>::maglev_call_const_99aff(&raw const create);
        if !new_alt.is_null() {
            return Self::set_int32(this, new_alt);
        }
        std::ptr::null_mut::<ValueNode>()
    }

    #[inline]
    pub unsafe fn maglev_get_or_set_int32_Lambda_Lambda_169_cd56c(
        this: *mut Self,
        create: MaglevReducer_GetInt32ElementIndex_Lambda<MaglevGraphBuilder>,
    ) -> *mut ValueNode {
        let existing_alt = Self::int32(this);
        if !existing_alt.is_null() {
            return existing_alt;
        }
        let new_alt =
            <MaglevReducer_GetInt32ElementIndex_Lambda<MaglevGraphBuilder>>::maglev_call_const_d16da(&raw const create);
        if !new_alt.is_null() {
            return Self::set_int32(this, new_alt);
        }
        std::ptr::null_mut::<ValueNode>()
    }

    #[inline]
    pub unsafe fn holey_float64(this: *const Self) -> *mut ValueNode {
        if (*__Cr_array_b7f31::<*mut ValueNode, 6>::op_index_const(
            &raw const (*this).store_,
            Self::kHoleyFloat64 as usize,
        ))
        .is_null()
        {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::UnwrapIdentities(*__Cr_array_b7f31::<*mut ValueNode, 6>::op_index_const(
            &raw const (*this).store_,
            Self::kHoleyFloat64 as usize,
        ))
    }

    #[inline]
    pub unsafe fn int32(this: *const Self) -> *mut ValueNode {
        if (*__Cr_array_b7f31::<*mut ValueNode, 6>::op_index_const(&raw const (*this).store_, Self::kInt32 as usize))
            .is_null()
        {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::UnwrapIdentities(*__Cr_array_b7f31::<*mut ValueNode, 6>::op_index_const(
            &raw const (*this).store_,
            Self::kInt32 as usize,
        ))
    }

    #[inline]
    pub unsafe fn set_checked_value(this: *mut Self, val: *mut ValueNode) -> *mut ValueNode {
        Self::DCheckAlternativeOverwrite(Self::kCheckedValue, Self::checked_value(this), val);
        let p_1 =
            __Cr_array_b7f31::<*mut ValueNode, 6>::op_index(&raw mut (*this).store_, Self::kCheckedValue as usize);
        *p_1 = val;
        *p_1
    }

    #[inline]
    pub unsafe fn set_float64(this: *mut Self, val: *mut ValueNode) -> *mut ValueNode {
        Self::DCheckAlternativeOverwrite(Self::kFloat64, Self::float64(this), val);
        let p_1 = __Cr_array_b7f31::<*mut ValueNode, 6>::op_index(&raw mut (*this).store_, Self::kFloat64 as usize);
        *p_1 = val;
        *p_1
    }

    #[inline]
    pub unsafe fn set_holey_float64(this: *mut Self, val: *mut ValueNode) -> *mut ValueNode {
        Self::DCheckAlternativeOverwrite(Self::kHoleyFloat64, Self::holey_float64(this), val);
        let p_1 =
            __Cr_array_b7f31::<*mut ValueNode, 6>::op_index(&raw mut (*this).store_, Self::kHoleyFloat64 as usize);
        *p_1 = val;
        *p_1
    }

    #[inline]
    pub unsafe fn set_int32(this: *mut Self, val: *mut ValueNode) -> *mut ValueNode {
        Self::DCheckAlternativeOverwrite(Self::kInt32, Self::int32(this), val);
        let p_1 = __Cr_array_b7f31::<*mut ValueNode, 6>::op_index(&raw mut (*this).store_, Self::kInt32 as usize);
        *p_1 = val;
        *p_1
    }

    #[inline]
    pub unsafe fn set_tagged(this: *mut Self, val: *mut ValueNode) -> *mut ValueNode {
        Self::DCheckAlternativeOverwrite(Self::kTagged, Self::tagged(this), val);
        let p_1 = __Cr_array_b7f31::<*mut ValueNode, 6>::op_index(&raw mut (*this).store_, Self::kTagged as usize);
        *p_1 = val;
        *p_1
    }

    #[inline]
    pub unsafe fn set_truncated_int32_to_number(this: *mut Self, val: *mut ValueNode) -> *mut ValueNode {
        Self::DCheckAlternativeOverwrite(Self::kTruncatedInt32ToNumber, Self::truncated_int32_to_number(this), val);
        let p_1 = __Cr_array_b7f31::<*mut ValueNode, 6>::op_index(
            &raw mut (*this).store_,
            Self::kTruncatedInt32ToNumber as usize,
        );
        *p_1 = val;
        *p_1
    }

    #[inline]
    pub unsafe fn tagged(this: *const Self) -> *mut ValueNode {
        if (*__Cr_array_b7f31::<*mut ValueNode, 6>::op_index_const(&raw const (*this).store_, Self::kTagged as usize))
            .is_null()
        {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::UnwrapIdentities(*__Cr_array_b7f31::<*mut ValueNode, 6>::op_index_const(
            &raw const (*this).store_,
            Self::kTagged as usize,
        ))
    }

    #[inline]
    pub unsafe fn truncated_int32_to_number(this: *const Self) -> *mut ValueNode {
        if (*__Cr_array_b7f31::<*mut ValueNode, 6>::op_index_const(
            &raw const (*this).store_,
            Self::kTruncatedInt32ToNumber as usize,
        ))
        .is_null()
        {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::UnwrapIdentities(*__Cr_array_b7f31::<*mut ValueNode, 6>::op_index_const(
            &raw const (*this).store_,
            Self::kTruncatedInt32ToNumber as usize,
        ))
    }

    #[inline]
    pub unsafe fn get(this: *const Self, repr: UseRepresentation) -> *mut ValueNode {
        match repr {
            use_representation::kTagged | use_representation::kTaggedForNumberToString => return Self::tagged(this),
            use_representation::kInt32 => return Self::int32(this),
            use_representation::kTruncatedInt32 => return Self::truncated_int32_to_number(this),
            use_representation::kFloat64 => return Self::float64(this),
            use_representation::kHoleyFloat64 => return Self::holey_float64(this),
            use_representation::kUint32 | use_representation::kNonTruncated => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn has_none(this: *const Self) -> bool {
        rt::local!(t_1, Self);
        Self::ctor(t_1);
        op_eq::<*mut ValueNode, 6>(&raw const (*this).store_, &raw const (*t_1).store_)
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, p1: *const Self) -> bool {
        op_eq::<*mut ValueNode, 6>(&raw const (*this).store_, &raw const (*p1).store_)
    }

    #[inline]
    pub unsafe fn MergeWith(this: *mut Self, other: *const Self) {
        for i in 0..Self::kNumberOfAlternatives as usize {
            if !(*__Cr_array_b7f31::<*mut ValueNode, 6>::op_index(&raw mut (*this).store_, i)).is_null()
                && *__Cr_array_b7f31::<*mut ValueNode, 6>::op_index(&raw mut (*this).store_, i)
                    != *__Cr_array_b7f31::<*mut ValueNode, 6>::op_index_const(&raw const (*other).store_, i)
            {
                *__Cr_array_b7f31::<*mut ValueNode, 6>::op_index(&raw mut (*this).store_, i) =
                    std::ptr::null_mut::<ValueNode>();
            }
        }
    }

    /// Fills in alternatives we don't have from `other`. Only valid when both
    /// alternative sets describe the same underlying value.
    #[inline]
    pub unsafe fn FillMissingFrom(this: *mut Self, other: *const Self) {
        for i in 0..Self::kNumberOfAlternatives as usize {
            if (*__Cr_array_b7f31::<*mut ValueNode, 6>::op_index(&raw mut (*this).store_, i)).is_null() {
                *__Cr_array_b7f31::<*mut ValueNode, 6>::op_index(&raw mut (*this).store_, i) =
                    *__Cr_array_b7f31::<*mut ValueNode, 6>::op_index_const(&raw const (*other).store_, i);
            }
        }
    }
}

impl NodeInfo {
    #[inline]
    pub unsafe fn alternative_const(this: *const Self) -> *const NodeInfo_AlternativeNodes {
        &raw const (*this).alternative_
    }

    #[inline]
    pub unsafe fn alternative(this: *mut Self) -> *mut NodeInfo_AlternativeNodes { &raw mut (*this).alternative_ }

    #[inline]
    pub unsafe fn no_info_available(this: *const Self) -> bool {
        (*this).type_ == node_type::kUnknown
            && NodeInfo_AlternativeNodes::has_none(&raw const (*this).alternative_)
            && !(*this).possible_maps_are_known_
    }

    #[inline]
    pub unsafe fn is_smi(this: *const Self) -> bool { NodeTypeIsSmi((*this).type_, node_type_is_variant::kAllowNone) }

    /// Mutate this node info by merging in another node info, with the result
    /// being a node info that is the subset of information valid in both inputs.
    #[inline]
    pub unsafe fn MergeWith(
        this: *mut Self,
        other: *const Self,
        zone: *mut Zone,
        side_effects_require_invalidation: *mut bool,
    ) {
        NodeInfo_AlternativeNodes::MergeWith(&raw mut (*this).alternative_, &raw const (*other).alternative_);
        Self::MergeTypeAndMaps(this, other, zone, side_effects_require_invalidation);
    }

    #[inline]
    pub unsafe fn MergeTypeAndMaps(
        this: *mut Self,
        other: *const Self,
        zone: *mut Zone,
        side_effects_require_invalidation: *mut bool,
    ) {
        Self::UnionType(this, (*other).type_);
        if (*this).possible_maps_are_known_ {
            if (*other).possible_maps_are_known_ {
                // Map sets are the set of _possible_ maps, so on a merge we need to
                // _union_ them together (i.e. intersect the set of impossible maps).
                ZoneCompactSet::<MapRef>::Union(
                    &raw mut (*this).possible_maps_,
                    &raw const (*other).possible_maps_,
                    zone,
                );
                // If either path is stale, the result is stale.
                (*this).maps_are_stale_ = (*this).maps_are_stale_ || (*other).maps_are_stale_;
            } else {
                ZoneCompactSet::<MapRef>::clear(&raw mut (*this).possible_maps_);
                (*this).possible_maps_are_known_ = false;
                (*this).maps_are_stale_ = false;
            }
        }
        (*this).any_map_is_unstable_ =
            (*this).possible_maps_are_known_ && ((*this).any_map_is_unstable_ || (*other).any_map_is_unstable_);
        if (*this).any_map_is_unstable_ && !(*this).maps_are_stale_ {
            *side_effects_require_invalidation = true;
        }
    }

    /// Combines info from `other`, which (after key-normalization) describes the
    /// same underlying value as `this`. Every fact in either entry is valid, so we
    /// keep the most precise type and the union of conversion alternatives.
    /// TODO(victorgomes): also union possible_maps_ on collision (needs a zone).
    #[inline]
    pub unsafe fn CombineSameValueFrom(this: *mut Self, other: *const Self) {
        Self::IntersectType(this, (*other).type_);
        NodeInfo_AlternativeNodes::FillMissingFrom(&raw mut (*this).alternative_, &raw const (*other).alternative_);
    }

    #[inline]
    pub unsafe fn OnSideEffect(this: *mut Self) {
        if (*this).any_map_is_unstable_ {
            (*this).maps_are_stale_ = true;
        }
    }

    #[inline]
    pub unsafe fn maglev_MarkMapsStaleIfAny_Lambda_Lambda_ref_288_8a011(
        this: *mut Self,
        condition: *const KnownNodeAspects_MarkSingleMapAsStale_Lambda,
    ) -> bool {
        if !(*this).any_map_is_unstable_ {
            return false;
        }
        let mut begin_1 = ZoneCompactSet::<MapRef>::begin(&raw const (*this).possible_maps_);
        let end_1 = ZoneCompactSet::<MapRef>::end(&raw const (*this).possible_maps_);
        while begin_1.op_ne(end_1) {
            let map = begin_1.op_deref();
            if KnownNodeAspects_MarkSingleMapAsStale_Lambda::call(condition, map) {
                (*this).maps_are_stale_ = true;
                return true;
            }
            ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn maglev_MarkMapsStaleIfAny_Lambda_Lambda_ref_288_92b23(
        this: *mut Self,
        condition: *const KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680,
    ) -> bool {
        if !(*this).any_map_is_unstable_ {
            return false;
        }
        let mut begin_1 = ZoneCompactSet::<MapRef>::begin(&raw const (*this).possible_maps_);
        let end_1 = ZoneCompactSet::<MapRef>::end(&raw const (*this).possible_maps_);
        while begin_1.op_ne(end_1) {
            let map = begin_1.op_deref();
            if KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680::call(condition, map) {
                (*this).maps_are_stale_ = true;
                return true;
            }
            ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn possible_maps_are_known(this: *const Self) -> bool { (*this).possible_maps_are_known_ }

    #[inline]
    pub unsafe fn possible_maps(this: *const Self) -> *const ZoneCompactSet<MapRef> {
        // If !possible_maps_are_known_ then every map is possible and using the
        // (probably empty) possible_maps_ set is definitely wrong.
        rt::check!((*this).possible_maps_are_known_, V8_Fatal, c"possible_maps_are_known_");
        &raw const (*this).possible_maps_
    }

    #[inline]
    pub unsafe fn SetPossibleMaps(
        this: *mut Self,
        possible_maps: *const ZoneCompactSet<MapRef>,
        any_map_is_unstable: bool,
        possible_type: NodeType,
        broker: *mut JSHeapBroker,
        known_node_aspects: *const KnownNodeAspects,
    ) -> bool {
        if (*v8_flags.p()).trace_maglev_kna.to_bool() {
            Self::TraceSetPossibleMaps(known_node_aspects, this, possible_maps);
        }
        (*this).possible_maps_ = *possible_maps;
        (*this).possible_maps_are_known_ = true;
        (*this).any_map_is_unstable_ = any_map_is_unstable;
        (*this).maps_are_stale_ = false;
        Self::IntersectType(this, possible_type);
        !IsEmptyNodeType((*this).type_)
    }

    /// "Stale" means that 1. we've seen unstable maps, and 2. a side effect may
    /// have occurred in the meantime.
    #[inline]
    pub unsafe fn MarkFresh(this: *mut Self) { (*this).maps_are_stale_ = false; }

    #[inline]
    pub unsafe fn maps_are_stale(this: *const Self) -> bool { (*this).maps_are_stale_ }

    /// Objects with "unstable" maps may transition and thus need protection with
    /// map checks. (Objects with "stable" maps invalidate compilation
    /// dependencies when transitioning.)
    #[inline]
    pub unsafe fn any_map_is_unstable(this: *const Self) -> bool { (*this).any_map_is_unstable_ }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, p1: *const Self) -> bool {
        (*this).type_ == (*p1).type_
            && ((*this).any_map_is_unstable_ == (*p1).any_map_is_unstable_
                && ((*this).maps_are_stale_ == (*p1).maps_are_stale_
                    && ((*this).possible_maps_are_known_ == (*p1).possible_maps_are_known_
                        && (crate::src::zone::zone_compact_set::op_eq((*this).possible_maps_, (*p1).possible_maps_)
                            && NodeInfo_AlternativeNodes::op_eq(
                                &raw const (*this).alternative_,
                                &raw const (*p1).alternative_,
                            )))))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects {
    pub pool_: *mut KnownNodeAspects_KNAPool,
    /// Valid across side-effecting calls, as long as we install a dependency.
    pub loaded_constant_properties_: KnaMap_PropertyKey_959f,
    /// Flushed after side-effecting calls.
    pub loaded_properties_: KnaMap_PropertyKey_959f,
    pub loaded_tagged_keyed_properties_: KnaMap_58f6,
    /// Unconditionally valid across side-effecting calls.
    pub loaded_context_constants_: maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    /// Flushed after side-effecting calls.
    pub loaded_context_slots_: maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32>,
    /// For CSE.
    pub available_expressions_: maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>,
    /// This is an optimization. We track whether any NodeInfos require work on
    /// side effects. If not, we don't even iterate over NodeInfos.
    pub side_effects_require_invalidation_: bool,
    /// This field indicates if the current state of loaded_context_slots might
    /// contain contexts aliases. If that is the case, then we need to be more
    /// conservative about updating the state on stores.
    pub may_have_aliasing_contexts_: KnownNodeAspects_ContextSlotLoadsAlias,
    pub effect_epoch_: u32,
    pub node_infos_: KnaMap_ValueNode_ptr_NodeInfo,
    pub virtual_objects_: VirtualObjectList,
}

impl KnownNodeAspects {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        KnaMap_ValueNode_ptr_NodeInfo::maglev_dtor_ca7bf(&raw mut (*this).node_infos_);
        <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::dtor(&raw mut (*this).available_expressions_);
        maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::dtor(&raw mut (*this).loaded_context_slots_);
        maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::dtor(&raw mut (*this).loaded_context_constants_);
        KnaMap_58f6::dtor(&raw mut (*this).loaded_tagged_keyed_properties_);
        KnaMap_PropertyKey_959f::maglev_dtor_b0c79(&raw mut (*this).loaded_properties_);
        KnaMap_PropertyKey_959f::maglev_dtor_b0c79(&raw mut (*this).loaded_constant_properties_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_AvailableExpression {
    pub node: *mut NodeBase,
    pub effect_epoch: u32,
}

impl KnownNodeAspects_AvailableExpression {
    #[inline]
    pub unsafe fn op_eq(self, p1: Self) -> bool { self.node == p1.node && self.effect_epoch == p1.effect_epoch }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_Deleter {
    pub _empty: u8,
}

impl KnownNodeAspects {
    #[inline]
    pub unsafe fn OnSideEffect(this: *mut Self) {
        // A side effect could change existing objects' maps. For stable maps we
        // know this hasn't happened (because we added a dependency on the maps
        // staying stable and therefore not possible to transition away from), but
        // we can no longer assume that objects with unstable maps still have the
        // same map. Unstable maps can also transition to stable ones, so we have to
        // clear _all_ maps for a node if it had _any_ unstable map.
        if !(*this).side_effects_require_invalidation_ {
            return;
        }
        KnaMap_ValueNode_ptr_NodeInfo::maglev_MutateValues_Lambda_Lambda_ref_340_7d9fb(
            &raw mut (*this).node_infos_,
            &mut KnownNodeAspects_OnSideEffect_Lambda { _empty: 0 },
        );
        (*this).side_effects_require_invalidation_ = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_OnSideEffect_Lambda {
    pub _empty: u8,
}

impl KnownNodeAspects_OnSideEffect_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut ValueNode, info: *mut NodeInfo) { NodeInfo::OnSideEffect(info); }
}

impl KnownNodeAspects {
    #[inline]
    pub unsafe fn maglev_MarkMapsStaleIfAny_Lambda_Lambda_ref_457_1e733(
        this: *mut Self,
        condition: *const KnownNodeAspects_MarkSingleMapAsStale_Lambda,
    ) -> bool {
        if !(*this).side_effects_require_invalidation_ {
            return false;
        }
        let mut any_stale = false;
        KnaMap_ValueNode_ptr_NodeInfo::maglev_MutateValues_Lambda_Lambda_ref_340_f0838(
            &raw mut (*this).node_infos_,
            &mut KnownNodeAspects_MarkMapsStaleIfAny_Lambda::<KnownNodeAspects_MarkSingleMapAsStale_Lambda> {
                any_stale: &raw mut any_stale,
                condition,
            },
        );
        any_stale
    }

    #[inline]
    pub unsafe fn maglev_MarkMapsStaleIfAny_Lambda_Lambda_ref_457_dfe19(
        this: *mut Self,
        condition: *const KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680,
    ) -> bool {
        if !(*this).side_effects_require_invalidation_ {
            return false;
        }
        let mut any_stale = false;
        KnaMap_ValueNode_ptr_NodeInfo::maglev_MutateValues_Lambda_Lambda_ref_340_d45e6(
            &raw mut (*this).node_infos_,
            &mut KnownNodeAspects_MarkMapsStaleIfAny_Lambda::<
                KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680,
            > {
                any_stale: &raw mut any_stale,
                condition,
            },
        );
        any_stale
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_MarkMapsStaleIfAny_Lambda<Function> {
    pub any_stale: *mut bool,
    pub condition: *const Function,
}

impl KnownNodeAspects_MarkMapsStaleIfAny_Lambda<KnownNodeAspects_MarkSingleMapAsStale_Lambda> {
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_NodeInfo_ref_const_cd109(
        this: *const Self,
        p1: *mut ValueNode,
        info: *mut NodeInfo,
    ) {
        *(*this).any_stale |= NodeInfo::maglev_MarkMapsStaleIfAny_Lambda_Lambda_ref_288_8a011(info, (*this).condition);
    }
}

impl
    KnownNodeAspects_MarkMapsStaleIfAny_Lambda<
        KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680,
    >
{
    #[inline]
    pub unsafe fn maglev_call_ValueNode_ptr_NodeInfo_ref_const_05d2d(
        this: *const Self,
        p1: *mut ValueNode,
        info: *mut NodeInfo,
    ) {
        *(*this).any_stale |= NodeInfo::maglev_MarkMapsStaleIfAny_Lambda_Lambda_ref_288_92b23(info, (*this).condition);
    }
}

impl KnownNodeAspects {
    #[inline]
    pub unsafe fn ClearAvailableExpressions(this: *mut Self) {
        <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::clear(
            &raw mut (*this).available_expressions_,
        );
    }

    /// Returned `NodeInfo*` pointers (from `TryGetInfoFor`,
    /// `TryGetMutableInfoFor`, and `GetOrCreateInfoFor`) point directly into
    /// `node_infos_` storage and are invalidated by any subsequent insertion,
    /// erasure, merge, or `Clone()` on this `KnownNodeAspects` (including emitted
    /// IR nodes that trigger `MarkPossibleSideEffect`).
    #[inline]
    pub unsafe fn TryGetInfoFor(this: *const Self, node: *mut ValueNode) -> *const NodeInfo {
        let mut info_it = Self::FindInfo_const(this, node);
        if !Self::IsValid_const_iterator_ref(this, &raw mut info_it) {
            return std::ptr::null::<NodeInfo>();
        }
        &raw const (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow(&raw const info_it)).second
    }

    #[inline]
    pub unsafe fn TryGetMutableInfoFor(this: *mut Self, node: *mut ValueNode) -> *mut NodeInfo {
        let info_it = Self::FindInfo(this, node);
        if !Self::IsValid(this, info_it) {
            return std::ptr::null_mut::<NodeInfo>();
        }
        &raw mut (*info_it.op_arrow()).second
    }

    /// Slow linear lookup, for debug code only.
    #[inline]
    pub unsafe fn FindNode(this: *const Self, info: *const NodeInfo) -> *mut ValueNode {
        let mut begin_1 = KnaMap_ValueNode_ptr_NodeInfo::begin(&raw const (*this).node_infos_);
        let end_1 = KnaMap_ValueNode_ptr_NodeInfo::end(&raw const (*this).node_infos_);
        while KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let pair = KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_deref(&raw const begin_1);
            if &raw const (*pair).second == info {
                return (*pair).first;
            }
            KnaMap_ValueNode_ptr_NodeInfo_const_iterator::maglev_op_inc_c8a69(&raw mut begin_1);
        }
        std::ptr::null_mut::<ValueNode>()
    }

    /// Note: the returned `NodeInfo*` is invalidated by subsequent insertions,
    /// erasures, merges, or `Clone()` on `KnownNodeAspects`.
    #[inline]
    pub unsafe fn GetOrCreateInfoFor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        mut node: *mut ValueNode,
    ) -> *mut NodeInfo {
        node = Self::GetCanonical(node);
        let mut parts = KnaMap_ValueNode_ptr_NodeInfo::try_emplace(&raw mut (*this).node_infos_, &raw const node);
        let info_it = __Cr_get_T_610_8d36b::<KnaMap_iterator<*mut ValueNode, NodeInfo>, bool>(&raw mut parts);
        let inserted = __Cr_get_T_610_04e97::<KnaMap_iterator<*mut ValueNode, NodeInfo>, bool>(&raw mut parts);
        let res = &raw mut (*(*info_it).op_arrow()).second;
        if *inserted {
            NodeInfo::IntersectType(res, ValueNode::GetStaticType(node, broker));
        }
        res
    }

    #[inline]
    pub unsafe fn TryGetAlternativeFor(
        this: *const Self,
        node: *mut ValueNode,
        repr: UseRepresentation,
    ) -> *mut ValueNode {
        let mut info_it = Self::FindInfo_const(this, node);
        if !Self::IsValid_const_iterator_ref(this, &raw mut info_it) {
            return std::ptr::null_mut::<ValueNode>();
        }
        NodeInfo_AlternativeNodes::get(
            NodeInfo::alternative_const(
                &raw const (*KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_arrow(&raw const info_it)).second,
            ),
            repr,
        )
    }

    #[inline]
    pub unsafe fn CheckType(
        this: *const Self,
        broker: *mut JSHeapBroker,
        node: *mut ValueNode,
        type_: NodeType,
        current_type: *mut NodeType,
    ) -> bool {
        if current_type.is_null() && ValueNode::StaticTypeIs(node, broker, type_) {
            return true;
        }
        let known_type = Self::GetTypeUnchecked(this, broker, node);
        if !current_type.is_null() {
            *current_type = known_type;
        }
        NodeTypeIs(known_type, type_, node_type_is_variant::kAllowNone)
    }

    #[inline]
    pub unsafe fn CheckTypes(
        this: *const Self,
        broker: *mut JSHeapBroker,
        node: *mut ValueNode,
        types: initializer_list<u32>,
    ) -> NodeType {
        let known_type = Self::GetTypeUnchecked(this, broker, node);
        for type_ in rt::values(types.begin(), types.end()) {
            if NodeTypeIs(known_type, type_, node_type_is_variant::kAllowNone) {
                return type_;
            }
        }
        node_type::kUnknown
    }

    #[inline]
    pub unsafe fn MayBeNullOrUndefined(this: *const Self, broker: *mut JSHeapBroker, node: *mut ValueNode) -> bool {
        if !NodeTypeMayBeNullOrUndefined(ValueNode::GetStaticType(node, broker)) {
            return false;
        }
        NodeTypeMayBeNullOrUndefined(Self::GetTypeUnchecked(this, broker, node))
    }

    #[inline]
    pub unsafe fn IsEmptyNodeType(this: *const Self, type_: NodeType) -> bool { IsEmptyNodeType(type_) }

    #[inline]
    pub unsafe fn EnsureType(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        node: *mut ValueNode,
        type_: NodeType,
        old_type: *mut NodeType,
    ) -> EnsureTypeResult {
        Self::EnsureTypeHelper(
            this,
            broker,
            node,
            type_,
            old_type,
            StrongAlias::<UpdateTypeOnContradictionTag, bool>::base_new_T_68e01(true),
        )
    }

    #[inline]
    pub unsafe fn TryEnsureType(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        node: *mut ValueNode,
        type_: NodeType,
        old_type: *mut NodeType,
    ) -> EnsureTypeResult {
        Self::EnsureTypeHelper(
            this,
            broker,
            node,
            type_,
            old_type,
            StrongAlias::<UpdateTypeOnContradictionTag, bool>::base_new_T_68e01(false),
        )
    }

    /// Side effects can require invalidation e.g. if unstable maps or node types
    /// (which are two different conceps) have been recorded.
    #[inline]
    pub unsafe fn MarkSideEffectsRequireInvalidation(this: *mut Self) {
        (*this).side_effects_require_invalidation_ = true;
    }

    #[inline]
    pub unsafe fn virtual_objects(this: *mut Self) -> *mut VirtualObjectList { &raw mut (*this).virtual_objects_ }

    #[inline]
    pub unsafe fn virtual_objects_const(this: *const Self) -> *const VirtualObjectList {
        &raw const (*this).virtual_objects_
    }

    #[inline]
    pub unsafe fn TryFindLoadedProperty(
        this: *const Self,
        lookup_start_object: *mut ValueNode,
        name: PropertyKey,
    ) -> *mut ValueNode {
        Self::TryFindLoadedProperty_KnaMap_PropertyKey_959f_ref(
            this,
            &raw const (*this).loaded_properties_,
            lookup_start_object,
            name,
        )
    }

    #[inline]
    pub unsafe fn TryFindLoadedConstantProperty(
        this: *const Self,
        lookup_start_object: *mut ValueNode,
        name: PropertyKey,
    ) -> *mut ValueNode {
        Self::TryFindLoadedProperty_KnaMap_PropertyKey_959f_ref(
            this,
            &raw const (*this).loaded_constant_properties_,
            lookup_start_object,
            name,
        )
    }

    #[inline]
    pub unsafe fn TryFindLoadedProperty_PropertyConstness(
        this: *const Self,
        lookup_start_object: *mut ValueNode,
        name: PropertyKey,
        constness: PropertyConstness,
    ) -> *mut ValueNode {
        match constness {
            property_constness::kConst => return Self::TryFindLoadedConstantProperty(this, lookup_start_object, name),
            property_constness::kMutable => return Self::TryFindLoadedProperty(this, lookup_start_object, name),
            _ => {}
        }
        rt::unreachable()
    }

    /// Note: the returned `PropertyObjectMap&` reference is invalidated by
    /// subsequent insertions, erasures, merges, or `Clone()` on the outer
    /// `LoadedPropertyMap`.
    #[inline]
    pub unsafe fn GetLoadedPropertiesForKey(
        this: *mut Self,
        constness: PropertyConstness,
        key: PropertyKey,
    ) -> *mut maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode> {
        let properties: *mut KnaMap_PropertyKey_959f = if constness == property_constness::kConst {
            &raw mut (*this).loaded_constant_properties_
        } else {
            &raw mut (*this).loaded_properties_
        };
        // Try to get loaded_properties[key] if it already exists, otherwise
        // construct loaded_properties[key] = PropertyObjectMap{pool}.
        &raw mut (*KnaMap_PropertyKey_959f::try_emplace_Pool_ptr(
            properties,
            &raw const key,
            &mut &raw mut (*(*this).pool_).property_object_pool,
        )
        .first
        .op_arrow())
        .second
    }

    #[inline]
    pub unsafe fn ClearLoadedPropertiesForKey(this: *mut Self, key: PropertyKey) -> bool {
        let it = KnaMap_PropertyKey_959f::find_const(&raw const (*this).loaded_properties_, &raw const key);
        if KnaMap_PropertyKey_959f_const_iterator::op_ne(
            &raw const it,
            &KnaMap_PropertyKey_959f::end(&raw const (*this).loaded_properties_),
        ) {
            if !<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::empty(
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const it)).second,
            ) {
                <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::maglev_clear_7782b(
                    &raw mut (*KnaMap_PropertyKey_959f::find(&raw mut (*this).loaded_properties_, &raw const key)
                        .op_arrow())
                    .second,
                );
            }
            return true;
        }
        false
    }

    /// Cache of LoadFixedArrayElement results keyed by (elements, index). Any
    /// write that does not pass PreservesTaggedKeyedProperties clears it.
    #[inline]
    pub unsafe fn TryFindTaggedKeyedProperty(
        this: *const Self,
        elements: *mut ValueNode,
        index: *mut ValueNode,
    ) -> *mut LoadFixedArrayElement {
        let it = KnaMap_58f6::find_pair_ValueNode_ptr_ValueNode_ptr_ref_const(
            &raw const (*this).loaded_tagged_keyed_properties_,
            &pair::<*mut ValueNode, *mut ValueNode>::__Cr_new_T_T_155_a811d(
                ValueNode::UnwrapIdentities(elements),
                ValueNode::UnwrapIdentities(index),
            ),
        );
        if KnaMap_58f6_const_iterator::op_eq(
            &raw const it,
            &KnaMap_58f6::end(&raw const (*this).loaded_tagged_keyed_properties_),
        ) {
            return std::ptr::null_mut::<LoadFixedArrayElement>();
        }
        NodeBase::TryCast::<LoadFixedArrayElement, { NodeBase::opcode_of_LoadFixedArrayElement }>(
            &raw mut (*ValueNode::UnwrapIdentities((*KnaMap_58f6_const_iterator::op_arrow(&raw const it)).second))
                .base
                .base,
        )
    }

    #[inline]
    pub unsafe fn RecordTaggedKeyedProperty(
        this: *mut Self,
        elements: *mut ValueNode,
        index: *mut ValueNode,
        mut load: *mut LoadFixedArrayElement,
    ) {
        let key = pair::<*mut ValueNode, *mut ValueNode>::__Cr_new_T_T_155_a811d(
            ValueNode::UnwrapIdentities(elements),
            ValueNode::UnwrapIdentities(index),
        );
        let it = KnaMap_58f6::find_pair_ValueNode_ptr_ValueNode_ptr_ref(
            &raw mut (*this).loaded_tagged_keyed_properties_,
            &raw const key,
        );
        if it.op_ne::<192, KnaMap_58f6_InternalNode>(&KnaMap_58f6::end(
            &raw const (*this).loaded_tagged_keyed_properties_,
        )) {
            (*it.op_arrow()).second = &raw mut (*load).base.base.base.base;
            return;
        }
        if KnaMap_58f6::size(&raw const (*this).loaded_tagged_keyed_properties_) >= Self::kMaxTaggedKeyedProperties {
            return;
        }
        KnaMap_58f6::emplace_LoadFixedArrayElement_ptr_ref(
            &raw mut (*this).loaded_tagged_keyed_properties_,
            &raw const key,
            &raw mut load,
        );
    }

    #[inline]
    pub unsafe fn ClearTaggedKeyedProperties(this: *mut Self) {
        KnaMap_58f6::clear(&raw mut (*this).loaded_tagged_keyed_properties_);
    }

    #[inline]
    pub unsafe fn increment_effect_epoch(this: *mut Self) {
        if (*this).effect_epoch_ < Self::kEffectEpochOverflow {
            (*this).effect_epoch_ = (*this).effect_epoch_.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FindExpression_array_ValueNode_ptr_0_ref<NodeT: Copy, const N: u16>(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_92459<*mut ValueNode>,
    ) -> *mut NodeT {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check =
            NodeBase::Is::<N>(candidate) && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if crate::src::copies::lib::tuple::op_eq(NodeBase::options(candidate), forward_as_tuple()) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_92459::<*mut ValueNode>::begin(inputs).__i_,
                    __Cr_array_92459::<*mut ValueNode>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).size() {
                    return candidate as *mut NodeT;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn maglev_FindExpression_u32_T_693_fba23<const N: usize, NodeT: Copy, const M: u16>(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, N>,
    ) -> *mut NodeT {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check = NodeBase::Is::<M>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if crate::src::copies::lib::tuple::op_eq(NodeBase::options(candidate), forward_as_tuple()) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, N>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, N>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut NodeT;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn maglev_FindExpression_u32_T_693_72445<const N: usize, NodeT: Copy, const M: u16, const K: u16>(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, N>,
    ) -> *mut NodeT {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check = NodeBase::Is::<M>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(K)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if crate::src::copies::lib::tuple::op_eq(NodeBase::options(candidate), forward_as_tuple()) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, N>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, N>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut NodeT;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn FindExpression_array_ValueNode_ptr_1_ref(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut i32,
        args_4: *mut NodeType,
        args_5: *mut PropertyConstness,
        args_6: *mut PropertyKey,
        args_7: *mut IsArrayLength,
        args_8: *mut OptionalRef<MapRef>,
    ) -> *mut LoadTaggedField {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadTaggedField>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadTaggedField>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_LoadTaggedField }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(maglev_KnownNodeAspects_FindExpression_op_699_d5e94)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if op_eq_tuple_i32_NodeType_3e5d_ref(
                &LoadTaggedField::options(candidate as *const LoadTaggedField),
                &forward_as_tuple_i32_ref_NodeType_ref_PropertyConstness_ref_Prop(
                    args, args_4, args_5, args_6, args_7, args_8,
                ),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut LoadTaggedField;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadTaggedField>()
    }

    #[inline]
    pub unsafe fn FindExpression_array_ValueNode_ptr_3_ref<NodeT: Copy, const N: u16, const M: u16>(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 3>,
    ) -> *mut NodeT {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<NodeT>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<NodeT>();
        }
        let sanity_check = NodeBase::Is::<N>(candidate)
            && NodeBase::input_count(candidate) as usize
                == __Cr_array_b7f31::<*mut ValueNode, 3>::__Cr_size_const_4e757(inputs);
        let epoch_check = !Node::needs_epoch_check(M)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if crate::src::copies::lib::tuple::op_eq(NodeBase::options(candidate), forward_as_tuple()) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 3>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 3>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == __Cr_array_b7f31::<*mut ValueNode, 3>::__Cr_size_const_4e757(inputs) {
                    return candidate as *mut NodeT;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<NodeT>()
    }

    #[inline]
    pub unsafe fn AddExpression<NodeT: Copy, const N: u16>(this: *mut Self, hash: u32, node: *mut NodeT) {
        let epoch: u32 =
            if Node::needs_epoch_check(N) { (*this).effect_epoch_ } else { Self::kEffectEpochForPureInstructions };
        if epoch == Self::kEffectEpochOverflow {
            return;
        }
        <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::emplace_AvailableExpression(
            &raw mut (*this).available_expressions_,
            &raw const hash,
            &mut KnownNodeAspects_AvailableExpression { node: node as *mut NodeBase, effect_epoch: epoch },
        );
    }

    #[inline]
    pub unsafe fn maglev_MarkPossibleSideEffect_T_JSHeapBroker_ptr_bool_834_2f281<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
    }

    #[inline]
    pub unsafe fn maglev_MarkPossibleSideEffect_T_JSHeapBroker_ptr_bool_834_5aae9<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
        KnaMap_58f6::clear(&raw mut (*this).loaded_tagged_keyed_properties_);
        // Don't change known node aspects for simple field stores. The only
        // relevant side effect on these is writes to objects which invalidate
        // loaded properties and context slots, and we invalidate these already as
        // part of emitting the store.
        Self::ClearUnstableNodeAspects(this, is_tracing_enabled);
    }

    #[inline]
    pub unsafe fn maglev_MarkPossibleSideEffect_T_JSHeapBroker_ptr_bool_834_40737<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
        KnaMap_58f6::clear(&raw mut (*this).loaded_tagged_keyed_properties_);
    }

    #[inline]
    pub unsafe fn maglev_MarkPossibleSideEffect_T_JSHeapBroker_ptr_bool_834_46983<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
    }

    #[inline]
    pub unsafe fn FindExpression_AssertInt32_f766(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *const AssertCondition,
        args_4: *const AbortReason,
    ) -> *mut AssertInt32 {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<AssertInt32>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<AssertInt32>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_AssertInt32 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if op_eq_AssertCondition_9ab8(
                &AssertInt32::options(candidate as *const AssertInt32),
                &forward_as_tuple_9917(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut AssertInt32;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<AssertInt32>()
    }

    #[inline]
    pub unsafe fn FindExpression_AssertInt32_e5c8(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *mut AssertCondition,
        args_4: *mut AbortReason,
    ) -> *mut AssertInt32 {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<AssertInt32>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<AssertInt32>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_AssertInt32 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if op_eq_AssertCondition_d658(
                &AssertInt32::options(candidate as *const AssertInt32),
                &forward_as_tuple_AssertCondition_AbortReason(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut AssertInt32;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<AssertInt32>()
    }

    #[inline]
    pub unsafe fn FindExpression_AssertPeeled_bool(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_92459<*mut ValueNode>,
        args: *mut bool,
    ) -> *mut AssertPeeled {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<AssertPeeled>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<AssertPeeled>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_AssertPeeled }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_bool_bool_ref_tuple_bool_ref_tuple_bool_ref_ref_1165_98a48(
                &AssertPeeled::options(candidate as *const AssertPeeled),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut bool>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_92459::<*mut ValueNode>::begin(inputs).__i_,
                    __Cr_array_92459::<*mut ValueNode>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).size() {
                    return candidate as *mut AssertPeeled;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<AssertPeeled>()
    }

    #[inline]
    pub unsafe fn FindExpression_AssertPeeled_bool_ref(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_92459<*mut ValueNode>,
        args: *const bool,
    ) -> *mut AssertPeeled {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<AssertPeeled>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<AssertPeeled>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_AssertPeeled }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_bool_bool_ref_tuple_bool_ref_tuple_bool_ref_ref_1165_35576(
                &AssertPeeled::options(candidate as *const AssertPeeled),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const bool>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_92459::<*mut ValueNode>::begin(inputs).__i_,
                    __Cr_array_92459::<*mut ValueNode>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).size() {
                    return candidate as *mut AssertPeeled;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<AssertPeeled>()
    }

    #[inline]
    pub unsafe fn FindExpression_AssumeMap_44e6(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const ZoneCompactSet<MapRef>,
    ) -> *mut AssumeMap {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<AssumeMap>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<AssumeMap>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_AssumeMap }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(maglev_KnownNodeAspects_FindExpression_op_699_02787)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if op_eq_b9d1(
                &AssumeMap::options(candidate as *const AssumeMap),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const ZoneCompactSet<MapRef>>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut AssumeMap;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<AssumeMap>()
    }

    #[inline]
    pub unsafe fn FindExpression_AssumeMap_ZoneCompactSet_MapRef(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut ZoneCompactSet<MapRef>,
    ) -> *mut AssumeMap {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<AssumeMap>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<AssumeMap>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_AssumeMap }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(maglev_KnownNodeAspects_FindExpression_op_699_02787)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if op_eq_30a3(
                &AssumeMap::options(candidate as *const AssumeMap),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut ZoneCompactSet<MapRef>>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut AssumeMap;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<AssumeMap>()
    }

    #[inline]
    pub unsafe fn FindExpression_BigIntBinaryOperation_Operation(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *mut Operation,
    ) -> *mut BigIntBinaryOperation {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<BigIntBinaryOperation>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<BigIntBinaryOperation>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_BigIntBinaryOperation }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_dc5ed(
                &BigIntBinaryOperation::options(candidate as *const BigIntBinaryOperation),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut Operation>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut BigIntBinaryOperation;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<BigIntBinaryOperation>()
    }

    #[inline]
    pub unsafe fn FindExpression_531e(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *const Operation,
    ) -> *mut BigIntBinaryOperation {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<BigIntBinaryOperation>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<BigIntBinaryOperation>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_BigIntBinaryOperation }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_2de97(
                &BigIntBinaryOperation::options(candidate as *const BigIntBinaryOperation),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const Operation>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut BigIntBinaryOperation;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<BigIntBinaryOperation>()
    }

    #[inline]
    pub unsafe fn maglev_FindExpression_BigIntCompare_Operation_ref_u32_array_ValueNode_ptr_2_ref_Operation_ref_693_fedc0(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *mut Operation,
    ) -> *mut BigIntCompare {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<BigIntCompare>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<BigIntCompare>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_BigIntCompare }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_dc5ed(
                &BigIntCompare::options(candidate as *const BigIntCompare),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut Operation>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut BigIntCompare;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<BigIntCompare>()
    }

    #[inline]
    pub unsafe fn maglev_FindExpression_BigIntCompare_Operation_ref_u32_array_ValueNode_ptr_2_ref_Operation_ref_693_a2ff9(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *const Operation,
    ) -> *mut BigIntCompare {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<BigIntCompare>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<BigIntCompare>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_BigIntCompare }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_2de97(
                &BigIntCompare::options(candidate as *const BigIntCompare),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const Operation>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut BigIntCompare;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<BigIntCompare>()
    }

    #[inline]
    pub unsafe fn FindExpression_f949(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *mut BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
    ) -> *mut BuiltinStringPrototypeCharCodeOrCodePointAt {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<BuiltinStringPrototypeCharCodeOrCodePointAt>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<BuiltinStringPrototypeCharCodeOrCodePointAt>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_fc53 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_f949_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_e6113(
                &BuiltinStringPrototypeCharCodeOrCodePointAt::options(
                    candidate as *const BuiltinStringPrototypeCharCodeOrCodePointAt,
                ),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut BuiltinStringPrototypeCharCodeOrCodePointAt_Mode>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut BuiltinStringPrototypeCharCodeOrCodePointAt;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<BuiltinStringPrototypeCharCodeOrCodePointAt>()
    }

    #[inline]
    pub unsafe fn FindExpression_d341(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const CheckType,
    ) -> *mut CheckDetectableCallable {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckDetectableCallable>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckDetectableCallable>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckDetectableCallable }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_781c5(
                &CheckDetectableCallable::options(candidate as *const CheckDetectableCallable),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckDetectableCallable;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckDetectableCallable>()
    }

    #[inline]
    pub unsafe fn FindExpression_86f9(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut CheckType,
    ) -> *mut CheckDetectableCallable {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckDetectableCallable>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckDetectableCallable>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckDetectableCallable }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &CheckDetectableCallable::options(candidate as *const CheckDetectableCallable),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckDetectableCallable;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckDetectableCallable>()
    }

    #[inline]
    pub unsafe fn FindExpression_0e08(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *const DeoptimizeReason,
    ) -> *mut CheckDynamicValue {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckDynamicValue>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckDynamicValue>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckDynamicValue }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_2de97(
                &CheckDynamicValue::options(candidate as *const CheckDynamicValue),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const DeoptimizeReason>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckDynamicValue;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckDynamicValue>()
    }

    #[inline]
    pub unsafe fn FindExpression_b6b0(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *mut DeoptimizeReason,
    ) -> *mut CheckDynamicValue {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckDynamicValue>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckDynamicValue>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckDynamicValue }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_dc5ed(
                &CheckDynamicValue::options(candidate as *const CheckDynamicValue),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut DeoptimizeReason>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckDynamicValue;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckDynamicValue>()
    }

    #[inline]
    pub unsafe fn FindExpression_23a9(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const Float64,
        args_4: *const DeoptimizeReason,
    ) -> *mut CheckFloat64SameValue {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckFloat64SameValue>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckFloat64SameValue>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckFloat64SameValue }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if op_eq_Float64_7ffe(
                &CheckFloat64SameValue::options(candidate as *const CheckFloat64SameValue),
                &forward_as_tuple_Float64_ref::<*const Float64, *const DeoptimizeReason>(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckFloat64SameValue;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckFloat64SameValue>()
    }

    #[inline]
    pub unsafe fn FindExpression_a5d6(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut Float64,
        args_4: *mut DeoptimizeReason,
    ) -> *mut CheckFloat64SameValue {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckFloat64SameValue>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckFloat64SameValue>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckFloat64SameValue }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if op_eq_Float64_276c(
                &CheckFloat64SameValue::options(candidate as *const CheckFloat64SameValue),
                &forward_as_tuple_Float64_ref::<*mut Float64, *mut DeoptimizeReason>(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckFloat64SameValue;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckFloat64SameValue>()
    }

    #[inline]
    pub unsafe fn FindExpression_c2fb(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut NameRef,
        args_4: *mut WeakHomomorphicFixedArrayRef,
        args_5: *mut i32,
        args_6: *mut CheckType,
    ) -> *mut CheckHomomorphicMap {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckHomomorphicMap>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckHomomorphicMap>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckHomomorphicMap }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_c2fb_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if op_eq_NameRef_f06d(
                &CheckHomomorphicMap::options(candidate as *const CheckHomomorphicMap),
                &forward_as_tuple_NameRef_0991(args, args_4, args_5, args_6),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckHomomorphicMap;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckHomomorphicMap>()
    }

    #[inline]
    pub unsafe fn FindExpression_e9c1(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const CheckType,
        args_4: *const InstanceType,
        args_5: *const InstanceType,
    ) -> *mut CheckInstanceType {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckInstanceType>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckInstanceType>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckInstanceType }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if op_eq_CheckType_090f(
                &CheckInstanceType::options(candidate as *const CheckInstanceType),
                &forward_as_tuple_CheckType_ref_4363(args, args_4, args_5),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckInstanceType;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckInstanceType>()
    }

    #[inline]
    pub unsafe fn FindExpression_c5dc(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut CheckType,
        args_4: *mut InstanceType,
        args_5: *mut InstanceType,
    ) -> *mut CheckInstanceType {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckInstanceType>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckInstanceType>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckInstanceType }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if op_eq_CheckType_5550(
                &CheckInstanceType::options(candidate as *const CheckInstanceType),
                &forward_as_tuple_CheckType_9040(args, args_4, args_5),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckInstanceType;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckInstanceType>()
    }

    #[inline]
    pub unsafe fn FindExpression_da3b(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *const AssertCondition,
        args_4: *const DeoptimizeReason,
    ) -> *mut CheckInt32Condition {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckInt32Condition>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckInt32Condition>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckInt32Condition }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if op_eq_AssertCondition_5410(
                &CheckInt32Condition::options(candidate as *const CheckInt32Condition),
                &forward_as_tuple_AssertCondition_ref::<*const AssertCondition, *const DeoptimizeReason>(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckInt32Condition;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckInt32Condition>()
    }

    #[inline]
    pub unsafe fn FindExpression_b793(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *mut AssertCondition,
        args_4: *mut DeoptimizeReason,
    ) -> *mut CheckInt32Condition {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckInt32Condition>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckInt32Condition>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckInt32Condition }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if op_eq_tuple_AssertCondition_DeoptimizeReason_ref(
                &CheckInt32Condition::options(candidate as *const CheckInt32Condition),
                &forward_as_tuple_AssertCondition_ref::<*mut AssertCondition, *mut DeoptimizeReason>(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckInt32Condition;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckInt32Condition>()
    }

    #[inline]
    pub unsafe fn FindExpression_541f(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *mut AssertCondition,
        args_4: *mut DeoptimizeReason,
    ) -> *mut CheckInt32Condition {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckInt32Condition>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckInt32Condition>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckInt32Condition }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if op_eq_tuple_AssertCondition_DeoptimizeReason_ref(
                &CheckInt32Condition::options(candidate as *const CheckInt32Condition),
                &forward_as_tuple_AssertCondition_DeoptimizeReason(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckInt32Condition;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckInt32Condition>()
    }

    #[inline]
    pub unsafe fn FindExpression_f816(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *const ExternalArrayType,
    ) -> *mut CheckJSDataViewBounds {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckJSDataViewBounds>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckJSDataViewBounds>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckJSDataViewBounds }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_361cb(
                &CheckJSDataViewBounds::options(candidate as *const CheckJSDataViewBounds),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const ExternalArrayType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckJSDataViewBounds;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckJSDataViewBounds>()
    }

    #[inline]
    pub unsafe fn FindExpression_54e5(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *mut ExternalArrayType,
    ) -> *mut CheckJSDataViewBounds {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckJSDataViewBounds>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckJSDataViewBounds>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckJSDataViewBounds }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_e6113(
                &CheckJSDataViewBounds::options(candidate as *const CheckJSDataViewBounds),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut ExternalArrayType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckJSDataViewBounds;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckJSDataViewBounds>()
    }

    #[inline]
    pub unsafe fn FindExpression_0cb2(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const CheckType,
    ) -> *mut CheckJSReceiverOrNullOrUndefined {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckJSReceiverOrNullOrUndefined>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckJSReceiverOrNullOrUndefined>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckJSReceiverOrNullOrUndefined }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_781c5(
                &CheckJSReceiverOrNullOrUndefined::options(candidate as *const CheckJSReceiverOrNullOrUndefined),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckJSReceiverOrNullOrUndefined;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckJSReceiverOrNullOrUndefined>()
    }

    #[inline]
    pub unsafe fn FindExpression_d512(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut CheckType,
    ) -> *mut CheckJSReceiverOrNullOrUndefined {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckJSReceiverOrNullOrUndefined>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckJSReceiverOrNullOrUndefined>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckJSReceiverOrNullOrUndefined }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &CheckJSReceiverOrNullOrUndefined::options(candidate as *const CheckJSReceiverOrNullOrUndefined),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckJSReceiverOrNullOrUndefined;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckJSReceiverOrNullOrUndefined>()
    }

    #[inline]
    pub unsafe fn FindExpression_CheckMaglevType_NodeType_ref(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut NodeType,
    ) -> *mut CheckMaglevType {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckMaglevType>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckMaglevType>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckMaglevType }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_CheckMaglevType_NodeType_ref_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_e6113(
                &CheckMaglevType::options(candidate as *const CheckMaglevType),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut NodeType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckMaglevType;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckMaglevType>()
    }

    #[inline]
    pub unsafe fn FindExpression_3ca6(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *const ZoneCompactSet<MapRef>,
    ) -> *mut CheckMapsWithAlreadyLoadedMap {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckMapsWithAlreadyLoadedMap>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckMapsWithAlreadyLoadedMap>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckMapsWithAlreadyLoadedMap }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_3ca6_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if op_eq_b9d1(
                &CheckMapsWithAlreadyLoadedMap::options(candidate as *const CheckMapsWithAlreadyLoadedMap),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const ZoneCompactSet<MapRef>>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckMapsWithAlreadyLoadedMap;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckMapsWithAlreadyLoadedMap>()
    }

    #[inline]
    pub unsafe fn maglev_FindExpression_CheckNumber_Conversion_ref_u32_array_ValueNode_ptr_1_ref_Conversion_ref_69_e94a9(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const Object_Conversion,
    ) -> *mut CheckNumber {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckNumber>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckNumber>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckNumber }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_781c5(
                &CheckNumber::options(candidate as *const CheckNumber),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const Object_Conversion>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckNumber;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckNumber>()
    }

    #[inline]
    pub unsafe fn maglev_FindExpression_CheckNumber_Conversion_ref_u32_array_ValueNode_ptr_1_ref_Conversion_ref_69_de243(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut Object_Conversion,
    ) -> *mut CheckNumber {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckNumber>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckNumber>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckNumber }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &CheckNumber::options(candidate as *const CheckNumber),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut Object_Conversion>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckNumber;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckNumber>()
    }

    #[inline]
    pub unsafe fn FindExpression_CheckNumber_Conversion(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut Object_Conversion,
    ) -> *mut CheckNumber {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckNumber>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckNumber>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckNumber }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &CheckNumber::options(candidate as *const CheckNumber),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut Object_Conversion>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckNumber;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckNumber>()
    }

    #[inline]
    pub unsafe fn FindExpression_CheckString_CheckType_ref(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const CheckType,
    ) -> *mut CheckString {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckString>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckString>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckString }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_781c5(
                &CheckString::options(candidate as *const CheckString),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckString;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckString>()
    }

    #[inline]
    pub unsafe fn FindExpression_CheckString_CheckType(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut CheckType,
    ) -> *mut CheckString {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckString>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckString>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckString }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &CheckString::options(candidate as *const CheckString),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckString;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckString>()
    }

    #[inline]
    pub unsafe fn FindExpression_6c03(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const CheckType,
    ) -> *mut CheckStringOrOddball {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckStringOrOddball>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckStringOrOddball>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckStringOrOddball }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_781c5(
                &CheckStringOrOddball::options(candidate as *const CheckStringOrOddball),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckStringOrOddball;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckStringOrOddball>()
    }

    #[inline]
    pub unsafe fn FindExpression_CheckStringOrOddball_CheckType(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut CheckType,
    ) -> *mut CheckStringOrOddball {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckStringOrOddball>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckStringOrOddball>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckStringOrOddball }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &CheckStringOrOddball::options(candidate as *const CheckStringOrOddball),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckStringOrOddball;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckStringOrOddball>()
    }

    #[inline]
    pub unsafe fn FindExpression_5956(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const CheckType,
    ) -> *mut CheckStringOrStringWrapper {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckStringOrStringWrapper>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckStringOrStringWrapper>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckStringOrStringWrapper }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_781c5(
                &CheckStringOrStringWrapper::options(candidate as *const CheckStringOrStringWrapper),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckStringOrStringWrapper;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckStringOrStringWrapper>()
    }

    #[inline]
    pub unsafe fn FindExpression_4693(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut CheckType,
    ) -> *mut CheckStringOrStringWrapper {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckStringOrStringWrapper>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckStringOrStringWrapper>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckStringOrStringWrapper }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &CheckStringOrStringWrapper::options(candidate as *const CheckStringOrStringWrapper),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckStringOrStringWrapper;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckStringOrStringWrapper>()
    }

    #[inline]
    pub unsafe fn FindExpression_CheckSymbol_CheckType_ref(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const CheckType,
    ) -> *mut CheckSymbol {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckSymbol>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckSymbol>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckSymbol }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_781c5(
                &CheckSymbol::options(candidate as *const CheckSymbol),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckSymbol;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckSymbol>()
    }

    #[inline]
    pub unsafe fn FindExpression_CheckSymbol_CheckType(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut CheckType,
    ) -> *mut CheckSymbol {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckSymbol>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckSymbol>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckSymbol }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &CheckSymbol::options(candidate as *const CheckSymbol),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckSymbol;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckSymbol>()
    }

    #[inline]
    pub unsafe fn FindExpression_25a1(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut TypedArrayAccessMode,
    ) -> *mut CheckTypedArrayValid {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckTypedArrayValid>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckTypedArrayValid>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckTypedArrayValid }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_25a1_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &CheckTypedArrayValid::options(candidate as *const CheckTypedArrayValid),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut TypedArrayAccessMode>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckTypedArrayValid;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckTypedArrayValid>()
    }

    #[inline]
    pub unsafe fn FindExpression_CheckValue_5993(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const HeapObjectRef,
        args_4: *const DeoptimizeReason,
    ) -> *mut CheckValue {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckValue>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckValue>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckValue }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if op_eq_HeapObjectRef_ce3c(
                &CheckValue::options(candidate as *const CheckValue),
                &forward_as_tuple_HeapObjectRef_ref::<*const HeapObjectRef, *const DeoptimizeReason>(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckValue;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckValue>()
    }

    #[inline]
    pub unsafe fn FindExpression_CheckValue_435f(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut HeapObjectRef,
        args_4: *mut DeoptimizeReason,
    ) -> *mut CheckValue {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckValue>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckValue>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckValue }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if op_eq_tuple_HeapObjectRef_DeoptimizeReason_ref(
                &CheckValue::options(candidate as *const CheckValue),
                &forward_as_tuple_HeapObjectRef_ref::<*mut HeapObjectRef, *mut DeoptimizeReason>(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckValue;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckValue>()
    }

    #[inline]
    pub unsafe fn FindExpression_CheckValue_801c(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut HeapObjectRef,
        args_4: *mut DeoptimizeReason,
    ) -> *mut CheckValue {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckValue>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckValue>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckValue }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if op_eq_tuple_HeapObjectRef_DeoptimizeReason_ref(
                &CheckValue::options(candidate as *const CheckValue),
                &forward_as_tuple_HeapObjectRef_DeoptimizeReason(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckValue;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckValue>()
    }

    #[inline]
    pub unsafe fn FindExpression_8a7d(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const i32,
        args_4: *const DeoptimizeReason,
    ) -> *mut CheckValueEqualsInt32 {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckValueEqualsInt32>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckValueEqualsInt32>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckValueEqualsInt32 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if op_eq_i32_3b68(
                &CheckValueEqualsInt32::options(candidate as *const CheckValueEqualsInt32),
                &forward_as_tuple_i32_ref_DeoptimizeReason_ref_1154::<*const i32, *const DeoptimizeReason>(
                    args, args_4,
                ),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckValueEqualsInt32;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckValueEqualsInt32>()
    }

    #[inline]
    pub unsafe fn FindExpression_2d2e(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut i32,
        args_4: *mut DeoptimizeReason,
    ) -> *mut CheckValueEqualsInt32 {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckValueEqualsInt32>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckValueEqualsInt32>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckValueEqualsInt32 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if op_eq_i32_ae9c(
                &CheckValueEqualsInt32::options(candidate as *const CheckValueEqualsInt32),
                &forward_as_tuple_i32_ref_DeoptimizeReason_ref_1154::<*mut i32, *mut DeoptimizeReason>(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckValueEqualsInt32;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckValueEqualsInt32>()
    }

    #[inline]
    pub unsafe fn FindExpression_4b55(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const InternalizedStringRef,
        args_4: *const DeoptimizeReason,
    ) -> *mut CheckValueEqualsString {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckValueEqualsString>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckValueEqualsString>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckValueEqualsString }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if op_eq_339f(
                &CheckValueEqualsString::options(candidate as *const CheckValueEqualsString),
                &forward_as_tuple_InternalizedStringRef_ref::<*const InternalizedStringRef, *const DeoptimizeReason>(
                    args, args_4,
                ),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckValueEqualsString;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckValueEqualsString>()
    }

    #[inline]
    pub unsafe fn FindExpression_9408(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut InternalizedStringRef,
        args_4: *mut DeoptimizeReason,
    ) -> *mut CheckValueEqualsString {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckValueEqualsString>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckValueEqualsString>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckValueEqualsString }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if op_eq_97dc(
                &CheckValueEqualsString::options(candidate as *const CheckValueEqualsString),
                &forward_as_tuple_InternalizedStringRef_ref::<*mut InternalizedStringRef, *mut DeoptimizeReason>(
                    args, args_4,
                ),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckValueEqualsString;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckValueEqualsString>()
    }

    #[inline]
    pub unsafe fn FindExpression_226b(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const CheckType,
    ) -> *mut CheckedInternalizedString {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckedInternalizedString>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckedInternalizedString>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckedInternalizedString }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_781c5(
                &CheckedInternalizedString::options(candidate as *const CheckedInternalizedString),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckedInternalizedString;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckedInternalizedString>()
    }

    #[inline]
    pub unsafe fn FindExpression_dcd2(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut CheckType,
    ) -> *mut CheckedInternalizedString {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckedInternalizedString>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckedInternalizedString>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckedInternalizedString }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &CheckedInternalizedString::options(candidate as *const CheckedInternalizedString),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckedInternalizedString;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckedInternalizedString>()
    }

    #[inline]
    pub unsafe fn FindExpression_4be9(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const NodeType,
    ) -> *mut CheckedNumberOrOddballToFloat64 {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckedNumberOrOddballToFloat64>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckedNumberOrOddballToFloat64>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckedNumberOrOddballToFloat64 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_361cb(
                &CheckedNumberOrOddballToFloat64::options(candidate as *const CheckedNumberOrOddballToFloat64),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const NodeType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckedNumberOrOddballToFloat64;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckedNumberOrOddballToFloat64>()
    }

    #[inline]
    pub unsafe fn FindExpression_296c(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut NodeType,
    ) -> *mut CheckedNumberOrOddballToFloat64 {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckedNumberOrOddballToFloat64>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckedNumberOrOddballToFloat64>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckedNumberOrOddballToFloat64 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_e6113(
                &CheckedNumberOrOddballToFloat64::options(candidate as *const CheckedNumberOrOddballToFloat64),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut NodeType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckedNumberOrOddballToFloat64;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckedNumberOrOddballToFloat64>()
    }

    #[inline]
    pub unsafe fn FindExpression_020e(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const NodeType,
    ) -> *mut CheckedNumberOrOddballToHoleyFloat64 {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckedNumberOrOddballToHoleyFloat64>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckedNumberOrOddballToHoleyFloat64>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_c34b }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_361cb(
                &CheckedNumberOrOddballToHoleyFloat64::options(
                    candidate as *const CheckedNumberOrOddballToHoleyFloat64,
                ),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const NodeType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckedNumberOrOddballToHoleyFloat64;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckedNumberOrOddballToHoleyFloat64>()
    }

    #[inline]
    pub unsafe fn FindExpression_5afc(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut NodeType,
    ) -> *mut CheckedNumberOrOddballToHoleyFloat64 {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckedNumberOrOddballToHoleyFloat64>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckedNumberOrOddballToHoleyFloat64>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_c34b }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_e6113(
                &CheckedNumberOrOddballToHoleyFloat64::options(
                    candidate as *const CheckedNumberOrOddballToHoleyFloat64,
                ),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut NodeType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckedNumberOrOddballToHoleyFloat64;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckedNumberOrOddballToHoleyFloat64>()
    }

    #[inline]
    pub unsafe fn FindExpression_5b5c(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const CheckType,
    ) -> *mut CheckedObjectToIndex {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckedObjectToIndex>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckedObjectToIndex>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckedObjectToIndex }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_781c5(
                &CheckedObjectToIndex::options(candidate as *const CheckedObjectToIndex),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckedObjectToIndex;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckedObjectToIndex>()
    }

    #[inline]
    pub unsafe fn FindExpression_CheckedObjectToIndex_CheckType(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut CheckType,
    ) -> *mut CheckedObjectToIndex {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<CheckedObjectToIndex>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<CheckedObjectToIndex>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_CheckedObjectToIndex }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &CheckedObjectToIndex::options(candidate as *const CheckedObjectToIndex),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut CheckedObjectToIndex;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<CheckedObjectToIndex>()
    }

    #[inline]
    pub unsafe fn FindExpression_Float64Compare_Operation(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *mut Operation,
    ) -> *mut Float64Compare {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<Float64Compare>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<Float64Compare>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_Float64Compare }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_dc5ed(
                &Float64Compare::options(candidate as *const Float64Compare),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut Operation>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut Float64Compare;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<Float64Compare>()
    }

    #[inline]
    pub unsafe fn FindExpression_Float64Compare_Operation_ref(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *const Operation,
    ) -> *mut Float64Compare {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<Float64Compare>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<Float64Compare>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_Float64Compare }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_2de97(
                &Float64Compare::options(candidate as *const Float64Compare),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const Operation>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut Float64Compare;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<Float64Compare>()
    }

    #[inline]
    pub unsafe fn FindExpression_027d(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *const Float64Ieee754Binary_Ieee754Function,
    ) -> *mut Float64Ieee754Binary {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<Float64Ieee754Binary>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<Float64Ieee754Binary>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_Float64Ieee754Binary }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_2de97(
                &Float64Ieee754Binary::options(candidate as *const Float64Ieee754Binary),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const Float64Ieee754Binary_Ieee754Function>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut Float64Ieee754Binary;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<Float64Ieee754Binary>()
    }

    #[inline]
    pub unsafe fn FindExpression_44a0(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *mut Float64Ieee754Binary_Ieee754Function,
    ) -> *mut Float64Ieee754Binary {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<Float64Ieee754Binary>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<Float64Ieee754Binary>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_Float64Ieee754Binary }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_dc5ed(
                &Float64Ieee754Binary::options(candidate as *const Float64Ieee754Binary),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut Float64Ieee754Binary_Ieee754Function>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut Float64Ieee754Binary;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<Float64Ieee754Binary>()
    }

    #[inline]
    pub unsafe fn FindExpression_b70b(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const Float64Ieee754Unary_Ieee754Function,
    ) -> *mut Float64Ieee754Unary {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<Float64Ieee754Unary>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<Float64Ieee754Unary>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_Float64Ieee754Unary }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_2de97(
                &Float64Ieee754Unary::options(candidate as *const Float64Ieee754Unary),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const Float64Ieee754Unary_Ieee754Function>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut Float64Ieee754Unary;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<Float64Ieee754Unary>()
    }

    #[inline]
    pub unsafe fn FindExpression_dd9b(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut Float64Ieee754Unary_Ieee754Function,
    ) -> *mut Float64Ieee754Unary {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<Float64Ieee754Unary>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<Float64Ieee754Unary>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_Float64Ieee754Unary }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_dc5ed(
                &Float64Ieee754Unary::options(candidate as *const Float64Ieee754Unary),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut Float64Ieee754Unary_Ieee754Function>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut Float64Ieee754Unary;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<Float64Ieee754Unary>()
    }

    #[inline]
    pub unsafe fn maglev_FindExpression_Float64Round_Kind_ref_u32_array_ValueNode_ptr_1_ref_Kind_ref_693_84c2f(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const Float64Round_Kind,
    ) -> *mut Float64Round {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<Float64Round>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<Float64Round>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_Float64Round }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_781c5(
                &Float64Round::options(candidate as *const Float64Round),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const Float64Round_Kind>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut Float64Round;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<Float64Round>()
    }

    #[inline]
    pub unsafe fn maglev_FindExpression_Float64Round_Kind_ref_u32_array_ValueNode_ptr_1_ref_Kind_ref_693_d3186(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut Float64Round_Kind,
    ) -> *mut Float64Round {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<Float64Round>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<Float64Round>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_Float64Round }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &Float64Round::options(candidate as *const Float64Round),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut Float64Round_Kind>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut Float64Round;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<Float64Round>()
    }

    #[inline]
    pub unsafe fn FindExpression_Float64Round_Kind(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut Float64Round_Kind,
    ) -> *mut Float64Round {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<Float64Round>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<Float64Round>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_Float64Round }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &Float64Round::options(candidate as *const Float64Round),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut Float64Round_Kind>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut Float64Round;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<Float64Round>()
    }

    #[inline]
    pub unsafe fn FindExpression_Float64ToBoolean_bool(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut bool,
    ) -> *mut Float64ToBoolean {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<Float64ToBoolean>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<Float64ToBoolean>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_Float64ToBoolean }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_bool_bool_ref_tuple_bool_ref_tuple_bool_ref_ref_1165_98a48(
                &Float64ToBoolean::options(candidate as *const Float64ToBoolean),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut bool>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut Float64ToBoolean;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<Float64ToBoolean>()
    }

    #[inline]
    pub unsafe fn FindExpression_Float64ToBoolean_bool_ref(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const bool,
    ) -> *mut Float64ToBoolean {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<Float64ToBoolean>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<Float64ToBoolean>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_Float64ToBoolean }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_bool_bool_ref_tuple_bool_ref_tuple_bool_ref_ref_1165_35576(
                &Float64ToBoolean::options(candidate as *const Float64ToBoolean),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const bool>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut Float64ToBoolean;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<Float64ToBoolean>()
    }

    #[inline]
    pub unsafe fn FindExpression_Float64ToSilencedFloat64(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
    ) -> *mut Float64ToSilencedFloat64 {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<Float64ToSilencedFloat64>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<Float64ToSilencedFloat64>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_Float64ToSilencedFloat64 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if crate::src::copies::lib::tuple::op_eq(
                Float64ToSilencedFloat64::options(candidate as *const Float64ToSilencedFloat64),
                forward_as_tuple(),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut Float64ToSilencedFloat64;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<Float64ToSilencedFloat64>()
    }

    #[inline]
    pub unsafe fn FindExpression_Float64ToTagged_6f35(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const NumberConversionMode,
    ) -> *mut Float64ToTagged {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<Float64ToTagged>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<Float64ToTagged>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_Float64ToTagged }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_781c5(
                &Float64ToTagged::options(candidate as *const Float64ToTagged),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const NumberConversionMode>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut Float64ToTagged;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<Float64ToTagged>()
    }

    #[inline]
    pub unsafe fn FindExpression_Float64ToTagged_fe80(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut NumberConversionMode,
    ) -> *mut Float64ToTagged {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<Float64ToTagged>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<Float64ToTagged>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_Float64ToTagged }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &Float64ToTagged::options(candidate as *const Float64ToTagged),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut NumberConversionMode>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut Float64ToTagged;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<Float64ToTagged>()
    }

    #[inline]
    pub unsafe fn FindExpression_43de(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_92459<*mut ValueNode>,
    ) -> *mut GetContinuationPreservedEmbedderData {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<GetContinuationPreservedEmbedderData>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<GetContinuationPreservedEmbedderData>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_1ed2 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_43de_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if crate::src::copies::lib::tuple::op_eq(NodeBase::options(candidate), forward_as_tuple()) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_92459::<*mut ValueNode>::begin(inputs).__i_,
                    __Cr_array_92459::<*mut ValueNode>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).size() {
                    return candidate as *mut GetContinuationPreservedEmbedderData;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<GetContinuationPreservedEmbedderData>()
    }

    #[inline]
    pub unsafe fn FindExpression_1739(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const NumberConversionMode,
    ) -> *mut HoleyFloat64ToTagged {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<HoleyFloat64ToTagged>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<HoleyFloat64ToTagged>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_HoleyFloat64ToTagged }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_781c5(
                &HoleyFloat64ToTagged::options(candidate as *const HoleyFloat64ToTagged),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const NumberConversionMode>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut HoleyFloat64ToTagged;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<HoleyFloat64ToTagged>()
    }

    #[inline]
    pub unsafe fn FindExpression_a241(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut NumberConversionMode,
    ) -> *mut HoleyFloat64ToTagged {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<HoleyFloat64ToTagged>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<HoleyFloat64ToTagged>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_HoleyFloat64ToTagged }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &HoleyFloat64ToTagged::options(candidate as *const HoleyFloat64ToTagged),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut NumberConversionMode>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut HoleyFloat64ToTagged;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<HoleyFloat64ToTagged>()
    }

    #[inline]
    pub unsafe fn FindExpression_InitialValue_3f7f(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_92459<*mut ValueNode>,
        args: *mut Register,
        args_4: *mut NodeType,
    ) -> *mut InitialValue {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<InitialValue>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<InitialValue>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_InitialValue }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if op_eq_tuple_Register_NodeType_ref(
                &InitialValue::options(candidate as *const InitialValue),
                &forward_as_tuple_Register_ref_NodeType_ref(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_92459::<*mut ValueNode>::begin(inputs).__i_,
                    __Cr_array_92459::<*mut ValueNode>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).size() {
                    return candidate as *mut InitialValue;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<InitialValue>()
    }

    #[inline]
    pub unsafe fn FindExpression_InitialValue_Register_NodeType(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_92459<*mut ValueNode>,
        args: *mut Register,
        args_4: *mut NodeType,
    ) -> *mut InitialValue {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<InitialValue>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<InitialValue>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_InitialValue }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if op_eq_tuple_Register_NodeType_ref(
                &InitialValue::options(candidate as *const InitialValue),
                &forward_as_tuple_Register_NodeType(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_92459::<*mut ValueNode>::begin(inputs).__i_,
                    __Cr_array_92459::<*mut ValueNode>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).size() {
                    return candidate as *mut InitialValue;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<InitialValue>()
    }

    #[inline]
    pub unsafe fn FindExpression_Int32Compare_Operation(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *mut Operation,
    ) -> *mut Int32Compare {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<Int32Compare>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<Int32Compare>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_Int32Compare }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_dc5ed(
                &Int32Compare::options(candidate as *const Int32Compare),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut Operation>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut Int32Compare;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<Int32Compare>()
    }

    #[inline]
    pub unsafe fn FindExpression_Int32Compare_Operation_ref(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *const Operation,
    ) -> *mut Int32Compare {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<Int32Compare>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<Int32Compare>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_Int32Compare }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_2de97(
                &Int32Compare::options(candidate as *const Int32Compare),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const Operation>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut Int32Compare;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<Int32Compare>()
    }

    #[inline]
    pub unsafe fn FindExpression_Int32ToBoolean_bool(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut bool,
    ) -> *mut Int32ToBoolean {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<Int32ToBoolean>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<Int32ToBoolean>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_Int32ToBoolean }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_bool_bool_ref_tuple_bool_ref_tuple_bool_ref_ref_1165_98a48(
                &Int32ToBoolean::options(candidate as *const Int32ToBoolean),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut bool>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut Int32ToBoolean;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<Int32ToBoolean>()
    }

    #[inline]
    pub unsafe fn FindExpression_Int32ToBoolean_bool_ref(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const bool,
    ) -> *mut Int32ToBoolean {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<Int32ToBoolean>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<Int32ToBoolean>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_Int32ToBoolean }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_bool_bool_ref_tuple_bool_ref_tuple_bool_ref_ref_1165_35576(
                &Int32ToBoolean::options(candidate as *const Int32ToBoolean),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const bool>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut Int32ToBoolean;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<Int32ToBoolean>()
    }

    #[inline]
    pub unsafe fn FindExpression_Int32ToNumber_6cca(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const NumberConversionMode,
    ) -> *mut Int32ToNumber {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<Int32ToNumber>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<Int32ToNumber>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_Int32ToNumber }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_781c5(
                &Int32ToNumber::options(candidate as *const Int32ToNumber),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const NumberConversionMode>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut Int32ToNumber;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<Int32ToNumber>()
    }

    #[inline]
    pub unsafe fn FindExpression_Int32ToNumber_0dae(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut NumberConversionMode,
    ) -> *mut Int32ToNumber {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<Int32ToNumber>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<Int32ToNumber>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_Int32ToNumber }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &Int32ToNumber::options(candidate as *const Int32ToNumber),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut NumberConversionMode>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut Int32ToNumber;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<Int32ToNumber>()
    }

    #[inline]
    pub unsafe fn FindExpression_IntPtrToBoolean_bool(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut bool,
    ) -> *mut IntPtrToBoolean {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<IntPtrToBoolean>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<IntPtrToBoolean>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_IntPtrToBoolean }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_bool_bool_ref_tuple_bool_ref_tuple_bool_ref_ref_1165_98a48(
                &IntPtrToBoolean::options(candidate as *const IntPtrToBoolean),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut bool>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut IntPtrToBoolean;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<IntPtrToBoolean>()
    }

    #[inline]
    pub unsafe fn FindExpression_IntPtrToBoolean_bool_ref(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const bool,
    ) -> *mut IntPtrToBoolean {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<IntPtrToBoolean>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<IntPtrToBoolean>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_IntPtrToBoolean }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_bool_bool_ref_tuple_bool_ref_tuple_bool_ref_ref_1165_35576(
                &IntPtrToBoolean::options(candidate as *const IntPtrToBoolean),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const bool>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut IntPtrToBoolean;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<IntPtrToBoolean>()
    }

    #[inline]
    pub unsafe fn FindExpression_LoadContextSlot_i32_ref(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut i32,
    ) -> *mut LoadContextSlot {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadContextSlot>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadContextSlot>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_LoadContextSlot }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_LoadContextSlot_i32_ref_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &LoadContextSlot::options(candidate as *const LoadContextSlot),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut i32>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut LoadContextSlot;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadContextSlot>()
    }

    #[inline]
    pub unsafe fn FindExpression_6eec(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut i32,
        args_4: *mut MaybeAssignedFlag,
    ) -> *mut LoadContextSlotNoCells {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadContextSlotNoCells>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadContextSlotNoCells>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_LoadContextSlotNoCells }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(maglev_KnownNodeAspects_FindExpression_op_699_749d8)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if op_eq_tuple_i32_MaybeAssignedFlag_ref(
                &LoadContextSlotNoCells::options(candidate as *const LoadContextSlotNoCells),
                &forward_as_tuple_i32_ref_MaybeAssignedFlag_ref(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut LoadContextSlotNoCells;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadContextSlotNoCells>()
    }

    #[inline]
    pub unsafe fn FindExpression_0faa(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut i32,
        args_4: *mut MaybeAssignedFlag,
    ) -> *mut LoadContextSlotNoCells {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadContextSlotNoCells>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadContextSlotNoCells>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_LoadContextSlotNoCells }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(maglev_KnownNodeAspects_FindExpression_op_699_749d8)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if op_eq_tuple_i32_MaybeAssignedFlag_ref(
                &LoadContextSlotNoCells::options(candidate as *const LoadContextSlotNoCells),
                &forward_as_tuple_i32_ref_MaybeAssignedFlag(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut LoadContextSlotNoCells;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadContextSlotNoCells>()
    }

    #[inline]
    pub unsafe fn FindExpression_LoadDataViewByteLength(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
    ) -> *mut LoadDataViewByteLength {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadDataViewByteLength>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadDataViewByteLength>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_LoadDataViewByteLength }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_LoadDataViewByteLength_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if crate::src::copies::lib::tuple::op_eq(
                LoadDataViewByteLength::options(candidate as *const LoadDataViewByteLength),
                forward_as_tuple(),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut LoadDataViewByteLength;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadDataViewByteLength>()
    }

    #[inline]
    pub unsafe fn FindExpression_LoadDataViewDataPointer(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
    ) -> *mut LoadDataViewDataPointer {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadDataViewDataPointer>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadDataViewDataPointer>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_LoadDataViewDataPointer }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_LoadDataViewDataPointer_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if crate::src::copies::lib::tuple::op_eq(
                LoadDataViewDataPointer::options(candidate as *const LoadDataViewDataPointer),
                forward_as_tuple(),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut LoadDataViewDataPointer;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadDataViewDataPointer>()
    }

    #[inline]
    pub unsafe fn FindExpression_2268(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut JSTypedArrayRef,
        args_4: *mut ElementsKind,
    ) -> *mut LoadDoubleConstantTypedArrayElement {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadDoubleConstantTypedArrayElement>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadDoubleConstantTypedArrayElement>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_d31b }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_2268_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if op_eq_JSTypedArrayRef_0a2d(
                &LoadDoubleConstantTypedArrayElement::options(candidate as *const LoadDoubleConstantTypedArrayElement),
                &forward_as_tuple_1da2(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut LoadDoubleConstantTypedArrayElement;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadDoubleConstantTypedArrayElement>()
    }

    #[inline]
    pub unsafe fn FindExpression_45a6(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 4>,
        args: *mut ExternalArrayType,
    ) -> *mut LoadDoubleDataViewElement {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadDoubleDataViewElement>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadDoubleDataViewElement>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_LoadDoubleDataViewElement }>(candidate)
            && NodeBase::input_count(candidate) as usize
                == __Cr_array_b7f31::<*mut ValueNode, 4>::__Cr_size_const_4e757(inputs);
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_45a6_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_e6113(
                &LoadDoubleDataViewElement::options(candidate as *const LoadDoubleDataViewElement),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut ExternalArrayType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 4>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 4>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == __Cr_array_b7f31::<*mut ValueNode, 4>::__Cr_size_const_4e757(inputs) {
                    return candidate as *mut LoadDoubleDataViewElement;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadDoubleDataViewElement>()
    }

    #[inline]
    pub unsafe fn FindExpression_3144(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *mut ElementsKind,
    ) -> *mut LoadDoubleTypedArrayElement {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadDoubleTypedArrayElement>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadDoubleTypedArrayElement>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_LoadDoubleTypedArrayElement }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_3144_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_dc5ed(
                &LoadDoubleTypedArrayElement::options(candidate as *const LoadDoubleTypedArrayElement),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut ElementsKind>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut LoadDoubleTypedArrayElement;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadDoubleTypedArrayElement>()
    }

    #[inline]
    pub unsafe fn FindExpression_911a(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *mut LoadType,
    ) -> *mut LoadFixedArrayElement {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadFixedArrayElement>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadFixedArrayElement>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_LoadFixedArrayElement }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(maglev_KnownNodeAspects_FindExpression_op_699_6fdb2)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &LoadFixedArrayElement::options(candidate as *const LoadFixedArrayElement),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut LoadType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut LoadFixedArrayElement;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadFixedArrayElement>()
    }

    #[inline]
    pub unsafe fn FindExpression_LoadFixedArrayElement_LoadType(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *mut LoadType,
    ) -> *mut LoadFixedArrayElement {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadFixedArrayElement>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadFixedArrayElement>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_LoadFixedArrayElement }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(maglev_KnownNodeAspects_FindExpression_op_699_6fdb2)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &LoadFixedArrayElement::options(candidate as *const LoadFixedArrayElement),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut LoadType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut LoadFixedArrayElement;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadFixedArrayElement>()
    }

    #[inline]
    pub unsafe fn FindExpression_LoadFloat64_i32(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut i32,
    ) -> *mut LoadFloat64 {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadFloat64>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadFloat64>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_LoadFloat64 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_LoadFloat64_i32_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &LoadFloat64::options(candidate as *const LoadFloat64),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut i32>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut LoadFloat64;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadFloat64>()
    }

    #[inline]
    pub unsafe fn FindExpression_LoadInt32_i32(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut i32,
    ) -> *mut LoadInt32 {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadInt32>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadInt32>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_LoadInt32 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_LoadInt32_i32_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &LoadInt32::options(candidate as *const LoadInt32),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut i32>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut LoadInt32;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadInt32>()
    }

    #[inline]
    pub unsafe fn FindExpression_bef5(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 4>,
        args: *mut ExternalArrayType,
    ) -> *mut LoadInt32DataViewElement {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadInt32DataViewElement>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadInt32DataViewElement>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_LoadInt32DataViewElement }>(candidate)
            && NodeBase::input_count(candidate) as usize
                == __Cr_array_b7f31::<*mut ValueNode, 4>::__Cr_size_const_4e757(inputs);
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_bef5_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_e6113(
                &LoadInt32DataViewElement::options(candidate as *const LoadInt32DataViewElement),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut ExternalArrayType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 4>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 4>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == __Cr_array_b7f31::<*mut ValueNode, 4>::__Cr_size_const_4e757(inputs) {
                    return candidate as *mut LoadInt32DataViewElement;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadInt32DataViewElement>()
    }

    #[inline]
    pub unsafe fn FindExpression_e804(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut JSTypedArrayRef,
        args_4: *mut ElementsKind,
    ) -> *mut LoadSignedIntConstantTypedArrayElement {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadSignedIntConstantTypedArrayElement>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadSignedIntConstantTypedArrayElement>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_845e }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_e804_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if op_eq_JSTypedArrayRef_0a2d(
                &LoadSignedIntConstantTypedArrayElement::options(
                    candidate as *const LoadSignedIntConstantTypedArrayElement,
                ),
                &forward_as_tuple_1da2(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut LoadSignedIntConstantTypedArrayElement;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadSignedIntConstantTypedArrayElement>()
    }

    #[inline]
    pub unsafe fn FindExpression_5109(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *mut ElementsKind,
    ) -> *mut LoadSignedIntTypedArrayElement {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadSignedIntTypedArrayElement>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadSignedIntTypedArrayElement>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_LoadSignedIntTypedArrayElement }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_5109_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_dc5ed(
                &LoadSignedIntTypedArrayElement::options(candidate as *const LoadSignedIntTypedArrayElement),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut ElementsKind>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut LoadSignedIntTypedArrayElement;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadSignedIntTypedArrayElement>()
    }

    #[inline]
    pub unsafe fn FindExpression_LoadTaggedField_c79d(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut u32,
        args_4: *mut NodeType,
        args_5: *mut PropertyConstness,
        args_6: *mut PropertyKey,
        args_7: *mut IsArrayLength,
        args_8: *mut OptionalRef<MapRef>,
    ) -> *mut LoadTaggedField {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadTaggedField>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadTaggedField>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_LoadTaggedField }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(maglev_KnownNodeAspects_FindExpression_op_699_d5e94)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if op_eq_i32_NodeType_efec(
                &LoadTaggedField::options(candidate as *const LoadTaggedField),
                &forward_as_tuple_u32_ref_3252(args, args_4, args_5, args_6, args_7, args_8),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut LoadTaggedField;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadTaggedField>()
    }

    #[inline]
    pub unsafe fn FindExpression_b537(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut ElementsKind,
    ) -> *mut LoadTypedArrayLength {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadTypedArrayLength>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadTypedArrayLength>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_LoadTypedArrayLength }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_b537_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_dc5ed(
                &LoadTypedArrayLength::options(candidate as *const LoadTypedArrayLength),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut ElementsKind>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut LoadTypedArrayLength;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadTypedArrayLength>()
    }

    #[inline]
    pub unsafe fn FindExpression_f2c8(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 4>,
        args: *mut ExternalArrayType,
    ) -> *mut LoadUint32DataViewElement {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadUint32DataViewElement>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadUint32DataViewElement>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_LoadUint32DataViewElement }>(candidate)
            && NodeBase::input_count(candidate) as usize
                == __Cr_array_b7f31::<*mut ValueNode, 4>::__Cr_size_const_4e757(inputs);
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_f2c8_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_e6113(
                &LoadUint32DataViewElement::options(candidate as *const LoadUint32DataViewElement),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut ExternalArrayType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 4>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 4>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == __Cr_array_b7f31::<*mut ValueNode, 4>::__Cr_size_const_4e757(inputs) {
                    return candidate as *mut LoadUint32DataViewElement;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadUint32DataViewElement>()
    }

    #[inline]
    pub unsafe fn FindExpression_278c(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut JSTypedArrayRef,
        args_4: *mut ElementsKind,
    ) -> *mut LoadUnsignedIntConstantTypedArrayElement {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadUnsignedIntConstantTypedArrayElement>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadUnsignedIntConstantTypedArrayElement>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_d467 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_278c_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if op_eq_JSTypedArrayRef_0a2d(
                &LoadUnsignedIntConstantTypedArrayElement::options(
                    candidate as *const LoadUnsignedIntConstantTypedArrayElement,
                ),
                &forward_as_tuple_1da2(args, args_4),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut LoadUnsignedIntConstantTypedArrayElement;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadUnsignedIntConstantTypedArrayElement>()
    }

    #[inline]
    pub unsafe fn FindExpression_df10(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *mut ElementsKind,
    ) -> *mut LoadUnsignedIntTypedArrayElement {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<LoadUnsignedIntTypedArrayElement>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<LoadUnsignedIntTypedArrayElement>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_LoadUnsignedIntTypedArrayElement }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = !Node::needs_epoch_check(KnownNodeAspects_FindExpression_df10_op)
            || (*this).effect_epoch_
                <= (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.effect_epoch;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_dc5ed(
                &LoadUnsignedIntTypedArrayElement::options(candidate as *const LoadUnsignedIntTypedArrayElement),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut ElementsKind>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut LoadUnsignedIntTypedArrayElement;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<LoadUnsignedIntTypedArrayElement>()
    }

    #[inline]
    pub unsafe fn FindExpression_NewConsString(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 3>,
    ) -> *mut NewConsString {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<NewConsString>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<NewConsString>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_NewConsString }>(candidate)
            && NodeBase::input_count(candidate) as usize
                == __Cr_array_b7f31::<*mut ValueNode, 3>::__Cr_size_const_4e757(inputs);
        let epoch_check = true;
        if sanity_check && epoch_check {
            if crate::src::copies::lib::tuple::op_eq(NodeBase::options(candidate), forward_as_tuple()) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 3>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 3>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == __Cr_array_b7f31::<*mut ValueNode, 3>::__Cr_size_const_4e757(inputs) {
                    return candidate as *mut NewConsString;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<NewConsString>()
    }

    #[inline]
    pub unsafe fn FindExpression_RestLength_i32(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_92459<*mut ValueNode>,
        args: *mut i32,
    ) -> *mut RestLength {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<RestLength>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<RestLength>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_RestLength }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).size();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &RestLength::options(candidate as *const RestLength),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut i32>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_92459::<*mut ValueNode>::begin(inputs).__i_,
                    __Cr_array_92459::<*mut ValueNode>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).size() {
                    return candidate as *mut RestLength;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<RestLength>()
    }

    #[inline]
    pub unsafe fn FindExpression_StringEqual_66ca(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *const StringEqualInputMode,
    ) -> *mut StringEqual {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<StringEqual>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<StringEqual>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_StringEqual }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_781c5(
                &StringEqual::options(candidate as *const StringEqual),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const StringEqualInputMode>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut StringEqual;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<StringEqual>()
    }

    #[inline]
    pub unsafe fn FindExpression_StringEqual_StringEqualInputMode(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 2>,
        args: *mut StringEqualInputMode,
    ) -> *mut StringEqual {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<StringEqual>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<StringEqual>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_StringEqual }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &StringEqual::options(candidate as *const StringEqual),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut StringEqualInputMode>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 2>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 2>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut StringEqual;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<StringEqual>()
    }

    #[inline]
    pub unsafe fn FindExpression_TestTypeOf_LiteralFlag_ref(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const TestTypeOfFlags_LiteralFlag,
    ) -> *mut TestTypeOf {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<TestTypeOf>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<TestTypeOf>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_TestTypeOf }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_2de97(
                &TestTypeOf::options(candidate as *const TestTypeOf),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const TestTypeOfFlags_LiteralFlag>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut TestTypeOf;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<TestTypeOf>()
    }

    #[inline]
    pub unsafe fn maglev_FindExpression_TestUndetectable_CheckType_ref_u32_array_ValueNode_ptr_1_ref_CheckType_ref_693_8e49d(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const CheckType,
    ) -> *mut TestUndetectable {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<TestUndetectable>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<TestUndetectable>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_TestUndetectable }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_781c5(
                &TestUndetectable::options(candidate as *const TestUndetectable),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut TestUndetectable;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<TestUndetectable>()
    }

    #[inline]
    pub unsafe fn maglev_FindExpression_TestUndetectable_CheckType_ref_u32_array_ValueNode_ptr_1_ref_CheckType_ref_693_196c8(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut CheckType,
    ) -> *mut TestUndetectable {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<TestUndetectable>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<TestUndetectable>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_TestUndetectable }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &TestUndetectable::options(candidate as *const TestUndetectable),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut TestUndetectable;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<TestUndetectable>()
    }

    #[inline]
    pub unsafe fn FindExpression_TestUndetectable_CheckType(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut CheckType,
    ) -> *mut TestUndetectable {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<TestUndetectable>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<TestUndetectable>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_TestUndetectable }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &TestUndetectable::options(candidate as *const TestUndetectable),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut TestUndetectable;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<TestUndetectable>()
    }

    #[inline]
    pub unsafe fn FindExpression_0860(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const NameRef,
    ) -> *mut ThrowReferenceErrorIfTdzHole {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<ThrowReferenceErrorIfTdzHole>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<ThrowReferenceErrorIfTdzHole>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_ThrowReferenceErrorIfTdzHole }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_NameRef_NameRef_ref_tuple_NameRef_ref_tuple_NameRef_ref_ref_1165_21352(
                &ThrowReferenceErrorIfTdzHole::options(candidate as *const ThrowReferenceErrorIfTdzHole),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const NameRef>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut ThrowReferenceErrorIfTdzHole;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<ThrowReferenceErrorIfTdzHole>()
    }

    #[inline]
    pub unsafe fn FindExpression_bff7(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut NameRef,
    ) -> *mut ThrowReferenceErrorIfTdzHole {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<ThrowReferenceErrorIfTdzHole>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<ThrowReferenceErrorIfTdzHole>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_ThrowReferenceErrorIfTdzHole }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_NameRef_NameRef_ref_tuple_NameRef_ref_tuple_NameRef_ref_ref_1165_ad141(
                &ThrowReferenceErrorIfTdzHole::options(candidate as *const ThrowReferenceErrorIfTdzHole),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut NameRef>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut ThrowReferenceErrorIfTdzHole;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<ThrowReferenceErrorIfTdzHole>()
    }

    #[inline]
    pub unsafe fn FindExpression_ToBoolean_CheckType_ref(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const CheckType,
    ) -> *mut ToBoolean {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<ToBoolean>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<ToBoolean>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_ToBoolean }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_781c5(
                &ToBoolean::options(candidate as *const ToBoolean),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut ToBoolean;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<ToBoolean>()
    }

    #[inline]
    pub unsafe fn FindExpression_ToBoolean_CheckType(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut CheckType,
    ) -> *mut ToBoolean {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<ToBoolean>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<ToBoolean>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_ToBoolean }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &ToBoolean::options(candidate as *const ToBoolean),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut ToBoolean;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<ToBoolean>()
    }

    #[inline]
    pub unsafe fn FindExpression_c56d(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const CheckType,
    ) -> *mut ToBooleanLogicalNot {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<ToBooleanLogicalNot>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<ToBooleanLogicalNot>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_ToBooleanLogicalNot }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_781c5(
                &ToBooleanLogicalNot::options(candidate as *const ToBooleanLogicalNot),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut ToBooleanLogicalNot;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<ToBooleanLogicalNot>()
    }

    #[inline]
    pub unsafe fn FindExpression_ToBooleanLogicalNot_CheckType(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut CheckType,
    ) -> *mut ToBooleanLogicalNot {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<ToBooleanLogicalNot>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<ToBooleanLogicalNot>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_ToBooleanLogicalNot }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_49d13(
                &ToBooleanLogicalNot::options(candidate as *const ToBooleanLogicalNot),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut CheckType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut ToBooleanLogicalNot;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<ToBooleanLogicalNot>()
    }

    #[inline]
    pub unsafe fn FindExpression_1f9a(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const NodeType,
    ) -> *mut TruncateCheckedNumberOrOddballToInt32 {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<TruncateCheckedNumberOrOddballToInt32>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<TruncateCheckedNumberOrOddballToInt32>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_45c8 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_361cb(
                &TruncateCheckedNumberOrOddballToInt32::options(
                    candidate as *const TruncateCheckedNumberOrOddballToInt32,
                ),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const NodeType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut TruncateCheckedNumberOrOddballToInt32;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<TruncateCheckedNumberOrOddballToInt32>()
    }

    #[inline]
    pub unsafe fn FindExpression_78fb(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut NodeType,
    ) -> *mut TruncateCheckedNumberOrOddballToInt32 {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<TruncateCheckedNumberOrOddballToInt32>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<TruncateCheckedNumberOrOddballToInt32>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_45c8 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_e6113(
                &TruncateCheckedNumberOrOddballToInt32::options(
                    candidate as *const TruncateCheckedNumberOrOddballToInt32,
                ),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut NodeType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut TruncateCheckedNumberOrOddballToInt32;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<TruncateCheckedNumberOrOddballToInt32>()
    }

    #[inline]
    pub unsafe fn FindExpression_d182(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const NodeType,
    ) -> *mut TruncateUnsafeNumberOrOddballToInt32 {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<TruncateUnsafeNumberOrOddballToInt32>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<TruncateUnsafeNumberOrOddballToInt32>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_c1d8 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_361cb(
                &TruncateUnsafeNumberOrOddballToInt32::options(
                    candidate as *const TruncateUnsafeNumberOrOddballToInt32,
                ),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const NodeType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut TruncateUnsafeNumberOrOddballToInt32;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<TruncateUnsafeNumberOrOddballToInt32>()
    }

    #[inline]
    pub unsafe fn FindExpression_162a(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut NodeType,
    ) -> *mut TruncateUnsafeNumberOrOddballToInt32 {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<TruncateUnsafeNumberOrOddballToInt32>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<TruncateUnsafeNumberOrOddballToInt32>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_c1d8 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_e6113(
                &TruncateUnsafeNumberOrOddballToInt32::options(
                    candidate as *const TruncateUnsafeNumberOrOddballToInt32,
                ),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut NodeType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut TruncateUnsafeNumberOrOddballToInt32;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<TruncateUnsafeNumberOrOddballToInt32>()
    }

    #[inline]
    pub unsafe fn FindExpression_d557(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut NodeType,
    ) -> *mut TruncateUnsafeNumberOrOddballToInt32 {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<TruncateUnsafeNumberOrOddballToInt32>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<TruncateUnsafeNumberOrOddballToInt32>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_c1d8 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_e6113(
                &TruncateUnsafeNumberOrOddballToInt32::options(
                    candidate as *const TruncateUnsafeNumberOrOddballToInt32,
                ),
                &__Cr_forward_as_tuple_T_1154_70407::<*mut NodeType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut TruncateUnsafeNumberOrOddballToInt32;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<TruncateUnsafeNumberOrOddballToInt32>()
    }

    #[inline]
    pub unsafe fn FindExpression_71b6(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const NodeType,
    ) -> *mut UnsafeNumberOrOddballToFloat64 {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<UnsafeNumberOrOddballToFloat64>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<UnsafeNumberOrOddballToFloat64>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_UnsafeNumberOrOddballToFloat64 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_361cb(
                &UnsafeNumberOrOddballToFloat64::options(candidate as *const UnsafeNumberOrOddballToFloat64),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const NodeType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut UnsafeNumberOrOddballToFloat64;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<UnsafeNumberOrOddballToFloat64>()
    }

    #[inline]
    pub unsafe fn FindExpression_55c0(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut NodeType,
    ) -> *mut UnsafeNumberOrOddballToFloat64 {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<UnsafeNumberOrOddballToFloat64>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<UnsafeNumberOrOddballToFloat64>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_UnsafeNumberOrOddballToFloat64 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_e6113(
                &UnsafeNumberOrOddballToFloat64::options(candidate as *const UnsafeNumberOrOddballToFloat64),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut NodeType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut UnsafeNumberOrOddballToFloat64;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<UnsafeNumberOrOddballToFloat64>()
    }

    #[inline]
    pub unsafe fn FindExpression_23e7(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *const NodeType,
    ) -> *mut UnsafeNumberOrOddballToHoleyFloat64 {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<UnsafeNumberOrOddballToHoleyFloat64>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<UnsafeNumberOrOddballToHoleyFloat64>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_ba20 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_361cb(
                &UnsafeNumberOrOddballToHoleyFloat64::options(candidate as *const UnsafeNumberOrOddballToHoleyFloat64),
                &__Cr_forward_as_tuple_T_1154_3845f::<*const NodeType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut UnsafeNumberOrOddballToHoleyFloat64;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<UnsafeNumberOrOddballToHoleyFloat64>()
    }

    #[inline]
    pub unsafe fn FindExpression_ddc8(
        this: *mut Self,
        hash: u32,
        inputs: *mut __Cr_array_b7f31<*mut ValueNode, 1>,
        args: *mut NodeType,
    ) -> *mut UnsafeNumberOrOddballToHoleyFloat64 {
        let it = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::find_u32_ref(
            &raw const (*this).available_expressions_,
            &raw const hash,
        );
        if KnaMap_u32_AvailableExpression_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::end(
                &raw const (*this).available_expressions_,
            ),
        ) {
            return std::ptr::null_mut::<UnsafeNumberOrOddballToHoleyFloat64>();
        }
        let candidate = (*KnaMap_u32_AvailableExpression_const_iterator::op_arrow(&raw const it)).second.node;
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(candidate) {
            // This expression was removed from the graph. Do not reuse it.
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
            return std::ptr::null_mut::<UnsafeNumberOrOddballToHoleyFloat64>();
        }
        let sanity_check = NodeBase::Is::<{ NodeBase::opcode_of_ba20 }>(candidate)
            && NodeBase::input_count(candidate) as usize == (*inputs).__Cr_size_const_2ee19();
        let epoch_check = true;
        if sanity_check && epoch_check {
            if __Cr_op_eq_T_T_1165_e6113(
                &UnsafeNumberOrOddballToHoleyFloat64::options(candidate as *const UnsafeNumberOrOddballToHoleyFloat64),
                &__Cr_forward_as_tuple_T_1154_3845f::<*mut NodeType>(args),
            ) {
                let mut i: i32 = 0;
                for inp in rt::each(
                    __Cr_array_b7f31::<*mut ValueNode, 1>::begin(inputs).__i_,
                    __Cr_array_b7f31::<*mut ValueNode, 1>::end(inputs).__i_,
                ) {
                    if ValueNode::UnwrapIdentities(*inp)
                        != ValueNode::UnwrapIdentities(NodeBase::input(candidate, i).node())
                    {
                        break;
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize == (*inputs).__Cr_size_const_2ee19() {
                    return candidate as *mut UnsafeNumberOrOddballToHoleyFloat64;
                }
            }
        }
        if !epoch_check {
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::erase_u32_ref(
                &raw mut (*this).available_expressions_,
                &raw const hash,
            );
        }
        std::ptr::null_mut::<UnsafeNumberOrOddballToHoleyFloat64>()
    }
}

pub const KnownNodeAspects_FindExpression_278c_op: Opcode = NodeBase::opcode_of_d467;

pub const KnownNodeAspects_FindExpression_StringIndexOf_op: Opcode = NodeBase::opcode_of_StringIndexOf;

pub const KnownNodeAspects_FindExpression_LoadDataViewByteLength_op: Opcode =
    NodeBase::opcode_of_LoadDataViewByteLength;

pub const KnownNodeAspects_FindExpression_StringLength_op: Opcode = NodeBase::opcode_of_StringLength;

pub const maglev_KnownNodeAspects_FindExpression_op_699_749d8: Opcode = NodeBase::opcode_of_LoadContextSlotNoCells;

pub const KnownNodeAspects_FindExpression_e804_op: Opcode = NodeBase::opcode_of_845e;

pub const maglev_KnownNodeAspects_FindExpression_op_699_02787: Opcode = NodeBase::opcode_of_AssumeMap;

pub const KnownNodeAspects_FindExpression_ObjectIsArray_op: Opcode = NodeBase::opcode_of_ObjectIsArray;

pub const KnownNodeAspects_FindExpression_f949_op: Opcode = NodeBase::opcode_of_fc53;

pub const KnownNodeAspects_FindExpression_5109_op: Opcode = NodeBase::opcode_of_LoadSignedIntTypedArrayElement;

pub const KnownNodeAspects_FindExpression_StringSlice_op: Opcode = NodeBase::opcode_of_StringSlice;

pub const KnownNodeAspects_FindExpression_CheckMaglevType_NodeType_ref_op: Opcode = NodeBase::opcode_of_CheckMaglevType;

pub const KnownNodeAspects_FindExpression_f2c8_op: Opcode = NodeBase::opcode_of_LoadUint32DataViewElement;

pub const KnownNodeAspects_FindExpression_25a1_op: Opcode = NodeBase::opcode_of_CheckTypedArrayValid;

pub const KnownNodeAspects_FindExpression_c2fb_op: Opcode = NodeBase::opcode_of_CheckHomomorphicMap;

pub const maglev_KnownNodeAspects_FindExpression_op_699_6fdb2: Opcode = NodeBase::opcode_of_LoadFixedArrayElement;

pub const KnownNodeAspects_FindExpression_bef5_op: Opcode = NodeBase::opcode_of_LoadInt32DataViewElement;

pub const KnownNodeAspects_FindExpression_LoadFixedDoubleArrayElement_op: Opcode =
    NodeBase::opcode_of_LoadFixedDoubleArrayElement;

pub const KnownNodeAspects_FindExpression_3144_op: Opcode = NodeBase::opcode_of_LoadDoubleTypedArrayElement;

pub const KnownNodeAspects_FindExpression_StringAt_op: Opcode = NodeBase::opcode_of_StringAt;

pub const KnownNodeAspects_FindExpression_CheckCacheIndicesNotCleared_op: Opcode =
    NodeBase::opcode_of_CheckCacheIndicesNotCleared;

pub const KnownNodeAspects_FindExpression_WeakMapPrototypeGet_op: Opcode = NodeBase::opcode_of_WeakMapPrototypeGet;

pub const KnownNodeAspects_FindExpression_3ca6_op: Opcode = NodeBase::opcode_of_CheckMapsWithAlreadyLoadedMap;

pub const KnownNodeAspects_FindExpression_StringSubstring_op: Opcode = NodeBase::opcode_of_StringSubstring;

pub const KnownNodeAspects_FindExpression_LoadContextSlot_i32_ref_op: Opcode = NodeBase::opcode_of_LoadContextSlot;

pub const KnownNodeAspects_FindExpression_LoadInt32_i32_op: Opcode = NodeBase::opcode_of_LoadInt32;

pub const KnownNodeAspects_FindExpression_LoadDataViewDataPointer_op: Opcode =
    NodeBase::opcode_of_LoadDataViewDataPointer;

pub const KnownNodeAspects_FindExpression_LoadHoleyFixedDoubleArrayElement_op: Opcode =
    NodeBase::opcode_of_LoadHoleyFixedDoubleArrayElement;

pub const KnownNodeAspects_FindExpression_LoadEnumCacheLength_op: Opcode = NodeBase::opcode_of_LoadEnumCacheLength;

pub const maglev_KnownNodeAspects_FindExpression_op_699_d5e94: Opcode = NodeBase::opcode_of_LoadTaggedField;

pub const KnownNodeAspects_FindExpression_df10_op: Opcode = NodeBase::opcode_of_LoadUnsignedIntTypedArrayElement;

pub const KnownNodeAspects_FindExpression_2268_op: Opcode = NodeBase::opcode_of_d31b;

pub const KnownNodeAspects_FindExpression_LoadFloat64_i32_op: Opcode = NodeBase::opcode_of_LoadFloat64;

pub const KnownNodeAspects_FindExpression_LoadTaggedFieldByFieldIndex_op: Opcode =
    NodeBase::opcode_of_LoadTaggedFieldByFieldIndex;

pub const KnownNodeAspects_FindExpression_b537_op: Opcode = NodeBase::opcode_of_LoadTypedArrayLength;

pub const KnownNodeAspects_FindExpression_MapPrototypeGetInt32Key_op: Opcode =
    NodeBase::opcode_of_MapPrototypeGetInt32Key;

pub const KnownNodeAspects_FindExpression_43de_op: Opcode = NodeBase::opcode_of_1ed2;

pub const KnownNodeAspects_FindExpression_45a6_op: Opcode = NodeBase::opcode_of_LoadDoubleDataViewElement;

pub const KnownNodeAspects_AddExpression_Float64RoundToFloat32_op: Opcode = NodeBase::opcode_of_Float64RoundToFloat32;

pub const KnownNodeAspects_AddExpression_HoleyFloat64ToTagged_op: Opcode = NodeBase::opcode_of_HoleyFloat64ToTagged;

pub const KnownNodeAspects_AddExpression_Int32CountLeadingZeros_op: Opcode = NodeBase::opcode_of_Int32CountLeadingZeros;

pub const KnownNodeAspects_AddExpression_CheckDetectableCallable_op: Opcode =
    NodeBase::opcode_of_CheckDetectableCallable;

pub const KnownNodeAspects_AddExpression_Int32BitwiseAnd_op: Opcode = NodeBase::opcode_of_Int32BitwiseAnd;

pub const KnownNodeAspects_AddExpression_UnsafeSmiTagFloat64_op: Opcode = NodeBase::opcode_of_UnsafeSmiTagFloat64;

pub const KnownNodeAspects_AddExpression_CheckHeapObject_op: Opcode = NodeBase::opcode_of_CheckHeapObject;

pub const KnownNodeAspects_AddExpression_Int32Multiply_op: Opcode = NodeBase::opcode_of_Int32Multiply;

pub const KnownNodeAspects_AddExpression_Int32ToBoolean_op: Opcode = NodeBase::opcode_of_Int32ToBoolean;

pub const KnownNodeAspects_AddExpression_316e_op: Opcode = NodeBase::opcode_of_d467;

pub const KnownNodeAspects_AddExpression_AssertInt32_op: Opcode = NodeBase::opcode_of_AssertInt32;

pub const KnownNodeAspects_AddExpression_TruncateHoleyFloat64ToInt32_op: Opcode =
    NodeBase::opcode_of_TruncateHoleyFloat64ToInt32;

pub const KnownNodeAspects_AddExpression_NewConsString_op: Opcode = NodeBase::opcode_of_NewConsString;

pub const KnownNodeAspects_AddExpression_ToBoolean_op: Opcode = NodeBase::opcode_of_ToBoolean;

pub const KnownNodeAspects_AddExpression_CheckedNumberToFloat64_op: Opcode = NodeBase::opcode_of_CheckedNumberToFloat64;

pub const KnownNodeAspects_AddExpression_Int32BitwiseXor_op: Opcode = NodeBase::opcode_of_Int32BitwiseXor;

pub const KnownNodeAspects_AddExpression_UnwrapStringWrapper_op: Opcode = NodeBase::opcode_of_UnwrapStringWrapper;

pub const KnownNodeAspects_AddExpression_CheckedNumberToInt32_op: Opcode = NodeBase::opcode_of_CheckedNumberToInt32;

pub const KnownNodeAspects_AddExpression_UnsafeSmiTagInt32_op: Opcode = NodeBase::opcode_of_UnsafeSmiTagInt32;

pub const KnownNodeAspects_AddExpression_SmiToString_op: Opcode = NodeBase::opcode_of_SmiToString;

pub const KnownNodeAspects_AddExpression_BigIntCompare_op: Opcode = NodeBase::opcode_of_BigIntCompare;

pub const KnownNodeAspects_AddExpression_StringIndexOf_op: Opcode = NodeBase::opcode_of_StringIndexOf;

pub const KnownNodeAspects_AddExpression_TaggedEqual_op: Opcode = NodeBase::opcode_of_TaggedEqual;

pub const KnownNodeAspects_AddExpression_CheckNotUndefined_op: Opcode = NodeBase::opcode_of_CheckNotUndefined;

pub const KnownNodeAspects_AddExpression_UnsafeSmiUntag_op: Opcode = NodeBase::opcode_of_UnsafeSmiUntag;

pub const KnownNodeAspects_AddExpression_CheckedFloat64ToInt32_op: Opcode = NodeBase::opcode_of_CheckedFloat64ToInt32;

pub const KnownNodeAspects_AddExpression_Float64Ieee754Unary_op: Opcode = NodeBase::opcode_of_Float64Ieee754Unary;

pub const KnownNodeAspects_AddExpression_CheckStringOrOddball_op: Opcode = NodeBase::opcode_of_CheckStringOrOddball;

pub const KnownNodeAspects_AddExpression_Float64SpeculateSafeAdd_op: Opcode =
    NodeBase::opcode_of_Float64SpeculateSafeAdd;

pub const KnownNodeAspects_AddExpression_ChangeInt32ToFloat64_op: Opcode = NodeBase::opcode_of_ChangeInt32ToFloat64;

pub const KnownNodeAspects_AddExpression_Float64Exponentiate_op: Opcode = NodeBase::opcode_of_Float64Exponentiate;

pub const KnownNodeAspects_AddExpression_Int32BitwiseOr_op: Opcode = NodeBase::opcode_of_Int32BitwiseOr;

pub const KnownNodeAspects_AddExpression_df52_op: Opcode = NodeBase::opcode_of_d992;

pub const KnownNodeAspects_AddExpression_eeba_op: Opcode = NodeBase::opcode_of_2eeb;

pub const KnownNodeAspects_AddExpression_ThrowReferenceErrorIfTdzHole_op: Opcode =
    NodeBase::opcode_of_ThrowReferenceErrorIfTdzHole;

pub const KnownNodeAspects_AddExpression_IntPtrToBoolean_op: Opcode = NodeBase::opcode_of_IntPtrToBoolean;

pub const KnownNodeAspects_AddExpression_7fb3_op: Opcode = NodeBase::opcode_of_45c8;

pub const KnownNodeAspects_AddExpression_CheckedSmiSizedInt32_op: Opcode = NodeBase::opcode_of_CheckedSmiSizedInt32;

pub const KnownNodeAspects_AddExpression_CheckDynamicValue_op: Opcode = NodeBase::opcode_of_CheckDynamicValue;

pub const KnownNodeAspects_AddExpression_Int32MultiplyWithOverflow_op: Opcode =
    NodeBase::opcode_of_Int32MultiplyWithOverflow;

pub const KnownNodeAspects_AddExpression_StringEqual_op: Opcode = NodeBase::opcode_of_StringEqual;

pub const KnownNodeAspects_AddExpression_AssertRangeInt32_op: Opcode = NodeBase::opcode_of_AssertRangeInt32;

pub const KnownNodeAspects_AddExpression_Float64SameValue_op: Opcode = NodeBase::opcode_of_Float64SameValue;

pub const KnownNodeAspects_AddExpression_TestUndetectable_op: Opcode = NodeBase::opcode_of_TestUndetectable;

pub const KnownNodeAspects_AddExpression_CheckInstanceType_op: Opcode = NodeBase::opcode_of_CheckInstanceType;

pub const KnownNodeAspects_AddExpression_CheckedSmiUntag_op: Opcode = NodeBase::opcode_of_CheckedSmiUntag;

pub const KnownNodeAspects_AddExpression_1ffe_op: Opcode = NodeBase::opcode_of_f7b6;

pub const KnownNodeAspects_AddExpression_LoadDataViewByteLength_op: Opcode = NodeBase::opcode_of_LoadDataViewByteLength;

pub const KnownNodeAspects_AddExpression_Float64Round_op: Opcode = NodeBase::opcode_of_Float64Round;

pub const KnownNodeAspects_AddExpression_Int32Divide_op: Opcode = NodeBase::opcode_of_Int32Divide;

pub const KnownNodeAspects_AddExpression_CheckedHoleyFloat64ToUint32_op: Opcode =
    NodeBase::opcode_of_CheckedHoleyFloat64ToUint32;

pub const KnownNodeAspects_AddExpression_ConvertHoleToUndefined_op: Opcode = NodeBase::opcode_of_ConvertHoleToUndefined;

pub const KnownNodeAspects_AddExpression_Float64Subtract_op: Opcode = NodeBase::opcode_of_Float64Subtract;

pub const KnownNodeAspects_AddExpression_CheckValue_op: Opcode = NodeBase::opcode_of_CheckValue;

pub const KnownNodeAspects_AddExpression_NumberToString_op: Opcode = NodeBase::opcode_of_NumberToString;

pub const KnownNodeAspects_AddExpression_Float64ToTagged_op: Opcode = NodeBase::opcode_of_Float64ToTagged;

pub const KnownNodeAspects_AddExpression_TaggedNotEqual_op: Opcode = NodeBase::opcode_of_TaggedNotEqual;

pub const KnownNodeAspects_AddExpression_Uint32ToUint8Clamped_op: Opcode = NodeBase::opcode_of_Uint32ToUint8Clamped;

pub const KnownNodeAspects_AddExpression_CheckConstructResult_op: Opcode = NodeBase::opcode_of_CheckConstructResult;

pub const KnownNodeAspects_AddExpression_CheckJSDataViewBounds_op: Opcode = NodeBase::opcode_of_CheckJSDataViewBounds;

pub const KnownNodeAspects_AddExpression_BigIntBinaryOperation_op: Opcode = NodeBase::opcode_of_BigIntBinaryOperation;

pub const KnownNodeAspects_AddExpression_4a3c_op: Opcode = NodeBase::opcode_of_9ed0;

pub const KnownNodeAspects_AddExpression_Int32NegateWithOverflow_op: Opcode =
    NodeBase::opcode_of_Int32NegateWithOverflow;

pub const KnownNodeAspects_AddExpression_UnsafeSmiTagHoleyFloat64_op: Opcode =
    NodeBase::opcode_of_UnsafeSmiTagHoleyFloat64;

pub const KnownNodeAspects_AddExpression_CheckedUint32ToInt32_op: Opcode = NodeBase::opcode_of_CheckedUint32ToInt32;

pub const KnownNodeAspects_AddExpression_StringLength_op: Opcode = NodeBase::opcode_of_StringLength;

pub const KnownNodeAspects_AddExpression_CheckedHoleyFloat64ToFloat64_op: Opcode =
    NodeBase::opcode_of_CheckedHoleyFloat64ToFloat64;

pub const KnownNodeAspects_AddExpression_fdc0_op: Opcode = NodeBase::opcode_of_ba20;

pub const KnownNodeAspects_AddExpression_LoadContextSlotNoCells_op: Opcode = NodeBase::opcode_of_LoadContextSlotNoCells;

pub const KnownNodeAspects_AddExpression_6b51_op: Opcode = NodeBase::opcode_of_845e;

pub const KnownNodeAspects_AddExpression_UnsafeHoleyFloat64ToInt32_op: Opcode =
    NodeBase::opcode_of_UnsafeHoleyFloat64ToInt32;

pub const KnownNodeAspects_AddExpression_7f1c_op: Opcode = NodeBase::opcode_of_bb2b;

pub const KnownNodeAspects_AddExpression_CheckedSmiTagFloat64_op: Opcode = NodeBase::opcode_of_CheckedSmiTagFloat64;

pub const KnownNodeAspects_AddExpression_AssumeMap_op: Opcode = NodeBase::opcode_of_AssumeMap;

pub const KnownNodeAspects_AddExpression_ObjectIsArray_op: Opcode = NodeBase::opcode_of_ObjectIsArray;

pub const KnownNodeAspects_AddExpression_3a67_op: Opcode = NodeBase::opcode_of_ae48;

pub const KnownNodeAspects_AddExpression_Int32BitwiseNot_op: Opcode = NodeBase::opcode_of_Int32BitwiseNot;

pub const KnownNodeAspects_AddExpression_UnsafeSmiTagUint32_op: Opcode = NodeBase::opcode_of_UnsafeSmiTagUint32;

pub const KnownNodeAspects_AddExpression_Int32Decrement_op: Opcode = NodeBase::opcode_of_Int32Decrement;

pub const KnownNodeAspects_AddExpression_Int32Subtract_op: Opcode = NodeBase::opcode_of_Int32Subtract;

pub const KnownNodeAspects_AddExpression_0633_op: Opcode = NodeBase::opcode_of_fc53;

pub const KnownNodeAspects_AddExpression_LoadSignedIntTypedArrayElement_op: Opcode =
    NodeBase::opcode_of_LoadSignedIntTypedArrayElement;

pub const KnownNodeAspects_AddExpression_StringSlice_op: Opcode = NodeBase::opcode_of_StringSlice;

pub const KnownNodeAspects_AddExpression_CheckMaglevType_op: Opcode = NodeBase::opcode_of_CheckMaglevType;

pub const KnownNodeAspects_AddExpression_CheckedNumberOrOddballToFloat64_op: Opcode =
    NodeBase::opcode_of_CheckedNumberOrOddballToFloat64;

pub const KnownNodeAspects_AddExpression_Int32ShiftLeft_op: Opcode = NodeBase::opcode_of_Int32ShiftLeft;

pub const KnownNodeAspects_AddExpression_Int32SubtractWithOverflow_op: Opcode =
    NodeBase::opcode_of_Int32SubtractWithOverflow;

pub const KnownNodeAspects_AddExpression_UnsafeNumberOrOddballToFloat64_op: Opcode =
    NodeBase::opcode_of_UnsafeNumberOrOddballToFloat64;

pub const KnownNodeAspects_AddExpression_StringConcat_op: Opcode = NodeBase::opcode_of_StringConcat;

pub const KnownNodeAspects_AddExpression_Trap_op: Opcode = NodeBase::opcode_of_Trap;

pub const KnownNodeAspects_AddExpression_LoadUint32DataViewElement_op: Opcode =
    NodeBase::opcode_of_LoadUint32DataViewElement;

pub const KnownNodeAspects_AddExpression_ToBooleanLogicalNot_op: Opcode = NodeBase::opcode_of_ToBooleanLogicalNot;

pub const KnownNodeAspects_AddExpression_Float64Abs_op: Opcode = NodeBase::opcode_of_Float64Abs;

pub const KnownNodeAspects_AddExpression_ThrowIfNotCallable_op: Opcode = NodeBase::opcode_of_ThrowIfNotCallable;

pub const KnownNodeAspects_AddExpression_CheckTypedArrayValid_op: Opcode = NodeBase::opcode_of_CheckTypedArrayValid;

pub const KnownNodeAspects_AddExpression_CheckHomomorphicMap_op: Opcode = NodeBase::opcode_of_CheckHomomorphicMap;

pub const KnownNodeAspects_AddExpression_CheckedSmiDecrement_op: Opcode = NodeBase::opcode_of_CheckedSmiDecrement;

pub const KnownNodeAspects_AddExpression_ChangeUint32ToHoleyFloat64_op: Opcode =
    NodeBase::opcode_of_ChangeUint32ToHoleyFloat64;

pub const KnownNodeAspects_AddExpression_IntPtrToNumber_op: Opcode = NodeBase::opcode_of_IntPtrToNumber;

pub const KnownNodeAspects_AddExpression_Float64Compare_op: Opcode = NodeBase::opcode_of_Float64Compare;

pub const KnownNodeAspects_AddExpression_LoadFixedArrayElement_op: Opcode = NodeBase::opcode_of_LoadFixedArrayElement;

pub const KnownNodeAspects_AddExpression_CheckNumber_op: Opcode = NodeBase::opcode_of_CheckNumber;

pub const KnownNodeAspects_AddExpression_CheckIntPtrIsSmi_op: Opcode = NodeBase::opcode_of_CheckIntPtrIsSmi;

pub const KnownNodeAspects_AddExpression_LoadInt32DataViewElement_op: Opcode =
    NodeBase::opcode_of_LoadInt32DataViewElement;

pub const KnownNodeAspects_AddExpression_LoadFixedDoubleArrayElement_op: Opcode =
    NodeBase::opcode_of_LoadFixedDoubleArrayElement;

pub const KnownNodeAspects_AddExpression_ThrowSuperNotCalledIfTdzHole_op: Opcode =
    NodeBase::opcode_of_ThrowSuperNotCalledIfTdzHole;

pub const KnownNodeAspects_AddExpression_CheckedObjectToIndex_op: Opcode = NodeBase::opcode_of_CheckedObjectToIndex;

pub const KnownNodeAspects_AddExpression_Float64Divide_op: Opcode = NodeBase::opcode_of_Float64Divide;

pub const KnownNodeAspects_AddExpression_Int32MultiplyOverflownBits_op: Opcode =
    NodeBase::opcode_of_Int32MultiplyOverflownBits;

pub const KnownNodeAspects_AddExpression_Int32Compare_op: Opcode = NodeBase::opcode_of_Int32Compare;

pub const KnownNodeAspects_AddExpression_Uint32ToNumber_op: Opcode = NodeBase::opcode_of_Uint32ToNumber;

pub const KnownNodeAspects_AddExpression_LoadDoubleTypedArrayElement_op: Opcode =
    NodeBase::opcode_of_LoadDoubleTypedArrayElement;

pub const KnownNodeAspects_AddExpression_StringAt_op: Opcode = NodeBase::opcode_of_StringAt;

pub const KnownNodeAspects_AddExpression_Float64Multiply_op: Opcode = NodeBase::opcode_of_Float64Multiply;

pub const KnownNodeAspects_AddExpression_TurbofanStaticAssert_op: Opcode = NodeBase::opcode_of_TurbofanStaticAssert;

pub const KnownNodeAspects_AddExpression_Float64Min_op: Opcode = NodeBase::opcode_of_Float64Min;

pub const KnownNodeAspects_AddExpression_Float64Sqrt_op: Opcode = NodeBase::opcode_of_Float64Sqrt;

pub const KnownNodeAspects_AddExpression_CheckCacheIndicesNotCleared_op: Opcode =
    NodeBase::opcode_of_CheckCacheIndicesNotCleared;

pub const KnownNodeAspects_AddExpression_GapMove_op: Opcode = NodeBase::opcode_of_GapMove;

pub const KnownNodeAspects_AddExpression_WeakMapPrototypeGet_op: Opcode = NodeBase::opcode_of_WeakMapPrototypeGet;

pub const KnownNodeAspects_AddExpression_CheckMapsWithAlreadyLoadedMap_op: Opcode =
    NodeBase::opcode_of_CheckMapsWithAlreadyLoadedMap;

pub const KnownNodeAspects_AddExpression_Int32Add_op: Opcode = NodeBase::opcode_of_Int32Add;

pub const KnownNodeAspects_AddExpression_CheckDerivedConstructResult_op: Opcode =
    NodeBase::opcode_of_CheckDerivedConstructResult;

pub const KnownNodeAspects_AddExpression_68a1_op: Opcode = NodeBase::opcode_of_9f02;

pub const KnownNodeAspects_AddExpression_TruncateFloat64ToInt32_op: Opcode = NodeBase::opcode_of_TruncateFloat64ToInt32;

pub const KnownNodeAspects_AddExpression_Float64ToBoolean_op: Opcode = NodeBase::opcode_of_Float64ToBoolean;

pub const KnownNodeAspects_AddExpression_StringSubstring_op: Opcode = NodeBase::opcode_of_StringSubstring;

pub const KnownNodeAspects_AddExpression_CheckSymbol_op: Opcode = NodeBase::opcode_of_CheckSymbol;

pub const KnownNodeAspects_AddExpression_HoleyFloat64IsUndefinedOrHole_op: Opcode =
    NodeBase::opcode_of_HoleyFloat64IsUndefinedOrHole;

pub const KnownNodeAspects_AddExpression_Int32ToNumber_op: Opcode = NodeBase::opcode_of_Int32ToNumber;

pub const KnownNodeAspects_AddExpression_LoadContextSlot_op: Opcode = NodeBase::opcode_of_LoadContextSlot;

pub const KnownNodeAspects_AddExpression_CheckedSmiIncrement_op: Opcode = NodeBase::opcode_of_CheckedSmiIncrement;

pub const KnownNodeAspects_AddExpression_CheckInt32Condition_op: Opcode = NodeBase::opcode_of_CheckInt32Condition;

pub const KnownNodeAspects_AddExpression_CheckNotHole_op: Opcode = NodeBase::opcode_of_CheckNotHole;

pub const KnownNodeAspects_AddExpression_ConstantGapMove_op: Opcode = NodeBase::opcode_of_ConstantGapMove;

pub const KnownNodeAspects_AddExpression_CheckStringOrStringWrapper_op: Opcode =
    NodeBase::opcode_of_CheckStringOrStringWrapper;

pub const KnownNodeAspects_AddExpression_CheckedInternalizedString_op: Opcode =
    NodeBase::opcode_of_CheckedInternalizedString;

pub const KnownNodeAspects_AddExpression_CheckValueEqualsInt32_op: Opcode = NodeBase::opcode_of_CheckValueEqualsInt32;

pub const KnownNodeAspects_AddExpression_Int32ModulusWithOverflow_op: Opcode =
    NodeBase::opcode_of_Int32ModulusWithOverflow;

pub const KnownNodeAspects_AddExpression_Int32IncrementWithOverflow_op: Opcode =
    NodeBase::opcode_of_Int32IncrementWithOverflow;

pub const KnownNodeAspects_AddExpression_LoadInt32_op: Opcode = NodeBase::opcode_of_LoadInt32;

pub const KnownNodeAspects_AddExpression_CheckTypedArrayBounds_op: Opcode = NodeBase::opcode_of_CheckTypedArrayBounds;

pub const KnownNodeAspects_AddExpression_TruncateFloat64AsSafeIntToInt32_op: Opcode =
    NodeBase::opcode_of_TruncateFloat64AsSafeIntToInt32;

pub const KnownNodeAspects_AddExpression_ChangeIntPtrToFloat64_op: Opcode = NodeBase::opcode_of_ChangeIntPtrToFloat64;

pub const KnownNodeAspects_AddExpression_CheckedSmiTagUint32_op: Opcode = NodeBase::opcode_of_CheckedSmiTagUint32;

pub const KnownNodeAspects_AddExpression_CheckedFloat64ToUint32_op: Opcode = NodeBase::opcode_of_CheckedFloat64ToUint32;

pub const KnownNodeAspects_AddExpression_LoadDataViewDataPointer_op: Opcode =
    NodeBase::opcode_of_LoadDataViewDataPointer;

pub const KnownNodeAspects_AddExpression_InitialValue_op: Opcode = NodeBase::opcode_of_InitialValue;

pub const KnownNodeAspects_AddExpression_Float64ToUint8Clamped_op: Opcode = NodeBase::opcode_of_Float64ToUint8Clamped;

pub const KnownNodeAspects_AddExpression_UnsafeSmiTagIntPtr_op: Opcode = NodeBase::opcode_of_UnsafeSmiTagIntPtr;

pub const KnownNodeAspects_AddExpression_ConsStringMap_op: Opcode = NodeBase::opcode_of_ConsStringMap;

pub const KnownNodeAspects_AddExpression_LoadHoleyFixedDoubleArrayElement_op: Opcode =
    NodeBase::opcode_of_LoadHoleyFixedDoubleArrayElement;

pub const KnownNodeAspects_AddExpression_LoadEnumCacheLength_op: Opcode = NodeBase::opcode_of_LoadEnumCacheLength;

pub const KnownNodeAspects_AddExpression_LoadTaggedField_op: Opcode = NodeBase::opcode_of_LoadTaggedField;

pub const KnownNodeAspects_AddExpression_LoadUnsignedIntTypedArrayElement_op: Opcode =
    NodeBase::opcode_of_LoadUnsignedIntTypedArrayElement;

pub const KnownNodeAspects_AddExpression_UnsafeNumberToFloat64_op: Opcode = NodeBase::opcode_of_UnsafeNumberToFloat64;

pub const KnownNodeAspects_AddExpression_7c2c_op: Opcode = NodeBase::opcode_of_d31b;

pub const KnownNodeAspects_AddExpression_Float64ToString_op: Opcode = NodeBase::opcode_of_Float64ToString;

pub const KnownNodeAspects_AddExpression_04e8_op: Opcode = NodeBase::opcode_of_c34b;

pub const KnownNodeAspects_AddExpression_AssertEscapeAnalysisElided_op: Opcode =
    NodeBase::opcode_of_AssertEscapeAnalysisElided;

pub const KnownNodeAspects_AddExpression_CheckedFloat64ToSmiSizedInt32_op: Opcode =
    NodeBase::opcode_of_CheckedFloat64ToSmiSizedInt32;

pub const KnownNodeAspects_AddExpression_TaggedCountLeadingZeros_op: Opcode =
    NodeBase::opcode_of_TaggedCountLeadingZeros;

pub const KnownNodeAspects_AddExpression_CheckHoleyFloat64IsSmi_op: Opcode = NodeBase::opcode_of_CheckHoleyFloat64IsSmi;

pub const KnownNodeAspects_AddExpression_CheckedIntPtrToInt32_op: Opcode = NodeBase::opcode_of_CheckedIntPtrToInt32;

pub const KnownNodeAspects_AddExpression_ChangeFloat64ToHoleyFloat64_op: Opcode =
    NodeBase::opcode_of_ChangeFloat64ToHoleyFloat64;

pub const KnownNodeAspects_AddExpression_CheckedHoleyFloat64ToInt32_op: Opcode =
    NodeBase::opcode_of_CheckedHoleyFloat64ToInt32;

pub const KnownNodeAspects_AddExpression_Int32ShiftRightLogical_op: Opcode = NodeBase::opcode_of_Int32ShiftRightLogical;

pub const KnownNodeAspects_AddExpression_CheckUint32IsSmi_op: Opcode = NodeBase::opcode_of_CheckUint32IsSmi;

pub const KnownNodeAspects_AddExpression_ChangeUint32ToFloat64_op: Opcode = NodeBase::opcode_of_ChangeUint32ToFloat64;

pub const KnownNodeAspects_AddExpression_Int32ToString_op: Opcode = NodeBase::opcode_of_Int32ToString;

pub const KnownNodeAspects_AddExpression_CheckedInt32ToUint32_op: Opcode = NodeBase::opcode_of_CheckedInt32ToUint32;

pub const KnownNodeAspects_AddExpression_Dead_op: Opcode = NodeBase::opcode_of_Dead;

pub const KnownNodeAspects_AddExpression_AssertRangeFloat64_op: Opcode = NodeBase::opcode_of_AssertRangeFloat64;

pub const KnownNodeAspects_AddExpression_Float64ToSilencedFloat64_op: Opcode =
    NodeBase::opcode_of_Float64ToSilencedFloat64;

pub const KnownNodeAspects_AddExpression_RestLength_op: Opcode = NodeBase::opcode_of_RestLength;

pub const KnownNodeAspects_AddExpression_UnsafeFloat64ToInt32_op: Opcode = NodeBase::opcode_of_UnsafeFloat64ToInt32;

pub const KnownNodeAspects_AddExpression_LoadFloat64_op: Opcode = NodeBase::opcode_of_LoadFloat64;

pub const KnownNodeAspects_AddExpression_CheckedSmiTagInt32_op: Opcode = NodeBase::opcode_of_CheckedSmiTagInt32;

pub const KnownNodeAspects_AddExpression_LoadTaggedFieldByFieldIndex_op: Opcode =
    NodeBase::opcode_of_LoadTaggedFieldByFieldIndex;

pub const KnownNodeAspects_AddExpression_Int32AbsWithOverflow_op: Opcode = NodeBase::opcode_of_Int32AbsWithOverflow;

pub const KnownNodeAspects_AddExpression_CheckedSmiTagIntPtr_op: Opcode = NodeBase::opcode_of_CheckedSmiTagIntPtr;

pub const KnownNodeAspects_AddExpression_BigIntNegate_op: Opcode = NodeBase::opcode_of_BigIntNegate;

pub const KnownNodeAspects_AddExpression_Int32AddWithOverflow_op: Opcode = NodeBase::opcode_of_Int32AddWithOverflow;

pub const KnownNodeAspects_AddExpression_Float64CountLeadingZeros_op: Opcode =
    NodeBase::opcode_of_Float64CountLeadingZeros;

pub const KnownNodeAspects_AddExpression_Float64Add_op: Opcode = NodeBase::opcode_of_Float64Add;

pub const KnownNodeAspects_AddExpression_39a3_op: Opcode = NodeBase::opcode_of_c1d8;

pub const KnownNodeAspects_AddExpression_LoadTypedArrayLength_op: Opcode = NodeBase::opcode_of_LoadTypedArrayLength;

pub const KnownNodeAspects_AddExpression_CheckFloat64SameValue_op: Opcode = NodeBase::opcode_of_CheckFloat64SameValue;

pub const KnownNodeAspects_AddExpression_MapPrototypeGetInt32Key_op: Opcode =
    NodeBase::opcode_of_MapPrototypeGetInt32Key;

pub const KnownNodeAspects_AddExpression_UnsafeInt32ToUint32_op: Opcode = NodeBase::opcode_of_UnsafeInt32ToUint32;

pub const KnownNodeAspects_AddExpression_CheckJSReceiverOrNullOrUndefined_op: Opcode =
    NodeBase::opcode_of_CheckJSReceiverOrNullOrUndefined;

pub const KnownNodeAspects_AddExpression_Float64Ieee754Binary_op: Opcode = NodeBase::opcode_of_Float64Ieee754Binary;

pub const KnownNodeAspects_AddExpression_AssertPeeled_op: Opcode = NodeBase::opcode_of_AssertPeeled;

pub const KnownNodeAspects_AddExpression_Float64Modulus_op: Opcode = NodeBase::opcode_of_Float64Modulus;

pub const KnownNodeAspects_AddExpression_Int32ShiftRight_op: Opcode = NodeBase::opcode_of_Int32ShiftRight;

pub const KnownNodeAspects_AddExpression_TestTypeOf_op: Opcode = NodeBase::opcode_of_TestTypeOf;

pub const KnownNodeAspects_AddExpression_86b6_op: Opcode = NodeBase::opcode_of_1ed2;

pub const KnownNodeAspects_AddExpression_Int32DivideWithOverflow_op: Opcode =
    NodeBase::opcode_of_Int32DivideWithOverflow;

pub const KnownNodeAspects_AddExpression_CheckSmi_op: Opcode = NodeBase::opcode_of_CheckSmi;

pub const KnownNodeAspects_AddExpression_Int32ToUint8Clamped_op: Opcode = NodeBase::opcode_of_Int32ToUint8Clamped;

pub const KnownNodeAspects_AddExpression_BuiltinStringFromCharCode_op: Opcode =
    NodeBase::opcode_of_BuiltinStringFromCharCode;

pub const KnownNodeAspects_AddExpression_CheckedIntPtrToUint32_op: Opcode = NodeBase::opcode_of_CheckedIntPtrToUint32;

pub const KnownNodeAspects_AddExpression_LogicalNot_op: Opcode = NodeBase::opcode_of_LogicalNot;

pub const KnownNodeAspects_AddExpression_ArgumentsLength_op: Opcode = NodeBase::opcode_of_ArgumentsLength;

pub const KnownNodeAspects_AddExpression_CheckInt32IsSmi_op: Opcode = NodeBase::opcode_of_CheckInt32IsSmi;

pub const KnownNodeAspects_AddExpression_LoadDoubleDataViewElement_op: Opcode =
    NodeBase::opcode_of_LoadDoubleDataViewElement;

pub const KnownNodeAspects_AddExpression_Float64Negate_op: Opcode = NodeBase::opcode_of_Float64Negate;

pub const KnownNodeAspects_AddExpression_Float64Max_op: Opcode = NodeBase::opcode_of_Float64Max;

pub const KnownNodeAspects_AddExpression_Int32DecrementWithOverflow_op: Opcode =
    NodeBase::opcode_of_Int32DecrementWithOverflow;

pub const KnownNodeAspects_AddExpression_CheckedSmiTagHoleyFloat64_op: Opcode =
    NodeBase::opcode_of_CheckedSmiTagHoleyFloat64;

pub const KnownNodeAspects_AddExpression_CheckValueEqualsString_op: Opcode = NodeBase::opcode_of_CheckValueEqualsString;

pub const KnownNodeAspects_AddExpression_ThrowIfNotSuperConstructor_op: Opcode =
    NodeBase::opcode_of_ThrowIfNotSuperConstructor;

pub const KnownNodeAspects_AddExpression_CheckFloat64IsSmi_op: Opcode = NodeBase::opcode_of_CheckFloat64IsSmi;

pub const KnownNodeAspects_AddExpression_ChangeInt32ToHoleyFloat64_op: Opcode =
    NodeBase::opcode_of_ChangeInt32ToHoleyFloat64;

pub const KnownNodeAspects_AddExpression_Int32Increment_op: Opcode = NodeBase::opcode_of_Int32Increment;

pub const KnownNodeAspects_AddExpression_CheckString_op: Opcode = NodeBase::opcode_of_CheckString;

pub type KnownNodeAspects_ContextSlotLoadsAlias = u8;
pub mod known_node_aspects_context_slot_loads_alias {
    pub const kNever: u8 = 0;
    pub const kOnlyLoadsRelativeToCurrentContext: u8 = 1;
    pub const kOnlyLoadsRelativeToConstant: u8 = 2;
    pub const kAlways: u8 = 3;
}

impl KnownNodeAspects {
    #[inline]
    pub unsafe fn may_have_aliasing_contexts(this: *const Self) -> KnownNodeAspects_ContextSlotLoadsAlias {
        (*this).may_have_aliasing_contexts_
    }

    #[inline]
    pub unsafe fn ContextSlotLoadsAliasMerge(
        m1: KnownNodeAspects_ContextSlotLoadsAlias,
        m2: KnownNodeAspects_ContextSlotLoadsAlias,
    ) -> KnownNodeAspects_ContextSlotLoadsAlias {
        if m1 == m2 {
            return m1;
        }
        if m1 == known_node_aspects_context_slot_loads_alias::kNever {
            return m2;
        }
        if m2 == known_node_aspects_context_slot_loads_alias::kNever {
            return m1;
        }
        known_node_aspects_context_slot_loads_alias::kAlways
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_ContextStoreResult {
    pub type_: KnownNodeAspects_ContextStoreResult_Type,
    pub aliased_slots: SmallZoneVector_tuple_ValueNode_ptr_i32_8,
}

pub type KnownNodeAspects_ContextStoreResult_Type = u32;
impl KnownNodeAspects_ContextStoreResult {
    pub const kNone: KnownNodeAspects_ContextStoreResult_Type = 0;
    pub const kUpdatedValue: KnownNodeAspects_ContextStoreResult_Type = 1;
    pub const kSetNewValue: KnownNodeAspects_ContextStoreResult_Type = 2;
}

impl KnownNodeAspects {
    /// Returns the value in the cache if exists without adding a new cache entry.
    #[inline]
    pub unsafe fn TryGetContextCachedValue(
        this: *mut Self,
        context: *mut ValueNode,
        offset: i32,
        assigned: MaybeAssignedFlag,
    ) -> *mut ValueNode {
        let map: *mut maglev_KnaMap_49a03<tuple_ValueNode_ptr_i32> = if assigned == kMaybeAssigned {
            &raw mut (*this).loaded_context_slots_
        } else {
            &raw mut (*this).loaded_context_constants_
        };
        let it = maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::find_const(
            map,
            &tuple_ValueNode_ptr_i32::new_ValueNode_ptr_ref(context, offset),
        );
        if KnaMap_0f6e_const_iterator::op_eq(&raw const it, &maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::end(map)) {
            return std::ptr::null_mut::<ValueNode>();
        }
        let value = (*KnaMap_0f6e_const_iterator::op_arrow(&raw const it)).second;
        if !value.is_null() {
            let unwrapped = ValueNode::UnwrapIdentities(value);
            if unwrapped != value {
                (*maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::find(
                    map,
                    &tuple_ValueNode_ptr_i32::new_ValueNode_ptr_ref(context, offset),
                )
                .op_arrow())
                .second = unwrapped;
                return unwrapped;
            }
        }
        value
    }

    /// Returns a reference to the cached value, inserting a default entry if not
    /// present. The returned `ValueNode*&` reference is invalidated by subsequent
    /// insertions, erasures, merges, or `Clone()` on the context cache map.
    #[inline]
    pub unsafe fn GetContextCachedValue(
        this: *mut Self,
        context: *mut ValueNode,
        offset: i32,
        assigned: MaybeAssignedFlag,
    ) -> *mut *mut ValueNode {
        let cached_value: *mut *mut ValueNode = if assigned == kMaybeAssigned {
            maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::op_index(
                &raw mut (*this).loaded_context_slots_,
                &tuple_ValueNode_ptr_i32::new_ValueNode_ptr_ref(context, offset),
            )
        } else {
            maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::op_index(
                &raw mut (*this).loaded_context_constants_,
                &tuple_ValueNode_ptr_i32::new_ValueNode_ptr_ref(context, offset),
            )
        };
        if !(*cached_value).is_null() {
            *cached_value = ValueNode::UnwrapIdentities(*cached_value);
        }
        cached_value
    }

    #[inline]
    pub unsafe fn BuiltinInvalidatesKNA(builtin: Builtin) -> bool {
        match builtin {
            // TODO(victorgomes): Add more builtins to the list!
            builtin::CloneFastJSArray => false,
            _ => true,
        }
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CallBuiltin(
        this: *mut Self,
        node: *mut CallBuiltin,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
        KnaMap_58f6::clear(&raw mut (*this).loaded_tagged_keyed_properties_);
        if !Self::BuiltinInvalidatesKNA(CallBuiltin::builtin(node)) {
            return;
        }
        // Don't change known node aspects for simple field stores. The only
        // relevant side effect on these is writes to objects which invalidate
        // loaded properties and context slots, and we invalidate these already as
        // part of emitting the store.
        Self::ClearUnstableNodeAspects(this, is_tracing_enabled);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckMapsWithMigration(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
        KnaMap_58f6::clear(&raw mut (*this).loaded_tagged_keyed_properties_);
        Self::ClearUnstableNodeAspectsForMigration(
            this,
            CheckMapsWithMigration::ReceiverInput(node).node(),
            is_tracing_enabled,
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_CheckMapsWithMigrationAndDeopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
        KnaMap_58f6::clear(&raw mut (*this).loaded_tagged_keyed_properties_);
        Self::ClearUnstableNodeAspectsForMigration(
            this,
            CheckMapsWithMigrationAndDeopt::ReceiverInput(node).node(),
            is_tracing_enabled,
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_EnsureWritableFastElements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
        KnaMap_58f6::clear(&raw mut (*this).loaded_tagged_keyed_properties_);
        if Self::ClearLoadedPropertiesForKey(this, PropertyKey::Elements()) {
            if (*v8_flags.p()).trace_maglev_kna.to_bool() && is_tracing_enabled {
                op_shl_char_traits_i8_i8_ptr(cout.p(), c"  * Removing non-constant cached [Elements]".as_ptr());
            }
        }
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_MaybeGrowFastElements(
        this: *mut Self,
        node: *mut MaybeGrowFastElements,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
        KnaMap_58f6::clear(&raw mut (*this).loaded_tagged_keyed_properties_);
        if Self::ClearLoadedPropertiesForKey(
            this,
            PropertyKey::new_NameRef(JSHeapBroker::length_string(broker).base.base),
        ) {
            if (*v8_flags.p()).trace_maglev_kna.to_bool() && is_tracing_enabled {
                op_shl_char_traits_i8_i8_ptr(
                    cout.p(),
                    c"  * Removing non-constant cached \"length\" property".as_ptr(),
                );
            }
        }
        if Self::ClearLoadedPropertiesForKey(this, PropertyKey::Elements()) {
            if (*v8_flags.p()).trace_maglev_kna.to_bool() && is_tracing_enabled {
                op_shl_char_traits_i8_i8_ptr(cout.p(), c"  * Removing non-constant cached [Elements]".as_ptr());
            }
        }
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_MigrateMapIfNeeded(
        this: *mut Self,
        node: *mut MigrateMapIfNeeded,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
        KnaMap_58f6::clear(&raw mut (*this).loaded_tagged_keyed_properties_);
        Self::ClearUnstableNodeAspectsForMigration(
            this,
            MigrateMapIfNeeded::ReceiverInput(node).node(),
            is_tracing_enabled,
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_StoreMap(
        this: *mut Self,
        node: *mut StoreMap,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
        KnaMap_58f6::clear(&raw mut (*this).loaded_tagged_keyed_properties_);
        Self::ClearUnstableNodeAspectsForStoreMap(this, node, is_tracing_enabled);
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_TransitionElementsKind(
        this: *mut Self,
        node: *mut TransitionElementsKind,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
        Self::ClearUnstableNodeAspectsForElementsTransition(
            this,
            TransitionElementsKind::transition_sources(node),
            is_tracing_enabled,
        );
    }

    #[inline]
    pub unsafe fn MarkPossibleSideEffect_TransitionElementsKindOrCheckMap(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
        broker: *mut JSHeapBroker,
        is_tracing_enabled: bool,
    ) {
        // Don't do anything for nodes without side effects.
        Self::increment_effect_epoch(this);
        Self::ClearUnstableNodeAspectsForElementsTransition(
            this,
            TransitionElementsKindOrCheckMap::transition_sources(node),
            is_tracing_enabled,
        );
    }
}

/// Shared per-compilation pool container for KnownNodeAspects and its KnaMap
/// instances, allowing destroyed or merged KnownNodeAspects to recycle storage
/// across basic blocks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_KNAPool {
    pub zone: *mut Zone,
    pub free_kna: *mut KnownNodeAspects_KNAPool_FreeKna,
    pub node_infos_pool: KnaMap_ValueNode_ptr_NodeInfo_Pool,
    pub property_object_pool: KnaMap_ValueNode_ptr_ValueNode_ptr_Pool,
    pub loaded_property_pool: KnaMap_PropertyKey_959f_Pool,
    pub tagged_keyed_pool: KnaMap_58f6_Pool,
    pub context_slots_pool: KnaMap_0f6e_Pool,
    pub available_expressions_pool: KnaMap_u32_AvailableExpression_Pool,
}

impl KnownNodeAspects_KNAPool {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone = zone;
        (*this).free_kna = std::ptr::null_mut::<KnownNodeAspects_KNAPool_FreeKna>();
        (*this).node_infos_pool = KnaMap_ValueNode_ptr_NodeInfo_Pool::new(zone);
        (*this).property_object_pool = KnaMap_ValueNode_ptr_ValueNode_ptr_Pool::new(zone);
        (*this).loaded_property_pool = KnaMap_PropertyKey_959f_Pool::new(zone);
        (*this).tagged_keyed_pool = KnaMap_58f6_Pool::new(zone);
        (*this).context_slots_pool = KnaMap_0f6e_Pool::new(zone);
        (*this).available_expressions_pool = KnaMap_u32_AvailableExpression_Pool::new(zone);
    }

    #[inline]
    pub unsafe fn New_db45(
        this: *mut Self,
        args: *const KnownNodeAspects,
        args_2: *mut bool,
        args_3: *mut *mut LoopEffects,
    ) -> __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter> {
        let mem: *mut rt::c_void;
        if !(*this).free_kna.is_null() {
            mem = (*this).free_kna as *mut rt::c_void;
            (*this).free_kna = (*(*this).free_kna).next;
        } else {
            mem = Zone::Allocate((*this).zone, size_of::<KnownNodeAspects>());
        }
        let p_1 = mem as *mut KnownNodeAspects;
        KnownNodeAspects::ctor_KnownNodeAspects_ref_bool_LoopEffects_ptr(p_1, args, *args_2, *args_3);
        __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::new_165(p_1)
    }

    #[inline]
    pub unsafe fn New_KnownNodeAspects_ref(
        this: *mut Self,
        args: *const KnownNodeAspects,
    ) -> __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter> {
        let mem: *mut rt::c_void;
        if !(*this).free_kna.is_null() {
            mem = (*this).free_kna as *mut rt::c_void;
            (*this).free_kna = (*(*this).free_kna).next;
        } else {
            mem = Zone::Allocate((*this).zone, size_of::<KnownNodeAspects>());
        }
        let p_1 = mem as *mut KnownNodeAspects;
        KnownNodeAspects::ctor_KnownNodeAspects_ref(p_1, args);
        __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::new_165(p_1)
    }

    #[inline]
    pub unsafe fn New_KNAPool_ptr_ref(
        this: *mut Self,
        args: *mut *mut Self,
    ) -> __Cr_unique_ptr_3dab3<KnownNodeAspects, KnownNodeAspects_Deleter> {
        let mem: *mut rt::c_void;
        if !(*this).free_kna.is_null() {
            mem = (*this).free_kna as *mut rt::c_void;
            (*this).free_kna = (*(*this).free_kna).next;
        } else {
            mem = Zone::Allocate((*this).zone, size_of::<KnownNodeAspects>());
        }
        let p_1 = mem as *mut KnownNodeAspects;
        KnownNodeAspects::ctor(p_1, *args);
        __Cr_unique_ptr_3dab3::<KnownNodeAspects, KnownNodeAspects_Deleter>::new_165(p_1)
    }

    #[inline]
    pub unsafe fn Free(this: *mut Self, kna: *mut KnownNodeAspects) {
        const { assert!(size_of::<KnownNodeAspects>() >= size_of::<KnownNodeAspects_KNAPool_FreeKna>()) };
        const { assert!(align_of::<KnownNodeAspects>() >= align_of::<KnownNodeAspects_KNAPool_FreeKna>()) };
        const { assert!(align_of::<KnownNodeAspects>() <= 8) };
        (*this).free_kna = rt::new_at(
            kna as *mut KnownNodeAspects_KNAPool_FreeKna,
            KnownNodeAspects_KNAPool_FreeKna { next: (*this).free_kna },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownNodeAspects_KNAPool_FreeKna {
    pub next: *mut KnownNodeAspects_KNAPool_FreeKna,
}

impl KnownNodeAspects {
    #[inline]
    pub unsafe fn EnsureTypeHelper(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        node: *mut ValueNode,
        type_: NodeType,
        old_type: *mut NodeType,
        update_type_on_contradiction: StrongAlias<UpdateTypeOnContradictionTag, bool>,
    ) -> EnsureTypeResult {
        let current_type = Self::GetTypeUnchecked(this, broker, node);
        if !old_type.is_null() {
            *old_type = current_type;
        }
        let new_type = IntersectType(current_type, type_);
        if Self::IsEmptyNodeType(this, new_type) {
            if *StrongAlias::<UpdateTypeOnContradictionTag, bool>::to_bool_ref(&raw const update_type_on_contradiction)
            {
                NodeInfo::set_type(Self::GetOrCreateInfoFor(this, broker, node), node_type::kNone);
            }
            return ensure_type_result::kContradiction;
        }
        if NodeTypeIs(current_type, type_, node_type_is_variant::kAllowNone) {
            return ensure_type_result::kAlreadyHadType;
        }
        NodeInfo::IntersectType(Self::GetOrCreateInfoFor(this, broker, node), new_type);
        ensure_type_result::kTypeUpdated
    }

    pub const kEffectEpochForPureInstructions: u32 = u32::MAX;

    pub const kEffectEpochOverflow: u32 = Self::kEffectEpochForPureInstructions - 1;

    #[inline]
    pub unsafe fn GetTypeUnchecked(this: *const Self, broker: *mut JSHeapBroker, node: *mut ValueNode) -> NodeType {
        // We first check the KnownNodeAspects in order to return the most precise
        // type possible.
        let info = Self::TryGetInfoFor(this, node);
        if info.is_null() {
            // If this node has no NodeInfo (or not known type in its NodeInfo), we
            // fall back to its static type.
            return ValueNode::GetStaticType(node, broker);
        }
        let mut actual_type = IntersectType(NodeInfo::type_(info), ValueNode::GetStaticType(node, broker));
        if NodeBase::Is::<{ NodeBase::opcode_of_ReturnedValue }>(&raw const (*node).base.base) {
            // The returned value might be more precise than the one stored in the
            // node info.
            actual_type = IntersectType(
                actual_type,
                Self::GetTypeUnchecked(this, broker, NodeBase::input_node(&raw mut (*node).base.base, 0)),
            );
        }
        actual_type
    }

    /// (elements, index) -> LoadFixedArrayElement. Flushed by any write that
    /// does not pass PreservesTaggedKeyedProperties. Bounded by
    /// kMaxTaggedKeyedProperties, since the map is copied at every clone.
    pub const kMaxTaggedKeyedProperties: usize = 100;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, pool: *mut KnownNodeAspects_KNAPool) {
        (*this).pool_ = pool;
        (*this).loaded_constant_properties_ =
            KnaMap_PropertyKey_959f::new_Pool_ptr(&raw mut (*(*this).pool_).loaded_property_pool);
        (*this).loaded_properties_ =
            KnaMap_PropertyKey_959f::new_Pool_ptr(&raw mut (*(*this).pool_).loaded_property_pool);
        (*this).loaded_tagged_keyed_properties_ =
            KnaMap_58f6::new_Pool_ptr(&raw mut (*(*this).pool_).tagged_keyed_pool);
        (*this).loaded_context_constants_ =
            maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::new_Pool_ptr(&raw mut (*(*this).pool_).context_slots_pool);
        (*this).loaded_context_slots_ =
            maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::new_Pool_ptr(&raw mut (*(*this).pool_).context_slots_pool);
        (*this).available_expressions_ = <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::new(
            &raw mut (*(*this).pool_).available_expressions_pool,
        );
        (*this).side_effects_require_invalidation_ = false;
        (*this).may_have_aliasing_contexts_ = known_node_aspects_context_slot_loads_alias::kNever;
        (*this).effect_epoch_ = 0;
        (*this).node_infos_ = KnaMap_ValueNode_ptr_NodeInfo::new_Pool_ptr(&raw mut (*(*this).pool_).node_infos_pool);
        (*this).virtual_objects_ = VirtualObjectList::new();
    }

    /// Copy constructor is defaulted but private so that we explicitly call the
    /// Clone method.
    #[inline]
    pub unsafe fn ctor_KnownNodeAspects_ref(this: *mut Self, other: *const Self) {
        (*this).pool_ = (*other).pool_;
        (*this).loaded_constant_properties_ =
            KnaMap_PropertyKey_959f::new(&raw const (*other).loaded_constant_properties_);
        (*this).loaded_properties_ = KnaMap_PropertyKey_959f::new(&raw const (*other).loaded_properties_);
        (*this).loaded_tagged_keyed_properties_ = KnaMap_58f6::new(&raw const (*other).loaded_tagged_keyed_properties_);
        (*this).loaded_context_constants_ =
            maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::new(&raw const (*other).loaded_context_constants_);
        (*this).loaded_context_slots_ =
            maglev_KnaMap_49a03::<tuple_ValueNode_ptr_i32>::new(&raw const (*other).loaded_context_slots_);
        (*this).available_expressions_ =
            <maglev_KnaMap_4b547<u32, KnownNodeAspects_AvailableExpression>>::new_KnaMap_u32_AvailableExpression_ref(
                &raw const (*other).available_expressions_,
            );
        (*this).side_effects_require_invalidation_ = (*other).side_effects_require_invalidation_;
        (*this).may_have_aliasing_contexts_ = (*other).may_have_aliasing_contexts_;
        (*this).effect_epoch_ = (*other).effect_epoch_;
        (*this).node_infos_ = KnaMap_ValueNode_ptr_NodeInfo::new(&raw const (*other).node_infos_);
        (*this).virtual_objects_ = (*other).virtual_objects_;
    }

    #[inline]
    pub unsafe fn TryFindLoadedProperty_KnaMap_PropertyKey_959f_ref(
        this: *const Self,
        properties: *const KnaMap_PropertyKey_959f,
        lookup_start_object: *mut ValueNode,
        name: PropertyKey,
    ) -> *mut ValueNode {
        let props_for_name = KnaMap_PropertyKey_959f::find_const(properties, &raw const name);
        if KnaMap_PropertyKey_959f_const_iterator::op_eq(
            &raw const props_for_name,
            &KnaMap_PropertyKey_959f::end(properties),
        ) {
            return std::ptr::null_mut::<ValueNode>();
        }
        let it = <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::find_ValueNode_ptr_ref_const(
            &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const props_for_name)).second,
            &raw const lookup_start_object,
        );
        if KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_eq(
            &raw const it,
            &<maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::end(
                &raw const (*KnaMap_PropertyKey_959f_const_iterator::op_arrow(&raw const props_for_name)).second,
            ),
        ) {
            return std::ptr::null_mut::<ValueNode>();
        }
        ValueNode::UnwrapIdentities(
            (*KnaMap_ValueNode_ptr_ValueNode_ptr_const_iterator::op_arrow(&raw const it)).second,
        )
    }

    /// GetCanonical is used to ensure that nodes in the same conversion chain (eg,
    /// a `NumberToInt32` flowing into a `Int32ToFloat64` for instance) share the
    /// same NodeInfo. To do so, GetCanonical Unwraps identities and conversions.
    /// There is a subteltly though: GetCanonical doesn't Unwrap through Tagged
    /// nodes, because information about one tagged node at the end of a
    /// conversion/identity-chain doesn't necessarily apply to tagged nodes at the
    /// beginning of the chain. For instance, consider:
    ///
    ///   n1: Param
    ///   n2: NumberToInt32(n1)
    ///   n3: CheckedSmiTagInt32(n2)
    ///
    /// Here, n3 has NodeType::kSmi, but propagating to n1 would be wrong, since n1
    /// could be a smi-ranged HeapNumber.
    /// TODO(496266449): Simply use `Unwrap` once `kTagged` is split into
    /// `kTaggedSigned` and `kTaggedPointer` representations.
    #[inline]
    pub unsafe fn GetCanonical(mut node: *mut ValueNode) -> *mut ValueNode {
        node = ValueNode::UnwrapIdentitiesAndReturnedValues(node);
        if ValueNode::is_tagged(node) {
            return node;
        }
        while NodeBase::is_conversion(&raw const (*node).base.base) {
            let input =
                ValueNode::UnwrapIdentitiesAndReturnedValues(NodeBase::input_node(&raw mut (*node).base.base, 0));
            if ValueNode::is_tagged(input) {
                break;
            }
            node = input;
        }
        node
    }

    #[inline]
    pub unsafe fn FindInfo(this: *mut Self, mut node: *mut ValueNode) -> KnaMap_iterator<*mut ValueNode, NodeInfo> {
        node = Self::GetCanonical(node);
        KnaMap_ValueNode_ptr_NodeInfo::find_ValueNode_ptr_ref(&raw mut (*this).node_infos_, &raw const node)
    }

    #[inline]
    pub unsafe fn FindInfo_const(
        this: *const Self,
        mut node: *mut ValueNode,
    ) -> KnaMap_ValueNode_ptr_NodeInfo_const_iterator {
        node = Self::GetCanonical(node);
        KnaMap_ValueNode_ptr_NodeInfo::find_ValueNode_ptr_ref_const(&raw const (*this).node_infos_, &raw const node)
    }

    #[inline]
    pub unsafe fn IsValid(this: *mut Self, it: KnaMap_iterator<*mut ValueNode, NodeInfo>) -> bool {
        it.op_ne::<576, maglev_KnaMap_InternalNode_12389<*mut ValueNode, NodeInfo>>(
            &KnaMap_ValueNode_ptr_NodeInfo::end(&raw const (*this).node_infos_),
        )
    }

    #[inline]
    pub unsafe fn IsValid_const_iterator_ref(
        this: *const Self,
        it: *mut KnaMap_ValueNode_ptr_NodeInfo_const_iterator,
    ) -> bool {
        KnaMap_ValueNode_ptr_NodeInfo_const_iterator::op_ne(
            it,
            &KnaMap_ValueNode_ptr_NodeInfo::end(&raw const (*this).node_infos_),
        )
    }
}

impl KnownNodeAspects_Deleter {
    #[inline]
    pub unsafe fn call(self, kna: *mut KnownNodeAspects) {
        let pool = (*kna).pool_;
        KnownNodeAspects::dtor(kna);
        KnownNodeAspects_KNAPool::Free(pool, kna);
    }
}

impl KnownNodeAspects {
    #[inline]
    pub unsafe fn New(
        mut pool: *mut KnownNodeAspects_KNAPool,
    ) -> __Cr_unique_ptr_3dab3<Self, KnownNodeAspects_Deleter> {
        KnownNodeAspects_KNAPool::New_KNAPool_ptr_ref(pool, &raw mut pool)
    }

    #[inline]
    pub unsafe fn Clone_(this: *const Self) -> __Cr_unique_ptr_3dab3<Self, KnownNodeAspects_Deleter> {
        KnownNodeAspects_KNAPool::New_KnownNodeAspects_ref((*this).pool_, this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownMapsMerger<MapContainer> {
    pub broker_: *mut JSHeapBroker,
    pub zone_: *mut Zone,
    pub requested_maps_: *const MapContainer,
    pub intersect_set_: ZoneCompactSet<MapRef>,
    pub known_maps_are_subset_of_requested_maps_: bool,
    pub existing_known_maps_found_: bool,
    pub emit_check_with_migration_: bool,
    pub any_map_is_unstable_: bool,
    pub node_type_: NodeType,
}

impl<MapContainer: Copy> KnownMapsMerger<MapContainer> {
    #[inline]
    pub unsafe fn new(broker: *mut JSHeapBroker, zone: *mut Zone, requested_maps: *const MapContainer) -> Self {
        Self {
            broker_: broker,
            zone_: zone,
            requested_maps_: requested_maps,
            intersect_set_: ZoneCompactSet::<MapRef>::new(),
            known_maps_are_subset_of_requested_maps_: true,
            existing_known_maps_found_: true,
            emit_check_with_migration_: false,
            any_map_is_unstable_: false,
            node_type_: EmptyNodeType(),
        }
    }

    /// Returns false if the object now has the empty type, true otherwise.
    #[inline]
    pub unsafe fn UpdateKnownNodeAspects(
        this: *mut Self,
        object: *mut ValueNode,
        known_node_aspects: *mut KnownNodeAspects,
    ) -> bool {
        // Update known maps.
        let node_info = KnownNodeAspects::GetOrCreateInfoFor(known_node_aspects, (*this).broker_, object);
        if !NodeInfo::SetPossibleMaps(
            node_info,
            &raw const (*this).intersect_set_,
            (*this).any_map_is_unstable_,
            (*this).node_type_,
            (*this).broker_,
            known_node_aspects,
        ) {
            return false;
        }
        // Make sure known_node_aspects.side_effects_require_invalidation is updated
        // in case any_map_is_unstable changed to true for this object
        // -- this can happen if this was an intersection with the universal set
        // which added new possible unstable maps.
        if (*this).any_map_is_unstable_ {
            KnownNodeAspects::MarkSideEffectsRequireInvalidation(known_node_aspects);
        }
        // At this point, known_node_aspects.side_effects_require_invalidation may
        // be true despite there no longer being any unstable maps for any nodes (if
        // this was the only node with unstable maps and this intersection removed
        // those). This is ok, because that's at worst just an overestimate -- we
        // could track whether this node's any_map_is_unstable flipped
        // from true to false, but this is likely overkill. Insert stable map
        // dependencies which weren't inserted yet. This is only needed if our set
        // of known maps was empty and we created it anew based on maps we checked.
        if !(*this).existing_known_maps_found_ {
            let mut begin_1 = ZoneCompactSet::<MapRef>::begin(&raw const (*this).intersect_set_);
            let end_1 = ZoneCompactSet::<MapRef>::end(&raw const (*this).intersect_set_);
            while begin_1.op_ne(end_1) {
                let map = begin_1.op_deref();
                if MapRef::is_stable(&raw const map) {
                    CompilationDependencies::DependOnStableMap(JSHeapBroker::dependencies((*this).broker_), map);
                }
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
            }
        } else {
            // TODO(victorgomes): Add a DCHECK_SLOW that checks if the maps already
            // exist in the CompilationDependencySet.
        }
        true
    }

    #[inline]
    pub unsafe fn known_maps_are_subset_of_requested_maps(this: *const Self) -> bool {
        (*this).known_maps_are_subset_of_requested_maps_
    }

    #[inline]
    pub unsafe fn intersect_set(this: *const Self) -> *const ZoneCompactSet<MapRef> {
        &raw const (*this).intersect_set_
    }

    #[inline]
    pub unsafe fn node_type(this: *const Self) -> NodeType { (*this).node_type_ }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn InsertMap(this: *mut Self, map: MapRef) {
        if MapRef::is_migration_target(&raw const map) {
            (*this).emit_check_with_migration_ = true;
        }
        let mut new_type = StaticTypeForMap(map, (*this).broker_);
        if new_type == node_type::kHeapNumber {
            new_type = UnionType(new_type, node_type::kSmi);
        }
        (*this).node_type_ = UnionType((*this).node_type_, new_type);
        if !MapRef::is_stable(&raw const map) {
            (*this).any_map_is_unstable_ = true;
        }
        ZoneCompactSet::<MapRef>::insert(&raw mut (*this).intersect_set_, map, Self::zone(this));
    }
}

impl KnownMapsMerger<SmallVector_MapRef_1> {
    #[inline]
    pub unsafe fn maglev_IntersectWithKnownNodeAspects_ValueNode_ptr_KnownNodeAspects_ref_0aad7(
        this: *mut Self,
        object: *mut ValueNode,
        known_node_aspects: *const KnownNodeAspects,
    ) {
        let node_info = KnownNodeAspects::TryGetInfoFor(known_node_aspects, object);
        let type_: NodeType = if !node_info.is_null() { NodeInfo::type_(node_info) } else { node_type::kUnknown };
        // KnownMapsMerger is for avoiding map checks that we've already done, so
        // only consider non-stale maps here.
        if !node_info.is_null() && NodeInfo::possible_maps_are_known(node_info) && !NodeInfo::maps_are_stale(node_info)
        {
            // TODO(v8:7700): Make intersection non-quadratic.
            let range_1 = NodeInfo::possible_maps(node_info);
            let mut begin_1 = ZoneCompactSet::<MapRef>::begin(range_1);
            let end_1 = ZoneCompactSet::<MapRef>::end(range_1);
            while begin_1.op_ne(end_1) {
                let possible_map = begin_1.op_deref();
                if find_const_MapRef_ptr_MapRef(
                    SmallVector_MapRef_1::begin_const((*this).requested_maps_),
                    SmallVector_MapRef_1::end_const((*this).requested_maps_),
                    &raw const possible_map,
                ) != SmallVector_MapRef_1::end_const((*this).requested_maps_)
                {
                    // No need to add dependencies, we already have them for all known
                    // possible maps.
                    // Filter maps which are impossible given this objects type. Since we
                    // want to prove that an object with map `map` is not an instance of
                    // `type`, we cannot use `StaticTypeForMap`, as it only provides an
                    // approximation. This filtering is done to avoid creating
                    // non-sensical types later (e.g. if we think only a non-string map
                    // is possible, after a string check).
                    if IsInstanceOfNodeType(possible_map, type_, (*this).broker_)
                        || (MapRef::IsHeapNumberMap(&raw const possible_map) && NodeTypeCanBe(type_, node_type::kSmi))
                    {
                        Self::InsertMap(this, possible_map);
                    }
                } else {
                    (*this).known_maps_are_subset_of_requested_maps_ = false;
                }
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
            }
            if (*this).intersect_set_.is_empty() {
                // TODO(marja): Refactor to return false here explicitly.
                (*this).node_type_ = EmptyNodeType();
            }
        } else {
            // A missing entry here means the universal set, i.e., we don't know
            // anything about the possible maps of the object. Intersect with the
            // universal set, which means just insert all requested maps.
            (*this).known_maps_are_subset_of_requested_maps_ = false;
            (*this).existing_known_maps_found_ = false;
            for map in rt::values(
                SmallVector_MapRef_1::begin_const((*this).requested_maps_),
                SmallVector_MapRef_1::end_const((*this).requested_maps_),
            ) {
                Self::InsertMap(this, map);
            }
        }
    }
}

impl KnownMapsMerger<base_Vector_d161b<MapRef>> {
    #[inline]
    pub unsafe fn maglev_IntersectWithKnownNodeAspects_ValueNode_ptr_KnownNodeAspects_ref_64bc3(
        this: *mut Self,
        object: *mut ValueNode,
        known_node_aspects: *const KnownNodeAspects,
    ) {
        let node_info = KnownNodeAspects::TryGetInfoFor(known_node_aspects, object);
        let type_: NodeType = if !node_info.is_null() { NodeInfo::type_(node_info) } else { node_type::kUnknown };
        // KnownMapsMerger is for avoiding map checks that we've already done, so
        // only consider non-stale maps here.
        if !node_info.is_null() && NodeInfo::possible_maps_are_known(node_info) && !NodeInfo::maps_are_stale(node_info)
        {
            // TODO(v8:7700): Make intersection non-quadratic.
            let range_1 = NodeInfo::possible_maps(node_info);
            let mut begin_1 = ZoneCompactSet::<MapRef>::begin(range_1);
            let end_1 = ZoneCompactSet::<MapRef>::end(range_1);
            while begin_1.op_ne(end_1) {
                let possible_map = begin_1.op_deref();
                if find_const_MapRef_ptr_MapRef(
                    (*(*this).requested_maps_).begin(),
                    (*(*this).requested_maps_).end(),
                    &raw const possible_map,
                ) != (*(*this).requested_maps_).end()
                {
                    // No need to add dependencies, we already have them for all known
                    // possible maps.
                    // Filter maps which are impossible given this objects type. Since we
                    // want to prove that an object with map `map` is not an instance of
                    // `type`, we cannot use `StaticTypeForMap`, as it only provides an
                    // approximation. This filtering is done to avoid creating
                    // non-sensical types later (e.g. if we think only a non-string map
                    // is possible, after a string check).
                    if IsInstanceOfNodeType(possible_map, type_, (*this).broker_)
                        || (MapRef::IsHeapNumberMap(&raw const possible_map) && NodeTypeCanBe(type_, node_type::kSmi))
                    {
                        Self::InsertMap(this, possible_map);
                    }
                } else {
                    (*this).known_maps_are_subset_of_requested_maps_ = false;
                }
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
            }
            if (*this).intersect_set_.is_empty() {
                // TODO(marja): Refactor to return false here explicitly.
                (*this).node_type_ = EmptyNodeType();
            }
        } else {
            // A missing entry here means the universal set, i.e., we don't know
            // anything about the possible maps of the object. Intersect with the
            // universal set, which means just insert all requested maps.
            (*this).known_maps_are_subset_of_requested_maps_ = false;
            (*this).existing_known_maps_found_ = false;
            for map in rt::values((*(*this).requested_maps_).begin(), (*(*this).requested_maps_).end()) {
                Self::InsertMap(this, map);
            }
        }
    }

    #[inline]
    pub unsafe fn emit_check_with_migration(this: *const Self) -> bool { (*this).emit_check_with_migration_ }

    #[inline]
    pub unsafe fn maglev_RequestedMapsAdmitSmis_const_74372(this: *const Self) -> bool {
        any_of_const_MapRef_ptr_Lambda(
            (*(*this).requested_maps_).begin(),
            (*(*this).requested_maps_).end(),
            KnownMapsMerger_RequestedMapsAdmitSmis_Lambda::<base_Vector_d161b<MapRef>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        )
    }
}

impl KnownMapsMerger<ZoneCompactSet<MapRef>> {
    #[inline]
    pub unsafe fn maglev_IntersectWithKnownNodeAspects_ValueNode_ptr_KnownNodeAspects_ref_98794(
        this: *mut Self,
        object: *mut ValueNode,
        known_node_aspects: *const KnownNodeAspects,
    ) {
        let node_info = KnownNodeAspects::TryGetInfoFor(known_node_aspects, object);
        let type_: NodeType = if !node_info.is_null() { NodeInfo::type_(node_info) } else { node_type::kUnknown };
        // KnownMapsMerger is for avoiding map checks that we've already done, so
        // only consider non-stale maps here.
        if !node_info.is_null() && NodeInfo::possible_maps_are_known(node_info) && !NodeInfo::maps_are_stale(node_info)
        {
            // TODO(v8:7700): Make intersection non-quadratic.
            let range_1 = NodeInfo::possible_maps(node_info);
            let mut begin_1 = ZoneCompactSet::<MapRef>::begin(range_1);
            let end_1 = ZoneCompactSet::<MapRef>::end(range_1);
            while begin_1.op_ne(end_1) {
                let possible_map = begin_1.op_deref();
                if find_const_iterator_MapRef(
                    ZoneCompactSet::<MapRef>::begin((*this).requested_maps_),
                    ZoneCompactSet::<MapRef>::end((*this).requested_maps_),
                    &raw const possible_map,
                )
                .op_ne(ZoneCompactSet::<MapRef>::end((*this).requested_maps_))
                {
                    // No need to add dependencies, we already have them for all known
                    // possible maps.
                    // Filter maps which are impossible given this objects type. Since we
                    // want to prove that an object with map `map` is not an instance of
                    // `type`, we cannot use `StaticTypeForMap`, as it only provides an
                    // approximation. This filtering is done to avoid creating
                    // non-sensical types later (e.g. if we think only a non-string map
                    // is possible, after a string check).
                    if IsInstanceOfNodeType(possible_map, type_, (*this).broker_)
                        || (MapRef::IsHeapNumberMap(&raw const possible_map) && NodeTypeCanBe(type_, node_type::kSmi))
                    {
                        Self::InsertMap(this, possible_map);
                    }
                } else {
                    (*this).known_maps_are_subset_of_requested_maps_ = false;
                }
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
            }
            if (*this).intersect_set_.is_empty() {
                // TODO(marja): Refactor to return false here explicitly.
                (*this).node_type_ = EmptyNodeType();
            }
        } else {
            // A missing entry here means the universal set, i.e., we don't know
            // anything about the possible maps of the object. Intersect with the
            // universal set, which means just insert all requested maps.
            (*this).known_maps_are_subset_of_requested_maps_ = false;
            (*this).existing_known_maps_found_ = false;
            let mut begin_2 = ZoneCompactSet::<MapRef>::begin((*this).requested_maps_);
            let end_2 = ZoneCompactSet::<MapRef>::end((*this).requested_maps_);
            while begin_2.op_ne(end_2) {
                let map = begin_2.op_deref();
                Self::InsertMap(this, map);
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_2);
            }
        }
    }

    #[inline]
    pub unsafe fn maglev_RequestedMapsAdmitSmis_const_8a1cc(this: *const Self) -> bool {
        __Cr_any_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_35_e5dab(
            ZoneCompactSet::<MapRef>::begin((*this).requested_maps_),
            ZoneCompactSet::<MapRef>::end((*this).requested_maps_),
            KnownMapsMerger_RequestedMapsAdmitSmis_Lambda::<ZoneCompactSet<MapRef>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
        )
    }
}

impl KnownMapsMerger<ZoneVector<MapRef>> {
    #[inline]
    pub unsafe fn maglev_IntersectWithKnownNodeAspects_ValueNode_ptr_KnownNodeAspects_ref_baec4(
        this: *mut Self,
        object: *mut ValueNode,
        known_node_aspects: *const KnownNodeAspects,
    ) {
        let node_info = KnownNodeAspects::TryGetInfoFor(known_node_aspects, object);
        let type_: NodeType = if !node_info.is_null() { NodeInfo::type_(node_info) } else { node_type::kUnknown };
        // KnownMapsMerger is for avoiding map checks that we've already done, so
        // only consider non-stale maps here.
        if !node_info.is_null() && NodeInfo::possible_maps_are_known(node_info) && !NodeInfo::maps_are_stale(node_info)
        {
            // TODO(v8:7700): Make intersection non-quadratic.
            let range_1 = NodeInfo::possible_maps(node_info);
            let mut begin_1 = ZoneCompactSet::<MapRef>::begin(range_1);
            let end_1 = ZoneCompactSet::<MapRef>::end(range_1);
            while begin_1.op_ne(end_1) {
                let possible_map = begin_1.op_deref();
                if find_const_MapRef_ptr_MapRef(
                    ZoneVector::<MapRef>::begin_const((*this).requested_maps_),
                    ZoneVector::<MapRef>::end_const((*this).requested_maps_),
                    &raw const possible_map,
                ) != ZoneVector::<MapRef>::end_const((*this).requested_maps_)
                {
                    // No need to add dependencies, we already have them for all known
                    // possible maps.
                    // Filter maps which are impossible given this objects type. Since we
                    // want to prove that an object with map `map` is not an instance of
                    // `type`, we cannot use `StaticTypeForMap`, as it only provides an
                    // approximation. This filtering is done to avoid creating
                    // non-sensical types later (e.g. if we think only a non-string map
                    // is possible, after a string check).
                    if IsInstanceOfNodeType(possible_map, type_, (*this).broker_)
                        || (MapRef::IsHeapNumberMap(&raw const possible_map) && NodeTypeCanBe(type_, node_type::kSmi))
                    {
                        Self::InsertMap(this, possible_map);
                    }
                } else {
                    (*this).known_maps_are_subset_of_requested_maps_ = false;
                }
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
            }
            if (*this).intersect_set_.is_empty() {
                // TODO(marja): Refactor to return false here explicitly.
                (*this).node_type_ = EmptyNodeType();
            }
        } else {
            // A missing entry here means the universal set, i.e., we don't know
            // anything about the possible maps of the object. Intersect with the
            // universal set, which means just insert all requested maps.
            (*this).known_maps_are_subset_of_requested_maps_ = false;
            (*this).existing_known_maps_found_ = false;
            for map in rt::values(
                ZoneVector::<MapRef>::begin_const((*this).requested_maps_),
                ZoneVector::<MapRef>::end_const((*this).requested_maps_),
            ) {
                Self::InsertMap(this, map);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownMapsMerger_RequestedMapsAdmitSmis_Lambda<MapContainer> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<MapContainer>,
}

impl<MapContainer: Copy> KnownMapsMerger_RequestedMapsAdmitSmis_Lambda<MapContainer> {
    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool { MapRef::IsHeapNumberMap(&raw const map) }
}
