// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/any_of.h

use crate::experimental::redline::core_::builder::PrivateName;
use crate::lib::__algorithm::all_of::{
    __all_of_3e0a_Lambda, __all_of_6fb8_Lambda, __all_of_7852_Lambda, __all_of_7e2e_Lambda, __all_of_Lambda,
    __all_of_e494_Lambda,
};
use crate::lib::__algorithm::find_if::{
    __Cr___find_if_const_iterator_const_iterator_Lambda_ref___iden_2c231,
    __Cr___find_if_const_iterator_const_iterator_Lambda_ref___iden_a1c0d, __find_if_00fb, __find_if_0496,
    __find_if_0f8b, __find_if_283a, __find_if_392e, __find_if_3de4, __find_if_42d3, __find_if_46dc, __find_if_4f9e,
    __find_if_506a, __find_if_57d6, __find_if_67d2, __find_if_6bfb, __find_if_6d13, __find_if_792d, __find_if_7c3d,
    __find_if_7ce1, __find_if_CatchCase_ptr, __find_if_OpIndex_ptr, __find_if_RpoNumber_ptr_1ecc,
    __find_if___wrap_iter_const_u8_ptr, __find_if_b24b, __find_if_b43d, __find_if_b4bb,
    __find_if_const_MapRef_ptr_26cc, __find_if_const_bool_ptr_e9c9, __find_if_const_iterator_061a,
    __find_if_const_iterator_0896, __find_if_const_iterator_0e02, __find_if_const_iterator_0e10,
    __find_if_const_iterator_185c, __find_if_const_iterator_4710, __find_if_const_iterator_6e28,
    __find_if_const_iterator_872c, __find_if_const_iterator_b82a, __find_if_const_iterator_c1ae,
    __find_if_const_iterator_d2a0, __find_if_const_iterator_db01, __find_if_const_u8_ptr_d3e0,
    __find_if_const_u8_ptr_fdf6, __find_if_const_usize_ptr_4877, __find_if_d26f, __find_if_dfed, __find_if_f7e3,
    __find_if_ffbf, __find_if_u32_ptr_u32_ptr_17f0, __find_if_u32_ptr_u32_ptr_8771, __find_if_u32_ptr_u32_ptr_fddb,
    __find_if_usize_ptr_8324,
};
use crate::lib::__functional::identity::{__identity, identity};
use crate::lib::__hash_table::{__Cr_op_ne_T_T_abc4b, __hash_const_iterator, __hash_const_iterator_b415, __hash_node_e3c2};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__tree::{
    __Cr___tree_node_51565, __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_9905,
    __tree_const_iterator_u8_7503,
};
use crate::lib::deque::{__Cr_op_eq_T_T_4611b, __deque_iterator_SampleInfo_a0b5};
use crate::lib::tuple::tuple_ValueNode_ptr_i32;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_7a4cb, __hash_map_const_iterator};
use crate::src::base::container_utils::{
    all_equal_Uses_Node_ptr_Lambda, all_equal_Vector_const_OpIndex_Lambda, all_of_Vector_const_bool_Lambda,
};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::compiler::backend::instruction::{InstructionSequence_ComputeAssemblyOrder_Lambda, RpoNumber};
use crate::src::compiler::backend::x64::code_generator_x64::SetupSimd256ImmediateInRegister_Lambda;
use crate::src::compiler::backend::x64::instruction_selector_x64::{
    InstructionSelector_VisitS256Const_Lambda_1226, InstructionSelector_VisitS256Const_Lambda_1231,
};
use crate::src::compiler::graph_assembler::{
    ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda,
    ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda,
    ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda,
};
use crate::src::compiler::heap_refs::{AnyMapIsHeapNumber_Lambda, MapRef};
use crate::src::compiler::js_call_reducer::IteratingArrayBuiltinHelper_ctor_Lambda;
use crate::src::compiler::map_inference::{
    MapInference_AllOfInstanceTypesUnsafe_Lambda, MapInference_AnyOfInstanceTypesUnsafe_Lambda,
    MapInference_RelyOnMapsHelper_Lambda,
};
use crate::src::compiler::node::Node_Uses_const_iterator;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer_TryMatchHeapObject_Lambda;
use crate::src::compiler::turboshaft::memory_optimization_reducer::ValueNeedsWriteBarrier_Lambda;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::GetWindows_Lambda;
use crate::src::copies::lib::__functional::operations::logical_not_usize;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::cppgc_internal::free_list::FreeList_Entry;
use crate::src::heap::cppgc_internal::sweeper::{Sweeper_SweeperImpl_FinishIfOutOfWork_Lambda, SweepingState};
use crate::src::heap::marking_worklist::{
    ContextWorklistPair, MarkingWorklists_Local_PopContext_Lambda_228, MarkingWorklists_Local_PopContext_Lambda_246,
};
use crate::src::maglev::maglev_graph_builder::{
    AllOfInstanceTypesUnsafe_Lambda, MaglevGraphBuilder_TryReduceArrayIteratingBuiltin_Lambda_call_Lambda_call_Lambda,
    MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_9693,
    maglev_MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_call_Lambda_9772_a28de,
};
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects_WritesContextSlotOffset_Lambda;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_known_node_aspects::{
    KnownMapsMerger_RequestedMapsAdmitSmis_Lambda,
    KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680,
};
use crate::src::maglev::maglev_reducer::{
    IsSmallFunction_Lambda, MaglevReducer_TryFoldTestUndetectable_Lambda,
    MaglevReducer_TryReduceMapIteratorCreation_Lambda,
};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::profiler::profile_generator::{CpuProfile_SampleInfo, CpuProfile_StreamPendingTraceEvents_Lambda};
use crate::src::utils::sparse_bit_vector::SparseBitVector_Segment_empty_Lambda;
use crate::src::wasm::baseline::liftoff_compiler::{
    LiftoffCompiler_ReturnImpl_Lambda, LiftoffCompiler_S128Const_Lambda_6114, LiftoffCompiler_S128Const_Lambda_6116,
};
use crate::src::wasm::function_body_decoder_impl::{CatchCase, WasmFullDecoder_HasCatchAll_Lambda};
use crate::src::wasm::fuzzing::random_module_generation::{
    BodyGen_GenerateRef_Lambda, BodyGen_new_object_Lambda, GenerateStructNewInitExpr_Lambda,
};
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_engine::WasmEngine_RemoveIsolate_Lambda_call_Lambda;
use crate::src::wasm::wasm_module::WasmMemory;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder_WasmDataSegment, WasmModuleBuilder_WriteTo_Lambda_989};
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData_New_Lambda;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSet_MapRef_const_iterator};
use crate::third_party::inspector_protocol::crdtp::json::JSONEncoder_HandleString8_Lambda;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::members::FreePrivateName_Lambda;
#[cfg(feature = "redline")]
use crate::lib::__algorithm::find_if::__find_if___wrap_iter_const_PrivateName_ptr;

