//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/inplace_merge.h

use crate::lib::__algorithm::inplace_merge::__invert;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::lower_bound::{
    __Cr_lower_bound_Tree_ptr_ptr_Tree_ptr_Lambda_Tree_ptr_ptr_Tree_ptr_ptr_Tree_ptr_ref_Lambda_9_45f79,
    __Cr_lower_bound_Tree_ptr_ptr_Tree_ptr_Lambda_Tree_ptr_ptr_Tree_ptr_ptr_Tree_ptr_ref_Lambda_9_dba57,
    lower_bound_Case_ptr_Case_Lambda, lower_bound_T, lower_bound_a063, lower_bound_f60b,
};
use crate::lib::__algorithm::move_::{
    __Cr___move_T_T_T_111_2db7d, __Cr___move_T_T_T_111_3bad7, __Cr___move_T_T_T_111_41e95, __Cr___move_T_T_T_111_576a1,
    __Cr___move_T_T_T_111_c0a51, __Cr___move_T_T_T_111_ec8a3,
};
use crate::lib::__algorithm::rotate::{
    __Cr___rotate_T_T_T_163_44db5, __Cr___rotate_T_T_T_163_aa3f1, __Cr___rotate_T_T_T_163_fd285, __rotate_bbe3,
};
use crate::lib::__algorithm::upper_bound::{
    __upper_bound, __upper_bound_09d3, __upper_bound_2d4c, __upper_bound_5517, __upper_bound_914c, __upper_bound_f379,
};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::reverse_iterator::{
    __Cr_op_eq_T_T_198_12cd5, __Cr_op_eq_T_T_198_c4199, __Cr_op_ne_T_T_222_178e3, reverse_iterator,
};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::construct_at::{
    __Cr___construct_at_T_T_43_03aab, __Cr___construct_at_T_T_43_58845, __Cr___construct_at_T_T_43_a0aa7,
};
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_b539b, unique_ptr_7d83, unique_ptr_DomainDispatcher, unique_ptr_ccbe,
};
use crate::lib::__memory::unique_temporary_buffer::__allocate_unique_temporary_buffer;
use crate::lib::__utility::pair::{pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8};
use crate::lib::span::__Cr_span_af3c9;
use crate::src::compiler::backend::instruction_selector_impl::{CaseInfo, SwitchInfo_CasesSortedByValue_Lambda};
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::copies::lib::__algorithm::move_::{__move_4558, __move_922e};
use crate::src::regexp::regexp_ast::Tree;
use crate::src::regexp::regexp_compiler_tonode::Disjunction_SortConsecutiveAtoms_Lambda;
use crate::src::wasm::module_decoder_impl::ModuleDecoderImpl_DecodeExportSection_Lambda;
use crate::src::wasm::wasm_module::WasmExport;
use crate::src::zone::zone_list::{ZoneList_StableSort_Lambda, ZoneList_Tree_ptr_StableSort_fn_Lambda};
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    DomainDispatcher, FirstLessThan, FirstLessThan_span_const_u8,
};

impl __invert<*mut SwitchInfo_CasesSortedByValue_Lambda> {
    #[inline]
    pub unsafe fn call_CaseInfo_CaseInfo(this: *mut Self, __x: CaseInfo, __y: CaseInfo) -> bool {
        SwitchInfo_CasesSortedByValue_Lambda::call((*this).__p_, __y, __x)
    }
}

impl __invert<*mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253> {
    #[inline]
    pub unsafe fn call_Case_Case(this: *mut Self, __x: SwitchOp_Case, __y: SwitchOp_Case) -> bool {
        IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253::call((*this).__p_, __y, __x)
    }
}

impl __invert<*mut ModuleDecoderImpl_DecodeExportSection_Lambda> {
    #[inline]
    pub unsafe fn call_WasmExport_WasmExport(this: *mut Self, __x: WasmExport, __y: WasmExport) -> bool {
        ModuleDecoderImpl_DecodeExportSection_Lambda::call((*this).__p_, __y, __x)
    }
}

impl __invert<*mut ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda>> {
    #[inline]
    pub unsafe fn __Cr_call_Tree_ptr_Tree_ptr_Tree_ptr_ref_Tree_ptr_ref_58_5f671(
        this: *mut Self,
        __x: *const *mut Tree,
        __y: *const *mut Tree,
    ) -> bool {
        ZoneList_StableSort_Lambda::<Disjunction_SortConsecutiveAtoms_Lambda>::internal_call_Tree_ptr_ref_Tree_ptr_ref_const_fe2c5((*this).__p_, __y, __x)
    }
}

impl __invert<*mut ZoneList_Tree_ptr_StableSort_fn_Lambda> {
    #[inline]
    pub unsafe fn __Cr_call_Tree_ptr_Tree_ptr_Tree_ptr_ref_Tree_ptr_ref_58_5161e(
        this: *mut Self,
        __x: *const *mut Tree,
        __y: *const *mut Tree,
    ) -> bool {
        ZoneList_Tree_ptr_StableSort_fn_Lambda::internal_call_Tree_ptr_ref_Tree_ptr_ref_const_e9733(
            (*this).__p_,
            __y,
            __x,
        )
    }
}

