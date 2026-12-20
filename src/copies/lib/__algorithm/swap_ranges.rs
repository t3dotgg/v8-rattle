//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/swap_ranges.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_CaseInfo_ptr, __wrap_iter_WasmExport_ptr, op_eq___wrap_iter_CaseInfo_ptr_ref,
    op_eq___wrap_iter_WasmExport_ptr_ref,
};
use crate::src::copies::lib::__utility::pair::{
    pair_Case_ptr_Case_ptr, pair_Tree_ptr_ptr_Tree_ptr_ptr, pair_c70e, pair_d6e0, pair_ebaf,
};
use crate::src::regexp::regexp_ast::Tree;

#[inline]
pub unsafe fn __swap_ranges_89a2(
    mut __first1: __wrap_iter_CaseInfo_ptr,
    __last1: __wrap_iter_CaseInfo_ptr,
    mut __first2: __wrap_iter_CaseInfo_ptr,
) -> pair_c70e {
    while !op_eq___wrap_iter_CaseInfo_ptr_ref(__first1, __last1) {
        _IterOps__ClassicAlgPolicy::iter_swap_7416(__first1, __first2);
        __wrap_iter_CaseInfo_ptr::op_inc(&raw mut __first1);
        __wrap_iter_CaseInfo_ptr::op_inc(&raw mut __first2);
    }
    pair_c70e::new_4761(__first1, __first2)
}

#[inline]
pub unsafe fn __swap_ranges_2595(
    mut __first1: __wrap_iter_WasmExport_ptr,
    __last1: __wrap_iter_WasmExport_ptr,
    mut __first2: __wrap_iter_WasmExport_ptr,
) -> pair_ebaf {
    while !op_eq___wrap_iter_WasmExport_ptr_ref(__first1, __last1) {
        _IterOps__ClassicAlgPolicy::iter_swap_58d8(__first1, __first2);
        __wrap_iter_WasmExport_ptr::op_inc(&raw mut __first1);
        __wrap_iter_WasmExport_ptr::op_inc(&raw mut __first2);
    }
    pair_ebaf::new_c68e(__first1, __first2)
}

#[inline]
pub unsafe fn __swap_ranges_b59e(
    mut __first1: *mut *mut Instruction,
    __last1: *mut *mut Instruction,
    mut __first2: *mut *mut Instruction,
) -> pair_d6e0 {
    while __first1 != __last1 {
        _IterOps__ClassicAlgPolicy::iter_swap_4f23(__first1, __first2);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    pair_d6e0::new_283f(__first1, __first2)
}

#[inline]
pub unsafe fn __swap_ranges_b14a(
    mut __first1: *mut SwitchOp_Case,
    __last1: *mut SwitchOp_Case,
    mut __first2: *mut SwitchOp_Case,
) -> pair_Case_ptr_Case_ptr {
    while __first1 != __last1 {
        _IterOps__ClassicAlgPolicy::iter_swap_Case_ptr_ref_Case_ptr_ref(__first1, __first2);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    pair_Case_ptr_Case_ptr::new_Case_ptr_Case_ptr_0(__first1, __first2)
}

#[inline]
pub unsafe fn __swap_ranges_b08e(
    mut __first1: *mut *mut Tree,
    __last1: *mut *mut Tree,
    mut __first2: *mut *mut Tree,
) -> pair_Tree_ptr_ptr_Tree_ptr_ptr {
    while __first1 != __last1 {
        _IterOps__ClassicAlgPolicy::iter_swap_Tree_ptr_ptr_ref_f94d(__first1, __first2);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    pair_Tree_ptr_ptr_Tree_ptr_ptr::new_Tree_ptr_ptr_Tree_ptr_ptr_0(__first1, __first2)
}
