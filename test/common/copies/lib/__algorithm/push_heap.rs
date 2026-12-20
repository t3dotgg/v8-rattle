//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/push_heap.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__utility::pair::pair_i32_i32;
use crate::src::copies::lib::__utility::pair::{pair_i32_u32, pair_u32_u32};
use crate::tools::wasm::module_inspector::{
    InstructionStatistics_Entry, InstructionStatistics_WriteTo_Lambda_148, InstructionStatistics_WriteTo_Lambda_205,
};

#[inline]
pub unsafe fn __sift_up_5d46(
    __first: *mut InstructionStatistics_Entry,
    mut __last: *mut InstructionStatistics_Entry,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_148,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut InstructionStatistics_Entry = __first.offset(__len);
        let p_1 = ptr as *const InstructionStatistics_Entry;
        __last = __last.sub(1);
        let p_2 = __last as *const InstructionStatistics_Entry;
        if InstructionStatistics_WriteTo_Lambda_148::call(__comp, *p_1, *p_2) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_ref_0_Entry_ptr_ref_117_d7525(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_ref_0_Entry_ptr_ref_117_d7525(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !InstructionStatistics_WriteTo_Lambda_148::call(__comp, *ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_828c(
    __first: *mut pair_i32_i32,
    mut __last: *mut pair_i32_i32,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_205,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut pair_i32_i32 = __first.offset(__len);
        if InstructionStatistics_WriteTo_Lambda_205::call(
            __comp,
            pair_i32_u32::new_i32_i32_0(*ptr),
            pair_i32_u32::new_i32_i32_0(*{
                __last = __last.sub(1);
                __last
            }),
        ) {
            let mut t = *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_i32_ptr_ref_0(__last);
            loop {
                pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
                    __last,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_i32_ptr_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !InstructionStatistics_WriteTo_Lambda_205::call(
                    __comp,
                    pair_i32_u32::new_i32_i32_0(*ptr),
                    pair_i32_u32::new_i32_i32_0(t),
                ) {
                    break;
                }
            }
            pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_5d22(
    __first: *mut pair_u32_u32,
    mut __last: *mut pair_u32_u32,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut pair_u32_u32 = __first.offset(__len);
        if rt::known(*__comp)(
            rt::same_bytes(*ptr),
            rt::same_bytes(*{
                __last = __last.sub(1);
                __last
            }),
        ) {
            let mut t = *_IterOps__ClassicAlgPolicy::__iter_move_pair_u32_u32_ptr_ref_0(__last);
            loop {
                pair_u32_u32::__Cr_op_assign_pair_u32_u32_ref_7f1e1(
                    __last,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_u32_u32_ptr_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(rt::same_bytes(*ptr), rt::same_bytes(t)) {
                    break;
                }
            }
            pair_u32_u32::__Cr_op_assign_pair_u32_u32_ref_7f1e1(__last, &raw mut t);
        }
    }
}
