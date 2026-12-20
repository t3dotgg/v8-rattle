//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/lower_bound.h

use crate::lib::__algorithm::comp::__less;
use crate::lib::__algorithm::iterator_operations::{_IterOps__ClassicAlgPolicy, _IterOps__RangeAlgPolicy};
use crate::lib::__algorithm::ranges_upper_bound::__upper_bound_call_7e34_Lambda;
use crate::lib::__functional::identity::__identity;
use crate::lib::__functional::ranges_operations::less;
use crate::lib::__ranges::iota_view::iota_view_i32_i32___iterator;
use crate::lib::__utility::pair::pair_i32_i32;
use crate::src::codegen::handler_table::HandlerTable_LookupReturn_Iterator_;
use crate::src::compiler::backend::instruction_selector_impl::{CaseInfo, SwitchInfo_CasesSortedByValue_Lambda};
use crate::src::compiler::backend::register_allocator::{
    AreUseIntervalsIntersectingVector_Lambda, LifetimePosition, LiveRange, LiveRangeOrdering,
    LiveRange_FirstSearchIntervalForPosition_Lambda, LiveRange_NextUsePosition_Lambda, LiveRange_SplitAt_Lambda_433,
    LiveRange_SplitAt_Lambda_439, TopLevelLiveRange, TopLevelLiveRange_GetChildCovers_Lambda, UseInterval, UsePosition,
};
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::heap_refs::ObjectData;
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::copies::lib::__algorithm::half_positive::__half_positive_isize_0;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_Value_ptr_6149b, __wrap_iter_0d59, __wrap_iter_1158, __wrap_iter_5547, __wrap_iter_6549,
    __wrap_iter_7cd1, __wrap_iter_90f4, __wrap_iter_93dc, __wrap_iter_9fa1, __wrap_iter_CaseInfo_ptr,
    __wrap_iter_WasmExport_ptr, __wrap_iter_bf30, __wrap_iter_const_Entry_ptr,
    __wrap_iter_const_SourcePositionTuple_ptr, __wrap_iter_const_i32_ptr, __wrap_iter_const_pair_i32_i32_ptr,
    __wrap_iter_const_pair_u32_u32_ptr, __wrap_iter_ed40, __wrap_iter_i32_ptr,
};
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_Case_ref_Case_ref_Lambda_ref_Case_ref_Case_ref_88_42cd6,
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_a1d31,
    __Cr___invoke___identity_ref_UseInterval_ref___identity_ref_UseInterval_ref_88_21688,
    __Cr___invoke___identity_ref_UseInterval_ref___identity_ref_UseInterval_ref_88_d0839,
    __Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_10238,
    __Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_ec429,
    __Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_7eecb,
    __Cr___invoke___less_ref_i32_ref_i32_ref___less_ref_i32_ref_i32_ref_88_15cfd,
    __Cr___invoke___less_ref_i32_ref_i32_ref___less_ref_i32_ref_i32_ref_88_9db1b,
    __Cr___invoke_member_ref_LoopInfo_ref_member_ref_LoopInfo_ref_88_f8066, __invoke_0d25, __invoke_2c67,
    __invoke_2f58, __invoke_Lambda_ref_079a, __invoke_Lambda_ref_1158, __invoke_Lambda_ref_1285,
    __invoke_Lambda_ref_1e31, __invoke_Lambda_ref_2531, __invoke_Lambda_ref_3295, __invoke_Lambda_ref_4e8f,
    __invoke_Lambda_ref_5862, __invoke_Lambda_ref_679d, __invoke_Lambda_ref_6b02, __invoke_Lambda_ref_6d3a,
    __invoke_Lambda_ref_7f50, __invoke_Lambda_ref_8198, __invoke_Lambda_ref_81d6, __invoke_Lambda_ref_87e9,
    __invoke_Lambda_ref_8d13, __invoke_Lambda_ref_9cc5, __invoke_Lambda_ref_Flag_ref_void_ptr_ref,
    __invoke_Lambda_ref_Value_ref_i32_ref, __invoke_Lambda_ref_c457, __invoke_Lambda_ref_c485,
    __invoke_Lambda_ref_e06d, __invoke_Lambda_ref_e0bb, __invoke_Lambda_ref_e93e, __invoke_Lambda_ref_f23f,
    __invoke_Lambda_ref_f388, __invoke_Lambda_ref_f67a, __invoke_Lambda_ref_f68d, __invoke_Lambda_ref_fa75,
    __invoke_Lambda_ref_ffea, __invoke_Lambda_ref_i32_i32_ref, __invoke_Lambda_ref_u32_ref_usize_ref,
    __invoke___identity_ref_0201, __invoke___identity_ref_0921, __invoke___identity_ref_1045,
    __invoke___identity_ref_38ac, __invoke___identity_ref_516e, __invoke___identity_ref_57d1,
    __invoke___identity_ref_6b99, __invoke___identity_ref_6bbd, __invoke___identity_ref_7b42,
    __invoke___identity_ref_8a92, __invoke___identity_ref_93af, __invoke___identity_ref_95d9,
    __invoke___identity_ref_CaseInfo_ref, __invoke___identity_ref_Case_ref, __invoke___identity_ref_Entry_ref,
    __invoke___identity_ref_Field_ref, __invoke___identity_ref_Flag_ref, __invoke___identity_ref_LiveRange_ptr_ref,
    __invoke___identity_ref_Tree_ptr_ref, __invoke___identity_ref_Value_ref, __invoke___identity_ref_WasmExport_ref,
    __invoke___identity_ref_b7ce, __invoke___identity_ref_c21d, __invoke___identity_ref_cf37,
    __invoke___identity_ref_d81a, __invoke___identity_ref_f53b, __invoke___identity_ref_i32,
    __invoke___identity_ref_pair_i32_i32_ref, __invoke___identity_ref_pair_u32_u32_ref, __invoke___less_ref_11fc,
    __invoke___less_ref_48e2, __invoke___less_ref_62cb, __invoke___less_ref_f25a, __invoke___less_ref_i32_i32_ref,
    __invoke_bac8, __invoke_e187, __invoke_fn_ref_3264, __invoke_fn_ref_c3af, __invoke_less_ref_i32_i32_ref,
    __invoke_less_ref_u32_u32_ref,
};
use crate::src::copies::lib::__utility::pair::{
    pair_i32_Node_ptr, pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8, pair_u32_i32,
};
use crate::src::copies::lib::span::{span_const_i8, span_const_u8};
use crate::src::flags::flags::FindFlagByPointer_Lambda;
use crate::src::flags::flags_impl::Flag;
use crate::src::maglev::maglev_reducer::{
    MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
    MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
    MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
    MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
    MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda, MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
};
use crate::src::objects::transitions::TransitionArray_BinarySearchName_Lambda;
use crate::src::profiler::profile_generator::SourcePositionTable_SourcePositionTuple;
use crate::src::regexp::regexp_ast::Tree;
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::wasm::function_body_decoder_impl::{
    WasmDecoder_FullValidationTag_1_ctor_Lambda, WasmDecoder_FullValidationTag_ctor_Lambda,
    WasmDecoder_NoValidationTag_ctor_Lambda,
};
use crate::src::wasm::module_decoder_impl::ModuleDecoderImpl_DecodeExportSection_Lambda;
use crate::src::wasm::wasm_debug::{
    DebugSideTable_Entry, DebugSideTable_EntryPositionLess, DebugSideTable_Entry_FindChangedValue_Lambda,
};
use crate::src::wasm::wasm_module::WasmExport;
use crate::src::wasm::wasm_serialization::ExternalReferenceList_tag_from_address_Lambda;
use crate::src::zone::zone_list::{ZoneList_Tree_ptr_StableSort_Lambda_Lambda, ZoneList_Tree_ptr_StableSort_fn_Lambda};
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    FirstLessThan_span_const_u8, FirstLessThan_unique_ptr_DomainDispatcher,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::{
    FindByFirst_DomainDispatcher_Lambda, FindByFirst_span_const_u8_Lambda, v8_crdtp_FindByFirst_member_Lambda_34_59b5d,
    v8_crdtp_FindByFirst_member_Lambda_34_73dee, v8_crdtp_FindByFirst_member_Lambda_34_9708d,
    v8_crdtp_FindByFirst_member_Lambda_34_dbfbf, v8_crdtp_FindByFirst_member_Lambda_34_dc7f0,
    v8_crdtp_FindByFirst_member_Lambda_34_de916,
};
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    DeserializerDescriptor_DeserializeField_Lambda, DeserializerDescriptor_Field,
};

