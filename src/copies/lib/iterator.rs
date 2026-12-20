// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/advance.h, third_party/libc++/src/include/__iterator/back_insert_iterator.h, third_party/libc++/src/include/__iterator/distance.h, third_party/libc++/src/include/__iterator/erase_if_container.h, third_party/libc++/src/include/__iterator/insert_iterator.h, third_party/libc++/src/include/__iterator/next.h, third_party/libc++/src/include/__iterator/ostreambuf_iterator.h, third_party/libc++/src/include/__iterator/reverse_access.h, third_party/libc++/src/include/__iterator/reverse_iterator.h, third_party/libc++/src/include/__iterator/size.h, third_party/libc++/src/include/__iterator/wrap_iter.h

use std::ptr;
use crate::imports::__libcpp_verbose_abort;
use crate::lib::iterator;
use crate::lib::hash_table::{__hash_const_iterator, ne_hash_const_iterator};
use crate::lib::iterator::{
    InsertIteratorHeapObjectHeader, __advance, __advance_bidirectional_iterator_tag,
    __advance_random_access_iterator_tag_ptr, __wrap_iter, back_insert_iterator, bidirectional_iterator_tag,
    input_iterator_tag, ostreambuf_iterator, random_access_iterator_tag, reverse_iterator,
};
use crate::lib::memory::allocator;
use crate::lib::ranges::{iota_view_iterator, sub};
use crate::lib::set::SetHeapObjectHeader;
use crate::lib::streambuf::streambuf;
use crate::lib::string::CharTraitsI8;
use crate::lib::tree::{TreeConstIteratorStoreOp, __tree_const_iterator};
use crate::lib::unordered_set::UnorderedSetWasmCode;
use crate::lib::vector::vector;
use crate::src::ast::variables::Variable;
use crate::src::base::small_vector::SmallVectorZoneAllocator;
use crate::src::base::threaded_list::ThreadedListBaseIterator;
use crate::src::codegen::handler_table::LookupReturnIterator;
use crate::src::compiler::backend::instruction_scheduler::ScheduleGraphNode;
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::spaces::ConstPageIterator;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::zone::zone_containers::SmallZoneVector;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_iterator;

#[inline]
pub unsafe fn advance_raw_hash_set_iterator(
    __i: *mut raw_hash_set_iterator<FlatHashSetPolicy<i32>, i32>,
    __orig_n: isize,
) {
    let n = __orig_n;
    rt::check!(n >= 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"advance.h:69: libc++ Hardening assertion __has_bidirectional_iterator_category<_InputIter>::value || __n >= 0 failed: std::advance: Can only pass a negative `n` with a bidirectional_iterator.\n".as_ptr()));
    __advance(__i, n, input_iterator_tag { _empty: 0 });
}