pub unsafe fn __half_inplace_merge_e753(
    mut __first1: *mut CaseInfo,
    __last1: *mut CaseInfo,
    mut __first2: __wrap_iter<*mut CaseInfo>,
    __last2: __wrap_iter<*mut CaseInfo>,
    mut __result: __wrap_iter<*mut CaseInfo>,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
) {
    while __first1 != __last1 {
        if __Cr_op_eq_T_T_bc68b::<CaseInfo>(__first2, __last2) {
            __Cr___move_T_T_T_111_c0a51::<CaseInfo>(__first1, __last1, __result);
            return;
        }
        if SwitchInfo_CasesSortedByValue_Lambda::call(__comp, *__first2.op_deref(), *__first1) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<CaseInfo>(__first2);
            __wrap_iter::<*mut CaseInfo>::__Cr_op_inc_0be8d(&raw mut __first2);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<CaseInfo>(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut CaseInfo>::__Cr_op_inc_0be8d(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_6049(
    mut __first1: *mut SwitchOp_Case,
    __last1: *mut SwitchOp_Case,
    mut __first2: *mut SwitchOp_Case,
    __last2: *mut SwitchOp_Case,
    mut __result: *mut SwitchOp_Case,
    __comp: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            __Cr___move_T_T_T_111_41e95::<SwitchOp_Case>(__first1, __last1, __result);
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
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_41e1(
    mut __first1: *mut WasmExport,
    __last1: *mut WasmExport,
    mut __first2: __wrap_iter<*mut WasmExport>,
    __last2: __wrap_iter<*mut WasmExport>,
    mut __result: __wrap_iter<*mut WasmExport>,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
) {
    while __first1 != __last1 {
        if __Cr_op_eq_T_T_bc68b::<WasmExport>(__first2, __last2) {
            __Cr___move_T_T_T_111_c0a51::<WasmExport>(__first1, __last1, __result);
            return;
        }
        if ModuleDecoderImpl_DecodeExportSection_Lambda::call(__comp, *__first2.op_deref(), *__first1) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<WasmExport>(__first2);
            __wrap_iter::<*mut WasmExport>::__Cr_op_inc_0be8d(&raw mut __first2);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<WasmExport>(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut WasmExport>::__Cr_op_inc_0be8d(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_5bb6(
    mut __first1: *mut *mut Tree,
    __last1: *mut *mut Tree,
    mut __first2: *mut *mut Tree,
    __last2: *mut *mut Tree,
    mut __result: *mut *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_fn_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            __Cr___move_T_T_T_111_41e95::<*mut Tree>(__first1, __last1, __result);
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
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_d880(
    mut __first1: *mut *mut Tree,
    __last1: *mut *mut Tree,
    mut __first2: *mut *mut Tree,
    __last2: *mut *mut Tree,
    mut __result: *mut *mut Tree,
    __comp: *mut ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda>,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            __Cr___move_T_T_T_111_41e95::<*mut Tree>(__first1, __last1, __result);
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
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_bc48(
    mut __first1: reverse_iterator<*mut CaseInfo>,
    __last1: reverse_iterator<*mut CaseInfo>,
    mut __first2: reverse_iterator<__wrap_iter<*mut CaseInfo>>,
    __last2: reverse_iterator<__wrap_iter<*mut CaseInfo>>,
    mut __result: reverse_iterator<__wrap_iter<*mut CaseInfo>>,
    __comp: *mut __invert<*mut SwitchInfo_CasesSortedByValue_Lambda>,
) {
    while __Cr_op_ne_T_T_222_178e3::<CaseInfo>(__first1, __last1) {
        if __Cr_op_eq_T_T_198_c4199::<CaseInfo>(__first2, __last2) {
            __Cr___move_T_T_T_111_ec8a3::<CaseInfo>(__first1, __last1, __result);
            return;
        }
        if __invert::<*mut SwitchInfo_CasesSortedByValue_Lambda>::call_CaseInfo_CaseInfo(
            __comp,
            *__first2.__Cr_op_deref_const_390b9(),
            *__first1.__Cr_op_deref_const_71233(),
        ) {
            *__result.__Cr_op_deref_const_390b9() =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_3dc09::<CaseInfo>(__first2);
            reverse_iterator::<__wrap_iter<*mut CaseInfo>>::__Cr_op_inc_993af(&raw mut __first2);
        } else {
            *__result.__Cr_op_deref_const_390b9() =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<CaseInfo>(__first1);
            reverse_iterator::<*mut CaseInfo>::__Cr_op_inc_a5871(&raw mut __first1);
        }
        reverse_iterator::<__wrap_iter<*mut CaseInfo>>::__Cr_op_inc_993af(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_1978(
    mut __first1: reverse_iterator<*mut SwitchOp_Case>,
    __last1: reverse_iterator<*mut SwitchOp_Case>,
    mut __first2: reverse_iterator<*mut SwitchOp_Case>,
    __last2: reverse_iterator<*mut SwitchOp_Case>,
    mut __result: reverse_iterator<*mut SwitchOp_Case>,
    __comp: *mut __invert<*mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253>,
) {
    while __Cr_op_ne_T_T_222_178e3::<SwitchOp_Case>(__first1, __last1) {
        if __Cr_op_eq_T_T_198_12cd5::<SwitchOp_Case>(__first2, __last2) {
            __Cr___move_T_T_T_111_2db7d::<SwitchOp_Case>(__first1, __last1, __result);
            return;
        }
        if __invert::<*mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253>::call_Case_Case(
            __comp,
            *__first2.__Cr_op_deref_const_71233(),
            *__first1.__Cr_op_deref_const_71233(),
        ) {
            *__result.__Cr_op_deref_const_71233() =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<SwitchOp_Case>(__first2);
            reverse_iterator::<*mut SwitchOp_Case>::__Cr_op_inc_a5871(&raw mut __first2);
        } else {
            *__result.__Cr_op_deref_const_71233() =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<SwitchOp_Case>(__first1);
            reverse_iterator::<*mut SwitchOp_Case>::__Cr_op_inc_a5871(&raw mut __first1);
        }
        reverse_iterator::<*mut SwitchOp_Case>::__Cr_op_inc_a5871(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_b491(
    mut __first1: reverse_iterator<*mut WasmExport>,
    __last1: reverse_iterator<*mut WasmExport>,
    mut __first2: reverse_iterator<__wrap_iter<*mut WasmExport>>,
    __last2: reverse_iterator<__wrap_iter<*mut WasmExport>>,
    mut __result: reverse_iterator<__wrap_iter<*mut WasmExport>>,
    __comp: *mut __invert<*mut ModuleDecoderImpl_DecodeExportSection_Lambda>,
) {
    while __Cr_op_ne_T_T_222_178e3::<WasmExport>(__first1, __last1) {
        if __Cr_op_eq_T_T_198_c4199::<WasmExport>(__first2, __last2) {
            __Cr___move_T_T_T_111_ec8a3::<WasmExport>(__first1, __last1, __result);
            return;
        }
        if __invert::<*mut ModuleDecoderImpl_DecodeExportSection_Lambda>::call_WasmExport_WasmExport(
            __comp,
            *__first2.__Cr_op_deref_const_390b9(),
            *__first1.__Cr_op_deref_const_71233(),
        ) {
            *__result.__Cr_op_deref_const_390b9() =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_3dc09::<WasmExport>(__first2);
            reverse_iterator::<__wrap_iter<*mut WasmExport>>::__Cr_op_inc_993af(&raw mut __first2);
        } else {
            *__result.__Cr_op_deref_const_390b9() =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<WasmExport>(__first1);
            reverse_iterator::<*mut WasmExport>::__Cr_op_inc_a5871(&raw mut __first1);
        }
        reverse_iterator::<__wrap_iter<*mut WasmExport>>::__Cr_op_inc_993af(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_5aef(
    mut __first1: reverse_iterator<*mut *mut Tree>,
    __last1: reverse_iterator<*mut *mut Tree>,
    mut __first2: reverse_iterator<*mut *mut Tree>,
    __last2: reverse_iterator<*mut *mut Tree>,
    mut __result: reverse_iterator<*mut *mut Tree>,
    __comp: *mut __invert<*mut ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda>>,
) {
    while __Cr_op_ne_T_T_222_178e3::<*mut Tree>(__first1, __last1) {
        if __Cr_op_eq_T_T_198_12cd5::<*mut Tree>(__first2, __last2) {
            __Cr___move_T_T_T_111_2db7d::<*mut Tree>(__first1, __last1, __result);
            return;
        }
        if __invert::<*mut ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda>>::__Cr_call_Tree_ptr_Tree_ptr_Tree_ptr_ref_Tree_ptr_ref_58_5f671(__comp, __first2.__Cr_op_deref_const_71233(), __first1.__Cr_op_deref_const_71233()) {
            *__result.__Cr_op_deref_const_71233() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<*mut Tree>(__first2);
            reverse_iterator::<*mut *mut Tree>::__Cr_op_inc_a5871(&raw mut __first2);
        } else {
            *__result.__Cr_op_deref_const_71233() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<*mut Tree>(__first1);
            reverse_iterator::<*mut *mut Tree>::__Cr_op_inc_a5871(&raw mut __first1);
        }
        reverse_iterator::<*mut *mut Tree>::__Cr_op_inc_a5871(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_556b(
    mut __first1: reverse_iterator<*mut *mut Tree>,
    __last1: reverse_iterator<*mut *mut Tree>,
    mut __first2: reverse_iterator<*mut *mut Tree>,
    __last2: reverse_iterator<*mut *mut Tree>,
    mut __result: reverse_iterator<*mut *mut Tree>,
    __comp: *mut __invert<*mut ZoneList_Tree_ptr_StableSort_fn_Lambda>,
) {
    while __Cr_op_ne_T_T_222_178e3::<*mut Tree>(__first1, __last1) {
        if __Cr_op_eq_T_T_198_12cd5::<*mut Tree>(__first2, __last2) {
            __Cr___move_T_T_T_111_2db7d::<*mut Tree>(__first1, __last1, __result);
            return;
        }
        if __invert::<*mut ZoneList_Tree_ptr_StableSort_fn_Lambda>::__Cr_call_Tree_ptr_Tree_ptr_Tree_ptr_ref_Tree_ptr_ref_58_5161e(__comp, __first2.__Cr_op_deref_const_71233(), __first1.__Cr_op_deref_const_71233()) {
            *__result.__Cr_op_deref_const_71233() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<*mut Tree>(__first2);
            reverse_iterator::<*mut *mut Tree>::__Cr_op_inc_a5871(&raw mut __first2);
        } else {
            *__result.__Cr_op_deref_const_71233() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<*mut Tree>(__first1);
            reverse_iterator::<*mut *mut Tree>::__Cr_op_inc_a5871(&raw mut __first1);
        }
        reverse_iterator::<*mut *mut Tree>::__Cr_op_inc_a5871(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_2279(
    mut __first1: reverse_iterator<*mut pair_span_const_u8_span_const_u8>,
    __last1: reverse_iterator<*mut pair_span_const_u8_span_const_u8>,
    mut __first2: reverse_iterator<__wrap_iter<*mut pair_span_const_u8_span_const_u8>>,
    __last2: reverse_iterator<__wrap_iter<*mut pair_span_const_u8_span_const_u8>>,
    mut __result: reverse_iterator<__wrap_iter<*mut pair_span_const_u8_span_const_u8>>,
    __comp: *mut __invert<*mut FirstLessThan_span_const_u8>,
) {
    while __Cr_op_ne_T_T_222_178e3::<pair_span_const_u8_span_const_u8>(__first1, __last1) {
        if __Cr_op_eq_T_T_198_c4199::<pair_span_const_u8_span_const_u8>(__first2, __last2) {
            __Cr___move_T_T_T_111_3bad7::<__Cr_span_af3c9<u8, *const u8>, __Cr_span_af3c9<u8, *const u8>>(
                __first1, __last1, __result,
            );
            return;
        }
        if __invert::<*mut FirstLessThan_span_const_u8>::call(
            __comp,
            __first2.__Cr_op_deref_const_390b9(),
            __first1.__Cr_op_deref_const_71233(),
        ) {
            pair_span_const_u8_span_const_u8::__Cr_op_assign_T_a1b69(
                __result.__Cr_op_deref_const_390b9(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_3dc09::<pair_span_const_u8_span_const_u8>(__first2),
            );
            reverse_iterator::<__wrap_iter<*mut pair_span_const_u8_span_const_u8>>::__Cr_op_inc_993af(
                &raw mut __first2,
            );
        } else {
            pair_span_const_u8_span_const_u8::__Cr_op_assign_T_a1b69(
                __result.__Cr_op_deref_const_390b9(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<pair_span_const_u8_span_const_u8>(__first1),
            );
            reverse_iterator::<*mut pair_span_const_u8_span_const_u8>::__Cr_op_inc_a5871(&raw mut __first1);
        }
        reverse_iterator::<__wrap_iter<*mut pair_span_const_u8_span_const_u8>>::__Cr_op_inc_993af(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_2bfb(
    mut __first1: reverse_iterator<*mut pair_span_const_u8_f2cd>,
    __last1: reverse_iterator<*mut pair_span_const_u8_f2cd>,
    mut __first2: reverse_iterator<__wrap_iter<*mut pair_span_const_u8_f2cd>>,
    __last2: reverse_iterator<__wrap_iter<*mut pair_span_const_u8_f2cd>>,
    mut __result: reverse_iterator<__wrap_iter<*mut pair_span_const_u8_f2cd>>,
    __comp: *mut __invert<*mut FirstLessThan<unique_ptr_DomainDispatcher>>,
) {
    while __Cr_op_ne_T_T_222_178e3::<pair_span_const_u8_f2cd>(__first1, __last1) {
        if __Cr_op_eq_T_T_198_c4199::<pair_span_const_u8_f2cd>(__first2, __last2) {
            __move_922e(__first1, __last1, __result);
            return;
        }
        if __invert::<*mut FirstLessThan<unique_ptr_DomainDispatcher>>::call(
            __comp,
            __first2.__Cr_op_deref_const_390b9(),
            __first1.__Cr_op_deref_const_71233(),
        ) {
            pair_span_const_u8_f2cd::op_assign_pair_span_const_u8_f2cd_ref(
                __result.__Cr_op_deref_const_390b9(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_3dc09::<pair_span_const_u8_f2cd>(__first2),
            );
            reverse_iterator::<__wrap_iter<*mut pair_span_const_u8_f2cd>>::__Cr_op_inc_993af(&raw mut __first2);
        } else {
            pair_span_const_u8_f2cd::op_assign_pair_span_const_u8_f2cd_ref(
                __result.__Cr_op_deref_const_390b9(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<pair_span_const_u8_f2cd>(__first1),
            );
            reverse_iterator::<*mut pair_span_const_u8_f2cd>::__Cr_op_inc_a5871(&raw mut __first1);
        }
        reverse_iterator::<__wrap_iter<*mut pair_span_const_u8_f2cd>>::__Cr_op_inc_993af(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_c146(
    mut __first1: *mut pair_span_const_u8_span_const_u8,
    __last1: *mut pair_span_const_u8_span_const_u8,
    mut __first2: __wrap_iter<*mut pair_span_const_u8_span_const_u8>,
    __last2: __wrap_iter<*mut pair_span_const_u8_span_const_u8>,
    mut __result: __wrap_iter<*mut pair_span_const_u8_span_const_u8>,
    __comp: *mut FirstLessThan_span_const_u8,
) {
    while __first1 != __last1 {
        if __Cr_op_eq_T_T_bc68b::<pair_span_const_u8_span_const_u8>(__first2, __last2) {
            __Cr___move_T_T_T_111_576a1::<__Cr_span_af3c9<u8, *const u8>, __Cr_span_af3c9<u8, *const u8>>(
                __first1, __last1, __result,
            );
            return;
        }
        if FirstLessThan_span_const_u8::call(__comp, __first2.op_deref(), __first1) {
            pair_span_const_u8_span_const_u8::__Cr_op_assign_T_a1b69(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair_span_const_u8_span_const_u8>(__first2),
            );
            __wrap_iter::<*mut pair_span_const_u8_span_const_u8>::__Cr_op_inc_0be8d(&raw mut __first2);
        } else {
            pair_span_const_u8_span_const_u8::__Cr_op_assign_T_a1b69(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair_span_const_u8_span_const_u8>(__first1),
            );
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut pair_span_const_u8_span_const_u8>::__Cr_op_inc_0be8d(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_fdde(
    mut __first1: *mut pair_span_const_u8_f2cd,
    __last1: *mut pair_span_const_u8_f2cd,
    mut __first2: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    __last2: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    mut __result: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    __comp: *mut FirstLessThan<unique_ptr_DomainDispatcher>,
) {
    while __first1 != __last1 {
        if __Cr_op_eq_T_T_bc68b::<pair_span_const_u8_f2cd>(__first2, __last2) {
            __move_4558(__first1, __last1, __result);
            return;
        }
        if FirstLessThan::<unique_ptr_DomainDispatcher>::call(__comp, __first2.op_deref(), __first1) {
            pair_span_const_u8_f2cd::op_assign_pair_span_const_u8_f2cd_ref(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair_span_const_u8_f2cd>(__first2),
            );
            __wrap_iter::<*mut pair_span_const_u8_f2cd>::__Cr_op_inc_0be8d(&raw mut __first2);
        } else {
            pair_span_const_u8_f2cd::op_assign_pair_span_const_u8_f2cd_ref(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair_span_const_u8_f2cd>(__first1),
            );
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut pair_span_const_u8_f2cd>::__Cr_op_inc_0be8d(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __buffered_inplace_merge_eb66(
    __first: __wrap_iter<*mut CaseInfo>,
    __middle: __wrap_iter<*mut CaseInfo>,
    __last: __wrap_iter<*mut CaseInfo>,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
    __len1: isize,
    __len2: isize,
    __buff: *mut CaseInfo,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(<__Cr_unique_ptr_b539b<CaseInfo, *mut __destruct_n>>::new_T___destruct_n_ref_170(
        __buff, &raw mut d,
    ));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !__Cr_op_eq_T_T_bc68b::<CaseInfo>(i, __middle) {
            __Cr___construct_at_T_T_43_58845::<CaseInfo>(
                p,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<CaseInfo>(i),
            );
            __wrap_iter::<*mut CaseInfo>::__Cr_op_inc_0be8d(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge_e753(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while !__Cr_op_eq_T_T_bc68b::<CaseInfo>(i_2, __last) {
            __Cr___construct_at_T_T_43_58845::<CaseInfo>(
                p_2,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<CaseInfo>(i_2),
            );
            __wrap_iter::<*mut CaseInfo>::__Cr_op_inc_0be8d(&raw mut i_2);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_bc48(
            reverse_iterator::<*mut CaseInfo>::new(p_2),
            reverse_iterator::<*mut CaseInfo>::new(__buff),
            reverse_iterator::<__wrap_iter<*mut CaseInfo>>::new(__middle),
            reverse_iterator::<__wrap_iter<*mut CaseInfo>>::new(__first),
            reverse_iterator::<__wrap_iter<*mut CaseInfo>>::new(__last),
            &mut __invert::<*mut SwitchInfo_CasesSortedByValue_Lambda>::new(__comp),
        );
    }
}

pub unsafe fn __buffered_inplace_merge_9669(
    __first: *mut SwitchOp_Case,
    __middle: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
    __comp: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253,
    __len1: isize,
    __len2: isize,
    __buff: *mut SwitchOp_Case,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(<__Cr_unique_ptr_b539b<SwitchOp_Case, *mut __destruct_n>>::new_T___destruct_n_ref_170(
        __buff, &raw mut d,
    ));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while i != __middle {
            __Cr___construct_at_T_T_43_58845::<SwitchOp_Case>(
                p,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SwitchOp_Case>(i),
            );
            i = i.add(1);
            p = p.add(1);
        }
        __half_inplace_merge_6049(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while i_2 != __last {
            __Cr___construct_at_T_T_43_58845::<SwitchOp_Case>(
                p_2,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SwitchOp_Case>(i_2),
            );
            i_2 = i_2.add(1);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_1978(
            reverse_iterator::<*mut SwitchOp_Case>::new(p_2),
            reverse_iterator::<*mut SwitchOp_Case>::new(__buff),
            reverse_iterator::<*mut SwitchOp_Case>::new(__middle),
            reverse_iterator::<*mut SwitchOp_Case>::new(__first),
            reverse_iterator::<*mut SwitchOp_Case>::new(__last),
            &mut __invert::<*mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253>::new(__comp),
        );
    }
}

pub unsafe fn __buffered_inplace_merge_5793(
    __first: __wrap_iter<*mut WasmExport>,
    __middle: __wrap_iter<*mut WasmExport>,
    __last: __wrap_iter<*mut WasmExport>,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
    __len1: isize,
    __len2: isize,
    __buff: *mut WasmExport,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(<__Cr_unique_ptr_b539b<WasmExport, *mut __destruct_n>>::new_T___destruct_n_ref_170(
        __buff, &raw mut d,
    ));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !__Cr_op_eq_T_T_bc68b::<WasmExport>(i, __middle) {
            __Cr___construct_at_T_T_43_58845::<WasmExport>(
                p,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<WasmExport>(i),
            );
            __wrap_iter::<*mut WasmExport>::__Cr_op_inc_0be8d(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge_41e1(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while !__Cr_op_eq_T_T_bc68b::<WasmExport>(i_2, __last) {
            __Cr___construct_at_T_T_43_58845::<WasmExport>(
                p_2,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<WasmExport>(i_2),
            );
            __wrap_iter::<*mut WasmExport>::__Cr_op_inc_0be8d(&raw mut i_2);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_b491(
            reverse_iterator::<*mut WasmExport>::new(p_2),
            reverse_iterator::<*mut WasmExport>::new(__buff),
            reverse_iterator::<__wrap_iter<*mut WasmExport>>::new(__middle),
            reverse_iterator::<__wrap_iter<*mut WasmExport>>::new(__first),
            reverse_iterator::<__wrap_iter<*mut WasmExport>>::new(__last),
            &mut __invert::<*mut ModuleDecoderImpl_DecodeExportSection_Lambda>::new(__comp),
        );
    }
}

pub unsafe fn __buffered_inplace_merge_f954(
    __first: *mut *mut Tree,
    __middle: *mut *mut Tree,
    __last: *mut *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_fn_Lambda,
    __len1: isize,
    __len2: isize,
    __buff: *mut *mut Tree,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(<__Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n>>::new_T___destruct_n_ref_170(
        __buff, &raw mut d,
    ));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while i != __middle {
            __Cr___construct_at_T_T_43_58845::<*mut Tree>(
                p,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(i),
            );
            i = i.add(1);
            p = p.add(1);
        }
        __half_inplace_merge_5bb6(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while i_2 != __last {
            __Cr___construct_at_T_T_43_58845::<*mut Tree>(
                p_2,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(i_2),
            );
            i_2 = i_2.add(1);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_556b(
            reverse_iterator::<*mut *mut Tree>::new(p_2),
            reverse_iterator::<*mut *mut Tree>::new(__buff),
            reverse_iterator::<*mut *mut Tree>::new(__middle),
            reverse_iterator::<*mut *mut Tree>::new(__first),
            reverse_iterator::<*mut *mut Tree>::new(__last),
            &mut __invert::<*mut ZoneList_Tree_ptr_StableSort_fn_Lambda>::new(__comp),
        );
    }
}

pub unsafe fn __buffered_inplace_merge_4e76(
    __first: *mut *mut Tree,
    __middle: *mut *mut Tree,
    __last: *mut *mut Tree,
    __comp: *mut ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda>,
    __len1: isize,
    __len2: isize,
    __buff: *mut *mut Tree,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(<__Cr_unique_ptr_b539b<*mut Tree, *mut __destruct_n>>::new_T___destruct_n_ref_170(
        __buff, &raw mut d,
    ));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while i != __middle {
            __Cr___construct_at_T_T_43_58845::<*mut Tree>(
                p,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(i),
            );
            i = i.add(1);
            p = p.add(1);
        }
        __half_inplace_merge_d880(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while i_2 != __last {
            __Cr___construct_at_T_T_43_58845::<*mut Tree>(
                p_2,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Tree>(i_2),
            );
            i_2 = i_2.add(1);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_5aef(
            reverse_iterator::<*mut *mut Tree>::new(p_2),
            reverse_iterator::<*mut *mut Tree>::new(__buff),
            reverse_iterator::<*mut *mut Tree>::new(__middle),
            reverse_iterator::<*mut *mut Tree>::new(__first),
            reverse_iterator::<*mut *mut Tree>::new(__last),
            &mut __invert::<*mut ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda>>::new(__comp),
        );
    }
}

pub unsafe fn __buffered_inplace_merge_3d0e(
    __first: __wrap_iter<*mut pair_span_const_u8_span_const_u8>,
    __middle: __wrap_iter<*mut pair_span_const_u8_span_const_u8>,
    __last: __wrap_iter<*mut pair_span_const_u8_span_const_u8>,
    __comp: *mut FirstLessThan_span_const_u8,
    __len1: isize,
    __len2: isize,
    __buff: *mut pair_span_const_u8_span_const_u8,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(
        <__Cr_unique_ptr_b539b<pair_span_const_u8_span_const_u8, *mut __destruct_n>>::new_T___destruct_n_ref_170(
            __buff, &raw mut d,
        ),
    );
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !__Cr_op_eq_T_T_bc68b::<pair_span_const_u8_span_const_u8>(i, __middle) {
            __Cr___construct_at_T_T_43_03aab::<pair_span_const_u8_span_const_u8>(
                p,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair_span_const_u8_span_const_u8>(i),
            );
            __wrap_iter::<*mut pair_span_const_u8_span_const_u8>::__Cr_op_inc_0be8d(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge_c146(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while !__Cr_op_eq_T_T_bc68b::<pair_span_const_u8_span_const_u8>(i_2, __last) {
            __Cr___construct_at_T_T_43_03aab::<pair_span_const_u8_span_const_u8>(
                p_2,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair_span_const_u8_span_const_u8>(i_2),
            );
            __wrap_iter::<*mut pair_span_const_u8_span_const_u8>::__Cr_op_inc_0be8d(&raw mut i_2);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_2279(
            reverse_iterator::<*mut pair_span_const_u8_span_const_u8>::new(p_2),
            reverse_iterator::<*mut pair_span_const_u8_span_const_u8>::new(__buff),
            reverse_iterator::<__wrap_iter<*mut pair_span_const_u8_span_const_u8>>::new(__middle),
            reverse_iterator::<__wrap_iter<*mut pair_span_const_u8_span_const_u8>>::new(__first),
            reverse_iterator::<__wrap_iter<*mut pair_span_const_u8_span_const_u8>>::new(__last),
            &mut __invert::<*mut FirstLessThan_span_const_u8>::new(__comp),
        );
    }
}

pub unsafe fn __buffered_inplace_merge_15f1(
    __first: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    __middle: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    __last: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    __comp: *mut FirstLessThan<unique_ptr_DomainDispatcher>,
    __len1: isize,
    __len2: isize,
    __buff: *mut pair_span_const_u8_f2cd,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 =
        rt::scoped(<__Cr_unique_ptr_b539b<pair_span_const_u8_f2cd, *mut __destruct_n>>::new_T___destruct_n_ref_170(
            __buff, &raw mut d,
        ));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !__Cr_op_eq_T_T_bc68b::<pair_span_const_u8_f2cd>(i, __middle) {
            __Cr___construct_at_T_T_43_a0aa7::<__Cr_span_af3c9<u8, *const u8>, DomainDispatcher>(
                p,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair_span_const_u8_f2cd>(i),
            );
            __destruct_n::__incr_fbf8(&raw mut d);
            __wrap_iter::<*mut pair_span_const_u8_f2cd>::__Cr_op_inc_0be8d(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge_fdde(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while !__Cr_op_eq_T_T_bc68b::<pair_span_const_u8_f2cd>(i_2, __last) {
            __Cr___construct_at_T_T_43_a0aa7::<__Cr_span_af3c9<u8, *const u8>, DomainDispatcher>(
                p_2,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair_span_const_u8_f2cd>(i_2),
            );
            __destruct_n::__incr_fbf8(&raw mut d);
            __wrap_iter::<*mut pair_span_const_u8_f2cd>::__Cr_op_inc_0be8d(&raw mut i_2);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_2bfb(
            reverse_iterator::<*mut pair_span_const_u8_f2cd>::new(p_2),
            reverse_iterator::<*mut pair_span_const_u8_f2cd>::new(__buff),
            reverse_iterator::<__wrap_iter<*mut pair_span_const_u8_f2cd>>::new(__middle),
            reverse_iterator::<__wrap_iter<*mut pair_span_const_u8_f2cd>>::new(__first),
            reverse_iterator::<__wrap_iter<*mut pair_span_const_u8_f2cd>>::new(__last),
            &mut __invert::<*mut FirstLessThan<unique_ptr_DomainDispatcher>>::new(__comp),
        );
    }
}

pub unsafe fn __inplace_merge_d984(
    mut __first: __wrap_iter<*mut CaseInfo>,
    mut __middle: __wrap_iter<*mut CaseInfo>,
    mut __last: __wrap_iter<*mut CaseInfo>,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut CaseInfo,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_eb66(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if SwitchInfo_CasesSortedByValue_Lambda::call(__comp, *__middle.op_deref(), *__first.op_deref()) {
                break;
            }
            __wrap_iter::<*mut CaseInfo>::__Cr_op_inc_0be8d(&raw mut __first);
            __len1 = __len1.wrapping_sub(1);
        }
        // __first < __middle < __last
        // *__first > *__middle
        // partition [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last) such that
        //     all elements in:
        //         [__first, __m1)  <= [__middle, __m2)
        //         [__middle, __m2) <  [__m1, __middle)
        //         [__m1, __middle) <= [__m2, __last)
        //     and __m1 or __m2 is in the middle of its range
        // binary search smaller range
        let mut m1: __wrap_iter<*mut CaseInfo>; // "median" of [__first, __middle)
        let mut m2: __wrap_iter<*mut CaseInfo>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<CaseInfo>(&raw mut m2, len21);
            m1 = __upper_bound_2d4c(__first, __middle, m2.op_deref(), __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<CaseInfo>(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<CaseInfo>(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<CaseInfo>(&raw mut m1, len11);
            m2 = lower_bound_a063(__middle, __last, m1.op_deref(), *__comp);
            len21 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<CaseInfo>(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __Cr___rotate_T_T_T_163_fd285::<CaseInfo>(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_d984(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_d984(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

pub unsafe fn __inplace_merge_46db(
    mut __first: *mut SwitchOp_Case,
    mut __middle: *mut SwitchOp_Case,
    mut __last: *mut SwitchOp_Case,
    __comp: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut SwitchOp_Case,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_9669(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253::call(__comp, *__middle, *__first) {
                break;
            }
            __first = __first.add(1);
            __len1 = __len1.wrapping_sub(1);
        }
        // __first < __middle < __last
        // *__first > *__middle
        // partition [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last) such that
        //     all elements in:
        //         [__first, __m1)  <= [__middle, __m2)
        //         [__middle, __m2) <  [__m1, __middle)
        //         [__m1, __middle) <= [__m2, __last)
        //     and __m1 or __m2 is in the middle of its range
        // binary search smaller range
        let mut m1: *mut SwitchOp_Case; // "median" of [__first, __middle)
        let mut m2: *mut SwitchOp_Case; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<SwitchOp_Case>(&raw mut m2, len21);
            m1 = __upper_bound_09d3(__first, __middle, m2, __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<SwitchOp_Case>(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<SwitchOp_Case>(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<SwitchOp_Case>(&raw mut m1, len11);
            m2 = lower_bound_Case_ptr_Case_Lambda(__middle, __last, m1, *__comp);
            len21 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<SwitchOp_Case>(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __Cr___rotate_T_T_T_163_44db5::<SwitchOp_Case>(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_46db(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_46db(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

pub unsafe fn __inplace_merge_1658(
    mut __first: __wrap_iter<*mut WasmExport>,
    mut __middle: __wrap_iter<*mut WasmExport>,
    mut __last: __wrap_iter<*mut WasmExport>,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut WasmExport,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_5793(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if ModuleDecoderImpl_DecodeExportSection_Lambda::call(__comp, *__middle.op_deref(), *__first.op_deref()) {
                break;
            }
            __wrap_iter::<*mut WasmExport>::__Cr_op_inc_0be8d(&raw mut __first);
            __len1 = __len1.wrapping_sub(1);
        }
        // __first < __middle < __last
        // *__first > *__middle
        // partition [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last) such that
        //     all elements in:
        //         [__first, __m1)  <= [__middle, __m2)
        //         [__middle, __m2) <  [__m1, __middle)
        //         [__m1, __middle) <= [__m2, __last)
        //     and __m1 or __m2 is in the middle of its range
        // binary search smaller range
        let mut m1: __wrap_iter<*mut WasmExport>; // "median" of [__first, __middle)
        let mut m2: __wrap_iter<*mut WasmExport>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<WasmExport>(&raw mut m2, len21);
            m1 = __upper_bound_914c(__first, __middle, m2.op_deref(), __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<WasmExport>(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<WasmExport>(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<WasmExport>(&raw mut m1, len11);
            m2 = lower_bound_f60b(__middle, __last, m1.op_deref(), *__comp);
            len21 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<WasmExport>(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __Cr___rotate_T_T_T_163_fd285::<WasmExport>(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_1658(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_1658(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

pub unsafe fn __inplace_merge_8b7e(
    mut __first: *mut *mut Tree,
    mut __middle: *mut *mut Tree,
    mut __last: *mut *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_fn_Lambda,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut *mut Tree,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_f954(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if ZoneList_Tree_ptr_StableSort_fn_Lambda::internal_call_Tree_ptr_ref_Tree_ptr_ref_const_e9733(
                __comp, __middle, __first,
            ) {
                break;
            }
            __first = __first.add(1);
            __len1 = __len1.wrapping_sub(1);
        }
        // __first < __middle < __last
        // *__first > *__middle
        // partition [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last) such that
        //     all elements in:
        //         [__first, __m1)  <= [__middle, __m2)
        //         [__middle, __m2) <  [__m1, __middle)
        //         [__m1, __middle) <= [__m2, __last)
        //     and __m1 or __m2 is in the middle of its range
        // binary search smaller range
        let mut m1: *mut *mut Tree; // "median" of [__first, __middle)
        let mut m2: *mut *mut Tree; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<*mut Tree>(&raw mut m2, len21);
            m1 = __upper_bound_5517(__first, __middle, m2, __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<*mut Tree>(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*mut Tree>(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<*mut Tree>(&raw mut m1, len11);
            m2 = __Cr_lower_bound_Tree_ptr_ptr_Tree_ptr_Lambda_Tree_ptr_ptr_Tree_ptr_ptr_Tree_ptr_ref_Lambda_9_dba57(
                __middle, __last, m1, *__comp,
            );
            len21 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<*mut Tree>(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __Cr___rotate_T_T_T_163_44db5::<*mut Tree>(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_8b7e(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_8b7e(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

pub unsafe fn __inplace_merge_74d3(
    mut __first: *mut *mut Tree,
    mut __middle: *mut *mut Tree,
    mut __last: *mut *mut Tree,
    __comp: *mut ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda>,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut *mut Tree,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_4e76(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if ZoneList_StableSort_Lambda::<Disjunction_SortConsecutiveAtoms_Lambda>::internal_call_Tree_ptr_ref_Tree_ptr_ref_const_fe2c5(__comp, __middle, __first) {
                break;
            }
            __first = __first.add(1);
            __len1 = __len1.wrapping_sub(1);
        }
        // __first < __middle < __last
        // *__first > *__middle
        // partition [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last) such that
        //     all elements in:
        //         [__first, __m1)  <= [__middle, __m2)
        //         [__middle, __m2) <  [__m1, __middle)
        //         [__m1, __middle) <= [__m2, __last)
        //     and __m1 or __m2 is in the middle of its range
        // binary search smaller range
        let mut m1: *mut *mut Tree; // "median" of [__first, __middle)
        let mut m2: *mut *mut Tree; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<*mut Tree>(&raw mut m2, len21);
            m1 = __upper_bound_f379(__first, __middle, m2, __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<*mut Tree>(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*mut Tree>(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<*mut Tree>(&raw mut m1, len11);
            m2 = __Cr_lower_bound_Tree_ptr_ptr_Tree_ptr_Lambda_Tree_ptr_ptr_Tree_ptr_ptr_Tree_ptr_ref_Lambda_9_45f79(
                __middle, __last, m1, *__comp,
            );
            len21 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<*mut Tree>(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __Cr___rotate_T_T_T_163_44db5::<*mut Tree>(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_74d3(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_74d3(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

pub unsafe fn __inplace_merge_39eb(
    mut __first: __wrap_iter<*mut pair_span_const_u8_span_const_u8>,
    mut __middle: __wrap_iter<*mut pair_span_const_u8_span_const_u8>,
    mut __last: __wrap_iter<*mut pair_span_const_u8_span_const_u8>,
    __comp: *mut FirstLessThan_span_const_u8,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut pair_span_const_u8_span_const_u8,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_3d0e(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if FirstLessThan_span_const_u8::call(__comp, __middle.op_deref(), __first.op_deref()) {
                break;
            }
            __wrap_iter::<*mut pair_span_const_u8_span_const_u8>::__Cr_op_inc_0be8d(&raw mut __first);
            __len1 = __len1.wrapping_sub(1);
        }
        // __first < __middle < __last
        // *__first > *__middle
        // partition [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last) such that
        //     all elements in:
        //         [__first, __m1)  <= [__middle, __m2)
        //         [__middle, __m2) <  [__m1, __middle)
        //         [__m1, __middle) <= [__m2, __last)
        //     and __m1 or __m2 is in the middle of its range
        // binary search smaller range
        let mut m1: __wrap_iter<*mut pair_span_const_u8_span_const_u8>; // "median" of [__first, __middle)
        let mut m2: __wrap_iter<*mut pair_span_const_u8_span_const_u8>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<pair_span_const_u8_span_const_u8>(
                &raw mut m2,
                len21,
            );
            m1 = __upper_bound::<__Cr_span_af3c9<u8, *const u8>>(
                __first,
                __middle,
                m2.op_deref(),
                __comp,
                &mut rt::zeroed!(__identity),
            );
            len11 =
                _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair_span_const_u8_span_const_u8>(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_6094b::<
                    __Cr_span_af3c9<u8, *const u8>,
                    __Cr_span_af3c9<u8, *const u8>,
                >(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<pair_span_const_u8_span_const_u8>(
                &raw mut m1,
                len11,
            );
            m2 = lower_bound_T::<__Cr_span_af3c9<u8, *const u8>>(__middle, __last, m1.op_deref(), *__comp);
            len21 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair_span_const_u8_span_const_u8>(
                __middle, m2,
            );
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __Cr___rotate_T_T_T_163_aa3f1::<__Cr_span_af3c9<u8, *const u8>, __Cr_span_af3c9<u8, *const u8>>(
            m1, __middle, m2,
        )
        .first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_39eb(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_39eb(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

pub unsafe fn __inplace_merge_9bec(
    mut __first: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    mut __middle: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    mut __last: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    __comp: *mut FirstLessThan<unique_ptr_DomainDispatcher>,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut pair_span_const_u8_f2cd,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_15f1(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if FirstLessThan::<unique_ptr_DomainDispatcher>::call(__comp, __middle.op_deref(), __first.op_deref()) {
                break;
            }
            __wrap_iter::<*mut pair_span_const_u8_f2cd>::__Cr_op_inc_0be8d(&raw mut __first);
            __len1 = __len1.wrapping_sub(1);
        }
        // __first < __middle < __last
        // *__first > *__middle
        // partition [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last) such that
        //     all elements in:
        //         [__first, __m1)  <= [__middle, __m2)
        //         [__middle, __m2) <  [__m1, __middle)
        //         [__m1, __middle) <= [__m2, __last)
        //     and __m1 or __m2 is in the middle of its range
        // binary search smaller range
        let mut m1: __wrap_iter<*mut pair_span_const_u8_f2cd>; // "median" of [__first, __middle)
        let mut m2: __wrap_iter<*mut pair_span_const_u8_f2cd>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<pair_span_const_u8_f2cd>(&raw mut m2, len21);
            m1 = __upper_bound::<unique_ptr_DomainDispatcher>(
                __first,
                __middle,
                m2.op_deref(),
                __comp,
                &mut rt::zeroed!(__identity),
            );
            len11 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair_span_const_u8_f2cd>(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::iter_swap_c381(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<pair_span_const_u8_f2cd>(&raw mut m1, len11);
            m2 = lower_bound_T::<unique_ptr_DomainDispatcher>(__middle, __last, m1.op_deref(), *__comp);
            len21 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair_span_const_u8_f2cd>(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_bbe3(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_9bec(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_9bec(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

pub unsafe fn __inplace_merge_f6f0(
    __first: __wrap_iter<*mut pair_span_const_u8_span_const_u8>,
    __middle: __wrap_iter<*mut pair_span_const_u8_span_const_u8>,
    __last: __wrap_iter<*mut pair_span_const_u8_span_const_u8>,
    __comp: *mut FirstLessThan_span_const_u8,
) {
    let len1 =
        _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair_span_const_u8_span_const_u8>(__first, __middle);
    let len2 =
        _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair_span_const_u8_span_const_u8>(__middle, __last);
    let buf_size = len1.min(len2);
    let mut unique_buf = __allocate_unique_temporary_buffer::<pair_span_const_u8_span_const_u8>(buf_size);
    let _unique_buf = rt::guard(&raw mut unique_buf);
    __inplace_merge_39eb(
        __first,
        __middle,
        __last,
        __comp,
        len1,
        len2,
        unique_buf.__Cr_get_const_f88af(),
        (*unique_ptr_7d83::get_deleter(&raw mut unique_buf)).__count_,
    );
}

pub unsafe fn __inplace_merge_a45d(
    __first: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    __middle: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    __last: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    __comp: *mut FirstLessThan<unique_ptr_DomainDispatcher>,
) {
    let len1 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair_span_const_u8_f2cd>(__first, __middle);
    let len2 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair_span_const_u8_f2cd>(__middle, __last);
    let buf_size = len1.min(len2);
    let mut unique_buf = __allocate_unique_temporary_buffer::<pair_span_const_u8_f2cd>(buf_size);
    let _unique_buf = rt::guard(&raw mut unique_buf);
    __inplace_merge_9bec(
        __first,
        __middle,
        __last,
        __comp,
        len1,
        len2,
        unique_buf.__Cr_get_const_f88af(),
        (*unique_ptr_ccbe::get_deleter(&raw mut unique_buf)).__count_,
    );
}

#[inline]
pub unsafe fn inplace_merge_a3f6(
    __first: __wrap_iter<*mut pair_span_const_u8_span_const_u8>,
    __middle: __wrap_iter<*mut pair_span_const_u8_span_const_u8>,
    __last: __wrap_iter<*mut pair_span_const_u8_span_const_u8>,
    mut __comp: FirstLessThan_span_const_u8,
) {
    __inplace_merge_f6f0(__first, __middle, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn inplace_merge_98aa(
    __first: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    __middle: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    __last: __wrap_iter<*mut pair_span_const_u8_f2cd>,
    mut __comp: FirstLessThan<unique_ptr_DomainDispatcher>,
) {
    __inplace_merge_a45d(__first, __middle, __last, &raw mut __comp);
}
