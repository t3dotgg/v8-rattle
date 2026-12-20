//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/sift_down.h

use crate::lib::__algorithm::comp::__less;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::src::objects::tagged::Tagged_Object;
use crate::test_::unittests::copies::lib::__utility::pair::pair_string_Regexp_ptr;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_BuildEntireDFA_Lambda_322, RegexpDFA_State_StateTransition,
};
use crate::third_party::re2::src::re2::set::RE2_Set_Compile_Lambda;
use crate::third_party::re2::src::re2::sparse_array::SparseArray_i32_IndexValue;

#[inline]
pub unsafe fn __sift_down_15cd(
    __first: *mut RegexpDFA_State_StateTransition,
    __comp: *mut RegexpDFA_BuildEntireDFA_Lambda_322,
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
        && RegexpDFA_BuildEntireDFA_Lambda_322::call(
            __comp,
            __first.offset(child),
            __first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, __first.offset(child), __first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top = RegexpDFA_State_StateTransition::new(_IterOps__ClassicAlgPolicy::__iter_move_StateTransition_ptr_0(
        __first.offset(__start),
    ));
    let ___top = rt::guard(&raw mut top);
    loop {
        // we are not in heap-order, swap the parent with its largest child
        RegexpDFA_State_StateTransition::op_assign(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_StateTransition_ptr_0(__first.offset(child)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && RegexpDFA_BuildEntireDFA_Lambda_322::call(
                __comp,
                __first.offset(child),
                __first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, __first.offset(child), &raw const top) {
            break;
        }
    }
    RegexpDFA_State_StateTransition::op_assign(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __sift_down_a1e6(
    __first: *mut pair_string_Regexp_ptr,
    __comp: *mut RE2_Set_Compile_Lambda,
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
        && RE2_Set_Compile_Lambda::call(__comp, __first.offset(child), __first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if RE2_Set_Compile_Lambda::call(__comp, __first.offset(child), __first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top = rt::room!(pair_string_Regexp_ptr);
    pair_string_Regexp_ptr::ctor(
        &raw mut top,
        _IterOps__ClassicAlgPolicy::__iter_move_pair_string_Regexp_ptr_ptr_0(__first.offset(__start)),
    );
    let ___top = rt::guard(&raw mut top);
    loop {
        // we are not in heap-order, swap the parent with its largest child
        pair_string_Regexp_ptr::op_assign(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_pair_string_Regexp_ptr_ptr_0(__first.offset(child)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && RE2_Set_Compile_Lambda::call(__comp, __first.offset(child), __first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if RE2_Set_Compile_Lambda::call(__comp, __first.offset(child), &raw const top) {
            break;
        }
    }
    pair_string_Regexp_ptr::op_assign(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __sift_down_2652(
    __first: *mut SparseArray_i32_IndexValue,
    __comp: *mut Option<unsafe fn(*const SparseArray_i32_IndexValue, *const SparseArray_i32_IndexValue) -> bool>,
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
    if child.wrapping_add(1) < __len && rt::known(*__comp)(__first.offset(child), __first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(__first.offset(child), __first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_IndexValue_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_IndexValue_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(__first.offset(child), __first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if rt::known(*__comp)(__first.offset(child), &raw const top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_c7ec(__first: *mut SnapshotScopeId, __comp: *mut __less, __len: isize, mut __start: isize) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp)
            .call_SnapshotScopeId_SnapshotScopeId(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).call_SnapshotScopeId_SnapshotScopeId(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_SnapshotScopeId_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__iter_move_SnapshotScopeId_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp)
                .call_SnapshotScopeId_SnapshotScopeId(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if (*__comp).call_SnapshotScopeId_SnapshotScopeId(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_d60c(__first: *mut Tagged_Object, __comp: *mut __less, __len: isize, mut __start: isize) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).call_Tagged_Object_Tagged_Object(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).call_Tagged_Object_Tagged_Object(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_Tagged_Object_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_Tagged_Object_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp)
                .call_Tagged_Object_Tagged_Object(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if (*__comp).call_Tagged_Object_Tagged_Object(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __floyd_sift_down_3483(
    __first: *mut RegexpDFA_State_StateTransition,
    __comp: *mut RegexpDFA_BuildEntireDFA_Lambda_322,
    __len: isize,
) -> *mut RegexpDFA_State_StateTransition {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, child_i, child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        RegexpDFA_State_StateTransition::op_assign(
            hole,
            _IterOps__ClassicAlgPolicy::__iter_move_StateTransition_ptr_ref_0(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_b3f5(
    __first: *mut pair_string_Regexp_ptr,
    __comp: *mut RE2_Set_Compile_Lambda,
    __len: isize,
) -> *mut pair_string_Regexp_ptr {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && RE2_Set_Compile_Lambda::call(__comp, child_i, child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        pair_string_Regexp_ptr::op_assign(
            hole,
            _IterOps__ClassicAlgPolicy::__iter_move_pair_string_Regexp_ptr_ptr_ref_0(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_4500(
    __first: *mut SparseArray_i32_IndexValue,
    __comp: *mut Option<unsafe fn(*const SparseArray_i32_IndexValue, *const SparseArray_i32_IndexValue) -> bool>,
    __len: isize,
) -> *mut SparseArray_i32_IndexValue {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(child_i, child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_IndexValue_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_4362(
    __first: *mut SnapshotScopeId,
    __comp: *mut __less,
    __len: isize,
) -> *mut SnapshotScopeId {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call_SnapshotScopeId_SnapshotScopeId(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_SnapshotScopeId_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_9692(
    __first: *mut Tagged_Object,
    __comp: *mut __less,
    __len: isize,
) -> *mut Tagged_Object {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call_Tagged_Object_Tagged_Object(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_Tagged_Object_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}