#[inline]
pub unsafe fn __any_of_const_bool_ptr_2f0c(
    __first: *const bool,
    __last: *const bool,
    __pred: *mut __all_of_Lambda<*const bool, all_of_Vector_const_bool_Lambda>,
    __proj: __identity,
) -> bool {
    __find_if_const_bool_ptr_e9c9(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_const_u8_ptr_a65d(
    __first: *const u8,
    __last: *const u8,
    __pred: *mut __all_of_Lambda<*const u8, LiftoffCompiler_S128Const_Lambda_6114>,
    __proj: __identity,
) -> bool {
    __find_if_const_u8_ptr_d3e0(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_const_u8_ptr_ae76(
    __first: *const u8,
    __last: *const u8,
    __pred: *mut __all_of_Lambda<*const u8, LiftoffCompiler_S128Const_Lambda_6116>,
    __proj: __identity,
) -> bool {
    __find_if_const_u8_ptr_fdf6(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_const_usize_ptr_83a7(
    __first: *const usize,
    __last: *const usize,
    __pred: *mut __all_of_Lambda<*const usize, SparseBitVector_Segment_empty_Lambda>,
    __proj: __identity,
) -> bool {
    __find_if_const_usize_ptr_4877(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_const_MapRef_ptr_5008(
    __first: *const MapRef,
    __last: *const MapRef,
    __pred: *mut KnownMapsMerger_RequestedMapsAdmitSmis_Lambda<base_Vector_d161b<MapRef>>,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_MapRef_ptr_26cc(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_100b(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut ValueNeedsWriteBarrier_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_0f8b(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_b124(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut __all_of_Lambda<*const OpIndex, all_equal_Vector_const_OpIndex_Lambda>,
    __proj: __identity,
) -> bool {
    __find_if_dfed(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of<T: Copy>(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut __all_of_Lambda<*const OpIndex, MachineOptimizationReducer_TryMatchHeapObject_Lambda<T>>,
    __proj: *mut __identity,
) -> bool {
    __find_if_OpIndex_ptr::<T>(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_78c0(
    __first: *const ValueType,
    __last: *const ValueType,
    __pred: *mut LiftoffCompiler_ReturnImpl_Lambda,
    __proj: __identity,
) -> bool {
    __find_if_d26f(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_4eeb(
    __first: *const ValueType,
    __last: *const ValueType,
    __pred: *mut __all_of_Lambda<*const ValueType, GenerateStructNewInitExpr_Lambda>,
    __proj: __identity,
) -> bool {
    __find_if_b4bb(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_4051(
    __first: *const ValueType,
    __last: *const ValueType,
    __pred: *mut __all_of_Lambda<*const ValueType, BodyGen_new_object_Lambda>,
    __proj: __identity,
) -> bool {
    __find_if_b43d(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_1e0c(
    __first: *const ValueType,
    __last: *const ValueType,
    __pred: *mut __all_of_Lambda<*const ValueType, BodyGen_GenerateRef_Lambda>,
    __proj: __identity,
) -> bool {
    __find_if_f7e3(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_b764(
    __first: *const WasmModuleBuilder_WasmDataSegment,
    __last: *const WasmModuleBuilder_WasmDataSegment,
    __pred: *mut WasmModuleBuilder_WriteTo_Lambda_989,
    __proj: __identity,
) -> bool {
    __find_if_283a(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_660b(
    __first: __deque_iterator_SampleInfo_a0b5,
    __last: __deque_iterator_SampleInfo_a0b5,
    __pred: *mut CpuProfile_StreamPendingTraceEvents_Lambda,
    __proj: __identity,
) -> bool {
    !__Cr_op_eq_T_T_4611b::<CpuProfile_SampleInfo>(__find_if_00fb(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_7768(
    __first: __hash_const_iterator_b415,
    __last: __hash_const_iterator_b415,
    __pred: *mut WasmEngine_RemoveIsolate_Lambda_call_Lambda,
    __proj: __identity,
) -> bool {
    __Cr_op_ne_T_T_abc4b::<*mut Isolate, *mut Isolate>(__find_if_57d6(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_7e1e(
    __first: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_e3c2>>,
    __last: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_e3c2>>,
    __pred: *mut MarkingWorklists_Local_PopContext_Lambda_228,
    __proj: *mut __identity,
) -> bool {
    !__Cr_op_eq_T_T_7a4cb::<usize, u32>(__find_if_7c3d(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_f982(
    __first: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_e3c2>>,
    __last: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_e3c2>>,
    __pred: *mut MarkingWorklists_Local_PopContext_Lambda_246,
    __proj: *mut __identity,
) -> bool {
    !__Cr_op_eq_T_T_7a4cb::<usize, u32>(__find_if_6bfb(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_0941(
    __first: __tree_const_iterator_9905,
    __last: __tree_const_iterator_9905,
    __pred: *mut LoopEffects_WritesContextSlotOffset_Lambda,
    __proj: __identity,
) -> bool {
    __Cr_op_ne_T_T_76893::<
        tuple_ValueNode_ptr_i32,
        __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>,
    >(__find_if_392e(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_dd1e(
    __first: __tree_const_iterator_u8_7503,
    __last: __tree_const_iterator_u8_7503,
    __pred: *mut __all_of_Lambda<
        __tree_const_iterator_u8_7503,
        ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda,
    >,
    __proj: __identity,
) -> bool {
    __Cr_op_ne_T_T_76893::<ElementsKind, __Cr___tree_node_51565<u8, u8>>(
        __find_if_4f9e(__first, __last, __pred, __proj),
        __last,
    )
}

#[inline]
pub unsafe fn __any_of_5f91(
    __first: __tree_const_iterator_u8_7503,
    __last: __tree_const_iterator_u8_7503,
    __pred: *mut __all_of_Lambda<__tree_const_iterator_u8_7503, ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda>,
    __proj: __identity,
) -> bool {
    __Cr_op_ne_T_T_76893::<ElementsKind, __Cr___tree_node_51565<u8, u8>>(
        __find_if_3de4(__first, __last, __pred, __proj),
        __last,
    )
}

#[inline]
pub unsafe fn __any_of_62dc(
    __first: __tree_const_iterator_u8_7503,
    __last: __tree_const_iterator_u8_7503,
    __pred: *mut __all_of_Lambda<
        __tree_const_iterator_u8_7503,
        ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda,
    >,
    __proj: __identity,
) -> bool {
    __Cr_op_ne_T_T_76893::<ElementsKind, __Cr___tree_node_51565<u8, u8>>(
        __find_if_792d(__first, __last, __pred, __proj),
        __last,
    )
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __any_of___wrap_iter_const_PrivateName_ptr<const N: usize>(
    __first: __wrap_iter<*const PrivateName>,
    __last: __wrap_iter<*const PrivateName>,
    __pred: *mut FreePrivateName_Lambda<N>,
    __proj: __identity,
) -> bool {
    !__Cr_op_eq_T_T_1f82b::<PrivateName>(
        __find_if___wrap_iter_const_PrivateName_ptr::<N>(__first, __last, __pred, __proj),
        __last,
    )
}

#[inline]
pub unsafe fn __any_of_5d23(
    __first: __wrap_iter<*const u8>,
    __last: __wrap_iter<*const u8>,
    __pred: *mut GetWindows_Lambda,
    __proj: __identity,
) -> bool {
    !__Cr_op_eq_T_T_1f82b::<u8>(__find_if_67d2(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of___wrap_iter_const_u8_ptr<T: Copy>(
    __first: __wrap_iter<*const u8>,
    __last: __wrap_iter<*const u8>,
    __pred: *mut __all_of_Lambda<__wrap_iter<*const u8>, JSONEncoder_HandleString8_Lambda<T>>,
    __proj: __identity,
) -> bool {
    !__Cr_op_eq_T_T_1f82b::<u8>(__find_if___wrap_iter_const_u8_ptr::<T>(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_1824(
    __first: __wrap_iter<*const u8>,
    __last: __wrap_iter<*const u8>,
    __pred: *mut __all_of_7852_Lambda,
    __proj: __identity,
) -> bool {
    !__Cr_op_eq_T_T_1f82b::<u8>(__find_if_46dc(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_5892(
    __first: __wrap_iter<*const u32>,
    __last: __wrap_iter<*const u32>,
    __pred: *mut __all_of_6fb8_Lambda,
    __proj: __identity,
) -> bool {
    !__Cr_op_eq_T_T_1f82b::<u32>(__find_if_42d3(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_67ea(
    __first: __wrap_iter<*const ContextWorklistPair>,
    __last: __wrap_iter<*const ContextWorklistPair>,
    __pred: *mut __all_of_3e0a_Lambda,
    __proj: *mut __identity,
) -> bool {
    !__Cr_op_eq_T_T_1f82b::<ContextWorklistPair>(__find_if_506a(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_0946(
    __first: __wrap_iter<*const WasmMemory>,
    __last: __wrap_iter<*const WasmMemory>,
    __pred: *mut WasmTrustedInstanceData_New_Lambda,
    __proj: __identity,
) -> bool {
    !__Cr_op_eq_T_T_1f82b::<WasmMemory>(__find_if_6d13(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_b7c9(
    __first: __wrap_iter<*mut SweepingState>,
    __last: __wrap_iter<*mut SweepingState>,
    __pred: *mut Sweeper_SweeperImpl_FinishIfOutOfWork_Lambda,
    __proj: *mut __identity,
) -> bool {
    !__Cr_op_eq_T_T_bc68b::<SweepingState>(__find_if_7ce1(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_5245(
    __first: __wrap_iter<*const *mut FreeList_Entry>,
    __last: __wrap_iter<*const *mut FreeList_Entry>,
    __pred: *mut __all_of_e494_Lambda,
    __proj: __identity,
) -> bool {
    !__Cr_op_eq_T_T_1f82b::<*mut FreeList_Entry>(__find_if_0496(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_dd60(
    __first: __wrap_iter<*mut u8>,
    __last: __wrap_iter<*mut u8>,
    __pred: *mut __all_of_7e2e_Lambda,
    __proj: __identity,
) -> bool {
    !__Cr_op_eq_T_T_bc68b::<u8>(__find_if_b24b(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_u32_ptr_u32_ptr_c448(
    __first: *mut u32,
    __last: *mut u32,
    __pred: *mut __all_of_Lambda<*mut u32, SetupSimd256ImmediateInRegister_Lambda>,
    __proj: __identity,
) -> bool {
    __find_if_u32_ptr_u32_ptr_8771(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_u32_ptr_u32_ptr_92c7(
    __first: *mut u32,
    __last: *mut u32,
    __pred: *mut __all_of_Lambda<*mut u32, InstructionSelector_VisitS256Const_Lambda_1226>,
    __proj: __identity,
) -> bool {
    __find_if_u32_ptr_u32_ptr_fddb(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_u32_ptr_u32_ptr_b868(
    __first: *mut u32,
    __last: *mut u32,
    __pred: *mut __all_of_Lambda<*mut u32, InstructionSelector_VisitS256Const_Lambda_1231>,
    __proj: __identity,
) -> bool {
    __find_if_u32_ptr_u32_ptr_17f0(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_usize_ptr_91a6(
    __first: *mut usize,
    __last: *mut usize,
    __pred: *mut __all_of_Lambda<*mut usize, logical_not_usize>,
    __proj: __identity,
) -> bool {
    __find_if_usize_ptr_8324(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_const_iterator_9f40(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut AnyMapIsHeapNumber_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_0896(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_const_iterator_96db(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut MapInference_AnyOfInstanceTypesUnsafe_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_d2a0(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_const_iterator_a65f(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut MaglevGraphBuilder_TryReduceArrayIteratingBuiltin_Lambda_call_Lambda_call_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_b82a(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_const_iterator_e6c2(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_9693,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_185c(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_const_iterator_93ab(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut maglev_MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_call_Lambda_9772_a28de,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_872c(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_const_iterator_c7d2(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_db01(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_const_iterator_b1be(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut KnownMapsMerger_RequestedMapsAdmitSmis_Lambda<ZoneCompactSet<MapRef>>,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_6e28(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_const_iterator_b641(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, IteratingArrayBuiltinHelper_ctor_Lambda>,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_c1ae(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __Cr___any_of_const_iterator_const_iterator_Lambda_ref___iden_f2407<T: Copy>(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_Lambda<
        ZoneCompactSet_MapRef_const_iterator,
        MaglevReducer_TryReduceMapIteratorCreation_Lambda<T>,
    >,
    __proj: *mut __identity,
) -> bool {
    __Cr___find_if_const_iterator_const_iterator_Lambda_ref___iden_2c231::<T>(__first, __last, __pred, __proj)
        .op_ne(__last)
}

#[inline]
pub unsafe fn __Cr___any_of_const_iterator_const_iterator_Lambda_ref___iden_74723<T: Copy>(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, MaglevReducer_TryFoldTestUndetectable_Lambda<T>>,
    __proj: *mut __identity,
) -> bool {
    __Cr___find_if_const_iterator_const_iterator_Lambda_ref___iden_a1c0d::<T>(__first, __last, __pred, __proj)
        .op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_const_iterator_de83(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, AllOfInstanceTypesUnsafe_Lambda>,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_0e10(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_const_iterator_23c8(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, MapInference_RelyOnMapsHelper_Lambda>,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_4710(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_const_iterator_3bc4(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, MapInference_AllOfInstanceTypesUnsafe_Lambda>,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_0e02(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_const_iterator_4f74(
    __first: Node_Uses_const_iterator,
    __last: Node_Uses_const_iterator,
    __pred: *mut __all_of_Lambda<Node_Uses_const_iterator, all_equal_Uses_Node_ptr_Lambda>,
    __proj: __identity,
) -> bool {
    __find_if_const_iterator_061a(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_RpoNumber_ptr_f011(
    __first: *mut RpoNumber,
    __last: *mut RpoNumber,
    __pred: *mut InstructionSequence_ComputeAssemblyOrder_Lambda,
    __proj: __identity,
) -> bool {
    __find_if_RpoNumber_ptr_1ecc(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_a2ca(
    __first: *mut *mut ValueNode,
    __last: *mut *mut ValueNode,
    __pred: *mut IsSmallFunction_Lambda,
    __proj: identity,
) -> bool {
    __find_if_ffbf(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_CatchCase_ptr<T: Copy, U: Copy>(
    __first: *mut CatchCase,
    __last: *mut CatchCase,
    __pred: *mut WasmFullDecoder_HasCatchAll_Lambda<T, U>,
    __proj: __identity,
) -> bool {
    __find_if_CatchCase_ptr::<T, U>(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn any_of_const_MapRef_ptr_Lambda(
    __first: *const MapRef,
    __last: *const MapRef,
    mut __pred: KnownMapsMerger_RequestedMapsAdmitSmis_Lambda<base_Vector_d161b<MapRef>>,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_const_MapRef_ptr_5008(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn any_of_const_OpIndex_ptr_Lambda(
    __first: *const OpIndex,
    __last: *const OpIndex,
    mut __pred: ValueNeedsWriteBarrier_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_100b(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn any_of_const_ValueType_ptr_Lambda(
    __first: *const ValueType,
    __last: *const ValueType,
    mut __pred: LiftoffCompiler_ReturnImpl_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __any_of_78c0(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn any_of_const_WasmDataSegment_ptr_Lambda(
    __first: *const WasmModuleBuilder_WasmDataSegment,
    __last: *const WasmModuleBuilder_WasmDataSegment,
    mut __pred: WasmModuleBuilder_WriteTo_Lambda_989,
) -> bool {
    let proj = rt::room!(__identity);
    __any_of_b764(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn any_of_b8cf(
    __first: __deque_iterator_SampleInfo_a0b5,
    __last: __deque_iterator_SampleInfo_a0b5,
    mut __pred: CpuProfile_StreamPendingTraceEvents_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __any_of_660b(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn any_of_657e(
    __first: __hash_const_iterator_b415,
    __last: __hash_const_iterator_b415,
    mut __pred: WasmEngine_RemoveIsolate_Lambda_call_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __any_of_7768(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn any_of_ab5a(
    __first: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_e3c2>>,
    __last: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_e3c2>>,
    mut __pred: MarkingWorklists_Local_PopContext_Lambda_228,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_7e1e(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn any_of_64c7(
    __first: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_e3c2>>,
    __last: __hash_map_const_iterator<__hash_const_iterator<*mut __hash_node_e3c2>>,
    mut __pred: MarkingWorklists_Local_PopContext_Lambda_246,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_f982(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn any_of_85ab(
    __first: __tree_const_iterator_9905,
    __last: __tree_const_iterator_9905,
    mut __pred: LoopEffects_WritesContextSlotOffset_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __any_of_0941(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn any_of_b349(
    __first: __wrap_iter<*const WasmMemory>,
    __last: __wrap_iter<*const WasmMemory>,
    mut __pred: WasmTrustedInstanceData_New_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __any_of_0946(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn any_of_a666(
    __first: __wrap_iter<*mut SweepingState>,
    __last: __wrap_iter<*mut SweepingState>,
    mut __pred: Sweeper_SweeperImpl_FinishIfOutOfWork_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_b7c9(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_any_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_35_094e0(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    mut __pred: AnyMapIsHeapNumber_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_const_iterator_9f40(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_any_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_35_80bc1(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut MapInference_AnyOfInstanceTypesUnsafe_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_const_iterator_96db(__first, __last, __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_any_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_35_d5ab4(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    mut __pred: MaglevGraphBuilder_TryReduceArrayIteratingBuiltin_Lambda_call_Lambda_call_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_const_iterator_a65f(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_any_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_35_19eba(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    mut __pred: MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_9693,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_const_iterator_e6c2(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_any_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_35_779ed(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    mut __pred: maglev_MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_call_Lambda_9772_a28de,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_const_iterator_93ab(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_any_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_35_ea0aa(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    mut __pred: KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_const_iterator_c7d2(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_any_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_35_e5dab(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    mut __pred: KnownMapsMerger_RequestedMapsAdmitSmis_Lambda<ZoneCompactSet<MapRef>>,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_const_iterator_b1be(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn any_of<T: Copy, U: Copy>(
    __first: *mut CatchCase,
    __last: *mut CatchCase,
    mut __pred: WasmFullDecoder_HasCatchAll_Lambda<T, U>,
) -> bool {
    let proj = rt::room!(__identity);
    __any_of_CatchCase_ptr::<T, U>(__first, __last, &raw mut __pred, proj)
}
