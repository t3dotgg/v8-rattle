//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/rotate.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::iterator_traits::random_access_iterator_tag;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::copies::lib::__algorithm::move_::{__move_085f, __move_816d, __move_8738, __move_8edb, __move_fb96};
use crate::src::copies::lib::__algorithm::move_backward::{
    __move_backward_2b57, __move_backward_9016, __move_backward_9799, __move_backward_9c6b, __move_backward_bbb4,
};
use crate::src::copies::lib::__algorithm::swap_ranges::{
    __swap_ranges_2595, __swap_ranges_89a2, __swap_ranges_b08e, __swap_ranges_b14a, __swap_ranges_b59e,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_0d59, __wrap_iter_CaseInfo_ptr, __wrap_iter_WasmExport_ptr, __wrap_iter_ed40,
    op_eq___wrap_iter_0d59_ref, op_eq___wrap_iter_CaseInfo_ptr_ref, op_eq___wrap_iter_WasmExport_ptr_ref,
    op_eq___wrap_iter_ed40_ref,
};
use crate::src::copies::lib::__utility::pair::{
    pair_2cb7, pair_Case_ptr_Case_ptr, pair_Tree_ptr_ptr_Tree_ptr_ptr, pair_baf7, pair_c70e, pair_d6e0, pair_ebaf,
    pair_f8e8, pair_i32_Node_ptr,
};
use crate::src::regexp::regexp_ast::Tree;

#[inline]
pub unsafe fn __rotate_left_ea64(
    __first: __wrap_iter_CaseInfo_ptr,
    __last: __wrap_iter_CaseInfo_ptr,
) -> __wrap_iter_CaseInfo_ptr {
    let tmp = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_CaseInfo_ptr_ref_0(__first);
    let lm1 =
        __move_fb96(_IterOps__ClassicAlgPolicy::next___wrap_iter_CaseInfo_ptr_ref(__first, 1), __last, __first).__out_;
    *lm1.op_deref() = tmp;
    lm1
}

#[inline]
pub unsafe fn __rotate_left_4e56(
    __first: __wrap_iter_WasmExport_ptr,
    __last: __wrap_iter_WasmExport_ptr,
) -> __wrap_iter_WasmExport_ptr {
    let tmp = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_WasmExport_ptr_ref_0(__first);
    let lm1 = __move_816d(_IterOps__ClassicAlgPolicy::next___wrap_iter_WasmExport_ptr_ref(__first, 1), __last, __first)
        .__out_;
    *lm1.op_deref() = tmp;
    lm1
}

#[inline]
pub unsafe fn __rotate_left_d0e7(
    __first: *mut *mut Instruction,
    __last: *mut *mut Instruction,
) -> *mut *mut Instruction {
    let tmp = *_IterOps__ClassicAlgPolicy::__iter_move_Instruction_ptr_ptr_ref_0(__first);
    let lm1 = __move_8edb(_IterOps__ClassicAlgPolicy::next_Instruction_ptr_ptr_ref(__first, 1), __last, __first).__out_;
    *lm1 = tmp;
    lm1
}

#[inline]
pub unsafe fn __rotate_left__ClassicAlgPolicy_Case_ptr(
    __first: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
) -> *mut SwitchOp_Case {
    let tmp = *_IterOps__ClassicAlgPolicy::__iter_move_Case_ptr_ref_0(__first);
    let lm1 = __move_8738(_IterOps__ClassicAlgPolicy::next_Case_ptr_ref(__first, 1), __last, __first).__out_;
    *lm1 = tmp;
    lm1
}

#[inline]
pub unsafe fn __rotate_left__ClassicAlgPolicy_Tree_ptr_ptr(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
) -> *mut *mut Tree {
    let tmp = *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(__first);
    let lm1 = __move_085f(_IterOps__ClassicAlgPolicy::next_Tree_ptr_ptr_ref(__first, 1), __last, __first).__out_;
    *lm1 = tmp;
    lm1
}

