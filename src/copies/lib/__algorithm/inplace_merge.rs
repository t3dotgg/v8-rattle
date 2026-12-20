//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/inplace_merge.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::src::compiler::backend::instruction_selector_impl::{CaseInfo, SwitchInfo_CasesSortedByValue_Lambda};
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::copies::lib::__algorithm::lower_bound::{
    __Cr_lower_bound_Tree_ptr_ptr_Tree_ptr_Lambda_Tree_ptr_ptr_Tree_ptr_ptr_Tree_ptr_ref_Lambda_9_45f79,
    __Cr_lower_bound_Tree_ptr_ptr_Tree_ptr_Lambda_Tree_ptr_ptr_Tree_ptr_ptr_Tree_ptr_ref_Lambda_9_dba57,
    lower_bound_059a, lower_bound_4795, lower_bound_6734, lower_bound_75dd, lower_bound_Case_ptr_Case_Lambda,
    lower_bound_a063, lower_bound_b075, lower_bound_b178, lower_bound_d36b, lower_bound_dd96, lower_bound_f60b,
};
use crate::src::copies::lib::__algorithm::move_::{
    __move_085f, __move_2b92, __move_4558, __move_7e74, __move_8738, __move_922e, __move_c215, __move_c566,
    __move_c7f4, __move_d68d, __move_d78a, __move_ddbb, __move_f252, __move_f7c4,
};
use crate::src::copies::lib::__algorithm::rotate::{
    __rotate_441d, __rotate_460b, __rotate_5703, __rotate_7976, __rotate_bbe3, __rotate_c43a, __rotate_f7f3,
};
use crate::src::copies::lib::__algorithm::upper_bound::{
    __upper_bound_09d3, __upper_bound_2d4c, __upper_bound_4e6c, __upper_bound_5517, __upper_bound_554c,
    __upper_bound_7586, __upper_bound_7d47, __upper_bound_914c, __upper_bound_b941, __upper_bound_c501,
    __upper_bound_d811, __upper_bound_f379, __upper_bound_fea3,
};
use crate::src::copies::lib::__iterator::reverse_iterator::{
    op_eq_4988, op_eq_4d1e, op_eq_579b, op_eq_5fd2, op_eq_959d, op_eq_Case_ptr_Case_ptr,
    op_eq_Tree_ptr_ptr_Tree_ptr_ptr, op_ne_4cbc, op_ne_7ef1, op_ne_91af, op_ne_CaseInfo_ptr_CaseInfo_ptr,
    op_ne_Case_ptr_Case_ptr, op_ne_Tree_ptr_ptr_Tree_ptr_ptr, op_ne_WasmExport_ptr_WasmExport_ptr,
    reverse_iterator_1bb5, reverse_iterator_542c, reverse_iterator_CaseInfo_ptr, reverse_iterator_Case_ptr,
    reverse_iterator_Tree_ptr_ptr, reverse_iterator_WasmExport_ptr, reverse_iterator___wrap_iter_CaseInfo_ptr,
    reverse_iterator___wrap_iter_WasmExport_ptr, reverse_iterator_ca97, reverse_iterator_f23d,
    reverse_iterator_pair_i32_Node_ptr_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_0d59, __wrap_iter_CaseInfo_ptr, __wrap_iter_WasmExport_ptr, __wrap_iter_ed40,
    op_eq___wrap_iter_0d59_ref, op_eq___wrap_iter_CaseInfo_ptr_ref, op_eq___wrap_iter_WasmExport_ptr_ref,
    op_eq___wrap_iter_ed40_ref,
};
use crate::src::copies::lib::__memory::construct_at::{
    __construct_at_2bfb, __construct_at_52ee, __construct_at_80e2, __construct_at_CaseInfo_CaseInfo_CaseInfo_ptr,
    __construct_at_Case_Case_Case_ptr, __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr, __construct_at_WasmExport_8c54,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_3e17, unique_ptr_6111, unique_ptr_7d83, unique_ptr_CaseInfo___destruct_n_ref,
    unique_ptr_Case___destruct_n_ref, unique_ptr_Tree_ptr___destruct_n_ref, unique_ptr_WasmExport___destruct_n_ref,
    unique_ptr_ccbe, unique_ptr_cee4,
};
use crate::src::copies::lib::__memory::unique_temporary_buffer::{
    __allocate_unique_temporary_buffer_602d, __allocate_unique_temporary_buffer_pair_span_const_u8_span_const_u8,
};
use crate::src::copies::lib::__utility::pair::{
    pair_i32_Node_ptr, pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8,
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
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    FirstLessThan_span_const_u8, FirstLessThan_unique_ptr_DomainDispatcher,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___invert_Lambda_ref_9dabe {
    pub __p_: *mut SwitchInfo_CasesSortedByValue_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___invert_Lambda_ref_ef018 {
    pub __p_: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___invert_Lambda_ref_00ad4 {
    pub __p_: *mut MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___invert_Lambda_ref_4fd65 {
    pub __p_: *mut MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___invert_Lambda_ref_8452e {
    pub __p_: *mut MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___invert_Lambda_ref_426e9 {
    pub __p_: *mut MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___invert_Lambda_ref_d7812 {
    pub __p_: *mut MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___invert_Lambda_ref_96f0c {
    pub __p_: *mut MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___invert_Lambda_ref_bf93c {
    pub __p_: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___invert_Lambda_ref_a84cc {
    pub __p_: *mut ZoneList_Tree_ptr_StableSort_fn_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___invert_Lambda_ref_df122 {
    pub __p_: *mut ZoneList_Tree_ptr_StableSort_Lambda_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invert_FirstLessThan_span_const_u8_ref {
    pub __p_: *mut FirstLessThan_span_const_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invert_28a4 {
    pub __p_: *mut FirstLessThan_unique_ptr_DomainDispatcher,
}

impl __Cr___invert_Lambda_ref_9dabe {
    #[inline]
    pub unsafe fn new(__p: *mut SwitchInfo_CasesSortedByValue_Lambda) -> Self { Self { __p_: __p } }
}

impl __Cr___invert_Lambda_ref_ef018 {
    #[inline]
    pub unsafe fn new(__p: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253) -> Self {
        Self { __p_: __p }
    }
}

impl __Cr___invert_Lambda_ref_00ad4 {
    #[inline]
    pub unsafe fn new(__p: *mut MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda) -> Self {
        Self { __p_: __p }
    }
}

impl __Cr___invert_Lambda_ref_4fd65 {
    #[inline]
    pub unsafe fn new(__p: *mut MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda) -> Self {
        Self { __p_: __p }
    }
}

impl __Cr___invert_Lambda_ref_8452e {
    #[inline]
    pub unsafe fn new(__p: *mut MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda) -> Self {
        Self { __p_: __p }
    }
}

impl __Cr___invert_Lambda_ref_426e9 {
    #[inline]
    pub unsafe fn new(__p: *mut MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda) -> Self {
        Self { __p_: __p }
    }
}

impl __Cr___invert_Lambda_ref_d7812 {
    #[inline]
    pub unsafe fn new(__p: *mut MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda) -> Self {
        Self { __p_: __p }
    }
}

impl __Cr___invert_Lambda_ref_96f0c {
    #[inline]
    pub unsafe fn new(__p: *mut MaglevReducer_a3e4_FlushNodesToBlock_Lambda) -> Self { Self { __p_: __p } }
}

impl __Cr___invert_Lambda_ref_bf93c {
    #[inline]
    pub unsafe fn new(__p: *mut ModuleDecoderImpl_DecodeExportSection_Lambda) -> Self { Self { __p_: __p } }
}

impl __Cr___invert_Lambda_ref_a84cc {
    #[inline]
    pub unsafe fn new(__p: *mut ZoneList_Tree_ptr_StableSort_fn_Lambda) -> Self { Self { __p_: __p } }
}

impl __Cr___invert_Lambda_ref_df122 {
    #[inline]
    pub unsafe fn new(__p: *mut ZoneList_Tree_ptr_StableSort_Lambda_Lambda) -> Self { Self { __p_: __p } }
}

impl __invert_FirstLessThan_span_const_u8_ref {
    #[inline]
    pub unsafe fn new(__p: *mut FirstLessThan_span_const_u8) -> Self { Self { __p_: __p } }
}

impl __invert_28a4 {
    #[inline]
    pub unsafe fn new(__p: *mut FirstLessThan_unique_ptr_DomainDispatcher) -> Self { Self { __p_: __p } }
}

impl __Cr___invert_Lambda_ref_9dabe {
    #[inline]
    pub unsafe fn call_CaseInfo_CaseInfo(this: *mut Self, __x: CaseInfo, __y: CaseInfo) -> bool {
        SwitchInfo_CasesSortedByValue_Lambda::call((*this).__p_, __y, __x)
    }
}

impl __Cr___invert_Lambda_ref_ef018 {
    #[inline]
    pub unsafe fn call_Case_Case(this: *mut Self, __x: SwitchOp_Case, __y: SwitchOp_Case) -> bool {
        IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253::call((*this).__p_, __y, __x)
    }
}

impl __Cr___invert_Lambda_ref_8452e {
    #[inline]
    pub unsafe fn call_3853(this: *mut Self, __x: pair_i32_Node_ptr, __y: pair_i32_Node_ptr) -> bool {
        MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda::call_1723((*this).__p_, __y, __x)
    }
}

impl __Cr___invert_Lambda_ref_d7812 {
    #[inline]
    pub unsafe fn call_bae6(this: *mut Self, __x: pair_i32_Node_ptr, __y: pair_i32_Node_ptr) -> bool {
        MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda::call_035b((*this).__p_, __y, __x)
    }
}

impl __Cr___invert_Lambda_ref_4fd65 {
    #[inline]
    pub unsafe fn call_ff07(this: *mut Self, __x: pair_i32_Node_ptr, __y: pair_i32_Node_ptr) -> bool {
        MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda::call_95a2((*this).__p_, __y, __x)
    }
}

impl __Cr___invert_Lambda_ref_426e9 {
    #[inline]
    pub unsafe fn call_8e32(this: *mut Self, __x: pair_i32_Node_ptr, __y: pair_i32_Node_ptr) -> bool {
        MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda::call_93e4((*this).__p_, __y, __x)
    }
}

impl __Cr___invert_Lambda_ref_00ad4 {
    #[inline]
    pub unsafe fn call_8b27(this: *mut Self, __x: pair_i32_Node_ptr, __y: pair_i32_Node_ptr) -> bool {
        MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda::call_d5af((*this).__p_, __y, __x)
    }
}

impl __Cr___invert_Lambda_ref_96f0c {
    #[inline]
    pub unsafe fn call_1475(this: *mut Self, __x: pair_i32_Node_ptr, __y: pair_i32_Node_ptr) -> bool {
        MaglevReducer_a3e4_FlushNodesToBlock_Lambda::call_1218((*this).__p_, __y, __x)
    }
}

impl __Cr___invert_Lambda_ref_bf93c {
    #[inline]
    pub unsafe fn call_WasmExport_WasmExport(this: *mut Self, __x: WasmExport, __y: WasmExport) -> bool {
        ModuleDecoderImpl_DecodeExportSection_Lambda::call((*this).__p_, __y, __x)
    }
}

impl __Cr___invert_Lambda_ref_df122 {
    #[inline]
    pub unsafe fn call_Tree_ptr_Tree_ptr(this: *mut Self, __x: *const *mut Tree, __y: *const *mut Tree) -> bool {
        ZoneList_Tree_ptr_StableSort_Lambda_Lambda::call((*this).__p_, __y, __x)
    }
}

impl __Cr___invert_Lambda_ref_a84cc {
    #[inline]
    pub unsafe fn call_Tree_ptr_Tree_ptr(this: *mut Self, __x: *const *mut Tree, __y: *const *mut Tree) -> bool {
        ZoneList_Tree_ptr_StableSort_fn_Lambda::call((*this).__p_, __y, __x)
    }
}

impl __invert_FirstLessThan_span_const_u8_ref {
    #[inline]
    pub unsafe fn call_2b8e(
        this: *mut Self,
        __x: *const pair_span_const_u8_span_const_u8,
        __y: *const pair_span_const_u8_span_const_u8,
    ) -> bool {
        FirstLessThan_span_const_u8::call((*this).__p_, __y, __x)
    }
}

impl __invert_28a4 {
    #[inline]
    pub unsafe fn call_c642(
        this: *mut Self,
        __x: *const pair_span_const_u8_f2cd,
        __y: *const pair_span_const_u8_f2cd,
    ) -> bool {
        FirstLessThan_unique_ptr_DomainDispatcher::call((*this).__p_, __y, __x)
    }
}

pub unsafe fn __half_inplace_merge_e753(
    mut __first1: *mut CaseInfo,
    __last1: *mut CaseInfo,
    mut __first2: __wrap_iter_CaseInfo_ptr,
    __last2: __wrap_iter_CaseInfo_ptr,
    mut __result: __wrap_iter_CaseInfo_ptr,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
) {
    while __first1 != __last1 {
        if op_eq___wrap_iter_CaseInfo_ptr_ref(__first2, __last2) {
            __move_c566(__first1, __last1, __result);
            return;
        }
        if SwitchInfo_CasesSortedByValue_Lambda::call(__comp, *__first2.op_deref(), *__first1) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_CaseInfo_ptr_ref_0(__first2);
            __wrap_iter_CaseInfo_ptr::op_inc(&raw mut __first2);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_CaseInfo_ptr_ref_0(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter_CaseInfo_ptr::op_inc(&raw mut __result);
    }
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
            __move_8738(__first1, __last1, __result);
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
}

pub unsafe fn __half_inplace_merge_5c23(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    mut __first2: *mut pair_i32_Node_ptr,
    __last2: *mut pair_i32_Node_ptr,
    mut __result: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            __move_7e74(__first1, __last1, __result);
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
}

pub unsafe fn __half_inplace_merge_9f70(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    mut __first2: *mut pair_i32_Node_ptr,
    __last2: *mut pair_i32_Node_ptr,
    mut __result: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            __move_7e74(__first1, __last1, __result);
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
}

pub unsafe fn __half_inplace_merge_1d54(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    mut __first2: *mut pair_i32_Node_ptr,
    __last2: *mut pair_i32_Node_ptr,
    mut __result: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            __move_7e74(__first1, __last1, __result);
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
}

pub unsafe fn __half_inplace_merge_ae15(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    mut __first2: *mut pair_i32_Node_ptr,
    __last2: *mut pair_i32_Node_ptr,
    mut __result: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            __move_7e74(__first1, __last1, __result);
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
}

pub unsafe fn __half_inplace_merge_9fff(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    mut __first2: *mut pair_i32_Node_ptr,
    __last2: *mut pair_i32_Node_ptr,
    mut __result: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            __move_7e74(__first1, __last1, __result);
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
}

pub unsafe fn __half_inplace_merge_f5ed(
    mut __first1: *mut pair_i32_Node_ptr,
    __last1: *mut pair_i32_Node_ptr,
    mut __first2: *mut pair_i32_Node_ptr,
    __last2: *mut pair_i32_Node_ptr,
    mut __result: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            __move_7e74(__first1, __last1, __result);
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
}

pub unsafe fn __half_inplace_merge_41e1(
    mut __first1: *mut WasmExport,
    __last1: *mut WasmExport,
    mut __first2: __wrap_iter_WasmExport_ptr,
    __last2: __wrap_iter_WasmExport_ptr,
    mut __result: __wrap_iter_WasmExport_ptr,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
) {
    while __first1 != __last1 {
        if op_eq___wrap_iter_WasmExport_ptr_ref(__first2, __last2) {
            __move_f252(__first1, __last1, __result);
            return;
        }
        if ModuleDecoderImpl_DecodeExportSection_Lambda::call(__comp, *__first2.op_deref(), *__first1) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_WasmExport_ptr_ref_0(__first2);
            __wrap_iter_WasmExport_ptr::op_inc(&raw mut __first2);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_WasmExport_ptr_ref_0(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter_WasmExport_ptr::op_inc(&raw mut __result);
    }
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
            __move_085f(__first1, __last1, __result);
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
}

pub unsafe fn __half_inplace_merge_d880(
    mut __first1: *mut *mut Tree,
    __last1: *mut *mut Tree,
    mut __first2: *mut *mut Tree,
    __last2: *mut *mut Tree,
    mut __result: *mut *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_Lambda_Lambda,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            __move_085f(__first1, __last1, __result);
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
}

pub unsafe fn __half_inplace_merge_bc48(
    mut __first1: reverse_iterator_CaseInfo_ptr,
    __last1: reverse_iterator_CaseInfo_ptr,
    mut __first2: reverse_iterator___wrap_iter_CaseInfo_ptr,
    __last2: reverse_iterator___wrap_iter_CaseInfo_ptr,
    mut __result: reverse_iterator___wrap_iter_CaseInfo_ptr,
    __comp: *mut __Cr___invert_Lambda_ref_9dabe,
) {
    while op_ne_CaseInfo_ptr_CaseInfo_ptr(__first1, __last1) {
        if op_eq_5fd2(__first2, __last2) {
            __move_ddbb(__first1, __last1, __result);
            return;
        }
        if __Cr___invert_Lambda_ref_9dabe::call_CaseInfo_CaseInfo(__comp, *__first2.op_deref(), *__first1.op_deref()) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_b523(__first2);
            reverse_iterator___wrap_iter_CaseInfo_ptr::op_inc(&raw mut __first2);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_1699(__first1);
            reverse_iterator_CaseInfo_ptr::op_inc(&raw mut __first1);
        }
        reverse_iterator___wrap_iter_CaseInfo_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __half_inplace_merge_1978(
    mut __first1: reverse_iterator_Case_ptr,
    __last1: reverse_iterator_Case_ptr,
    mut __first2: reverse_iterator_Case_ptr,
    __last2: reverse_iterator_Case_ptr,
    mut __result: reverse_iterator_Case_ptr,
    __comp: *mut __Cr___invert_Lambda_ref_ef018,
) {
    while op_ne_Case_ptr_Case_ptr(__first1, __last1) {
        if op_eq_Case_ptr_Case_ptr(__first2, __last2) {
            __move_c7f4(__first1, __last1, __result);
            return;
        }
        if __Cr___invert_Lambda_ref_ef018::call_Case_Case(__comp, *__first2.op_deref(), *__first1.op_deref()) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_reverse_iterator_Case_ptr_ref_0(__first2);
            reverse_iterator_Case_ptr::op_inc(&raw mut __first2);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_reverse_iterator_Case_ptr_ref_0(__first1);
            reverse_iterator_Case_ptr::op_inc(&raw mut __first1);
        }
        reverse_iterator_Case_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __half_inplace_merge_8110(
    mut __first1: reverse_iterator_pair_i32_Node_ptr_ptr,
    __last1: reverse_iterator_pair_i32_Node_ptr_ptr,
    mut __first2: reverse_iterator_pair_i32_Node_ptr_ptr,
    __last2: reverse_iterator_pair_i32_Node_ptr_ptr,
    mut __result: reverse_iterator_pair_i32_Node_ptr_ptr,
    __comp: *mut __Cr___invert_Lambda_ref_8452e,
) {
    while op_ne_7ef1(__first1, __last1) {
        if op_eq_4988(__first2, __last2) {
            __move_2b92(__first1, __last1, __result);
            return;
        }
        if __Cr___invert_Lambda_ref_8452e::call_3853(__comp, *__first2.op_deref(), *__first1.op_deref()) {
            pair_i32_Node_ptr::op_assign(__result.op_deref(), _IterOps__ClassicAlgPolicy::__iter_move_c634(__first2));
            reverse_iterator_pair_i32_Node_ptr_ptr::op_inc(&raw mut __first2);
        } else {
            pair_i32_Node_ptr::op_assign(__result.op_deref(), _IterOps__ClassicAlgPolicy::__iter_move_c634(__first1));
            reverse_iterator_pair_i32_Node_ptr_ptr::op_inc(&raw mut __first1);
        }
        reverse_iterator_pair_i32_Node_ptr_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __half_inplace_merge_54e7(
    mut __first1: reverse_iterator_pair_i32_Node_ptr_ptr,
    __last1: reverse_iterator_pair_i32_Node_ptr_ptr,
    mut __first2: reverse_iterator_pair_i32_Node_ptr_ptr,
    __last2: reverse_iterator_pair_i32_Node_ptr_ptr,
    mut __result: reverse_iterator_pair_i32_Node_ptr_ptr,
    __comp: *mut __Cr___invert_Lambda_ref_d7812,
) {
    while op_ne_7ef1(__first1, __last1) {
        if op_eq_4988(__first2, __last2) {
            __move_2b92(__first1, __last1, __result);
            return;
        }
        if __Cr___invert_Lambda_ref_d7812::call_bae6(__comp, *__first2.op_deref(), *__first1.op_deref()) {
            pair_i32_Node_ptr::op_assign(__result.op_deref(), _IterOps__ClassicAlgPolicy::__iter_move_c634(__first2));
            reverse_iterator_pair_i32_Node_ptr_ptr::op_inc(&raw mut __first2);
        } else {
            pair_i32_Node_ptr::op_assign(__result.op_deref(), _IterOps__ClassicAlgPolicy::__iter_move_c634(__first1));
            reverse_iterator_pair_i32_Node_ptr_ptr::op_inc(&raw mut __first1);
        }
        reverse_iterator_pair_i32_Node_ptr_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __half_inplace_merge_47e3(
    mut __first1: reverse_iterator_pair_i32_Node_ptr_ptr,
    __last1: reverse_iterator_pair_i32_Node_ptr_ptr,
    mut __first2: reverse_iterator_pair_i32_Node_ptr_ptr,
    __last2: reverse_iterator_pair_i32_Node_ptr_ptr,
    mut __result: reverse_iterator_pair_i32_Node_ptr_ptr,
    __comp: *mut __Cr___invert_Lambda_ref_4fd65,
) {
    while op_ne_7ef1(__first1, __last1) {
        if op_eq_4988(__first2, __last2) {
            __move_2b92(__first1, __last1, __result);
            return;
        }
        if __Cr___invert_Lambda_ref_4fd65::call_ff07(__comp, *__first2.op_deref(), *__first1.op_deref()) {
            pair_i32_Node_ptr::op_assign(__result.op_deref(), _IterOps__ClassicAlgPolicy::__iter_move_c634(__first2));
            reverse_iterator_pair_i32_Node_ptr_ptr::op_inc(&raw mut __first2);
        } else {
            pair_i32_Node_ptr::op_assign(__result.op_deref(), _IterOps__ClassicAlgPolicy::__iter_move_c634(__first1));
            reverse_iterator_pair_i32_Node_ptr_ptr::op_inc(&raw mut __first1);
        }
        reverse_iterator_pair_i32_Node_ptr_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __half_inplace_merge_dd49(
    mut __first1: reverse_iterator_pair_i32_Node_ptr_ptr,
    __last1: reverse_iterator_pair_i32_Node_ptr_ptr,
    mut __first2: reverse_iterator_pair_i32_Node_ptr_ptr,
    __last2: reverse_iterator_pair_i32_Node_ptr_ptr,
    mut __result: reverse_iterator_pair_i32_Node_ptr_ptr,
    __comp: *mut __Cr___invert_Lambda_ref_426e9,
) {
    while op_ne_7ef1(__first1, __last1) {
        if op_eq_4988(__first2, __last2) {
            __move_2b92(__first1, __last1, __result);
            return;
        }
        if __Cr___invert_Lambda_ref_426e9::call_8e32(__comp, *__first2.op_deref(), *__first1.op_deref()) {
            pair_i32_Node_ptr::op_assign(__result.op_deref(), _IterOps__ClassicAlgPolicy::__iter_move_c634(__first2));
            reverse_iterator_pair_i32_Node_ptr_ptr::op_inc(&raw mut __first2);
        } else {
            pair_i32_Node_ptr::op_assign(__result.op_deref(), _IterOps__ClassicAlgPolicy::__iter_move_c634(__first1));
            reverse_iterator_pair_i32_Node_ptr_ptr::op_inc(&raw mut __first1);
        }
        reverse_iterator_pair_i32_Node_ptr_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __half_inplace_merge_3397(
    mut __first1: reverse_iterator_pair_i32_Node_ptr_ptr,
    __last1: reverse_iterator_pair_i32_Node_ptr_ptr,
    mut __first2: reverse_iterator_pair_i32_Node_ptr_ptr,
    __last2: reverse_iterator_pair_i32_Node_ptr_ptr,
    mut __result: reverse_iterator_pair_i32_Node_ptr_ptr,
    __comp: *mut __Cr___invert_Lambda_ref_00ad4,
) {
    while op_ne_7ef1(__first1, __last1) {
        if op_eq_4988(__first2, __last2) {
            __move_2b92(__first1, __last1, __result);
            return;
        }
        if __Cr___invert_Lambda_ref_00ad4::call_8b27(__comp, *__first2.op_deref(), *__first1.op_deref()) {
            pair_i32_Node_ptr::op_assign(__result.op_deref(), _IterOps__ClassicAlgPolicy::__iter_move_c634(__first2));
            reverse_iterator_pair_i32_Node_ptr_ptr::op_inc(&raw mut __first2);
        } else {
            pair_i32_Node_ptr::op_assign(__result.op_deref(), _IterOps__ClassicAlgPolicy::__iter_move_c634(__first1));
            reverse_iterator_pair_i32_Node_ptr_ptr::op_inc(&raw mut __first1);
        }
        reverse_iterator_pair_i32_Node_ptr_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __half_inplace_merge_c1d1(
    mut __first1: reverse_iterator_pair_i32_Node_ptr_ptr,
    __last1: reverse_iterator_pair_i32_Node_ptr_ptr,
    mut __first2: reverse_iterator_pair_i32_Node_ptr_ptr,
    __last2: reverse_iterator_pair_i32_Node_ptr_ptr,
    mut __result: reverse_iterator_pair_i32_Node_ptr_ptr,
    __comp: *mut __Cr___invert_Lambda_ref_96f0c,
) {
    while op_ne_7ef1(__first1, __last1) {
        if op_eq_4988(__first2, __last2) {
            __move_2b92(__first1, __last1, __result);
            return;
        }
        if __Cr___invert_Lambda_ref_96f0c::call_1475(__comp, *__first2.op_deref(), *__first1.op_deref()) {
            pair_i32_Node_ptr::op_assign(__result.op_deref(), _IterOps__ClassicAlgPolicy::__iter_move_c634(__first2));
            reverse_iterator_pair_i32_Node_ptr_ptr::op_inc(&raw mut __first2);
        } else {
            pair_i32_Node_ptr::op_assign(__result.op_deref(), _IterOps__ClassicAlgPolicy::__iter_move_c634(__first1));
            reverse_iterator_pair_i32_Node_ptr_ptr::op_inc(&raw mut __first1);
        }
        reverse_iterator_pair_i32_Node_ptr_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __half_inplace_merge_b491(
    mut __first1: reverse_iterator_WasmExport_ptr,
    __last1: reverse_iterator_WasmExport_ptr,
    mut __first2: reverse_iterator___wrap_iter_WasmExport_ptr,
    __last2: reverse_iterator___wrap_iter_WasmExport_ptr,
    mut __result: reverse_iterator___wrap_iter_WasmExport_ptr,
    __comp: *mut __Cr___invert_Lambda_ref_bf93c,
) {
    while op_ne_WasmExport_ptr_WasmExport_ptr(__first1, __last1) {
        if op_eq_959d(__first2, __last2) {
            __move_c215(__first1, __last1, __result);
            return;
        }
        if __Cr___invert_Lambda_ref_bf93c::call_WasmExport_WasmExport(
            __comp,
            *__first2.op_deref(),
            *__first1.op_deref(),
        ) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_02b7(__first2);
            reverse_iterator___wrap_iter_WasmExport_ptr::op_inc(&raw mut __first2);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_16fa(__first1);
            reverse_iterator_WasmExport_ptr::op_inc(&raw mut __first1);
        }
        reverse_iterator___wrap_iter_WasmExport_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __half_inplace_merge_5aef(
    mut __first1: reverse_iterator_Tree_ptr_ptr,
    __last1: reverse_iterator_Tree_ptr_ptr,
    mut __first2: reverse_iterator_Tree_ptr_ptr,
    __last2: reverse_iterator_Tree_ptr_ptr,
    mut __result: reverse_iterator_Tree_ptr_ptr,
    __comp: *mut __Cr___invert_Lambda_ref_df122,
) {
    while op_ne_Tree_ptr_ptr_Tree_ptr_ptr(__first1, __last1) {
        if op_eq_Tree_ptr_ptr_Tree_ptr_ptr(__first2, __last2) {
            __move_f7c4(__first1, __last1, __result);
            return;
        }
        if __Cr___invert_Lambda_ref_df122::call_Tree_ptr_Tree_ptr(__comp, __first2.op_deref(), __first1.op_deref()) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_5974(__first2);
            reverse_iterator_Tree_ptr_ptr::op_inc(&raw mut __first2);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_5974(__first1);
            reverse_iterator_Tree_ptr_ptr::op_inc(&raw mut __first1);
        }
        reverse_iterator_Tree_ptr_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __half_inplace_merge_556b(
    mut __first1: reverse_iterator_Tree_ptr_ptr,
    __last1: reverse_iterator_Tree_ptr_ptr,
    mut __first2: reverse_iterator_Tree_ptr_ptr,
    __last2: reverse_iterator_Tree_ptr_ptr,
    mut __result: reverse_iterator_Tree_ptr_ptr,
    __comp: *mut __Cr___invert_Lambda_ref_a84cc,
) {
    while op_ne_Tree_ptr_ptr_Tree_ptr_ptr(__first1, __last1) {
        if op_eq_Tree_ptr_ptr_Tree_ptr_ptr(__first2, __last2) {
            __move_f7c4(__first1, __last1, __result);
            return;
        }
        if __Cr___invert_Lambda_ref_a84cc::call_Tree_ptr_Tree_ptr(__comp, __first2.op_deref(), __first1.op_deref()) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_5974(__first2);
            reverse_iterator_Tree_ptr_ptr::op_inc(&raw mut __first2);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_5974(__first1);
            reverse_iterator_Tree_ptr_ptr::op_inc(&raw mut __first1);
        }
        reverse_iterator_Tree_ptr_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __half_inplace_merge_2279(
    mut __first1: reverse_iterator_1bb5,
    __last1: reverse_iterator_1bb5,
    mut __first2: reverse_iterator_542c,
    __last2: reverse_iterator_542c,
    mut __result: reverse_iterator_542c,
    __comp: *mut __invert_FirstLessThan_span_const_u8_ref,
) {
    while op_ne_4cbc(__first1, __last1) {
        if op_eq_579b(__first2, __last2) {
            __move_d68d(__first1, __last1, __result);
            return;
        }
        if __invert_FirstLessThan_span_const_u8_ref::call_2b8e(__comp, __first2.op_deref(), __first1.op_deref()) {
            pair_span_const_u8_span_const_u8::__Cr_op_assign_pair_span_const_u8_span_const_u8_ref_2d97d(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_2afe(__first2),
            );
            reverse_iterator_542c::op_inc(&raw mut __first2);
        } else {
            pair_span_const_u8_span_const_u8::__Cr_op_assign_pair_span_const_u8_span_const_u8_ref_2d97d(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_db00(__first1),
            );
            reverse_iterator_1bb5::op_inc(&raw mut __first1);
        }
        reverse_iterator_542c::op_inc(&raw mut __result);
    }
}

pub unsafe fn __half_inplace_merge_2bfb(
    mut __first1: reverse_iterator_ca97,
    __last1: reverse_iterator_ca97,
    mut __first2: reverse_iterator_f23d,
    __last2: reverse_iterator_f23d,
    mut __result: reverse_iterator_f23d,
    __comp: *mut __invert_28a4,
) {
    while op_ne_91af(__first1, __last1) {
        if op_eq_4d1e(__first2, __last2) {
            __move_922e(__first1, __last1, __result);
            return;
        }
        if __invert_28a4::call_c642(__comp, __first2.op_deref(), __first1.op_deref()) {
            pair_span_const_u8_f2cd::op_assign(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_92ef(__first2),
            );
            reverse_iterator_f23d::op_inc(&raw mut __first2);
        } else {
            pair_span_const_u8_f2cd::op_assign(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_fa47(__first1),
            );
            reverse_iterator_ca97::op_inc(&raw mut __first1);
        }
        reverse_iterator_f23d::op_inc(&raw mut __result);
    }
}

pub unsafe fn __half_inplace_merge_c146(
    mut __first1: *mut pair_span_const_u8_span_const_u8,
    __last1: *mut pair_span_const_u8_span_const_u8,
    mut __first2: __wrap_iter_0d59,
    __last2: __wrap_iter_0d59,
    mut __result: __wrap_iter_0d59,
    __comp: *mut FirstLessThan_span_const_u8,
) {
    while __first1 != __last1 {
        if op_eq___wrap_iter_0d59_ref(__first2, __last2) {
            __move_d78a(__first1, __last1, __result);
            return;
        }
        if FirstLessThan_span_const_u8::call(__comp, __first2.op_deref(), __first1) {
            pair_span_const_u8_span_const_u8::__Cr_op_assign_pair_span_const_u8_span_const_u8_ref_2d97d(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_7d86(__first2),
            );
            __wrap_iter_0d59::op_inc(&raw mut __first2);
        } else {
            pair_span_const_u8_span_const_u8::__Cr_op_assign_pair_span_const_u8_span_const_u8_ref_2d97d(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_c0ff(__first1),
            );
            __first1 = __first1.add(1);
        }
        __wrap_iter_0d59::op_inc(&raw mut __result);
    }
}

pub unsafe fn __half_inplace_merge_fdde(
    mut __first1: *mut pair_span_const_u8_f2cd,
    __last1: *mut pair_span_const_u8_f2cd,
    mut __first2: __wrap_iter_ed40,
    __last2: __wrap_iter_ed40,
    mut __result: __wrap_iter_ed40,
    __comp: *mut FirstLessThan_unique_ptr_DomainDispatcher,
) {
    while __first1 != __last1 {
        if op_eq___wrap_iter_ed40_ref(__first2, __last2) {
            __move_4558(__first1, __last1, __result);
            return;
        }
        if FirstLessThan_unique_ptr_DomainDispatcher::call(__comp, __first2.op_deref(), __first1) {
            pair_span_const_u8_f2cd::op_assign(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_5e67(__first2),
            );
            __wrap_iter_ed40::op_inc(&raw mut __first2);
        } else {
            pair_span_const_u8_f2cd::op_assign(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_1627(__first1),
            );
            __first1 = __first1.add(1);
        }
        __wrap_iter_ed40::op_inc(&raw mut __result);
    }
}

pub unsafe fn __buffered_inplace_merge_eb66(
    __first: __wrap_iter_CaseInfo_ptr,
    __middle: __wrap_iter_CaseInfo_ptr,
    __last: __wrap_iter_CaseInfo_ptr,
    __comp: *mut SwitchInfo_CasesSortedByValue_Lambda,
    __len1: isize,
    __len2: isize,
    __buff: *mut CaseInfo,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(unique_ptr_CaseInfo___destruct_n_ref::new___destruct_n_ref_0(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !op_eq___wrap_iter_CaseInfo_ptr_ref(i, __middle) {
            __construct_at_CaseInfo_CaseInfo_CaseInfo_ptr(
                p,
                *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_CaseInfo_ptr_ref_0(i),
            );
            __wrap_iter_CaseInfo_ptr::op_inc(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge_e753(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while !op_eq___wrap_iter_CaseInfo_ptr_ref(i_2, __last) {
            __construct_at_CaseInfo_CaseInfo_CaseInfo_ptr(
                p_2,
                *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_CaseInfo_ptr_ref_0(i_2),
            );
            __wrap_iter_CaseInfo_ptr::op_inc(&raw mut i_2);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_bc48(
            reverse_iterator_CaseInfo_ptr::new(p_2),
            reverse_iterator_CaseInfo_ptr::new(__buff),
            reverse_iterator___wrap_iter_CaseInfo_ptr::new(__middle),
            reverse_iterator___wrap_iter_CaseInfo_ptr::new(__first),
            reverse_iterator___wrap_iter_CaseInfo_ptr::new(__last),
            &mut __Cr___invert_Lambda_ref_9dabe::new(__comp),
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
    let _h2 = rt::scoped(unique_ptr_Case___destruct_n_ref::new___destruct_n_ref_0(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while i != __middle {
            __construct_at_Case_Case_Case_ptr(p, *_IterOps__ClassicAlgPolicy::__iter_move_Case_ptr_ref_0(i));
            i = i.add(1);
            p = p.add(1);
        }
        __half_inplace_merge_6049(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while i_2 != __last {
            __construct_at_Case_Case_Case_ptr(p_2, *_IterOps__ClassicAlgPolicy::__iter_move_Case_ptr_ref_0(i_2));
            i_2 = i_2.add(1);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_1978(
            reverse_iterator_Case_ptr::new(p_2),
            reverse_iterator_Case_ptr::new(__buff),
            reverse_iterator_Case_ptr::new(__middle),
            reverse_iterator_Case_ptr::new(__first),
            reverse_iterator_Case_ptr::new(__last),
            &mut __Cr___invert_Lambda_ref_ef018::new(__comp),
        );
    }
}

pub unsafe fn __buffered_inplace_merge_9e50(
    __first: *mut pair_i32_Node_ptr,
    __middle: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda,
    __len1: isize,
    __len2: isize,
    __buff: *mut pair_i32_Node_ptr,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(unique_ptr_cee4::new___destruct_n_ref_0(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while i != __middle {
            __construct_at_80e2(p, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(i));
            i = i.add(1);
            p = p.add(1);
        }
        __half_inplace_merge_5c23(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while i_2 != __last {
            __construct_at_80e2(p_2, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(i_2));
            i_2 = i_2.add(1);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_3397(
            reverse_iterator_pair_i32_Node_ptr_ptr::new(p_2),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__buff),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__middle),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__first),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__last),
            &mut __Cr___invert_Lambda_ref_00ad4::new(__comp),
        );
    }
}

pub unsafe fn __buffered_inplace_merge_a577(
    __first: *mut pair_i32_Node_ptr,
    __middle: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
    __len1: isize,
    __len2: isize,
    __buff: *mut pair_i32_Node_ptr,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(unique_ptr_cee4::new___destruct_n_ref_0(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while i != __middle {
            __construct_at_80e2(p, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(i));
            i = i.add(1);
            p = p.add(1);
        }
        __half_inplace_merge_9f70(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while i_2 != __last {
            __construct_at_80e2(p_2, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(i_2));
            i_2 = i_2.add(1);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_47e3(
            reverse_iterator_pair_i32_Node_ptr_ptr::new(p_2),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__buff),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__middle),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__first),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__last),
            &mut __Cr___invert_Lambda_ref_4fd65::new(__comp),
        );
    }
}

pub unsafe fn __buffered_inplace_merge_4827(
    __first: *mut pair_i32_Node_ptr,
    __middle: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
    __len1: isize,
    __len2: isize,
    __buff: *mut pair_i32_Node_ptr,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(unique_ptr_cee4::new___destruct_n_ref_0(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while i != __middle {
            __construct_at_80e2(p, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(i));
            i = i.add(1);
            p = p.add(1);
        }
        __half_inplace_merge_1d54(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while i_2 != __last {
            __construct_at_80e2(p_2, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(i_2));
            i_2 = i_2.add(1);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_8110(
            reverse_iterator_pair_i32_Node_ptr_ptr::new(p_2),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__buff),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__middle),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__first),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__last),
            &mut __Cr___invert_Lambda_ref_8452e::new(__comp),
        );
    }
}

pub unsafe fn __buffered_inplace_merge_fcd7(
    __first: *mut pair_i32_Node_ptr,
    __middle: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
    __len1: isize,
    __len2: isize,
    __buff: *mut pair_i32_Node_ptr,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(unique_ptr_cee4::new___destruct_n_ref_0(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while i != __middle {
            __construct_at_80e2(p, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(i));
            i = i.add(1);
            p = p.add(1);
        }
        __half_inplace_merge_ae15(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while i_2 != __last {
            __construct_at_80e2(p_2, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(i_2));
            i_2 = i_2.add(1);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_dd49(
            reverse_iterator_pair_i32_Node_ptr_ptr::new(p_2),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__buff),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__middle),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__first),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__last),
            &mut __Cr___invert_Lambda_ref_426e9::new(__comp),
        );
    }
}

pub unsafe fn __buffered_inplace_merge_345d(
    __first: *mut pair_i32_Node_ptr,
    __middle: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
    __len1: isize,
    __len2: isize,
    __buff: *mut pair_i32_Node_ptr,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(unique_ptr_cee4::new___destruct_n_ref_0(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while i != __middle {
            __construct_at_80e2(p, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(i));
            i = i.add(1);
            p = p.add(1);
        }
        __half_inplace_merge_9fff(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while i_2 != __last {
            __construct_at_80e2(p_2, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(i_2));
            i_2 = i_2.add(1);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_54e7(
            reverse_iterator_pair_i32_Node_ptr_ptr::new(p_2),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__buff),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__middle),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__first),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__last),
            &mut __Cr___invert_Lambda_ref_d7812::new(__comp),
        );
    }
}

pub unsafe fn __buffered_inplace_merge_ef7f(
    __first: *mut pair_i32_Node_ptr,
    __middle: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
    __len1: isize,
    __len2: isize,
    __buff: *mut pair_i32_Node_ptr,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(unique_ptr_cee4::new___destruct_n_ref_0(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while i != __middle {
            __construct_at_80e2(p, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(i));
            i = i.add(1);
            p = p.add(1);
        }
        __half_inplace_merge_f5ed(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while i_2 != __last {
            __construct_at_80e2(p_2, *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_Node_ptr_ptr_ref_0(i_2));
            i_2 = i_2.add(1);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_c1d1(
            reverse_iterator_pair_i32_Node_ptr_ptr::new(p_2),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__buff),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__middle),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__first),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__last),
            &mut __Cr___invert_Lambda_ref_96f0c::new(__comp),
        );
    }
}

pub unsafe fn __buffered_inplace_merge_5793(
    __first: __wrap_iter_WasmExport_ptr,
    __middle: __wrap_iter_WasmExport_ptr,
    __last: __wrap_iter_WasmExport_ptr,
    __comp: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
    __len1: isize,
    __len2: isize,
    __buff: *mut WasmExport,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(unique_ptr_WasmExport___destruct_n_ref::new___destruct_n_ref_0(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !op_eq___wrap_iter_WasmExport_ptr_ref(i, __middle) {
            __construct_at_WasmExport_8c54(
                p,
                *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_WasmExport_ptr_ref_0(i),
            );
            __wrap_iter_WasmExport_ptr::op_inc(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge_41e1(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while !op_eq___wrap_iter_WasmExport_ptr_ref(i_2, __last) {
            __construct_at_WasmExport_8c54(
                p_2,
                *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_WasmExport_ptr_ref_0(i_2),
            );
            __wrap_iter_WasmExport_ptr::op_inc(&raw mut i_2);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_b491(
            reverse_iterator_WasmExport_ptr::new(p_2),
            reverse_iterator_WasmExport_ptr::new(__buff),
            reverse_iterator___wrap_iter_WasmExport_ptr::new(__middle),
            reverse_iterator___wrap_iter_WasmExport_ptr::new(__first),
            reverse_iterator___wrap_iter_WasmExport_ptr::new(__last),
            &mut __Cr___invert_Lambda_ref_bf93c::new(__comp),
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
    let _h2 = rt::scoped(unique_ptr_Tree_ptr___destruct_n_ref::new___destruct_n_ref_0(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while i != __middle {
            __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                p,
                *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(i),
            );
            i = i.add(1);
            p = p.add(1);
        }
        __half_inplace_merge_5bb6(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while i_2 != __last {
            __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                p_2,
                *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(i_2),
            );
            i_2 = i_2.add(1);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_556b(
            reverse_iterator_Tree_ptr_ptr::new(p_2),
            reverse_iterator_Tree_ptr_ptr::new(__buff),
            reverse_iterator_Tree_ptr_ptr::new(__middle),
            reverse_iterator_Tree_ptr_ptr::new(__first),
            reverse_iterator_Tree_ptr_ptr::new(__last),
            &mut __Cr___invert_Lambda_ref_a84cc::new(__comp),
        );
    }
}

pub unsafe fn __buffered_inplace_merge_4e76(
    __first: *mut *mut Tree,
    __middle: *mut *mut Tree,
    __last: *mut *mut Tree,
    __comp: *mut ZoneList_Tree_ptr_StableSort_Lambda_Lambda,
    __len1: isize,
    __len2: isize,
    __buff: *mut *mut Tree,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(unique_ptr_Tree_ptr___destruct_n_ref::new___destruct_n_ref_0(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while i != __middle {
            __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                p,
                *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(i),
            );
            i = i.add(1);
            p = p.add(1);
        }
        __half_inplace_merge_d880(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while i_2 != __last {
            __construct_at_Tree_ptr_Tree_ptr_Tree_ptr_ptr(
                p_2,
                *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(i_2),
            );
            i_2 = i_2.add(1);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_5aef(
            reverse_iterator_Tree_ptr_ptr::new(p_2),
            reverse_iterator_Tree_ptr_ptr::new(__buff),
            reverse_iterator_Tree_ptr_ptr::new(__middle),
            reverse_iterator_Tree_ptr_ptr::new(__first),
            reverse_iterator_Tree_ptr_ptr::new(__last),
            &mut __Cr___invert_Lambda_ref_df122::new(__comp),
        );
    }
}

pub unsafe fn __buffered_inplace_merge_3d0e(
    __first: __wrap_iter_0d59,
    __middle: __wrap_iter_0d59,
    __last: __wrap_iter_0d59,
    __comp: *mut FirstLessThan_span_const_u8,
    __len1: isize,
    __len2: isize,
    __buff: *mut pair_span_const_u8_span_const_u8,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(unique_ptr_6111::new___destruct_n_ref_0(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !op_eq___wrap_iter_0d59_ref(i, __middle) {
            __construct_at_2bfb(p, _IterOps__ClassicAlgPolicy::__iter_move_7d86(i));
            __wrap_iter_0d59::op_inc(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge_c146(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while !op_eq___wrap_iter_0d59_ref(i_2, __last) {
            __construct_at_2bfb(p_2, _IterOps__ClassicAlgPolicy::__iter_move_7d86(i_2));
            __wrap_iter_0d59::op_inc(&raw mut i_2);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_2279(
            reverse_iterator_1bb5::new(p_2),
            reverse_iterator_1bb5::new(__buff),
            reverse_iterator_542c::new(__middle),
            reverse_iterator_542c::new(__first),
            reverse_iterator_542c::new(__last),
            &mut __invert_FirstLessThan_span_const_u8_ref::new(__comp),
        );
    }
}

pub unsafe fn __buffered_inplace_merge_15f1(
    __first: __wrap_iter_ed40,
    __middle: __wrap_iter_ed40,
    __last: __wrap_iter_ed40,
    __comp: *mut FirstLessThan_unique_ptr_DomainDispatcher,
    __len1: isize,
    __len2: isize,
    __buff: *mut pair_span_const_u8_f2cd,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(unique_ptr_3e17::new___destruct_n_ref_0(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !op_eq___wrap_iter_ed40_ref(i, __middle) {
            __construct_at_52ee(p, _IterOps__ClassicAlgPolicy::__iter_move_5e67(i));
            __destruct_n::__incr_fbf8(&raw mut d);
            __wrap_iter_ed40::op_inc(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge_fdde(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while !op_eq___wrap_iter_ed40_ref(i_2, __last) {
            __construct_at_52ee(p_2, _IterOps__ClassicAlgPolicy::__iter_move_5e67(i_2));
            __destruct_n::__incr_fbf8(&raw mut d);
            __wrap_iter_ed40::op_inc(&raw mut i_2);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_2bfb(
            reverse_iterator_ca97::new(p_2),
            reverse_iterator_ca97::new(__buff),
            reverse_iterator_f23d::new(__middle),
            reverse_iterator_f23d::new(__first),
            reverse_iterator_f23d::new(__last),
            &mut __invert_28a4::new(__comp),
        );
    }
}

pub unsafe fn __inplace_merge_d984(
    mut __first: __wrap_iter_CaseInfo_ptr,
    mut __middle: __wrap_iter_CaseInfo_ptr,
    mut __last: __wrap_iter_CaseInfo_ptr,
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
            __wrap_iter_CaseInfo_ptr::op_inc(&raw mut __first);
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
        let mut m1 = __wrap_iter_CaseInfo_ptr::new();
        let mut m2 = __wrap_iter_CaseInfo_ptr::new();
        let mut len11: isize = 0;
        let mut len21: isize = 0;
        // binary search smaller range
        if __len1 < __len2 {
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::advance___wrap_iter_CaseInfo_ptr_isize(&raw mut m2, len21);
            m1 = __upper_bound_2d4c(__first, __middle, m2.op_deref(), __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::distance___wrap_iter_CaseInfo_ptr(__first, m1);
        } else {
            if __len1 == 1 {
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::iter_swap_7416(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::advance___wrap_iter_CaseInfo_ptr_isize(&raw mut m1, len11);
            m2 = lower_bound_a063(__middle, __last, m1.op_deref(), *__comp);
            len21 = _IterOps__ClassicAlgPolicy::distance___wrap_iter_CaseInfo_ptr(__middle, m2);
        }
        let len12: isize = __len1.wrapping_sub(len11);
        let len22: isize = __len2.wrapping_sub(len21);
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_f7f3(m1, __middle, m2).first;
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
        let mut m1 = std::ptr::null_mut::<SwitchOp_Case>();
        let mut m2 = std::ptr::null_mut::<SwitchOp_Case>();
        let mut len11: isize = 0;
        let mut len21: isize = 0;
        // binary search smaller range
        if __len1 < __len2 {
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::advance_Case_ptr_isize(&raw mut m2, len21);
            m1 = __upper_bound_09d3(__first, __middle, m2, __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::distance_Case_ptr(__first, m1);
        } else {
            if __len1 == 1 {
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::iter_swap_Case_ptr_ref_Case_ptr_ref(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::advance_Case_ptr_isize(&raw mut m1, len11);
            m2 = lower_bound_Case_ptr_Case_Lambda(__middle, __last, m1, *__comp);
            len21 = _IterOps__ClassicAlgPolicy::distance_Case_ptr(__middle, m2);
        }
        let len12: isize = __len1.wrapping_sub(len11);
        let len22: isize = __len2.wrapping_sub(len21);
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_5703(m1, __middle, m2).first;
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

pub unsafe fn __inplace_merge_b56f(
    mut __first: *mut pair_i32_Node_ptr,
    mut __middle: *mut pair_i32_Node_ptr,
    mut __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut pair_i32_Node_ptr,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_9e50(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda::call_d5af(__comp, *__middle, *__first) {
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
        let mut m1 = std::ptr::null_mut::<pair_i32_Node_ptr>();
        let mut m2 = std::ptr::null_mut::<pair_i32_Node_ptr>();
        let mut len11: isize = 0;
        let mut len21: isize = 0;
        // binary search smaller range
        if __len1 < __len2 {
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::advance_pair_i32_Node_ptr_ptr_isize(&raw mut m2, len21);
            m1 = __upper_bound_7586(__first, __middle, m2, __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__first, m1);
        } else {
            if __len1 == 1 {
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::iter_swap_8d17(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::advance_pair_i32_Node_ptr_ptr_isize(&raw mut m1, len11);
            m2 = lower_bound_d36b(__middle, __last, m1, *__comp);
            len21 = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__middle, m2);
        }
        let len12: isize = __len1.wrapping_sub(len11);
        let len22: isize = __len2.wrapping_sub(len21);
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_441d(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_b56f(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_b56f(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

pub unsafe fn __inplace_merge_bf20(
    mut __first: *mut pair_i32_Node_ptr,
    mut __middle: *mut pair_i32_Node_ptr,
    mut __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut pair_i32_Node_ptr,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_a577(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda::call_95a2(
                __comp, *__middle, *__first,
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
        let mut m1 = std::ptr::null_mut::<pair_i32_Node_ptr>();
        let mut m2 = std::ptr::null_mut::<pair_i32_Node_ptr>();
        let mut len11: isize = 0;
        let mut len21: isize = 0;
        // binary search smaller range
        if __len1 < __len2 {
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::advance_pair_i32_Node_ptr_ptr_isize(&raw mut m2, len21);
            m1 = __upper_bound_d811(__first, __middle, m2, __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__first, m1);
        } else {
            if __len1 == 1 {
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::iter_swap_8d17(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::advance_pair_i32_Node_ptr_ptr_isize(&raw mut m1, len11);
            m2 = lower_bound_059a(__middle, __last, m1, *__comp);
            len21 = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__middle, m2);
        }
        let len12: isize = __len1.wrapping_sub(len11);
        let len22: isize = __len2.wrapping_sub(len21);
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_441d(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_bf20(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_bf20(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

pub unsafe fn __inplace_merge_3584(
    mut __first: *mut pair_i32_Node_ptr,
    mut __middle: *mut pair_i32_Node_ptr,
    mut __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut pair_i32_Node_ptr,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_4827(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda::call_1723(__comp, *__middle, *__first) {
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
        let mut m1 = std::ptr::null_mut::<pair_i32_Node_ptr>();
        let mut m2 = std::ptr::null_mut::<pair_i32_Node_ptr>();
        let mut len11: isize = 0;
        let mut len21: isize = 0;
        // binary search smaller range
        if __len1 < __len2 {
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::advance_pair_i32_Node_ptr_ptr_isize(&raw mut m2, len21);
            m1 = __upper_bound_fea3(__first, __middle, m2, __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__first, m1);
        } else {
            if __len1 == 1 {
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::iter_swap_8d17(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::advance_pair_i32_Node_ptr_ptr_isize(&raw mut m1, len11);
            m2 = lower_bound_dd96(__middle, __last, m1, *__comp);
            len21 = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__middle, m2);
        }
        let len12: isize = __len1.wrapping_sub(len11);
        let len22: isize = __len2.wrapping_sub(len21);
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_441d(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_3584(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_3584(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

pub unsafe fn __inplace_merge_0fd9(
    mut __first: *mut pair_i32_Node_ptr,
    mut __middle: *mut pair_i32_Node_ptr,
    mut __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut pair_i32_Node_ptr,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_fcd7(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda::call_93e4(
                __comp, *__middle, *__first,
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
        let mut m1 = std::ptr::null_mut::<pair_i32_Node_ptr>();
        let mut m2 = std::ptr::null_mut::<pair_i32_Node_ptr>();
        let mut len11: isize = 0;
        let mut len21: isize = 0;
        // binary search smaller range
        if __len1 < __len2 {
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::advance_pair_i32_Node_ptr_ptr_isize(&raw mut m2, len21);
            m1 = __upper_bound_c501(__first, __middle, m2, __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__first, m1);
        } else {
            if __len1 == 1 {
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::iter_swap_8d17(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::advance_pair_i32_Node_ptr_ptr_isize(&raw mut m1, len11);
            m2 = lower_bound_b075(__middle, __last, m1, *__comp);
            len21 = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__middle, m2);
        }
        let len12: isize = __len1.wrapping_sub(len11);
        let len22: isize = __len2.wrapping_sub(len21);
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_441d(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_0fd9(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_0fd9(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

pub unsafe fn __inplace_merge_53e7(
    mut __first: *mut pair_i32_Node_ptr,
    mut __middle: *mut pair_i32_Node_ptr,
    mut __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut pair_i32_Node_ptr,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_345d(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda::call_035b(__comp, *__middle, *__first) {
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
        let mut m1 = std::ptr::null_mut::<pair_i32_Node_ptr>();
        let mut m2 = std::ptr::null_mut::<pair_i32_Node_ptr>();
        let mut len11: isize = 0;
        let mut len21: isize = 0;
        // binary search smaller range
        if __len1 < __len2 {
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::advance_pair_i32_Node_ptr_ptr_isize(&raw mut m2, len21);
            m1 = __upper_bound_b941(__first, __middle, m2, __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__first, m1);
        } else {
            if __len1 == 1 {
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::iter_swap_8d17(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::advance_pair_i32_Node_ptr_ptr_isize(&raw mut m1, len11);
            m2 = lower_bound_b178(__middle, __last, m1, *__comp);
            len21 = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__middle, m2);
        }
        let len12: isize = __len1.wrapping_sub(len11);
        let len22: isize = __len2.wrapping_sub(len21);
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_441d(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_53e7(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_53e7(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

pub unsafe fn __inplace_merge_959f(
    mut __first: *mut pair_i32_Node_ptr,
    mut __middle: *mut pair_i32_Node_ptr,
    mut __last: *mut pair_i32_Node_ptr,
    __comp: *mut MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut pair_i32_Node_ptr,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_ef7f(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if MaglevReducer_a3e4_FlushNodesToBlock_Lambda::call_1218(__comp, *__middle, *__first) {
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
        let mut m1 = std::ptr::null_mut::<pair_i32_Node_ptr>();
        let mut m2 = std::ptr::null_mut::<pair_i32_Node_ptr>();
        let mut len11: isize = 0;
        let mut len21: isize = 0;
        // binary search smaller range
        if __len1 < __len2 {
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::advance_pair_i32_Node_ptr_ptr_isize(&raw mut m2, len21);
            m1 = __upper_bound_7d47(__first, __middle, m2, __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__first, m1);
        } else {
            if __len1 == 1 {
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::iter_swap_8d17(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::advance_pair_i32_Node_ptr_ptr_isize(&raw mut m1, len11);
            m2 = lower_bound_75dd(__middle, __last, m1, *__comp);
            len21 = _IterOps__ClassicAlgPolicy::distance_pair_i32_Node_ptr_ptr(__middle, m2);
        }
        let len12: isize = __len1.wrapping_sub(len11);
        let len22: isize = __len2.wrapping_sub(len21);
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_441d(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_959f(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_959f(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

pub unsafe fn __inplace_merge_1658(
    mut __first: __wrap_iter_WasmExport_ptr,
    mut __middle: __wrap_iter_WasmExport_ptr,
    mut __last: __wrap_iter_WasmExport_ptr,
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
            __wrap_iter_WasmExport_ptr::op_inc(&raw mut __first);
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
        let mut m1 = __wrap_iter_WasmExport_ptr::new();
        let mut m2 = __wrap_iter_WasmExport_ptr::new();
        let mut len11: isize = 0;
        let mut len21: isize = 0;
        // binary search smaller range
        if __len1 < __len2 {
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::advance___wrap_iter_WasmExport_ptr_isize(&raw mut m2, len21);
            m1 = __upper_bound_914c(__first, __middle, m2.op_deref(), __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::distance___wrap_iter_WasmExport_ptr(__first, m1);
        } else {
            if __len1 == 1 {
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::iter_swap_58d8(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::advance___wrap_iter_WasmExport_ptr_isize(&raw mut m1, len11);
            m2 = lower_bound_f60b(__middle, __last, m1.op_deref(), *__comp);
            len21 = _IterOps__ClassicAlgPolicy::distance___wrap_iter_WasmExport_ptr(__middle, m2);
        }
        let len12: isize = __len1.wrapping_sub(len11);
        let len22: isize = __len2.wrapping_sub(len21);
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_7976(m1, __middle, m2).first;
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
            if ZoneList_Tree_ptr_StableSort_fn_Lambda::call(__comp, __middle, __first) {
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
        let mut m1 = std::ptr::null_mut::<*mut Tree>();
        let mut m2 = std::ptr::null_mut::<*mut Tree>();
        let mut len11: isize = 0;
        let mut len21: isize = 0;
        // binary search smaller range
        if __len1 < __len2 {
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::advance_Tree_ptr_ptr_isize(&raw mut m2, len21);
            m1 = __upper_bound_5517(__first, __middle, m2, __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::distance_Tree_ptr_ptr(__first, m1);
        } else {
            if __len1 == 1 {
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::iter_swap_Tree_ptr_ptr_ref_f94d(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::advance_Tree_ptr_ptr_isize(&raw mut m1, len11);
            m2 = __Cr_lower_bound_Tree_ptr_ptr_Tree_ptr_Lambda_Tree_ptr_ptr_Tree_ptr_ptr_Tree_ptr_ref_Lambda_9_dba57(
                __middle, __last, m1, *__comp,
            );
            len21 = _IterOps__ClassicAlgPolicy::distance_Tree_ptr_ptr(__middle, m2);
        }
        let len12: isize = __len1.wrapping_sub(len11);
        let len22: isize = __len2.wrapping_sub(len21);
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_c43a(m1, __middle, m2).first;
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
    __comp: *mut ZoneList_Tree_ptr_StableSort_Lambda_Lambda,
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
            if ZoneList_Tree_ptr_StableSort_Lambda_Lambda::call(__comp, __middle, __first) {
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
        let mut m1 = std::ptr::null_mut::<*mut Tree>();
        let mut m2 = std::ptr::null_mut::<*mut Tree>();
        let mut len11: isize = 0;
        let mut len21: isize = 0;
        // binary search smaller range
        if __len1 < __len2 {
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::advance_Tree_ptr_ptr_isize(&raw mut m2, len21);
            m1 = __upper_bound_f379(__first, __middle, m2, __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::distance_Tree_ptr_ptr(__first, m1);
        } else {
            if __len1 == 1 {
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::iter_swap_Tree_ptr_ptr_ref_f94d(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::advance_Tree_ptr_ptr_isize(&raw mut m1, len11);
            m2 = __Cr_lower_bound_Tree_ptr_ptr_Tree_ptr_Lambda_Tree_ptr_ptr_Tree_ptr_ptr_Tree_ptr_ref_Lambda_9_45f79(
                __middle, __last, m1, *__comp,
            );
            len21 = _IterOps__ClassicAlgPolicy::distance_Tree_ptr_ptr(__middle, m2);
        }
        let len12: isize = __len1.wrapping_sub(len11);
        let len22: isize = __len2.wrapping_sub(len21);
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_c43a(m1, __middle, m2).first;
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
    mut __first: __wrap_iter_0d59,
    mut __middle: __wrap_iter_0d59,
    mut __last: __wrap_iter_0d59,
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
            __wrap_iter_0d59::op_inc(&raw mut __first);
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
        let mut m1 = __wrap_iter_0d59::new();
        let mut m2 = __wrap_iter_0d59::new();
        let mut len11: isize = 0;
        let mut len21: isize = 0;
        // binary search smaller range
        if __len1 < __len2 {
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::advance_6d20(&raw mut m2, len21);
            m1 = __upper_bound_554c(__first, __middle, m2.op_deref(), __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::distance_5c35(__first, m1);
        } else {
            if __len1 == 1 {
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::iter_swap_8924(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::advance_6d20(&raw mut m1, len11);
            m2 = lower_bound_6734(__middle, __last, m1.op_deref(), *__comp);
            len21 = _IterOps__ClassicAlgPolicy::distance_5c35(__middle, m2);
        }
        let len12: isize = __len1.wrapping_sub(len11);
        let len22: isize = __len2.wrapping_sub(len21);
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_460b(m1, __middle, m2).first;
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
    mut __first: __wrap_iter_ed40,
    mut __middle: __wrap_iter_ed40,
    mut __last: __wrap_iter_ed40,
    __comp: *mut FirstLessThan_unique_ptr_DomainDispatcher,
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
            if FirstLessThan_unique_ptr_DomainDispatcher::call(__comp, __middle.op_deref(), __first.op_deref()) {
                break;
            }
            __wrap_iter_ed40::op_inc(&raw mut __first);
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
        let mut m1 = __wrap_iter_ed40::new();
        let mut m2 = __wrap_iter_ed40::new();
        let mut len11: isize = 0;
        let mut len21: isize = 0;
        // binary search smaller range
        if __len1 < __len2 {
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::advance_b1b7(&raw mut m2, len21);
            m1 = __upper_bound_4e6c(__first, __middle, m2.op_deref(), __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::distance_ecb0(__first, m1);
        } else {
            if __len1 == 1 {
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::iter_swap_c381(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::advance_b1b7(&raw mut m1, len11);
            m2 = lower_bound_4795(__middle, __last, m1.op_deref(), *__comp);
            len21 = _IterOps__ClassicAlgPolicy::distance_ecb0(__middle, m2);
        }
        let len12: isize = __len1.wrapping_sub(len11);
        let len22: isize = __len2.wrapping_sub(len21);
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
    __first: __wrap_iter_0d59,
    __middle: __wrap_iter_0d59,
    __last: __wrap_iter_0d59,
    __comp: *mut FirstLessThan_span_const_u8,
) {
    let len1 = _IterOps__ClassicAlgPolicy::distance_5c35(__first, __middle);
    let len2 = _IterOps__ClassicAlgPolicy::distance_5c35(__middle, __last);
    let buf_size: isize = len1.min(len2);
    let mut unique_buf = __allocate_unique_temporary_buffer_pair_span_const_u8_span_const_u8(buf_size);
    let ___unique_buf = rt::guard(&raw mut unique_buf);
    __inplace_merge_39eb(
        __first,
        __middle,
        __last,
        __comp,
        len1,
        len2,
        unique_buf.get(),
        (*unique_ptr_7d83::get_deleter(&raw mut unique_buf)).__count_,
    );
}

pub unsafe fn __inplace_merge_a45d(
    __first: __wrap_iter_ed40,
    __middle: __wrap_iter_ed40,
    __last: __wrap_iter_ed40,
    __comp: *mut FirstLessThan_unique_ptr_DomainDispatcher,
) {
    let len1 = _IterOps__ClassicAlgPolicy::distance_ecb0(__first, __middle);
    let len2 = _IterOps__ClassicAlgPolicy::distance_ecb0(__middle, __last);
    let buf_size: isize = len1.min(len2);
    let mut unique_buf = __allocate_unique_temporary_buffer_602d(buf_size);
    let ___unique_buf = rt::guard(&raw mut unique_buf);
    __inplace_merge_9bec(
        __first,
        __middle,
        __last,
        __comp,
        len1,
        len2,
        unique_buf.get(),
        (*unique_ptr_ccbe::get_deleter(&raw mut unique_buf)).__count_,
    );
}

#[inline]
pub unsafe fn inplace_merge_a3f6(
    __first: __wrap_iter_0d59,
    __middle: __wrap_iter_0d59,
    __last: __wrap_iter_0d59,
    mut __comp: FirstLessThan_span_const_u8,
) {
    __inplace_merge_f6f0(__first, __middle, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn inplace_merge_98aa(
    __first: __wrap_iter_ed40,
    __middle: __wrap_iter_ed40,
    __last: __wrap_iter_ed40,
    mut __comp: FirstLessThan_unique_ptr_DomainDispatcher,
) {
    __inplace_merge_a45d(__first, __middle, __last, &raw mut __comp);
}
