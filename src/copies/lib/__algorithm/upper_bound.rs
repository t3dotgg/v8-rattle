//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/upper_bound.h

use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__algorithm::comp::__less;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::lib::__utility::pair::pair_i32_i32;
use crate::src::compiler::backend::instruction_selector_impl::{CaseInfo, SwitchInfo_CasesSortedByValue_Lambda};
use crate::src::compiler::backend::register_allocator::{
    LifetimePosition, LinearScanAllocator_InactiveLiveRangeOrdering, LiveRange, LiveRangeOrdering,
    LiveRange_SplitAt_Lambda_405, UseInterval,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph_BlockOf_Lambda_686, Graph_BlockOf_Lambda_691};
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::copies::lib::__algorithm::half_positive::__half_positive_isize_0;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_0d59, __wrap_iter_56e2, __wrap_iter_CaseInfo_ptr, __wrap_iter_SpillSlotInfo_ptr,
    __wrap_iter_WasmExport_ptr, __wrap_iter_const_i32_ptr, __wrap_iter_const_pair_i32_i32_ptr,
    __wrap_iter_const_usize_ptr, __wrap_iter_ed40,
};
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_Case_ref_Case_ref_Lambda_ref_Case_ref_Case_ref_88_446fe,
    __Cr___invoke___identity_ref_UseInterval_ref___identity_ref_UseInterval_ref_88_d0839,
    __Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_10238,
    __Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_5a6cc, __invoke_3f66, __invoke_7cc1,
    __invoke_Lambda_ref_0873, __invoke_Lambda_ref_29b3, __invoke_Lambda_ref_2e66, __invoke_Lambda_ref_4aa3,
    __invoke_Lambda_ref_4cdd, __invoke_Lambda_ref_514b, __invoke_Lambda_ref_517a, __invoke_Lambda_ref_52e9,
    __invoke_Lambda_ref_55b1, __invoke_Lambda_ref_59be, __invoke_Lambda_ref_61ca, __invoke_Lambda_ref_6b7a,
    __invoke_Lambda_ref_8867, __invoke_Lambda_ref_9a9b, __invoke_Lambda_ref_c646, __invoke_Lambda_ref_e517,
    __invoke_Lambda_ref_f1d8, __invoke_Lambda_ref_i8_ptr_ref_i32_ref, __invoke___identity_ref_0921,
    __invoke___identity_ref_3925, __invoke___identity_ref_Block_ptr_ref, __invoke___identity_ref_CaseInfo_ref,
    __invoke___identity_ref_Case_ref, __invoke___identity_ref_LiveRange_ptr_ref,
    __invoke___identity_ref_MemoryRange_ref, __invoke___identity_ref_SpillSlotInfo_ref,
    __invoke___identity_ref_Tree_ptr_ref, __invoke___identity_ref_WasmExport_ref, __invoke___identity_ref_a364,
    __invoke___identity_ref_b7ce, __invoke___identity_ref_c21d, __invoke___identity_ref_pair_i32_i32_ref,
    __invoke___less_ref_usize_ref_usize_ref, __invoke_d7ed, __invoke_fb21, __invoke_fn_ref_3264,
};
use crate::src::copies::lib::__utility::pair::{
    pair_i32_Node_ptr, pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8,
};
use crate::src::diagnostics::unwinder::PCIsInCodePages_Lambda;
use crate::src::flags::flags::GetFlagByName_Lambda;
use crate::src::handles::traced_handles::ConservativeTracedHandlesNodeScanner_TryFindNode_Lambda;
use crate::src::maglev::maglev_reducer::{
    MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
    MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
    MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
    MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
    MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda, MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
};
use crate::src::maglev::maglev_regalloc::StraightForwardRegisterAllocator_AllocateSpillSlot_Lambda;
use crate::src::regexp::regexp_ast::Tree;
use crate::src::snapshot::embedded::embedded_data::{EmbeddedData_BuiltinLookupEntry, EmbeddedData_TryLookupCode_Lambda};
use crate::src::wasm::module_decoder_impl::ModuleDecoderImpl_DecodeExportSection_Lambda;
use crate::src::wasm::wasm_module::WasmExport;
use crate::src::zone::zone_list::{ZoneList_Tree_ptr_StableSort_Lambda_Lambda, ZoneList_Tree_ptr_StableSort_fn_Lambda};
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    FirstLessThan_span_const_u8, FirstLessThan_unique_ptr_DomainDispatcher,
};