#[inline]
pub unsafe fn advance_store_op(__i: *mut TreeConstIteratorStoreOp, __orig_n: i32) {
    let n = __orig_n as isize;
    __advance_bidirectional_iterator_tag(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_schedule_graph_node(__i: *mut *mut *mut ScheduleGraphNode, __orig_n: i32) {
    let n = __orig_n as isize;
    __advance_random_access_iterator_tag_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

impl __advance {
    /// Preconditions: If `I` does not model `bidirectional_iterator`, `n` is not negative.
    #[inline]
    pub unsafe fn call_loop_info(self, __i: *mut *const LoopInfo, __n: isize) {
        // If `I` models `random_access_iterator`, equivalent to `i += n`.
        *__i = (*__i).offset(__n);
    }

    #[inline]
    pub unsafe fn call_iota_view___iterator(self, __i: *mut iota_view_iterator, __n: isize) {
        // If `I` models `random_access_iterator`, equivalent to `i += n`.
        iota_view_iterator::add_assign(__i, __n);
    }
}

impl back_insert_iterator<vector<u32, allocator<u32>>> {
    #[inline]
    pub unsafe fn assign_copy_u32(this: *mut Self, __value: u32) -> *mut Self {
        vector::<u32, allocator<u32>>::push_back_copy_u32((*this).container, __value);
        this
    }
}

#[inline]
pub unsafe fn __distance(__first: LookupReturnIterator, __last: LookupReturnIterator) -> isize { __last.sub(__first) }

#[inline]
pub unsafe fn __distance_first_threaded_list_base_iterator(
    mut __first: ThreadedListBaseIterator<Variable>,
    __last: ThreadedListBaseIterator<Variable>,
) -> isize {
    let mut r: isize = 0;
    while !__first.eq(__last) {
        r = r.wrapping_add(1);
        ThreadedListBaseIterator::inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __distance_first_const_page_iterator(mut __first: ConstPageIterator, __last: ConstPageIterator) -> isize {
    let mut r: isize = 0;
    while __first.ne(__last) {
        r = r.wrapping_add(1);
        ConstPageIterator::inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn distance_threaded_list_base_iterator(
    __first: ThreadedListBaseIterator<Variable>,
    __last: ThreadedListBaseIterator<Variable>,
) -> isize {
    __distance_first_threaded_list_base_iterator(__first, __last)
}

#[inline]
pub unsafe fn distance_const_page_iterator(__first: ConstPageIterator, __last: ConstPageIterator) -> isize {
    __distance_first_const_page_iterator(__first, __last)
}

impl iterator::__distance {
    #[inline]
    pub unsafe fn call_loop_info(self, __first: *const LoopInfo, __last: *const LoopInfo) -> isize {
        rt::ptr_diff(__last, __first)
    }

    #[inline]
    pub unsafe fn call_iota_view___iterator(self, __first: iota_view_iterator, __last: iota_view_iterator) -> isize {
        sub(__last, __first)
    }
}

pub unsafe fn __libcpp_erase_if_container(
    __c: *mut UnorderedSetWasmCode,
    __pred: impl Fn(*mut WasmCode) -> bool + Copy,
) -> usize {
    let old_size = UnorderedSetWasmCode::size_wasm_code(__c);
    let last = UnorderedSetWasmCode::end_mut(__c);
    let mut iter = UnorderedSetWasmCode::begin_mut(__c);
    while ne_hash_const_iterator(iter, last) {
        if __pred(*iter.deref()) {
            iter = UnorderedSetWasmCode::erase(__c, iter);
        } else {
            __hash_const_iterator::inc(&raw mut iter);
        }
    }
    old_size.wrapping_sub(UnorderedSetWasmCode::size_wasm_code(__c))
}

impl InsertIteratorHeapObjectHeader {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __value: *const *mut HeapObjectHeader) -> *mut Self {
        (*this).iter = SetHeapObjectHeader::insert_tree_const_iterator_copy((*this).container, (*this).iter, __value);
        __tree_const_iterator::inc(&raw mut (*this).iter);
        this
    }
}

#[inline]
pub unsafe fn next(
    mut __x: raw_hash_set_iterator<FlatHashSetPolicy<i32>, i32>,
    __n: isize,
) -> raw_hash_set_iterator<FlatHashSetPolicy<i32>, i32> {
    advance_raw_hash_set_iterator(&raw mut __x, __n);
    __x
}

impl ostreambuf_iterator {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __c: i8) -> *mut Self {
        if !(*this).__sbuf.is_null()
            && CharTraitsI8::eq_int_type_2(streambuf::sputc((*this).__sbuf, __c), CharTraitsI8::eof_2())
        {
            (*this).__sbuf = ptr::null_mut();
        }
        this
    }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *mut Self { this }
}

#[inline]
pub unsafe fn rbegin(__c: *mut SmallZoneVector<LiftoffVarState, 16>) -> reverse_iterator<*mut LiftoffVarState> {
    // --------
    SmallVectorZoneAllocator::rbegin(__c as *mut SmallVectorZoneAllocator<LiftoffVarState, 16>)
}

#[inline]
pub unsafe fn rend(__c: *mut SmallZoneVector<LiftoffVarState, 16>) -> reverse_iterator<*mut LiftoffVarState> {
    // --------
    SmallVectorZoneAllocator::rend(__c as *mut SmallVectorZoneAllocator<LiftoffVarState, 16>)
}

impl reverse_iterator<*const *mut BasicBlock> {
    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.add(1);
        this
    }
}

#[inline]
pub unsafe fn size_u32(__c: *const vector<u32, allocator<u32>>) -> usize {
    vector::<u32, allocator<u32>>::size_u32(__c)
}

#[inline]
pub unsafe fn size_wasm_code(__c: *const vector<*mut WasmCode, allocator<*mut WasmCode>>) -> usize {
    vector::<*mut WasmCode, allocator<*mut WasmCode>>::size_wasm_code(__c)
}

impl __wrap_iter<*const i8> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i: ptr::null() } }
}
