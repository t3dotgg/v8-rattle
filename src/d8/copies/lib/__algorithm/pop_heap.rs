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
use crate::lib::__algorithm::comp::__less;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::src::d8::copies::lib::__algorithm::push_heap::__sift_up_97f4;
use crate::src::d8::copies::lib::__algorithm::sift_down::__floyd_sift_down_85e6;
use crate::src::d8::copies::lib::__utility::pair::pair_string_Counter_ptr;

#[inline]
pub unsafe fn __pop_heap_711a(
    __first: *mut pair_string_Counter_ptr,
    mut __last: *mut pair_string_Counter_ptr,
    __comp: *mut __less,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut __less = __comp;
    if __len > 1 {
        let mut top = rt::room!(pair_string_Counter_ptr);
        pair_string_Counter_ptr::ctor(&raw mut top, _IterOps__ClassicAlgPolicy::__iter_move_8a3b(__first));
        let ___top = rt::guard(&raw mut top);
        let mut hole = __floyd_sift_down_85e6(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            pair_string_Counter_ptr::op_assign(hole, &raw mut top);
        } else {
            pair_string_Counter_ptr::op_assign(hole, _IterOps__ClassicAlgPolicy::__iter_move_8a3b(__last));
            hole = hole.add(1);
            pair_string_Counter_ptr::op_assign(__last, &raw mut top);
            __sift_up_97f4(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}
