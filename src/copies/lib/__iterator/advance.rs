// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/advance.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__iterator::advance::{
    __Cr___advance_T_isize_bidirectional_iterator_tag_46_a219b,
    __Cr___advance_T_isize_random_access_iterator_tag_57_4316f, ranges___advance,
};
use crate::lib::__iterator::iterator_traits::{bidirectional_iterator_tag, input_iterator_tag, random_access_iterator_tag};
use crate::lib::__ranges::iota_view::iota_view_i32_i32___iterator;
use crate::lib::__tree::{
    __tree_const_iterator_3e30, __tree_const_iterator_bc52, __tree_node_StoreLoadInfo_StoreOp_void_ptr,
};
use crate::lib::__utility::pair::pair_const_u32_SmallVector_u8_8;
use crate::lib::deque::__deque_iterator_fe89;
use crate::lib::map::__map_const_iterator;
use crate::src::codegen::handler_table::HandlerTable_LookupReturn_Iterator_;
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::turboshaft::operations::StoreOp;
use crate::src::compiler::turboshaft::wasm_revec_reducer::StoreLoadInfo;
use crate::third_party::abseil_cpp::absl::container::internal::btree::{btree_iterator, btree_node_c0b6};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_FlatHashSetPolicy_i32_iterator;

#[inline]
pub unsafe fn __advance_iterator(
    __i: *mut raw_hash_set_FlatHashSetPolicy_i32_iterator,
    mut __n: isize,
    p3: input_iterator_tag,
) {
    while __n > 0 {
        raw_hash_set_FlatHashSetPolicy_i32_iterator::op_inc(__i);
        __n -= 1;
    }
}

#[inline]
pub unsafe fn __advance_5f7a(
    __i: *mut btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) {
    if __n >= 0 {
        while __n > 0 {
            btree_iterator::<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>::container_internal_op_inc_4d836(__i);
            __n -= 1;
        }
    } else {
        while __n < 0 {
            btree_iterator::<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>::op_dec(__i);
            __n += 1;
        }
    }
}

#[inline]
pub unsafe fn __advance_4b9c(
    __i: *mut __map_const_iterator<__tree_const_iterator_bc52>,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) {
    if __n >= 0 {
        while __n > 0 {
            __map_const_iterator::<__tree_const_iterator_bc52>::op_inc(__i);
            __n -= 1;
        }
    } else {
        while __n < 0 {
            __map_const_iterator::<__tree_const_iterator_bc52>::op_dec(__i);
            __n += 1;
        }
    }
}

#[inline]
pub unsafe fn __advance_Iterator_(
    __i: *mut HandlerTable_LookupReturn_Iterator_,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    HandlerTable_LookupReturn_Iterator_::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_5d7e(__i: *mut __deque_iterator_fe89, __n: isize, p3: random_access_iterator_tag) {
    __deque_iterator_fe89::op_add_assign::<32>(__i, __n);
}

#[inline]
pub unsafe fn advance_Iterator__isize_isize_0(__i: *mut HandlerTable_LookupReturn_Iterator_, __orig_n: isize) {
    let n = __orig_n;
    __advance_Iterator_(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_4644(
    __i: *mut btree_iterator<*mut pair_const_u32_SmallVector_u8_8, *mut btree_node_c0b6>,
    __orig_n: isize,
) {
    let n = __orig_n;
    __advance_5f7a(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_iterator_isize_isize_0(__i: *mut raw_hash_set_FlatHashSetPolicy_i32_iterator, __orig_n: isize) {
    let n = __orig_n;
    rt::check!(n >= 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"advance.h:69: libc++ Hardening assertion __has_bidirectional_iterator_category<_InputIter>::value || __n >= 0 failed: std::advance: Can only pass a negative `n` with a bidirectional_iterator.\n".as_ptr()));
    __advance_iterator(__i, n, input_iterator_tag { _empty: 0 });
}

#[inline]
pub unsafe fn advance_ca51(__i: *mut __deque_iterator_fe89, __orig_n: isize) {
    let n = __orig_n;
    __advance_5d7e(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_714b(__i: *mut __map_const_iterator<__tree_const_iterator_bc52>, __orig_n: isize) {
    let n = __orig_n;
    __advance_4b9c(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_ca9d(__i: *mut __tree_const_iterator_3e30, __orig_n: i32) {
    let n = __orig_n as isize;
    __Cr___advance_T_isize_bidirectional_iterator_tag_46_a219b::<
        StoreLoadInfo<StoreOp>,
        __tree_node_StoreLoadInfo_StoreOp_void_ptr,
    >(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_9a33(__i: *mut *mut *mut InstructionScheduler_ScheduleGraphNode, __orig_n: i32) {
    let n = __orig_n as isize;
    __Cr___advance_T_isize_random_access_iterator_tag_57_4316f::<*mut InstructionScheduler_ScheduleGraphNode>(
        __i,
        n,
        rt::zeroed!(random_access_iterator_tag),
    );
}

impl ranges___advance {
    /// Preconditions: If `I` does not model `bidirectional_iterator`, `n` is not negative.
    #[inline]
    pub unsafe fn call_const_LoopInfo_ptr(self, __i: *mut *const LoopInfo, __n: isize) {
        // If `I` models `random_access_iterator`, equivalent to `i += n`.
        *__i = (*__i).offset(__n);
    }

    #[inline]
    pub unsafe fn call___iterator(self, __i: *mut iota_view_i32_i32___iterator, __n: isize) {
        // If `I` models `random_access_iterator`, equivalent to `i += n`.
        iota_view_i32_i32___iterator::op_add_assign(__i, __n);
    }
}