#[inline]
pub unsafe fn __lower_bound_bisecting_bb07(
    mut __first: HandlerTable_LookupReturn_Iterator_,
    __value: *const i32,
    mut __len: isize,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> HandlerTable_LookupReturn_Iterator_ {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_Iterator__isize(&raw mut m, l2);
        let mut t_6: i32 = m.op_deref();
        let p_4 = __invoke___identity_ref_i32(*__proj, &raw mut t_6);
        if __invoke___less_ref_i32_i32_ref(*__comp, *p_4, *__value) {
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
    __comp: *mut __less,
    __proj: *mut __identity,
) -> *const i32 {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_const_i32_ptr_isize(&raw mut m, l2);
        if __Cr___invoke___less_ref_i32_ref_i32_ref___less_ref_i32_ref_i32_ref_88_9db1b(
            *__comp,
            *__Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_10238(*__proj, m),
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
pub unsafe fn __lower_bound_bisecting_35a1(
    mut __first: *const u32,
    __value: *const usize,
    mut __len: isize,
    __comp: *mut ExternalReferenceList_tag_from_address_Lambda,
    __proj: *mut __identity,
) -> *const u32 {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_const_u32_ptr_isize(&raw mut m, l2);
        if __invoke_Lambda_ref_u32_ref_usize_ref(
            __comp,
            *__Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_7eecb(*__proj, m),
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
pub unsafe fn __lower_bound_bisecting_6bf2(
    mut __first: *const UseInterval,
    __value: *const LifetimePosition,
    mut __len: isize,
    __comp: *mut AreUseIntervalsIntersectingVector_Lambda,
    __proj: *mut __identity,
) -> *const UseInterval {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_const_UseInterval_ptr_isize(&raw mut m, l2);
        if __invoke_Lambda_ref_1e31(
            __comp,
            *__Cr___invoke___identity_ref_UseInterval_ref___identity_ref_UseInterval_ref_88_21688(*__proj, m),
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
pub unsafe fn __lower_bound_bisecting_0ad9(
    mut __first: *const TrappingInstructionData,
    __value: *const TrappingInstructionData,
    mut __len: isize,
    __comp: *mut Option<unsafe fn(*const TrappingInstructionData, *const TrappingInstructionData) -> bool>,
    __proj: *mut __identity,
) -> *const TrappingInstructionData {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_1e82(&raw mut m, l2);
        if __invoke_fn_ref_c3af(*__comp, __invoke___identity_ref_8a92(*__proj, m), __value) {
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
    __value: *const span_const_i8,
    mut __len: isize,
    __comp: *mut DeserializerDescriptor_DeserializeField_Lambda,
    __proj: *mut __identity,
) -> *const DeserializerDescriptor_Field {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_const_Field_ptr_isize(&raw mut m, l2);
        if __invoke_Lambda_ref_8d13(__comp, __invoke___identity_ref_Field_ref(*__proj, m), *__value) {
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
    mut __first: __wrap_iter_const_i32_ptr,
    __value: *const i32,
    mut __len: isize,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> __wrap_iter_const_i32_ptr {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance___wrap_iter_const_i32_ptr_isize(&raw mut m, l2);
        if __Cr___invoke___less_ref_i32_ref_i32_ref___less_ref_i32_ref_i32_ref_88_9db1b(
            *__comp,
            *__Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_10238(*__proj, m.op_deref()),
            *__value,
        ) {
            __first = *__wrap_iter_const_i32_ptr::op_inc(&raw mut m);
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
    __value: *const pair_i32_i32,
    mut __len: isize,
    __comp: *mut Option<unsafe fn(*const pair_i32_i32, *const pair_i32_i32) -> bool>,
    __proj: *mut __identity,
) -> __wrap_iter_const_pair_i32_i32_ptr {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_1eda(&raw mut m, l2);
        if __invoke_fn_ref_3264(*__comp, __invoke___identity_ref_pair_i32_i32_ref(*__proj, m.op_deref()), __value) {
            __first = *__wrap_iter_const_pair_i32_i32_ptr::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_730b(
    mut __first: __wrap_iter_6549,
    __value: *const span_const_u8,
    mut __len: isize,
    __comp: *mut FindByFirst_span_const_u8_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_6549 {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_17ce(&raw mut m, l2);
        if __invoke_Lambda_ref_ffea(__comp, __invoke___identity_ref_d81a(*__proj, m.op_deref()), *__value) {
            __first = *__wrap_iter_6549::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_1f7a(
    mut __first: __wrap_iter_bf30,
    __value: *const span_const_u8,
    mut __len: isize,
    __comp: *mut FindByFirst_DomainDispatcher_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_bf30 {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_a482(&raw mut m, l2);
        if __invoke_Lambda_ref_f67a(__comp, __invoke___identity_ref_93af(*__proj, m.op_deref()), *__value) {
            __first = *__wrap_iter_bf30::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_1438(
    mut __first: __wrap_iter_5547,
    __value: *const span_const_u8,
    mut __len: isize,
    __comp: *mut v8_crdtp_FindByFirst_member_Lambda_34_dc7f0,
    __proj: *mut __identity,
) -> __wrap_iter_5547 {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_3384(&raw mut m, l2);
        if __invoke_Lambda_ref_2531(__comp, __invoke___identity_ref_6bbd(*__proj, m.op_deref()), *__value) {
            __first = *__wrap_iter_5547::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_0706(
    mut __first: __wrap_iter_1158,
    __value: *const span_const_u8,
    mut __len: isize,
    __comp: *mut v8_crdtp_FindByFirst_member_Lambda_34_de916,
    __proj: *mut __identity,
) -> __wrap_iter_1158 {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_6c04(&raw mut m, l2);
        if __invoke_Lambda_ref_e06d(__comp, __invoke___identity_ref_7b42(*__proj, m.op_deref()), *__value) {
            __first = *__wrap_iter_1158::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_93f1(
    mut __first: __wrap_iter_7cd1,
    __value: *const span_const_u8,
    mut __len: isize,
    __comp: *mut v8_crdtp_FindByFirst_member_Lambda_34_dbfbf,
    __proj: *mut __identity,
) -> __wrap_iter_7cd1 {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_c435(&raw mut m, l2);
        if __invoke_Lambda_ref_81d6(__comp, __invoke___identity_ref_95d9(*__proj, m.op_deref()), *__value) {
            __first = *__wrap_iter_7cd1::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_b0d1(
    mut __first: __wrap_iter_90f4,
    __value: *const span_const_u8,
    mut __len: isize,
    __comp: *mut v8_crdtp_FindByFirst_member_Lambda_34_59b5d,
    __proj: *mut __identity,
) -> __wrap_iter_90f4 {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_fbfc(&raw mut m, l2);
        if __invoke_Lambda_ref_c485(__comp, __invoke___identity_ref_38ac(*__proj, m.op_deref()), *__value) {
            __first = *__wrap_iter_90f4::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_703f(
    mut __first: __wrap_iter_93dc,
    __value: *const span_const_u8,
    mut __len: isize,
    __comp: *mut v8_crdtp_FindByFirst_member_Lambda_34_73dee,
    __proj: *mut __identity,
) -> __wrap_iter_93dc {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_ea6f(&raw mut m, l2);
        if __invoke_Lambda_ref_679d(__comp, __invoke___identity_ref_57d1(*__proj, m.op_deref()), *__value) {
            __first = *__wrap_iter_93dc::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_6914(
    mut __first: __wrap_iter_9fa1,
    __value: *const span_const_u8,
    mut __len: isize,
    __comp: *mut v8_crdtp_FindByFirst_member_Lambda_34_9708d,
    __proj: *mut __identity,
) -> __wrap_iter_9fa1 {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_bcff(&raw mut m, l2);
        if __invoke_Lambda_ref_f23f(__comp, __invoke___identity_ref_f53b(*__proj, m.op_deref()), *__value) {
            __first = *__wrap_iter_9fa1::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_e57d(
    mut __first: __wrap_iter_const_pair_u32_u32_ptr,
    __value: *const pair_u32_i32,
    mut __len: isize,
    __comp: *mut WasmDecoder_FullValidationTag_ctor_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_pair_u32_u32_ptr {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_ff37(&raw mut m, l2);
        if __invoke_Lambda_ref_8198(__comp, *__invoke___identity_ref_pair_u32_u32_ref(*__proj, m.op_deref()), *__value)
        {
            __first = *__wrap_iter_const_pair_u32_u32_ptr::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_8550(
    mut __first: __wrap_iter_const_pair_u32_u32_ptr,
    __value: *const pair_u32_i32,
    mut __len: isize,
    __comp: *mut WasmDecoder_NoValidationTag_ctor_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_pair_u32_u32_ptr {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_ff37(&raw mut m, l2);
        if __invoke_Lambda_ref_1158(__comp, *__invoke___identity_ref_pair_u32_u32_ref(*__proj, m.op_deref()), *__value)
        {
            __first = *__wrap_iter_const_pair_u32_u32_ptr::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_8b70(
    mut __first: __wrap_iter_const_pair_u32_u32_ptr,
    __value: *const pair_u32_i32,
    mut __len: isize,
    __comp: *mut WasmDecoder_FullValidationTag_1_ctor_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_pair_u32_u32_ptr {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_ff37(&raw mut m, l2);
        if __invoke_Lambda_ref_7f50(__comp, *__invoke___identity_ref_pair_u32_u32_ref(*__proj, m.op_deref()), *__value)
        {
            __first = *__wrap_iter_const_pair_u32_u32_ptr::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_7f2f(
    mut __first: __wrap_iter_const_SourcePositionTuple_ptr,
    __value: *const SourcePositionTable_SourcePositionTuple,
    mut __len: isize,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> __wrap_iter_const_SourcePositionTuple_ptr {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_e51c(&raw mut m, l2);
        if __invoke___less_ref_11fc(*__comp, *__invoke___identity_ref_0201(*__proj, m.op_deref()), *__value) {
            __first = *__wrap_iter_const_SourcePositionTuple_ptr::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_4e63(
    mut __first: __wrap_iter_const_Entry_ptr,
    __value: *const DebugSideTable_Entry,
    mut __len: isize,
    __comp: *mut DebugSideTable_EntryPositionLess,
    __proj: *mut __identity,
) -> __wrap_iter_const_Entry_ptr {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_3545(&raw mut m, l2);
        if __invoke_bac8(*__comp, __invoke___identity_ref_Entry_ref(*__proj, m.op_deref()), __value) {
            __first = *__wrap_iter_const_Entry_ptr::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_c9af(
    mut __first: __Cr___wrap_iter_const_Value_ptr_6149b,
    __value: *const i32,
    mut __len: isize,
    __comp: *mut DebugSideTable_Entry_FindChangedValue_Lambda,
    __proj: *mut __identity,
) -> __Cr___wrap_iter_const_Value_ptr_6149b {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_08af(&raw mut m, l2);
        if __invoke_Lambda_ref_Value_ref_i32_ref(
            __comp,
            __invoke___identity_ref_Value_ref(*__proj, m.op_deref()),
            *__value,
        ) {
            __first = *__Cr___wrap_iter_const_Value_ptr_6149b::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_a2c9(
    mut __first: __wrap_iter_i32_ptr,
    __value: *const i32,
    mut __len: isize,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> __wrap_iter_i32_ptr {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance___wrap_iter_i32_ptr_isize(&raw mut m, l2);
        if __Cr___invoke___less_ref_i32_ref_i32_ref___less_ref_i32_ref_i32_ref_88_15cfd(
            *__comp,
            *__Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_ec429(*__proj, m.op_deref()),
            *__value,
        ) {
            __first = *__wrap_iter_i32_ptr::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_e08b(
    mut __first: __wrap_iter_0d59,
    __value: *const pair_span_const_u8_span_const_u8,
    mut __len: isize,
    __comp: *mut FirstLessThan_span_const_u8,
    __proj: *mut __identity,
) -> __wrap_iter_0d59 {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_6d20(&raw mut m, l2);
        if __invoke_e187(__comp, __invoke___identity_ref_0921(*__proj, m.op_deref()), __value) {
            __first = *__wrap_iter_0d59::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_96d7(
    mut __first: __wrap_iter_ed40,
    __value: *const pair_span_const_u8_f2cd,
    mut __len: isize,
    __comp: *mut FirstLessThan_unique_ptr_DomainDispatcher,
    __proj: *mut __identity,
) -> __wrap_iter_ed40 {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_b1b7(&raw mut m, l2);
        if __invoke_2f58(__comp, __invoke___identity_ref_c21d(*__proj, m.op_deref()), __value) {
            __first = *__wrap_iter_ed40::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_d79b(
    mut __first: __wrap_iter_CaseInfo_ptr,
    __value: *const CaseInfo,
    mut __len: isize,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_CaseInfo_ptr {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance___wrap_iter_CaseInfo_ptr_isize(&raw mut m, l2);
        if __invoke_Lambda_ref_5862(__comp, *__invoke___identity_ref_CaseInfo_ref(*__proj, m.op_deref()), *__value) {
            __first = *__wrap_iter_CaseInfo_ptr::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_6335(
    mut __first: __wrap_iter_WasmExport_ptr,
    __value: *const WasmExport,
    mut __len: isize,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_WasmExport_ptr {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance___wrap_iter_WasmExport_ptr_isize(&raw mut m, l2);
        if __invoke_Lambda_ref_4e8f(__comp, *__invoke___identity_ref_WasmExport_ref(*__proj, m.op_deref()), *__value) {
            __first = *__wrap_iter_WasmExport_ptr::op_inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_40c8(
    mut __first: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    mut __len: isize,
    __comp: *mut MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda,
    __proj: *mut __identity,
) -> *mut pair_i32_Node_ptr {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_pair_i32_Node_ptr_ptr_isize(&raw mut m, l2);
        if __invoke_Lambda_ref_f68d(__comp, *__invoke___identity_ref_b7ce(*__proj, m), *__value) {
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
pub unsafe fn __lower_bound_bisecting_08c2(
    mut __first: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    mut __len: isize,
    __comp: *mut MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
    __proj: *mut __identity,
) -> *mut pair_i32_Node_ptr {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_pair_i32_Node_ptr_ptr_isize(&raw mut m, l2);
        if __invoke_Lambda_ref_9cc5(__comp, *__invoke___identity_ref_b7ce(*__proj, m), *__value) {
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
pub unsafe fn __lower_bound_bisecting_0e2d(
    mut __first: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    mut __len: isize,
    __comp: *mut MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
    __proj: *mut __identity,
) -> *mut pair_i32_Node_ptr {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_pair_i32_Node_ptr_ptr_isize(&raw mut m, l2);
        if __invoke_Lambda_ref_3295(__comp, *__invoke___identity_ref_b7ce(*__proj, m), *__value) {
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
pub unsafe fn __lower_bound_bisecting_556c(
    mut __first: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    mut __len: isize,
    __comp: *mut MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
    __proj: *mut __identity,
) -> *mut pair_i32_Node_ptr {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_pair_i32_Node_ptr_ptr_isize(&raw mut m, l2);
        if __invoke_Lambda_ref_fa75(__comp, *__invoke___identity_ref_b7ce(*__proj, m), *__value) {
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
pub unsafe fn __lower_bound_bisecting_f587(
    mut __first: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    mut __len: isize,
    __comp: *mut MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
    __proj: *mut __identity,
) -> *mut pair_i32_Node_ptr {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_pair_i32_Node_ptr_ptr_isize(&raw mut m, l2);
        if __invoke_Lambda_ref_079a(__comp, *__invoke___identity_ref_b7ce(*__proj, m), *__value) {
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
pub unsafe fn __lower_bound_bisecting_45df(
    mut __first: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    mut __len: isize,
    __comp: *mut MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
    __proj: *mut __identity,
) -> *mut pair_i32_Node_ptr {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_pair_i32_Node_ptr_ptr_isize(&raw mut m, l2);
        if __invoke_Lambda_ref_f388(__comp, *__invoke___identity_ref_b7ce(*__proj, m), *__value) {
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
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_Flag_ptr_isize(&raw mut m, l2);
        if __invoke_Lambda_ref_Flag_ref_void_ptr_ref(__comp, __invoke___identity_ref_Flag_ref(*__proj, m), *__value) {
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
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_LiveRange_ptr_ptr_isize(&raw mut m, l2);
        if __invoke_Lambda_ref_e0bb(__comp, *__invoke___identity_ref_LiveRange_ptr_ref(*__proj, m), *__value) {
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
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_LiveRange_ptr_ptr_isize(&raw mut m, l2);
        if __invoke_0d25(*__comp, *__invoke___identity_ref_LiveRange_ptr_ref(*__proj, m), *__value) {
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
pub unsafe fn __lower_bound_bisecting_7a5a(
    mut __first: *mut *mut ObjectData,
    __value: *const *const ObjectData,
    mut __len: isize,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> *mut *mut ObjectData {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_ObjectData_ptr_ptr_isize(&raw mut m, l2);
        if __invoke___less_ref_48e2(*__comp, *__invoke___identity_ref_cf37(*__proj, m), *__value) {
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
pub unsafe fn __lower_bound_bisecting_cc2e(
    mut __first: *mut *mut ObjectData,
    __value: *const *mut ObjectData,
    mut __len: isize,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> *mut *mut ObjectData {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_ObjectData_ptr_ptr_isize(&raw mut m, l2);
        if __invoke___less_ref_f25a(*__comp, *__invoke___identity_ref_cf37(*__proj, m), *__value) {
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
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_TopLevelLiveRange_ptr_ptr_isize(&raw mut m, l2);
        if __invoke_2c67(*__comp, *__invoke___identity_ref_516e(*__proj, m), *__value) {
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
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_UseInterval_ptr_isize(&raw mut m, l2);
        if __invoke_Lambda_ref_1285(
            __comp,
            *__Cr___invoke___identity_ref_UseInterval_ref___identity_ref_UseInterval_ref_88_d0839(*__proj, m),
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
pub unsafe fn __lower_bound_bisecting_8b28(
    mut __first: *mut UseInterval,
    __value: *const UseInterval,
    mut __len: isize,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> *mut UseInterval {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_UseInterval_ptr_isize(&raw mut m, l2);
        if __invoke___less_ref_62cb(
            *__comp,
            *__Cr___invoke___identity_ref_UseInterval_ref___identity_ref_UseInterval_ref_88_d0839(*__proj, m),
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
pub unsafe fn __lower_bound_bisecting_384c(
    mut __first: *mut *mut UsePosition,
    __value: *const LifetimePosition,
    mut __len: isize,
    __comp: *mut LiveRange_SplitAt_Lambda_433,
    __proj: *mut __identity,
) -> *mut *mut UsePosition {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_UsePosition_ptr_ptr_isize(&raw mut m, l2);
        if __invoke_Lambda_ref_c457(__comp, *__invoke___identity_ref_1045(*__proj, m), *__value) {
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
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_UsePosition_ptr_ptr_isize(&raw mut m, l2);
        if __invoke_Lambda_ref_6d3a(__comp, *__invoke___identity_ref_1045(*__proj, m), *__value) {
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
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_const_UsePosition_ptr_ptr_isize(&raw mut m, l2);
        if __invoke_Lambda_ref_87e9(__comp, *__invoke___identity_ref_6b99(*__proj, m), *__value) {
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
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_Case_ptr_isize(&raw mut m, l2);
        if __Cr___invoke_Lambda_ref_Case_ref_Case_ref_Lambda_ref_Case_ref_Case_ref_88_42cd6(
            __comp,
            *__invoke___identity_ref_Case_ref(*__proj, m),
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
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_Tree_ptr_ptr_isize(&raw mut m, l2);
        if __invoke_Lambda_ref_6b02(__comp, __invoke___identity_ref_Tree_ptr_ref(*__proj, m), __value) {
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
    __comp: *mut ZoneList_Tree_ptr_StableSort_Lambda_Lambda,
    __proj: *mut __identity,
) -> *mut *mut Tree {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__ClassicAlgPolicy::advance_Tree_ptr_ptr_isize(&raw mut m, l2);
        if __invoke_Lambda_ref_e93e(__comp, __invoke___identity_ref_Tree_ptr_ref(*__proj, m), __value) {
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
        let l2 = __half_positive_isize_0(__len);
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
        let l2 = __half_positive_isize_0(__len);
        let mut m = __first;
        _IterOps__RangeAlgPolicy::advance.call_const_LoopInfo_ptr(&raw mut m, l2);
        let a_2 = __Cr___invoke_member_ref_LoopInfo_ref_member_ref_LoopInfo_ref_88_f8066(__proj, m);
        if __invoke_less_ref_i32_i32_ref(*__comp, a_2, *__value) {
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
    __comp: *mut crate::lib::__functional::operations::less,
    __proj: *mut TransitionArray_BinarySearchName_Lambda,
) -> iota_view_i32_i32___iterator {
    while __len != 0 {
        let l2 = __half_positive_isize_0(__len);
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
    __comp: *mut __less,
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
    __comp: *mut __less,
    __proj: *mut __identity,
) -> *const i32 {
    let dist = _IterOps__ClassicAlgPolicy::distance_const_i32_ptr(__first, __last);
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
    let dist = _IterOps__ClassicAlgPolicy::distance_const_u32_ptr(__first, __last);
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
    let dist = _IterOps__ClassicAlgPolicy::distance_const_UseInterval_ptr(__first, __last);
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
    let dist = _IterOps__ClassicAlgPolicy::distance_1b49(__first, __last);
    __lower_bound_bisecting_0ad9(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_8fd4(
    __first: *const DeserializerDescriptor_Field,
    __last: *const DeserializerDescriptor_Field,
    __value: *const span_const_i8,
    __comp: *mut DeserializerDescriptor_DeserializeField_Lambda,
    __proj: *mut __identity,
) -> *const DeserializerDescriptor_Field {
    let dist = _IterOps__ClassicAlgPolicy::distance_const_Field_ptr(__first, __last);
    __lower_bound_bisecting_f071(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_e737(
    __first: __wrap_iter_const_i32_ptr,
    __last: __wrap_iter_const_i32_ptr,
    __value: *const i32,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> __wrap_iter_const_i32_ptr {
    let dist = _IterOps__ClassicAlgPolicy::distance___wrap_iter_const_i32_ptr(__first, __last);
    __lower_bound_bisecting_c14f(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_afc1(
    __first: __wrap_iter_const_pair_i32_i32_ptr,
    __last: __wrap_iter_const_pair_i32_i32_ptr,
    __value: *const pair_i32_i32,
    __comp: *mut Option<unsafe fn(*const pair_i32_i32, *const pair_i32_i32) -> bool>,
    __proj: *mut __identity,
) -> __wrap_iter_const_pair_i32_i32_ptr {
    let dist = _IterOps__ClassicAlgPolicy::distance_cb25(__first, __last);
    __lower_bound_bisecting_cb39(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_1697(
    __first: __wrap_iter_6549,
    __last: __wrap_iter_6549,
    __value: *const span_const_u8,
    __comp: *mut FindByFirst_span_const_u8_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_6549 {
    let dist = _IterOps__ClassicAlgPolicy::distance_57fc(__first, __last);
    __lower_bound_bisecting_730b(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_6434(
    __first: __wrap_iter_bf30,
    __last: __wrap_iter_bf30,
    __value: *const span_const_u8,
    __comp: *mut FindByFirst_DomainDispatcher_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_bf30 {
    let dist = _IterOps__ClassicAlgPolicy::distance_e64b(__first, __last);
    __lower_bound_bisecting_1f7a(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_55ee(
    __first: __wrap_iter_5547,
    __last: __wrap_iter_5547,
    __value: *const span_const_u8,
    __comp: *mut v8_crdtp_FindByFirst_member_Lambda_34_dc7f0,
    __proj: *mut __identity,
) -> __wrap_iter_5547 {
    let dist = _IterOps__ClassicAlgPolicy::distance_491c(__first, __last);
    __lower_bound_bisecting_1438(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_6293(
    __first: __wrap_iter_1158,
    __last: __wrap_iter_1158,
    __value: *const span_const_u8,
    __comp: *mut v8_crdtp_FindByFirst_member_Lambda_34_de916,
    __proj: *mut __identity,
) -> __wrap_iter_1158 {
    let dist = _IterOps__ClassicAlgPolicy::distance_ede6(__first, __last);
    __lower_bound_bisecting_0706(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_b423(
    __first: __wrap_iter_7cd1,
    __last: __wrap_iter_7cd1,
    __value: *const span_const_u8,
    __comp: *mut v8_crdtp_FindByFirst_member_Lambda_34_dbfbf,
    __proj: *mut __identity,
) -> __wrap_iter_7cd1 {
    let dist = _IterOps__ClassicAlgPolicy::distance_9400(__first, __last);
    __lower_bound_bisecting_93f1(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_b03b(
    __first: __wrap_iter_90f4,
    __last: __wrap_iter_90f4,
    __value: *const span_const_u8,
    __comp: *mut v8_crdtp_FindByFirst_member_Lambda_34_59b5d,
    __proj: *mut __identity,
) -> __wrap_iter_90f4 {
    let dist = _IterOps__ClassicAlgPolicy::distance_a759(__first, __last);
    __lower_bound_bisecting_b0d1(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_d018(
    __first: __wrap_iter_93dc,
    __last: __wrap_iter_93dc,
    __value: *const span_const_u8,
    __comp: *mut v8_crdtp_FindByFirst_member_Lambda_34_73dee,
    __proj: *mut __identity,
) -> __wrap_iter_93dc {
    let dist = _IterOps__ClassicAlgPolicy::distance_452f(__first, __last);
    __lower_bound_bisecting_703f(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_8965(
    __first: __wrap_iter_9fa1,
    __last: __wrap_iter_9fa1,
    __value: *const span_const_u8,
    __comp: *mut v8_crdtp_FindByFirst_member_Lambda_34_9708d,
    __proj: *mut __identity,
) -> __wrap_iter_9fa1 {
    let dist = _IterOps__ClassicAlgPolicy::distance_fd18(__first, __last);
    __lower_bound_bisecting_6914(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_2cea(
    __first: __wrap_iter_const_pair_u32_u32_ptr,
    __last: __wrap_iter_const_pair_u32_u32_ptr,
    __value: *const pair_u32_i32,
    __comp: *mut WasmDecoder_FullValidationTag_ctor_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_pair_u32_u32_ptr {
    let dist = _IterOps__ClassicAlgPolicy::distance_1ae7(__first, __last);
    __lower_bound_bisecting_e57d(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_c426(
    __first: __wrap_iter_const_pair_u32_u32_ptr,
    __last: __wrap_iter_const_pair_u32_u32_ptr,
    __value: *const pair_u32_i32,
    __comp: *mut WasmDecoder_NoValidationTag_ctor_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_pair_u32_u32_ptr {
    let dist = _IterOps__ClassicAlgPolicy::distance_1ae7(__first, __last);
    __lower_bound_bisecting_8550(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_7b7b(
    __first: __wrap_iter_const_pair_u32_u32_ptr,
    __last: __wrap_iter_const_pair_u32_u32_ptr,
    __value: *const pair_u32_i32,
    __comp: *mut WasmDecoder_FullValidationTag_1_ctor_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_pair_u32_u32_ptr {
    let dist = _IterOps__ClassicAlgPolicy::distance_1ae7(__first, __last);
    __lower_bound_bisecting_8b70(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_7dad(
    __first: __wrap_iter_const_SourcePositionTuple_ptr,
    __last: __wrap_iter_const_SourcePositionTuple_ptr,
    __value: *const SourcePositionTable_SourcePositionTuple,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> __wrap_iter_const_SourcePositionTuple_ptr {
    let dist = _IterOps__ClassicAlgPolicy::distance_a682(__first, __last);
    __lower_bound_bisecting_7f2f(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_c383(
    __first: __wrap_iter_const_Entry_ptr,
    __last: __wrap_iter_const_Entry_ptr,
    __value: *const DebugSideTable_Entry,
    __comp: *mut DebugSideTable_EntryPositionLess,
    __proj: *mut __identity,
) -> __wrap_iter_const_Entry_ptr {
    let dist = _IterOps__ClassicAlgPolicy::distance___wrap_iter_const_Entry_ptr(__first, __last);
    __lower_bound_bisecting_4e63(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_021b(
    __first: __Cr___wrap_iter_const_Value_ptr_6149b,
    __last: __Cr___wrap_iter_const_Value_ptr_6149b,
    __value: *const i32,
    __comp: *mut DebugSideTable_Entry_FindChangedValue_Lambda,
    __proj: *mut __identity,
) -> __Cr___wrap_iter_const_Value_ptr_6149b {
    let dist = _IterOps__ClassicAlgPolicy::distance___wrap_iter_const_Value_ptr(__first, __last);
    __lower_bound_bisecting_c9af(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_9f27(
    __first: __wrap_iter_i32_ptr,
    __last: __wrap_iter_i32_ptr,
    __value: *const i32,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> __wrap_iter_i32_ptr {
    let dist = _IterOps__ClassicAlgPolicy::distance___wrap_iter_i32_ptr(__first, __last);
    __lower_bound_bisecting_a2c9(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_20ad(
    __first: __wrap_iter_0d59,
    __last: __wrap_iter_0d59,
    __value: *const pair_span_const_u8_span_const_u8,
    __comp: *mut FirstLessThan_span_const_u8,
    __proj: *mut __identity,
) -> __wrap_iter_0d59 {
    let dist = _IterOps__ClassicAlgPolicy::distance_5c35(__first, __last);
    __lower_bound_bisecting_e08b(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_86b0(
    __first: __wrap_iter_ed40,
    __last: __wrap_iter_ed40,
    __value: *const pair_span_const_u8_f2cd,
    __comp: *mut FirstLessThan_unique_ptr_DomainDispatcher,
    __proj: *mut __identity,
) -> __wrap_iter_ed40 {
    let dist = _IterOps__ClassicAlgPolicy::distance_ecb0(__first, __last);
    __lower_bound_bisecting_96d7(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_56c9(
    __first: __wrap_iter_CaseInfo_ptr,
    __last: __wrap_iter_CaseInfo_ptr,
    __value: *const CaseInfo,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_CaseInfo_ptr {
    let dist = _IterOps__ClassicAlgPolicy::distance___wrap_iter_CaseInfo_ptr(__first, __last);
    __lower_bound_bisecting_d79b(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_07a7(
    __first: __wrap_iter_WasmExport_ptr,
    __last: __wrap_iter_WasmExport_ptr,
    __value: *const WasmExport,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_WasmExport_ptr {
    let dist = _IterOps__ClassicAlgPolicy::distance___wrap_iter_WasmExport_ptr(__first, __last);
    __lower_bound_bisecting_6335(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_e19c(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda,
    __proj: *mut __identity,
) -> *mut pair_i32_Node_ptr {
    let dist = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__first, __last);
    __lower_bound_bisecting_40c8(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_868d(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
    __proj: *mut __identity,
) -> *mut pair_i32_Node_ptr {
    let dist = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__first, __last);
    __lower_bound_bisecting_08c2(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_aeee(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
    __proj: *mut __identity,
) -> *mut pair_i32_Node_ptr {
    let dist = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__first, __last);
    __lower_bound_bisecting_0e2d(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_ce5a(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
    __proj: *mut __identity,
) -> *mut pair_i32_Node_ptr {
    let dist = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__first, __last);
    __lower_bound_bisecting_556c(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_59f5(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
    __proj: *mut __identity,
) -> *mut pair_i32_Node_ptr {
    let dist = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__first, __last);
    __lower_bound_bisecting_f587(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_b7b1(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
    __proj: *mut __identity,
) -> *mut pair_i32_Node_ptr {
    let dist = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__first, __last);
    __lower_bound_bisecting_45df(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_2cff(
    __first: *mut Flag,
    __last: *mut Flag,
    __value: *const *const rt::c_void,
    __comp: *mut FindFlagByPointer_Lambda,
    __proj: *mut __identity,
) -> *mut Flag {
    let dist = _IterOps__ClassicAlgPolicy::distance_Flag_ptr(__first, __last);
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
    let dist = _IterOps__ClassicAlgPolicy::distance_LiveRange_ptr_ptr(__first, __last);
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
    let dist = _IterOps__ClassicAlgPolicy::distance_LiveRange_ptr_ptr(__first, __last);
    __lower_bound_bisecting_18bc(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_55ac(
    __first: *mut *mut ObjectData,
    __last: *mut *mut ObjectData,
    __value: *const *const ObjectData,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> *mut *mut ObjectData {
    let dist = _IterOps__ClassicAlgPolicy::distance_ObjectData_ptr_ptr(__first, __last);
    __lower_bound_bisecting_7a5a(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_f8d4(
    __first: *mut *mut ObjectData,
    __last: *mut *mut ObjectData,
    __value: *const *mut ObjectData,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> *mut *mut ObjectData {
    let dist = _IterOps__ClassicAlgPolicy::distance_ObjectData_ptr_ptr(__first, __last);
    __lower_bound_bisecting_cc2e(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_ab0f(
    __first: *mut *mut TopLevelLiveRange,
    __last: *mut *mut TopLevelLiveRange,
    __value: *const *mut TopLevelLiveRange,
    __comp: *mut LiveRangeOrdering,
    __proj: *mut __identity,
) -> *mut *mut TopLevelLiveRange {
    let dist = _IterOps__ClassicAlgPolicy::distance_TopLevelLiveRange_ptr_ptr(__first, __last);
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
    let dist = _IterOps__ClassicAlgPolicy::distance_UseInterval_ptr(__first, __last);
    __lower_bound_bisecting_06a0(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_daa6(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    __value: *const UseInterval,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> *mut UseInterval {
    let dist = _IterOps__ClassicAlgPolicy::distance_UseInterval_ptr(__first, __last);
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
    let dist = _IterOps__ClassicAlgPolicy::distance_UsePosition_ptr_ptr(__first, __last);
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
    let dist = _IterOps__ClassicAlgPolicy::distance_UsePosition_ptr_ptr(__first, __last);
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
    let dist = _IterOps__ClassicAlgPolicy::distance_const_UsePosition_ptr_ptr(__first, __last);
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
    let dist = _IterOps__ClassicAlgPolicy::distance_Case_ptr(__first, __last);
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
    let dist = _IterOps__ClassicAlgPolicy::distance_Tree_ptr_ptr(__first, __last);
    __lower_bound_bisecting_6ab8(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound_6df6(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    __value: *const *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_Lambda_Lambda,
    __proj: *mut __identity,
) -> *mut *mut Tree {
    let dist = _IterOps__ClassicAlgPolicy::distance_Tree_ptr_ptr(__first, __last);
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
    let dist: isize = _IterOps__RangeAlgPolicy::distance.call_LoopInfo_ptr_ref_4672(__first, __last);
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
    let dist: isize = _IterOps__RangeAlgPolicy::distance.call_LoopInfo_ptr_ref_4672(__first, __last);
    __lower_bound_bisecting__RangeAlgPolicy_4e76(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn __lower_bound__RangeAlgPolicy_f834(
    __first: iota_view_i32_i32___iterator,
    __last: iota_view_i32_i32___iterator,
    __value: *const u32,
    __comp: *mut crate::lib::__functional::operations::less,
    __proj: *mut TransitionArray_BinarySearchName_Lambda,
) -> iota_view_i32_i32___iterator {
    let dist: isize = _IterOps__RangeAlgPolicy::distance.call___iterator_ref___iterator(__first, __last);
    __lower_bound_bisecting__RangeAlgPolicy_55c8(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn lower_bound_Iterator__i32___less(
    __first: HandlerTable_LookupReturn_Iterator_,
    __last: HandlerTable_LookupReturn_Iterator_,
    __value: *const i32,
    mut __comp: __less,
) -> HandlerTable_LookupReturn_Iterator_ {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_f464(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_const_i32_ptr_i32___less_ref(
    __first: *const i32,
    __last: *const i32,
    __value: *const i32,
    __comp: *mut __less,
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
    __value: *const span_const_i8,
    mut __comp: DeserializerDescriptor_DeserializeField_Lambda,
) -> *const DeserializerDescriptor_Field {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_8fd4(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_64e7(
    __first: __wrap_iter_const_i32_ptr,
    __last: __wrap_iter_const_i32_ptr,
    __value: *const i32,
    __comp: *mut __less,
) -> __wrap_iter_const_i32_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_e737(__first, __last, __value, __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_00fe(
    __first: __wrap_iter_const_pair_i32_i32_ptr,
    __last: __wrap_iter_const_pair_i32_i32_ptr,
    __value: *const pair_i32_i32,
    mut __comp: Option<unsafe fn(*const pair_i32_i32, *const pair_i32_i32) -> bool>,
) -> __wrap_iter_const_pair_i32_i32_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_afc1(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_4e75(
    __first: __wrap_iter_6549,
    __last: __wrap_iter_6549,
    __value: *const span_const_u8,
    mut __comp: FindByFirst_span_const_u8_Lambda,
) -> __wrap_iter_6549 {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_1697(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_552f(
    __first: __wrap_iter_bf30,
    __last: __wrap_iter_bf30,
    __value: *const span_const_u8,
    mut __comp: FindByFirst_DomainDispatcher_Lambda,
) -> __wrap_iter_bf30 {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_6434(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_f9f7(
    __first: __wrap_iter_5547,
    __last: __wrap_iter_5547,
    __value: *const span_const_u8,
    mut __comp: v8_crdtp_FindByFirst_member_Lambda_34_dc7f0,
) -> __wrap_iter_5547 {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_55ee(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_a880(
    __first: __wrap_iter_1158,
    __last: __wrap_iter_1158,
    __value: *const span_const_u8,
    mut __comp: v8_crdtp_FindByFirst_member_Lambda_34_de916,
) -> __wrap_iter_1158 {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_6293(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_d3d5(
    __first: __wrap_iter_7cd1,
    __last: __wrap_iter_7cd1,
    __value: *const span_const_u8,
    mut __comp: v8_crdtp_FindByFirst_member_Lambda_34_dbfbf,
) -> __wrap_iter_7cd1 {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_b423(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_0ac3(
    __first: __wrap_iter_90f4,
    __last: __wrap_iter_90f4,
    __value: *const span_const_u8,
    mut __comp: v8_crdtp_FindByFirst_member_Lambda_34_59b5d,
) -> __wrap_iter_90f4 {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_b03b(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_365e(
    __first: __wrap_iter_93dc,
    __last: __wrap_iter_93dc,
    __value: *const span_const_u8,
    mut __comp: v8_crdtp_FindByFirst_member_Lambda_34_73dee,
) -> __wrap_iter_93dc {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_d018(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_4d37(
    __first: __wrap_iter_9fa1,
    __last: __wrap_iter_9fa1,
    __value: *const span_const_u8,
    mut __comp: v8_crdtp_FindByFirst_member_Lambda_34_9708d,
) -> __wrap_iter_9fa1 {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_8965(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_7380(
    __first: __wrap_iter_const_pair_u32_u32_ptr,
    __last: __wrap_iter_const_pair_u32_u32_ptr,
    __value: *const pair_u32_i32,
    mut __comp: WasmDecoder_FullValidationTag_ctor_Lambda,
) -> __wrap_iter_const_pair_u32_u32_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_2cea(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_17fc(
    __first: __wrap_iter_const_pair_u32_u32_ptr,
    __last: __wrap_iter_const_pair_u32_u32_ptr,
    __value: *const pair_u32_i32,
    mut __comp: WasmDecoder_NoValidationTag_ctor_Lambda,
) -> __wrap_iter_const_pair_u32_u32_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_c426(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_222b(
    __first: __wrap_iter_const_pair_u32_u32_ptr,
    __last: __wrap_iter_const_pair_u32_u32_ptr,
    __value: *const pair_u32_i32,
    mut __comp: WasmDecoder_FullValidationTag_1_ctor_Lambda,
) -> __wrap_iter_const_pair_u32_u32_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_7b7b(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_8158(
    __first: __wrap_iter_const_SourcePositionTuple_ptr,
    __last: __wrap_iter_const_SourcePositionTuple_ptr,
    __value: *const SourcePositionTable_SourcePositionTuple,
    mut __comp: __less,
) -> __wrap_iter_const_SourcePositionTuple_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_7dad(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_6232(
    __first: __wrap_iter_const_Entry_ptr,
    __last: __wrap_iter_const_Entry_ptr,
    __value: *const DebugSideTable_Entry,
    mut __comp: DebugSideTable_EntryPositionLess,
) -> __wrap_iter_const_Entry_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_c383(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_b631(
    __first: __Cr___wrap_iter_const_Value_ptr_6149b,
    __last: __Cr___wrap_iter_const_Value_ptr_6149b,
    __value: *const i32,
    mut __comp: DebugSideTable_Entry_FindChangedValue_Lambda,
) -> __Cr___wrap_iter_const_Value_ptr_6149b {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_021b(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_c721(
    __first: __wrap_iter_i32_ptr,
    __last: __wrap_iter_i32_ptr,
    __value: *const i32,
    __comp: *mut __less,
) -> __wrap_iter_i32_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_9f27(__first, __last, __value, __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound___wrap_iter_i32_ptr_i32___less(
    __first: __wrap_iter_i32_ptr,
    __last: __wrap_iter_i32_ptr,
    __value: *const i32,
    mut __comp: __less,
) -> __wrap_iter_i32_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_9f27(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_6734(
    __first: __wrap_iter_0d59,
    __last: __wrap_iter_0d59,
    __value: *const pair_span_const_u8_span_const_u8,
    mut __comp: FirstLessThan_span_const_u8,
) -> __wrap_iter_0d59 {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_20ad(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_4795(
    __first: __wrap_iter_ed40,
    __last: __wrap_iter_ed40,
    __value: *const pair_span_const_u8_f2cd,
    mut __comp: FirstLessThan_unique_ptr_DomainDispatcher,
) -> __wrap_iter_ed40 {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_86b0(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_a063(
    __first: __wrap_iter_CaseInfo_ptr,
    __last: __wrap_iter_CaseInfo_ptr,
    __value: *const CaseInfo,
    mut __comp: SwitchInfo_CasesSortedByValue_Lambda,
) -> __wrap_iter_CaseInfo_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_56c9(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_f60b(
    __first: __wrap_iter_WasmExport_ptr,
    __last: __wrap_iter_WasmExport_ptr,
    __value: *const WasmExport,
    mut __comp: ModuleDecoderImpl_DecodeExportSection_Lambda,
) -> __wrap_iter_WasmExport_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_07a7(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_d36b(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    mut __comp: MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda,
) -> *mut pair_i32_Node_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_e19c(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_059a(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    mut __comp: MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
) -> *mut pair_i32_Node_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_868d(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_dd96(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    mut __comp: MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
) -> *mut pair_i32_Node_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_aeee(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_b075(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    mut __comp: MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
) -> *mut pair_i32_Node_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_ce5a(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_b178(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    mut __comp: MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
) -> *mut pair_i32_Node_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_59f5(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_75dd(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    mut __comp: MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
) -> *mut pair_i32_Node_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_b7b1(__first, __last, __value, &raw mut __comp, &raw mut proj)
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
pub unsafe fn lower_bound_6b35(
    __first: *mut *mut ObjectData,
    __last: *mut *mut ObjectData,
    __value: *const *const ObjectData,
    mut __comp: __less,
) -> *mut *mut ObjectData {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_55ac(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_a101(
    __first: *mut *mut ObjectData,
    __last: *mut *mut ObjectData,
    __value: *const *mut ObjectData,
    __comp: *mut __less,
) -> *mut *mut ObjectData {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_f8d4(__first, __last, __value, __comp, &raw mut proj)
}

#[inline]
pub unsafe fn lower_bound_f53d(
    __first: *mut *mut ObjectData,
    __last: *mut *mut ObjectData,
    __value: *const *mut ObjectData,
    mut __comp: __less,
) -> *mut *mut ObjectData {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound_f8d4(__first, __last, __value, &raw mut __comp, &raw mut proj)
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
    mut __comp: __less,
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
    mut __comp: ZoneList_Tree_ptr_StableSort_Lambda_Lambda,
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
    lower_bound_Iterator__i32___less(__first, __last, __value, rt::zeroed!(__less))
}

#[inline]
pub unsafe fn lower_bound_7c2d(
    __first: __wrap_iter_const_SourcePositionTuple_ptr,
    __last: __wrap_iter_const_SourcePositionTuple_ptr,
    __value: *const SourcePositionTable_SourcePositionTuple,
) -> __wrap_iter_const_SourcePositionTuple_ptr {
    lower_bound_8158(__first, __last, __value, rt::zeroed!(__less))
}

#[inline]
pub unsafe fn lower_bound___wrap_iter_i32_ptr_i32(
    __first: __wrap_iter_i32_ptr,
    __last: __wrap_iter_i32_ptr,
    __value: *const i32,
) -> __wrap_iter_i32_ptr {
    lower_bound___wrap_iter_i32_ptr_i32___less(__first, __last, __value, rt::zeroed!(__less))
}

#[inline]
pub unsafe fn lower_bound_5e1c(
    __first: *mut *mut ObjectData,
    __last: *mut *mut ObjectData,
    __value: *const *const ObjectData,
) -> *mut *mut ObjectData {
    lower_bound_6b35(__first, __last, __value, rt::zeroed!(__less))
}

#[inline]
pub unsafe fn lower_bound_e5be(
    __first: *mut *mut ObjectData,
    __last: *mut *mut ObjectData,
    __value: *const *mut ObjectData,
) -> *mut *mut ObjectData {
    lower_bound_f53d(__first, __last, __value, rt::zeroed!(__less))
}

#[inline]
pub unsafe fn lower_bound_UseInterval_ptr_UseInterval(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    __value: *const UseInterval,
) -> *mut UseInterval {
    lower_bound_UseInterval_ptr_63b9(__first, __last, __value, rt::zeroed!(__less))
}
