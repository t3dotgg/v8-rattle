// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/all_of.h

use crate::lib::__functional::identity::__identity;
use crate::src::base::container_utils::{
    all_equal_Uses_Node_ptr_Lambda, all_equal_Vector_const_OpIndex_Lambda, all_of_Vector_const_bool_Lambda,
};
use crate::src::compiler::backend::simd_shuffle::SimdSwizzle_AllInRangeOrTopBitSet_Lambda;
use crate::src::compiler::backend::x64::code_generator_x64::SetupSimd256ImmediateInRegister_Lambda;
use crate::src::compiler::backend::x64::instruction_selector_x64::{
    InstructionSelector_VisitS256Const_Lambda_1226, InstructionSelector_VisitS256Const_Lambda_1231,
};
use crate::src::compiler::graph_assembler::{
    ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda,
    ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda,
    ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda,
};
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::js_call_reducer::IteratingArrayBuiltinHelper_ctor_Lambda;
use crate::src::compiler::map_inference::{
    MapInference_AllOfInstanceTypesUnsafe_Lambda, MapInference_RelyOnMapsHelper_Lambda,
};
use crate::src::compiler::node::{Node, Node_Uses_const_iterator};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer_01f6_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_3d27_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_4207_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_421c_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_50fd_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_7662_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_7bc5_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_816a_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_9061_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_a85d_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_d5a1_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_de0b_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_fce5_TryMatchHeapObject_Lambda,
};
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::GetWindows_Lambda;
use crate::src::copies::lib::__algorithm::any_of::{
    __any_of_1824, __any_of_188e, __any_of_1a60, __any_of_1e0c, __any_of_288f, __any_of_4051, __any_of_4cc0,
    __any_of_4eeb, __any_of_5245, __any_of_5892, __any_of_5cca, __any_of_5f91, __any_of_62dc, __any_of_67ea,
    __any_of_7175, __any_of_8d29, __any_of_9650, __any_of_a67b, __any_of_b124, __any_of_b538, __any_of_c058,
    __any_of_const_bool_ptr_2f0c, __any_of_const_iterator_08b4, __any_of_const_iterator_23c8,
    __any_of_const_iterator_2750, __any_of_const_iterator_3bc4, __any_of_const_iterator_4f74,
    __any_of_const_iterator_6728, __any_of_const_iterator_b641, __any_of_const_iterator_b95c,
    __any_of_const_iterator_de83, __any_of_const_u8_ptr_a65d, __any_of_const_u8_ptr_ae76,
    __any_of_const_usize_ptr_83a7, __any_of_d61e, __any_of_d757, __any_of_dd1e, __any_of_dd60, __any_of_df36,
    __any_of_e82b, __any_of_u32_ptr_u32_ptr_92c7, __any_of_u32_ptr_u32_ptr_b868, __any_of_u32_ptr_u32_ptr_c448,
    __any_of_usize_ptr_91a6,
};
use crate::src::copies::lib::__functional::operations::logical_not_usize;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_ContextWorklistPair_ptr, __wrap_iter_const_Entry_ptr_ptr, __wrap_iter_const_u32_ptr,
    __wrap_iter_const_u8_ptr, __wrap_iter_u8_ptr,
};
use crate::src::copies::lib::__tree::__tree_const_iterator_ElementsKind_60fc;
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_0d6cc,
    __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_aa9a2,
    __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_c5b3a,
    __Cr___invoke_Lambda_ref_Entry_ptr_ref_Lambda_ref_Entry_ptr_ref_88_6531c,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_0b0d1,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_0c572,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_4766a,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_6dec7,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_a845b,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_bd752,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_e1e07,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_e4599,
    __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_ca92c,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_13e2b,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_1aa0f,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_220cb,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_2b8cb,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_2c190,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_4db3c,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_653be,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_810de,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_992d1,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_9d72d,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_b742c,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_bf6ef,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_cad6b,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_d56c7,
    __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_1e39c,
    __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_9b78a,
    __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_ee313,
    __Cr___invoke_Lambda_ref_bool_ref_Lambda_ref_bool_ref_88_c8913,
    __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_5a5a6,
    __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_81fba,
    __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_9b0ab,
    __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_aa0b2,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_18b21,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_5213c,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_57d11,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_68c4a,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_9bdf1,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_cf0d0,
    __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_9d11f, __invoke_Lambda_ref_74ec,
    __invoke_logical_not_usize_ref_usize_ref,
};
use crate::src::diagnostics::basic_block_profiler::op_shl_Lambda_286;
use crate::src::heap::cppgc_internal::free_list::{FreeList_Entry, FreeList_IsEmpty_Lambda};
use crate::src::heap::marking_worklist::{ContextWorklistPair, MarkingWorklists_IsEmpty_Lambda};
use crate::src::maglev::maglev_graph_builder::AllOfInstanceTypesUnsafe_Lambda;
use crate::src::maglev::maglev_reducer::{
    MaglevReducer_MaglevGraphBuilder_TryFoldTestUndetectable_Lambda,
    MaglevReducer_MaglevGraphBuilder_TryReduceMapIteratorCreation_Lambda,
    MaglevReducer_MaglevGraphOptimizer_TryFoldTestUndetectable_Lambda,
    MaglevReducer_MaglevGraphOptimizer_TryReduceMapIteratorCreation_Lambda,
};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::utils::sparse_bit_vector::SparseBitVector_Segment_empty_Lambda;
use crate::src::wasm::baseline::liftoff_compiler::{
    LiftoffCompiler_S128Const_Lambda_6114, LiftoffCompiler_S128Const_Lambda_6116,
};
use crate::src::wasm::fuzzing::random_module_generation::{
    BodyGen_GenerateRef_Lambda, BodyGen_new_object_Lambda, GenerateStructNewInitExpr_Lambda,
};
use crate::src::wasm::value_type::ValueType;
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef_const_iterator;
use crate::third_party::inspector_protocol::crdtp::json::{
    JSONEncoder_string_HandleString8_Lambda, JSONEncoder_vector_u8_HandleString8_Lambda,
};

