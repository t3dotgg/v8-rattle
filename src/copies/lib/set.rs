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
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::reverse_iterator;
use crate::lib::memory::{UniquePtrUsizeTreeNodeAllocator, allocator, eq};
use crate::lib::set::{
    SetAccessorPair, SetBasicBlock, SetBlock, SetElementsKind, SetI32AllocatorI32, SetJSInliningHeuristicCandidate,
    SetMemoryChunk, SetNativeModule, SetNodeAllocator, SetRpoNumberAllocator, SetSegmentedTableSegment_2, SetStoreOp,
    SetString16, SetStringString, SetStringView, SetU16, SetU32Allocator, SetUsizeAllocator, SetValueNodeTuple,
    SetVariable, SetVoid, SetWeakCallbackItem,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::{
    TreeConstIteratorSegmentedTableSegment_2, TreeConstIteratorStoreOp, TreeConstIteratorValueNode,
    __tree_const_iterator, __tree_node, __tree_node_2,
};
use crate::lib::utility::{PairI32TreeConstIteratorBool, PairU16TreeConstIterator};
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::js_inlining_heuristic::JSInliningHeuristicCandidate;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSetStruct;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::inspector::string_16::String16;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::segmented_table::SegmentedTableSegment;
use rt::{Place as _, Ptr, Text as _};

impl SetWeakCallbackItem {
    #[inline]
    pub unsafe fn construct_with_comp(&self, __comp: OldToNewRememberedSetStruct) { self.__tree.construct(__comp); }
}

impl SetBlock {
    #[inline]
    pub unsafe fn construct_copy(&self, __s: Ptr<Self>) { self.__tree.construct_copy(__s.__tree.p()); }
}

impl SetUsizeAllocator {
    #[inline]
    pub unsafe fn construct_copy_usize(&self, __s: Ptr<Self>) {
        self.__tree.construct_copy_2::<usize, UniquePtrUsizeTreeNodeAllocator>(__s.__tree.p());
    }
}

impl SetStringString {
    #[inline]
    pub unsafe fn construct_with_il_string(&self, __il: initializer_list<string>, __comp: less<string>) {
        self.__tree.construct(__comp);
        self.insert_copy_with_last_string(__il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_string(&self, __first: Ptr<string>, __last: Ptr<string>) {
        self.__tree.__insert_range_unique_string_2(__first, __last);
    }

    #[inline]
    pub unsafe fn find_str_mut(
        &self,
        __k: Ptr<Ptr<i8>>,
    ) -> __tree_const_iterator<string, Ptr<__tree_node<string, string>>> {
        __tree_const_iterator::from___tree_iterator(self.__tree.find_mut::<_, __tree_node<string, string>>(__k))
    }

    #[inline]
    pub unsafe fn find_str(
        &self,
        __k: Ptr<Ptr<i8>>,
    ) -> __tree_const_iterator<string, Ptr<__tree_node<string, string>>> {
        self.__tree.find::<_, __tree_node<string, string>>(__k)
    }

    #[inline]
    pub unsafe fn count_string(&self, __k: Ptr<string>) -> usize { self.__tree.__count_unique_string_basic_string(__k) }
}

impl SetSegmentedTableSegment_2 {
    #[inline]
    pub unsafe fn rbegin(&self) -> reverse_iterator<TreeConstIteratorSegmentedTableSegment_2> {
        reverse_iterator::new(self.end_2())
    }

    #[inline]
    pub unsafe fn rend(&self) -> reverse_iterator<TreeConstIteratorSegmentedTableSegment_2> {
        reverse_iterator::new(self.begin_2())
    }

    #[inline]
    pub unsafe fn merge(&self, __source: Ptr<Self>) {
        rt::check!(eq(__source.get_allocator(), self.get_allocator()), __libcpp_verbose_abort(c"%s".as_ptr(), c"set:837: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr() as *mut i8));
        self.__tree.__node_handle_merge_unique(__source.__tree.p());
    }

    #[inline]
    pub unsafe fn swap(&self, __s: Ptr<Self>) { self.__tree.swap(__s.__tree.p()); }

    #[inline]
    pub unsafe fn get_allocator(&self) -> allocator<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>> {
        self.__tree.__alloc::<allocator<__tree_node_2<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>>, __tree_node_2<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>>()
    }

    /// set operations:
    #[inline]
    pub unsafe fn find_mut_segmented_table_segment(
        &self,
        __k: Ptr<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
    ) -> TreeConstIteratorSegmentedTableSegment_2 {
        TreeConstIteratorSegmentedTableSegment_2::from___tree_iterator(
            self.__tree.find_mut_segmented_table_segment(__k),
        )
    }
}

impl SetI32AllocatorI32 {
    #[inline]
    pub unsafe fn cbegin(&self) -> __tree_const_iterator<i32, Ptr<__tree_node_2<i32>>> { self.begin_2() }

    // modifiers:

    #[inline]
    pub unsafe fn emplace(&self, __args: Ptr<Builtin>) -> PairI32TreeConstIteratorBool {
        PairI32TreeConstIteratorBool::from_pair(self.__tree.__emplace_unique_2::<Ptr<Builtin>>(__args))
    }

    #[inline]
    pub unsafe fn count_builtin(&self, __k: Ptr<Builtin>) -> usize { self.__tree.__count_unique_builtin(__k) }
}

impl SetStoreOp {
    #[inline]
    pub unsafe fn cend(&self) -> TreeConstIteratorStoreOp { self.end() }
}

impl SetU16 {
    #[inline]
    pub unsafe fn emplace(&self, __args: Ptr<u16>) -> PairU16TreeConstIterator {
        PairU16TreeConstIterator::from_pair(self.__tree.__emplace_unique_5::<Ptr<u16>, u16>(__args))
    }
}

impl SetString16 {
    #[inline]
    pub unsafe fn insert_tree_const_iterator_copy_string16(
        &self,
        __p: __tree_const_iterator<String16, Ptr<__tree_node<String16, String16>>>,
        __v: Ptr<String16>,
    ) -> __tree_const_iterator<String16, Ptr<__tree_node<String16, String16>>> {
        __tree_const_iterator::from___tree_iterator(
            self.__tree.__emplace_hint_unique_tree_const_iterator::<Ptr<String16>, String16>(__p, __v).first,
        )
    }
}

impl SetValueNodeTuple {
    #[inline]
    pub unsafe fn insert_copy_with_last_value_node(
        &self,
        __first: TreeConstIteratorValueNode,
        __last: TreeConstIteratorValueNode,
    ) {
        self.__tree.__insert_range_unique_value_node(__first, __last);
    }
}

impl SetJSInliningHeuristicCandidate {
    #[inline]
    pub unsafe fn erase(
        &self,
        __p: __tree_const_iterator<
            JSInliningHeuristicCandidate,
            Ptr<__tree_node<JSInliningHeuristicCandidate, JSInliningHeuristicCandidate>>,
        >,
    ) -> __tree_const_iterator<
        JSInliningHeuristicCandidate,
        Ptr<__tree_node<JSInliningHeuristicCandidate, JSInliningHeuristicCandidate>>,
    > {
        __tree_const_iterator::from___tree_iterator(self.__tree.erase(__p))
    }
}

impl SetVoid {
    #[inline]
    pub unsafe fn erase_void(
        &self,
        __f: __tree_const_iterator<Ptr<rt::c_void>, Ptr<__tree_node<Ptr<rt::c_void>, Ptr<rt::c_void>>>>,
        __l: __tree_const_iterator<Ptr<rt::c_void>, Ptr<__tree_node<Ptr<rt::c_void>, Ptr<rt::c_void>>>>,
    ) -> __tree_const_iterator<Ptr<rt::c_void>, Ptr<__tree_node<Ptr<rt::c_void>, Ptr<rt::c_void>>>> {
        __tree_const_iterator::from___tree_iterator(
            self.__tree
                .erase_with___tree_const_iterator::<_, allocator<__tree_node<Ptr<rt::c_void>, Ptr<rt::c_void>>>>(
                    __f, __l,
                ),
        )
    }
}

impl SetStringView {
    #[inline]
    pub unsafe fn count_string_view(&self, __k: Ptr<string_view>) -> usize {
        self.__tree.__count_unique_string_view(__k)
    }
}

impl SetMemoryChunk {
    #[inline]
    pub unsafe fn upper_bound_memory_chunk(
        &self,
        __k: Ptr<Ptr<MemoryChunk>>,
    ) -> __tree_const_iterator<Ptr<MemoryChunk>, Ptr<__tree_node<Ptr<MemoryChunk>, Ptr<MemoryChunk>>>> {
        self.__tree.__upper_bound_unique::<_, __tree_node<Ptr<MemoryChunk>, Ptr<MemoryChunk>>>(__k)
    }
}

impl rt::Destroy for SetU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetU16) { SetU16::destroy_2(&*this) }
}

impl rt::Destroy for SetI32AllocatorI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetI32AllocatorI32) { SetI32AllocatorI32::destroy_2(&*this) }
}

impl rt::Destroy for SetNativeModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetNativeModule) { SetNativeModule::destroy_3(&*this) }
}