#[inline]
pub unsafe fn __upper_bound_2d4c(
    mut __first: __wrap_iter_CaseInfo_ptr,
    __last: __wrap_iter_CaseInfo_ptr,
    __value: *const CaseInfo,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_CaseInfo_ptr {
    let mut len = _IterOps__ClassicAlgPolicy::distance___wrap_iter_CaseInfo_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next___wrap_iter_CaseInfo_ptr_ref(__first, half_len);
        if __invoke_Lambda_ref_e517(__comp, *__value, *__invoke___identity_ref_CaseInfo_ref(*__proj, mid.op_deref())) {
            len = half_len;
        } else {
            __first = *__wrap_iter_CaseInfo_ptr::op_inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_7b7a(
    mut __first: *mut UseInterval,
    __last: *mut UseInterval,
    __value: *const LifetimePosition,
    __comp: *mut LiveRange_SplitAt_Lambda_405,
    __proj: *mut __identity,
) -> *mut UseInterval {
    let mut len = _IterOps__ClassicAlgPolicy::distance_UseInterval_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_UseInterval_ptr_ref(__first, half_len);
        if __invoke_Lambda_ref_6b7a(
            __comp,
            *__value,
            *__Cr___invoke___identity_ref_UseInterval_ref___identity_ref_UseInterval_ref_88_d0839(*__proj, mid),
        ) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_e0fd(
    mut __first: *const *mut Block,
    __last: *const *mut Block,
    __value: *const OpIndex,
    __comp: *mut Graph_BlockOf_Lambda_686,
    __proj: *mut __identity,
) -> *const *mut Block {
    let mut len = _IterOps__ClassicAlgPolicy::distance_const_Block_ptr_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_Block_ptr_ptr_ref(__first, half_len);
        if __invoke_Lambda_ref_61ca(__comp, *__value, *__invoke___identity_ref_Block_ptr_ref(*__proj, mid)) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_0b96(
    mut __first: *const *mut Block,
    __last: *const *mut Block,
    __value: *const OpIndex,
    __comp: *mut Graph_BlockOf_Lambda_691,
    __proj: *mut __identity,
) -> *const *mut Block {
    let mut len = _IterOps__ClassicAlgPolicy::distance_const_Block_ptr_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_Block_ptr_ptr_ref(__first, half_len);
        if __invoke_Lambda_ref_9a9b(__comp, *__value, *__invoke___identity_ref_Block_ptr_ref(*__proj, mid)) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_09d3(
    mut __first: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
    __value: *const SwitchOp_Case,
    __comp: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253,
    __proj: *mut __identity,
) -> *mut SwitchOp_Case {
    let mut len = _IterOps__ClassicAlgPolicy::distance_Case_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_Case_ptr_ref(__first, half_len);
        if __Cr___invoke_Lambda_ref_Case_ref_Case_ref_Lambda_ref_Case_ref_Case_ref_88_446fe(
            __comp,
            *__value,
            *__invoke___identity_ref_Case_ref(*__proj, mid),
        ) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_ea42(
    mut __first: *const MemoryRange,
    __last: *const MemoryRange,
    __value: *const MemoryRange,
    __comp: *mut PCIsInCodePages_Lambda,
    __proj: *mut __identity,
) -> *const MemoryRange {
    let mut len = _IterOps__ClassicAlgPolicy::distance_const_MemoryRange_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_MemoryRange_ptr_ref(__first, half_len);
        if __invoke_Lambda_ref_514b(__comp, *__value, *__invoke___identity_ref_MemoryRange_ref(*__proj, mid)) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_656d(
    mut __first: __wrap_iter_const_i32_ptr,
    __last: __wrap_iter_const_i32_ptr,
    __value: *const *const i8,
    __comp: *mut GetFlagByName_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_i32_ptr {
    let mut len = _IterOps__ClassicAlgPolicy::distance___wrap_iter_const_i32_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next___wrap_iter_const_i32_ptr_ref(__first, half_len);
        if __invoke_Lambda_ref_i8_ptr_ref_i32_ref(
            __comp,
            *__value,
            *__Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_10238(*__proj, mid.op_deref()),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter_const_i32_ptr::op_inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_2d41(
    mut __first: __wrap_iter_56e2,
    __last: __wrap_iter_56e2,
    __value: *const *const rt::c_void,
    __comp: *mut ConservativeTracedHandlesNodeScanner_TryFindNode_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_56e2 {
    let mut len = _IterOps__ClassicAlgPolicy::distance_e33e(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_f264(__first, half_len);
        if __invoke_Lambda_ref_2e66(__comp, *__value, *__invoke___identity_ref_a364(*__proj, mid.op_deref())) {
            len = half_len;
        } else {
            __first = *__wrap_iter_56e2::op_inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_7586(
    mut __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda,
    __proj: *mut __identity,
) -> *mut pair_i32_Node_ptr {
    let mut len = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_pair_i32_Node_ptr_ptr_ref(__first, half_len);
        if __invoke_Lambda_ref_4aa3(__comp, *__value, *__invoke___identity_ref_b7ce(*__proj, mid)) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_d811(
    mut __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
    __proj: *mut __identity,
) -> *mut pair_i32_Node_ptr {
    let mut len = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_pair_i32_Node_ptr_ptr_ref(__first, half_len);
        if __invoke_Lambda_ref_0873(__comp, *__value, *__invoke___identity_ref_b7ce(*__proj, mid)) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_fea3(
    mut __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
    __proj: *mut __identity,
) -> *mut pair_i32_Node_ptr {
    let mut len = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_pair_i32_Node_ptr_ptr_ref(__first, half_len);
        if __invoke_Lambda_ref_f1d8(__comp, *__value, *__invoke___identity_ref_b7ce(*__proj, mid)) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_c501(
    mut __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
    __proj: *mut __identity,
) -> *mut pair_i32_Node_ptr {
    let mut len = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_pair_i32_Node_ptr_ptr_ref(__first, half_len);
        if __invoke_Lambda_ref_55b1(__comp, *__value, *__invoke___identity_ref_b7ce(*__proj, mid)) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_b941(
    mut __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
    __proj: *mut __identity,
) -> *mut pair_i32_Node_ptr {
    let mut len = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_pair_i32_Node_ptr_ptr_ref(__first, half_len);
        if __invoke_Lambda_ref_52e9(__comp, *__value, *__invoke___identity_ref_b7ce(*__proj, mid)) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_7d47(
    mut __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __value: *const pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
    __proj: *mut __identity,
) -> *mut pair_i32_Node_ptr {
    let mut len = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_pair_i32_Node_ptr_ptr_ref(__first, half_len);
        if __invoke_Lambda_ref_c646(__comp, *__value, *__invoke___identity_ref_b7ce(*__proj, mid)) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_bed8(
    mut __first: __wrap_iter_SpillSlotInfo_ptr,
    __last: __wrap_iter_SpillSlotInfo_ptr,
    __value: *const u32,
    __comp: *mut StraightForwardRegisterAllocator_AllocateSpillSlot_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_SpillSlotInfo_ptr {
    let mut len = _IterOps__ClassicAlgPolicy::distance___wrap_iter_SpillSlotInfo_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_8114(__first, half_len);
        if __invoke_Lambda_ref_4cdd(
            __comp,
            *__value,
            *__invoke___identity_ref_SpillSlotInfo_ref(*__proj, mid.op_deref()),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter_SpillSlotInfo_ptr::op_inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_5b47(
    mut __first: *const EmbeddedData_BuiltinLookupEntry,
    __last: *const EmbeddedData_BuiltinLookupEntry,
    __value: *const u32,
    __comp: *mut EmbeddedData_TryLookupCode_Lambda,
    __proj: *mut __identity,
) -> *const EmbeddedData_BuiltinLookupEntry {
    let mut len = _IterOps__ClassicAlgPolicy::distance_const_BuiltinLookupEntry_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_BuiltinLookupEntry_ptr_ref(__first, half_len);
        if __invoke_Lambda_ref_517a(__comp, *__value, *__invoke___identity_ref_3925(*__proj, mid)) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_914c(
    mut __first: __wrap_iter_WasmExport_ptr,
    __last: __wrap_iter_WasmExport_ptr,
    __value: *const WasmExport,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_WasmExport_ptr {
    let mut len = _IterOps__ClassicAlgPolicy::distance___wrap_iter_WasmExport_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next___wrap_iter_WasmExport_ptr_ref(__first, half_len);
        if __invoke_Lambda_ref_8867(__comp, *__value, *__invoke___identity_ref_WasmExport_ref(*__proj, mid.op_deref()))
        {
            len = half_len;
        } else {
            __first = *__wrap_iter_WasmExport_ptr::op_inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_5517(
    mut __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    __value: *const *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_fn_Lambda,
    __proj: *mut __identity,
) -> *mut *mut Tree {
    let mut len = _IterOps__ClassicAlgPolicy::distance_Tree_ptr_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_Tree_ptr_ptr_ref(__first, half_len);
        if __invoke_Lambda_ref_29b3(__comp, __value, __invoke___identity_ref_Tree_ptr_ref(*__proj, mid)) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_f379(
    mut __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    __value: *const *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_Lambda_Lambda,
    __proj: *mut __identity,
) -> *mut *mut Tree {
    let mut len = _IterOps__ClassicAlgPolicy::distance_Tree_ptr_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_Tree_ptr_ptr_ref(__first, half_len);
        if __invoke_Lambda_ref_59be(__comp, __value, __invoke___identity_ref_Tree_ptr_ref(*__proj, mid)) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_2d50(
    mut __first: __wrap_iter_const_pair_i32_i32_ptr,
    __last: __wrap_iter_const_pair_i32_i32_ptr,
    __value: *const pair_i32_i32,
    __comp: *mut Option<unsafe fn(*const pair_i32_i32, *const pair_i32_i32) -> bool>,
    __proj: *mut __identity,
) -> __wrap_iter_const_pair_i32_i32_ptr {
    let mut len = _IterOps__ClassicAlgPolicy::distance_cb25(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_38bf(__first, half_len);
        if __invoke_fn_ref_3264(*__comp, __value, __invoke___identity_ref_pair_i32_i32_ref(*__proj, mid.op_deref())) {
            len = half_len;
        } else {
            __first = *__wrap_iter_const_pair_i32_i32_ptr::op_inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_d8b9(
    mut __first: __wrap_iter_const_usize_ptr,
    __last: __wrap_iter_const_usize_ptr,
    __value: *const usize,
    __comp: *mut __less,
    __proj: *mut __identity,
) -> __wrap_iter_const_usize_ptr {
    let mut len = _IterOps__ClassicAlgPolicy::distance___wrap_iter_const_usize_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next___wrap_iter_const_usize_ptr_ref(__first, half_len);
        if __invoke___less_ref_usize_ref_usize_ref(
            *__comp,
            *__value,
            *__Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_5a6cc(*__proj, mid.op_deref()),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter_const_usize_ptr::op_inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_5c69(
    mut __first: *mut *mut LiveRange,
    __last: *mut *mut LiveRange,
    __value: *const *mut LiveRange,
    __comp: *mut LinearScanAllocator_InactiveLiveRangeOrdering,
    __proj: *mut __identity,
) -> *mut *mut LiveRange {
    let mut len = _IterOps__ClassicAlgPolicy::distance_LiveRange_ptr_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_LiveRange_ptr_ptr_ref(__first, half_len);
        if __invoke_3f66(*__comp, *__value, *__invoke___identity_ref_LiveRange_ptr_ref(*__proj, mid)) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_b99e(
    mut __first: *mut *mut LiveRange,
    __last: *mut *mut LiveRange,
    __value: *const *mut LiveRange,
    __comp: *mut LiveRangeOrdering,
    __proj: *mut __identity,
) -> *mut *mut LiveRange {
    let mut len = _IterOps__ClassicAlgPolicy::distance_LiveRange_ptr_ptr(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_LiveRange_ptr_ptr_ref(__first, half_len);
        if __invoke_fb21(*__comp, *__value, *__invoke___identity_ref_LiveRange_ptr_ref(*__proj, mid)) {
            len = half_len;
        } else {
            mid = mid.add(1);
            __first = mid;
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_554c(
    mut __first: __wrap_iter_0d59,
    __last: __wrap_iter_0d59,
    __value: *const pair_span_const_u8_span_const_u8,
    __comp: *mut FirstLessThan_span_const_u8,
    __proj: *mut __identity,
) -> __wrap_iter_0d59 {
    let mut len = _IterOps__ClassicAlgPolicy::distance_5c35(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_0410(__first, half_len);
        if __invoke_7cc1(__comp, __value, __invoke___identity_ref_0921(*__proj, mid.op_deref())) {
            len = half_len;
        } else {
            __first = *__wrap_iter_0d59::op_inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_4e6c(
    mut __first: __wrap_iter_ed40,
    __last: __wrap_iter_ed40,
    __value: *const pair_span_const_u8_f2cd,
    __comp: *mut FirstLessThan_unique_ptr_DomainDispatcher,
    __proj: *mut __identity,
) -> __wrap_iter_ed40 {
    let mut len = _IterOps__ClassicAlgPolicy::distance_ecb0(__first, __last);
    while len != 0 {
        let half_len = __half_positive_isize_0(len);
        let mut mid = _IterOps__ClassicAlgPolicy::next_f4d1(__first, half_len);
        if __invoke_d7ed(__comp, __value, __invoke___identity_ref_c21d(*__proj, mid.op_deref())) {
            len = half_len;
        } else {
            __first = *__wrap_iter_ed40::op_inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn upper_bound_521c(
    __first: *const MemoryRange,
    __last: *const MemoryRange,
    __value: *const MemoryRange,
    mut __comp: PCIsInCodePages_Lambda,
) -> *const MemoryRange {
    __upper_bound_ea42(__first, __last, __value, &raw mut __comp, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn upper_bound_1435(
    __first: *const EmbeddedData_BuiltinLookupEntry,
    __last: *const EmbeddedData_BuiltinLookupEntry,
    __value: *const u32,
    mut __comp: EmbeddedData_TryLookupCode_Lambda,
) -> *const EmbeddedData_BuiltinLookupEntry {
    __upper_bound_5b47(__first, __last, __value, &raw mut __comp, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn upper_bound_4d15(
    __first: __wrap_iter_const_i32_ptr,
    __last: __wrap_iter_const_i32_ptr,
    __value: *const *const i8,
    mut __comp: GetFlagByName_Lambda,
) -> __wrap_iter_const_i32_ptr {
    __upper_bound_656d(__first, __last, __value, &raw mut __comp, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn upper_bound_0f81(
    __first: __wrap_iter_56e2,
    __last: __wrap_iter_56e2,
    __value: *const *const rt::c_void,
    mut __comp: ConservativeTracedHandlesNodeScanner_TryFindNode_Lambda,
) -> __wrap_iter_56e2 {
    __upper_bound_2d41(__first, __last, __value, &raw mut __comp, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn upper_bound_b378(
    __first: __wrap_iter_const_pair_i32_i32_ptr,
    __last: __wrap_iter_const_pair_i32_i32_ptr,
    __value: *const pair_i32_i32,
    mut __comp: Option<unsafe fn(*const pair_i32_i32, *const pair_i32_i32) -> bool>,
) -> __wrap_iter_const_pair_i32_i32_ptr {
    __upper_bound_2d50(__first, __last, __value, &raw mut __comp, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn upper_bound_d6b8(
    __first: __wrap_iter_const_usize_ptr,
    __last: __wrap_iter_const_usize_ptr,
    __value: *const usize,
    mut __comp: __less,
) -> __wrap_iter_const_usize_ptr {
    __upper_bound_d8b9(__first, __last, __value, &raw mut __comp, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn upper_bound_105e(
    __first: __wrap_iter_SpillSlotInfo_ptr,
    __last: __wrap_iter_SpillSlotInfo_ptr,
    __value: *const u32,
    mut __comp: StraightForwardRegisterAllocator_AllocateSpillSlot_Lambda,
) -> __wrap_iter_SpillSlotInfo_ptr {
    __upper_bound_bed8(__first, __last, __value, &raw mut __comp, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn upper_bound_7ae9(
    __first: *mut *mut LiveRange,
    __last: *mut *mut LiveRange,
    __value: *const *mut LiveRange,
    mut __comp: LinearScanAllocator_InactiveLiveRangeOrdering,
) -> *mut *mut LiveRange {
    __upper_bound_5c69(__first, __last, __value, &raw mut __comp, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn upper_bound_bab8(
    __first: *mut *mut LiveRange,
    __last: *mut *mut LiveRange,
    __value: *const *mut LiveRange,
    mut __comp: LiveRangeOrdering,
) -> *mut *mut LiveRange {
    __upper_bound_b99e(__first, __last, __value, &raw mut __comp, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn upper_bound_UseInterval_ptr_48cd(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    __value: *const LifetimePosition,
    mut __comp: LiveRange_SplitAt_Lambda_405,
) -> *mut UseInterval {
    __upper_bound_7b7a(__first, __last, __value, &raw mut __comp, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn upper_bound_7b3b(
    __first: *const *mut Block,
    __last: *const *mut Block,
    __value: *const OpIndex,
    mut __comp: Graph_BlockOf_Lambda_686,
) -> *const *mut Block {
    __upper_bound_e0fd(__first, __last, __value, &raw mut __comp, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn upper_bound_1321(
    __first: *const *mut Block,
    __last: *const *mut Block,
    __value: *const OpIndex,
    mut __comp: Graph_BlockOf_Lambda_691,
) -> *const *mut Block {
    __upper_bound_0b96(__first, __last, __value, &raw mut __comp, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn upper_bound_a9a0(
    __first: __wrap_iter_const_usize_ptr,
    __last: __wrap_iter_const_usize_ptr,
    __value: *const usize,
) -> __wrap_iter_const_usize_ptr {
    upper_bound_d6b8(__first, __last, __value, rt::zeroed!(__less))
}
