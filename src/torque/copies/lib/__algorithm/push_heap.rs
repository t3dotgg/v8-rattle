//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/push_heap.h

use crate::lib::__algorithm::comp::__less;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::string::string;
use crate::src::torque::types::ObjectSlotKind;

#[inline]
pub unsafe fn __sift_up_dde2(__first: *mut string, mut __last: *mut string, __comp: *mut __less, mut __len: isize) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut string = __first.offset(__len);
        let a_1 = ptr as *const string;
        __last = __last.sub(1);
        let a_2 = __last as *const string;
        if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(a_1, a_2) {
            let mut t = rt::room!(string);
            string::__Cr_ctor_string_ref_c350e(
                &raw mut t,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_string_ptr_ref_0_string_ptr_ref_117_b7a65(__last),
            );
            let ___t = rt::guard(&raw mut t);
            loop {
                string::__Cr_op_assign_string_ref_7549b(
                    __last,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_string_ptr_ref_0_string_ptr_ref_117_b7a65(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(ptr, &raw const t) {
                    break;
                }
            }
            string::__Cr_op_assign_string_ref_7549b(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_8d84(
    __first: *mut ObjectSlotKind,
    mut __last: *mut ObjectSlotKind,
    __comp: *mut __less,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut ObjectSlotKind = __first.offset(__len);
        let p_1 = ptr as *const ObjectSlotKind;
        __last = __last.sub(1);
        let p_2 = __last as *const ObjectSlotKind;
        if (*__comp).call_ObjectSlotKind_ObjectSlotKind(*p_1, *p_2) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_ObjectSlotKind_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_ObjectSlotKind_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).call_ObjectSlotKind_ObjectSlotKind(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}
