//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/lower_bound.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::half_positive::__half_positive;
use crate::lib::__algorithm::iterator_operations::{_IterOps__ClassicAlgPolicy, _IterOps__RangeAlgPolicy};
use crate::lib::__algorithm::ranges_upper_bound::__upper_bound_call_7e34_Lambda;
use crate::lib::__functional::identity::__identity;
use crate::lib::__functional::operations::__Cr_less_8c751;
use crate::lib::__functional::ranges_operations::less;
use crate::lib::__iterator::wrap_iter::{
    __wrap_iter, __wrap_iter_const_pair_i32_i32_ptr, __wrap_iter_const_pair_u32_u32_ptr,
};
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3};
use crate::lib::__ranges::iota_view::iota_view_i32_i32___iterator;
use crate::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_T_span_const_u8_ref_88_2b78b, __Cr___invoke_Lambda_ref_T_span_const_u8_ref_88_d7d37,
    __Cr___invoke_T_T_T_88_f8a93, __Cr___invoke___less_ref_T_T_88_18c77, __Cr___invoke___less_ref_T_T_88_cdedf,
    __Cr___invoke_fn_ref_T_T_88_e6805, __invoke_Lambda_ref_CaseInfo_ref_CaseInfo_ref_88,
    __invoke_Lambda_ref_Case_ref_Case_ref_88, __invoke_Lambda_ref_WasmExport_ref_WasmExport_ref_88,
    __invoke_Lambda_ref_pair_i32_Node_ptr_ref_pair_i32_Node_, __invoke_Lambda_ref_pair_u32_u32_ref_pair_u32_i32_ref_88,
    __invoke_LiveRangeOrdering_ref, __invoke___identity_ref, __invoke___less_ref_i32_ref_i32_ref_88, __invoke_less_ref,
};
use crate::lib::__utility::pair::pair;
use crate::lib::span::__Cr_span_af3c9;
use crate::src::codegen::handler_table::HandlerTable_LookupReturn_Iterator_;
use crate::src::compiler::backend::instruction_selector_impl::{CaseInfo, SwitchInfo_CasesSortedByValue_Lambda};
use crate::src::compiler::backend::register_allocator::{
    AreUseIntervalsIntersectingVector_Lambda, LifetimePosition, LiveRange, LiveRangeOrdering,
    LiveRange_FirstSearchIntervalForPosition_Lambda, LiveRange_NextUsePosition_Lambda, LiveRange_SplitAt_Lambda_433,
    LiveRange_SplitAt_Lambda_439, TopLevelLiveRange, TopLevelLiveRange_GetChildCovers_Lambda, UseInterval, UsePosition,
};
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_a1d31,
    __Cr___invoke_member_ref_LoopInfo_ref_member_ref_LoopInfo_ref_88_f8066, __invoke_2c67, __invoke_Lambda_ref_1285,
    __invoke_Lambda_ref_1e31, __invoke_Lambda_ref_6b02, __invoke_Lambda_ref_6d3a, __invoke_Lambda_ref_87e9,
    __invoke_Lambda_ref_8d13, __invoke_Lambda_ref_Flag_ref_void_ptr_ref, __invoke_Lambda_ref_Value_ref_i32_ref,
    __invoke_Lambda_ref_c457, __invoke_Lambda_ref_e0bb, __invoke_Lambda_ref_e93e, __invoke_Lambda_ref_i32_i32_ref,
    __invoke_Lambda_ref_u32_ref_usize_ref, __invoke___less_ref_11fc, __invoke___less_ref_62cb, __invoke_bac8,
    __invoke_less_ref_u32_u32_ref,
};
use crate::src::flags::flags::FindFlagByPointer_Lambda;
use crate::src::flags::flags_impl::Flag;
use crate::src::maglev::maglev_ir::Node;
use crate::src::maglev::maglev_reducer::MaglevReducer_FlushNodesToBlock_Lambda;
use crate::src::objects::transitions::TransitionArray_BinarySearchName_Lambda;
use crate::src::profiler::profile_generator::SourcePositionTable_SourcePositionTuple;
use crate::src::regexp::regexp_ast::Tree;
use crate::src::regexp::regexp_compiler_tonode::Disjunction_SortConsecutiveAtoms_Lambda;
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::wasm::function_body_decoder_impl::WasmDecoder_ctor_Lambda;
use crate::src::wasm::module_decoder_impl::ModuleDecoderImpl_DecodeExportSection_Lambda;
use crate::src::wasm::wasm_debug::{
    DebugSideTable_Entry, DebugSideTable_EntryPositionLess, DebugSideTable_Entry_FindChangedValue_Lambda,
    DebugSideTable_Entry_Value,
};
use crate::src::wasm::wasm_module::WasmExport;
use crate::src::wasm::wasm_serialization::ExternalReferenceList_tag_from_address_Lambda;
use crate::src::zone::zone_list::{ZoneList_StableSort_Lambda, ZoneList_Tree_ptr_StableSort_fn_Lambda};
use crate::third_party::inspector_protocol::crdtp::dispatch::FirstLessThan;
use crate::third_party::inspector_protocol::crdtp::find_by_first::{FindByFirst_Lambda_34, FindByFirst_Lambda_50};
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    DeserializerDescriptor_DeserializeField_Lambda, DeserializerDescriptor_Field,
};

