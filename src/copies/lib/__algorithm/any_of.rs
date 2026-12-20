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

use crate::lib::__functional::identity::{__identity, identity};
use crate::src::compiler::backend::instruction::{InstructionSequence_ComputeAssemblyOrder_Lambda, RpoNumber};
use crate::src::compiler::heap_refs::{AnyMapIsHeapNumber_Lambda, MapRef};
use crate::src::compiler::map_inference::MapInference_AnyOfInstanceTypesUnsafe_Lambda;
use crate::src::compiler::node::Node_Uses_const_iterator;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::memory_optimization_reducer::ValueNeedsWriteBarrier_Lambda;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::GetWindows_Lambda;
use crate::src::copies::lib::__algorithm::all_of::{
    __all_of_0405_Lambda, __all_of_0409_Lambda, __all_of_0b78_Lambda, __all_of_118d_Lambda, __all_of_2680_Lambda,
    __all_of_348a_Lambda, __all_of_3ba2_Lambda, __all_of_3e0a_Lambda, __all_of_4947_Lambda, __all_of_4a0b_Lambda,
    __all_of_58c5_Lambda, __all_of_590e_Lambda, __all_of_6cd4_Lambda, __all_of_6e47_Lambda, __all_of_6fb8_Lambda,
    __all_of_7852_Lambda, __all_of_7bf2_Lambda, __all_of_7e2e_Lambda, __all_of_818a_Lambda, __all_of_8dff_Lambda,
    __all_of_98ab_Lambda, __all_of_b3ae_Lambda, __all_of_c18d_Lambda, __all_of_const_bool_ptr_cca4_Lambda,
    __all_of_const_iterator_0c21_Lambda, __all_of_const_iterator_2549_Lambda, __all_of_const_iterator_45c4_Lambda,
    __all_of_const_iterator_467f_Lambda, __all_of_const_iterator_4895_Lambda, __all_of_const_iterator_5170_Lambda,
    __all_of_const_iterator_5bc8_Lambda, __all_of_const_iterator_afa3_Lambda, __all_of_const_iterator_b186_Lambda,
    __all_of_const_u8_ptr_35f3_Lambda, __all_of_const_u8_ptr_54e0_Lambda, __all_of_const_usize_ptr_c07f_Lambda,
    __all_of_d50d_Lambda, __all_of_e240_Lambda, __all_of_e494_Lambda, __all_of_f0c7_Lambda,
    __all_of_u32_ptr_u32_ptr_1c1a_Lambda, __all_of_u32_ptr_u32_ptr_81b5_Lambda, __all_of_u32_ptr_u32_ptr_8956_Lambda,
    __all_of_usize_ptr_a582_Lambda,
};
use crate::src::copies::lib::__algorithm::find_if::{
    __find_if_00fb, __find_if_0496, __find_if_0ae6, __find_if_0f8b, __find_if_283a, __find_if_2e1f, __find_if_3442,
    __find_if_392e, __find_if_3de4, __find_if_42d3, __find_if_46dc, __find_if_4f9e, __find_if_506a, __find_if_57d6,
    __find_if_611c, __find_if_67d2, __find_if_6bfb, __find_if_6d13, __find_if_6de6, __find_if_7044, __find_if_792d,
    __find_if_7c3d, __find_if_7ce1, __find_if_8bbe, __find_if_9a39, __find_if_9cdf, __find_if_CatchCase_ptr_3d0f,
    __find_if_CatchCase_ptr_679c, __find_if_CatchCase_ptr_9a72, __find_if_CatchCase_ptr_e664,
    __find_if_RpoNumber_ptr_1ecc, __find_if_a2cf, __find_if_a9fb, __find_if_b24b, __find_if_b43d, __find_if_b4bb,
    __find_if_const_MapRef_ptr_26cc, __find_if_const_bool_ptr_e9c9, __find_if_const_iterator_061a,
    __find_if_const_iterator_0896, __find_if_const_iterator_09be, __find_if_const_iterator_0e02,
    __find_if_const_iterator_0e10, __find_if_const_iterator_185c, __find_if_const_iterator_4710,
    __find_if_const_iterator_57cc, __find_if_const_iterator_6e28, __find_if_const_iterator_740b,
    __find_if_const_iterator_872c, __find_if_const_iterator_b82a, __find_if_const_iterator_c1ae,
    __find_if_const_iterator_d2a0, __find_if_const_iterator_db01, __find_if_const_iterator_e38e,
    __find_if_const_u8_ptr_d3e0, __find_if_const_u8_ptr_fdf6, __find_if_const_usize_ptr_4877, __find_if_d26f,
    __find_if_daab, __find_if_de9e, __find_if_dfed, __find_if_e057, __find_if_f015, __find_if_f7e3, __find_if_ffbf,
    __find_if_u32_ptr_u32_ptr_17f0, __find_if_u32_ptr_u32_ptr_8771, __find_if_u32_ptr_u32_ptr_fddb,
    __find_if_usize_ptr_8324,
};
use crate::src::copies::lib::__hash_table::{__hash_const_iterator_b415, op_ne___hash_const_iterator_b415_ref};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_SweepingState_ptr, __wrap_iter_const_ContextWorklistPair_ptr, __wrap_iter_const_Entry_ptr_ptr,
    __wrap_iter_const_WasmMemory_ptr, __wrap_iter_const_u32_ptr, __wrap_iter_const_u8_ptr, __wrap_iter_u8_ptr,
    op_eq___wrap_iter_SweepingState_ptr_ref, op_eq___wrap_iter_const_ContextWorklistPair_ptr_ref,
    op_eq___wrap_iter_const_Entry_ptr_ptr_ref, op_eq___wrap_iter_const_WasmMemory_ptr_ref,
    op_eq___wrap_iter_const_u32_ptr_ref, op_eq___wrap_iter_const_u8_ptr_ref, op_eq___wrap_iter_u8_ptr_ref,
};
use crate::src::copies::lib::__tree::{
    __tree_const_iterator_9905, __tree_const_iterator_ElementsKind_60fc, op_ne___tree_const_iterator_9905_ref,
    op_ne___tree_const_iterator_ElementsKind_60fc_ref,
};
use crate::src::copies::lib::deque::{__deque_iterator_SampleInfo_a0b5, op_eq___deque_iterator_SampleInfo_a0b5_ref};
use crate::src::copies::lib::unordered_map::{__hash_map_const_iterator_7373, op_eq___hash_map_const_iterator_7373_ref};
use crate::src::heap::cppgc_internal::sweeper::Sweeper_SweeperImpl_FinishIfOutOfWork_Lambda;
use crate::src::heap::marking_worklist::{
    MarkingWorklists_Local_PopContext_Lambda_228, MarkingWorklists_Local_PopContext_Lambda_246,
};
use crate::src::maglev::maglev_graph_builder::{
    MaglevGraphBuilder_TryReduceArrayIteratingBuiltin_Lambda_call_Lambda_call_Lambda,
    MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_9693,
    maglev_MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_call_Lambda_9772_a28de,
};
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects_WritesContextSlotOffset_Lambda;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_known_node_aspects::{
    KnownMapsMerger_Vector_const_MapRef_RequestedMapsAdmitSmis_Lambda,
    KnownMapsMerger_ZoneCompactSet_MapRef_RequestedMapsAdmitSmis_Lambda,
    KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680,
};
use crate::src::maglev::maglev_reducer::IsSmallFunction_Lambda;
use crate::src::profiler::profile_generator::CpuProfile_StreamPendingTraceEvents_Lambda;
use crate::src::wasm::baseline::liftoff_compiler::LiftoffCompiler_ReturnImpl_Lambda;
use crate::src::wasm::function_body_decoder_impl::{
    CatchCase, WasmFullDecoder_FullValidationTag_EmptyInterface_HasCatchAll_Lambda,
    WasmFullDecoder_NoValidationTag_6328_HasCatchAll_Lambda,
    WasmFullDecoder_NoValidationTag_LiftoffCompiler_HasCatchAll_Lambda,
    WasmFullDecoder_NoValidationTag_cbac_HasCatchAll_Lambda,
};
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_engine::WasmEngine_RemoveIsolate_Lambda_call_Lambda;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder_WasmDataSegment, WasmModuleBuilder_WriteTo_Lambda_989};
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData_New_Lambda;
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef_const_iterator;