#[inline]
pub unsafe fn __rotate_right_5550(
    __first: __wrap_iter_CaseInfo_ptr,
    __last: __wrap_iter_CaseInfo_ptr,
) -> __wrap_iter_CaseInfo_ptr {
    let lm1 = _IterOps__ClassicAlgPolicy::prev___wrap_iter_CaseInfo_ptr_ref(__last, 1);
    let tmp = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_CaseInfo_ptr_ref_0(lm1);
    let fp1 = __move_backward_9799(__first, lm1, __last).__out_;
    *__first.op_deref() = tmp;
    fp1
}

#[inline]
pub unsafe fn __rotate_right_23a8(
    __first: __wrap_iter_WasmExport_ptr,
    __last: __wrap_iter_WasmExport_ptr,
) -> __wrap_iter_WasmExport_ptr {
    let lm1 = _IterOps__ClassicAlgPolicy::prev___wrap_iter_WasmExport_ptr_ref(__last, 1);
    let tmp = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_WasmExport_ptr_ref_0(lm1);
    let fp1 = __move_backward_9016(__first, lm1, __last).__out_;
    *__first.op_deref() = tmp;
    fp1
}

#[inline]
pub unsafe fn __rotate_right_fb7e(
    __first: *mut *mut Instruction,
    __last: *mut *mut Instruction,
) -> *mut *mut Instruction {
    let lm1 = _IterOps__ClassicAlgPolicy::prev_Instruction_ptr_ptr_ref(__last, 1);
    let tmp = *_IterOps__ClassicAlgPolicy::__iter_move_Instruction_ptr_ptr_ref_0(lm1);
    let fp1 = __move_backward_bbb4(__first, lm1, __last).__out_;
    *__first = tmp;
    fp1
}

#[inline]
pub unsafe fn __rotate_right__ClassicAlgPolicy_Case_ptr(
    __first: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
) -> *mut SwitchOp_Case {
    let lm1 = _IterOps__ClassicAlgPolicy::prev_Case_ptr_ref(__last, 1);
    let tmp = *_IterOps__ClassicAlgPolicy::__iter_move_Case_ptr_ref_0(lm1);
    let fp1 = __move_backward_2b57(__first, lm1, __last).__out_;
    *__first = tmp;
    fp1
}

#[inline]
pub unsafe fn __rotate_right__ClassicAlgPolicy_Tree_ptr_ptr(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
) -> *mut *mut Tree {
    let lm1 = _IterOps__ClassicAlgPolicy::prev_Tree_ptr_ptr_ref(__last, 1);
    let tmp = *_IterOps__ClassicAlgPolicy::__iter_move_Tree_ptr_ptr_ref_0(lm1);
    let fp1 = __move_backward_9c6b(__first, lm1, __last).__out_;
    *__first = tmp;
    fp1
}

#[inline]
pub unsafe fn __rotate_forward_7763(
    mut __first: __wrap_iter_0d59,
    mut __middle: __wrap_iter_0d59,
    __last: __wrap_iter_0d59,
) -> __wrap_iter_0d59 {
    let mut i = __middle;
    loop {
        _IterOps__ClassicAlgPolicy::iter_swap_8924(__first, i);
        __wrap_iter_0d59::op_inc(&raw mut __first);
        let p_1 = __wrap_iter_0d59::op_inc(&raw mut i) as *const __wrap_iter_0d59;
        if op_eq___wrap_iter_0d59_ref(*p_1, __last) {
            break;
        }
        if op_eq___wrap_iter_0d59_ref(__first, __middle) {
            __middle = i;
        }
    }
    let r = __first;
    if !op_eq___wrap_iter_0d59_ref(__first, __middle) {
        i = __middle;
        loop {
            _IterOps__ClassicAlgPolicy::iter_swap_8924(__first, i);
            __wrap_iter_0d59::op_inc(&raw mut __first);
            let p_3 = __wrap_iter_0d59::op_inc(&raw mut i) as *const __wrap_iter_0d59;
            if op_eq___wrap_iter_0d59_ref(*p_3, __last) {
                if op_eq___wrap_iter_0d59_ref(__first, __middle) {
                    break;
                }
                i = __middle;
            } else if op_eq___wrap_iter_0d59_ref(__first, __middle) {
                __middle = i;
            }
        }
    }
    r
}

