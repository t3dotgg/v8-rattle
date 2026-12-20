// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/access.h, third_party/libc++/src/include/__iterator/advance.h, third_party/libc++/src/include/__iterator/data.h, third_party/libc++/src/include/__iterator/distance.h, third_party/libc++/src/include/__iterator/erase_if_container.h, third_party/libc++/src/include/__iterator/insert_iterator.h, third_party/libc++/src/include/__iterator/next.h, third_party/libc++/src/include/__iterator/ostreambuf_iterator.h, third_party/libc++/src/include/__iterator/reverse_access.h, third_party/libc++/src/include/__iterator/reverse_iterator.h, third_party/libc++/src/include/__iterator/size.h, third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::imports::__libcpp_verbose_abort;
use crate::lib::iterator;
use crate::lib::hash_table::{HashConstIteratorWasmCode, ne_hash_const_iterator};
use crate::lib::iterator::{
    ReverseIteratorWriteIterator, __advance, __advance_bidirectional_iterator_tag,
    __advance_random_access_iterator_tag_ptr, __wrap_iter, bidirectional_iterator_tag, input_iterator_tag,
    insert_iterator, ostreambuf_iterator, random_access_iterator_tag, reverse_iterator,
};
use crate::lib::ranges::{iota_view_iterator, sub};
use crate::lib::set::SetHeapObjectHeader;
use crate::lib::span::span;
use crate::lib::streambuf::basic_streambuf;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeConstIteratorHeapObjectHeader, TreeConstIteratorStoreOp};
use crate::lib::unordered_set::UnorderedSetWasmCode;
use crate::src::ast::variables::Variable;
use crate::src::base::iterator::iterator_range;
use crate::src::base::small_vector::SmallVectorZoneAllocator;
use crate::src::base::threaded_list::ThreadedListBaseIterator;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::handler_table::LookupReturnIterator;
use crate::src::codegen::reglist_base::{RegListBase, RegListBaseReverseIterator};
use crate::src::codegen::x64::register_x64::Register;
use crate::src::compiler::backend::instruction_scheduler::ScheduleGraphNode;
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::node::{NodeUses, UsesConstIterator};
use crate::src::compiler::turboshaft::graph::OpIndexIterator;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::array::ArrayExternalPointerTag;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::spaces::PageIteratorImpl;
use crate::src::maglev::maglev_assembler::RepeatIterator;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::segmented_table::WriteIterator;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_engine::FreeNativeModuleClosure;
use crate::src::zone::zone_containers::SmallZoneVector;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::RawHashSetIteratorI32FlatHashSetPolicy;

