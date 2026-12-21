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

use crate::include::v8_internal::StrongRootAllocator;
use crate::lib::algorithm::{UnwrapIterImplNode, equal};
use crate::lib::functional::less;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::set::{
    SetBasePage, SetF32, SetF64, SetI16, SetI32AllocatorIterationOrder, SetI32RecyclingZoneAllocator, SetI64, SetI8,
    SetInstructionOperandAllocator, SetIsize, SetNodeAllocator_2, SetNormalPage, SetOpIndexAllocator,
    SetPositionTableEntry, SetSmi, SetStringLengthThenLex, SetStringString, SetU64, SetU8, SetUsizeStrongRootAllocator,
    SetVoid, SetZoneIntAllocator,
};
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeNodeAllocator, __tree_const_iterator, __tree_node, __tree_node_2};
use crate::lib::utility::PairUsizeTreeConstIterator;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::compiler::node::Node;
use crate::src::heap::heap::StrongRootAllocatorUsize;
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
use rt::{Place as _, Ptr, Text as _};

impl SetPositionTableEntry {
    #[inline]
    pub unsafe fn construct_with_position_table_entry(
        &self,
        __f: __wrap_iter<Ptr<PositionTableEntry>>,
        __l: __wrap_iter<Ptr<PositionTableEntry>>,
        __comp: PositionTableEntryComparer,
    ) {
        self.__tree.construct(__comp);
        self.insert_copy_with_last(__f, __l);
    }
}

impl SetStringString {
    #[inline]
    pub unsafe fn assign(&self, __s: Ptr<Self>) -> Ptr<Self> {
        self.__tree.assign(__s.__tree.p());
        self.p()
    }
}

impl SetUsizeStrongRootAllocator {
    #[inline]
    pub unsafe fn construct_with_value(&self, __a: Ptr<StrongRootAllocatorUsize>) {
        self.__tree.construct_from_usize(__a);
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.__tree.destroy_3::<usize, StrongRootAllocator<__tree_node<usize, usize>>>(); }

    #[inline]
    pub unsafe fn insert(&self, __v: Ptr<usize>) -> PairUsizeTreeConstIterator {
        PairUsizeTreeConstIterator::from_pair(
            self.__tree.__emplace_unique_6::<usize, _, usize, StrongRootAllocator<__tree_node<usize, usize>>>(__v),
        )
    }
}

impl SetStringLengthThenLex {
    #[inline]
    pub unsafe fn erase_string(
        &self,
        __p: __tree_const_iterator<string, Ptr<__tree_node<string, string>>>,
    ) -> __tree_const_iterator<string, Ptr<__tree_node<string, string>>> {
        __tree_const_iterator::from___tree_iterator(self.__tree.erase_tree_const_iterator(__p))
    }
}

impl rt::Destroy for SetBasePage {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetBasePage) { SetBasePage::destroy(&*this) }
}

impl rt::Destroy for SetF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetF64) { SetF64::destroy(&*this) }
}

impl rt::Destroy for SetF32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetF32) { SetF32::destroy_2(&*this) }
}

impl rt::Destroy for SetI32RecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetI32RecyclingZoneAllocator) {
        SetI32RecyclingZoneAllocator::destroy::<__tree_node_2<i32>>(&*this)
    }
}

impl rt::Destroy for SetZoneIntAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetZoneIntAllocator) { SetZoneIntAllocator::destroy::<__tree_node_2<i32>>(&*this) }
}

impl rt::Destroy for SetI32AllocatorIterationOrder {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetI32AllocatorIterationOrder) { SetI32AllocatorIterationOrder::destroy_2(&*this) }
}

impl rt::Destroy for SetI64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetI64) { SetI64::destroy(&*this) }
}

impl rt::Destroy for SetIsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetIsize) { SetIsize::destroy(&*this) }
}

impl rt::Destroy for SetI16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetI16) { SetI16::destroy_2(&*this) }
}

