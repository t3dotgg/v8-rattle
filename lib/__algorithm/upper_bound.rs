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
use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::half_positive::__half_positive;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__wrap_iter, __wrap_iter_56e2, __wrap_iter_const_pair_i32_i32_ptr};
use crate::lib::__type_traits::invoke::{
    __Cr___invoke_T_T_T_88_1b239, __Cr___invoke_fn_ref_T_T_88_e6805, __invoke_Lambda_ref_CaseInfo_ref_CaseInfo_ref_88,
    __invoke_Lambda_ref_Case_ref_Case_ref_88, __invoke_Lambda_ref_WasmExport_ref_WasmExport_ref_88,
    __invoke_Lambda_ref_pair_i32_Node_ptr_ref_pair_i32_Node_, __invoke_LiveRangeOrdering_ref, __invoke___identity_ref,
};
use crate::lib::__utility::pair::pair;
use crate::lib::span::__Cr_span_af3c9;
use crate::src::compiler::backend::instruction_selector_impl::{CaseInfo, SwitchInfo_CasesSortedByValue_Lambda};
use crate::src::compiler::backend::register_allocator::{
    LifetimePosition, LinearScanAllocator_InactiveLiveRangeOrdering, LiveRange, LiveRangeOrdering,
    LiveRange_SplitAt_Lambda_405, UseInterval,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph_BlockOf_Lambda_686, Graph_BlockOf_Lambda_691};
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::copies::lib::__type_traits::invoke::{
    __invoke_3f66, __invoke_Lambda_ref_29b3, __invoke_Lambda_ref_2e66, __invoke_Lambda_ref_4cdd,
    __invoke_Lambda_ref_514b, __invoke_Lambda_ref_517a, __invoke_Lambda_ref_59be, __invoke_Lambda_ref_61ca,
    __invoke_Lambda_ref_6b7a, __invoke_Lambda_ref_9a9b, __invoke_Lambda_ref_i8_ptr_ref_i32_ref,
    __invoke___less_ref_usize_ref_usize_ref,
};
use crate::src::diagnostics::unwinder::PCIsInCodePages_Lambda;
use crate::src::flags::flags::GetFlagByName_Lambda;
use crate::src::handles::traced_handles::ConservativeTracedHandlesNodeScanner_TryFindNode_Lambda;
use crate::src::maglev::maglev_ir::Node;
use crate::src::maglev::maglev_reducer::MaglevReducer_FlushNodesToBlock_Lambda;
use crate::src::maglev::maglev_regalloc::{
    StraightForwardRegisterAllocator_AllocateSpillSlot_Lambda, StraightForwardRegisterAllocator_SpillSlotInfo,
};
use crate::src::regexp::regexp_ast::Tree;
use crate::src::regexp::regexp_compiler_tonode::Disjunction_SortConsecutiveAtoms_Lambda;
use crate::src::snapshot::embedded::embedded_data::{EmbeddedData_BuiltinLookupEntry, EmbeddedData_TryLookupCode_Lambda};
use crate::src::wasm::module_decoder_impl::ModuleDecoderImpl_DecodeExportSection_Lambda;
use crate::src::wasm::wasm_module::WasmExport;
use crate::src::zone::zone_list::{ZoneList_StableSort_Lambda, ZoneList_Tree_ptr_StableSort_fn_Lambda};
use crate::third_party::inspector_protocol::crdtp::dispatch::FirstLessThan;

