//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/stable_sort.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::sort::{
    __insertion_sort_1870, __insertion_sort_22ad, __insertion_sort_3a92, __insertion_sort_4d2a, __insertion_sort_5e26,
    __insertion_sort_60a1, __insertion_sort_7677, __insertion_sort_9173, __insertion_sort_c622, __insertion_sort_dfd3,
    __insertion_sort_e970,
};
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::src::compiler::backend::instruction_selector_impl::{CaseInfo, SwitchInfo_CasesSortedByValue_Lambda};
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::copies::lib::__algorithm::inplace_merge::{
    __inplace_merge_0fd9, __inplace_merge_1658, __inplace_merge_3584, __inplace_merge_46db, __inplace_merge_53e7,
    __inplace_merge_74d3, __inplace_merge_8b7e, __inplace_merge_959f, __inplace_merge_b56f, __inplace_merge_bf20,
    __inplace_merge_d984,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_CaseInfo_ptr, __wrap_iter_WasmExport_ptr, op_eq___wrap_iter_CaseInfo_ptr_ref,
    op_eq___wrap_iter_WasmExport_ptr_ref, op_sub_CaseInfo_ptr, op_sub_WasmExport_ptr,
};
use crate::src::copies::lib::__memory::construct_at::{
    __construct_at_80e2, __construct_at_CaseInfo_CaseInfo_CaseInfo_ptr, __construct_at_Case_Case_Case_ptr,
    __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr, __construct_at_WasmExport_8c54,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_557f, unique_ptr_CaseInfo_0ab5, unique_ptr_CaseInfo___destruct_n_ref, unique_ptr_Case_21d1,
    unique_ptr_Case___destruct_n_ref, unique_ptr_Tree_ptr_79af, unique_ptr_Tree_ptr___destruct_n_ref,
    unique_ptr_WasmExport_8839, unique_ptr_WasmExport___destruct_n_ref, unique_ptr_cee4,
};
use crate::src::copies::lib::__memory::unique_temporary_buffer::{
    __allocate_unique_temporary_buffer_Case, __allocate_unique_temporary_buffer_CaseInfo,
    __allocate_unique_temporary_buffer_Tree_ptr, __allocate_unique_temporary_buffer_WasmExport,
    __allocate_unique_temporary_buffer_pair_i32_Node_ptr,
};
use crate::src::copies::lib::__utility::pair::{
    pair_CaseInfo_ptr_isize, pair_Case_ptr_isize, pair_Tree_ptr_ptr_isize, pair_WasmExport_ptr_isize,
    pair_i32_Node_ptr, pair_pair_i32_Node_ptr_ptr_isize,
};
use crate::src::maglev::maglev_reducer::{
    MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
    MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
    MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
    MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
    MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda, MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
};
use crate::src::regexp::regexp_ast::Tree;
use crate::src::wasm::module_decoder_impl::ModuleDecoderImpl_DecodeExportSection_Lambda;
use crate::src::wasm::wasm_module::WasmExport;
use crate::src::zone::zone_list::{ZoneList_Tree_ptr_StableSort_Lambda_Lambda, ZoneList_Tree_ptr_StableSort_fn_Lambda};

pub unsafe fn __insertion_sort_move_6e52(
    mut __first1: __wrap_iter_CaseInfo_ptr,
    __last1: __wrap_iter_CaseInfo_ptr,
    __first2: *mut CaseInfo,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
) {
    if !op_eq___wrap_iter_CaseInfo_ptr_ref(__first1, __last1) {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h = unique_ptr_CaseInfo___destruct_n_ref::new___destruct_n_ref_0(__first2, &raw mut d);
        let ___h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __construct_at_CaseInfo_CaseInfo_CaseInfo_ptr(
            last2,
            *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_CaseInfo_ptr_ref_0(__first1),
        );
        last2 = last2.add(1);
        while !{
            let p_1 = __wrap_iter_CaseInfo_ptr::op_inc(&raw mut __first1) as *const __wrap_iter_CaseInfo_ptr;
            op_eq___wrap_iter_CaseInfo_ptr_ref(*p_1, __last1)
        } {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if SwitchInfo_CasesSortedByValue_Lambda::call(__comp, *__first1.op_deref(), *i2) {
                __construct_at_CaseInfo_CaseInfo_CaseInfo_ptr(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && SwitchInfo_CasesSortedByValue_Lambda::call(__comp, *__first1.op_deref(), *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    *j2 = *i2;
                    j2 = j2.sub(1);
                }
                *j2 = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_CaseInfo_ptr_ref_0(__first1);
            } else {
                __construct_at_CaseInfo_CaseInfo_CaseInfo_ptr(
                    j2,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_CaseInfo_ptr_ref_0(__first1),
                );
            }
            last2 = last2.add(1);
        }
        unique_ptr_CaseInfo___destruct_n_ref::release(&raw mut h);
    }
}

pub unsafe fn __insertion_sort_move_67bc(
    mut __first1: *mut SwitchOp_Case,
    __last1: *mut SwitchOp_Case,
    __first2: *mut SwitchOp_Case,
    __comp: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253,
) {
    if __first1 != __last1 {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h = unique_ptr_Case___destruct_n_ref::new___destruct_n_ref_0(__first2, &raw mut d);
        let ___h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __construct_at_Case_Case_Case_ptr(last2, *_IterOps__ClassicAlgPolicy::__iter_move_Case_ptr_ref_0(__first1));
        last2 = last2.add(1);
        while {
            __first1 = __first1.add(1);
            __first1
        } != __last1
        {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253::call(__comp, *__first1, *i2) {
                __construct_at_Case_Case_Case_ptr(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253::call(__comp, *__first1, *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    *j2 = *i2;
                    j2 = j2.sub(1);
                }
                *j2 = *_IterOps__ClassicAlgPolicy::__iter_move_Case_ptr_ref_0(__first1);
            } else {
                __construct_at_Case_Case_Case_ptr(
                    j2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Case_ptr_ref_0(__first1),
                );
            }
            last2 = last2.add(1);
        }
        unique_ptr_Case___destruct_n_ref::release(&raw mut h);
    }
}

pub unsafe fn __insertion_sort_move_9750(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    __first2: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda,
) {
    if __first1 != __last1 {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h = unique_ptr_cee4::new___destruct_n_ref_0(__first2, &raw mut d);
        let ___h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __construct_at_80e2(last2, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1));
        last2 = last2.add(1);
        while {
            __first1 = __first1.add(1);
            __first1
        } != __last1
        {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda::call_d5af(__comp, *__first1, *i2) {
                __construct_at_80e2(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda::call_d5af(__comp, *__first1, *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    pair_i32_Node_ptr::op_assign(j2, i2);
                    j2 = j2.sub(1);
                }
                pair_i32_Node_ptr::op_assign(
                    j2,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
            } else {
                __construct_at_80e2(j2, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1));
            }
            last2 = last2.add(1);
        }
        unique_ptr_cee4::release(&raw mut h);
    }
}

pub unsafe fn __insertion_sort_move_0e92(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    __first2: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
) {
    if __first1 != __last1 {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h = unique_ptr_cee4::new___destruct_n_ref_0(__first2, &raw mut d);
        let ___h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __construct_at_80e2(last2, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1));
        last2 = last2.add(1);
        while {
            __first1 = __first1.add(1);
            __first1
        } != __last1
        {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda::call_95a2(__comp, *__first1, *i2)
            {
                __construct_at_80e2(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda::call_95a2(
                        __comp,
                        *__first1,
                        *{
                            i2 = i2.sub(1);
                            i2
                        },
                    )
                {
                    pair_i32_Node_ptr::op_assign(j2, i2);
                    j2 = j2.sub(1);
                }
                pair_i32_Node_ptr::op_assign(
                    j2,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
            } else {
                __construct_at_80e2(j2, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1));
            }
            last2 = last2.add(1);
        }
        unique_ptr_cee4::release(&raw mut h);
    }
}

pub unsafe fn __insertion_sort_move_6ce3(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    __first2: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
) {
    if __first1 != __last1 {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h = unique_ptr_cee4::new___destruct_n_ref_0(__first2, &raw mut d);
        let ___h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __construct_at_80e2(last2, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1));
        last2 = last2.add(1);
        while {
            __first1 = __first1.add(1);
            __first1
        } != __last1
        {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda::call_1723(__comp, *__first1, *i2) {
                __construct_at_80e2(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda::call_1723(__comp, *__first1, *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    pair_i32_Node_ptr::op_assign(j2, i2);
                    j2 = j2.sub(1);
                }
                pair_i32_Node_ptr::op_assign(
                    j2,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
            } else {
                __construct_at_80e2(j2, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1));
            }
            last2 = last2.add(1);
        }
        unique_ptr_cee4::release(&raw mut h);
    }
}

pub unsafe fn __insertion_sort_move_70a1(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    __first2: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
) {
    if __first1 != __last1 {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h = unique_ptr_cee4::new___destruct_n_ref_0(__first2, &raw mut d);
        let ___h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __construct_at_80e2(last2, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1));
        last2 = last2.add(1);
        while {
            __first1 = __first1.add(1);
            __first1
        } != __last1
        {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda::call_93e4(
                __comp, *__first1, *i2,
            ) {
                __construct_at_80e2(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda::call_93e4(
                        __comp,
                        *__first1,
                        *{
                            i2 = i2.sub(1);
                            i2
                        },
                    )
                {
                    pair_i32_Node_ptr::op_assign(j2, i2);
                    j2 = j2.sub(1);
                }
                pair_i32_Node_ptr::op_assign(
                    j2,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
            } else {
                __construct_at_80e2(j2, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1));
            }
            last2 = last2.add(1);
        }
        unique_ptr_cee4::release(&raw mut h);
    }
}

pub unsafe fn __insertion_sort_move_17c3(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    __first2: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
) {
    if __first1 != __last1 {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h = unique_ptr_cee4::new___destruct_n_ref_0(__first2, &raw mut d);
        let ___h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __construct_at_80e2(last2, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1));
        last2 = last2.add(1);
        while {
            __first1 = __first1.add(1);
            __first1
        } != __last1
        {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda::call_035b(__comp, *__first1, *i2) {
                __construct_at_80e2(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda::call_035b(__comp, *__first1, *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    pair_i32_Node_ptr::op_assign(j2, i2);
                    j2 = j2.sub(1);
                }
                pair_i32_Node_ptr::op_assign(
                    j2,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
            } else {
                __construct_at_80e2(j2, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1));
            }
            last2 = last2.add(1);
        }
        unique_ptr_cee4::release(&raw mut h);
    }
}

pub unsafe fn __insertion_sort_move_4cb7(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    __first2: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
) {
    if __first1 != __last1 {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h = unique_ptr_cee4::new___destruct_n_ref_0(__first2, &raw mut d);
        let ___h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __construct_at_80e2(last2, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1));
        last2 = last2.add(1);
        while {
            __first1 = __first1.add(1);
            __first1
        } != __last1
        {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if MaglevReducer_a3e4_FlushNodesToBlock_Lambda::call_1218(__comp, *__first1, *i2) {
                __construct_at_80e2(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && MaglevReducer_a3e4_FlushNodesToBlock_Lambda::call_1218(__comp, *__first1, *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    pair_i32_Node_ptr::op_assign(j2, i2);
                    j2 = j2.sub(1);
                }
                pair_i32_Node_ptr::op_assign(
                    j2,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
            } else {
                __construct_at_80e2(j2, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1));
            }
            last2 = last2.add(1);
        }
        unique_ptr_cee4::release(&raw mut h);
    }
}

pub unsafe fn __insertion_sort_move_a691(
    mut __first1: __wrap_iter_WasmExport_ptr,
    __last1: __wrap_iter_WasmExport_ptr,
    __first2: *mut WasmExport,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
) {
    if !op_eq___wrap_iter_WasmExport_ptr_ref(__first1, __last1) {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h = unique_ptr_WasmExport___destruct_n_ref::new___destruct_n_ref_0(__first2, &raw mut d);
        let ___h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __construct_at_WasmExport_8c54(
            last2,
            *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_WasmExport_ptr_ref_0(__first1),
        );
        last2 = last2.add(1);
        while !{
            let p_1 = __wrap_iter_WasmExport_ptr::op_inc(&raw mut __first1) as *const __wrap_iter_WasmExport_ptr;
            op_eq___wrap_iter_WasmExport_ptr_ref(*p_1, __last1)
        } {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if ModuleDecoderImpl_DecodeExportSection_Lambda::call(__comp, *__first1.op_deref(), *i2) {
                __construct_at_WasmExport_8c54(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && ModuleDecoderImpl_DecodeExportSection_Lambda::call(__comp, *__first1.op_deref(), *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    *j2 = *i2;
                    j2 = j2.sub(1);
                }
                *j2 = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_WasmExport_ptr_ref_0(__first1);
            } else {
                __construct_at_WasmExport_8c54(
                    j2,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_WasmExport_ptr_ref_0(__first1),
                );
            }
            last2 = last2.add(1);
        }
        unique_ptr_WasmExport___destruct_n_ref::release(&raw mut h);
    }
}

pub unsafe fn __insertion_sort_move_7305(
    mut __first1: *mut *mut Tree,
    __last1: *mut *mut Tree,
    __first2: *mut *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_fn_Lambda,
) {
    if __first1 != __last1 {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h = unique_ptr_Tree_ptr___destruct_n_ref::new___destruct_n_ref_0(__first2, &raw mut d);
        let ___h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
            last2,
            *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first1),
        );
        last2 = last2.add(1);
        while {
            __first1 = __first1.add(1);
            __first1
        } != __last1
        {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if ZoneList_Tree_ptr_StableSort_fn_Lambda::call(__comp, __first1, i2) {
                __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && ZoneList_Tree_ptr_StableSort_fn_Lambda::call(__comp, __first1, {
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    *j2 = *i2;
                    j2 = j2.sub(1);
                }
                *j2 = *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first1);
            } else {
                __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                    j2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first1),
                );
            }
            last2 = last2.add(1);
        }
        unique_ptr_Tree_ptr___destruct_n_ref::release(&raw mut h);
    }
}

