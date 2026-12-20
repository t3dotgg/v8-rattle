//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/pop_heap.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__utility::pair::pair;
use crate::lib::string::string;
use crate::src::d8::copies::lib::__algorithm::push_heap::__sift_up_97f4;
use crate::src::d8::copies::lib::__algorithm::sift_down::__floyd_sift_down_85e6;
use crate::src::d8::d8::Counter;

#[inline]
pub unsafe fn __pop_heap_711a(
    __first: *mut pair<string, *mut Counter>,
    mut __last: *mut pair<string, *mut Counter>,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        rt::local!(top, pair<string, *mut Counter>);
        pair::<string, *mut Counter>::__Cr_ctor_T_4273f(
            top,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<string, *mut Counter>>(__first),
        );
        let _top = rt::guard(top); // create a hole at __first
        let mut hole = __floyd_sift_down_85e6(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            pair::<string, *mut Counter>::__Cr_op_assign_T_c1b97(hole, top);
        } else {
            pair::<string, *mut Counter>::__Cr_op_assign_T_c1b97(
                hole,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<string, *mut Counter>>(__last),
            );
            hole = hole.add(1);
            pair::<string, *mut Counter>::__Cr_op_assign_T_c1b97(__last, top);
            __sift_up_97f4(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}
