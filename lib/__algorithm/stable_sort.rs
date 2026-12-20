//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/stable_sort.h

use crate::lib::__algorithm::inplace_merge::__inplace_merge;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::sort::{
    __insertion_sort_1870, __insertion_sort_22ad, __insertion_sort_5e26, __insertion_sort_dfd3, __insertion_sort_e970,
    __insertion_sort_pair_i32_Node_ptr_ptr,
};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __Cr_op_sub_T_T_218_cf9af, __wrap_iter};
use crate::lib::__memory::construct_at::__Cr___construct_at_T_T_43_58845;
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_b539b, unique_ptr_557f, unique_ptr_CaseInfo_0ab5, unique_ptr_Case_21d1, unique_ptr_Tree_ptr_79af,
    unique_ptr_WasmExport_8839, unique_ptr_cee4,
};
use crate::lib::__memory::unique_temporary_buffer::__allocate_unique_temporary_buffer;
use crate::lib::__utility::pair::{pair, pair_pair_i32_Node_ptr_ptr_isize};
use crate::src::compiler::backend::instruction_selector_impl::{CaseInfo, SwitchInfo_CasesSortedByValue_Lambda};
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::copies::lib::__algorithm::inplace_merge::{
    __inplace_merge_1658, __inplace_merge_46db, __inplace_merge_74d3, __inplace_merge_8b7e, __inplace_merge_d984,
};
use crate::src::maglev::maglev_ir::Node;
use crate::src::maglev::maglev_reducer::MaglevReducer_FlushNodesToBlock_Lambda;
use crate::src::regexp::regexp_ast::Tree;
use crate::src::regexp::regexp_compiler_tonode::Disjunction_SortConsecutiveAtoms_Lambda;
use crate::src::wasm::module_decoder_impl::ModuleDecoderImpl_DecodeExportSection_Lambda;
use crate::src::wasm::wasm_module::WasmExport;
use crate::src::zone::zone_list::{ZoneList_StableSort_Lambda, ZoneList_Tree_ptr_StableSort_fn_Lambda};

pub unsafe fn __insertion_sort_move_6e52(
    mut __first1: __wrap_iter<*mut CaseInfo>,
    __last1: __wrap_iter<*mut CaseInfo>,
    __first2: *mut CaseInfo,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
) {
    if !__Cr_op_eq_T_T_bc68b::<CaseInfo>(__first1, __last1) {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h =
            <__Cr_unique_ptr_b539b<CaseInfo, *mut __destruct_n>>::new_T___destruct_n_ref_170(__first2, &raw mut d);
        let _h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __Cr___construct_at_T_T_43_58845::<CaseInfo>(
            last2,
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<CaseInfo>(__first1),
        );
        last2 = last2.add(1);
        while !__Cr_op_eq_T_T_bc68b::<CaseInfo>(
            *__wrap_iter::<*mut CaseInfo>::__Cr_op_inc_0be8d(&raw mut __first1),
            __last1,
        ) {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if SwitchInfo_CasesSortedByValue_Lambda::call(__comp, *__first1.op_deref(), *i2) {
                __Cr___construct_at_T_T_43_58845::<CaseInfo>(j2, *i2);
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
                *j2 = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<CaseInfo>(__first1);
            } else {
                __Cr___construct_at_T_T_43_58845::<CaseInfo>(
                    j2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<CaseInfo>(__first1),
                );
            }
            last2 = last2.add(1);
        }
        <__Cr_unique_ptr_b539b<CaseInfo, *mut __destruct_n>>::release(&raw mut h);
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
        let mut h =
            <__Cr_unique_ptr_b539b<SwitchOp_Case, *mut __destruct_n>>::new_T___destruct_n_ref_170(__first2, &raw mut d);
        let _h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __Cr___construct_at_T_T_43_58845::<SwitchOp_Case>(
            last2,
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SwitchOp_Case>(__first1),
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
            if IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253::call(__comp, *__first1, *i2) {
                __Cr___construct_at_T_T_43_58845::<SwitchOp_Case>(j2, *i2);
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
                *j2 = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SwitchOp_Case>(__first1);
            } else {
                __Cr___construct_at_T_T_43_58845::<SwitchOp_Case>(
                    j2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SwitchOp_Case>(__first1),
                );
            }
            last2 = last2.add(1);
        }
        <__Cr_unique_ptr_b539b<SwitchOp_Case, *mut __destruct_n>>::release(&raw mut h);
    }
}