#[inline]
pub unsafe fn __rotate_forward_323a(
    mut __first: __wrap_iter_ed40,
    mut __middle: __wrap_iter_ed40,
    __last: __wrap_iter_ed40,
) -> __wrap_iter_ed40 {
    let mut i = __middle;
    loop {
        _IterOps__ClassicAlgPolicy::iter_swap_c381(__first, i);
        __wrap_iter_ed40::op_inc(&raw mut __first);
        let p_1 = __wrap_iter_ed40::op_inc(&raw mut i) as *const __wrap_iter_ed40;
        if op_eq___wrap_iter_ed40_ref(*p_1, __last) {
            break;
        }
        if op_eq___wrap_iter_ed40_ref(__first, __middle) {
            __middle = i;
        }
    }
    let r = __first;
    if !op_eq___wrap_iter_ed40_ref(__first, __middle) {
        i = __middle;
        loop {
            _IterOps__ClassicAlgPolicy::iter_swap_c381(__first, i);
            __wrap_iter_ed40::op_inc(&raw mut __first);
            let p_3 = __wrap_iter_ed40::op_inc(&raw mut i) as *const __wrap_iter_ed40;
            if op_eq___wrap_iter_ed40_ref(*p_3, __last) {
                if op_eq___wrap_iter_ed40_ref(__first, __middle) {
                    break;
                }
                i = __middle;
            } else if op_eq___wrap_iter_ed40_ref(__first, __middle) {
                __middle = i;
            }
        }
    }
    r
}

#[inline]
pub unsafe fn __rotate_forward_1040(
    mut __first: *mut pair_i32_Node_ptr,
    mut __middle: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
) -> *mut pair_i32_Node_ptr {
    let mut i = __middle;
    loop {
        _IterOps__ClassicAlgPolicy::iter_swap_8d17(__first, i);
        __first = __first.add(1);
        i = i.add(1);
        if i == __last {
            break;
        }
        if __first == __middle {
            __middle = i;
        }
    }
    let r = __first;
    if __first != __middle {
        i = __middle;
        loop {
            _IterOps__ClassicAlgPolicy::iter_swap_8d17(__first, i);
            __first = __first.add(1);
            i = i.add(1);
            if i == __last {
                if __first == __middle {
                    break;
                }
                i = __middle;
            } else if __first == __middle {
                __middle = i;
            }
        }
    }
    r
}

#[inline]
pub unsafe fn __rotate_random_access_af40(
    mut __first: __wrap_iter_CaseInfo_ptr,
    __middle: __wrap_iter_CaseInfo_ptr,
    __sent: __wrap_iter_CaseInfo_ptr,
) -> __wrap_iter_CaseInfo_ptr {
    let mut left = _IterOps__ClassicAlgPolicy::distance___wrap_iter_CaseInfo_ptr(__first, __middle);
    let mut right = _IterOps__ClassicAlgPolicy::distance___wrap_iter_CaseInfo_ptr(__middle, __sent);
    let last: __wrap_iter_CaseInfo_ptr = __first.op_add(right);
    let mut min_len: isize = left.min(right);
    while min_len > 0 {
        if left <= right {
            loop {
                __swap_ranges_89a2(__first, __first.op_add(left), __first.op_add(left));
                __wrap_iter_CaseInfo_ptr::op_add_assign(&raw mut __first, left);
                right = right.wrapping_sub(left);
                if left > right {
                    break;
                }
            }
            min_len = right;
        } else {
            loop {
                __swap_ranges_89a2(
                    __first.op_add(left.wrapping_sub(right)),
                    __first.op_add(left),
                    __first.op_add(left),
                );
                left = left.wrapping_sub(right);
                if left <= right {
                    break;
                }
            }
            min_len = left;
        }
    }
    last
}

