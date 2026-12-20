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
use crate::lib::memory::{allocator, eq};
use crate::lib::set::{
    MultisetLiveRange, SetAccessorPair, SetBasicBlock, SetElementsKind, SetI32Allocator, SetMemoryChunk,
    SetNativeModule, SetNodeAllocator, SetRpoNumberAllocator, SetSegmentedTableSegment_2, SetStoreOp, SetString16,
    SetStringString, SetStringView, SetU16, SetU32Allocator, SetUsizeAllocator, SetVariable, SetVoid,
    SetWeakCallbackItem,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::{
    TreeConstIteratorSegmentedTableSegment_2, TreeConstIteratorStoreOp, TreeI32I32Allocator, TreeI8CharTraitsString,
    TreeI8CharTraitsStringView, TreeLiveRange, TreeMemoryChunk, TreeSegmentedTableSegment_2, TreeString16, TreeU16,
    TreeVoid, __tree, __tree_const_iterator, __tree_node, __tree_node_2,
};
use crate::lib::utility::{PairI32TreeConstIteratorBool, PairU16TreeConstIterator, __lazy_synth_three_way_comparator_2};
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
        __tree::construct(&raw mut (*this).__tree, __comp);
    }
}

impl SetStringString {
    #[inline]
    pub unsafe fn construct_with_il_string_2(this: *mut Self, __il: initializer_list<string>, __comp: less<string>) {
        TreeI8CharTraitsString::construct(&raw mut (*this).__tree, __comp);
        Self::insert_copy_with_last_string_2(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_string_2(this: *mut Self, __first: *const string, __last: *const string) {
        TreeI8CharTraitsString::__insert_range_unique_string_ptr_2(&raw mut (*this).__tree, __first, __last);
    }

    #[inline]
    pub unsafe fn find_str_mut(
        this: *mut Self,
        __k: *const *const i8,
    ) -> __tree_const_iterator<string, *mut __tree_node<string, string>> {
        __tree_const_iterator::from___tree_iterator(TreeI8CharTraitsString::find_mut::<
            _,
            __tree_node<string, string>,
            (),
            (),
        >(&raw mut (*this).__tree, __k))
    }

    #[inline]
    pub unsafe fn find_str(
        this: *const Self,
        __k: *const *const i8,
    ) -> __tree_const_iterator<string, *mut __tree_node<string, string>> {
        TreeI8CharTraitsString::find::<_, __tree_node<string, string>>(&raw const (*this).__tree, __k)
    }

    #[inline]
    pub unsafe fn count_string(this: *const Self, __k: *const string) -> usize {
        TreeI8CharTraitsString::__count_unique_string_basic_string(&raw const (*this).__tree, __k)
    }
}

impl SetSegmentedTableSegment_2 {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator<TreeConstIteratorSegmentedTableSegment_2> {
        reverse_iterator::new(Self::end_2(this))
    }

    #[inline]
    pub unsafe fn rend(this: *const Self) -> reverse_iterator<TreeConstIteratorSegmentedTableSegment_2> {
        reverse_iterator::new(Self::begin_2(this))
    }

    #[inline]
    pub unsafe fn merge(this: *mut Self, __source: *mut Self) {
        rt::check!(eq(Self::get_allocator(__source), Self::get_allocator(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"set:837: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr()));
        TreeSegmentedTableSegment_2::__node_handle_merge_unique::<
            __tree_node_2<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
            _,
        >(&raw mut (*this).__tree, &raw mut (*__source).__tree);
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
}

impl SetStoreOp {
    #[inline]
    pub unsafe fn cend(this: *const Self) -> TreeConstIteratorStoreOp { Self::end(this) }
}

impl SetU16 {
    // modifiers:

    #[inline]
    pub unsafe fn emplace(this: *mut Self, __args: *mut u16) -> PairU16TreeConstIterator {
        PairU16TreeConstIterator::from_pair(TreeU16::__emplace_unique_2::<*mut u16>(&raw mut (*this).__tree, __args))
    }
}

impl SetI32Allocator {
    #[inline]
    pub unsafe fn emplace(this: *mut Self, __args: *mut Builtin) -> PairI32TreeConstIteratorBool {
        PairI32TreeConstIteratorBool::from_pair(TreeI32I32Allocator::__emplace_unique::<
            *mut Builtin,
            _,
            __tree_node_2<i32>,
            Builtin,
            (),
            allocator<__tree_node_2<i32>>,
        >(&raw mut (*this).__tree, __args))
    }

    #[inline]
    pub unsafe fn count_builtin(this: *const Self, __k: *const Builtin) -> usize {
        TreeI32I32Allocator::__count_unique_builtin(&raw const (*this).__tree, __k)
    }
}

impl SetString16 {
    #[inline]
    pub unsafe fn insert_tree_const_iterator_copy_string16(
        this: *mut Self,
        __p: __tree_const_iterator<String16, *mut __tree_node<String16, String16>>,
        __v: *const String16,
    ) -> __tree_const_iterator<String16, *mut __tree_node<String16, String16>> {
        __tree_const_iterator::from___tree_iterator(
            TreeString16::__emplace_hint_unique::<
                *const String16,
                _,
                String16,
                LessVoid,
                __lazy_synth_three_way_comparator_2<LessVoid, String16>,
                LessVoid,
            >(&raw mut (*this).__tree, __p, __v)
            .first,
        )
    }
}

impl SetVoid {
    #[inline]
    pub unsafe fn erase_void(
        this: *mut Self,
        __f: __tree_const_iterator<*mut rt::c_void, *mut __tree_node<*mut rt::c_void, *mut rt::c_void>>,
        __l: __tree_const_iterator<*mut rt::c_void, *mut __tree_node<*mut rt::c_void, *mut rt::c_void>>,
    ) -> __tree_const_iterator<*mut rt::c_void, *mut __tree_node<*mut rt::c_void, *mut rt::c_void>> {
        __tree_const_iterator::from___tree_iterator(TreeVoid::erase_with___tree_const_iterator::<
            _,
            allocator<__tree_node<*mut rt::c_void, *mut rt::c_void>>,
        >(&raw mut (*this).__tree, __f, __l))
    }
}

impl SetStringView {
    #[inline]
    pub unsafe fn count_string_view(this: *const Self, __k: *const string_view) -> usize {
        TreeI8CharTraitsStringView::__count_unique_string_view(&raw const (*this).__tree, __k)
    }
}

impl SetMemoryChunk {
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
        TreeLiveRange::construct_with_value(&raw mut (*this).__tree, __comp, __a);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TreeLiveRange::destroy::<__tree_node<*mut LiveRange, *mut LiveRange>>(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn begin_mut(
        this: *mut Self,
    ) -> __tree_const_iterator<*mut LiveRange, *mut __tree_node<*mut LiveRange, *mut LiveRange>> {
        __tree_const_iterator::from___tree_iterator(TreeLiveRange::begin_mut::<
            __tree_node<*mut LiveRange, *mut LiveRange>,
        >(&raw mut (*this).__tree))
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { TreeLiveRange::size(&raw const (*this).__tree) == 0 }

    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __p: __tree_const_iterator<*mut LiveRange, *mut __tree_node<*mut LiveRange, *mut LiveRange>>,
    ) -> __tree_const_iterator<*mut LiveRange, *mut __tree_node<*mut LiveRange, *mut LiveRange>> {
        __tree_const_iterator::from___tree_iterator(TreeLiveRange::erase(&raw mut (*this).__tree, __p))
    }

    #[inline]
    pub unsafe fn erase_live_range(this: *mut Self, __k: *const *mut LiveRange) -> usize {
        TreeLiveRange::__erase_multi(&raw mut (*this).__tree, __k)
    }
}
