//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/push_heap.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::string::basic_string;
use crate::src::torque::types::ObjectSlotKind;

#[inline]
pub unsafe fn __sift_up_dde2(
    __first: *mut basic_string<i8>,
    mut __last: *mut basic_string<i8>,
    __comp: *mut __Cr___less_9257e,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let a_1 = ptr as *const basic_string<i8>;
        __last = __last.sub(1);
        let a_2 = __last as *const basic_string<i8>;
        if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(a_1, a_2) {
            rt::local!(t, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
                t,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(__last),
            );
            let _t = rt::guard(t);
            loop {
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                    __last,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_610a3(ptr, t) {
                    break;
                }
            }
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(__last, t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_8d84(
    __first: *mut ObjectSlotKind,
    mut __last: *mut ObjectSlotKind,
    __comp: *mut __Cr___less_9257e,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p_1 = ptr as *const ObjectSlotKind;
        __last = __last.sub(1);
        let p_2 = __last as *const ObjectSlotKind;
        if (*__comp).__Cr_call_T_T_const_42_177b5(*p_1, *p_2) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectSlotKind>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectSlotKind>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).__Cr_call_T_T_const_42_177b5(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}