pub unsafe fn __insertion_sort_move<T: Copy>(
    mut __first1: *mut pair<i32, *mut Node>,
    __last1: *mut pair<i32, *mut Node>,
    __first2: *mut pair<i32, *mut Node>,
    __comp: *mut MaglevReducer_FlushNodesToBlock_Lambda<T>,
) {
    if __first1 != __last1 {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h = unique_ptr_cee4::new_T___destruct_n_ref_170(__first2, &raw mut d);
        let _h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __Cr___construct_at_T_T_43_58845::<pair<i32, *mut Node>>(
            last2,
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, *mut Node>>(__first1),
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
            if MaglevReducer_FlushNodesToBlock_Lambda::<T>::call(__comp, *__first1, *i2) {
                __Cr___construct_at_T_T_43_58845::<pair<i32, *mut Node>>(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && MaglevReducer_FlushNodesToBlock_Lambda::<T>::call(__comp, *__first1, *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    pair::<i32, *mut Node>::__Cr_op_assign_T_a1b69(j2, i2);
                    j2 = j2.sub(1);
                }
                pair::<i32, *mut Node>::__Cr_op_assign_T_a1b69(
                    j2,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, *mut Node>>(__first1),
                );
            } else {
                __Cr___construct_at_T_T_43_58845::<pair<i32, *mut Node>>(
                    j2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, *mut Node>>(__first1),
                );
            }
            last2 = last2.add(1);
        }
        unique_ptr_cee4::release(&raw mut h);
    }
}

pub unsafe fn __insertion_sort_move_a691(
    mut __first1: __wrap_iter<*mut WasmExport>,
    __last1: __wrap_iter<*mut WasmExport>,
    __first2: *mut WasmExport,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
) {
    if !__Cr_op_eq_T_T_bc68b::<WasmExport>(__first1, __last1) {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h =
            <__Cr_unique_ptr_b539b<WasmExport, *mut __destruct_n>>::new_T___destruct_n_ref_170(__first2, &raw mut d);
        let _h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __Cr___construct_at_T_T_43_58845::<WasmExport>(
            last2,
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<WasmExport>(__first1),
        );
        last2 = last2.add(1);
        while !__Cr_op_eq_T_T_bc68b::<WasmExport>(
            *__wrap_iter::<*mut WasmExport>::__Cr_op_inc_0be8d(&raw mut __first1),
            __last1,
        ) {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if ModuleDecoderImpl_DecodeExportSection_Lambda::call(__comp, *__first1.op_deref(), *i2) {
                __Cr___construct_at_T_T_43_58845::<WasmExport>(j2, *i2);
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
                *j2 = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<WasmExport>(__first1);
            } else {
                __Cr___construct_at_T_T_43_58845::<WasmExport>(
                    j2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<WasmExport>(__first1),
                );
            }
            last2 = last2.add(1);
        }
        <__Cr_unique_ptr_b539b<WasmExport, *mut __destruct_n>>::release(&raw mut h);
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
        let mut h =
            <__Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n>>::new_T___destruct_n_ref_170(__first2, &raw mut d);
        let _h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __Cr___construct_at_T_T_43_58845::<*mut Tree>(
            last2,
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first1),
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
            if ZoneList_Tree_ptr_StableSort_fn_Lambda::internal_call_Tree_ptr_ref_Tree_ptr_ref_const_e9733(
                __comp, __first1, i2,
            ) {
                __Cr___construct_at_T_T_43_58845::<*mut Tree>(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && ZoneList_Tree_ptr_StableSort_fn_Lambda::internal_call_Tree_ptr_ref_Tree_ptr_ref_const_e9733(
                        __comp,
                        __first1,
                        {
                            i2 = i2.sub(1);
                            i2
                        },
                    )
                {
                    *j2 = *i2;
                    j2 = j2.sub(1);
                }
                *j2 = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first1);
            } else {
                __Cr___construct_at_T_T_43_58845::<*mut Tree>(
                    j2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first1),
                );
            }
            last2 = last2.add(1);
        }
        <__Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n>>::release(&raw mut h);
    }
}

pub unsafe fn __insertion_sort_move_e1a9(
    mut __first1: *mut *mut Tree,
    __last1: *mut *mut Tree,
    __first2: *mut *mut Tree,
    __comp: *mut ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda>,
) {
    if __first1 != __last1 {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h =
            <__Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n>>::new_T___destruct_n_ref_170(__first2, &raw mut d);
        let _h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __Cr___construct_at_T_T_43_58845::<*mut Tree>(
            last2,
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first1),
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
            if ZoneList_StableSort_Lambda::<Disjunction_SortConsecutiveAtoms_Lambda>::internal_call_Tree_ptr_ref_Tree_ptr_ref_const_fe2c5(__comp, __first1, i2) {
                __Cr___construct_at_T_T_43_58845::<*mut Tree>(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2 && ZoneList_StableSort_Lambda::<Disjunction_SortConsecutiveAtoms_Lambda>::internal_call_Tree_ptr_ref_Tree_ptr_ref_const_fe2c5(__comp, __first1, {
                    i2 = i2.sub(1);
                    i2
                }) {
                    *j2 = *i2;
                    j2 = j2.sub(1);
                }
                *j2 = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first1);
            } else {
                __Cr___construct_at_T_T_43_58845::<*mut Tree>(j2, *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first1));
            }
            last2 = last2.add(1);
        }
        <__Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n>>::release(&raw mut h);
    }
}