pub unsafe fn __insertion_sort_move_e1a9(
    mut __first1: *mut *mut Tree,
    __last1: *mut *mut Tree,
    __first2: *mut *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_Lambda_Lambda,
) {
    if __first1 != __last1 {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h = unique_ptr_Tree_ptr___destruct_n_ref::new___destruct_n_ref_0(__first2, &raw mut d);
        let ___h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
            last2,
            *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first1),
        );
        last2 = last2.add(1);
        while {
            __first1 = __first1.add(1);
            __first1
        } != __last1
        {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if ZoneList_Tree_ptr_StableSort_Lambda_Lambda::call(__comp, __first1, i2) {
                __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && ZoneList_Tree_ptr_StableSort_Lambda_Lambda::call(__comp, __first1, {
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    *j2 = *i2;
                    j2 = j2.sub(1);
                }
                *j2 = *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first1);
            } else {
                __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                    j2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first1),
                );
            }
            last2 = last2.add(1);
        }
        unique_ptr_Tree_ptr___destruct_n_ref::release(&raw mut h);
    }
}

pub unsafe fn __merge_move_construct_8bb6(
    mut __first1: __wrap_iter_CaseInfo_ptr,
    __last1: __wrap_iter_CaseInfo_ptr,
    mut __first2: __wrap_iter_CaseInfo_ptr,
    __last2: __wrap_iter_CaseInfo_ptr,
    mut __result: *mut CaseInfo,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = unique_ptr_CaseInfo___destruct_n_ref::new___destruct_n_ref_0(__result, &raw mut d);
    let ___h = rt::guard(&raw mut h);
    loop {
        if op_eq___wrap_iter_CaseInfo_ptr_ref(__first1, __last1) {
            while !op_eq___wrap_iter_CaseInfo_ptr_ref(__first2, __last2) {
                __construct_at_CaseInfo_CaseInfo_CaseInfo_ptr(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_CaseInfo_ptr_ref_0(__first2),
                );
                __wrap_iter_CaseInfo_ptr::op_inc(&raw mut __first2);
                __result = __result.add(1);
            }
            unique_ptr_CaseInfo___destruct_n_ref::release(&raw mut h);
            return;
        }
        if op_eq___wrap_iter_CaseInfo_ptr_ref(__first2, __last2) {
            while !op_eq___wrap_iter_CaseInfo_ptr_ref(__first1, __last1) {
                __construct_at_CaseInfo_CaseInfo_CaseInfo_ptr(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_CaseInfo_ptr_ref_0(__first1),
                );
                __wrap_iter_CaseInfo_ptr::op_inc(&raw mut __first1);
                __result = __result.add(1);
            }
            unique_ptr_CaseInfo___destruct_n_ref::release(&raw mut h);
            return;
        }
        if SwitchInfo_CasesSortedByValue_Lambda::call(__comp, *__first2.op_deref(), *__first1.op_deref()) {
            __construct_at_CaseInfo_CaseInfo_CaseInfo_ptr(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_CaseInfo_ptr_ref_0(__first2),
            );
            __wrap_iter_CaseInfo_ptr::op_inc(&raw mut __first2);
        } else {
            __construct_at_CaseInfo_CaseInfo_CaseInfo_ptr(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_CaseInfo_ptr_ref_0(__first1),
            );
            __wrap_iter_CaseInfo_ptr::op_inc(&raw mut __first1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_construct_1da3(
    mut __first1: *mut SwitchOp_Case,
    __last1: *mut SwitchOp_Case,
    mut __first2: *mut SwitchOp_Case,
    __last2: *mut SwitchOp_Case,
    mut __result: *mut SwitchOp_Case,
    __comp: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = unique_ptr_Case___destruct_n_ref::new___destruct_n_ref_0(__result, &raw mut d);
    let ___h = rt::guard(&raw mut h);
    loop {
        if __first1 == __last1 {
            while __first2 != __last2 {
                __construct_at_Case_Case_Case_ptr(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Case_ptr_ref_0(__first2),
                );
                __first2 = __first2.add(1);
                __result = __result.add(1);
            }
            unique_ptr_Case___destruct_n_ref::release(&raw mut h);
            return;
        }
        if __first2 == __last2 {
            while __first1 != __last1 {
                __construct_at_Case_Case_Case_ptr(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Case_ptr_ref_0(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            unique_ptr_Case___destruct_n_ref::release(&raw mut h);
            return;
        }
        if IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253::call(__comp, *__first2, *__first1) {
            __construct_at_Case_Case_Case_ptr(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move_Case_ptr_ref_0(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            __construct_at_Case_Case_Case_ptr(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move_Case_ptr_ref_0(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_construct_1650(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    mut __first2: *mut pair_i32_Node_ptr,
    __last2: *mut pair_i32_Node_ptr,
    mut __result: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = unique_ptr_cee4::new___destruct_n_ref_0(__result, &raw mut d);
    let ___h = rt::guard(&raw mut h);
    loop {
        if __first1 == __last1 {
            while __first2 != __last2 {
                __construct_at_80e2(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
                );
                __first2 = __first2.add(1);
                __result = __result.add(1);
            }
            unique_ptr_cee4::release(&raw mut h);
            return;
        }
        if __first2 == __last2 {
            while __first1 != __last1 {
                __construct_at_80e2(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            unique_ptr_cee4::release(&raw mut h);
            return;
        }
        if MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda::call_d5af(__comp, *__first2, *__first1) {
            __construct_at_80e2(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            __construct_at_80e2(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_construct_65d8(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    mut __first2: *mut pair_i32_Node_ptr,
    __last2: *mut pair_i32_Node_ptr,
    mut __result: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = unique_ptr_cee4::new___destruct_n_ref_0(__result, &raw mut d);
    let ___h = rt::guard(&raw mut h);
    loop {
        if __first1 == __last1 {
            while __first2 != __last2 {
                __construct_at_80e2(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
                );
                __first2 = __first2.add(1);
                __result = __result.add(1);
            }
            unique_ptr_cee4::release(&raw mut h);
            return;
        }
        if __first2 == __last2 {
            while __first1 != __last1 {
                __construct_at_80e2(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            unique_ptr_cee4::release(&raw mut h);
            return;
        }
        if MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda::call_95a2(
            __comp, *__first2, *__first1,
        ) {
            __construct_at_80e2(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            __construct_at_80e2(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_construct_ab1c(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    mut __first2: *mut pair_i32_Node_ptr,
    __last2: *mut pair_i32_Node_ptr,
    mut __result: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = unique_ptr_cee4::new___destruct_n_ref_0(__result, &raw mut d);
    let ___h = rt::guard(&raw mut h);
    loop {
        if __first1 == __last1 {
            while __first2 != __last2 {
                __construct_at_80e2(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
                );
                __first2 = __first2.add(1);
                __result = __result.add(1);
            }
            unique_ptr_cee4::release(&raw mut h);
            return;
        }
        if __first2 == __last2 {
            while __first1 != __last1 {
                __construct_at_80e2(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            unique_ptr_cee4::release(&raw mut h);
            return;
        }
        if MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda::call_1723(__comp, *__first2, *__first1) {
            __construct_at_80e2(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            __construct_at_80e2(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_construct_2735(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    mut __first2: *mut pair_i32_Node_ptr,
    __last2: *mut pair_i32_Node_ptr,
    mut __result: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = unique_ptr_cee4::new___destruct_n_ref_0(__result, &raw mut d);
    let ___h = rt::guard(&raw mut h);
    loop {
        if __first1 == __last1 {
            while __first2 != __last2 {
                __construct_at_80e2(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
                );
                __first2 = __first2.add(1);
                __result = __result.add(1);
            }
            unique_ptr_cee4::release(&raw mut h);
            return;
        }
        if __first2 == __last2 {
            while __first1 != __last1 {
                __construct_at_80e2(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            unique_ptr_cee4::release(&raw mut h);
            return;
        }
        if MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda::call_93e4(
            __comp, *__first2, *__first1,
        ) {
            __construct_at_80e2(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            __construct_at_80e2(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_construct_a2dc(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    mut __first2: *mut pair_i32_Node_ptr,
    __last2: *mut pair_i32_Node_ptr,
    mut __result: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = unique_ptr_cee4::new___destruct_n_ref_0(__result, &raw mut d);
    let ___h = rt::guard(&raw mut h);
    loop {
        if __first1 == __last1 {
            while __first2 != __last2 {
                __construct_at_80e2(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
                );
                __first2 = __first2.add(1);
                __result = __result.add(1);
            }
            unique_ptr_cee4::release(&raw mut h);
            return;
        }
        if __first2 == __last2 {
            while __first1 != __last1 {
                __construct_at_80e2(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            unique_ptr_cee4::release(&raw mut h);
            return;
        }
        if MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda::call_035b(__comp, *__first2, *__first1) {
            __construct_at_80e2(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            __construct_at_80e2(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_construct_397c(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    mut __first2: *mut pair_i32_Node_ptr,
    __last2: *mut pair_i32_Node_ptr,
    mut __result: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = unique_ptr_cee4::new___destruct_n_ref_0(__result, &raw mut d);
    let ___h = rt::guard(&raw mut h);
    loop {
        if __first1 == __last1 {
            while __first2 != __last2 {
                __construct_at_80e2(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
                );
                __first2 = __first2.add(1);
                __result = __result.add(1);
            }
            unique_ptr_cee4::release(&raw mut h);
            return;
        }
        if __first2 == __last2 {
            while __first1 != __last1 {
                __construct_at_80e2(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            unique_ptr_cee4::release(&raw mut h);
            return;
        }
        if MaglevReducer_a3e4_FlushNodesToBlock_Lambda::call_1218(__comp, *__first2, *__first1) {
            __construct_at_80e2(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            __construct_at_80e2(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_construct_d3eb(
    mut __first1: __wrap_iter_WasmExport_ptr,
    __last1: __wrap_iter_WasmExport_ptr,
    mut __first2: __wrap_iter_WasmExport_ptr,
    __last2: __wrap_iter_WasmExport_ptr,
    mut __result: *mut WasmExport,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = unique_ptr_WasmExport___destruct_n_ref::new___destruct_n_ref_0(__result, &raw mut d);
    let ___h = rt::guard(&raw mut h);
    loop {
        if op_eq___wrap_iter_WasmExport_ptr_ref(__first1, __last1) {
            while !op_eq___wrap_iter_WasmExport_ptr_ref(__first2, __last2) {
                __construct_at_WasmExport_8c54(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_WasmExport_ptr_ref_0(__first2),
                );
                __wrap_iter_WasmExport_ptr::op_inc(&raw mut __first2);
                __result = __result.add(1);
            }
            unique_ptr_WasmExport___destruct_n_ref::release(&raw mut h);
            return;
        }
        if op_eq___wrap_iter_WasmExport_ptr_ref(__first2, __last2) {
            while !op_eq___wrap_iter_WasmExport_ptr_ref(__first1, __last1) {
                __construct_at_WasmExport_8c54(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_WasmExport_ptr_ref_0(__first1),
                );
                __wrap_iter_WasmExport_ptr::op_inc(&raw mut __first1);
                __result = __result.add(1);
            }
            unique_ptr_WasmExport___destruct_n_ref::release(&raw mut h);
            return;
        }
        if ModuleDecoderImpl_DecodeExportSection_Lambda::call(__comp, *__first2.op_deref(), *__first1.op_deref()) {
            __construct_at_WasmExport_8c54(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_WasmExport_ptr_ref_0(__first2),
            );
            __wrap_iter_WasmExport_ptr::op_inc(&raw mut __first2);
        } else {
            __construct_at_WasmExport_8c54(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_WasmExport_ptr_ref_0(__first1),
            );
            __wrap_iter_WasmExport_ptr::op_inc(&raw mut __first1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_construct_83aa(
    mut __first1: *mut *mut Tree,
    __last1: *mut *mut Tree,
    mut __first2: *mut *mut Tree,
    __last2: *mut *mut Tree,
    mut __result: *mut *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_fn_Lambda,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = unique_ptr_Tree_ptr___destruct_n_ref::new___destruct_n_ref_0(__result, &raw mut d);
    let ___h = rt::guard(&raw mut h);
    loop {
        if __first1 == __last1 {
            while __first2 != __last2 {
                __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first2),
                );
                __first2 = __first2.add(1);
                __result = __result.add(1);
            }
            unique_ptr_Tree_ptr___destruct_n_ref::release(&raw mut h);
            return;
        }
        if __first2 == __last2 {
            while __first1 != __last1 {
                __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            unique_ptr_Tree_ptr___destruct_n_ref::release(&raw mut h);
            return;
        }
        if ZoneList_Tree_ptr_StableSort_fn_Lambda::call(__comp, __first2, __first1) {
            __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_construct_3ba3(
    mut __first1: *mut *mut Tree,
    __last1: *mut *mut Tree,
    mut __first2: *mut *mut Tree,
    __last2: *mut *mut Tree,
    mut __result: *mut *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_Lambda_Lambda,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = unique_ptr_Tree_ptr___destruct_n_ref::new___destruct_n_ref_0(__result, &raw mut d);
    let ___h = rt::guard(&raw mut h);
    loop {
        if __first1 == __last1 {
            while __first2 != __last2 {
                __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first2),
                );
                __first2 = __first2.add(1);
                __result = __result.add(1);
            }
            unique_ptr_Tree_ptr___destruct_n_ref::release(&raw mut h);
            return;
        }
        if __first2 == __last2 {
            while __first1 != __last1 {
                __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            unique_ptr_Tree_ptr___destruct_n_ref::release(&raw mut h);
            return;
        }
        if ZoneList_Tree_ptr_StableSort_Lambda_Lambda::call(__comp, __first2, __first1) {
            __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                __result,
                *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign_5134(
    mut __first1: *mut CaseInfo,
    __last1: *mut CaseInfo,
    mut __first2: *mut CaseInfo,
    __last2: *mut CaseInfo,
    mut __result: __wrap_iter_CaseInfo_ptr,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_CaseInfo_ptr_ref_0(__first1);
                __first1 = __first1.add(1);
                __wrap_iter_CaseInfo_ptr::op_inc(&raw mut __result);
            }
            return;
        }
        if SwitchInfo_CasesSortedByValue_Lambda::call(__comp, *__first2, *__first1) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_CaseInfo_ptr_ref_0(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_CaseInfo_ptr_ref_0(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter_CaseInfo_ptr::op_inc(&raw mut __result);
    }
    while __first2 != __last2 {
        *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_CaseInfo_ptr_ref_0(__first2);
        __first2 = __first2.add(1);
        __wrap_iter_CaseInfo_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __merge_move_assign_8441(
    mut __first1: *mut SwitchOp_Case,
    __last1: *mut SwitchOp_Case,
    mut __first2: *mut SwitchOp_Case,
    __last2: *mut SwitchOp_Case,
    mut __result: *mut SwitchOp_Case,
    __comp: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result = *_IterOps__ClassicAlgPolicy::__iter_move_Case_ptr_ref_0(__first1);
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            return;
        }
        if IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253::call(__comp, *__first2, *__first1) {
            *__result = *_IterOps__ClassicAlgPolicy::__iter_move_Case_ptr_ref_0(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result = *_IterOps__ClassicAlgPolicy::__iter_move_Case_ptr_ref_0(__first1);
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    while __first2 != __last2 {
        *__result = *_IterOps__ClassicAlgPolicy::__iter_move_Case_ptr_ref_0(__first2);
        __first2 = __first2.add(1);
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign_5407(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    mut __first2: *mut pair_i32_Node_ptr,
    __last2: *mut pair_i32_Node_ptr,
    mut __result: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                pair_i32_Node_ptr::op_assign(
                    __result,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            return;
        }
        if MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda::call_d5af(__comp, *__first2, *__first1) {
            pair_i32_Node_ptr::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            pair_i32_Node_ptr::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    while __first2 != __last2 {
        pair_i32_Node_ptr::op_assign(
            __result,
            _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
        );
        __first2 = __first2.add(1);
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign_0c82(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    mut __first2: *mut pair_i32_Node_ptr,
    __last2: *mut pair_i32_Node_ptr,
    mut __result: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                pair_i32_Node_ptr::op_assign(
                    __result,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            return;
        }
        if MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda::call_95a2(
            __comp, *__first2, *__first1,
        ) {
            pair_i32_Node_ptr::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            pair_i32_Node_ptr::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    while __first2 != __last2 {
        pair_i32_Node_ptr::op_assign(
            __result,
            _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
        );
        __first2 = __first2.add(1);
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign_ea99(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    mut __first2: *mut pair_i32_Node_ptr,
    __last2: *mut pair_i32_Node_ptr,
    mut __result: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                pair_i32_Node_ptr::op_assign(
                    __result,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            return;
        }
        if MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda::call_1723(__comp, *__first2, *__first1) {
            pair_i32_Node_ptr::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            pair_i32_Node_ptr::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    while __first2 != __last2 {
        pair_i32_Node_ptr::op_assign(
            __result,
            _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
        );
        __first2 = __first2.add(1);
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign_7b0d(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    mut __first2: *mut pair_i32_Node_ptr,
    __last2: *mut pair_i32_Node_ptr,
    mut __result: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                pair_i32_Node_ptr::op_assign(
                    __result,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            return;
        }
        if MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda::call_93e4(
            __comp, *__first2, *__first1,
        ) {
            pair_i32_Node_ptr::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            pair_i32_Node_ptr::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    while __first2 != __last2 {
        pair_i32_Node_ptr::op_assign(
            __result,
            _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
        );
        __first2 = __first2.add(1);
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign_9020(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    mut __first2: *mut pair_i32_Node_ptr,
    __last2: *mut pair_i32_Node_ptr,
    mut __result: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                pair_i32_Node_ptr::op_assign(
                    __result,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            return;
        }
        if MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda::call_035b(__comp, *__first2, *__first1) {
            pair_i32_Node_ptr::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            pair_i32_Node_ptr::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    while __first2 != __last2 {
        pair_i32_Node_ptr::op_assign(
            __result,
            _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
        );
        __first2 = __first2.add(1);
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign_0c03(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    mut __first2: *mut pair_i32_Node_ptr,
    __last2: *mut pair_i32_Node_ptr,
    mut __result: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                pair_i32_Node_ptr::op_assign(
                    __result,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            return;
        }
        if MaglevReducer_a3e4_FlushNodesToBlock_Lambda::call_1218(__comp, *__first2, *__first1) {
            pair_i32_Node_ptr::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            pair_i32_Node_ptr::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    while __first2 != __last2 {
        pair_i32_Node_ptr::op_assign(
            __result,
            _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first2),
        );
        __first2 = __first2.add(1);
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign_aaed(
    mut __first1: *mut WasmExport,
    __last1: *mut WasmExport,
    mut __first2: *mut WasmExport,
    __last2: *mut WasmExport,
    mut __result: __wrap_iter_WasmExport_ptr,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_WasmExport_ptr_ref_0(__first1);
                __first1 = __first1.add(1);
                __wrap_iter_WasmExport_ptr::op_inc(&raw mut __result);
            }
            return;
        }
        if ModuleDecoderImpl_DecodeExportSection_Lambda::call(__comp, *__first2, *__first1) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_WasmExport_ptr_ref_0(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_WasmExport_ptr_ref_0(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter_WasmExport_ptr::op_inc(&raw mut __result);
    }
    while __first2 != __last2 {
        *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_WasmExport_ptr_ref_0(__first2);
        __first2 = __first2.add(1);
        __wrap_iter_WasmExport_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __merge_move_assign_f81b(
    mut __first1: *mut *mut Tree,
    __last1: *mut *mut Tree,
    mut __first2: *mut *mut Tree,
    __last2: *mut *mut Tree,
    mut __result: *mut *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_fn_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result = *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first1);
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            return;
        }
        if ZoneList_Tree_ptr_StableSort_fn_Lambda::call(__comp, __first2, __first1) {
            *__result = *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result = *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first1);
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    while __first2 != __last2 {
        *__result = *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first2);
        __first2 = __first2.add(1);
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign_472b(
    mut __first1: *mut *mut Tree,
    __last1: *mut *mut Tree,
    mut __first2: *mut *mut Tree,
    __last2: *mut *mut Tree,
    mut __result: *mut *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_Lambda_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result = *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first1);
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            return;
        }
        if ZoneList_Tree_ptr_StableSort_Lambda_Lambda::call(__comp, __first2, __first1) {
            *__result = *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result = *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first1);
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    while __first2 != __last2 {
        *__result = *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first2);
        __first2 = __first2.add(1);
        __result = __result.add(1);
    }
}

pub unsafe fn __stable_sort_move_e041(
    __first1: __wrap_iter_CaseInfo_ptr,
    mut __last1: __wrap_iter_CaseInfo_ptr,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
    __len: isize,
    mut __first2: *mut CaseInfo,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_CaseInfo_CaseInfo_CaseInfo_ptr(
                __first2,
                *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_CaseInfo_ptr_ref_0(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = unique_ptr_CaseInfo___destruct_n_ref::new___destruct_n_ref_0(__first2, &raw mut d);
            let ___h2 = rt::guard(&raw mut h2);
            if SwitchInfo_CasesSortedByValue_Lambda::call(
                __comp,
                *(*__wrap_iter_CaseInfo_ptr::op_dec(&raw mut __last1)).op_deref(),
                *__first1.op_deref(),
            ) {
                __construct_at_CaseInfo_CaseInfo_CaseInfo_ptr(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_CaseInfo_ptr_ref_0(__last1),
                );
                __first2 = __first2.add(1);
                __construct_at_CaseInfo_CaseInfo_CaseInfo_ptr(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_CaseInfo_ptr_ref_0(__first1),
                );
            } else {
                __construct_at_CaseInfo_CaseInfo_CaseInfo_ptr(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_CaseInfo_ptr_ref_0(__first1),
                );
                __first2 = __first2.add(1);
                __construct_at_CaseInfo_CaseInfo_CaseInfo_ptr(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_CaseInfo_ptr_ref_0(__last1),
                );
            }
            unique_ptr_CaseInfo___destruct_n_ref::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_6e52(__first1, __last1, __first2, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: __wrap_iter_CaseInfo_ptr = __first1.op_add(l2);
    __stable_sort_d87a(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_d87a(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_8bb6(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move_9dfa(
    __first1: *mut SwitchOp_Case,
    mut __last1: *mut SwitchOp_Case,
    __comp: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253,
    __len: isize,
    mut __first2: *mut SwitchOp_Case,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_Case_Case_Case_ptr(
                __first2,
                *_IterOps__ClassicAlgPolicy::__iter_move_Case_ptr_ref_0(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = unique_ptr_Case___destruct_n_ref::new___destruct_n_ref_0(__first2, &raw mut d);
            let ___h2 = rt::guard(&raw mut h2);
            __last1 = __last1.sub(1);
            if IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253::call(__comp, *__last1, *__first1) {
                __construct_at_Case_Case_Case_ptr(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Case_ptr_ref_0(__last1),
                );
                __first2 = __first2.add(1);
                __construct_at_Case_Case_Case_ptr(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Case_ptr_ref_0(__first1),
                );
            } else {
                __construct_at_Case_Case_Case_ptr(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Case_ptr_ref_0(__first1),
                );
                __first2 = __first2.add(1);
                __construct_at_Case_Case_Case_ptr(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Case_ptr_ref_0(__last1),
                );
            }
            unique_ptr_Case___destruct_n_ref::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_67bc(__first1, __last1, __first2, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: *mut SwitchOp_Case = __first1.offset(l2);
    __stable_sort_dbc0(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_dbc0(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_1da3(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move_4032(
    __first1: *mut pair_i32_Node_ptr,
    mut __last1: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda,
    __len: isize,
    mut __first2: *mut pair_i32_Node_ptr,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_80e2(
                __first2,
                *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = unique_ptr_cee4::new___destruct_n_ref_0(__first2, &raw mut d);
            let ___h2 = rt::guard(&raw mut h2);
            __last1 = __last1.sub(1);
            let p_1 = __last1 as *const pair_i32_Node_ptr;
            let p_2 = __first1 as *const pair_i32_Node_ptr;
            if MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda::call_d5af(__comp, *p_1, *p_2) {
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__last1),
                );
                __first2 = __first2.add(1);
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
            } else {
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
                __first2 = __first2.add(1);
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__last1),
                );
            }
            unique_ptr_cee4::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_9750(__first1, __last1, __first2, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: *mut pair_i32_Node_ptr = __first1.offset(l2);
    __stable_sort_4e9e(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_4e9e(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_1650(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move_944e(
    __first1: *mut pair_i32_Node_ptr,
    mut __last1: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
    __len: isize,
    mut __first2: *mut pair_i32_Node_ptr,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_80e2(
                __first2,
                *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = unique_ptr_cee4::new___destruct_n_ref_0(__first2, &raw mut d);
            let ___h2 = rt::guard(&raw mut h2);
            __last1 = __last1.sub(1);
            let p_1 = __last1 as *const pair_i32_Node_ptr;
            let p_2 = __first1 as *const pair_i32_Node_ptr;
            if MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda::call_95a2(__comp, *p_1, *p_2) {
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__last1),
                );
                __first2 = __first2.add(1);
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
            } else {
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
                __first2 = __first2.add(1);
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__last1),
                );
            }
            unique_ptr_cee4::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_0e92(__first1, __last1, __first2, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: *mut pair_i32_Node_ptr = __first1.offset(l2);
    __stable_sort_1207(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_1207(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_65d8(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move_6fbd(
    __first1: *mut pair_i32_Node_ptr,
    mut __last1: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
    __len: isize,
    mut __first2: *mut pair_i32_Node_ptr,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_80e2(
                __first2,
                *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = unique_ptr_cee4::new___destruct_n_ref_0(__first2, &raw mut d);
            let ___h2 = rt::guard(&raw mut h2);
            __last1 = __last1.sub(1);
            let p_1 = __last1 as *const pair_i32_Node_ptr;
            let p_2 = __first1 as *const pair_i32_Node_ptr;
            if MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda::call_1723(__comp, *p_1, *p_2) {
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__last1),
                );
                __first2 = __first2.add(1);
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
            } else {
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
                __first2 = __first2.add(1);
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__last1),
                );
            }
            unique_ptr_cee4::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_6ce3(__first1, __last1, __first2, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: *mut pair_i32_Node_ptr = __first1.offset(l2);
    __stable_sort_9eec(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_9eec(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_ab1c(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move_2fec(
    __first1: *mut pair_i32_Node_ptr,
    mut __last1: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
    __len: isize,
    mut __first2: *mut pair_i32_Node_ptr,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_80e2(
                __first2,
                *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = unique_ptr_cee4::new___destruct_n_ref_0(__first2, &raw mut d);
            let ___h2 = rt::guard(&raw mut h2);
            __last1 = __last1.sub(1);
            let p_1 = __last1 as *const pair_i32_Node_ptr;
            let p_2 = __first1 as *const pair_i32_Node_ptr;
            if MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda::call_93e4(__comp, *p_1, *p_2) {
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__last1),
                );
                __first2 = __first2.add(1);
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
            } else {
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
                __first2 = __first2.add(1);
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__last1),
                );
            }
            unique_ptr_cee4::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_70a1(__first1, __last1, __first2, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: *mut pair_i32_Node_ptr = __first1.offset(l2);
    __stable_sort_e533(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_e533(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_2735(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move_4f85(
    __first1: *mut pair_i32_Node_ptr,
    mut __last1: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
    __len: isize,
    mut __first2: *mut pair_i32_Node_ptr,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_80e2(
                __first2,
                *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = unique_ptr_cee4::new___destruct_n_ref_0(__first2, &raw mut d);
            let ___h2 = rt::guard(&raw mut h2);
            __last1 = __last1.sub(1);
            let p_1 = __last1 as *const pair_i32_Node_ptr;
            let p_2 = __first1 as *const pair_i32_Node_ptr;
            if MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda::call_035b(__comp, *p_1, *p_2) {
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__last1),
                );
                __first2 = __first2.add(1);
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
            } else {
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
                __first2 = __first2.add(1);
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__last1),
                );
            }
            unique_ptr_cee4::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_17c3(__first1, __last1, __first2, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: *mut pair_i32_Node_ptr = __first1.offset(l2);
    __stable_sort_7e70(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_7e70(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_a2dc(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move_d82b(
    __first1: *mut pair_i32_Node_ptr,
    mut __last1: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
    __len: isize,
    mut __first2: *mut pair_i32_Node_ptr,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_80e2(
                __first2,
                *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = unique_ptr_cee4::new___destruct_n_ref_0(__first2, &raw mut d);
            let ___h2 = rt::guard(&raw mut h2);
            __last1 = __last1.sub(1);
            let p_1 = __last1 as *const pair_i32_Node_ptr;
            let p_2 = __first1 as *const pair_i32_Node_ptr;
            if MaglevReducer_a3e4_FlushNodesToBlock_Lambda::call_1218(__comp, *p_1, *p_2) {
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__last1),
                );
                __first2 = __first2.add(1);
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
            } else {
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__first1),
                );
                __first2 = __first2.add(1);
                __construct_at_80e2(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(__last1),
                );
            }
            unique_ptr_cee4::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_4cb7(__first1, __last1, __first2, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: *mut pair_i32_Node_ptr = __first1.offset(l2);
    __stable_sort_0e35(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_0e35(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_397c(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move_2e63(
    __first1: __wrap_iter_WasmExport_ptr,
    mut __last1: __wrap_iter_WasmExport_ptr,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
    __len: isize,
    mut __first2: *mut WasmExport,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_WasmExport_8c54(
                __first2,
                *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_WasmExport_ptr_ref_0(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = unique_ptr_WasmExport___destruct_n_ref::new___destruct_n_ref_0(__first2, &raw mut d);
            let ___h2 = rt::guard(&raw mut h2);
            let p_1 = (*__wrap_iter_WasmExport_ptr::op_dec(&raw mut __last1)).op_deref() as *const WasmExport;
            let p_2 = __first1.op_deref() as *const WasmExport;
            if ModuleDecoderImpl_DecodeExportSection_Lambda::call(__comp, *p_1, *p_2) {
                __construct_at_WasmExport_8c54(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_WasmExport_ptr_ref_0(__last1),
                );
                __first2 = __first2.add(1);
                __construct_at_WasmExport_8c54(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_WasmExport_ptr_ref_0(__first1),
                );
            } else {
                __construct_at_WasmExport_8c54(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_WasmExport_ptr_ref_0(__first1),
                );
                __first2 = __first2.add(1);
                __construct_at_WasmExport_8c54(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_WasmExport_ptr_ref_0(__last1),
                );
            }
            unique_ptr_WasmExport___destruct_n_ref::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_a691(__first1, __last1, __first2, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: __wrap_iter_WasmExport_ptr = __first1.op_add(l2);
    __stable_sort_a15a(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_a15a(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_d3eb(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move_eb75(
    __first1: *mut *mut Tree,
    mut __last1: *mut *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_fn_Lambda,
    __len: isize,
    mut __first2: *mut *mut Tree,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                __first2,
                *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = unique_ptr_Tree_ptr___destruct_n_ref::new___destruct_n_ref_0(__first2, &raw mut d);
            let ___h2 = rt::guard(&raw mut h2);
            __last1 = __last1.sub(1);
            if ZoneList_Tree_ptr_StableSort_fn_Lambda::call(__comp, __last1, __first1) {
                __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__last1),
                );
                __first2 = __first2.add(1);
                __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first1),
                );
            } else {
                __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first1),
                );
                __first2 = __first2.add(1);
                __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__last1),
                );
            }
            unique_ptr_Tree_ptr___destruct_n_ref::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_7305(__first1, __last1, __first2, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: *mut *mut Tree = __first1.offset(l2);
    __stable_sort_b287(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_b287(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_83aa(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move_08a0(
    __first1: *mut *mut Tree,
    mut __last1: *mut *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_Lambda_Lambda,
    __len: isize,
    mut __first2: *mut *mut Tree,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                __first2,
                *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = unique_ptr_Tree_ptr___destruct_n_ref::new___destruct_n_ref_0(__first2, &raw mut d);
            let ___h2 = rt::guard(&raw mut h2);
            __last1 = __last1.sub(1);
            if ZoneList_Tree_ptr_StableSort_Lambda_Lambda::call(__comp, __last1, __first1) {
                __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__last1),
                );
                __first2 = __first2.add(1);
                __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first1),
                );
            } else {
                __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first1),
                );
                __first2 = __first2.add(1);
                __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__last1),
                );
            }
            unique_ptr_Tree_ptr___destruct_n_ref::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_e1a9(__first1, __last1, __first2, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: *mut *mut Tree = __first1.offset(l2);
    __stable_sort_47e4(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_47e4(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_3ba3(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_d87a(
    __first: __wrap_iter_CaseInfo_ptr,
    mut __last: __wrap_iter_CaseInfo_ptr,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
    __len: isize,
    __buff: *mut CaseInfo,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            if SwitchInfo_CasesSortedByValue_Lambda::call(
                __comp,
                *(*__wrap_iter_CaseInfo_ptr::op_dec(&raw mut __last)).op_deref(),
                *__first.op_deref(),
            ) {
                _IterOps__ClassicAlgPolicy::iter_swap_7416(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_e970(__first, __last, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: __wrap_iter_CaseInfo_ptr = __first.op_add(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(unique_ptr_CaseInfo___destruct_n_ref::new___destruct_n_ref_0(__buff, &raw mut d));
        __stable_sort_move_e041(__first, m, __comp, l2, __buff);
        __stable_sort_move_e041(m, __last, __comp, __len.wrapping_sub(l2), __buff.offset(l2));
        __merge_move_assign_5134(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_d87a(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_d87a(m, __last, __comp, __len.wrapping_sub(l2), __buff, __buff_size);
    __inplace_merge_d984(__first, m, __last, __comp, l2, __len.wrapping_sub(l2), __buff, __buff_size);
}

pub unsafe fn __stable_sort_dbc0(
    __first: *mut SwitchOp_Case,
    mut __last: *mut SwitchOp_Case,
    __comp: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253,
    __len: isize,
    __buff: *mut SwitchOp_Case,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            __last = __last.sub(1);
            if IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253::call(__comp, *__last, *__first) {
                _IterOps__ClassicAlgPolicy::iter_swap_Case_ptr_ref_Case_ptr_ref(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_dfd3(__first, __last, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: *mut SwitchOp_Case = __first.offset(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(unique_ptr_Case___destruct_n_ref::new___destruct_n_ref_0(__buff, &raw mut d));
        __stable_sort_move_9dfa(__first, m, __comp, l2, __buff);
        __stable_sort_move_9dfa(m, __last, __comp, __len.wrapping_sub(l2), __buff.offset(l2));
        __merge_move_assign_8441(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_dbc0(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_dbc0(m, __last, __comp, __len.wrapping_sub(l2), __buff, __buff_size);
    __inplace_merge_46db(__first, m, __last, __comp, l2, __len.wrapping_sub(l2), __buff, __buff_size);
}

pub unsafe fn __stable_sort_4e9e(
    __first: *mut pair_i32_Node_ptr,
    mut __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda,
    __len: isize,
    __buff: *mut pair_i32_Node_ptr,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            __last = __last.sub(1);
            let p_1 = __last as *const pair_i32_Node_ptr;
            let p_2 = __first as *const pair_i32_Node_ptr;
            if MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda::call_d5af(__comp, *p_1, *p_2) {
                _IterOps__ClassicAlgPolicy::iter_swap_8d17(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_9173(__first, __last, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: *mut pair_i32_Node_ptr = __first.offset(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(unique_ptr_cee4::new___destruct_n_ref_0(__buff, &raw mut d));
        __stable_sort_move_4032(__first, m, __comp, l2, __buff);
        __stable_sort_move_4032(m, __last, __comp, __len.wrapping_sub(l2), __buff.offset(l2));
        __merge_move_assign_5407(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_4e9e(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_4e9e(m, __last, __comp, __len.wrapping_sub(l2), __buff, __buff_size);
    __inplace_merge_b56f(__first, m, __last, __comp, l2, __len.wrapping_sub(l2), __buff, __buff_size);
}

pub unsafe fn __stable_sort_1207(
    __first: *mut pair_i32_Node_ptr,
    mut __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
    __len: isize,
    __buff: *mut pair_i32_Node_ptr,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            __last = __last.sub(1);
            let p_1 = __last as *const pair_i32_Node_ptr;
            let p_2 = __first as *const pair_i32_Node_ptr;
            if MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda::call_95a2(__comp, *p_1, *p_2) {
                _IterOps__ClassicAlgPolicy::iter_swap_8d17(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_c622(__first, __last, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: *mut pair_i32_Node_ptr = __first.offset(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(unique_ptr_cee4::new___destruct_n_ref_0(__buff, &raw mut d));
        __stable_sort_move_944e(__first, m, __comp, l2, __buff);
        __stable_sort_move_944e(m, __last, __comp, __len.wrapping_sub(l2), __buff.offset(l2));
        __merge_move_assign_0c82(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_1207(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_1207(m, __last, __comp, __len.wrapping_sub(l2), __buff, __buff_size);
    __inplace_merge_bf20(__first, m, __last, __comp, l2, __len.wrapping_sub(l2), __buff, __buff_size);
}

pub unsafe fn __stable_sort_9eec(
    __first: *mut pair_i32_Node_ptr,
    mut __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
    __len: isize,
    __buff: *mut pair_i32_Node_ptr,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            __last = __last.sub(1);
            let p_1 = __last as *const pair_i32_Node_ptr;
            let p_2 = __first as *const pair_i32_Node_ptr;
            if MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda::call_1723(__comp, *p_1, *p_2) {
                _IterOps__ClassicAlgPolicy::iter_swap_8d17(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_3a92(__first, __last, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: *mut pair_i32_Node_ptr = __first.offset(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(unique_ptr_cee4::new___destruct_n_ref_0(__buff, &raw mut d));
        __stable_sort_move_6fbd(__first, m, __comp, l2, __buff);
        __stable_sort_move_6fbd(m, __last, __comp, __len.wrapping_sub(l2), __buff.offset(l2));
        __merge_move_assign_ea99(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_9eec(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_9eec(m, __last, __comp, __len.wrapping_sub(l2), __buff, __buff_size);
    __inplace_merge_3584(__first, m, __last, __comp, l2, __len.wrapping_sub(l2), __buff, __buff_size);
}

pub unsafe fn __stable_sort_e533(
    __first: *mut pair_i32_Node_ptr,
    mut __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
    __len: isize,
    __buff: *mut pair_i32_Node_ptr,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            __last = __last.sub(1);
            let p_1 = __last as *const pair_i32_Node_ptr;
            let p_2 = __first as *const pair_i32_Node_ptr;
            if MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda::call_93e4(__comp, *p_1, *p_2) {
                _IterOps__ClassicAlgPolicy::iter_swap_8d17(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_4d2a(__first, __last, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: *mut pair_i32_Node_ptr = __first.offset(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(unique_ptr_cee4::new___destruct_n_ref_0(__buff, &raw mut d));
        __stable_sort_move_2fec(__first, m, __comp, l2, __buff);
        __stable_sort_move_2fec(m, __last, __comp, __len.wrapping_sub(l2), __buff.offset(l2));
        __merge_move_assign_7b0d(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_e533(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_e533(m, __last, __comp, __len.wrapping_sub(l2), __buff, __buff_size);
    __inplace_merge_0fd9(__first, m, __last, __comp, l2, __len.wrapping_sub(l2), __buff, __buff_size);
}

pub unsafe fn __stable_sort_7e70(
    __first: *mut pair_i32_Node_ptr,
    mut __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
    __len: isize,
    __buff: *mut pair_i32_Node_ptr,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            __last = __last.sub(1);
            let p_1 = __last as *const pair_i32_Node_ptr;
            let p_2 = __first as *const pair_i32_Node_ptr;
            if MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda::call_035b(__comp, *p_1, *p_2) {
                _IterOps__ClassicAlgPolicy::iter_swap_8d17(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_60a1(__first, __last, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: *mut pair_i32_Node_ptr = __first.offset(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(unique_ptr_cee4::new___destruct_n_ref_0(__buff, &raw mut d));
        __stable_sort_move_4f85(__first, m, __comp, l2, __buff);
        __stable_sort_move_4f85(m, __last, __comp, __len.wrapping_sub(l2), __buff.offset(l2));
        __merge_move_assign_9020(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_7e70(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_7e70(m, __last, __comp, __len.wrapping_sub(l2), __buff, __buff_size);
    __inplace_merge_53e7(__first, m, __last, __comp, l2, __len.wrapping_sub(l2), __buff, __buff_size);
}

pub unsafe fn __stable_sort_0e35(
    __first: *mut pair_i32_Node_ptr,
    mut __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
    __len: isize,
    __buff: *mut pair_i32_Node_ptr,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            __last = __last.sub(1);
            let p_1 = __last as *const pair_i32_Node_ptr;
            let p_2 = __first as *const pair_i32_Node_ptr;
            if MaglevReducer_a3e4_FlushNodesToBlock_Lambda::call_1218(__comp, *p_1, *p_2) {
                _IterOps__ClassicAlgPolicy::iter_swap_8d17(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_7677(__first, __last, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: *mut pair_i32_Node_ptr = __first.offset(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(unique_ptr_cee4::new___destruct_n_ref_0(__buff, &raw mut d));
        __stable_sort_move_d82b(__first, m, __comp, l2, __buff);
        __stable_sort_move_d82b(m, __last, __comp, __len.wrapping_sub(l2), __buff.offset(l2));
        __merge_move_assign_0c03(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_0e35(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_0e35(m, __last, __comp, __len.wrapping_sub(l2), __buff, __buff_size);
    __inplace_merge_959f(__first, m, __last, __comp, l2, __len.wrapping_sub(l2), __buff, __buff_size);
}

pub unsafe fn __stable_sort_a15a(
    __first: __wrap_iter_WasmExport_ptr,
    mut __last: __wrap_iter_WasmExport_ptr,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
    __len: isize,
    __buff: *mut WasmExport,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            let p_1 = (*__wrap_iter_WasmExport_ptr::op_dec(&raw mut __last)).op_deref() as *const WasmExport;
            let p_2 = __first.op_deref() as *const WasmExport;
            if ModuleDecoderImpl_DecodeExportSection_Lambda::call(__comp, *p_1, *p_2) {
                _IterOps__ClassicAlgPolicy::iter_swap_58d8(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_1870(__first, __last, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: __wrap_iter_WasmExport_ptr = __first.op_add(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(unique_ptr_WasmExport___destruct_n_ref::new___destruct_n_ref_0(__buff, &raw mut d));
        __stable_sort_move_2e63(__first, m, __comp, l2, __buff);
        __stable_sort_move_2e63(m, __last, __comp, __len.wrapping_sub(l2), __buff.offset(l2));
        __merge_move_assign_aaed(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_a15a(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_a15a(m, __last, __comp, __len.wrapping_sub(l2), __buff, __buff_size);
    __inplace_merge_1658(__first, m, __last, __comp, l2, __len.wrapping_sub(l2), __buff, __buff_size);
}

pub unsafe fn __stable_sort_b287(
    __first: *mut *mut Tree,
    mut __last: *mut *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_fn_Lambda,
    __len: isize,
    __buff: *mut *mut Tree,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            __last = __last.sub(1);
            if ZoneList_Tree_ptr_StableSort_fn_Lambda::call(__comp, __last, __first) {
                _IterOps__ClassicAlgPolicy::iter_swap_Tree_ptr_ptr_ref_f94d(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_22ad(__first, __last, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: *mut *mut Tree = __first.offset(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(unique_ptr_Tree_ptr___destruct_n_ref::new___destruct_n_ref_0(__buff, &raw mut d));
        __stable_sort_move_eb75(__first, m, __comp, l2, __buff);
        __stable_sort_move_eb75(m, __last, __comp, __len.wrapping_sub(l2), __buff.offset(l2));
        __merge_move_assign_f81b(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_b287(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_b287(m, __last, __comp, __len.wrapping_sub(l2), __buff, __buff_size);
    __inplace_merge_8b7e(__first, m, __last, __comp, l2, __len.wrapping_sub(l2), __buff, __buff_size);
}

pub unsafe fn __stable_sort_47e4(
    __first: *mut *mut Tree,
    mut __last: *mut *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_Lambda_Lambda,
    __len: isize,
    __buff: *mut *mut Tree,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            __last = __last.sub(1);
            if ZoneList_Tree_ptr_StableSort_Lambda_Lambda::call(__comp, __last, __first) {
                _IterOps__ClassicAlgPolicy::iter_swap_Tree_ptr_ptr_ref_f94d(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_5e26(__first, __last, __comp);
        return;
    }
    let l2: isize = __len / 2;
    let m: *mut *mut Tree = __first.offset(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(unique_ptr_Tree_ptr___destruct_n_ref::new___destruct_n_ref_0(__buff, &raw mut d));
        __stable_sort_move_08a0(__first, m, __comp, l2, __buff);
        __stable_sort_move_08a0(m, __last, __comp, __len.wrapping_sub(l2), __buff.offset(l2));
        __merge_move_assign_472b(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_47e4(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_47e4(m, __last, __comp, __len.wrapping_sub(l2), __buff, __buff_size);
    __inplace_merge_74d3(__first, m, __last, __comp, l2, __len.wrapping_sub(l2), __buff, __buff_size);
}

pub unsafe fn __stable_sort_impl_a6cf(
    __first: __wrap_iter_CaseInfo_ptr,
    __last: __wrap_iter_CaseInfo_ptr,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
) {
    let len = op_sub_CaseInfo_ptr(__last, __first);
    let mut unique_buf = unique_ptr_CaseInfo_0ab5::new_50cc();
    let ___unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair_CaseInfo_ptr_isize::new_ae9c(std::ptr::null_mut::<CaseInfo>(), 0);
    if len > 128 {
        unique_ptr_CaseInfo_0ab5::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer_CaseInfo(len)).0,
        );
        buf.first = unique_buf.get();
        buf.second = (*unique_ptr_CaseInfo_0ab5::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_d87a(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn __stable_sort_impl_f71f(
    __first: __wrap_iter_WasmExport_ptr,
    __last: __wrap_iter_WasmExport_ptr,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
) {
    let len = op_sub_WasmExport_ptr(__last, __first);
    let mut unique_buf = unique_ptr_WasmExport_8839::new_5e73();
    let ___unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair_WasmExport_ptr_isize::new_17ed(std::ptr::null_mut::<WasmExport>(), 0);
    if len > 128 {
        unique_ptr_WasmExport_8839::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer_WasmExport(len)).0,
        );
        buf.first = unique_buf.get();
        buf.second = (*unique_ptr_WasmExport_8839::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_a15a(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn __stable_sort_impl_31ae(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda,
) {
    let len: isize = rt::ptr_diff(__last, __first);
    let mut unique_buf = unique_ptr_557f::new_dfda();
    let ___unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair_pair_i32_Node_ptr_ptr_isize::new_c470(std::ptr::null_mut::<pair_i32_Node_ptr>(), 0);
    if len > 0 {
        unique_ptr_557f::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer_pair_i32_Node_ptr(len)).0,
        );
        buf.first = unique_buf.get();
        buf.second = (*unique_ptr_557f::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_4e9e(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn __stable_sort_impl_de6c(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
) {
    let len: isize = rt::ptr_diff(__last, __first);
    let mut unique_buf = unique_ptr_557f::new_dfda();
    let ___unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair_pair_i32_Node_ptr_ptr_isize::new_c470(std::ptr::null_mut::<pair_i32_Node_ptr>(), 0);
    if len > 0 {
        unique_ptr_557f::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer_pair_i32_Node_ptr(len)).0,
        );
        buf.first = unique_buf.get();
        buf.second = (*unique_ptr_557f::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_1207(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn __stable_sort_impl_5f8f(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
) {
    let len: isize = rt::ptr_diff(__last, __first);
    let mut unique_buf = unique_ptr_557f::new_dfda();
    let ___unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair_pair_i32_Node_ptr_ptr_isize::new_c470(std::ptr::null_mut::<pair_i32_Node_ptr>(), 0);
    if len > 0 {
        unique_ptr_557f::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer_pair_i32_Node_ptr(len)).0,
        );
        buf.first = unique_buf.get();
        buf.second = (*unique_ptr_557f::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_9eec(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn __stable_sort_impl_74a7(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
) {
    let len: isize = rt::ptr_diff(__last, __first);
    let mut unique_buf = unique_ptr_557f::new_dfda();
    let ___unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair_pair_i32_Node_ptr_ptr_isize::new_c470(std::ptr::null_mut::<pair_i32_Node_ptr>(), 0);
    if len > 0 {
        unique_ptr_557f::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer_pair_i32_Node_ptr(len)).0,
        );
        buf.first = unique_buf.get();
        buf.second = (*unique_ptr_557f::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_e533(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn __stable_sort_impl_4b9f(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
) {
    let len: isize = rt::ptr_diff(__last, __first);
    let mut unique_buf = unique_ptr_557f::new_dfda();
    let ___unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair_pair_i32_Node_ptr_ptr_isize::new_c470(std::ptr::null_mut::<pair_i32_Node_ptr>(), 0);
    if len > 0 {
        unique_ptr_557f::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer_pair_i32_Node_ptr(len)).0,
        );
        buf.first = unique_buf.get();
        buf.second = (*unique_ptr_557f::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_7e70(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn __stable_sort_impl_6087(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
) {
    let len: isize = rt::ptr_diff(__last, __first);
    let mut unique_buf = unique_ptr_557f::new_dfda();
    let ___unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair_pair_i32_Node_ptr_ptr_isize::new_c470(std::ptr::null_mut::<pair_i32_Node_ptr>(), 0);
    if len > 0 {
        unique_ptr_557f::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer_pair_i32_Node_ptr(len)).0,
        );
        buf.first = unique_buf.get();
        buf.second = (*unique_ptr_557f::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_0e35(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn __stable_sort_impl_a333(
    __first: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
    __comp: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253,
) {
    let len: isize = rt::ptr_diff(__last, __first);
    let mut unique_buf = unique_ptr_Case_21d1::new_92b1();
    let ___unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair_Case_ptr_isize::new_2f47(std::ptr::null_mut::<SwitchOp_Case>(), 0);
    if len > 128 {
        unique_ptr_Case_21d1::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer_Case(len)).0,
        );
        buf.first = unique_buf.get();
        buf.second = (*unique_ptr_Case_21d1::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_dbc0(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn __stable_sort_impl_9690(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_fn_Lambda,
) {
    let len: isize = rt::ptr_diff(__last, __first);
    let mut unique_buf = unique_ptr_Tree_ptr_79af::new_8a64();
    let ___unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair_Tree_ptr_ptr_isize::new_35b0(std::ptr::null_mut::<*mut Tree>(), 0);
    if len > 128 {
        unique_ptr_Tree_ptr_79af::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer_Tree_ptr(len)).0,
        );
        buf.first = unique_buf.get();
        buf.second = (*unique_ptr_Tree_ptr_79af::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_b287(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn __stable_sort_impl_cfaf(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_Lambda_Lambda,
) {
    let len: isize = rt::ptr_diff(__last, __first);
    let mut unique_buf = unique_ptr_Tree_ptr_79af::new_8a64();
    let ___unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair_Tree_ptr_ptr_isize::new_35b0(std::ptr::null_mut::<*mut Tree>(), 0);
    if len > 128 {
        unique_ptr_Tree_ptr_79af::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer_Tree_ptr(len)).0,
        );
        buf.first = unique_buf.get();
        buf.second = (*unique_ptr_Tree_ptr_79af::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_47e4(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn stable_sort___wrap_iter_CaseInfo_ptr_Lambda(
    __first: __wrap_iter_CaseInfo_ptr,
    __last: __wrap_iter_CaseInfo_ptr,
    mut __comp: SwitchInfo_CasesSortedByValue_Lambda,
) {
    __stable_sort_impl_a6cf(__first, __last, &raw mut __comp);
}

pub unsafe fn stable_sort_5a10(
    __first: __wrap_iter_WasmExport_ptr,
    __last: __wrap_iter_WasmExport_ptr,
    mut __comp: ModuleDecoderImpl_DecodeExportSection_Lambda,
) {
    __stable_sort_impl_f71f(__first, __last, &raw mut __comp);
}

pub unsafe fn __Cr_stable_sort_pair_i32_Node_ptr_ptr_Lambda_pair_i32_Node_ptr_ptr_pair_i32_Node_ptr_ptr_Lam_e68c0(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    mut __comp: MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda,
) {
    __stable_sort_impl_31ae(__first, __last, &raw mut __comp);
}

pub unsafe fn __Cr_stable_sort_pair_i32_Node_ptr_ptr_Lambda_pair_i32_Node_ptr_ptr_pair_i32_Node_ptr_ptr_Lam_adab0(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    mut __comp: MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
) {
    __stable_sort_impl_de6c(__first, __last, &raw mut __comp);
}

pub unsafe fn __Cr_stable_sort_pair_i32_Node_ptr_ptr_Lambda_pair_i32_Node_ptr_ptr_pair_i32_Node_ptr_ptr_Lam_f4076(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    mut __comp: MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
) {
    __stable_sort_impl_5f8f(__first, __last, &raw mut __comp);
}

pub unsafe fn __Cr_stable_sort_pair_i32_Node_ptr_ptr_Lambda_pair_i32_Node_ptr_ptr_pair_i32_Node_ptr_ptr_Lam_abda1(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    mut __comp: MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
) {
    __stable_sort_impl_74a7(__first, __last, &raw mut __comp);
}

pub unsafe fn __Cr_stable_sort_pair_i32_Node_ptr_ptr_Lambda_pair_i32_Node_ptr_ptr_pair_i32_Node_ptr_ptr_Lam_65094(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    mut __comp: MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
) {
    __stable_sort_impl_4b9f(__first, __last, &raw mut __comp);
}

pub unsafe fn __Cr_stable_sort_pair_i32_Node_ptr_ptr_Lambda_pair_i32_Node_ptr_ptr_pair_i32_Node_ptr_ptr_Lam_5c8e3(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    mut __comp: MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
) {
    __stable_sort_impl_6087(__first, __last, &raw mut __comp);
}

pub unsafe fn stable_sort_Case_ptr_Lambda(
    __first: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
    mut __comp: IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253,
) {
    __stable_sort_impl_a333(__first, __last, &raw mut __comp);
}

pub unsafe fn __Cr_stable_sort_Tree_ptr_ptr_Lambda_Tree_ptr_ptr_Tree_ptr_ptr_Lambda_310_28c1f(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    mut __comp: ZoneList_Tree_ptr_StableSort_fn_Lambda,
) {
    __stable_sort_impl_9690(__first, __last, &raw mut __comp);
}

pub unsafe fn __Cr_stable_sort_Tree_ptr_ptr_Lambda_Tree_ptr_ptr_Tree_ptr_ptr_Lambda_310_03e9d(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    mut __comp: ZoneList_Tree_ptr_StableSort_Lambda_Lambda,
) {
    __stable_sort_impl_cfaf(__first, __last, &raw mut __comp);
}