#[inline]
pub unsafe fn begin(__c: iterator_range<*const bool>) -> *const bool {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn begin_c_external_pointer_tag(__c: ArrayExternalPointerTag) -> __wrap_iter<*const u16> {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn begin_c_node_uses(__c: NodeUses) -> UsesConstIterator {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn end(__c: iterator_range<*const bool>) -> *const bool {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn end_c_external_pointer_tag(__c: ArrayExternalPointerTag) -> __wrap_iter<*const u16> {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn end_c_node_uses(__c: NodeUses) -> UsesConstIterator {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn advance_raw_hash_set_iterator(__i: *mut RawHashSetIteratorI32FlatHashSetPolicy, __orig_n: isize) {
    let n = __orig_n;
    rt::check!(n >= 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"advance.h:69: libc++ Hardening assertion __has_bidirectional_iterator_category<_InputIter>::value || __n >= 0 failed: std::advance: Can only pass a negative `n` with a bidirectional_iterator.\n".as_ptr()));
    __advance::<RawHashSetIteratorI32FlatHashSetPolicy>(__i, n, input_iterator_tag { _empty: 0 });
}

#[inline]
pub unsafe fn advance_store_op(__i: *mut TreeConstIteratorStoreOp, __orig_n: i32) {
    let n = __orig_n as isize;
    __advance_bidirectional_iterator_tag::<TreeConstIteratorStoreOp>(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_schedule_graph_node(__i: *mut *mut *mut ScheduleGraphNode, __orig_n: i32) {
    let n = __orig_n as isize;
    __advance_random_access_iterator_tag_ptr::<*mut ScheduleGraphNode>(__i, n, rt::zeroed!(random_access_iterator_tag));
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

#[inline]
pub unsafe fn data_u8(__c: span<u8, *const u8>) -> *const u8 { __c.data() }

#[inline]
pub unsafe fn data_op_index(__c: ConstVector<OpIndex>) -> *const OpIndex { __c.data() }

#[inline]
pub unsafe fn data_value_node(__c: Vector<*mut ValueNode>) -> *mut *mut ValueNode { __c.data() }

#[inline]
pub unsafe fn data_string_view(__c: basic_string_view<i8, CharTraitsI8>) -> *const i8 { __c.data() }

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
        <ThreadedListBaseIterator<Variable>>::inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __distance_first_const_page_iterator(
    mut __first: PageIteratorImpl<NormalPage>,
    __last: PageIteratorImpl<NormalPage>,
) -> isize {
    let mut r: isize = 0;
    while __first.ne_2(__last) {
        r = r.wrapping_add(1);
        <PageIteratorImpl<NormalPage>>::inc(&raw mut __first);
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
pub unsafe fn distance_const_page_iterator(
    __first: PageIteratorImpl<NormalPage>,
    __last: PageIteratorImpl<NormalPage>,
) -> isize {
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
    __pred: *mut FreeNativeModuleClosure,
) -> usize {
    let old_size = UnorderedSetWasmCode::size(__c);
    let last = UnorderedSetWasmCode::end(__c);
    let mut iter = UnorderedSetWasmCode::begin(__c);
    while ne_hash_const_iterator::<*mut WasmCode, *mut WasmCode>(iter, last) {
        if FreeNativeModuleClosure::call(__pred, *iter.deref()) {
            iter = UnorderedSetWasmCode::erase(__c, iter);
        } else {
            HashConstIteratorWasmCode::inc(&raw mut iter);
        }
    }
    old_size.wrapping_sub(UnorderedSetWasmCode::size(__c))
}

impl insert_iterator<SetHeapObjectHeader, TreeConstIteratorHeapObjectHeader> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __value: *const *mut HeapObjectHeader) -> *mut Self {
        (*this).iter = SetHeapObjectHeader::insert_tree_const_iterator((*this).container, (*this).iter, __value);
        TreeConstIteratorHeapObjectHeader::inc(&raw mut (*this).iter);
        this
    }
}

#[inline]
pub unsafe fn next(
    mut __x: RawHashSetIteratorI32FlatHashSetPolicy,
    __n: isize,
) -> RawHashSetIteratorI32FlatHashSetPolicy {
    advance_raw_hash_set_iterator(&raw mut __x, __n);
    __x
}

impl ostreambuf_iterator {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __c: i8) -> *mut Self {
        if !(*this).__sbuf.is_null()
            && CharTraitsI8::eq_int_type_2(basic_streambuf::sputc((*this).__sbuf, __c), CharTraitsI8::eof_2())
        {
            (*this).__sbuf = std::ptr::null_mut::<basic_streambuf>();
        }
        this
    }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *mut Self { this }
}

#[inline]
pub unsafe fn rbegin_register_repeat_iterator_iterator_range(
    __c: iterator_range<RepeatIterator>,
) -> reverse_iterator<RepeatIterator> {
    // --------
    __c.rbegin_2()
}

#[inline]
pub unsafe fn rbegin_register_reg_list_base(__c: RegListBase<Register>) -> RegListBaseReverseIterator<Register> {
    // --------
    __c.rbegin()
}

#[inline]
pub unsafe fn rbegin_liftoff_var_state(
    __c: *mut SmallZoneVector<LiftoffVarState, 16>,
) -> reverse_iterator<*mut LiftoffVarState> {
    // --------
    SmallVectorZoneAllocator::<LiftoffVarState, 16>::rbegin(__c as *mut SmallVectorZoneAllocator<LiftoffVarState, 16>)
}

#[inline]
pub unsafe fn rend_register_repeat_iterator_iterator_range(
    __c: iterator_range<RepeatIterator>,
) -> reverse_iterator<RepeatIterator> {
    // --------
    __c.rend()
}

#[inline]
pub unsafe fn rend_register_reg_list_base(__c: RegListBase<Register>) -> RegListBaseReverseIterator<Register> {
    // --------
    __c.rend()
}

#[inline]
pub unsafe fn rend_liftoff_var_state(
    __c: *mut SmallZoneVector<LiftoffVarState, 16>,
) -> reverse_iterator<*mut LiftoffVarState> {
    // --------
    SmallVectorZoneAllocator::<LiftoffVarState, 16>::rend(__c as *mut SmallVectorZoneAllocator<LiftoffVarState, 16>)
}

impl ReverseIteratorWriteIterator {
    #[inline]
    pub unsafe fn deref_write_iterator(self) -> *mut JSDispatchEntry {
        let mut tmp = self.current;
        (*WriteIterator::<JSDispatchEntry, 536870912>::dec(&raw mut tmp)).deref()
    }
}

impl reverse_iterator<OpIndexIterator> {
    #[inline]
    pub unsafe fn deref_op_index_iterator(self) -> OpIndex {
        let mut tmp = self.current;
        (*OpIndexIterator::dec(&raw mut tmp)).deref()
    }
}

impl reverse_iterator<RepeatIterator> {
    #[inline]
    pub unsafe fn deref_register(self) -> Register {
        let mut tmp = self.current;
        (*RepeatIterator::dec(&raw mut tmp)).deref()
    }
}

impl reverse_iterator<*const *mut BasicBlock> {
    #[inline]
    pub unsafe fn dec_basic_block(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.add(1);
        this
    }
}

#[inline]
pub unsafe fn ne_op_index_iterator(
    __x: reverse_iterator<OpIndexIterator>,
    __y: reverse_iterator<OpIndexIterator>,
) -> bool {
    __x.base().ne(__y.base())
}

#[inline]
pub unsafe fn ne_register(__x: reverse_iterator<RepeatIterator>, __y: reverse_iterator<RepeatIterator>) -> bool {
    __x.base().ne(__y.base())
}

#[inline]
pub unsafe fn size(__c: basic_string_view<i8, CharTraitsI8>) -> usize { __c.size() }

impl __wrap_iter<*const i8> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i: std::ptr::null::<i8>() } }
}
