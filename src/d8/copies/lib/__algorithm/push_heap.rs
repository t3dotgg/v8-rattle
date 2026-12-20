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
use crate::src::d8::copies::lib::__utility::pair::pair_string_Counter_ptr;

#[inline]
pub unsafe fn __sift_up_97f4(
    __first: *mut pair_string_Counter_ptr,
    mut __last: *mut pair_string_Counter_ptr,
    __comp: *mut __less,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut pair_string_Counter_ptr = __first.offset(__len);
        let a_1 = ptr as *const pair_string_Counter_ptr;
        __last = __last.sub(1);
        let a_2 = __last as *const pair_string_Counter_ptr;
        if (*__comp).call_e7a7(a_1, a_2) {
            let mut t = rt::room!(pair_string_Counter_ptr);
            pair_string_Counter_ptr::ctor(&raw mut t, _IterOps__ClassicAlgPolicy::__iter_move_8a3b(__last));
            let ___t = rt::guard(&raw mut t);
            loop {
                pair_string_Counter_ptr::op_assign(__last, _IterOps__ClassicAlgPolicy::__iter_move_8a3b(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).call_e7a7(ptr, &raw const t) {
                    break;
                }
            }
            pair_string_Counter_ptr::op_assign(__last, &raw mut t);
        }
    }
}
