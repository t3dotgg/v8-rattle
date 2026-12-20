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
use crate::lib::__utility::pair::pair;
use crate::lib::string::string;
use crate::src::d8::d8::Counter;

#[inline]
pub unsafe fn __sift_up_97f4(
    __first: *mut pair<string, *mut Counter>,
    mut __last: *mut pair<string, *mut Counter>,
    __comp: *mut __Cr___less_9257e,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let a_1 = ptr as *const pair<string, *mut Counter>;
        __last = __last.sub(1);
        let a_2 = __last as *const pair<string, *mut Counter>;
        if (*__comp).call_e7a7(a_1, a_2) {
            rt::local!(t, pair<string, *mut Counter>);
            pair::<string, *mut Counter>::__Cr_ctor_T_4273f(
                t,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<string, *mut Counter>>(__last),
            );
            let ___t = rt::guard(t);
            loop {
                pair::<string, *mut Counter>::__Cr_op_assign_T_c1b97(
                    __last,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<string, *mut Counter>>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).call_e7a7(ptr, t) {
                    break;
                }
            }
            pair::<string, *mut Counter>::__Cr_op_assign_T_c1b97(__last, t);
        }
    }
}