impl rt::Destroy for SetI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetI8) { SetI8::destroy_2(&*this) }
}

impl rt::Destroy for SetU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetU8) { SetU8::destroy_2(&*this) }
}

impl rt::Destroy for SetU64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetU64) { SetU64::destroy(&*this) }
}

impl rt::Destroy for SetUsizeStrongRootAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetUsizeStrongRootAllocator) { SetUsizeStrongRootAllocator::destroy(&*this) }
}

impl rt::Destroy for SetNormalPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetNormalPage) { SetNormalPage::destroy(&*this) }
}

impl rt::Destroy for SetPositionTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPositionTableEntry) { SetPositionTableEntry::destroy(&*this) }
}

impl rt::Destroy for SetSmi {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetSmi) { SetSmi::destroy(&*this) }
}

impl rt::Destroy for SetInstructionOperandAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetInstructionOperandAllocator) { SetInstructionOperandAllocator::destroy(&*this) }
}

impl rt::Destroy for SetOpIndexAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetOpIndexAllocator) { SetOpIndexAllocator::destroy_2(&*this) }
}

impl rt::Destroy for SetNodeAllocator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetNodeAllocator_2) { SetNodeAllocator_2::destroy(&*this) }
}

impl rt::Destroy for SetVoid {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetVoid) { SetVoid::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multiset {
    pub __tree: TreeNodeNodeAllocator,
}

impl multiset {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn construct(&self) { self.__tree.construct(rt::zeroed!(less<Ptr<Node>>)); }

    #[inline]
    pub unsafe fn destroy(&self) { self.__tree.destroy_3::<Ptr<Node>, allocator<__tree_node<Ptr<Node>, Ptr<Node>>>>(); }

    #[inline]
    pub unsafe fn begin(&self) -> __tree_const_iterator<Ptr<Node>, Ptr<__tree_node<Ptr<Node>, Ptr<Node>>>> {
        self.__tree.begin::<__tree_node<Ptr<Node>, Ptr<Node>>>()
    }

    #[inline]
    pub unsafe fn end(&self) -> __tree_const_iterator<Ptr<Node>, Ptr<__tree_node<Ptr<Node>, Ptr<Node>>>> {
        self.__tree.end::<__tree_node<Ptr<Node>, Ptr<Node>>>()
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.__tree.size() }

    #[inline]
    pub unsafe fn insert_copy(
        &self,
        __v: Ptr<Node>,
    ) -> __tree_const_iterator<Ptr<Node>, Ptr<__tree_node<Ptr<Node>, Ptr<Node>>>> {
        __tree_const_iterator::from___tree_iterator(self.__tree.__emplace_multi::<Ptr<Ptr<Node>>, _>(__v))
    }

    #[inline]
    pub unsafe fn insert(
        &self,
        __v: Ptr<Node>,
    ) -> __tree_const_iterator<Ptr<Node>, Ptr<__tree_node<Ptr<Node>, Ptr<Node>>>> {
        __tree_const_iterator::from___tree_iterator(self.__tree.__emplace_multi::<Ptr<Node>, _>(__v))
    }

    #[inline]
    pub unsafe fn count(&self, __k: Ptr<Ptr<Node>>) -> usize { self.__tree.__count_multi(__k) }
}

impl rt::Destroy for multiset {
    #[inline(always)]
    unsafe fn destroy(this: *mut multiset) { multiset::destroy(&*this) }
}

#[inline]
pub unsafe fn eq(__x: Ptr<multiset>, __y: Ptr<multiset>) -> bool {
    __x.size() == __y.size()
        && equal::<
            _,
            _,
            __tree_const_iterator<Ptr<Node>, Ptr<__tree_node<Ptr<Node>, Ptr<Node>>>>,
            _,
            UnwrapIterImplNode,
            UnwrapIterImplNode,
        >(__x.begin(), __x.end(), __y.begin())
}
