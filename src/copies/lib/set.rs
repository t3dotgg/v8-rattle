// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/set

use crate::imports::__libcpp_verbose_abort;
use crate::lib::functional::{LessVoid, less};
use crate::lib::iterator::reverse_iterator;
use crate::lib::memory::{allocator, eq, shared_ptr};
use crate::lib::set::{
    MultisetLiveRange, SetAccessorPair, SetBasicBlock, SetElementsKind, SetHeapObjectHeader, SetI32Allocator,
    SetMemoryChunk, SetNativeModule, SetNodeAllocator, SetRpoNumberAllocator, SetSegmentedTableSegment,
    SetSegmentedTableSegment_2, SetSegmentedTableSegment_3, SetSegmentedTableSegment_4, SetStoreOp, SetStringString,
    SetStringView, SetU16, SetU32Allocator, SetU32ZoneAllocator, SetUsizeAllocator, SetVariable, SetVoid,
    SetWeakCallbackItem,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::{
    TreeAccessorPair, TreeBasicBlockBasicBlock, TreeConstIteratorAccessorPair, TreeConstIteratorNativeModule,
    TreeConstIteratorSegmentedTableSegment, TreeConstIteratorSegmentedTableSegment_2,
    TreeConstIteratorSegmentedTableSegment_3, TreeConstIteratorSegmentedTableSegment_4, TreeConstIteratorStoreOp,
    TreeElementsKind, TreeHeapObjectHeader, TreeI32I32Allocator, TreeI8CharTraitsString, TreeI8CharTraitsStringView,
    TreeIteratorAccessorPair, TreeIteratorNativeModule, TreeIteratorSegmentedTableSegment,
    TreeIteratorSegmentedTableSegment_2, TreeIteratorSegmentedTableSegment_3, TreeIteratorSegmentedTableSegment_4,
    TreeLiveRange, TreeMemoryChunk, TreeNativeModuleSharedPtr, TreeNodeNodeAllocator, TreeRpoNumberAllocator,
    TreeSegmentedTableSegment, TreeSegmentedTableSegment_2, TreeSegmentedTableSegment_3, TreeSegmentedTableSegment_4,
    TreeU16, TreeU32U32Allocator, TreeU32U32ZoneAllocator, TreeUsizeUsize, TreeVariable, TreeVoid, __tree,
    __tree_const_iterator, __tree_iterator, __tree_node, __tree_node_2,
};
use crate::lib::utility::{
    PairBasicBlockTreeConstIterator, PairElementsKindTreeConstIterator, PairHeapObjectHeaderTreeConstIterator,
    PairI32TreeConstIteratorBool, PairMemoryChunkTreeConstIterator, PairNodeTreeConstIterator,
    PairRpoNumberTreeConstIterator, PairStringTreeConstIterator, PairU16TreeConstIterator, PairU32TreeConstIterator,
    PairUsizeTreeConstIterator, PairVariablePtrTreeConstIterator, PairVoidTreeConstIterator,
    PairWeakCallbackItemTreeConstIterator, __lazy_synth_three_way_comparator_2, pair,
};
use crate::src::ast::variables::Variable;
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::backend::instruction::RpoNumber;
use crate::src::compiler::backend::register_allocator::{LiveRange, UnhandledLiveRangeOrdering};
use crate::src::compiler::node::Node;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_worklists::WeakCallbackItem;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSetStruct;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::Tagged;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::segmented_table::SegmentedTableSegment;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::zone::zone_allocator::ZoneAllocator;

impl SetWeakCallbackItem {
    #[inline]
    pub unsafe fn construct_with_comp(this: *mut Self, __comp: OldToNewRememberedSetStruct) {
        __tree::<WeakCallbackItem, OldToNewRememberedSetStruct, allocator<WeakCallbackItem>>::construct(
            &raw mut (*this).__tree,
            __comp,
        );
    }

    #[inline]
    pub unsafe fn insert_copy_weak_callback_item(
        this: *mut Self,
        __v: *const WeakCallbackItem,
    ) -> PairWeakCallbackItemTreeConstIterator {
        PairWeakCallbackItemTreeConstIterator::from_pair::<__tree_iterator<WeakCallbackItem, *mut __tree_node<WeakCallbackItem, WeakCallbackItem>>>(__tree::<WeakCallbackItem, OldToNewRememberedSetStruct, allocator<WeakCallbackItem>>::__emplace_unique_weak_callback_item(&raw mut (*this).__tree, __v))
    }
}

impl SetSegmentedTableSegment_2 {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator<TreeConstIteratorSegmentedTableSegment_2> {
        reverse_iterator::<TreeConstIteratorSegmentedTableSegment_2>::new(Self::end_2(this))
    }

    #[inline]
    pub unsafe fn rend(this: *const Self) -> reverse_iterator<TreeConstIteratorSegmentedTableSegment_2> {
        reverse_iterator::<TreeConstIteratorSegmentedTableSegment_2>::new(Self::begin_2(this))
    }

    #[inline]
    pub unsafe fn insert_copy_segmented_table_segment(
        this: *mut Self,
        __v: *const SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    ) -> pair<TreeConstIteratorSegmentedTableSegment_2, bool> {
        pair::<TreeConstIteratorSegmentedTableSegment_2, bool>::from_pair::<TreeIteratorSegmentedTableSegment_2>(
            TreeSegmentedTableSegment_2::__emplace_unique_segmented_table_segment(&raw mut (*this).__tree, __v),
        )
    }

    #[inline]
    pub unsafe fn merge(this: *mut Self, __source: *mut Self) {
        rt::check!(eq::<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>(Self::get_allocator(__source), Self::get_allocator(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"set:837: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr()));
        TreeSegmentedTableSegment_2::__node_handle_merge_unique(&raw mut (*this).__tree, &raw mut (*__source).__tree);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __s: *mut Self) {
        TreeSegmentedTableSegment_2::swap(&raw mut (*this).__tree, &raw mut (*__s).__tree);
    }

    #[inline]
    pub unsafe fn get_allocator(
        this: *const Self,
    ) -> allocator<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>> {
        TreeSegmentedTableSegment_2::__alloc::<
            allocator<__tree_node_2<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>>,
            __tree_node_2<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
        >(&raw const (*this).__tree)
    }

    /// set operations:
    #[inline]
    pub unsafe fn find_mut_segmented_table_segment(
        this: *mut Self,
        __k: *const SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    ) -> TreeConstIteratorSegmentedTableSegment_2 {
        TreeConstIteratorSegmentedTableSegment_2::from___tree_iterator(TreeSegmentedTableSegment_2::find_mut_5::<
            SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
            LessVoid,
            __lazy_synth_three_way_comparator_2<LessVoid, SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
        >(&raw mut (*this).__tree, __k))
    }
}

impl SetStoreOp {
    #[inline]
    pub unsafe fn cend(this: *const Self) -> TreeConstIteratorStoreOp { Self::end(this) }
}

impl SetU16 {
    // modifiers:

    #[inline]
    pub unsafe fn emplace(this: *mut Self, __args: *mut u16) -> PairU16TreeConstIterator {
        PairU16TreeConstIterator::from_pair::<__tree_iterator<u16, *mut __tree_node_2<u16>>>(
            TreeU16::__emplace_unique_2(&raw mut (*this).__tree, __args),
        )
    }

    #[inline]
    pub unsafe fn insert_u16(this: *mut Self, __v: *mut u16) -> PairU16TreeConstIterator {
        PairU16TreeConstIterator::from_pair::<__tree_iterator<u16, *mut __tree_node_2<u16>>>(
            TreeU16::__emplace_unique_2(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetI32Allocator {
    #[inline]
    pub unsafe fn emplace(this: *mut Self, __args: *mut Builtin) -> PairI32TreeConstIteratorBool {
        PairI32TreeConstIteratorBool::from_pair::<__tree_iterator<i32, *mut __tree_node_2<i32>>>(
            TreeI32I32Allocator::__emplace_unique_builtin(&raw mut (*this).__tree, __args),
        )
    }

    #[inline]
    pub unsafe fn insert_copy_i32(this: *mut Self, __v: *const i32) -> PairI32TreeConstIteratorBool {
        PairI32TreeConstIteratorBool::from_pair::<__tree_iterator<i32, *mut __tree_node_2<i32>>>(
            TreeI32I32Allocator::__emplace_unique_i32(&raw mut (*this).__tree, __v),
        )
    }

    #[inline]
    pub unsafe fn count_builtin(this: *const Self, __k: *const Builtin) -> usize {
        TreeI32I32Allocator::__count_unique_builtin(&raw const (*this).__tree, __k)
    }
}

impl SetStringString {
    #[inline]
    pub unsafe fn insert_copy_string(this: *mut Self, __v: *const string) -> PairStringTreeConstIterator {
        PairStringTreeConstIterator::from_pair::<__tree_iterator<string, *mut __tree_node<string, string>>>(
            TreeI8CharTraitsString::__emplace_unique_string_basic_string_string_less(&raw mut (*this).__tree, __v),
        )
    }

    #[inline]
    pub unsafe fn insert_string(this: *mut Self, __v: *mut string) -> PairStringTreeConstIterator {
        PairStringTreeConstIterator::from_pair::<__tree_iterator<string, *mut __tree_node<string, string>>>(
            TreeI8CharTraitsString::__emplace_unique_string_basic_string_string_less_basic_string_2(
                &raw mut (*this).__tree,
                __v,
            ),
        )
    }

    #[inline]
    pub unsafe fn find_str_mut(
        this: *mut Self,
        __k: *const *const i8,
    ) -> __tree_const_iterator<string, *mut __tree_node<string, string>> {
        __tree_const_iterator::<string, *mut __tree_node<string, string>>::from___tree_iterator(
            TreeI8CharTraitsString::find_mut_str(&raw mut (*this).__tree, __k),
        )
    }

    #[inline]
    pub unsafe fn find_str(
        this: *const Self,
        __k: *const *const i8,
    ) -> __tree_const_iterator<string, *mut __tree_node<string, string>> {
        TreeI8CharTraitsString::find::<*const i8, __tree_node<string, string>>(&raw const (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn count_string(this: *const Self, __k: *const string) -> usize {
        TreeI8CharTraitsString::__count_unique_string_basic_string(&raw const (*this).__tree, __k)
    }
}

impl SetU32Allocator {
    #[inline]
    pub unsafe fn insert_copy_u32(this: *mut Self, __v: *const u32) -> PairU32TreeConstIterator {
        PairU32TreeConstIterator::from_pair::<__tree_iterator<u32, *mut __tree_node_2<u32>>>(
            TreeU32U32Allocator::__emplace_unique_u32(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetUsizeAllocator {
    #[inline]
    pub unsafe fn insert_copy_usize(this: *mut Self, __v: *const usize) -> PairUsizeTreeConstIterator {
        PairUsizeTreeConstIterator::from_pair::<__tree_iterator<usize, *mut __tree_node<usize, usize>>>(
            TreeUsizeUsize::__emplace_unique_usize(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetElementsKind {
    #[inline]
    pub unsafe fn insert_copy_elements_kind(
        this: *mut Self,
        __v: *const ElementsKind,
    ) -> PairElementsKindTreeConstIterator {
        PairElementsKindTreeConstIterator::from_pair::<__tree_iterator<ElementsKind, *mut __tree_node_2<ElementsKind>>>(
            TreeElementsKind::__emplace_unique_elements_kind(&raw mut (*this).__tree, __v),
        )
    }

    #[inline]
    pub unsafe fn insert_elements_kind(this: *mut Self, __v: *mut ElementsKind) -> PairElementsKindTreeConstIterator {
        PairElementsKindTreeConstIterator::from_pair::<__tree_iterator<ElementsKind, *mut __tree_node_2<ElementsKind>>>(
            TreeElementsKind::__emplace_unique_elements_kind_move(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetSegmentedTableSegment {
    #[inline]
    pub unsafe fn insert_copy_segmented_table_segment(
        this: *mut Self,
        __v: *const SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
    ) -> pair<TreeConstIteratorSegmentedTableSegment, bool> {
        pair::<TreeConstIteratorSegmentedTableSegment, bool>::from_pair::<TreeIteratorSegmentedTableSegment>(
            TreeSegmentedTableSegment::__emplace_unique_segmented_table_segment(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetSegmentedTableSegment_3 {
    #[inline]
    pub unsafe fn insert_copy_segmented_table_segment(
        this: *mut Self,
        __v: *const SegmentedTableSegment<JSDispatchEntry, 536870912>,
    ) -> pair<TreeConstIteratorSegmentedTableSegment_3, bool> {
        pair::<TreeConstIteratorSegmentedTableSegment_3, bool>::from_pair::<TreeIteratorSegmentedTableSegment_3>(
            TreeSegmentedTableSegment_3::__emplace_unique_segmented_table_segment(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetSegmentedTableSegment_4 {
    #[inline]
    pub unsafe fn insert_copy_segmented_table_segment(
        this: *mut Self,
        __v: *const SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
    ) -> pair<TreeConstIteratorSegmentedTableSegment_4, bool> {
        pair::<TreeConstIteratorSegmentedTableSegment_4, bool>::from_pair::<TreeIteratorSegmentedTableSegment_4>(
            TreeSegmentedTableSegment_4::__emplace_unique_segmented_table_segment(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetAccessorPair {
    #[inline]
    pub unsafe fn insert_copy_accessor_pair(
        this: *mut Self,
        __v: *const Tagged<AccessorPair>,
    ) -> pair<TreeConstIteratorAccessorPair, bool> {
        pair::<TreeConstIteratorAccessorPair, bool>::from_pair::<TreeIteratorAccessorPair>(
            TreeAccessorPair::__emplace_unique_accessor_pair(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetNodeAllocator {
    #[inline]
    pub unsafe fn insert_copy_node(this: *mut Self, __v: *const *mut Node) -> PairNodeTreeConstIterator {
        PairNodeTreeConstIterator::from_pair::<__tree_iterator<*mut Node, *mut __tree_node<*mut Node, *mut Node>>>(
            TreeNodeNodeAllocator::__emplace_unique_node(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetVoid {
    #[inline]
    pub unsafe fn insert_copy_void(this: *mut Self, __v: *const *mut rt::c_void) -> PairVoidTreeConstIterator {
        PairVoidTreeConstIterator::from_pair::<
            __tree_iterator<*mut rt::c_void, *mut __tree_node<*mut rt::c_void, *mut rt::c_void>>,
        >(TreeVoid::__emplace_unique_void(&raw mut (*this).__tree, __v))
    }

    #[inline]
    pub unsafe fn erase_void(
        this: *mut Self,
        __f: __tree_const_iterator<*mut rt::c_void, *mut __tree_node<*mut rt::c_void, *mut rt::c_void>>,
        __l: __tree_const_iterator<*mut rt::c_void, *mut __tree_node<*mut rt::c_void, *mut rt::c_void>>,
    ) -> __tree_const_iterator<*mut rt::c_void, *mut __tree_node<*mut rt::c_void, *mut rt::c_void>> {
        __tree_const_iterator::<*mut rt::c_void, *mut __tree_node<*mut rt::c_void, *mut rt::c_void>>::from___tree_iterator(TreeVoid::erase_with_l::<*mut rt::c_void, allocator<__tree_node<*mut rt::c_void, *mut rt::c_void>>>(&raw mut (*this).__tree, __f, __l))
    }
}

impl SetMemoryChunk {
    #[inline]
    pub unsafe fn insert_memory_chunk(
        this: *mut Self,
        __v: *mut *const MemoryChunk,
    ) -> PairMemoryChunkTreeConstIterator {
        PairMemoryChunkTreeConstIterator::from_pair::<
            __tree_iterator<*const MemoryChunk, *mut __tree_node<*const MemoryChunk, *const MemoryChunk>>,
        >(TreeMemoryChunk::__emplace_unique_memory_chunk(&raw mut (*this).__tree, __v))
    }

    #[inline]
    pub unsafe fn upper_bound_memory_chunk(
        this: *const Self,
        __k: *const *const MemoryChunk,
    ) -> __tree_const_iterator<*const MemoryChunk, *mut __tree_node<*const MemoryChunk, *const MemoryChunk>> {
        TreeMemoryChunk::__upper_bound_unique::<
            MemoryChunk,
            __lazy_synth_three_way_comparator_2<less<*const MemoryChunk>, *const MemoryChunk>,
        >(&raw const (*this).__tree, __k)
    }
}

impl SetHeapObjectHeader {
    #[inline]
    pub unsafe fn insert_heap_object_header(
        this: *mut Self,
        __v: *mut *mut HeapObjectHeader,
    ) -> PairHeapObjectHeaderTreeConstIterator {
        PairHeapObjectHeaderTreeConstIterator::from_pair::<
            __tree_iterator<*mut HeapObjectHeader, *mut __tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>>,
        >(TreeHeapObjectHeader::__emplace_unique_heap_object_header(&raw mut (*this).__tree, __v))
    }
}

impl SetNativeModule {
    #[inline]
    pub unsafe fn insert_native_module(
        this: *mut Self,
        __v: *mut shared_ptr<NativeModule>,
    ) -> pair<TreeConstIteratorNativeModule, bool> {
        pair::<TreeConstIteratorNativeModule, bool>::from_pair::<TreeIteratorNativeModule>(
            TreeNativeModuleSharedPtr::__emplace_unique_native_module_shared_ptr(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetVariable {
    #[inline]
    pub unsafe fn insert_variable(this: *mut Self, __v: *mut *mut Variable) -> PairVariablePtrTreeConstIterator {
        PairVariablePtrTreeConstIterator::from_pair::<
            __tree_iterator<*mut Variable, *mut __tree_node<*mut Variable, *mut Variable>>,
        >(TreeVariable::__emplace_unique_variable(&raw mut (*this).__tree, __v))
    }
}

impl SetRpoNumberAllocator {
    #[inline]
    pub unsafe fn insert_rpo_number(this: *mut Self, __v: *mut RpoNumber) -> PairRpoNumberTreeConstIterator {
        PairRpoNumberTreeConstIterator::from_pair::<__tree_iterator<RpoNumber, *mut __tree_node_2<RpoNumber>>>(
            TreeRpoNumberAllocator::__emplace_unique_rpo_number(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetBasicBlock {
    #[inline]
    pub unsafe fn insert_basic_block(this: *mut Self, __v: *mut *mut BasicBlock) -> PairBasicBlockTreeConstIterator {
        PairBasicBlockTreeConstIterator::from_pair::<
            __tree_iterator<*mut BasicBlock, *mut __tree_node<*mut BasicBlock, *mut BasicBlock>>,
        >(TreeBasicBlockBasicBlock::__emplace_unique_basic_block(&raw mut (*this).__tree, __v))
    }
}

impl SetU32ZoneAllocator {
    #[inline]
    pub unsafe fn find_mut_u32(
        this: *mut Self,
        __k: *const u32,
    ) -> __tree_const_iterator<u32, *mut __tree_node_2<u32>> {
        __tree_const_iterator::<u32, *mut __tree_node_2<u32>>::from___tree_iterator(
            TreeU32U32ZoneAllocator::find_mut_u32(&raw mut (*this).__tree, __k),
        )
    }
}

impl SetStringView {
    #[inline]
    pub unsafe fn count_string_view(this: *const Self, __k: *const string_view) -> usize {
        TreeI8CharTraitsStringView::__count_unique_string_view(&raw const (*this).__tree, __k)
    }
}

impl rt::Destroy for SetU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetU16) { SetU16::destroy_2(this) }
}

impl rt::Destroy for SetI32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetI32Allocator) { SetI32Allocator::destroy_2(this) }
}

impl rt::Destroy for SetNativeModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetNativeModule) { SetNativeModule::destroy_3(this) }
}

impl rt::Destroy for SetU32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetU32Allocator) { SetU32Allocator::destroy_2(this) }
}

impl rt::Destroy for SetUsizeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetUsizeAllocator) { SetUsizeAllocator::destroy(this) }
}

impl rt::Destroy for SetElementsKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetElementsKind) { SetElementsKind::destroy_2(this) }
}

impl rt::Destroy for SetSegmentedTableSegment_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetSegmentedTableSegment_2) { SetSegmentedTableSegment_2::destroy_2(this) }
}

impl rt::Destroy for SetAccessorPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetAccessorPair) { SetAccessorPair::destroy(this) }
}

impl rt::Destroy for SetVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetVariable) { SetVariable::destroy(this) }
}

impl rt::Destroy for SetNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetNodeAllocator) { SetNodeAllocator::destroy(this) }
}

impl rt::Destroy for SetRpoNumberAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetRpoNumberAllocator) { SetRpoNumberAllocator::destroy_2(this) }
}

impl rt::Destroy for SetBasicBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetBasicBlock) { SetBasicBlock::destroy(this) }
}

/// specialized algorithms:
#[inline]
pub unsafe fn swap(__x: *mut SetSegmentedTableSegment_2, __y: *mut SetSegmentedTableSegment_2) {
    SetSegmentedTableSegment_2::swap(__x, __y);
}

impl MultisetLiveRange {
    #[inline]
    pub unsafe fn construct_with_comp(
        this: *mut Self,
        __comp: UnhandledLiveRangeOrdering,
        __a: ZoneAllocator<*mut LiveRange>,
    ) {
        TreeLiveRange::construct_with_a(&raw mut (*this).__tree, __comp, __a);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TreeLiveRange::destroy::<__tree_node<*mut LiveRange, *mut LiveRange>>(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn begin_mut(
        this: *mut Self,
    ) -> __tree_const_iterator<*mut LiveRange, *mut __tree_node<*mut LiveRange, *mut LiveRange>> {
        __tree_const_iterator::<*mut LiveRange, *mut __tree_node<*mut LiveRange, *mut LiveRange>>::from___tree_iterator(
            TreeLiveRange::begin_mut::<__tree_node<*mut LiveRange, *mut LiveRange>>(&raw mut (*this).__tree),
        )
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { TreeLiveRange::size(&raw const (*this).__tree) == 0 }

    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __p: __tree_const_iterator<*mut LiveRange, *mut __tree_node<*mut LiveRange, *mut LiveRange>>,
    ) -> __tree_const_iterator<*mut LiveRange, *mut __tree_node<*mut LiveRange, *mut LiveRange>> {
        __tree_const_iterator::<*mut LiveRange, *mut __tree_node<*mut LiveRange, *mut LiveRange>>::from___tree_iterator(
            TreeLiveRange::erase(&raw mut (*this).__tree, __p),
        )
    }

    #[inline]
    pub unsafe fn erase_live_range(this: *mut Self, __k: *const *mut LiveRange) -> usize {
        TreeLiveRange::__erase_multi(&raw mut (*this).__tree, __k)
    }
}