#[inline]
pub unsafe fn __upper_bound_2d4c(
    mut __first: __wrap_iter<*mut CaseInfo>,
    __last: __wrap_iter<*mut CaseInfo>,
    __value: *const CaseInfo,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut CaseInfo> {
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<CaseInfo>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_f965f::<CaseInfo>(__first, half_len);
        if __invoke_Lambda_ref_CaseInfo_ref_CaseInfo_ref_88(
            __comp,
            *__value,
            *__invoke___identity_ref::<*mut CaseInfo>(*__proj, mid.op_deref()),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter::<*mut CaseInfo>::__Cr_op_inc_0be8d(&raw mut mid);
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
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<UseInterval>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_e1aa5::<UseInterval>(__first, half_len);
        if __invoke_Lambda_ref_6b7a(__comp, *__value, *__invoke___identity_ref::<*mut UseInterval>(*__proj, mid)) {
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
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_f2e39::<*mut Block>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_bf97d::<*mut Block>(__first, half_len);
        if __invoke_Lambda_ref_61ca(__comp, *__value, *__invoke___identity_ref::<*const *mut Block>(*__proj, mid)) {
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
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_f2e39::<*mut Block>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_bf97d::<*mut Block>(__first, half_len);
        if __invoke_Lambda_ref_9a9b(__comp, *__value, *__invoke___identity_ref::<*const *mut Block>(*__proj, mid)) {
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
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<SwitchOp_Case>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_e1aa5::<SwitchOp_Case>(__first, half_len);
        if __invoke_Lambda_ref_Case_ref_Case_ref_88(
            __comp,
            *__value,
            *__invoke___identity_ref::<*mut SwitchOp_Case>(*__proj, mid),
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
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_f2e39::<MemoryRange>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_bf97d::<MemoryRange>(__first, half_len);
        if __invoke_Lambda_ref_514b(__comp, *__value, *__invoke___identity_ref::<*const MemoryRange>(*__proj, mid)) {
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
    mut __first: __wrap_iter<*const i32>,
    __last: __wrap_iter<*const i32>,
    __value: *const *const i8,
    __comp: *mut GetFlagByName_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*const i32> {
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_2cfd9::<i32>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_dfadb::<i32>(__first, half_len);
        if __invoke_Lambda_ref_i8_ptr_ref_i32_ref(
            __comp,
            *__value,
            *__invoke___identity_ref::<*const i32>(*__proj, mid.op_deref()),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter::<*const i32>::__Cr_op_inc_9f5ff(&raw mut mid);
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
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_2cfd9::<pair<*const rt::c_void, *const rt::c_void>>(
        __first, __last,
    );
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_dfadb::<
            pair<*const rt::c_void, *const rt::c_void>,
        >(__first, half_len);
        if __invoke_Lambda_ref_2e66(
            __comp,
            *__value,
            *__invoke___identity_ref::<*const pair<*const rt::c_void, *const rt::c_void>>(*__proj, mid.op_deref()),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter_56e2::__Cr_op_inc_9f5ff(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_pair_i32_Node_ptr_ptr<T: Copy>(
    mut __first: *mut pair<i32, *mut Node>,
    __last: *mut pair<i32, *mut Node>,
    __value: *const pair<i32, *mut Node>,
    __comp: *mut MaglevReducer_FlushNodesToBlock_Lambda<T>,
    __proj: *mut __identity,
) -> *mut pair<i32, *mut Node> {
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<pair<i32, *mut Node>>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid =
            _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_e1aa5::<pair<i32, *mut Node>>(__first, half_len);
        if __invoke_Lambda_ref_pair_i32_Node_ptr_ref_pair_i32_Node_::<T>(
            __comp,
            *__value,
            *__invoke___identity_ref::<*mut pair<i32, *mut Node>>(*__proj, mid),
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
pub unsafe fn __upper_bound_bed8(
    mut __first: __wrap_iter<*mut StraightForwardRegisterAllocator_SpillSlotInfo>,
    __last: __wrap_iter<*mut StraightForwardRegisterAllocator_SpillSlotInfo>,
    __value: *const u32,
    __comp: *mut StraightForwardRegisterAllocator_AllocateSpillSlot_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut StraightForwardRegisterAllocator_SpillSlotInfo> {
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<
        StraightForwardRegisterAllocator_SpillSlotInfo,
    >(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_f965f::<
            StraightForwardRegisterAllocator_SpillSlotInfo,
        >(__first, half_len);
        if __invoke_Lambda_ref_4cdd(
            __comp,
            *__value,
            *__invoke___identity_ref::<*mut StraightForwardRegisterAllocator_SpillSlotInfo>(*__proj, mid.op_deref()),
        ) {
            len = half_len;
        } else {
            __first =
                *__wrap_iter::<*mut StraightForwardRegisterAllocator_SpillSlotInfo>::__Cr_op_inc_0be8d(&raw mut mid);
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
    let mut len =
        _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_f2e39::<EmbeddedData_BuiltinLookupEntry>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_bf97d::<EmbeddedData_BuiltinLookupEntry>(
            __first, half_len,
        );
        if __invoke_Lambda_ref_517a(
            __comp,
            *__value,
            *__invoke___identity_ref::<*const EmbeddedData_BuiltinLookupEntry>(*__proj, mid),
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
pub unsafe fn __upper_bound_914c(
    mut __first: __wrap_iter<*mut WasmExport>,
    __last: __wrap_iter<*mut WasmExport>,
    __value: *const WasmExport,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut WasmExport> {
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<WasmExport>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_f965f::<WasmExport>(__first, half_len);
        if __invoke_Lambda_ref_WasmExport_ref_WasmExport_ref_88(
            __comp,
            *__value,
            *__invoke___identity_ref::<*mut WasmExport>(*__proj, mid.op_deref()),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter::<*mut WasmExport>::__Cr_op_inc_0be8d(&raw mut mid);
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
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<*mut Tree>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_e1aa5::<*mut Tree>(__first, half_len);
        if __invoke_Lambda_ref_29b3(__comp, __value, __invoke___identity_ref::<*mut *mut Tree>(*__proj, mid)) {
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
    __comp: *mut ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda>,
    __proj: *mut __identity,
) -> *mut *mut Tree {
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<*mut Tree>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_e1aa5::<*mut Tree>(__first, half_len);
        if __invoke_Lambda_ref_59be(__comp, __value, __invoke___identity_ref::<*mut *mut Tree>(*__proj, mid)) {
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
    __value: *const pair<i32, i32>,
    __comp: *mut Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>,
    __proj: *mut __identity,
) -> __wrap_iter_const_pair_i32_i32_ptr {
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_2cfd9::<pair<i32, i32>>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_dfadb::<pair<i32, i32>>(__first, half_len);
        if __Cr___invoke_fn_ref_T_T_88_e6805::<*const pair<i32, i32>, *const pair<i32, i32>, bool>(
            *__comp,
            __value,
            __invoke___identity_ref::<*const pair<i32, i32>>(*__proj, mid.op_deref()),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter_const_pair_i32_i32_ptr::__Cr_op_inc_9f5ff(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}

#[inline]
pub unsafe fn __upper_bound_d8b9(
    mut __first: __wrap_iter<*const usize>,
    __last: __wrap_iter<*const usize>,
    __value: *const usize,
    __comp: *mut __Cr___less_9257e,
    __proj: *mut __identity,
) -> __wrap_iter<*const usize> {
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_2cfd9::<usize>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_dfadb::<usize>(__first, half_len);
        if __invoke___less_ref_usize_ref_usize_ref(
            *__comp,
            *__value,
            *__invoke___identity_ref::<*const usize>(*__proj, mid.op_deref()),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter::<*const usize>::__Cr_op_inc_9f5ff(&raw mut mid);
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
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<*mut LiveRange>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_e1aa5::<*mut LiveRange>(__first, half_len);
        if __invoke_3f66(*__comp, *__value, *__invoke___identity_ref::<*mut *mut LiveRange>(*__proj, mid)) {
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
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<*mut LiveRange>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_e1aa5::<*mut LiveRange>(__first, half_len);
        if __invoke_LiveRangeOrdering_ref(
            *__comp,
            *__value,
            *__invoke___identity_ref::<*mut *mut LiveRange>(*__proj, mid),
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
pub unsafe fn __upper_bound<T: Copy>(
    mut __first: __wrap_iter<*mut pair<__Cr_span_af3c9<u8, *const u8>, T>>,
    __last: __wrap_iter<*mut pair<__Cr_span_af3c9<u8, *const u8>, T>>,
    __value: *const pair<__Cr_span_af3c9<u8, *const u8>, T>,
    __comp: *mut FirstLessThan<T>,
    __proj: *mut __identity,
) -> __wrap_iter<*mut pair<__Cr_span_af3c9<u8, *const u8>, T>> {
    let mut len = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair<__Cr_span_af3c9<u8, *const u8>, T>>(
        __first, __last,
    );
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = _IterOps__ClassicAlgPolicy::__Cr_next_T_isize_149_f965f::<pair<__Cr_span_af3c9<u8, *const u8>, T>>(
            __first, half_len,
        );
        if __Cr___invoke_T_T_T_88_1b239::<T>(
            __comp,
            __value,
            __invoke___identity_ref::<*mut pair<__Cr_span_af3c9<u8, *const u8>, T>>(*__proj, mid.op_deref()),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter::<*mut pair<__Cr_span_af3c9<u8, *const u8>, T>>::__Cr_op_inc_0be8d(&raw mut mid);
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
    __first: __wrap_iter<*const i32>,
    __last: __wrap_iter<*const i32>,
    __value: *const *const i8,
    mut __comp: GetFlagByName_Lambda,
) -> __wrap_iter<*const i32> {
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
    __value: *const pair<i32, i32>,
    mut __comp: Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>,
) -> __wrap_iter_const_pair_i32_i32_ptr {
    __upper_bound_2d50(__first, __last, __value, &raw mut __comp, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn upper_bound_d6b8(
    __first: __wrap_iter<*const usize>,
    __last: __wrap_iter<*const usize>,
    __value: *const usize,
    mut __comp: __Cr___less_9257e,
) -> __wrap_iter<*const usize> {
    __upper_bound_d8b9(__first, __last, __value, &raw mut __comp, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn upper_bound_105e(
    __first: __wrap_iter<*mut StraightForwardRegisterAllocator_SpillSlotInfo>,
    __last: __wrap_iter<*mut StraightForwardRegisterAllocator_SpillSlotInfo>,
    __value: *const u32,
    mut __comp: StraightForwardRegisterAllocator_AllocateSpillSlot_Lambda,
) -> __wrap_iter<*mut StraightForwardRegisterAllocator_SpillSlotInfo> {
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
    __first: __wrap_iter<*const usize>,
    __last: __wrap_iter<*const usize>,
    __value: *const usize,
) -> __wrap_iter<*const usize> {
    upper_bound_d6b8(__first, __last, __value, rt::zeroed!(__Cr___less_9257e))
}
