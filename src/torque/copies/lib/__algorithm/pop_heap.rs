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
use crate::lib::string::basic_string;
use crate::src::torque::copies::lib::__algorithm::push_heap::{__sift_up_8d84, __sift_up_dde2};
use crate::src::torque::copies::lib::__algorithm::sift_down::{__floyd_sift_down_5f21, __floyd_sift_down_7922};
use crate::src::torque::types::ObjectSlotKind;

#[inline]
pub unsafe fn __pop_heap_b086(
    __first: *mut basic_string<i8>,
    mut __last: *mut basic_string<i8>,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        rt::local!(top, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            top,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(__first),
        );
        let _top = rt::guard(top); // create a hole at __first
        let mut hole: *mut basic_string<i8> = __floyd_sift_down_7922(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(hole, top);
        } else {
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                hole,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(__last),
            );
            hole = hole.add(1);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(__last, top);
            __sift_up_dde2(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_13c8(
    __first: *mut ObjectSlotKind,
    mut __last: *mut ObjectSlotKind,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectSlotKind>(__first); // create a hole at __first
        let mut hole: *mut ObjectSlotKind = __floyd_sift_down_5f21(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectSlotKind>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_8d84(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}