#[inline]
pub unsafe fn __any_of_const_bool_ptr_2f0c(
    __first: *const bool,
    __last: *const bool,
    __pred: *mut __all_of_const_bool_ptr_cca4_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_bool_ptr_e9c9(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_const_u8_ptr_a65d(
    __first: *const u8,
    __last: *const u8,
    __pred: *mut __all_of_const_u8_ptr_35f3_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_u8_ptr_d3e0(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_const_u8_ptr_ae76(
    __first: *const u8,
    __last: *const u8,
    __pred: *mut __all_of_const_u8_ptr_54e0_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_u8_ptr_fdf6(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_const_usize_ptr_83a7(
    __first: *const usize,
    __last: *const usize,
    __pred: *mut __all_of_const_usize_ptr_c07f_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_usize_ptr_4877(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_const_MapRef_ptr_5008(
    __first: *const MapRef,
    __last: *const MapRef,
    __pred: *mut KnownMapsMerger_Vector_const_MapRef_RequestedMapsAdmitSmis_Lambda,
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
    __pred: *mut __all_of_818a_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_dfed(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_288f(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut __all_of_f0c7_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_9cdf(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_e82b(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut __all_of_98ab_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_e057(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_1a60(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut __all_of_6cd4_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_6de6(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_4cc0(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut __all_of_4a0b_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_a9fb(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_d757(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut __all_of_118d_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_0ae6(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_c058(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut __all_of_0b78_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_611c(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_a67b(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut __all_of_c18d_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_a2cf(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_5cca(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut __all_of_6e47_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_daab(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_7175(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut __all_of_2680_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_f015(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_b538(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut __all_of_b3ae_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_8bbe(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_9650(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut __all_of_58c5_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_9a39(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_188e(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut __all_of_348a_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_3442(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_d61e(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut __all_of_3ba2_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_7044(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_78c0(
    __first: *const ValueType,
    __last: *const ValueType,
    __pred: *mut LiftoffCompiler_ReturnImpl_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_d26f(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_4eeb(
    __first: *const ValueType,
    __last: *const ValueType,
    __pred: *mut __all_of_8dff_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_b4bb(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_4051(
    __first: *const ValueType,
    __last: *const ValueType,
    __pred: *mut __all_of_7bf2_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_b43d(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_1e0c(
    __first: *const ValueType,
    __last: *const ValueType,
    __pred: *mut __all_of_0405_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_f7e3(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_b764(
    __first: *const WasmModuleBuilder_WasmDataSegment,
    __last: *const WasmModuleBuilder_WasmDataSegment,
    __pred: *mut WasmModuleBuilder_WriteTo_Lambda_989,
    __proj: *mut __identity,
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
    !op_eq___deque_iterator_SampleInfo_a0b5_ref(__find_if_00fb(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_7768(
    __first: __hash_const_iterator_b415,
    __last: __hash_const_iterator_b415,
    __pred: *mut WasmEngine_RemoveIsolate_Lambda_call_Lambda,
    __proj: __identity,
) -> bool {
    op_ne___hash_const_iterator_b415_ref(__find_if_57d6(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_7e1e(
    __first: __hash_map_const_iterator_7373,
    __last: __hash_map_const_iterator_7373,
    __pred: *mut MarkingWorklists_Local_PopContext_Lambda_228,
    __proj: *mut __identity,
) -> bool {
    !op_eq___hash_map_const_iterator_7373_ref(__find_if_7c3d(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_f982(
    __first: __hash_map_const_iterator_7373,
    __last: __hash_map_const_iterator_7373,
    __pred: *mut MarkingWorklists_Local_PopContext_Lambda_246,
    __proj: *mut __identity,
) -> bool {
    !op_eq___hash_map_const_iterator_7373_ref(__find_if_6bfb(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_0941(
    __first: __tree_const_iterator_9905,
    __last: __tree_const_iterator_9905,
    __pred: *mut LoopEffects_WritesContextSlotOffset_Lambda,
    __proj: __identity,
) -> bool {
    op_ne___tree_const_iterator_9905_ref(__find_if_392e(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_dd1e(
    __first: __tree_const_iterator_ElementsKind_60fc,
    __last: __tree_const_iterator_ElementsKind_60fc,
    __pred: *mut __all_of_4947_Lambda,
    __proj: __identity,
) -> bool {
    op_ne___tree_const_iterator_ElementsKind_60fc_ref(__find_if_4f9e(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_5f91(
    __first: __tree_const_iterator_ElementsKind_60fc,
    __last: __tree_const_iterator_ElementsKind_60fc,
    __pred: *mut __all_of_e240_Lambda,
    __proj: __identity,
) -> bool {
    op_ne___tree_const_iterator_ElementsKind_60fc_ref(__find_if_3de4(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_62dc(
    __first: __tree_const_iterator_ElementsKind_60fc,
    __last: __tree_const_iterator_ElementsKind_60fc,
    __pred: *mut __all_of_0409_Lambda,
    __proj: __identity,
) -> bool {
    op_ne___tree_const_iterator_ElementsKind_60fc_ref(__find_if_792d(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_5d23(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
    __pred: *mut GetWindows_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_const_u8_ptr_ref(__find_if_67d2(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_df36(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
    __pred: *mut __all_of_590e_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_const_u8_ptr_ref(__find_if_de9e(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_1824(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
    __pred: *mut __all_of_7852_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_const_u8_ptr_ref(__find_if_46dc(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_8d29(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
    __pred: *mut __all_of_d50d_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_const_u8_ptr_ref(__find_if_2e1f(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_5892(
    __first: __wrap_iter_const_u32_ptr,
    __last: __wrap_iter_const_u32_ptr,
    __pred: *mut __all_of_6fb8_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_const_u32_ptr_ref(__find_if_42d3(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_67ea(
    __first: __wrap_iter_const_ContextWorklistPair_ptr,
    __last: __wrap_iter_const_ContextWorklistPair_ptr,
    __pred: *mut __all_of_3e0a_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_const_ContextWorklistPair_ptr_ref(__find_if_506a(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_0946(
    __first: __wrap_iter_const_WasmMemory_ptr,
    __last: __wrap_iter_const_WasmMemory_ptr,
    __pred: *mut WasmTrustedInstanceData_New_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_const_WasmMemory_ptr_ref(__find_if_6d13(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_b7c9(
    __first: __wrap_iter_SweepingState_ptr,
    __last: __wrap_iter_SweepingState_ptr,
    __pred: *mut Sweeper_SweeperImpl_FinishIfOutOfWork_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_SweepingState_ptr_ref(__find_if_7ce1(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_5245(
    __first: __wrap_iter_const_Entry_ptr_ptr,
    __last: __wrap_iter_const_Entry_ptr_ptr,
    __pred: *mut __all_of_e494_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_const_Entry_ptr_ptr_ref(__find_if_0496(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_dd60(
    __first: __wrap_iter_u8_ptr,
    __last: __wrap_iter_u8_ptr,
    __pred: *mut __all_of_7e2e_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_u8_ptr_ref(__find_if_b24b(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_u32_ptr_u32_ptr_c448(
    __first: *mut u32,
    __last: *mut u32,
    __pred: *mut __all_of_u32_ptr_u32_ptr_81b5_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_u32_ptr_u32_ptr_8771(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_u32_ptr_u32_ptr_92c7(
    __first: *mut u32,
    __last: *mut u32,
    __pred: *mut __all_of_u32_ptr_u32_ptr_1c1a_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_u32_ptr_u32_ptr_fddb(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_u32_ptr_u32_ptr_b868(
    __first: *mut u32,
    __last: *mut u32,
    __pred: *mut __all_of_u32_ptr_u32_ptr_8956_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_u32_ptr_u32_ptr_17f0(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_usize_ptr_91a6(
    __first: *mut usize,
    __last: *mut usize,
    __pred: *mut __all_of_usize_ptr_a582_Lambda,
    __proj: *mut __identity,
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
    __pred: *mut KnownMapsMerger_ZoneCompactSet_MapRef_RequestedMapsAdmitSmis_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_6e28(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_const_iterator_b641(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_const_iterator_45c4_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_c1ae(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_const_iterator_08b4(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_const_iterator_4895_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_57cc(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_const_iterator_2750(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_const_iterator_5170_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_740b(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_const_iterator_b95c(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_const_iterator_5bc8_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_09be(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_const_iterator_de83(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_const_iterator_afa3_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_0e10(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_const_iterator_23c8(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_const_iterator_467f_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_4710(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_const_iterator_3bc4(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_const_iterator_2549_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_0e02(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_const_iterator_6728(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut __all_of_const_iterator_b186_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_const_iterator_e38e(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_const_iterator_4f74(
    __first: Node_Uses_const_iterator,
    __last: Node_Uses_const_iterator,
    __pred: *mut __all_of_const_iterator_0c21_Lambda,
    __proj: __identity,
) -> bool {
    __find_if_const_iterator_061a(__first, __last, __pred, __proj).op_ne(__last)
}

#[inline]
pub unsafe fn __any_of_RpoNumber_ptr_f011(
    __first: *mut RpoNumber,
    __last: *mut RpoNumber,
    __pred: *mut InstructionSequence_ComputeAssemblyOrder_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_RpoNumber_ptr_1ecc(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_a2ca(
    __first: *mut *mut ValueNode,
    __last: *mut *mut ValueNode,
    __pred: *mut IsSmallFunction_Lambda,
    __proj: *mut identity,
) -> bool {
    __find_if_ffbf(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_CatchCase_ptr_a181(
    __first: *mut CatchCase,
    __last: *mut CatchCase,
    __pred: *mut WasmFullDecoder_NoValidationTag_LiftoffCompiler_HasCatchAll_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_CatchCase_ptr_e664(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_CatchCase_ptr_b817(
    __first: *mut CatchCase,
    __last: *mut CatchCase,
    __pred: *mut WasmFullDecoder_NoValidationTag_cbac_HasCatchAll_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_CatchCase_ptr_679c(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_CatchCase_ptr_4c91(
    __first: *mut CatchCase,
    __last: *mut CatchCase,
    __pred: *mut WasmFullDecoder_FullValidationTag_EmptyInterface_HasCatchAll_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_CatchCase_ptr_3d0f(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_CatchCase_ptr_1b8e(
    __first: *mut CatchCase,
    __last: *mut CatchCase,
    __pred: *mut WasmFullDecoder_NoValidationTag_6328_HasCatchAll_Lambda,
    __proj: *mut __identity,
) -> bool {
    __find_if_CatchCase_ptr_9a72(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn any_of_const_MapRef_ptr_Lambda(
    __first: *const MapRef,
    __last: *const MapRef,
    mut __pred: KnownMapsMerger_Vector_const_MapRef_RequestedMapsAdmitSmis_Lambda,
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
    let mut proj = rt::room!(__identity);
    __any_of_78c0(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn any_of_const_WasmDataSegment_ptr_Lambda(
    __first: *const WasmModuleBuilder_WasmDataSegment,
    __last: *const WasmModuleBuilder_WasmDataSegment,
    mut __pred: WasmModuleBuilder_WriteTo_Lambda_989,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_b764(__first, __last, &raw mut __pred, &raw mut proj)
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
    __first: __hash_map_const_iterator_7373,
    __last: __hash_map_const_iterator_7373,
    mut __pred: MarkingWorklists_Local_PopContext_Lambda_228,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_7e1e(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn any_of_64c7(
    __first: __hash_map_const_iterator_7373,
    __last: __hash_map_const_iterator_7373,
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
    __first: __wrap_iter_const_WasmMemory_ptr,
    __last: __wrap_iter_const_WasmMemory_ptr,
    mut __pred: WasmTrustedInstanceData_New_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_0946(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn any_of_a666(
    __first: __wrap_iter_SweepingState_ptr,
    __last: __wrap_iter_SweepingState_ptr,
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
    mut __pred: KnownMapsMerger_ZoneCompactSet_MapRef_RequestedMapsAdmitSmis_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_const_iterator_b1be(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_any_of_CatchCase_ptr_Lambda_CatchCase_ptr_CatchCase_ptr_Lambda_35_7f412(
    __first: *mut CatchCase,
    __last: *mut CatchCase,
    mut __pred: WasmFullDecoder_NoValidationTag_LiftoffCompiler_HasCatchAll_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_CatchCase_ptr_a181(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_any_of_CatchCase_ptr_Lambda_CatchCase_ptr_CatchCase_ptr_Lambda_35_5bc16(
    __first: *mut CatchCase,
    __last: *mut CatchCase,
    mut __pred: WasmFullDecoder_NoValidationTag_cbac_HasCatchAll_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_CatchCase_ptr_b817(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_any_of_CatchCase_ptr_Lambda_CatchCase_ptr_CatchCase_ptr_Lambda_35_04f77(
    __first: *mut CatchCase,
    __last: *mut CatchCase,
    mut __pred: WasmFullDecoder_FullValidationTag_EmptyInterface_HasCatchAll_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_CatchCase_ptr_4c91(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_any_of_CatchCase_ptr_Lambda_CatchCase_ptr_CatchCase_ptr_Lambda_35_b43fc(
    __first: *mut CatchCase,
    __last: *mut CatchCase,
    mut __pred: WasmFullDecoder_NoValidationTag_6328_HasCatchAll_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_CatchCase_ptr_1b8e(__first, __last, &raw mut __pred, &raw mut proj)
}