pub unsafe fn __merge_move_construct_8bb6(
    mut __first1: __wrap_iter<*mut CaseInfo>,
    __last1: __wrap_iter<*mut CaseInfo>,
    mut __first2: __wrap_iter<*mut CaseInfo>,
    __last2: __wrap_iter<*mut CaseInfo>,
    mut __result: *mut CaseInfo,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = <__Cr_unique_ptr_b539b<CaseInfo, *mut __destruct_n>>::new_T___destruct_n_ref_170(__result, &raw mut d);
    let _h = rt::guard(&raw mut h);
    loop {
        if __Cr_op_eq_T_T_bc68b::<CaseInfo>(__first1, __last1) {
            while !__Cr_op_eq_T_T_bc68b::<CaseInfo>(__first2, __last2) {
                __Cr___construct_at_T_T_43_58845::<CaseInfo>(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<CaseInfo>(__first2),
                );
                __wrap_iter::<*mut CaseInfo>::__Cr_op_inc_0be8d(&raw mut __first2);
                __result = __result.add(1);
            }
            <__Cr_unique_ptr_b539b<CaseInfo, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if __Cr_op_eq_T_T_bc68b::<CaseInfo>(__first2, __last2) {
            while !__Cr_op_eq_T_T_bc68b::<CaseInfo>(__first1, __last1) {
                __Cr___construct_at_T_T_43_58845::<CaseInfo>(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<CaseInfo>(__first1),
                );
                __wrap_iter::<*mut CaseInfo>::__Cr_op_inc_0be8d(&raw mut __first1);
                __result = __result.add(1);
            }
            <__Cr_unique_ptr_b539b<CaseInfo, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if SwitchInfo_CasesSortedByValue_Lambda::call(__comp, *__first2.op_deref(), *__first1.op_deref()) {
            __Cr___construct_at_T_T_43_58845::<CaseInfo>(
                __result,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<CaseInfo>(__first2),
            );
            __wrap_iter::<*mut CaseInfo>::__Cr_op_inc_0be8d(&raw mut __first2);
        } else {
            __Cr___construct_at_T_T_43_58845::<CaseInfo>(
                __result,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<CaseInfo>(__first1),
            );
            __wrap_iter::<*mut CaseInfo>::__Cr_op_inc_0be8d(&raw mut __first1);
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
    let mut h =
        <__Cr_unique_ptr_b539b<SwitchOp_Case, *mut __destruct_n>>::new_T___destruct_n_ref_170(__result, &raw mut d);
    let _h = rt::guard(&raw mut h);
    loop {
        if __first1 == __last1 {
            while __first2 != __last2 {
                __Cr___construct_at_T_T_43_58845::<SwitchOp_Case>(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SwitchOp_Case>(__first2),
                );
                __first2 = __first2.add(1);
                __result = __result.add(1);
            }
            <__Cr_unique_ptr_b539b<SwitchOp_Case, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if __first2 == __last2 {
            while __first1 != __last1 {
                __Cr___construct_at_T_T_43_58845::<SwitchOp_Case>(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SwitchOp_Case>(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            <__Cr_unique_ptr_b539b<SwitchOp_Case, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253::call(__comp, *__first2, *__first1) {
            __Cr___construct_at_T_T_43_58845::<SwitchOp_Case>(
                __result,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SwitchOp_Case>(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            __Cr___construct_at_T_T_43_58845::<SwitchOp_Case>(
                __result,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SwitchOp_Case>(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_construct<T: Copy>(
    mut __first1: *mut pair<i32, *mut Node>,
    __last1: *mut pair<i32, *mut Node>,
    mut __first2: *mut pair<i32, *mut Node>,
    __last2: *mut pair<i32, *mut Node>,
    mut __result: *mut pair<i32, *mut Node>,
    __comp: *mut MaglevReducer_FlushNodesToBlock_Lambda<T>,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = unique_ptr_cee4::new_T___destruct_n_ref_170(__result, &raw mut d);
    let _h = rt::guard(&raw mut h);
    loop {
        if __first1 == __last1 {
            while __first2 != __last2 {
                __Cr___construct_at_T_T_43_58845::<pair<i32, *mut Node>>(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, *mut Node>>(__first2),
                );
                __first2 = __first2.add(1);
                __result = __result.add(1);
            }
            unique_ptr_cee4::release(&raw mut h);
            return;
        }
        if __first2 == __last2 {
            while __first1 != __last1 {
                __Cr___construct_at_T_T_43_58845::<pair<i32, *mut Node>>(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, *mut Node>>(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            unique_ptr_cee4::release(&raw mut h);
            return;
        }
        if MaglevReducer_FlushNodesToBlock_Lambda::<T>::call(__comp, *__first2, *__first1) {
            __Cr___construct_at_T_T_43_58845::<pair<i32, *mut Node>>(
                __result,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, *mut Node>>(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            __Cr___construct_at_T_T_43_58845::<pair<i32, *mut Node>>(
                __result,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, *mut Node>>(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_construct_d3eb(
    mut __first1: __wrap_iter<*mut WasmExport>,
    __last1: __wrap_iter<*mut WasmExport>,
    mut __first2: __wrap_iter<*mut WasmExport>,
    __last2: __wrap_iter<*mut WasmExport>,
    mut __result: *mut WasmExport,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h =
        <__Cr_unique_ptr_b539b<WasmExport, *mut __destruct_n>>::new_T___destruct_n_ref_170(__result, &raw mut d);
    let _h = rt::guard(&raw mut h);
    loop {
        if __Cr_op_eq_T_T_bc68b::<WasmExport>(__first1, __last1) {
            while !__Cr_op_eq_T_T_bc68b::<WasmExport>(__first2, __last2) {
                __Cr___construct_at_T_T_43_58845::<WasmExport>(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<WasmExport>(__first2),
                );
                __wrap_iter::<*mut WasmExport>::__Cr_op_inc_0be8d(&raw mut __first2);
                __result = __result.add(1);
            }
            <__Cr_unique_ptr_b539b<WasmExport, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if __Cr_op_eq_T_T_bc68b::<WasmExport>(__first2, __last2) {
            while !__Cr_op_eq_T_T_bc68b::<WasmExport>(__first1, __last1) {
                __Cr___construct_at_T_T_43_58845::<WasmExport>(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<WasmExport>(__first1),
                );
                __wrap_iter::<*mut WasmExport>::__Cr_op_inc_0be8d(&raw mut __first1);
                __result = __result.add(1);
            }
            <__Cr_unique_ptr_b539b<WasmExport, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if ModuleDecoderImpl_DecodeExportSection_Lambda::call(__comp, *__first2.op_deref(), *__first1.op_deref()) {
            __Cr___construct_at_T_T_43_58845::<WasmExport>(
                __result,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<WasmExport>(__first2),
            );
            __wrap_iter::<*mut WasmExport>::__Cr_op_inc_0be8d(&raw mut __first2);
        } else {
            __Cr___construct_at_T_T_43_58845::<WasmExport>(
                __result,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<WasmExport>(__first1),
            );
            __wrap_iter::<*mut WasmExport>::__Cr_op_inc_0be8d(&raw mut __first1);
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
    let mut h = <__Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n>>::new_T___destruct_n_ref_170(__result, &raw mut d);
    let _h = rt::guard(&raw mut h);
    loop {
        if __first1 == __last1 {
            while __first2 != __last2 {
                __Cr___construct_at_T_T_43_58845::<*mut Tree>(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first2),
                );
                __first2 = __first2.add(1);
                __result = __result.add(1);
            }
            <__Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if __first2 == __last2 {
            while __first1 != __last1 {
                __Cr___construct_at_T_T_43_58845::<*mut Tree>(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            <__Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if ZoneList_Tree_ptr_StableSort_fn_Lambda::internal_call_Tree_ptr_ref_Tree_ptr_ref_const_e9733(
            __comp, __first2, __first1,
        ) {
            __Cr___construct_at_T_T_43_58845::<*mut Tree>(
                __result,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            __Cr___construct_at_T_T_43_58845::<*mut Tree>(
                __result,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first1),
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
    __comp: *mut ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda>,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = <__Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n>>::new_T___destruct_n_ref_170(__result, &raw mut d);
    let _h = rt::guard(&raw mut h);
    loop {
        if __first1 == __last1 {
            while __first2 != __last2 {
                __Cr___construct_at_T_T_43_58845::<*mut Tree>(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first2),
                );
                __first2 = __first2.add(1);
                __result = __result.add(1);
            }
            <__Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if __first2 == __last2 {
            while __first1 != __last1 {
                __Cr___construct_at_T_T_43_58845::<*mut Tree>(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            <__Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if ZoneList_StableSort_Lambda::<Disjunction_SortConsecutiveAtoms_Lambda>::internal_call_Tree_ptr_ref_Tree_ptr_ref_const_fe2c5(__comp, __first2, __first1) {
            __Cr___construct_at_T_T_43_58845::<*mut Tree>(__result, *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first2));
            __first2 = __first2.add(1);
        } else {
            __Cr___construct_at_T_T_43_58845::<*mut Tree>(__result, *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first1));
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
    mut __result: __wrap_iter<*mut CaseInfo>,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<CaseInfo>(__first1);
                __first1 = __first1.add(1);
                __wrap_iter::<*mut CaseInfo>::__Cr_op_inc_0be8d(&raw mut __result);
            }
            return;
        }
        if SwitchInfo_CasesSortedByValue_Lambda::call(__comp, *__first2, *__first1) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<CaseInfo>(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<CaseInfo>(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut CaseInfo>::__Cr_op_inc_0be8d(&raw mut __result);
    }
    while __first2 != __last2 {
        *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<CaseInfo>(__first2);
        __first2 = __first2.add(1);
        __wrap_iter::<*mut CaseInfo>::__Cr_op_inc_0be8d(&raw mut __result);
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
                *__result = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SwitchOp_Case>(__first1);
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            return;
        }
        if IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253::call(__comp, *__first2, *__first1) {
            *__result = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SwitchOp_Case>(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SwitchOp_Case>(__first1);
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    while __first2 != __last2 {
        *__result = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SwitchOp_Case>(__first2);
        __first2 = __first2.add(1);
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign<T: Copy>(
    mut __first1: *mut pair<i32, *mut Node>,
    __last1: *mut pair<i32, *mut Node>,
    mut __first2: *mut pair<i32, *mut Node>,
    __last2: *mut pair<i32, *mut Node>,
    mut __result: *mut pair<i32, *mut Node>,
    __comp: *mut MaglevReducer_FlushNodesToBlock_Lambda<T>,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                pair::<i32, *mut Node>::__Cr_op_assign_T_a1b69(
                    __result,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, *mut Node>>(__first1),
                );
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            return;
        }
        if MaglevReducer_FlushNodesToBlock_Lambda::<T>::call(__comp, *__first2, *__first1) {
            pair::<i32, *mut Node>::__Cr_op_assign_T_a1b69(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, *mut Node>>(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            pair::<i32, *mut Node>::__Cr_op_assign_T_a1b69(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, *mut Node>>(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    while __first2 != __last2 {
        pair::<i32, *mut Node>::__Cr_op_assign_T_a1b69(
            __result,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, *mut Node>>(__first2),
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
    mut __result: __wrap_iter<*mut WasmExport>,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result.op_deref() =
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<WasmExport>(__first1);
                __first1 = __first1.add(1);
                __wrap_iter::<*mut WasmExport>::__Cr_op_inc_0be8d(&raw mut __result);
            }
            return;
        }
        if ModuleDecoderImpl_DecodeExportSection_Lambda::call(__comp, *__first2, *__first1) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<WasmExport>(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<WasmExport>(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut WasmExport>::__Cr_op_inc_0be8d(&raw mut __result);
    }
    while __first2 != __last2 {
        *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<WasmExport>(__first2);
        __first2 = __first2.add(1);
        __wrap_iter::<*mut WasmExport>::__Cr_op_inc_0be8d(&raw mut __result);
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
                *__result = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first1);
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            return;
        }
        if ZoneList_Tree_ptr_StableSort_fn_Lambda::internal_call_Tree_ptr_ref_Tree_ptr_ref_const_e9733(
            __comp, __first2, __first1,
        ) {
            *__result = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first1);
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    while __first2 != __last2 {
        *__result = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first2);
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
    __comp: *mut ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda>,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first1);
                __first1 = __first1.add(1);
                __result = __result.add(1);
            }
            return;
        }
        if ZoneList_StableSort_Lambda::<Disjunction_SortConsecutiveAtoms_Lambda>::internal_call_Tree_ptr_ref_Tree_ptr_ref_const_fe2c5(__comp, __first2, __first1) {
            *__result = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first1);
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    while __first2 != __last2 {
        *__result = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first2);
        __first2 = __first2.add(1);
        __result = __result.add(1);
    }
}

pub unsafe fn __stable_sort_move_e041(
    __first1: __wrap_iter<*mut CaseInfo>,
    mut __last1: __wrap_iter<*mut CaseInfo>,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
    __len: isize,
    mut __first2: *mut CaseInfo,
) {
    match __len {
        0 => return,
        1 => {
            __Cr___construct_at_T_T_43_58845::<CaseInfo>(
                __first2,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<CaseInfo>(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 =
                <__Cr_unique_ptr_b539b<CaseInfo, *mut __destruct_n>>::new_T___destruct_n_ref_170(__first2, &raw mut d);
            let _h2 = rt::guard(&raw mut h2);
            if SwitchInfo_CasesSortedByValue_Lambda::call(
                __comp,
                *(*__wrap_iter::<*mut CaseInfo>::__Cr_op_dec_62b7f(&raw mut __last1)).op_deref(),
                *__first1.op_deref(),
            ) {
                __Cr___construct_at_T_T_43_58845::<CaseInfo>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<CaseInfo>(__last1),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_58845::<CaseInfo>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<CaseInfo>(__first1),
                );
            } else {
                __Cr___construct_at_T_T_43_58845::<CaseInfo>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<CaseInfo>(__first1),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_58845::<CaseInfo>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<CaseInfo>(__last1),
                );
            }
            <__Cr_unique_ptr_b539b<CaseInfo, *mut __destruct_n>>::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_6e52(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.__Cr_op_add_isize_const_972f5(l2);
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
            __Cr___construct_at_T_T_43_58845::<SwitchOp_Case>(
                __first2,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SwitchOp_Case>(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = <__Cr_unique_ptr_b539b<SwitchOp_Case, *mut __destruct_n>>::new_T___destruct_n_ref_170(
                __first2, &raw mut d,
            );
            let _h2 = rt::guard(&raw mut h2);
            __last1 = __last1.sub(1);
            if IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253::call(__comp, *__last1, *__first1) {
                __Cr___construct_at_T_T_43_58845::<SwitchOp_Case>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SwitchOp_Case>(__last1),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_58845::<SwitchOp_Case>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SwitchOp_Case>(__first1),
                );
            } else {
                __Cr___construct_at_T_T_43_58845::<SwitchOp_Case>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SwitchOp_Case>(__first1),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_58845::<SwitchOp_Case>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SwitchOp_Case>(__last1),
                );
            }
            <__Cr_unique_ptr_b539b<SwitchOp_Case, *mut __destruct_n>>::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_67bc(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.offset(l2);
    __stable_sort_dbc0(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_dbc0(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_1da3(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move<T: Copy>(
    __first1: *mut pair<i32, *mut Node>,
    mut __last1: *mut pair<i32, *mut Node>,
    __comp: *mut MaglevReducer_FlushNodesToBlock_Lambda<T>,
    __len: isize,
    mut __first2: *mut pair<i32, *mut Node>,
) {
    match __len {
        0 => return,
        1 => {
            __Cr___construct_at_T_T_43_58845::<pair<i32, *mut Node>>(
                __first2,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, *mut Node>>(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = unique_ptr_cee4::new_T___destruct_n_ref_170(__first2, &raw mut d);
            let _h2 = rt::guard(&raw mut h2);
            __last1 = __last1.sub(1);
            let p_1 = __last1 as *const pair<i32, *mut Node>;
            let p_2 = __first1 as *const pair<i32, *mut Node>;
            if MaglevReducer_FlushNodesToBlock_Lambda::<T>::call(__comp, *p_1, *p_2) {
                __Cr___construct_at_T_T_43_58845::<pair<i32, *mut Node>>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, *mut Node>>(__last1),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_58845::<pair<i32, *mut Node>>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, *mut Node>>(__first1),
                );
            } else {
                __Cr___construct_at_T_T_43_58845::<pair<i32, *mut Node>>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, *mut Node>>(__first1),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_58845::<pair<i32, *mut Node>>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, *mut Node>>(__last1),
                );
            }
            unique_ptr_cee4::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move::<T>(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.offset(l2);
    __stable_sort::<T>(__first1, m, __comp, l2, __first2, l2);
    __stable_sort::<T>(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct::<T>(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move_2e63(
    __first1: __wrap_iter<*mut WasmExport>,
    mut __last1: __wrap_iter<*mut WasmExport>,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
    __len: isize,
    mut __first2: *mut WasmExport,
) {
    match __len {
        0 => return,
        1 => {
            __Cr___construct_at_T_T_43_58845::<WasmExport>(
                __first2,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<WasmExport>(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = <__Cr_unique_ptr_b539b<WasmExport, *mut __destruct_n>>::new_T___destruct_n_ref_170(
                __first2, &raw mut d,
            );
            let _h2 = rt::guard(&raw mut h2);
            let p_1 =
                (*__wrap_iter::<*mut WasmExport>::__Cr_op_dec_62b7f(&raw mut __last1)).op_deref() as *const WasmExport;
            let p_2 = __first1.op_deref() as *const WasmExport;
            if ModuleDecoderImpl_DecodeExportSection_Lambda::call(__comp, *p_1, *p_2) {
                __Cr___construct_at_T_T_43_58845::<WasmExport>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<WasmExport>(__last1),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_58845::<WasmExport>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<WasmExport>(__first1),
                );
            } else {
                __Cr___construct_at_T_T_43_58845::<WasmExport>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<WasmExport>(__first1),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_58845::<WasmExport>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<WasmExport>(__last1),
                );
            }
            <__Cr_unique_ptr_b539b<WasmExport, *mut __destruct_n>>::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_a691(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.__Cr_op_add_isize_const_972f5(l2);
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
            __Cr___construct_at_T_T_43_58845::<*mut Tree>(
                __first2,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 =
                <__Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n>>::new_T___destruct_n_ref_170(__first2, &raw mut d);
            let _h2 = rt::guard(&raw mut h2);
            __last1 = __last1.sub(1);
            if ZoneList_Tree_ptr_StableSort_fn_Lambda::internal_call_Tree_ptr_ref_Tree_ptr_ref_const_e9733(
                __comp, __last1, __first1,
            ) {
                __Cr___construct_at_T_T_43_58845::<*mut Tree>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__last1),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_58845::<*mut Tree>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first1),
                );
            } else {
                __Cr___construct_at_T_T_43_58845::<*mut Tree>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first1),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_58845::<*mut Tree>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__last1),
                );
            }
            <__Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n>>::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_7305(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.offset(l2);
    __stable_sort_b287(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_b287(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_83aa(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_move_08a0(
    __first1: *mut *mut Tree,
    mut __last1: *mut *mut Tree,
    __comp: *mut ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda>,
    __len: isize,
    mut __first2: *mut *mut Tree,
) {
    match __len {
        0 => return,
        1 => {
            __Cr___construct_at_T_T_43_58845::<*mut Tree>(
                __first2,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 =
                <__Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n>>::new_T___destruct_n_ref_170(__first2, &raw mut d);
            let _h2 = rt::guard(&raw mut h2);
            __last1 = __last1.sub(1);
            if ZoneList_StableSort_Lambda::<Disjunction_SortConsecutiveAtoms_Lambda>::internal_call_Tree_ptr_ref_Tree_ptr_ref_const_fe2c5(__comp, __last1, __first1) {
                __Cr___construct_at_T_T_43_58845::<*mut Tree>(__first2, *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__last1));
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_58845::<*mut Tree>(__first2, *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first1));
            } else {
                __Cr___construct_at_T_T_43_58845::<*mut Tree>(__first2, *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__first1));
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_58845::<*mut Tree>(__first2, *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(__last1));
            }
            <__Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n>>::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_e1a9(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.offset(l2);
    __stable_sort_47e4(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_47e4(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_3ba3(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_d87a(
    __first: __wrap_iter<*mut CaseInfo>,
    mut __last: __wrap_iter<*mut CaseInfo>,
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
                *(*__wrap_iter::<*mut CaseInfo>::__Cr_op_dec_62b7f(&raw mut __last)).op_deref(),
                *__first.op_deref(),
            ) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<CaseInfo>(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_e970(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.__Cr_op_add_isize_const_972f5(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(<__Cr_unique_ptr_b539b<CaseInfo, *mut __destruct_n>>::new_T___destruct_n_ref_170(
            __buff, &raw mut d,
        ));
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
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<SwitchOp_Case>(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_dfd3(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.offset(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(<__Cr_unique_ptr_b539b<SwitchOp_Case, *mut __destruct_n>>::new_T___destruct_n_ref_170(
            __buff, &raw mut d,
        ));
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

pub unsafe fn __stable_sort<T: Copy>(
    __first: *mut pair<i32, *mut Node>,
    mut __last: *mut pair<i32, *mut Node>,
    __comp: *mut MaglevReducer_FlushNodesToBlock_Lambda<T>,
    __len: isize,
    __buff: *mut pair<i32, *mut Node>,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            __last = __last.sub(1);
            let p_1 = __last as *const pair<i32, *mut Node>;
            let p_2 = __first as *const pair<i32, *mut Node>;
            if MaglevReducer_FlushNodesToBlock_Lambda::<T>::call(__comp, *p_1, *p_2) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_807f5::<i32, *mut Node>(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_pair_i32_Node_ptr_ptr::<T>(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.offset(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(unique_ptr_cee4::new_T___destruct_n_ref_170(__buff, &raw mut d));
        __stable_sort_move::<T>(__first, m, __comp, l2, __buff);
        __stable_sort_move::<T>(m, __last, __comp, __len.wrapping_sub(l2), __buff.offset(l2));
        __merge_move_assign::<T>(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort::<T>(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort::<T>(m, __last, __comp, __len.wrapping_sub(l2), __buff, __buff_size);
    __inplace_merge::<T>(__first, m, __last, __comp, l2, __len.wrapping_sub(l2), __buff, __buff_size);
}

pub unsafe fn __stable_sort_a15a(
    __first: __wrap_iter<*mut WasmExport>,
    mut __last: __wrap_iter<*mut WasmExport>,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
    __len: isize,
    __buff: *mut WasmExport,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            let p_1 =
                (*__wrap_iter::<*mut WasmExport>::__Cr_op_dec_62b7f(&raw mut __last)).op_deref() as *const WasmExport;
            let p_2 = __first.op_deref() as *const WasmExport;
            if ModuleDecoderImpl_DecodeExportSection_Lambda::call(__comp, *p_1, *p_2) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<WasmExport>(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_1870(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.__Cr_op_add_isize_const_972f5(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(<__Cr_unique_ptr_b539b<WasmExport, *mut __destruct_n>>::new_T___destruct_n_ref_170(
            __buff, &raw mut d,
        ));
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
            if ZoneList_Tree_ptr_StableSort_fn_Lambda::internal_call_Tree_ptr_ref_Tree_ptr_ref_const_e9733(
                __comp, __last, __first,
            ) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*mut Tree>(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_22ad(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.offset(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(<__Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n>>::new_T___destruct_n_ref_170(
            __buff, &raw mut d,
        ));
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
    __comp: *mut ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda>,
    __len: isize,
    __buff: *mut *mut Tree,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            __last = __last.sub(1);
            if ZoneList_StableSort_Lambda::<Disjunction_SortConsecutiveAtoms_Lambda>::internal_call_Tree_ptr_ref_Tree_ptr_ref_const_fe2c5(__comp, __last, __first) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*mut Tree>(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_5e26(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.offset(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 = rt::scoped(<__Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n>>::new_T___destruct_n_ref_170(
            __buff, &raw mut d,
        ));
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
    __first: __wrap_iter<*mut CaseInfo>,
    __last: __wrap_iter<*mut CaseInfo>,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
) {
    let len = __Cr_op_sub_T_T_218_cf9af::<CaseInfo>(__last, __first);
    let mut unique_buf = unique_ptr_CaseInfo_0ab5::new();
    let _unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair::<*mut CaseInfo, isize>::__Cr_new_T_T_141_d5787(std::ptr::null_mut::<CaseInfo>(), 0);
    if len > 128 {
        unique_ptr_CaseInfo_0ab5::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer::<CaseInfo>(len)).0,
        );
        buf.first = unique_buf.__Cr_get_const_f88af();
        buf.second = (*unique_ptr_CaseInfo_0ab5::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_d87a(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn __stable_sort_impl_f71f(
    __first: __wrap_iter<*mut WasmExport>,
    __last: __wrap_iter<*mut WasmExport>,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
) {
    let len = __Cr_op_sub_T_T_218_cf9af::<WasmExport>(__last, __first);
    let mut unique_buf = unique_ptr_WasmExport_8839::new();
    let _unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair::<*mut WasmExport, isize>::__Cr_new_T_T_141_d5787(std::ptr::null_mut::<WasmExport>(), 0);
    if len > 128 {
        unique_ptr_WasmExport_8839::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer::<WasmExport>(len)).0,
        );
        buf.first = unique_buf.__Cr_get_const_f88af();
        buf.second = (*unique_ptr_WasmExport_8839::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_a15a(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn __stable_sort_impl<T: Copy>(
    __first: *mut pair<i32, *mut Node>,
    __last: *mut pair<i32, *mut Node>,
    __comp: *mut MaglevReducer_FlushNodesToBlock_Lambda<T>,
) {
    let len: isize = rt::ptr_diff(__last, __first);
    let mut unique_buf = unique_ptr_557f::new();
    let _unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf =
        pair_pair_i32_Node_ptr_ptr_isize::__Cr_new_T_T_141_d5787(std::ptr::null_mut::<pair<i32, *mut Node>>(), 0);
    if len > 0 {
        unique_ptr_557f::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer::<pair<i32, *mut Node>>(len)).0,
        );
        buf.first = unique_buf.__Cr_get_const_f88af();
        buf.second = (*unique_ptr_557f::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort::<T>(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn __stable_sort_impl_a333(
    __first: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
    __comp: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253,
) {
    let len: isize = rt::ptr_diff(__last, __first);
    let mut unique_buf = unique_ptr_Case_21d1::new();
    let _unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair::<*mut SwitchOp_Case, isize>::__Cr_new_T_T_141_d5787(std::ptr::null_mut::<SwitchOp_Case>(), 0);
    if len > 128 {
        unique_ptr_Case_21d1::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer::<SwitchOp_Case>(len)).0,
        );
        buf.first = unique_buf.__Cr_get_const_f88af();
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
    let mut unique_buf = unique_ptr_Tree_ptr_79af::new();
    let _unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair::<*mut *mut Tree, isize>::__Cr_new_T_T_141_d5787(std::ptr::null_mut::<*mut Tree>(), 0);
    if len > 128 {
        unique_ptr_Tree_ptr_79af::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer::<*mut Tree>(len)).0,
        );
        buf.first = unique_buf.__Cr_get_const_f88af();
        buf.second = (*unique_ptr_Tree_ptr_79af::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_b287(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn __stable_sort_impl_cfaf(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    __comp: *mut ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda>,
) {
    let len: isize = rt::ptr_diff(__last, __first);
    let mut unique_buf = unique_ptr_Tree_ptr_79af::new();
    let _unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair::<*mut *mut Tree, isize>::__Cr_new_T_T_141_d5787(std::ptr::null_mut::<*mut Tree>(), 0);
    if len > 128 {
        unique_ptr_Tree_ptr_79af::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer::<*mut Tree>(len)).0,
        );
        buf.first = unique_buf.__Cr_get_const_f88af();
        buf.second = (*unique_ptr_Tree_ptr_79af::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_47e4(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn stable_sort___wrap_iter_CaseInfo_ptr_Lambda(
    __first: __wrap_iter<*mut CaseInfo>,
    __last: __wrap_iter<*mut CaseInfo>,
    mut __comp: SwitchInfo_CasesSortedByValue_Lambda,
) {
    __stable_sort_impl_a6cf(__first, __last, &raw mut __comp);
}

pub unsafe fn stable_sort_5a10(
    __first: __wrap_iter<*mut WasmExport>,
    __last: __wrap_iter<*mut WasmExport>,
    mut __comp: ModuleDecoderImpl_DecodeExportSection_Lambda,
) {
    __stable_sort_impl_f71f(__first, __last, &raw mut __comp);
}

pub unsafe fn stable_sort<T: Copy>(
    __first: *mut pair<i32, *mut Node>,
    __last: *mut pair<i32, *mut Node>,
    mut __comp: MaglevReducer_FlushNodesToBlock_Lambda<T>,
) {
    __stable_sort_impl::<T>(__first, __last, &raw mut __comp);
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
    mut __comp: ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda>,
) {
    __stable_sort_impl_cfaf(__first, __last, &raw mut __comp);
}
