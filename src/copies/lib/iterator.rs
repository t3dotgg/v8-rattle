// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/access.h, third_party/libc++/src/include/__iterator/advance.h, third_party/libc++/src/include/__iterator/back_insert_iterator.h, third_party/libc++/src/include/__iterator/data.h, third_party/libc++/src/include/__iterator/distance.h, third_party/libc++/src/include/__iterator/erase_if_container.h, third_party/libc++/src/include/__iterator/insert_iterator.h, third_party/libc++/src/include/__iterator/next.h, third_party/libc++/src/include/__iterator/ostreambuf_iterator.h, third_party/libc++/src/include/__iterator/reverse_access.h, third_party/libc++/src/include/__iterator/reverse_iterator.h, third_party/libc++/src/include/__iterator/size.h, third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_local_handle::{Local, LocalVector};
use crate::include::v8_value::Value;
use crate::lib::iterator;
use crate::lib::deque::__deque_iterator;
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::iterator::{
    InsertIteratorHeapObjectHeader, __advance_random_access_iterator_tag, __wrap_iter, back_insert_iterator,
    bidirectional_iterator_tag, input_iterator_tag, ostreambuf_iterator, random_access_iterator_tag, reverse_iterator,
};
use crate::lib::map::{MapConstIteratorCaseClause, MapConstIteratorPageMemoryRegion, MapIteratorJitAllocation};
use crate::lib::memory::allocator;
use crate::lib::ranges::{iota_view_iterator, sub};
use crate::lib::set::SetElementsKind;
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, string};
use crate::lib::string_view::string_view;
use crate::lib::tree::{TreeConstIteratorSegmentedTableSegment_2, __tree_const_iterator, __tree_node_2};
use crate::lib::unordered_set::UnorderedSetWasmCode;
use crate::lib::utility::{PairDefaultForegroundTaskRunnerNestability, pair};
use crate::lib::vector::vector;
use crate::src::ast::ast::CaseClause;
use crate::src::ast::variables::Variable;
use crate::src::base::iterator::iterator_range;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::threaded_list::ThreadedListBaseIterator;
use crate::src::base::unique_array::UniqueArray;
use crate::src::codegen::background_merge_task::NewCompiledDataForCachedSfi;
use crate::src::codegen::handler_table::LookupReturnIterator;
use crate::src::codegen::reglist_base::{RegListBase, RegListBaseReverseIterator};
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::code_memory_access::JitAllocation;
use crate::src::compiler::backend::instruction::InstructionBlock;
use crate::src::compiler::backend::instruction_scheduler::ScheduleGraphNode;
use crate::src::compiler::backend::register_allocator::{UseInterval, UseIntervalVector, UsePosition, UsePositionVector};
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::node::{NodeUses, UsesConstIterator};
use crate::src::compiler::turboshaft::graph::{OpIndexIterator, OperationIterator};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::Operation;
use crate::src::compiler::turboshaft::wasm_revec_reducer::ShufflePackNode;
use crate::src::copies::lib::array::Array0ExternalPointerTag;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::spaces::ConstPageIterator;
use crate::src::interpreter::bytecode_generator::DeferredCommandsEntry;
use crate::src::maglev::maglev_assembler::RepeatIterator;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::ExceptionHandlerTrampolineBuilderMove;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::objects::Object;
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::segmented_table::WriteIterator;
use crate::src::strings::uri::ResizableBuffer;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetConstIterator};
use crate::src::zone::zone_containers::{InstructionBlocks, IntVector, SmallZoneVector, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::btree::btree_iterator;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_iterator;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn begin_mut_bool(__c: iterator_range<Ptr<bool>>) -> Ptr<bool> {
    // --------
    __c.begin_2()
}

#[inline]
pub unsafe fn begin_mut_deferred_commands_entry(
    __c: Ptr<ZoneVector<DeferredCommandsEntry>>,
) -> Ptr<DeferredCommandsEntry> {
    // --------
    __c.begin_mut()
}

#[inline]
pub unsafe fn begin_external_pointer_tag(__c: Array0ExternalPointerTag) -> __wrap_iter<Ptr<u16>> {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn begin_elements_kind(
    __c: Ptr<SetElementsKind>,
) -> __tree_const_iterator<ElementsKind, Ptr<__tree_node_2<ElementsKind>>> {
    // --------
    __c.begin_2()
}

#[inline]
pub unsafe fn begin_map_ref(__c: Ptr<ZoneCompactSet<MapRef>>) -> ZoneCompactSetConstIterator {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn begin_shuffle_pack_node(__c: Ptr<ZoneVector<Ptr<ShufflePackNode>>>) -> Ptr<Ptr<ShufflePackNode>> {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn begin_node_uses(__c: NodeUses) -> UsesConstIterator {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn end(__c: iterator_range<Ptr<bool>>) -> Ptr<bool> {
    // --------
    __c.end_2()
}

#[inline]
pub unsafe fn end_value_external_pointer_tag(__c: Array0ExternalPointerTag) -> __wrap_iter<Ptr<u16>> {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn end_value_elements_kind(
    __c: Ptr<SetElementsKind>,
) -> __tree_const_iterator<ElementsKind, Ptr<__tree_node_2<ElementsKind>>> {
    // --------
    __c.end_2()
}

#[inline]
pub unsafe fn end_value_map_ref(__c: Ptr<ZoneCompactSet<MapRef>>) -> ZoneCompactSetConstIterator {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn end_value_shuffle_pack_node(__c: Ptr<ZoneVector<Ptr<ShufflePackNode>>>) -> Ptr<Ptr<ShufflePackNode>> {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn end_value_node_uses(__c: NodeUses) -> UsesConstIterator {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn __advance(
    __i: Ptr<raw_hash_set_iterator<FlatHashSetPolicy<i32>, i32>>,
    mut __n: isize,
    p3: input_iterator_tag,
) {
    while __n > 0 {
        __i.inc();
        __n -= 1;
    }
}

#[inline]
pub unsafe fn __advance_value_u32(__i: Ptr<btree_iterator>, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __i.inc();
            __n -= 1;
        }
    } else {
        while __n < 0 {
            __i.dec();
            __n += 1;
        }
    }
}

#[inline]
pub unsafe fn __advance_value_str(
    __i: Ptr<MapConstIteratorPageMemoryRegion>,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) {
    if __n >= 0 {
        while __n > 0 {
            __i.inc();
            __n -= 1;
        }
    } else {
        while __n < 0 {
            __i.dec();
            __n += 1;
        }
    }
}

#[inline]
pub unsafe fn __advance_value_random_access_iterator_tag_lookup_return_iterator(
    __i: Ptr<LookupReturnIterator>,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __i.add_assign(__n);
}

#[inline]
pub unsafe fn __advance_value_random_access_iterator_tag_default_foreground_task_runner_nestability(
    __i: Ptr<__deque_iterator<PairDefaultForegroundTaskRunnerNestability>>,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __i.add_assign::<32>(__n);
}

#[inline]
pub unsafe fn advance_raw_hash_set_iterator(
    __i: Ptr<raw_hash_set_iterator<FlatHashSetPolicy<i32>, i32>>,
    __orig_n: isize,
) {
    let n = __orig_n;
    rt::check!(n >= 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"advance.h:69: libc++ Hardening assertion __has_bidirectional_iterator_category<_InputIter>::value || __n >= 0 failed: std::advance: Can only pass a negative `n` with a bidirectional_iterator.\n".as_ptr() as *mut i8));
    __advance(__i, n, input_iterator_tag { _empty: 0 });
}

#[inline]
pub unsafe fn advance_schedule_graph_node(__i: Ptr<Ptr<Ptr<ScheduleGraphNode>>>, __orig_n: i32) {
    let n = __orig_n as isize;
    __advance_random_access_iterator_tag(__i, n, rt::zeroed!(random_access_iterator_tag));
}

impl iterator::__advance {
    /// Preconditions: If `I` does not model `bidirectional_iterator`, `n` is not negative.
    #[inline]
    pub unsafe fn call_loop_info(self, __i: Ptr<Ptr<LoopInfo>>, __n: isize) {
        // If `I` models `random_access_iterator`, equivalent to `i += n`.
        *__i.m() = (*__i).offset(__n);
    }

    #[inline]
    pub unsafe fn call_iota_view___iterator(self, __i: Ptr<iota_view_iterator>, __n: isize) {
        // If `I` models `random_access_iterator`, equivalent to `i += n`.
        __i.add_assign(__n);
    }
}

impl back_insert_iterator<SmallVector<Ptr<ScheduleGraphNode>, 8>> {
    #[inline]
    pub unsafe fn assign_copy(&self, __value: Ptr<ScheduleGraphNode>) -> Ptr<Self> {
        self.container.push_back(__value);
        self.p()
    }
}

impl back_insert_iterator<vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>> {
    #[inline]
    pub unsafe fn assign_normal_page(&self, __value: Ptr<NormalPage>) -> Ptr<Self> {
        self.container.push_back_move(__value);
        self.p()
    }
}

impl back_insert_iterator<IntVector> {
    #[inline]
    pub unsafe fn assign(&self, __value: Ptr<i32>) -> Ptr<Self> {
        self.container.push_back(__value);
        self.p()
    }
}

#[inline]
pub unsafe fn data_mut_u8_span(__c: span<u8>) -> Ptr<u8> { __c.data() }

#[inline]
pub unsafe fn data_mut_string(__c: Ptr<string>) -> Ptr<i8> { __c.data_mut() }

#[inline]
pub unsafe fn data_mut_value(__c: Ptr<LocalVector<Value>>) -> Ptr<Local<Value>> { __c.data() }

#[inline]
pub unsafe fn data_mut_u8_resizable_buffer(__c: Ptr<ResizableBuffer>) -> Ptr<u8> { __c.data() }

#[inline]
pub unsafe fn data_mut_object(
    __c: Ptr<DirectHandleVector<Object, Handle<Object>>>,
) -> Ptr<DirectHandle<Object, Handle<Object>>> {
    __c.data_mut()
}

#[inline]
pub unsafe fn data_mut_use_position_vector(__c: Ptr<UsePositionVector>) -> Ptr<Ptr<UsePosition>> { __c.data_mut() }

#[inline]
pub unsafe fn data_string(__c: Ptr<string>) -> Ptr<i8> { __c.data() }

#[inline]
pub unsafe fn data_string_view(__c: string_view) -> Ptr<i8> { __c.data() }

#[inline]
pub unsafe fn data_use_interval_vector(__c: Ptr<UseIntervalVector>) -> Ptr<UseInterval> { __c.data() }

#[inline]
pub unsafe fn data_zone_buffer(__c: Ptr<ZoneBuffer>) -> Ptr<u8> { __c.data() }

#[inline]
pub unsafe fn __distance(__first: LookupReturnIterator, __last: LookupReturnIterator) -> isize { __last.sub(__first) }

#[inline]
pub unsafe fn __distance_first_threaded_list_base_iterator(
    __first: ThreadedListBaseIterator<Variable>,
    __last: ThreadedListBaseIterator<Variable>,
) -> isize {
    let mut r: isize = 0;
    while !__first.eq(__last) {
        r = r.wrapping_add(1);
        __first.inc();
    }
    r
}

#[inline]
pub unsafe fn __distance_first_const_page_iterator(__first: ConstPageIterator, __last: ConstPageIterator) -> isize {
    let mut r: isize = 0;
    while __first.ne(__last) {
        r = r.wrapping_add(1);
        __first.inc_normal_page_const();
    }
    r
}

impl iterator::__distance {
    #[inline]
    pub unsafe fn call_loop_info(self, __first: Ptr<LoopInfo>, __last: Ptr<LoopInfo>) -> isize {
        rt::ptr_diff(__last, __first)
    }

    #[inline]
    pub unsafe fn call_iota_view___iterator(self, __first: iota_view_iterator, __last: iota_view_iterator) -> isize {
        sub(__last, __first)
    }
}

pub unsafe fn __libcpp_erase_if_container(
    __c: Ptr<UnorderedSetWasmCode>,
    __pred: impl Fn(Ptr<WasmCode>) -> bool + Copy,
) -> usize {
    let old_size = __c.size();
    let last = __c.end_mut();
    let mut iter = __c.begin_mut();
    while ne_hash_const_iterator(iter, last) {
        if __pred(*iter.deref()) {
            iter = __c.erase(iter);
        } else {
            iter.inc();
        }
    }
    old_size.wrapping_sub(__c.size())
}

impl InsertIteratorHeapObjectHeader {
    #[inline]
    pub unsafe fn assign(&self, __value: Ptr<Ptr<HeapObjectHeader>>) -> Ptr<Self> {
        self.m().iter = self.container.insert_tree_const_iterator_copy(self.iter, __value);
        self.iter.inc();
        self.p()
    }
}

#[inline]
pub unsafe fn next(
    mut __x: raw_hash_set_iterator<FlatHashSetPolicy<i32>, i32>,
    __n: isize,
) -> raw_hash_set_iterator<FlatHashSetPolicy<i32>, i32> {
    advance_raw_hash_set_iterator(__x.p(), __n);
    __x
}

impl ostreambuf_iterator {
    #[inline]
    pub unsafe fn assign(&self, __c: i8) -> Ptr<Self> {
        if !self.__sbuf.is_null() && CharTraitsI8::eq_int_type_2(self.__sbuf.sputc(__c), CharTraitsI8::eof_2()) {
            self.m().__sbuf = Ptr::null();
        }
        self.p()
    }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<Self> { self.p() }
}

#[inline]
pub unsafe fn rbegin_mut_value_type(__c: Ptr<UniqueArray<ValueType>>) -> reverse_iterator<Ptr<ValueType>> {
    // --------
    __c.rbegin()
}

#[inline]
pub unsafe fn rbegin_mut_register_repeat_iterator(
    __c: iterator_range<RepeatIterator>,
) -> reverse_iterator<RepeatIterator> {
    // --------
    __c.rbegin_2()
}

#[inline]
pub unsafe fn rbegin_mut_register_reg_list_base(__c: RegListBase<Register>) -> RegListBaseReverseIterator<Register> {
    // --------
    __c.rbegin()
}

#[inline]
pub unsafe fn rbegin_mut_liftoff_var_state(
    __c: Ptr<SmallZoneVector<LiftoffVarState, 16>>,
) -> reverse_iterator<Ptr<LiftoffVarState>> {
    // --------
    __c.rbegin()
}

#[inline]
pub unsafe fn rbegin_mut_graph(__c: Ptr<Graph>) -> reverse_iterator<Ptr<Ptr<BasicBlock>>> {
    // --------
    __c.rbegin()
}

#[inline]
pub unsafe fn rbegin_exception_handler_trampoline_builder_move(
    __c: Ptr<SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>>,
) -> reverse_iterator<Ptr<ExceptionHandlerTrampolineBuilderMove>> {
    // --------
    __c.rbegin()
}

#[inline]
pub unsafe fn rbegin_instruction_blocks(__c: Ptr<InstructionBlocks>) -> reverse_iterator<Ptr<Ptr<InstructionBlock>>> {
    // --------
    __c.rbegin()
}

#[inline]
pub unsafe fn rend_mut_value_type(__c: Ptr<UniqueArray<ValueType>>) -> reverse_iterator<Ptr<ValueType>> {
    // --------
    __c.rend()
}

#[inline]
pub unsafe fn rend_mut_register_repeat_iterator(
    __c: iterator_range<RepeatIterator>,
) -> reverse_iterator<RepeatIterator> {
    // --------
    __c.rend_2()
}

#[inline]
pub unsafe fn rend_mut_register_reg_list_base(__c: RegListBase<Register>) -> RegListBaseReverseIterator<Register> {
    // --------
    __c.rend()
}

#[inline]
pub unsafe fn rend_mut_liftoff_var_state(
    __c: Ptr<SmallZoneVector<LiftoffVarState, 16>>,
) -> reverse_iterator<Ptr<LiftoffVarState>> {
    // --------
    __c.rend()
}

#[inline]
pub unsafe fn rend_mut_graph(__c: Ptr<Graph>) -> reverse_iterator<Ptr<Ptr<BasicBlock>>> {
    // --------
    __c.rend()
}

#[inline]
pub unsafe fn rend_exception_handler_trampoline_builder_move(
    __c: Ptr<SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>>,
) -> reverse_iterator<Ptr<ExceptionHandlerTrampolineBuilderMove>> {
    // --------
    __c.rend()
}

#[inline]
pub unsafe fn rend_instruction_blocks(__c: Ptr<InstructionBlocks>) -> reverse_iterator<Ptr<Ptr<InstructionBlock>>> {
    // --------
    __c.rend()
}

impl reverse_iterator<WriteIterator<JSDispatchEntry, 536870912>> {
    #[inline]
    pub unsafe fn deref(self) -> Ptr<JSDispatchEntry> {
        let tmp = self.current;
        (*tmp.dec()).deref()
    }
}

impl reverse_iterator<OpIndexIterator> {
    #[inline]
    pub unsafe fn deref(self) -> OpIndex {
        let tmp = self.current;
        (*tmp.dec()).deref()
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.current.dec();
        self.p()
    }
}

impl reverse_iterator<OperationIterator> {
    #[inline]
    pub unsafe fn deref(self) -> Ptr<Operation> {
        let tmp = self.current;
        (*tmp.dec()).deref_const()
    }

    #[inline]
    pub unsafe fn deref_operation(self) -> Ptr<Operation> {
        let tmp = self.current;
        (*tmp.dec()).deref()
    }
}

impl reverse_iterator<RepeatIterator> {
    #[inline]
    pub unsafe fn deref(self) -> Register {
        let tmp = self.current;
        (*tmp.dec()).deref()
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.current.dec();
        self.p()
    }
}

impl reverse_iterator<MapConstIteratorCaseClause> {
    #[inline]
    pub unsafe fn arrow(self) -> Ptr<pair<i32, Ptr<CaseClause>>> {
        let tmp = self.current;
        tmp.dec();
        tmp.arrow()
    }
}

impl reverse_iterator<MapIteratorJitAllocation> {
    #[inline]
    pub unsafe fn arrow(self) -> Ptr<pair<usize, JitAllocation>> {
        let tmp = self.current;
        tmp.dec();
        tmp.arrow()
    }
}

impl reverse_iterator<TreeConstIteratorSegmentedTableSegment_2> {
    #[inline]
    pub unsafe fn post_inc(&self, p1: i32) -> Self {
        let tmp = *self;
        self.current.dec();
        tmp
    }
}

impl reverse_iterator<__wrap_iter<Ptr<NewCompiledDataForCachedSfi>>> {
    #[inline]
    pub unsafe fn post_inc(&self, p1: i32) -> Self {
        let tmp = *self;
        self.current.dec();
        tmp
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
pub unsafe fn size_string(__c: Ptr<string>) -> usize { __c.size() }

#[inline]
pub unsafe fn size_string_view(__c: string_view) -> usize { __c.size() }

#[inline]
pub unsafe fn size_value(__c: Ptr<LocalVector<Value>>) -> usize { __c.size() }

#[inline]
pub unsafe fn size_u8(__c: Ptr<ResizableBuffer>) -> usize { __c.size() }

#[inline]
pub unsafe fn size_object(__c: Ptr<DirectHandleVector<Object, Handle<Object>>>) -> usize { __c.size() }

#[inline]
pub unsafe fn size_zone_buffer(__c: Ptr<ZoneBuffer>) -> usize { __c.size() }

impl __wrap_iter<Ptr<i8>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i: Ptr::null() } }
}
