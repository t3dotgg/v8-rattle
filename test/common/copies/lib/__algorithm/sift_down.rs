//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/sift_down.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__utility::pair::pair_i32_i32;
use crate::src::copies::lib::__utility::pair::{pair_i32_u32, pair_u32_u32};
use crate::tools::wasm::module_inspector::{
    InstructionStatistics_Entry, InstructionStatistics_WriteTo_Lambda_148, InstructionStatistics_WriteTo_Lambda_205,
};

#[inline]
pub unsafe fn __sift_down_f08c(
    __first: *mut InstructionStatistics_Entry,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_148,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && InstructionStatistics_WriteTo_Lambda_148::call(
            __comp,
            *__first.offset(child),
            *__first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if InstructionStatistics_WriteTo_Lambda_148::call(__comp, *__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top =
        *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_0_Entry_ptr_ref_117_46a60(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_0_Entry_ptr_ref_117_46a60(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && InstructionStatistics_WriteTo_Lambda_148::call(
                __comp,
                *__first.offset(child),
                *__first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if InstructionStatistics_WriteTo_Lambda_148::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_016c(
    __first: *mut pair_i32_i32,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_205,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && InstructionStatistics_WriteTo_Lambda_205::call(
            __comp,
            pair_i32_u32::new_i32_i32_0(*__first.offset(child)),
            pair_i32_u32::new_i32_i32_0(*__first.offset(child.wrapping_add(1))),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if InstructionStatistics_WriteTo_Lambda_205::call(
        __comp,
        pair_i32_u32::new_i32_i32_0(*__first.offset(child)),
        pair_i32_u32::new_i32_i32_0(*__first.offset(__start)),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top = *_IterOps__ClassicAlgPolicy::__iter_move_pair_i32_i32_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_i32_ptr_0(__first.offset(child)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && InstructionStatistics_WriteTo_Lambda_205::call(
                __comp,
                pair_i32_u32::new_i32_i32_0(*__first.offset(child)),
                pair_i32_u32::new_i32_i32_0(*__first.offset(child.wrapping_add(1))),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if InstructionStatistics_WriteTo_Lambda_205::call(
            __comp,
            pair_i32_u32::new_i32_i32_0(*__first.offset(child)),
            pair_i32_u32::new_i32_i32_0(top),
        ) {
            break;
        }
    }
    pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __sift_down_078c(
    __first: *mut pair_u32_u32,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(
            rt::same_bytes(*__first.offset(child)),
            rt::same_bytes(*__first.offset(child.wrapping_add(1))),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(rt::same_bytes(*__first.offset(child)), rt::same_bytes(*__first.offset(__start))) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top = *_IterOps__ClassicAlgPolicy::__iter_move_pair_u32_u32_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        pair_u32_u32::__Cr_op_assign_pair_u32_u32_ref_7f1e1(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_pair_u32_u32_ptr_0(__first.offset(child)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                rt::same_bytes(*__first.offset(child)),
                rt::same_bytes(*__first.offset(child.wrapping_add(1))),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if rt::known(*__comp)(rt::same_bytes(*__first.offset(child)), rt::same_bytes(top)) {
            break;
        }
    }
    pair_u32_u32::__Cr_op_assign_pair_u32_u32_ref_7f1e1(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __floyd_sift_down_bd4d(
    __first: *mut InstructionStatistics_Entry,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_148,
    __len: isize,
) -> *mut InstructionStatistics_Entry {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && InstructionStatistics_WriteTo_Lambda_148::call(__comp, *child_i, *child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_ref_0_Entry_ptr_ref_117_d7525(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_ce16(
    __first: *mut pair_i32_i32,
    __comp: *mut InstructionStatistics_WriteTo_Lambda_205,
    __len: isize,
) -> *mut pair_i32_i32 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && InstructionStatistics_WriteTo_Lambda_205::call(
                __comp,
                pair_i32_u32::new_i32_i32_0(*child_i),
                pair_i32_u32::new_i32_i32_0(*child_i.add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_3dc85(
            hole,
            _IterOps__ClassicAlgPolicy::__iter_move_pair_i32_i32_ptr_ref_0(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_9e70(
    __first: *mut pair_u32_u32,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    __len: isize,
) -> *mut pair_u32_u32 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(rt::same_bytes(*child_i), rt::same_bytes(*child_i.add(1)))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        pair_u32_u32::__Cr_op_assign_pair_u32_u32_ref_7f1e1(
            hole,
            _IterOps__ClassicAlgPolicy::__iter_move_pair_u32_u32_ptr_ref_0(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}