impl rt::Destroy for SetU32Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetU32Allocator) { SetU32Allocator::destroy_2(&*this) }
}

impl rt::Destroy for SetUsizeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetUsizeAllocator) { SetUsizeAllocator::destroy(&*this) }
}

impl rt::Destroy for SetElementsKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetElementsKind) { SetElementsKind::destroy_2(&*this) }
}

impl rt::Destroy for SetSegmentedTableSegment_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetSegmentedTableSegment_2) { SetSegmentedTableSegment_2::destroy_2(&*this) }
}

impl rt::Destroy for SetAccessorPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetAccessorPair) { SetAccessorPair::destroy(&*this) }
}

impl rt::Destroy for SetVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetVariable) { SetVariable::destroy(&*this) }
}

impl rt::Destroy for SetNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetNodeAllocator) { SetNodeAllocator::destroy(&*this) }
}

impl rt::Destroy for SetRpoNumberAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetRpoNumberAllocator) { SetRpoNumberAllocator::destroy_2(&*this) }
}

impl rt::Destroy for SetBasicBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetBasicBlock) { SetBasicBlock::destroy(&*this) }
}

/// specialized algorithms:
#[inline]
pub unsafe fn swap(__x: Ptr<SetSegmentedTableSegment_2>, __y: Ptr<SetSegmentedTableSegment_2>) { __x.swap(__y); }