#[inline]
pub unsafe fn __all_of_const_bool_ptr_cca4(
    __first: *const bool,
    __last: *const bool,
    __pred: *mut all_of_Vector_const_bool_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_const_bool_ptr_cca4_Lambda { __pred };
    !__any_of_const_bool_ptr_2f0c(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_const_u8_ptr_35f3(
    __first: *const u8,
    __last: *const u8,
    __pred: *mut LiftoffCompiler_S128Const_Lambda_6114,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_const_u8_ptr_35f3_Lambda { __pred };
    !__any_of_const_u8_ptr_a65d(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_const_u8_ptr_54e0(
    __first: *const u8,
    __last: *const u8,
    __pred: *mut LiftoffCompiler_S128Const_Lambda_6116,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_const_u8_ptr_54e0_Lambda { __pred };
    !__any_of_const_u8_ptr_ae76(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_const_usize_ptr_c07f(
    __first: *const usize,
    __last: *const usize,
    __pred: *mut SparseBitVector_Segment_empty_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_const_usize_ptr_c07f_Lambda { __pred };
    !__any_of_const_usize_ptr_83a7(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_818a(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut all_equal_Vector_const_OpIndex_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_818a_Lambda { __pred };
    !__any_of_b124(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_4a0b(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut MachineOptimizationReducer_9061_TryMatchHeapObject_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_4a0b_Lambda { __pred };
    !__any_of_4cc0(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_b3ae(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut MachineOptimizationReducer_fce5_TryMatchHeapObject_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_b3ae_Lambda { __pred };
    !__any_of_b538(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_f0c7(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut MachineOptimizationReducer_7662_TryMatchHeapObject_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_f0c7_Lambda { __pred };
    !__any_of_288f(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_118d(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut MachineOptimizationReducer_4207_TryMatchHeapObject_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_118d_Lambda { __pred };
    !__any_of_d757(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_c18d(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut MachineOptimizationReducer_7bc5_TryMatchHeapObject_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_c18d_Lambda { __pred };
    !__any_of_a67b(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_0b78(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut MachineOptimizationReducer_421c_TryMatchHeapObject_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_0b78_Lambda { __pred };
    !__any_of_c058(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_2680(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut MachineOptimizationReducer_3d27_TryMatchHeapObject_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_2680_Lambda { __pred };
    !__any_of_7175(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_6cd4(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut MachineOptimizationReducer_01f6_TryMatchHeapObject_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_6cd4_Lambda { __pred };
    !__any_of_1a60(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_3ba2(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut MachineOptimizationReducer_a85d_TryMatchHeapObject_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_3ba2_Lambda { __pred };
    !__any_of_d61e(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_58c5(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut MachineOptimizationReducer_50fd_TryMatchHeapObject_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_58c5_Lambda { __pred };
    !__any_of_9650(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_6e47(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut MachineOptimizationReducer_d5a1_TryMatchHeapObject_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_6e47_Lambda { __pred };
    !__any_of_5cca(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_98ab(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut MachineOptimizationReducer_de0b_TryMatchHeapObject_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_98ab_Lambda { __pred };
    !__any_of_e82b(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_348a(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut MachineOptimizationReducer_816a_TryMatchHeapObject_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_348a_Lambda { __pred };
    !__any_of_188e(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_7bf2(
    __first: *const ValueType,
    __last: *const ValueType,
    __pred: *mut BodyGen_new_object_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_7bf2_Lambda { __pred };
    !__any_of_4051(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_0405(
    __first: *const ValueType,
    __last: *const ValueType,
    __pred: *mut BodyGen_GenerateRef_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_0405_Lambda { __pred };
    !__any_of_1e0c(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_8dff(
    __first: *const ValueType,
    __last: *const ValueType,
    __pred: *mut GenerateStructNewInitExpr_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_8dff_Lambda { __pred };
    !__any_of_4eeb(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_e240(
    __first: __tree_const_iterator_ElementsKind_60fc,
    __last: __tree_const_iterator_ElementsKind_60fc,
    __pred: *mut ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_e240_Lambda { __pred };
    !__any_of_5f91(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_4947(
    __first: __tree_const_iterator_ElementsKind_60fc,
    __last: __tree_const_iterator_ElementsKind_60fc,
    __pred: *mut ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_4947_Lambda { __pred };
    !__any_of_dd1e(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_0409(
    __first: __tree_const_iterator_ElementsKind_60fc,
    __last: __tree_const_iterator_ElementsKind_60fc,
    __pred: *mut ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_0409_Lambda { __pred };
    !__any_of_62dc(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_7852(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
    __pred: *mut GetWindows_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_7852_Lambda { __pred };
    !__any_of_1824(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_d50d(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
    __pred: *mut JSONEncoder_vector_u8_HandleString8_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_d50d_Lambda { __pred };
    !__any_of_8d29(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_590e(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
    __pred: *mut JSONEncoder_string_HandleString8_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_590e_Lambda { __pred };
    !__any_of_df36(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_6fb8(
    __first: __wrap_iter_const_u32_ptr,
    __last: __wrap_iter_const_u32_ptr,
    __pred: *mut op_shl_Lambda_286,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_6fb8_Lambda { __pred };
    !__any_of_5892(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_3e0a(
    __first: __wrap_iter_const_ContextWorklistPair_ptr,
    __last: __wrap_iter_const_ContextWorklistPair_ptr,
    __pred: *mut MarkingWorklists_IsEmpty_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_3e0a_Lambda { __pred };
    !__any_of_67ea(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_e494(
    __first: __wrap_iter_const_Entry_ptr_ptr,
    __last: __wrap_iter_const_Entry_ptr_ptr,
    __pred: *mut FreeList_IsEmpty_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_e494_Lambda { __pred };
    !__any_of_5245(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_7e2e(
    __first: __wrap_iter_u8_ptr,
    __last: __wrap_iter_u8_ptr,
    __pred: *mut SimdSwizzle_AllInRangeOrTopBitSet_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_7e2e_Lambda { __pred };
    !__any_of_dd60(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_u32_ptr_u32_ptr_81b5(
    __first: *mut u32,
    __last: *mut u32,
    __pred: *mut SetupSimd256ImmediateInRegister_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_u32_ptr_u32_ptr_81b5_Lambda { __pred };
    !__any_of_u32_ptr_u32_ptr_c448(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_u32_ptr_u32_ptr_1c1a(
    __first: *mut u32,
    __last: *mut u32,
    __pred: *mut InstructionSelector_VisitS256Const_Lambda_1226,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_u32_ptr_u32_ptr_1c1a_Lambda { __pred };
    !__any_of_u32_ptr_u32_ptr_92c7(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_u32_ptr_u32_ptr_8956(
    __first: *mut u32,
    __last: *mut u32,
    __pred: *mut InstructionSelector_VisitS256Const_Lambda_1231,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_u32_ptr_u32_ptr_8956_Lambda { __pred };
    !__any_of_u32_ptr_u32_ptr_b868(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_usize_ptr_a582(
    __first: *mut usize,
    __last: *mut usize,
    __pred: *mut logical_not_usize,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_usize_ptr_a582_Lambda { __pred };
    !__any_of_usize_ptr_91a6(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_const_iterator_45c4(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut IteratingArrayBuiltinHelper_ctor_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_const_iterator_45c4_Lambda { __pred };
    !__any_of_const_iterator_b641(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_const_iterator_467f(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut MapInference_RelyOnMapsHelper_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_const_iterator_467f_Lambda { __pred };
    !__any_of_const_iterator_23c8(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_const_iterator_2549(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut MapInference_AllOfInstanceTypesUnsafe_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_const_iterator_2549_Lambda { __pred };
    !__any_of_const_iterator_3bc4(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_const_iterator_afa3(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut AllOfInstanceTypesUnsafe_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_const_iterator_afa3_Lambda { __pred };
    !__any_of_const_iterator_de83(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_const_iterator_5bc8(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut MaglevReducer_MaglevGraphBuilder_TryFoldTestUndetectable_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_const_iterator_5bc8_Lambda { __pred };
    !__any_of_const_iterator_b95c(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_const_iterator_5170(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut MaglevReducer_MaglevGraphOptimizer_TryFoldTestUndetectable_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_const_iterator_5170_Lambda { __pred };
    !__any_of_const_iterator_2750(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_const_iterator_b186(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut MaglevReducer_MaglevGraphBuilder_TryReduceMapIteratorCreation_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_const_iterator_b186_Lambda { __pred };
    !__any_of_const_iterator_6728(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_const_iterator_4895(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut MaglevReducer_MaglevGraphOptimizer_TryReduceMapIteratorCreation_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_const_iterator_4895_Lambda { __pred };
    !__any_of_const_iterator_08b4(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_const_iterator_0c21(
    __first: Node_Uses_const_iterator,
    __last: Node_Uses_const_iterator,
    __pred: *mut all_equal_Uses_Node_ptr_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_const_iterator_0c21_Lambda { __pred };
    !__any_of_const_iterator_4f74(__first, __last, &raw mut negated_pred, __proj)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_const_usize_ptr_c07f_Lambda {
    pub __pred: *mut SparseBitVector_Segment_empty_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_const_bool_ptr_cca4_Lambda {
    pub __pred: *mut all_of_Vector_const_bool_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_4a0b_Lambda {
    pub __pred: *mut MachineOptimizationReducer_9061_TryMatchHeapObject_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_b3ae_Lambda {
    pub __pred: *mut MachineOptimizationReducer_fce5_TryMatchHeapObject_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_0405_Lambda {
    pub __pred: *mut BodyGen_GenerateRef_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_const_iterator_afa3_Lambda {
    pub __pred: *mut AllOfInstanceTypesUnsafe_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_e494_Lambda {
    pub __pred: *mut FreeList_IsEmpty_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_const_iterator_45c4_Lambda {
    pub __pred: *mut IteratingArrayBuiltinHelper_ctor_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_f0c7_Lambda {
    pub __pred: *mut MachineOptimizationReducer_7662_TryMatchHeapObject_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_e240_Lambda {
    pub __pred: *mut ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_118d_Lambda {
    pub __pred: *mut MachineOptimizationReducer_4207_TryMatchHeapObject_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_c18d_Lambda {
    pub __pred: *mut MachineOptimizationReducer_7bc5_TryMatchHeapObject_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_0b78_Lambda {
    pub __pred: *mut MachineOptimizationReducer_421c_TryMatchHeapObject_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_7852_Lambda {
    pub __pred: *mut GetWindows_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_7bf2_Lambda {
    pub __pred: *mut BodyGen_new_object_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_2680_Lambda {
    pub __pred: *mut MachineOptimizationReducer_3d27_TryMatchHeapObject_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_d50d_Lambda {
    pub __pred: *mut JSONEncoder_vector_u8_HandleString8_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_const_iterator_5bc8_Lambda {
    pub __pred: *mut MaglevReducer_MaglevGraphBuilder_TryFoldTestUndetectable_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_const_iterator_0c21_Lambda {
    pub __pred: *mut all_equal_Uses_Node_ptr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_8dff_Lambda {
    pub __pred: *mut GenerateStructNewInitExpr_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_590e_Lambda {
    pub __pred: *mut JSONEncoder_string_HandleString8_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_const_iterator_b186_Lambda {
    pub __pred: *mut MaglevReducer_MaglevGraphBuilder_TryReduceMapIteratorCreation_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_const_iterator_467f_Lambda {
    pub __pred: *mut MapInference_RelyOnMapsHelper_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_6fb8_Lambda {
    pub __pred: *mut op_shl_Lambda_286,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_const_u8_ptr_54e0_Lambda {
    pub __pred: *mut LiftoffCompiler_S128Const_Lambda_6116,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_4947_Lambda {
    pub __pred: *mut ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_3e0a_Lambda {
    pub __pred: *mut MarkingWorklists_IsEmpty_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_const_iterator_5170_Lambda {
    pub __pred: *mut MaglevReducer_MaglevGraphOptimizer_TryFoldTestUndetectable_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_u32_ptr_u32_ptr_1c1a_Lambda {
    pub __pred: *mut InstructionSelector_VisitS256Const_Lambda_1226,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_usize_ptr_a582_Lambda {
    pub __pred: *mut logical_not_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_6cd4_Lambda {
    pub __pred: *mut MachineOptimizationReducer_01f6_TryMatchHeapObject_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_0409_Lambda {
    pub __pred: *mut ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_3ba2_Lambda {
    pub __pred: *mut MachineOptimizationReducer_a85d_TryMatchHeapObject_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_58c5_Lambda {
    pub __pred: *mut MachineOptimizationReducer_50fd_TryMatchHeapObject_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_const_iterator_4895_Lambda {
    pub __pred: *mut MaglevReducer_MaglevGraphOptimizer_TryReduceMapIteratorCreation_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_const_iterator_2549_Lambda {
    pub __pred: *mut MapInference_AllOfInstanceTypesUnsafe_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_6e47_Lambda {
    pub __pred: *mut MachineOptimizationReducer_d5a1_TryMatchHeapObject_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_7e2e_Lambda {
    pub __pred: *mut SimdSwizzle_AllInRangeOrTopBitSet_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_const_u8_ptr_35f3_Lambda {
    pub __pred: *mut LiftoffCompiler_S128Const_Lambda_6114,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_98ab_Lambda {
    pub __pred: *mut MachineOptimizationReducer_de0b_TryMatchHeapObject_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_u32_ptr_u32_ptr_81b5_Lambda {
    pub __pred: *mut SetupSimd256ImmediateInRegister_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_348a_Lambda {
    pub __pred: *mut MachineOptimizationReducer_816a_TryMatchHeapObject_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_818a_Lambda {
    pub __pred: *mut all_equal_Vector_const_OpIndex_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_u32_ptr_u32_ptr_8956_Lambda {
    pub __pred: *mut InstructionSelector_VisitS256Const_Lambda_1231,
}

impl __all_of_const_bool_ptr_cca4_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: bool) -> bool {
        !__Cr___invoke_Lambda_ref_bool_ref_Lambda_ref_bool_ref_88_c8913((*this).__pred, __arg)
    }
}

impl __all_of_const_u8_ptr_35f3_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: u8) -> bool {
        !__Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_57d11((*this).__pred, __arg)
    }
}

impl __all_of_const_u8_ptr_54e0_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: u8) -> bool {
        !__Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_9bdf1((*this).__pred, __arg)
    }
}

impl __all_of_const_usize_ptr_c07f_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: usize) -> bool {
        !__Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_9d11f((*this).__pred, __arg)
    }
}

impl __all_of_818a_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: OpIndex) -> bool {
        !__Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_bf6ef((*this).__pred, __arg)
    }
}

impl __all_of_f0c7_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: OpIndex) -> bool {
        !__Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_992d1((*this).__pred, __arg)
    }
}

impl __all_of_98ab_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: OpIndex) -> bool {
        !__Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_2c190((*this).__pred, __arg)
    }
}

impl __all_of_6cd4_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: OpIndex) -> bool {
        !__Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_653be((*this).__pred, __arg)
    }
}

impl __all_of_4a0b_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: OpIndex) -> bool {
        !__Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_b742c((*this).__pred, __arg)
    }
}

impl __all_of_118d_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: OpIndex) -> bool {
        !__Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_2b8cb((*this).__pred, __arg)
    }
}

impl __all_of_0b78_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: OpIndex) -> bool {
        !__Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_1aa0f((*this).__pred, __arg)
    }
}

impl __all_of_c18d_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: OpIndex) -> bool {
        !__Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_810de((*this).__pred, __arg)
    }
}

impl __all_of_6e47_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: OpIndex) -> bool {
        !__Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_9d72d((*this).__pred, __arg)
    }
}

impl __all_of_2680_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: OpIndex) -> bool {
        !__Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_13e2b((*this).__pred, __arg)
    }
}

impl __all_of_b3ae_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: OpIndex) -> bool {
        !__Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_cad6b((*this).__pred, __arg)
    }
}

impl __all_of_58c5_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: OpIndex) -> bool {
        !__Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_220cb((*this).__pred, __arg)
    }
}

impl __all_of_348a_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: OpIndex) -> bool {
        !__Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_d56c7((*this).__pred, __arg)
    }
}

impl __all_of_3ba2_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: OpIndex) -> bool {
        !__Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_4db3c((*this).__pred, __arg)
    }
}

impl __all_of_7bf2_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: ValueType) -> bool {
        !__Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_9b78a((*this).__pred, __arg)
    }
}

impl __all_of_0405_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: ValueType) -> bool {
        !__Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_1e39c((*this).__pred, __arg)
    }
}

impl __all_of_8dff_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: ValueType) -> bool {
        !__Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_ee313((*this).__pred, __arg)
    }
}

impl __all_of_e240_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: ElementsKind) -> bool {
        !__Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_c5b3a((*this).__pred, __arg)
    }
}

impl __all_of_4947_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: ElementsKind) -> bool {
        !__Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_aa9a2((*this).__pred, __arg)
    }
}

impl __all_of_0409_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: ElementsKind) -> bool {
        !__Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_0d6cc((*this).__pred, __arg)
    }
}

impl __all_of_7852_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: u8) -> bool {
        !__Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_5213c((*this).__pred, __arg)
    }
}

impl __all_of_590e_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: u8) -> bool {
        !__Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_cf0d0((*this).__pred, __arg)
    }
}

impl __all_of_d50d_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: u8) -> bool {
        !__Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_18b21((*this).__pred, __arg)
    }
}

impl __all_of_6fb8_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: u32) -> bool {
        !__Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_9b0ab((*this).__pred, __arg)
    }
}

impl __all_of_3e0a_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: ContextWorklistPair) -> bool {
        !__invoke_Lambda_ref_74ec((*this).__pred, __arg)
    }
}

impl __all_of_e494_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: *mut FreeList_Entry) -> bool {
        !__Cr___invoke_Lambda_ref_Entry_ptr_ref_Lambda_ref_Entry_ptr_ref_88_6531c((*this).__pred, __arg)
    }
}

impl __all_of_7e2e_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: u8) -> bool {
        !__Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_68c4a((*this).__pred, __arg)
    }
}

impl __all_of_u32_ptr_u32_ptr_81b5_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: u32) -> bool {
        !__Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_aa0b2((*this).__pred, __arg)
    }
}

impl __all_of_u32_ptr_u32_ptr_1c1a_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: u32) -> bool {
        !__Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_81fba((*this).__pred, __arg)
    }
}

impl __all_of_u32_ptr_u32_ptr_8956_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: u32) -> bool {
        !__Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_5a5a6((*this).__pred, __arg)
    }
}

impl __all_of_usize_ptr_a582_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: usize) -> bool {
        !__invoke_logical_not_usize_ref_usize_ref(*(*this).__pred, __arg)
    }
}

impl __all_of_const_iterator_45c4_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: MapRef) -> bool {
        !__Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_0c572((*this).__pred, __arg)
    }
}

impl __all_of_const_iterator_467f_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: MapRef) -> bool {
        !__Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_e1e07((*this).__pred, __arg)
    }
}

impl __all_of_const_iterator_2549_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: MapRef) -> bool {
        !__Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_a845b((*this).__pred, __arg)
    }
}

impl __all_of_const_iterator_afa3_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: MapRef) -> bool {
        !__Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_e4599((*this).__pred, __arg)
    }
}

impl __all_of_const_iterator_5170_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: MapRef) -> bool {
        !__Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_4766a((*this).__pred, __arg)
    }
}

impl __all_of_const_iterator_5bc8_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: MapRef) -> bool {
        !__Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_0b0d1((*this).__pred, __arg)
    }
}

impl __all_of_const_iterator_4895_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: MapRef) -> bool {
        !__Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_6dec7((*this).__pred, __arg)
    }
}

impl __all_of_const_iterator_b186_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: MapRef) -> bool {
        !__Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_bd752((*this).__pred, __arg)
    }
}

impl __all_of_const_iterator_0c21_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __arg: *mut Node) -> bool {
        !__Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_ca92c((*this).__pred, __arg)
    }
}

#[inline]
pub unsafe fn all_of_const_bool_ptr_Lambda(
    __first: *const bool,
    __last: *const bool,
    mut __pred: all_of_Vector_const_bool_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_const_bool_ptr_cca4(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_u8_ptr_Lambda_u8_ptr_u8_ptr_Lambda_39_8b87c(
    __first: *const u8,
    __last: *const u8,
    mut __pred: LiftoffCompiler_S128Const_Lambda_6114,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_const_u8_ptr_35f3(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_u8_ptr_Lambda_u8_ptr_u8_ptr_Lambda_39_5c460(
    __first: *const u8,
    __last: *const u8,
    mut __pred: LiftoffCompiler_S128Const_Lambda_6116,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_const_u8_ptr_54e0(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn all_of_const_usize_ptr_Lambda(
    __first: *const usize,
    __last: *const usize,
    mut __pred: SparseBitVector_Segment_empty_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_const_usize_ptr_c07f(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_44c73(
    __first: *const OpIndex,
    __last: *const OpIndex,
    mut __pred: all_equal_Vector_const_OpIndex_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_818a(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_f318b(
    __first: *const OpIndex,
    __last: *const OpIndex,
    mut __pred: MachineOptimizationReducer_9061_TryMatchHeapObject_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_4a0b(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_6927d(
    __first: *const OpIndex,
    __last: *const OpIndex,
    mut __pred: MachineOptimizationReducer_fce5_TryMatchHeapObject_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_b3ae(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_42563(
    __first: *const OpIndex,
    __last: *const OpIndex,
    mut __pred: MachineOptimizationReducer_7662_TryMatchHeapObject_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_f0c7(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_e6a8a(
    __first: *const OpIndex,
    __last: *const OpIndex,
    mut __pred: MachineOptimizationReducer_4207_TryMatchHeapObject_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_118d(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_cd993(
    __first: *const OpIndex,
    __last: *const OpIndex,
    mut __pred: MachineOptimizationReducer_7bc5_TryMatchHeapObject_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_c18d(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_b9e8f(
    __first: *const OpIndex,
    __last: *const OpIndex,
    mut __pred: MachineOptimizationReducer_421c_TryMatchHeapObject_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_0b78(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_94703(
    __first: *const OpIndex,
    __last: *const OpIndex,
    mut __pred: MachineOptimizationReducer_3d27_TryMatchHeapObject_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_2680(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_932e2(
    __first: *const OpIndex,
    __last: *const OpIndex,
    mut __pred: MachineOptimizationReducer_01f6_TryMatchHeapObject_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_6cd4(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_5460c(
    __first: *const OpIndex,
    __last: *const OpIndex,
    mut __pred: MachineOptimizationReducer_a85d_TryMatchHeapObject_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_3ba2(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_4918a(
    __first: *const OpIndex,
    __last: *const OpIndex,
    mut __pred: MachineOptimizationReducer_50fd_TryMatchHeapObject_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_58c5(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_5a844(
    __first: *const OpIndex,
    __last: *const OpIndex,
    mut __pred: MachineOptimizationReducer_d5a1_TryMatchHeapObject_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_6e47(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_9a845(
    __first: *const OpIndex,
    __last: *const OpIndex,
    mut __pred: MachineOptimizationReducer_de0b_TryMatchHeapObject_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_98ab(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_9e81f(
    __first: *const OpIndex,
    __last: *const OpIndex,
    mut __pred: MachineOptimizationReducer_816a_TryMatchHeapObject_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_348a(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_ValueType_ptr_Lambda_ValueType_ptr_ValueType_ptr_Lambda_39_86c37(
    __first: *const ValueType,
    __last: *const ValueType,
    mut __pred: BodyGen_new_object_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_7bf2(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_ValueType_ptr_Lambda_ValueType_ptr_ValueType_ptr_Lambda_39_8a29c(
    __first: *const ValueType,
    __last: *const ValueType,
    mut __pred: BodyGen_GenerateRef_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_0405(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_ValueType_ptr_Lambda_ValueType_ptr_ValueType_ptr_Lambda_39_d7e9c(
    __first: *const ValueType,
    __last: *const ValueType,
    mut __pred: GenerateStructNewInitExpr_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_8dff(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn all_of_7137(
    __first: __tree_const_iterator_ElementsKind_60fc,
    __last: __tree_const_iterator_ElementsKind_60fc,
    mut __pred: ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_e240(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn all_of_14db(
    __first: __tree_const_iterator_ElementsKind_60fc,
    __last: __tree_const_iterator_ElementsKind_60fc,
    mut __pred: ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_4947(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn all_of_0b1f(
    __first: __tree_const_iterator_ElementsKind_60fc,
    __last: __tree_const_iterator_ElementsKind_60fc,
    mut __pred: ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_0409(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn __Cr_all_of___wrap_iter_const_u8_ptr_Lambda___wrap_iter_const_u8_ptr___wrap_iter_const_u8_p_f3aed(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
    mut __pred: GetWindows_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_7852(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of___wrap_iter_const_u8_ptr_Lambda___wrap_iter_const_u8_ptr___wrap_iter_const_u8_p_14aab(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
    mut __pred: JSONEncoder_vector_u8_HandleString8_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_d50d(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of___wrap_iter_const_u8_ptr_Lambda___wrap_iter_const_u8_ptr___wrap_iter_const_u8_p_a4d3c(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
    mut __pred: JSONEncoder_string_HandleString8_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_590e(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn all_of___wrap_iter_const_u32_ptr_Lambda(
    __first: __wrap_iter_const_u32_ptr,
    __last: __wrap_iter_const_u32_ptr,
    mut __pred: op_shl_Lambda_286,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_6fb8(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn all_of_8230(
    __first: __wrap_iter_const_ContextWorklistPair_ptr,
    __last: __wrap_iter_const_ContextWorklistPair_ptr,
    mut __pred: MarkingWorklists_IsEmpty_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_3e0a(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn all_of_3fb6(
    __first: __wrap_iter_const_Entry_ptr_ptr,
    __last: __wrap_iter_const_Entry_ptr_ptr,
    mut __pred: FreeList_IsEmpty_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_e494(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn all_of___wrap_iter_u8_ptr_Lambda(
    __first: __wrap_iter_u8_ptr,
    __last: __wrap_iter_u8_ptr,
    mut __pred: SimdSwizzle_AllInRangeOrTopBitSet_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_7e2e(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_u32_ptr_Lambda_u32_ptr_u32_ptr_Lambda_39_ab50b(
    __first: *mut u32,
    __last: *mut u32,
    mut __pred: SetupSimd256ImmediateInRegister_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_u32_ptr_u32_ptr_81b5(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_u32_ptr_Lambda_u32_ptr_u32_ptr_Lambda_39_c654e(
    __first: *mut u32,
    __last: *mut u32,
    mut __pred: InstructionSelector_VisitS256Const_Lambda_1226,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_u32_ptr_u32_ptr_1c1a(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_u32_ptr_Lambda_u32_ptr_u32_ptr_Lambda_39_e43a5(
    __first: *mut u32,
    __last: *mut u32,
    mut __pred: InstructionSelector_VisitS256Const_Lambda_1231,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_u32_ptr_u32_ptr_8956(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn all_of_usize_ptr_logical_not_usize(
    __first: *mut usize,
    __last: *mut usize,
    mut __pred: logical_not_usize,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_usize_ptr_a582(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_b8c58(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    mut __pred: IteratingArrayBuiltinHelper_ctor_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_const_iterator_45c4(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_0afc8(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    mut __pred: MapInference_RelyOnMapsHelper_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_const_iterator_467f(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_f6a61(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut MapInference_AllOfInstanceTypesUnsafe_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_const_iterator_2549(__first, __last, __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_8f81f(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut AllOfInstanceTypesUnsafe_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_const_iterator_afa3(__first, __last, __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_8c1fa(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    mut __pred: MaglevReducer_MaglevGraphBuilder_TryFoldTestUndetectable_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_const_iterator_5bc8(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_dbc9f(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    mut __pred: MaglevReducer_MaglevGraphOptimizer_TryFoldTestUndetectable_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_const_iterator_5170(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_1140c(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    mut __pred: MaglevReducer_MaglevGraphBuilder_TryReduceMapIteratorCreation_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_const_iterator_b186(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_03fa5(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    mut __pred: MaglevReducer_MaglevGraphOptimizer_TryReduceMapIteratorCreation_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_const_iterator_4895(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_3d9f0(
    __first: Node_Uses_const_iterator,
    __last: Node_Uses_const_iterator,
    mut __pred: all_equal_Uses_Node_ptr_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_const_iterator_0c21(__first, __last, &raw mut __pred, proj)
}