#[inline]
pub unsafe fn __lower_bound_bisecting_bb07(
    mut __first: HandlerTable_LookupReturn_Iterator_,
    __value: *const i32,
    mut __len: isize,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> HandlerTable_LookupReturn_Iterator_ {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_Iterator__isize(&raw mut m, l2);
        let mut t_6 = m.op_deref();
        let p_4 = __invoke___identity_ref::<*mut i32>(*__proj, &raw mut t_6);
        if __invoke___less_ref_i32_ref_i32_ref_88(*__comp, *p_4, *__value) {
            __first = *HandlerTable_LookupReturn_Iterator_::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_0d43(
    mut __first: *const i32,
    __value: *const i32,
    mut __len: isize,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> *const i32 {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_febb1::<i32>(&raw mut m, l2);
        if __invoke___less_ref_i32_ref_i32_ref_88(*__comp, *__invoke___identity_ref::<*const i32>(*__proj, m), *__value)
        {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_35a1(
    mut __first: *const u32,
    __value: *const usize,
    mut __len: isize,
    __comp: *mut ExternalReferenceList_tag_from_address_Lambda,
    __proj: *mut __identity,
) -> *const u32 {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_febb1::<u32>(&raw mut m, l2);
        if __invoke_Lambda_ref_u32_ref_usize_ref(__comp, *__invoke___identity_ref::<*const u32>(*__proj, m), *__value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_6bf2(
    mut __first: *const UseInterval,
    __value: *const LifetimePosition,
    mut __len: isize,
    __comp: *mut AreUseIntervalsIntersectingVector_Lambda,
    __proj: *mut __identity,
) -> *const UseInterval {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_febb1::<UseInterval>(&raw mut m, l2);
        if __invoke_Lambda_ref_1e31(__comp, *__invoke___identity_ref::<*const UseInterval>(*__proj, m), *__value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_0ad9(
    mut __first: *const TrappingInstructionData,
    __value: *const TrappingInstructionData,
    mut __len: isize,
    __comp: *mut Option<unsafe fn(*const TrappingInstructionData, *const TrappingInstructionData) -> bool>,
    __proj: *mut __identity,
) -> *const TrappingInstructionData {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_febb1::<TrappingInstructionData>(&raw mut m, l2);
        if __Cr___invoke_fn_ref_T_T_88_e6805::<*const TrappingInstructionData, *const TrappingInstructionData, bool>(
            *__comp,
            __invoke___identity_ref::<*const TrappingInstructionData>(*__proj, m),
            __value,
        ) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_f071(
    mut __first: *const DeserializerDescriptor_Field,
    __value: *const __Cr_span_af3c9<i8, *const i8>,
    mut __len: isize,
    __comp: *mut DeserializerDescriptor_DeserializeField_Lambda,
    __proj: *mut __identity,
) -> *const DeserializerDescriptor_Field {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_febb1::<DeserializerDescriptor_Field>(&raw mut m, l2);
        if __invoke_Lambda_ref_8d13(
            __comp,
            __invoke___identity_ref::<*const DeserializerDescriptor_Field>(*__proj, m),
            *__value,
        ) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __Cr___lower_bound_bisecting_T_T_isize___less_ref___identity_ref_30_aec21<T: Copy>(
    mut __first: *mut *mut T,
    __value: *const *const T,
    mut __len: isize,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> *mut *mut T {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<*mut T>(&raw mut m, l2);
        if __Cr___invoke___less_ref_T_T_88_cdedf::<T>(
            *__comp,
            *__invoke___identity_ref::<*mut *mut T>(*__proj, m),
            *__value,
        ) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __Cr___lower_bound_bisecting_T_T_isize___less_ref___identity_ref_30_16f29<T: Copy>(
    mut __first: *mut *mut T,
    __value: *const *mut T,
    mut __len: isize,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> *mut *mut T {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<*mut T>(&raw mut m, l2);
        if __Cr___invoke___less_ref_T_T_88_18c77::<T>(
            *__comp,
            *__invoke___identity_ref::<*mut *mut T>(*__proj, m),
            *__value,
        ) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_c14f(
    mut __first: __wrap_iter<*const i32>,
    __value: *const i32,
    mut __len: isize,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> __wrap_iter<*const i32> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_f96ff::<i32>(&raw mut m, l2);
        if __invoke___less_ref_i32_ref_i32_ref_88(
            *__comp,
            *__invoke___identity_ref::<*const i32>(*__proj, m.op_deref()),
            *__value,
        ) {
            __first = *__wrap_iter::<*const i32>::__Cr_op_inc_9f5ff(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_cb39(
    mut __first: __wrap_iter_const_pair_i32_i32_ptr,
    __value: *const pair<i32, i32>,
    mut __len: isize,
    __comp: *mut Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>,
    __proj: *mut __identity,
) -> __wrap_iter_const_pair_i32_i32_ptr {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_f96ff::<pair<i32, i32>>(&raw mut m, l2);
        if __Cr___invoke_fn_ref_T_T_88_e6805::<*const pair<i32, i32>, *const pair<i32, i32>, bool>(
            *__comp,
            __invoke___identity_ref::<*const pair<i32, i32>>(*__proj, m.op_deref()),
            __value,
        ) {
            __first = *__wrap_iter_const_pair_i32_i32_ptr::__Cr_op_inc_9f5ff(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __Cr___lower_bound_bisecting_T_span_const_u8_ref_isize_Lambda_ref___identity_f2a1d<T: Copy>(
    mut __first: __wrap_iter<*const pair<__Cr_span_af3c9<u8, *const u8>, T>>,
    __value: *const __Cr_span_af3c9<u8, *const u8>,
    mut __len: isize,
    __comp: *mut FindByFirst_Lambda_34<T>,
    __proj: *mut __identity,
) -> __wrap_iter<*const pair<__Cr_span_af3c9<u8, *const u8>, T>> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_f96ff::<pair<__Cr_span_af3c9<u8, *const u8>, T>>(
            &raw mut m, l2,
        );
        if __Cr___invoke_Lambda_ref_T_span_const_u8_ref_88_2b78b::<T>(
            __comp,
            __invoke___identity_ref::<*const pair<__Cr_span_af3c9<u8, *const u8>, T>>(*__proj, m.op_deref()),
            *__value,
        ) {
            __first = *__wrap_iter::<*const pair<__Cr_span_af3c9<u8, *const u8>, T>>::__Cr_op_inc_9f5ff(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __Cr___lower_bound_bisecting_T_span_const_u8_ref_isize_Lambda_ref___identity_d08a3<T: Copy>(
    mut __first: __wrap_iter<
        *const pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >,
    __value: *const __Cr_span_af3c9<u8, *const u8>,
    mut __len: isize,
    __comp: *mut FindByFirst_Lambda_50<T>,
    __proj: *mut __identity,
) -> __wrap_iter<*const pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_f96ff::<
            pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >(&raw mut m, l2);
        if __Cr___invoke_Lambda_ref_T_span_const_u8_ref_88_d7d37::<T>(
            __comp,
            __invoke___identity_ref::<
                *const pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >(*__proj, m.op_deref()),
            *__value,
        ) {
            __first = *__wrap_iter::<
                *const pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >::__Cr_op_inc_9f5ff(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting___wrap_iter_const_pair_u32_u32_ptr<T: Copy, const N: u32>(
    mut __first: __wrap_iter_const_pair_u32_u32_ptr,
    __value: *const pair<u32, i32>,
    mut __len: isize,
    __comp: *mut WasmDecoder_ctor_Lambda<T, N>,
    __proj: *mut __identity,
) -> __wrap_iter_const_pair_u32_u32_ptr {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_f96ff::<pair<u32, u32>>(&raw mut m, l2);
        if __invoke_Lambda_ref_pair_u32_u32_ref_pair_u32_i32_ref_88::<T, N>(
            __comp,
            *__invoke___identity_ref::<*const pair<u32, u32>>(*__proj, m.op_deref()),
            *__value,
        ) {
            __first = *__wrap_iter_const_pair_u32_u32_ptr::__Cr_op_inc_9f5ff(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_7f2f(
    mut __first: __wrap_iter<*const SourcePositionTable_SourcePositionTuple>,
    __value: *const SourcePositionTable_SourcePositionTuple,
    mut __len: isize,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> __wrap_iter<*const SourcePositionTable_SourcePositionTuple> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_f96ff::<SourcePositionTable_SourcePositionTuple>(
            &raw mut m, l2,
        );
        if __invoke___less_ref_11fc(
            *__comp,
            *__invoke___identity_ref::<*const SourcePositionTable_SourcePositionTuple>(*__proj, m.op_deref()),
            *__value,
        ) {
            __first = *__wrap_iter::<*const SourcePositionTable_SourcePositionTuple>::__Cr_op_inc_9f5ff(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_4e63(
    mut __first: __wrap_iter<*const DebugSideTable_Entry>,
    __value: *const DebugSideTable_Entry,
    mut __len: isize,
    __comp: *mut DebugSideTable_EntryPositionLess,
    __proj: *mut __identity,
) -> __wrap_iter<*const DebugSideTable_Entry> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_f96ff::<DebugSideTable_Entry>(&raw mut m, l2);
        if __invoke_bac8(
            *__comp,
            __invoke___identity_ref::<*const DebugSideTable_Entry>(*__proj, m.op_deref()),
            __value,
        ) {
            __first = *__wrap_iter::<*const DebugSideTable_Entry>::__Cr_op_inc_9f5ff(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_c9af(
    mut __first: __wrap_iter<*const DebugSideTable_Entry_Value>,
    __value: *const i32,
    mut __len: isize,
    __comp: *mut DebugSideTable_Entry_FindChangedValue_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*const DebugSideTable_Entry_Value> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_f96ff::<DebugSideTable_Entry_Value>(&raw mut m, l2);
        if __invoke_Lambda_ref_Value_ref_i32_ref(
            __comp,
            __invoke___identity_ref::<*const DebugSideTable_Entry_Value>(*__proj, m.op_deref()),
            *__value,
        ) {
            __first = *__wrap_iter::<*const DebugSideTable_Entry_Value>::__Cr_op_inc_9f5ff(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_a2c9(
    mut __first: __wrap_iter<*mut i32>,
    __value: *const i32,
    mut __len: isize,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> __wrap_iter<*mut i32> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<i32>(&raw mut m, l2);
        if __invoke___less_ref_i32_ref_i32_ref_88(
            *__comp,
            *__invoke___identity_ref::<*mut i32>(*__proj, m.op_deref()),
            *__value,
        ) {
            __first = *__wrap_iter::<*mut i32>::__Cr_op_inc_0be8d(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting<T: Copy>(
    mut __first: __wrap_iter<*mut pair<__Cr_span_af3c9<u8, *const u8>, T>>,
    __value: *const pair<__Cr_span_af3c9<u8, *const u8>, T>,
    mut __len: isize,
    __comp: *mut FirstLessThan<T>,
    __proj: *mut __identity,
) -> __wrap_iter<*mut pair<__Cr_span_af3c9<u8, *const u8>, T>> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<pair<__Cr_span_af3c9<u8, *const u8>, T>>(
            &raw mut m, l2,
        );
        if __Cr___invoke_T_T_T_88_f8a93::<T>(
            __comp,
            __invoke___identity_ref::<*mut pair<__Cr_span_af3c9<u8, *const u8>, T>>(*__proj, m.op_deref()),
            __value,
        ) {
            __first = *__wrap_iter::<*mut pair<__Cr_span_af3c9<u8, *const u8>, T>>::__Cr_op_inc_0be8d(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_d79b(
    mut __first: __wrap_iter<*mut CaseInfo>,
    __value: *const CaseInfo,
    mut __len: isize,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut CaseInfo> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<CaseInfo>(&raw mut m, l2);
        if __invoke_Lambda_ref_CaseInfo_ref_CaseInfo_ref_88(
            __comp,
            *__invoke___identity_ref::<*mut CaseInfo>(*__proj, m.op_deref()),
            *__value,
        ) {
            __first = *__wrap_iter::<*mut CaseInfo>::__Cr_op_inc_0be8d(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_6335(
    mut __first: __wrap_iter<*mut WasmExport>,
    __value: *const WasmExport,
    mut __len: isize,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut WasmExport> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<WasmExport>(&raw mut m, l2);
        if __invoke_Lambda_ref_WasmExport_ref_WasmExport_ref_88(
            __comp,
            *__invoke___identity_ref::<*mut WasmExport>(*__proj, m.op_deref()),
            *__value,
        ) {
            __first = *__wrap_iter::<*mut WasmExport>::__Cr_op_inc_0be8d(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_pair_i32_Node_ptr_ptr<T: Copy>(
    mut __first: *mut pair<i32, *mut Node>,
    __value: *const pair<i32, *mut Node>,
    mut __len: isize,
    __comp: *mut MaglevReducer_FlushNodesToBlock_Lambda<T>,
    __proj: *mut __identity,
) -> *mut pair<i32, *mut Node> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<pair<i32, *mut Node>>(&raw mut m, l2);
        if __invoke_Lambda_ref_pair_i32_Node_ptr_ref_pair_i32_Node_::<T>(
            __comp,
            *__invoke___identity_ref::<*mut pair<i32, *mut Node>>(*__proj, m),
            *__value,
        ) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_e527(
    mut __first: *mut Flag,
    __value: *const *const rt::c_void,
    mut __len: isize,
    __comp: *mut FindFlagByPointer_Lambda,
    __proj: *mut __identity,
) -> *mut Flag {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<Flag>(&raw mut m, l2);
        if __invoke_Lambda_ref_Flag_ref_void_ptr_ref(__comp, __invoke___identity_ref::<*mut Flag>(*__proj, m), *__value)
        {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_576d(
    mut __first: *mut *mut LiveRange,
    __value: *const LifetimePosition,
    mut __len: isize,
    __comp: *mut TopLevelLiveRange_GetChildCovers_Lambda,
    __proj: *mut __identity,
) -> *mut *mut LiveRange {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<*mut LiveRange>(&raw mut m, l2);
        if __invoke_Lambda_ref_e0bb(__comp, *__invoke___identity_ref::<*mut *mut LiveRange>(*__proj, m), *__value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_18bc(
    mut __first: *mut *mut LiveRange,
    __value: *const *mut LiveRange,
    mut __len: isize,
    __comp: *mut LiveRangeOrdering,
    __proj: *mut __identity,
) -> *mut *mut LiveRange {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<*mut LiveRange>(&raw mut m, l2);
        if __invoke_LiveRangeOrdering_ref(
            *__comp,
            *__invoke___identity_ref::<*mut *mut LiveRange>(*__proj, m),
            *__value,
        ) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_42c7(
    mut __first: *mut *mut TopLevelLiveRange,
    __value: *const *mut TopLevelLiveRange,
    mut __len: isize,
    __comp: *mut LiveRangeOrdering,
    __proj: *mut __identity,
) -> *mut *mut TopLevelLiveRange {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<*mut TopLevelLiveRange>(&raw mut m, l2);
        if __invoke_2c67(*__comp, *__invoke___identity_ref::<*mut *mut TopLevelLiveRange>(*__proj, m), *__value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_06a0(
    mut __first: *mut UseInterval,
    __value: *const LifetimePosition,
    mut __len: isize,
    __comp: *mut LiveRange_FirstSearchIntervalForPosition_Lambda,
    __proj: *mut __identity,
) -> *mut UseInterval {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<UseInterval>(&raw mut m, l2);
        if __invoke_Lambda_ref_1285(__comp, *__invoke___identity_ref::<*mut UseInterval>(*__proj, m), *__value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_8b28(
    mut __first: *mut UseInterval,
    __value: *const UseInterval,
    mut __len: isize,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> *mut UseInterval {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<UseInterval>(&raw mut m, l2);
        if __invoke___less_ref_62cb(*__comp, *__invoke___identity_ref::<*mut UseInterval>(*__proj, m), *__value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_384c(
    mut __first: *mut *mut UsePosition,
    __value: *const LifetimePosition,
    mut __len: isize,
    __comp: *mut LiveRange_SplitAt_Lambda_433,
    __proj: *mut __identity,
) -> *mut *mut UsePosition {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<*mut UsePosition>(&raw mut m, l2);
        if __invoke_Lambda_ref_c457(__comp, *__invoke___identity_ref::<*mut *mut UsePosition>(*__proj, m), *__value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_4616(
    mut __first: *mut *mut UsePosition,
    __value: *const LifetimePosition,
    mut __len: isize,
    __comp: *mut LiveRange_SplitAt_Lambda_439,
    __proj: *mut __identity,
) -> *mut *mut UsePosition {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<*mut UsePosition>(&raw mut m, l2);
        if __invoke_Lambda_ref_6d3a(__comp, *__invoke___identity_ref::<*mut *mut UsePosition>(*__proj, m), *__value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_702f(
    mut __first: *const *mut UsePosition,
    __value: *const LifetimePosition,
    mut __len: isize,
    __comp: *mut LiveRange_NextUsePosition_Lambda,
    __proj: *mut __identity,
) -> *const *mut UsePosition {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_febb1::<*mut UsePosition>(&raw mut m, l2);
        if __invoke_Lambda_ref_87e9(__comp, *__invoke___identity_ref::<*const *mut UsePosition>(*__proj, m), *__value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_dc0c(
    mut __first: *mut SwitchOp_Case,
    __value: *const SwitchOp_Case,
    mut __len: isize,
    __comp: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253,
    __proj: *mut __identity,
) -> *mut SwitchOp_Case {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<SwitchOp_Case>(&raw mut m, l2);
        if __invoke_Lambda_ref_Case_ref_Case_ref_88(
            __comp,
            *__invoke___identity_ref::<*mut SwitchOp_Case>(*__proj, m),
            *__value,
        ) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_6ab8(
    mut __first: *mut *mut Tree,
    __value: *const *mut Tree,
    mut __len: isize,
    __comp: *mut ZoneList_Tree_ptr_StableSort_fn_Lambda,
    __proj: *mut __identity,
) -> *mut *mut Tree {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<*mut Tree>(&raw mut m, l2);
        if __invoke_Lambda_ref_6b02(__comp, __invoke___identity_ref::<*mut *mut Tree>(*__proj, m), __value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_f3d0(
    mut __first: *mut *mut Tree,
    __value: *const *mut Tree,
    mut __len: isize,
    __comp: *mut ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda>,
    __proj: *mut __identity,
) -> *mut *mut Tree {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<*mut Tree>(&raw mut m, l2);
        if __invoke_Lambda_ref_e93e(__comp, __invoke___identity_ref::<*mut *mut Tree>(*__proj, m), __value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting__RangeAlgPolicy_2b67(
    mut __first: *const LoopInfo,
    __value: *const i32,
    mut __len: isize,
    __comp: *mut __upper_bound_call_7e34_Lambda,
    __proj: *mut rt::MemberFn,
) -> *const LoopInfo {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__RangeAlgPolicy::advance.call_const_LoopInfo_ptr(&raw mut m, l2);
        if __invoke_Lambda_ref_i32_i32_ref(
            __comp,
            __Cr___invoke_member_ref_LoopInfo_ref_member_ref_LoopInfo_ref_88_f8066(__proj, m),
            *__value,
        ) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting__RangeAlgPolicy_4e76(
    mut __first: *const LoopInfo,
    __value: *const i32,
    mut __len: isize,
    __comp: *mut less,
    __proj: *mut rt::MemberFn,
) -> *const LoopInfo {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__RangeAlgPolicy::advance.call_const_LoopInfo_ptr(&raw mut m, l2);
        let a_2 = __Cr___invoke_member_ref_LoopInfo_ref_member_ref_LoopInfo_ref_88_f8066(__proj, m);
        if __invoke_less_ref(*__comp, a_2, *__value) {
            m = m.add(1);
            __first = m;
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting__RangeAlgPolicy_55c8(
    mut __first: iota_view_i32_i32___iterator,
    __value: *const u32,
    mut __len: isize,
    __comp: *mut __Cr_less_8c751,
    __proj: *mut TransitionArray_BinarySearchName_Lambda,
) -> iota_view_i32_i32___iterator {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        _IterOps__RangeAlgPolicy::advance.call___iterator(&raw mut m, l2);
        let a_2 = __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_a1d31(__proj, m.op_deref());
        if __invoke_less_ref_u32_u32_ref(*__comp, a_2, *__value) {
            __first = *iota_view_i32_i32___iterator::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_f464(
    __first: HandlerTable_LookupReturn_Iterator_,
    __last: HandlerTable_LookupReturn_Iterator_,
    __value: *const i32,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> HandlerTable_LookupReturn_Iterator_ {
    let dist = _IterOps__ClassicAlgPolicy::distance_Iterator_(__first, __last);
    __lower_bound_bisecting_bb07(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_99c6(
    __first: *const i32,
    __last: *const i32,
    __value: *const i32,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> *const i32 {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_f2e39::<i32>(__first, __last);
    __lower_bound_bisecting_0d43(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_357c(
    __first: *const u32,
    __last: *const u32,
    __value: *const usize,
    __comp: *mut ExternalReferenceList_tag_from_address_Lambda,
    __proj: *mut __identity,
) -> *const u32 {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_f2e39::<u32>(__first, __last);
    __lower_bound_bisecting_35a1(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_c542(
    __first: *const UseInterval,
    __last: *const UseInterval,
    __value: *const LifetimePosition,
    __comp: *mut AreUseIntervalsIntersectingVector_Lambda,
    __proj: *mut __identity,
) -> *const UseInterval {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_f2e39::<UseInterval>(__first, __last);
    __lower_bound_bisecting_6bf2(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_2e10(
    __first: *const TrappingInstructionData,
    __last: *const TrappingInstructionData,
    __value: *const TrappingInstructionData,
    __comp: *mut Option<unsafe fn(*const TrappingInstructionData, *const TrappingInstructionData) -> bool>,
    __proj: *mut __identity,
) -> *const TrappingInstructionData {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_f2e39::<TrappingInstructionData>(__first, __last);
    __lower_bound_bisecting_0ad9(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_8fd4(
    __first: *const DeserializerDescriptor_Field,
    __last: *const DeserializerDescriptor_Field,
    __value: *const __Cr_span_af3c9<i8, *const i8>,
    __comp: *mut DeserializerDescriptor_DeserializeField_Lambda,
    __proj: *mut __identity,
) -> *const DeserializerDescriptor_Field {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_f2e39::<DeserializerDescriptor_Field>(__first, __last);
    __lower_bound_bisecting_f071(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __Cr___lower_bound_T_T_T___less_ref___identity_ref_88_c52e1<T: Copy>(
    __first: *mut *mut T,
    __last: *mut *mut T,
    __value: *const *const T,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> *mut *mut T {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<*mut T>(__first, __last);
    __Cr___lower_bound_bisecting_T_T_isize___less_ref___identity_ref_30_aec21::<T>(
        __first, __value, dist, __comp, __proj,
    )
}

#[inline]
pub unsafe fn __Cr___lower_bound_T_T_T___less_ref___identity_ref_88_cd733<T: Copy>(
    __first: *mut *mut T,
    __last: *mut *mut T,
    __value: *const *mut T,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> *mut *mut T {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<*mut T>(__first, __last);
    __Cr___lower_bound_bisecting_T_T_isize___less_ref___identity_ref_30_16f29::<T>(
        __first, __value, dist, __comp, __proj,
    )
}

#[inline]
pub unsafe fn __lower_bound_e737(
    __first: __wrap_iter<*const i32>,
    __last: __wrap_iter<*const i32>,
    __value: *const i32,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> __wrap_iter<*const i32> {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_2cfd9::<i32>(__first, __last);
    __lower_bound_bisecting_c14f(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_afc1(
    __first: __wrap_iter_const_pair_i32_i32_ptr,
    __last: __wrap_iter_const_pair_i32_i32_ptr,
    __value: *const pair<i32, i32>,
    __comp: *mut Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>,
    __proj: *mut __identity,
) -> __wrap_iter_const_pair_i32_i32_ptr {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_2cfd9::<pair<i32, i32>>(__first, __last);
    __lower_bound_bisecting_cb39(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __Cr___lower_bound_T_T_span_const_u8_ref_Lambda_ref___identity_ref_6ad87<T: Copy>(
    __first: __wrap_iter<*const pair<__Cr_span_af3c9<u8, *const u8>, T>>,
    __last: __wrap_iter<*const pair<__Cr_span_af3c9<u8, *const u8>, T>>,
    __value: *const __Cr_span_af3c9<u8, *const u8>,
    __comp: *mut FindByFirst_Lambda_34<T>,
    __proj: *mut __identity,
) -> __wrap_iter<*const pair<__Cr_span_af3c9<u8, *const u8>, T>> {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_2cfd9::<pair<__Cr_span_af3c9<u8, *const u8>, T>>(
        __first, __last,
    );
    __Cr___lower_bound_bisecting_T_span_const_u8_ref_isize_Lambda_ref___identity_f2a1d::<T>(
        __first, __value, dist, __comp, __proj,
    )
}

#[inline]
pub unsafe fn __Cr___lower_bound_T_T_span_const_u8_ref_Lambda_ref___identity_ref_01161<T: Copy>(
    __first: __wrap_iter<
        *const pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >,
    __last: __wrap_iter<
        *const pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >,
    __value: *const __Cr_span_af3c9<u8, *const u8>,
    __comp: *mut FindByFirst_Lambda_50<T>,
    __proj: *mut __identity,
) -> __wrap_iter<*const pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>> {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_2cfd9::<
        pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >(__first, __last);
    __Cr___lower_bound_bisecting_T_span_const_u8_ref_isize_Lambda_ref___identity_d08a3::<T>(
        __first, __value, dist, __comp, __proj,
    )
}

#[inline]
pub unsafe fn __lower_bound___wrap_iter_const_pair_u32_u32_ptr<T: Copy, const N: u32>(
    __first: __wrap_iter_const_pair_u32_u32_ptr,
    __last: __wrap_iter_const_pair_u32_u32_ptr,
    __value: *const pair<u32, i32>,
    __comp: *mut WasmDecoder_ctor_Lambda<T, N>,
    __proj: *mut __identity,
) -> __wrap_iter_const_pair_u32_u32_ptr {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_2cfd9::<pair<u32, u32>>(__first, __last);
    __lower_bound_bisecting___wrap_iter_const_pair_u32_u32_ptr::<T, N>(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_7dad(
    __first: __wrap_iter<*const SourcePositionTable_SourcePositionTuple>,
    __last: __wrap_iter<*const SourcePositionTable_SourcePositionTuple>,
    __value: *const SourcePositionTable_SourcePositionTuple,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> __wrap_iter<*const SourcePositionTable_SourcePositionTuple> {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_2cfd9::<SourcePositionTable_SourcePositionTuple>(
        __first, __last,
    );
    __lower_bound_bisecting_7f2f(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_c383(
    __first: __wrap_iter<*const DebugSideTable_Entry>,
    __last: __wrap_iter<*const DebugSideTable_Entry>,
    __value: *const DebugSideTable_Entry,
    __comp: *mut DebugSideTable_EntryPositionLess,
    __proj: *mut __identity,
) -> __wrap_iter<*const DebugSideTable_Entry> {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_2cfd9::<DebugSideTable_Entry>(__first, __last);
    __lower_bound_bisecting_4e63(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_021b(
    __first: __wrap_iter<*const DebugSideTable_Entry_Value>,
    __last: __wrap_iter<*const DebugSideTable_Entry_Value>,
    __value: *const i32,
    __comp: *mut DebugSideTable_Entry_FindChangedValue_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*const DebugSideTable_Entry_Value> {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_2cfd9::<DebugSideTable_Entry_Value>(__first, __last);
    __lower_bound_bisecting_c9af(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_9f27(
    __first: __wrap_iter<*mut i32>,
    __last: __wrap_iter<*mut i32>,
    __value: *const i32,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> __wrap_iter<*mut i32> {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<i32>(__first, __last);
    __lower_bound_bisecting_a2c9(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound<T: Copy>(
    __first: __wrap_iter<*mut pair<__Cr_span_af3c9<u8, *const u8>, T>>,
    __last: __wrap_iter<*mut pair<__Cr_span_af3c9<u8, *const u8>, T>>,
    __value: *const pair<__Cr_span_af3c9<u8, *const u8>, T>,
    __comp: *mut FirstLessThan<T>,
    __proj: *mut __identity,
) -> __wrap_iter<*mut pair<__Cr_span_af3c9<u8, *const u8>, T>> {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair<__Cr_span_af3c9<u8, *const u8>, T>>(
        __first, __last,
    );
    __lower_bound_bisecting::<T>(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_56c9(
    __first: __wrap_iter<*mut CaseInfo>,
    __last: __wrap_iter<*mut CaseInfo>,
    __value: *const CaseInfo,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut CaseInfo> {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<CaseInfo>(__first, __last);
    __lower_bound_bisecting_d79b(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_07a7(
    __first: __wrap_iter<*mut WasmExport>,
    __last: __wrap_iter<*mut WasmExport>,
    __value: *const WasmExport,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut WasmExport> {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<WasmExport>(__first, __last);
    __lower_bound_bisecting_6335(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_pair_i32_Node_ptr_ptr<T: Copy>(
    __first: *mut pair<i32, *mut Node>,
    __last: *mut pair<i32, *mut Node>,
    __value: *const pair<i32, *mut Node>,
    __comp: *mut MaglevReducer_FlushNodesToBlock_Lambda<T>,
    __proj: *mut __identity,
) -> *mut pair<i32, *mut Node> {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<pair<i32, *mut Node>>(__first, __last);
    __lower_bound_bisecting_pair_i32_Node_ptr_ptr::<T>(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_2cff(
    __first: *mut Flag,
    __last: *mut Flag,
    __value: *const *const rt::c_void,
    __comp: *mut FindFlagByPointer_Lambda,
    __proj: *mut __identity,
) -> *mut Flag {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<Flag>(__first, __last);
    __lower_bound_bisecting_e527(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_c7c9(
    __first: *mut *mut LiveRange,
    __last: *mut *mut LiveRange,
    __value: *const LifetimePosition,
    __comp: *mut TopLevelLiveRange_GetChildCovers_Lambda,
    __proj: *mut __identity,
) -> *mut *mut LiveRange {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<*mut LiveRange>(__first, __last);
    __lower_bound_bisecting_576d(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_ab47(
    __first: *mut *mut LiveRange,
    __last: *mut *mut LiveRange,
    __value: *const *mut LiveRange,
    __comp: *mut LiveRangeOrdering,
    __proj: *mut __identity,
) -> *mut *mut LiveRange {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<*mut LiveRange>(__first, __last);
    __lower_bound_bisecting_18bc(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_ab0f(
    __first: *mut *mut TopLevelLiveRange,
    __last: *mut *mut TopLevelLiveRange,
    __value: *const *mut TopLevelLiveRange,
    __comp: *mut LiveRangeOrdering,
    __proj: *mut __identity,
) -> *mut *mut TopLevelLiveRange {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<*mut TopLevelLiveRange>(__first, __last);
    __lower_bound_bisecting_42c7(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_b44f(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    __value: *const LifetimePosition,
    __comp: *mut LiveRange_FirstSearchIntervalForPosition_Lambda,
    __proj: *mut __identity,
) -> *mut UseInterval {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<UseInterval>(__first, __last);
    __lower_bound_bisecting_06a0(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_daa6(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    __value: *const UseInterval,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> *mut UseInterval {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<UseInterval>(__first, __last);
    __lower_bound_bisecting_8b28(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_d99f(
    __first: *mut *mut UsePosition,
    __last: *mut *mut UsePosition,
    __value: *const LifetimePosition,
    __comp: *mut LiveRange_SplitAt_Lambda_433,
    __proj: *mut __identity,
) -> *mut *mut UsePosition {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<*mut UsePosition>(__first, __last);
    __lower_bound_bisecting_384c(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_13ed(
    __first: *mut *mut UsePosition,
    __last: *mut *mut UsePosition,
    __value: *const LifetimePosition,
    __comp: *mut LiveRange_SplitAt_Lambda_439,
    __proj: *mut __identity,
) -> *mut *mut UsePosition {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<*mut UsePosition>(__first, __last);
    __lower_bound_bisecting_4616(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_e952(
    __first: *const *mut UsePosition,
    __last: *const *mut UsePosition,
    __value: *const LifetimePosition,
    __comp: *mut LiveRange_NextUsePosition_Lambda,
    __proj: *mut __identity,
) -> *const *mut UsePosition {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_f2e39::<*mut UsePosition>(__first, __last);
    __lower_bound_bisecting_702f(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_4b66(
    __first: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
    __value: *const SwitchOp_Case,
    __comp: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253,
    __proj: *mut __identity,
) -> *mut SwitchOp_Case {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<SwitchOp_Case>(__first, __last);
    __lower_bound_bisecting_dc0c(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_b9fe(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    __value: *const *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_fn_Lambda,
    __proj: *mut __identity,
) -> *mut *mut Tree {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<*mut Tree>(__first, __last);
    __lower_bound_bisecting_6ab8(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_6df6(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    __value: *const *mut Tree,
    __comp: *mut ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda>,
    __proj: *mut __identity,
) -> *mut *mut Tree {
    let dist = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<*mut Tree>(__first, __last);
    __lower_bound_bisecting_f3d0(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound__RangeAlgPolicy_bc35(
    __first: *const LoopInfo,
    __last: *const LoopInfo,
    __value: *const i32,
    __comp: *mut __upper_bound_call_7e34_Lambda,
    __proj: *mut rt::MemberFn,
) -> *const LoopInfo {
    let dist = _IterOps__RangeAlgPolicy::distance.call_LoopInfo_ptr_ref_4672(__first, __last);
    __lower_bound_bisecting__RangeAlgPolicy_2b67(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound__RangeAlgPolicy_2f20(
    __first: *const LoopInfo,
    __last: *const LoopInfo,
    __value: *const i32,
    __comp: *mut less,
    __proj: *mut rt::MemberFn,
) -> *const LoopInfo {
    let dist = _IterOps__RangeAlgPolicy::distance.call_LoopInfo_ptr_ref_4672(__first, __last);
    __lower_bound_bisecting__RangeAlgPolicy_4e76(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound__RangeAlgPolicy_f834(
    __first: iota_view_i32_i32___iterator,
    __last: iota_view_i32_i32___iterator,
    __value: *const u32,
    __comp: *mut __Cr_less_8c751,
    __proj: *mut TransitionArray_BinarySearchName_Lambda,
) -> iota_view_i32_i32___iterator {
    let dist = _IterOps__RangeAlgPolicy::distance.call___iterator_ref___iterator(__first, __last);
    __lower_bound_bisecting__RangeAlgPolicy_55c8(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn lower_bound_Iterator__i32___less(
    __first: HandlerTable_LookupReturn_Iterator_,
    __last: HandlerTable_LookupReturn_Iterator_,
    __value: *const i32,
    mut __comp: __Cr___less_9257e,
) -> HandlerTable_LookupReturn_Iterator_ {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_f464(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_const_i32_ptr_i32___less_ref(
    __first: *const i32,
    __last: *const i32,
    __value: *const i32,
    __comp: *mut __Cr___less_9257e,
) -> *const i32 {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_99c6(__first, __last, __value, __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_const_u32_ptr_usize_Lambda(
    __first: *const u32,
    __last: *const u32,
    __value: *const usize,
    mut __comp: ExternalReferenceList_tag_from_address_Lambda,
) -> *const u32 {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_357c(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_200d(
    __first: *const UseInterval,
    __last: *const UseInterval,
    __value: *const LifetimePosition,
    mut __comp: AreUseIntervalsIntersectingVector_Lambda,
) -> *const UseInterval {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_c542(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_d3ff(
    __first: *const TrappingInstructionData,
    __last: *const TrappingInstructionData,
    __value: *const TrappingInstructionData,
    __comp: *mut Option<unsafe fn(*const TrappingInstructionData, *const TrappingInstructionData) -> bool>,
) -> *const TrappingInstructionData {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_2e10(__first, __last, __value, __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_const_Field_ptr_93c7(
    __first: *const DeserializerDescriptor_Field,
    __last: *const DeserializerDescriptor_Field,
    __value: *const __Cr_span_af3c9<i8, *const i8>,
    mut __comp: DeserializerDescriptor_DeserializeField_Lambda,
) -> *const DeserializerDescriptor_Field {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_8fd4(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_lower_bound_T_T_T___less_95_04cbb<T: Copy>(
    __first: *mut *mut T,
    __last: *mut *mut T,
    __value: *const *const T,
    mut __comp: __Cr___less_9257e,
) -> *mut *mut T {
    let mut proj: __identity = rt::zeroed!(__identity);
    __Cr___lower_bound_T_T_T___less_ref___identity_ref_88_c52e1::<T>(
        __first,
        __last,
        __value,
        &raw mut __comp,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn lower_bound___less_ref<T: Copy>(
    __first: *mut *mut T,
    __last: *mut *mut T,
    __value: *const *mut T,
    __comp: *mut __Cr___less_9257e,
) -> *mut *mut T {
    let mut proj: __identity = rt::zeroed!(__identity);
    __Cr___lower_bound_T_T_T___less_ref___identity_ref_88_cd733::<T>(__first, __last, __value, __comp, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_lower_bound_T_T_T___less_95_a338d<T: Copy>(
    __first: *mut *mut T,
    __last: *mut *mut T,
    __value: *const *mut T,
    mut __comp: __Cr___less_9257e,
) -> *mut *mut T {
    let mut proj: __identity = rt::zeroed!(__identity);
    __Cr___lower_bound_T_T_T___less_ref___identity_ref_88_cd733::<T>(
        __first,
        __last,
        __value,
        &raw mut __comp,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn lower_bound_64e7(
    __first: __wrap_iter<*const i32>,
    __last: __wrap_iter<*const i32>,
    __value: *const i32,
    __comp: *mut __Cr___less_9257e,
) -> __wrap_iter<*const i32> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_e737(__first, __last, __value, __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_00fe(
    __first: __wrap_iter_const_pair_i32_i32_ptr,
    __last: __wrap_iter_const_pair_i32_i32_ptr,
    __value: *const pair<i32, i32>,
    mut __comp: Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>,
) -> __wrap_iter_const_pair_i32_i32_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_afc1(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_lower_bound_T_T_span_const_u8_ref_Lambda_95_2d04b<T: Copy>(
    __first: __wrap_iter<*const pair<__Cr_span_af3c9<u8, *const u8>, T>>,
    __last: __wrap_iter<*const pair<__Cr_span_af3c9<u8, *const u8>, T>>,
    __value: *const __Cr_span_af3c9<u8, *const u8>,
    mut __comp: FindByFirst_Lambda_34<T>,
) -> __wrap_iter<*const pair<__Cr_span_af3c9<u8, *const u8>, T>> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __Cr___lower_bound_T_T_span_const_u8_ref_Lambda_ref___identity_ref_6ad87::<T>(
        __first,
        __last,
        __value,
        &raw mut __comp,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn __Cr_lower_bound_T_T_span_const_u8_ref_Lambda_95_47819<T: Copy>(
    __first: __wrap_iter<
        *const pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >,
    __last: __wrap_iter<
        *const pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >,
    __value: *const __Cr_span_af3c9<u8, *const u8>,
    mut __comp: FindByFirst_Lambda_50<T>,
) -> __wrap_iter<*const pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __Cr___lower_bound_T_T_span_const_u8_ref_Lambda_ref___identity_ref_01161::<T>(
        __first,
        __last,
        __value,
        &raw mut __comp,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn lower_bound___wrap_iter_const_pair_u32_u32_ptr<T: Copy, const N: u32>(
    __first: __wrap_iter_const_pair_u32_u32_ptr,
    __last: __wrap_iter_const_pair_u32_u32_ptr,
    __value: *const pair<u32, i32>,
    mut __comp: WasmDecoder_ctor_Lambda<T, N>,
) -> __wrap_iter_const_pair_u32_u32_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound___wrap_iter_const_pair_u32_u32_ptr::<T, N>(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_8158(
    __first: __wrap_iter<*const SourcePositionTable_SourcePositionTuple>,
    __last: __wrap_iter<*const SourcePositionTable_SourcePositionTuple>,
    __value: *const SourcePositionTable_SourcePositionTuple,
    mut __comp: __Cr___less_9257e,
) -> __wrap_iter<*const SourcePositionTable_SourcePositionTuple> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_7dad(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_6232(
    __first: __wrap_iter<*const DebugSideTable_Entry>,
    __last: __wrap_iter<*const DebugSideTable_Entry>,
    __value: *const DebugSideTable_Entry,
    mut __comp: DebugSideTable_EntryPositionLess,
) -> __wrap_iter<*const DebugSideTable_Entry> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_c383(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_b631(
    __first: __wrap_iter<*const DebugSideTable_Entry_Value>,
    __last: __wrap_iter<*const DebugSideTable_Entry_Value>,
    __value: *const i32,
    mut __comp: DebugSideTable_Entry_FindChangedValue_Lambda,
) -> __wrap_iter<*const DebugSideTable_Entry_Value> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_021b(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_c721(
    __first: __wrap_iter<*mut i32>,
    __last: __wrap_iter<*mut i32>,
    __value: *const i32,
    __comp: *mut __Cr___less_9257e,
) -> __wrap_iter<*mut i32> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_9f27(__first, __last, __value, __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound___wrap_iter_i32_ptr_i32___less(
    __first: __wrap_iter<*mut i32>,
    __last: __wrap_iter<*mut i32>,
    __value: *const i32,
    mut __comp: __Cr___less_9257e,
) -> __wrap_iter<*mut i32> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_9f27(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_T<T: Copy>(
    __first: __wrap_iter<*mut pair<__Cr_span_af3c9<u8, *const u8>, T>>,
    __last: __wrap_iter<*mut pair<__Cr_span_af3c9<u8, *const u8>, T>>,
    __value: *const pair<__Cr_span_af3c9<u8, *const u8>, T>,
    mut __comp: FirstLessThan<T>,
) -> __wrap_iter<*mut pair<__Cr_span_af3c9<u8, *const u8>, T>> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound::<T>(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_a063(
    __first: __wrap_iter<*mut CaseInfo>,
    __last: __wrap_iter<*mut CaseInfo>,
    __value: *const CaseInfo,
    mut __comp: SwitchInfo_CasesSortedByValue_Lambda,
) -> __wrap_iter<*mut CaseInfo> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_56c9(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_f60b(
    __first: __wrap_iter<*mut WasmExport>,
    __last: __wrap_iter<*mut WasmExport>,
    __value: *const WasmExport,
    mut __comp: ModuleDecoderImpl_DecodeExportSection_Lambda,
) -> __wrap_iter<*mut WasmExport> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_07a7(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_pair_i32_Node_ptr_ptr<T: Copy>(
    __first: *mut pair<i32, *mut Node>,
    __last: *mut pair<i32, *mut Node>,
    __value: *const pair<i32, *mut Node>,
    mut __comp: MaglevReducer_FlushNodesToBlock_Lambda<T>,
) -> *mut pair<i32, *mut Node> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_pair_i32_Node_ptr_ptr::<T>(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_Flag_ptr_const_void_ptr_Lambda(
    __first: *mut Flag,
    __last: *mut Flag,
    __value: *const *const rt::c_void,
    mut __comp: FindFlagByPointer_Lambda,
) -> *mut Flag {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_2cff(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_daba(
    __first: *mut *mut LiveRange,
    __last: *mut *mut LiveRange,
    __value: *const LifetimePosition,
    mut __comp: TopLevelLiveRange_GetChildCovers_Lambda,
) -> *mut *mut LiveRange {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_c7c9(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_a187(
    __first: *mut *mut LiveRange,
    __last: *mut *mut LiveRange,
    __value: *const *mut LiveRange,
    mut __comp: LiveRangeOrdering,
) -> *mut *mut LiveRange {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_ab47(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_780c(
    __first: *mut *mut TopLevelLiveRange,
    __last: *mut *mut TopLevelLiveRange,
    __value: *const *mut TopLevelLiveRange,
    mut __comp: LiveRangeOrdering,
) -> *mut *mut TopLevelLiveRange {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_ab0f(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_UseInterval_ptr_a474(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    __value: *const LifetimePosition,
    mut __comp: LiveRange_FirstSearchIntervalForPosition_Lambda,
) -> *mut UseInterval {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_b44f(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_UseInterval_ptr_63b9(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    __value: *const UseInterval,
    mut __comp: __Cr___less_9257e,
) -> *mut UseInterval {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_daa6(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_c909(
    __first: *mut *mut UsePosition,
    __last: *mut *mut UsePosition,
    __value: *const LifetimePosition,
    mut __comp: LiveRange_SplitAt_Lambda_433,
) -> *mut *mut UsePosition {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_d99f(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_7ede(
    __first: *mut *mut UsePosition,
    __last: *mut *mut UsePosition,
    __value: *const LifetimePosition,
    mut __comp: LiveRange_SplitAt_Lambda_439,
) -> *mut *mut UsePosition {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_13ed(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_0c99(
    __first: *const *mut UsePosition,
    __last: *const *mut UsePosition,
    __value: *const LifetimePosition,
    mut __comp: LiveRange_NextUsePosition_Lambda,
) -> *const *mut UsePosition {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_e952(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_Case_ptr_Case_Lambda(
    __first: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
    __value: *const SwitchOp_Case,
    mut __comp: IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253,
) -> *mut SwitchOp_Case {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_4b66(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_lower_bound_Tree_ptr_ptr_Tree_ptr_Lambda_Tree_ptr_ptr_Tree_ptr_ptr_Tree_ptr_ref_Lambda_9_dba57(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    __value: *const *mut Tree,
    mut __comp: ZoneList_Tree_ptr_StableSort_fn_Lambda,
) -> *mut *mut Tree {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_b9fe(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_lower_bound_Tree_ptr_ptr_Tree_ptr_Lambda_Tree_ptr_ptr_Tree_ptr_ptr_Tree_ptr_ref_Lambda_9_45f79(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    __value: *const *mut Tree,
    mut __comp: ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda>,
) -> *mut *mut Tree {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_6df6(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_Iterator__i32(
    __first: HandlerTable_LookupReturn_Iterator_,
    __last: HandlerTable_LookupReturn_Iterator_,
    __value: *const i32,
) -> HandlerTable_LookupReturn_Iterator_ {
    lower_bound_Iterator__i32___less(__first, __last, __value, rt::zeroed!(__Cr___less_9257e))
}

#[inline]
pub unsafe fn __Cr_lower_bound_T_T_T_103_2f093<T: Copy>(
    __first: *mut *mut T,
    __last: *mut *mut T,
    __value: *const *const T,
) -> *mut *mut T {
    __Cr_lower_bound_T_T_T___less_95_04cbb::<T>(__first, __last, __value, rt::zeroed!(__Cr___less_9257e))
}

#[inline]
pub unsafe fn __Cr_lower_bound_T_T_T_103_afb89<T: Copy>(
    __first: *mut *mut T,
    __last: *mut *mut T,
    __value: *const *mut T,
) -> *mut *mut T {
    __Cr_lower_bound_T_T_T___less_95_a338d::<T>(__first, __last, __value, rt::zeroed!(__Cr___less_9257e))
}

#[inline]
pub unsafe fn lower_bound_7c2d(
    __first: __wrap_iter<*const SourcePositionTable_SourcePositionTuple>,
    __last: __wrap_iter<*const SourcePositionTable_SourcePositionTuple>,
    __value: *const SourcePositionTable_SourcePositionTuple,
) -> __wrap_iter<*const SourcePositionTable_SourcePositionTuple> {
    lower_bound_8158(__first, __last, __value, rt::zeroed!(__Cr___less_9257e))
}

#[inline]
pub unsafe fn lower_bound___wrap_iter_i32_ptr_i32(
    __first: __wrap_iter<*mut i32>,
    __last: __wrap_iter<*mut i32>,
    __value: *const i32,
) -> __wrap_iter<*mut i32> {
    lower_bound___wrap_iter_i32_ptr_i32___less(__first, __last, __value, rt::zeroed!(__Cr___less_9257e))
}

#[inline]
pub unsafe fn lower_bound_UseInterval_ptr_UseInterval(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    __value: *const UseInterval,
) -> *mut UseInterval {
    lower_bound_UseInterval_ptr_63b9(__first, __last, __value, rt::zeroed!(__Cr___less_9257e))
}
