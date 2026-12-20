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
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::reverse_iterator;
use crate::lib::memory::{AllocatorSegmentedTableSegment_2, AllocatorVoidPtrTreeNode, allocator, eq};
use crate::lib::set::{
    MultisetLiveRange, SetAccessorPair, SetBasicBlock, SetElementsKind, SetI32Allocator, SetMemoryChunk,
    SetNativeModule, SetNodePtrAllocator, SetRpoNumberAllocator, SetSegmentedTableSegment_2, SetStoreOp, SetString16,
    SetStringString, SetStringView, SetU16, SetU32Allocator, SetUsizeAllocator, SetVariable, SetVoid,
    SetWeakCallbackItem,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{
    TreeConstIteratorI32, TreeConstIteratorLiveRange, TreeConstIteratorMemoryChunk,
    TreeConstIteratorSegmentedTableSegment_2, TreeConstIteratorStoreOp, TreeConstIteratorString16,
    TreeConstIteratorStringBasicString, TreeConstIteratorU16, TreeConstIteratorVoidPtr, TreeI32I32Allocator,
    TreeI8CharTraitsString, TreeI8CharTraitsStringView, TreeIteratorI32, TreeIteratorU16, TreeIteratorVoid,
    TreeMemoryChunk, TreeNodeI8CharTraitsString, TreeNodeSegmentedTableSegment_2, TreeOldToNewRememberedSetStruct,
    TreeSegmentedTableSegment_2, TreeString16, TreeU16, TreeUnhandledLiveRangeOrdering, TreeVoid, __tree_node,
    __tree_node_2,
};
use crate::lib::utility::{LazySynthThreeWayComparatorMemoryChunk, __lazy_synth_three_way_comparator, pair};
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::backend::register_allocator::{LiveRange, UnhandledLiveRangeOrdering};
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSetStruct;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::inspector::string_16::String16;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::segmented_table::SegmentedTableSegment;
use crate::src::zone::zone_allocator::ZoneAllocator;

impl SetWeakCallbackItem {
    #[inline]
    pub unsafe fn construct_with_comp(this: *mut Self, __comp: OldToNewRememberedSetStruct) {
        TreeOldToNewRememberedSetStruct::construct(&raw mut (*this).__tree, __comp);
    }
}

impl SetStringString {
    #[inline]
    pub unsafe fn construct_with_il_string_2(
        this: *mut Self,
        __il: initializer_list<basic_string<i8>>,
        __comp: less<basic_string<i8>>,
    ) {
        TreeI8CharTraitsString::construct(&raw mut (*this).__tree, __comp);
        Self::insert_with_last_string_2(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_with_last_string_2(
        this: *mut Self,
        __first: *const basic_string<i8>,
        __last: *const basic_string<i8>,
    ) {
        TreeI8CharTraitsString::__insert_range_unique::<TreeNodeI8CharTraitsString, basic_string<i8>>(
            &raw mut (*this).__tree,
            __first,
            __last,
        );
    }

    #[inline]
    pub unsafe fn find_str(this: *mut Self, __k: *const *const i8) -> TreeConstIteratorStringBasicString {
        TreeConstIteratorStringBasicString::from___tree_iterator(TreeI8CharTraitsString::find::<
            *const i8,
            TreeNodeI8CharTraitsString,
            (),
            (),
        >(&raw mut (*this).__tree, __k))
    }

    #[inline]
    pub unsafe fn find_str_const(this: *const Self, __k: *const *const i8) -> TreeConstIteratorStringBasicString {
        TreeI8CharTraitsString::find_const::<*const i8, TreeNodeI8CharTraitsString>(&raw const (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn count_string(this: *const Self, __k: *const basic_string<i8>) -> usize {
        TreeI8CharTraitsString::__count_unique_string_basic_string(&raw const (*this).__tree, __k)
    }
}

impl SetSegmentedTableSegment_2 {
    #[inline]
    pub unsafe fn rbegin_const(this: *const Self) -> reverse_iterator<TreeConstIteratorSegmentedTableSegment_2> {
        reverse_iterator::<TreeConstIteratorSegmentedTableSegment_2>::new(Self::end_const_2(this))
    }

    #[inline]
    pub unsafe fn rend_const(this: *const Self) -> reverse_iterator<TreeConstIteratorSegmentedTableSegment_2> {
        reverse_iterator::<TreeConstIteratorSegmentedTableSegment_2>::new(Self::begin_const_2(this))
    }

    #[inline]
    pub unsafe fn merge(this: *mut Self, __source: *mut Self) {
        rt::check!(eq::<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>(Self::get_allocator(__source), Self::get_allocator(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"set:837: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr()));
        TreeSegmentedTableSegment_2::__node_handle_merge_unique::<
            TreeNodeSegmentedTableSegment_2,
            SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
        >(&raw mut (*this).__tree, &raw mut (*__source).__tree);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __s: *mut Self) {
        TreeSegmentedTableSegment_2::swap_segmented_table_segment(&raw mut (*this).__tree, &raw mut (*__s).__tree);
    }

    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> AllocatorSegmentedTableSegment_2 {
        TreeSegmentedTableSegment_2::__alloc::<
            allocator<TreeNodeSegmentedTableSegment_2>,
            TreeNodeSegmentedTableSegment_2,
        >(&raw const (*this).__tree)
    }
}

impl SetStoreOp {
    #[inline]
    pub unsafe fn cend(this: *const Self) -> TreeConstIteratorStoreOp { Self::end_const(this) }
}

impl SetU16 {
    // modifiers:

    #[inline]
    pub unsafe fn emplace(this: *mut Self, __args: *mut u16) -> pair<TreeConstIteratorU16, bool> {
        pair::<TreeConstIteratorU16, bool>::from_pair_move::<TreeIteratorU16>(TreeU16::__emplace_unique_4::<*mut u16>(
            &raw mut (*this).__tree,
            __args,
        ))
    }
}

impl SetI32Allocator {
    #[inline]
    pub unsafe fn emplace(this: *mut Self, __args: *mut Builtin) -> pair<TreeConstIteratorI32, bool> {
        pair::<TreeConstIteratorI32, bool>::from_pair_move::<TreeIteratorI32>(
            TreeI32I32Allocator::__emplace_unique_6::<
                __tree_node_2<i32>,
                *mut Builtin,
                (),
                (),
                allocator<__tree_node_2<i32>>,
            >(&raw mut (*this).__tree, __args),
        )
    }

    #[inline]
    pub unsafe fn count_builtin(this: *const Self, __k: *const Builtin) -> usize {
        TreeI32I32Allocator::__count_unique_builtin(&raw const (*this).__tree, __k)
    }
}

impl SetVoid {
    #[inline]
    pub unsafe fn insert_void(this: *mut Self, __v: *const *mut rt::c_void) -> pair<TreeConstIteratorVoidPtr, bool> {
        pair::<TreeConstIteratorVoidPtr, bool>::from_pair_move::<TreeIteratorVoid>(TreeVoid::__emplace_unique_5::<
            __tree_node<*mut rt::c_void, *mut rt::c_void>,
            LessVoid,
            __lazy_synth_three_way_comparator<LessVoid, *mut rt::c_void>,
        >(
            &raw mut (*this).__tree, __v
        ))
    }

    #[inline]
    pub unsafe fn erase_void(
        this: *mut Self,
        __f: TreeConstIteratorVoidPtr,
        __l: TreeConstIteratorVoidPtr,
    ) -> TreeConstIteratorVoidPtr {
        TreeConstIteratorVoidPtr::from___tree_iterator(TreeVoid::erase_with_l::<
            *mut rt::c_void,
            AllocatorVoidPtrTreeNode,
        >(&raw mut (*this).__tree, __f, __l))
    }
}

impl SetString16 {
    #[inline]
    pub unsafe fn insert_tree_const_iterator_string16(
        this: *mut Self,
        __p: TreeConstIteratorString16,
        __v: *const String16,
    ) -> TreeConstIteratorString16 {
        TreeConstIteratorString16::from___tree_iterator(
            TreeString16::__emplace_hint_unique_string16(&raw mut (*this).__tree, __p, __v).first,
        )
    }
}

impl SetStringView {
    #[inline]
    pub unsafe fn count_string_view(this: *const Self, __k: *const basic_string_view<i8, CharTraitsI8>) -> usize {
        TreeI8CharTraitsStringView::__count_unique_string_view(&raw const (*this).__tree, __k)
    }
}

impl SetMemoryChunk {
    #[inline]
    pub unsafe fn upper_bound_memory_chunk(
        this: *const Self,
        __k: *const *const MemoryChunk,
    ) -> TreeConstIteratorMemoryChunk {
        TreeMemoryChunk::__upper_bound_unique_const::<MemoryChunk, LazySynthThreeWayComparatorMemoryChunk>(
            &raw const (*this).__tree,
            __k,
        )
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

impl rt::Destroy for SetNodePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetNodePtrAllocator) { SetNodePtrAllocator::destroy(this) }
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
        TreeUnhandledLiveRangeOrdering::construct_with_a(&raw mut (*this).__tree, __comp, __a);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TreeUnhandledLiveRangeOrdering::destroy::<__tree_node<*mut LiveRange, *mut LiveRange>>(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> TreeConstIteratorLiveRange {
        TreeConstIteratorLiveRange::from___tree_iterator(TreeUnhandledLiveRangeOrdering::begin::<
            __tree_node<*mut LiveRange, *mut LiveRange>,
        >(&raw mut (*this).__tree))
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        TreeUnhandledLiveRangeOrdering::size(&raw const (*this).__tree) == 0
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: TreeConstIteratorLiveRange) -> TreeConstIteratorLiveRange {
        TreeConstIteratorLiveRange::from___tree_iterator(TreeUnhandledLiveRangeOrdering::erase(
            &raw mut (*this).__tree,
            __p,
        ))
    }

    #[inline]
    pub unsafe fn erase_live_range(this: *mut Self, __k: *const *mut LiveRange) -> usize {
        TreeUnhandledLiveRangeOrdering::__erase_multi(&raw mut (*this).__tree, __k)
    }
}