#[inline]
pub unsafe fn __rotate_random_access_4d67(
    mut __first: __wrap_iter_WasmExport_ptr,
    __middle: __wrap_iter_WasmExport_ptr,
    __sent: __wrap_iter_WasmExport_ptr,
) -> __wrap_iter_WasmExport_ptr {
    let mut left = _IterOps__ClassicAlgPolicy::distance___wrap_iter_WasmExport_ptr(__first, __middle);
    let mut right = _IterOps__ClassicAlgPolicy::distance___wrap_iter_WasmExport_ptr(__middle, __sent);
    let last: __wrap_iter_WasmExport_ptr = __first.op_add(right);
    let mut min_len: isize = left.min(right);
    while min_len > 0 {
        if left <= right {
            loop {
                __swap_ranges_2595(__first, __first.op_add(left), __first.op_add(left));
                __wrap_iter_WasmExport_ptr::op_add_assign(&raw mut __first, left);
                right = right.wrapping_sub(left);
                if left > right {
                    break;
                }
            }
            min_len = right;
        } else {
            loop {
                __swap_ranges_2595(
                    __first.op_add(left.wrapping_sub(right)),
                    __first.op_add(left),
                    __first.op_add(left),
                );
                left = left.wrapping_sub(right);
                if left <= right {
                    break;
                }
            }
            min_len = left;
        }
    }
    last
}

#[inline]
pub unsafe fn __rotate_random_access_16cd(
    mut __first: *mut *mut Instruction,
    __middle: *mut *mut Instruction,
    __sent: *mut *mut Instruction,
) -> *mut *mut Instruction {
    let mut left = _IterOps__ClassicAlgPolicy::distance_Instruction_ptr_ptr(__first, __middle);
    let mut right = _IterOps__ClassicAlgPolicy::distance_Instruction_ptr_ptr(__middle, __sent);
    let last: *mut *mut Instruction = __first.offset(right);
    let mut min_len: isize = left.min(right);
    while min_len > 0 {
        if left <= right {
            loop {
                __swap_ranges_b59e(__first, __first.offset(left), __first.offset(left));
                __first = __first.offset(left);
                right = right.wrapping_sub(left);
                if left > right {
                    break;
                }
            }
            min_len = right;
        } else {
            loop {
                __swap_ranges_b59e(
                    __first.offset(left.wrapping_sub(right)),
                    __first.offset(left),
                    __first.offset(left),
                );
                left = left.wrapping_sub(right);
                if left <= right {
                    break;
                }
            }
            min_len = left;
        }
    }
    last
}

#[inline]
pub unsafe fn __rotate_random_access_3c57(
    mut __first: *mut SwitchOp_Case,
    __middle: *mut SwitchOp_Case,
    __sent: *mut SwitchOp_Case,
) -> *mut SwitchOp_Case {
    let mut left = _IterOps__ClassicAlgPolicy::distance_Case_ptr(__first, __middle);
    let mut right = _IterOps__ClassicAlgPolicy::distance_Case_ptr(__middle, __sent);
    let last: *mut SwitchOp_Case = __first.offset(right);
    let mut min_len: isize = left.min(right);
    while min_len > 0 {
        if left <= right {
            loop {
                __swap_ranges_b14a(__first, __first.offset(left), __first.offset(left));
                __first = __first.offset(left);
                right = right.wrapping_sub(left);
                if left > right {
                    break;
                }
            }
            min_len = right;
        } else {
            loop {
                __swap_ranges_b14a(
                    __first.offset(left.wrapping_sub(right)),
                    __first.offset(left),
                    __first.offset(left),
                );
                left = left.wrapping_sub(right);
                if left <= right {
                    break;
                }
            }
            min_len = left;
        }
    }
    last
}

#[inline]
pub unsafe fn __rotate_random_access_077f(
    mut __first: *mut *mut Tree,
    __middle: *mut *mut Tree,
    __sent: *mut *mut Tree,
) -> *mut *mut Tree {
    let mut left = _IterOps__ClassicAlgPolicy::distance_Tree_ptr_ptr(__first, __middle);
    let mut right = _IterOps__ClassicAlgPolicy::distance_Tree_ptr_ptr(__middle, __sent);
    let last: *mut *mut Tree = __first.offset(right);
    let mut min_len: isize = left.min(right);
    while min_len > 0 {
        if left <= right {
            loop {
                __swap_ranges_b08e(__first, __first.offset(left), __first.offset(left));
                __first = __first.offset(left);
                right = right.wrapping_sub(left);
                if left > right {
                    break;
                }
            }
            min_len = right;
        } else {
            loop {
                __swap_ranges_b08e(
                    __first.offset(left.wrapping_sub(right)),
                    __first.offset(left),
                    __first.offset(left),
                );
                left = left.wrapping_sub(right);
                if left <= right {
                    break;
                }
            }
            min_len = left;
        }
    }
    last
}

#[inline]
pub unsafe fn __rotate_impl_92ac(
    __first: __wrap_iter_0d59,
    __middle: __wrap_iter_0d59,
    __last: __wrap_iter_0d59,
    p4: random_access_iterator_tag,
) -> __wrap_iter_0d59 {
    __rotate_forward_7763(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate_impl_2ca9(
    __first: __wrap_iter_ed40,
    __middle: __wrap_iter_ed40,
    __last: __wrap_iter_ed40,
    p4: random_access_iterator_tag,
) -> __wrap_iter_ed40 {
    __rotate_forward_323a(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate_impl_38a9(
    __first: __wrap_iter_CaseInfo_ptr,
    __middle: __wrap_iter_CaseInfo_ptr,
    __last: __wrap_iter_CaseInfo_ptr,
    p4: random_access_iterator_tag,
) -> __wrap_iter_CaseInfo_ptr {
    if op_eq___wrap_iter_CaseInfo_ptr_ref(
        _IterOps__ClassicAlgPolicy::next___wrap_iter_CaseInfo_ptr_ref(__first, 1),
        __middle,
    ) {
        return __rotate_left_ea64(__first, __last);
    }
    if op_eq___wrap_iter_CaseInfo_ptr_ref(
        _IterOps__ClassicAlgPolicy::next___wrap_iter_CaseInfo_ptr_ref(__middle, 1),
        __last,
    ) {
        return __rotate_right_5550(__first, __last);
    }
    __rotate_random_access_af40(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate_impl_501b(
    __first: __wrap_iter_WasmExport_ptr,
    __middle: __wrap_iter_WasmExport_ptr,
    __last: __wrap_iter_WasmExport_ptr,
    p4: random_access_iterator_tag,
) -> __wrap_iter_WasmExport_ptr {
    if op_eq___wrap_iter_WasmExport_ptr_ref(
        _IterOps__ClassicAlgPolicy::next___wrap_iter_WasmExport_ptr_ref(__first, 1),
        __middle,
    ) {
        return __rotate_left_4e56(__first, __last);
    }
    if op_eq___wrap_iter_WasmExport_ptr_ref(
        _IterOps__ClassicAlgPolicy::next___wrap_iter_WasmExport_ptr_ref(__middle, 1),
        __last,
    ) {
        return __rotate_right_23a8(__first, __last);
    }
    __rotate_random_access_4d67(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate_impl_3239(
    __first: *mut pair_i32_Node_ptr,
    __middle: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    p4: random_access_iterator_tag,
) -> *mut pair_i32_Node_ptr {
    __rotate_forward_1040(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate_impl_34f4(
    __first: *mut *mut Instruction,
    __middle: *mut *mut Instruction,
    __last: *mut *mut Instruction,
    p4: random_access_iterator_tag,
) -> *mut *mut Instruction {
    if _IterOps__ClassicAlgPolicy::next_Instruction_ptr_ptr_ref(__first, 1) == __middle {
        return __rotate_left_d0e7(__first, __last);
    }
    if _IterOps__ClassicAlgPolicy::next_Instruction_ptr_ptr_ref(__middle, 1) == __last {
        return __rotate_right_fb7e(__first, __last);
    }
    __rotate_random_access_16cd(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate_impl__ClassicAlgPolicy_Case_ptr(
    __first: *mut SwitchOp_Case,
    __middle: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
    p4: random_access_iterator_tag,
) -> *mut SwitchOp_Case {
    if _IterOps__ClassicAlgPolicy::next_Case_ptr_ref(__first, 1) == __middle {
        return __rotate_left__ClassicAlgPolicy_Case_ptr(__first, __last);
    }
    if _IterOps__ClassicAlgPolicy::next_Case_ptr_ref(__middle, 1) == __last {
        return __rotate_right__ClassicAlgPolicy_Case_ptr(__first, __last);
    }
    __rotate_random_access_3c57(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate_impl__ClassicAlgPolicy_Tree_ptr_ptr(
    __first: *mut *mut Tree,
    __middle: *mut *mut Tree,
    __last: *mut *mut Tree,
    p4: random_access_iterator_tag,
) -> *mut *mut Tree {
    if _IterOps__ClassicAlgPolicy::next_Tree_ptr_ptr_ref(__first, 1) == __middle {
        return __rotate_left__ClassicAlgPolicy_Tree_ptr_ptr(__first, __last);
    }
    if _IterOps__ClassicAlgPolicy::next_Tree_ptr_ptr_ref(__middle, 1) == __last {
        return __rotate_right__ClassicAlgPolicy_Tree_ptr_ptr(__first, __last);
    }
    __rotate_random_access_077f(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate_460b(
    __first: __wrap_iter_0d59,
    __middle: __wrap_iter_0d59,
    __last: __wrap_iter_0d59,
) -> pair_baf7 {
    let last_iter = _IterOps__ClassicAlgPolicy::next_ed4f(__middle, __last);
    if op_eq___wrap_iter_0d59_ref(__first, __middle) {
        return pair_baf7::new_312a(last_iter, last_iter);
    }
    if op_eq___wrap_iter_0d59_ref(__middle, __last) {
        return pair_baf7::new_9949(__first, last_iter);
    }
    let result = __rotate_impl_92ac(__first, __middle, last_iter, rt::zeroed!(random_access_iterator_tag));
    pair_baf7::new_9949(result, last_iter)
}

#[inline]
pub unsafe fn __rotate_bbe3(
    __first: __wrap_iter_ed40,
    __middle: __wrap_iter_ed40,
    __last: __wrap_iter_ed40,
) -> pair_2cb7 {
    let last_iter = _IterOps__ClassicAlgPolicy::next_0cb4(__middle, __last);
    if op_eq___wrap_iter_ed40_ref(__first, __middle) {
        return pair_2cb7::new_4f4e(last_iter, last_iter);
    }
    if op_eq___wrap_iter_ed40_ref(__middle, __last) {
        return pair_2cb7::new_3ff8(__first, last_iter);
    }
    let result = __rotate_impl_2ca9(__first, __middle, last_iter, rt::zeroed!(random_access_iterator_tag));
    pair_2cb7::new_3ff8(result, last_iter)
}

#[inline]
pub unsafe fn __rotate_f7f3(
    __first: __wrap_iter_CaseInfo_ptr,
    __middle: __wrap_iter_CaseInfo_ptr,
    __last: __wrap_iter_CaseInfo_ptr,
) -> pair_c70e {
    let last_iter = _IterOps__ClassicAlgPolicy::next___wrap_iter_CaseInfo_ptr(__middle, __last);
    if op_eq___wrap_iter_CaseInfo_ptr_ref(__first, __middle) {
        return pair_c70e::new_dcb3(last_iter, last_iter);
    }
    if op_eq___wrap_iter_CaseInfo_ptr_ref(__middle, __last) {
        return pair_c70e::new_4761(__first, last_iter);
    }
    let result = __rotate_impl_38a9(__first, __middle, last_iter, rt::zeroed!(random_access_iterator_tag));
    pair_c70e::new_4761(result, last_iter)
}

#[inline]
pub unsafe fn __rotate_7976(
    __first: __wrap_iter_WasmExport_ptr,
    __middle: __wrap_iter_WasmExport_ptr,
    __last: __wrap_iter_WasmExport_ptr,
) -> pair_ebaf {
    let last_iter = _IterOps__ClassicAlgPolicy::next___wrap_iter_WasmExport_ptr(__middle, __last);
    if op_eq___wrap_iter_WasmExport_ptr_ref(__first, __middle) {
        return pair_ebaf::new_fb4d(last_iter, last_iter);
    }
    if op_eq___wrap_iter_WasmExport_ptr_ref(__middle, __last) {
        return pair_ebaf::new_c68e(__first, last_iter);
    }
    let result = __rotate_impl_501b(__first, __middle, last_iter, rt::zeroed!(random_access_iterator_tag));
    pair_ebaf::new_c68e(result, last_iter)
}

#[inline]
pub unsafe fn __rotate_441d(
    __first: *mut pair_i32_Node_ptr,
    __middle: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
) -> pair_f8e8 {
    let last_iter = _IterOps__ClassicAlgPolicy::next_pair_i32_Node_ptr_ptr(__middle, __last);
    if __first == __middle {
        return pair_f8e8::new_4f1b(last_iter, last_iter);
    }
    if __middle == __last {
        return pair_f8e8::new_4f57(__first, last_iter);
    }
    let result = __rotate_impl_3239(__first, __middle, last_iter, rt::zeroed!(random_access_iterator_tag));
    pair_f8e8::new_4f57(result, last_iter)
}

#[inline]
pub unsafe fn __rotate_7f5a(
    __first: *mut *mut Instruction,
    __middle: *mut *mut Instruction,
    __last: *mut *mut Instruction,
) -> pair_d6e0 {
    let last_iter = _IterOps__ClassicAlgPolicy::next_Instruction_ptr_ptr(__middle, __last);
    if __first == __middle {
        return pair_d6e0::new_99a8(last_iter, last_iter);
    }
    if __middle == __last {
        return pair_d6e0::new_283f(__first, last_iter);
    }
    let result = __rotate_impl_34f4(__first, __middle, last_iter, rt::zeroed!(random_access_iterator_tag));
    pair_d6e0::new_283f(result, last_iter)
}

#[inline]
pub unsafe fn __rotate_5703(
    __first: *mut SwitchOp_Case,
    __middle: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
) -> pair_Case_ptr_Case_ptr {
    let last_iter = _IterOps__ClassicAlgPolicy::next_Case_ptr(__middle, __last);
    if __first == __middle {
        return pair_Case_ptr_Case_ptr::new_Case_ptr_ref_Case_ptr_ref_0(last_iter, last_iter);
    }
    if __middle == __last {
        return pair_Case_ptr_Case_ptr::new_Case_ptr_Case_ptr_0(__first, last_iter);
    }
    let result =
        __rotate_impl__ClassicAlgPolicy_Case_ptr(__first, __middle, last_iter, rt::zeroed!(random_access_iterator_tag));
    pair_Case_ptr_Case_ptr::new_Case_ptr_Case_ptr_0(result, last_iter)
}

#[inline]
pub unsafe fn __rotate_c43a(
    __first: *mut *mut Tree,
    __middle: *mut *mut Tree,
    __last: *mut *mut Tree,
) -> pair_Tree_ptr_ptr_Tree_ptr_ptr {
    let last_iter = _IterOps__ClassicAlgPolicy::next_Tree_ptr_ptr(__middle, __last);
    if __first == __middle {
        return pair_Tree_ptr_ptr_Tree_ptr_ptr::new_Tree_ptr_ptr_ref_1b8d(last_iter, last_iter);
    }
    if __middle == __last {
        return pair_Tree_ptr_ptr_Tree_ptr_ptr::new_Tree_ptr_ptr_Tree_ptr_ptr_0(__first, last_iter);
    }
    let result = __rotate_impl__ClassicAlgPolicy_Tree_ptr_ptr(
        __first,
        __middle,
        last_iter,
        rt::zeroed!(random_access_iterator_tag),
    );
    pair_Tree_ptr_ptr_Tree_ptr_ptr::new_Tree_ptr_ptr_Tree_ptr_ptr_0(result, last_iter)
}

#[inline]
pub unsafe fn rotate_Instruction_ptr_ptr(
    __first: *mut *mut Instruction,
    __middle: *mut *mut Instruction,
    __last: *mut *mut Instruction,
) -> *mut *mut Instruction {
    __rotate_7f5a(__first, __middle, __last).first
}
