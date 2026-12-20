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
    SetBasePage, SetF32, SetF64, SetI16, SetI32RecyclingZoneAllocator, SetI64, SetI8, SetInstructionOperandAllocator,
    SetIsize, SetNodeAllocator_2, SetNormalPage, SetOpIndexAllocator, SetPositionTableEntry, SetSmi,
    SetStringLengthThenLex, SetStringString, SetU64, SetU8, SetUsizeStrongRootAllocator, SetVoid, SetZoneIntAllocator,
    multiset,
};
use crate::lib::string::string;
use crate::lib::tree::{TreeI8CharTraitsString, TreeNodeNodeAllocator, __tree, __tree_const_iterator, __tree_node};
use crate::lib::utility::{
    PairInstructionOperandTreeConstIterator, PairUsizeTreeConstIterator, __lazy_synth_three_way_comparator_2,
};
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::compiler::backend::instruction::{CompareOperandModuloType, InstructionOperand};
use crate::src::compiler::node::Node;
use crate::src::heap::heap::StrongRootAllocatorUsize;
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;

impl SetPositionTableEntry {
    #[inline]
    pub unsafe fn construct_with_position_table_entry(
        this: *mut Self,
        __f: __wrap_iter<*const PositionTableEntry>,
        __l: __wrap_iter<*const PositionTableEntry>,
        __comp: PositionTableEntryComparer,
    ) {
        __tree::construct(&raw mut (*this).__tree, __comp);
        Self::insert_copy_with_last(this, __f, __l);
    }
}

impl SetStringString {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __s: *const Self) -> *mut Self {
        TreeI8CharTraitsString::assign(&raw mut (*this).__tree, &raw const (*__s).__tree);
        this
    }
}

impl SetUsizeStrongRootAllocator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tree::<usize, less<usize>, StrongRootAllocatorUsize>::destroy(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn insert_usize(this: *mut Self, __v: *mut usize) -> PairUsizeTreeConstIterator {
        PairUsizeTreeConstIterator::from_pair(__tree::__emplace_unique::<
            usize,
            _,
            __tree_node<usize, usize>,
            usize,
            (),
            StrongRootAllocator<__tree_node<usize, usize>>,
        >(&raw mut (*this).__tree, __v))
    }
}

impl SetInstructionOperandAllocator {
    #[inline]
    pub unsafe fn insert_copy_instruction_operand(
        this: *mut Self,
        __v: *const InstructionOperand,
    ) -> PairInstructionOperandTreeConstIterator {
        PairInstructionOperandTreeConstIterator::from_pair(__tree::__emplace_unique_5::<
            __tree_node<InstructionOperand, InstructionOperand>,
            InstructionOperand,
            __lazy_synth_three_way_comparator_2<CompareOperandModuloType, InstructionOperand>,
        >(&raw mut (*this).__tree, __v))
    }
}

impl SetStringLengthThenLex {
    #[inline]
    pub unsafe fn erase_string(
        this: *mut Self,
        __p: __tree_const_iterator<string, *mut __tree_node<string, string>>,
    ) -> __tree_const_iterator<string, *mut __tree_node<string, string>> {
        __tree_const_iterator::from___tree_iterator(__tree::erase_tree_const_iterator(&raw mut (*this).__tree, __p))
    }
}

impl rt::Destroy for SetBasePage {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetBasePage) { SetBasePage::destroy(this) }
}

impl rt::Destroy for SetF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetF64) { SetF64::destroy(this) }
}

impl rt::Destroy for SetF32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetF32) { SetF32::destroy_2(this) }
}

impl rt::Destroy for SetI32RecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetI32RecyclingZoneAllocator) { SetI32RecyclingZoneAllocator::destroy_2(this) }
}

impl rt::Destroy for SetZoneIntAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetZoneIntAllocator) { SetZoneIntAllocator::destroy(this) }
}

impl rt::Destroy for SetI64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetI64) { SetI64::destroy(this) }
}

impl rt::Destroy for SetIsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetIsize) { SetIsize::destroy(this) }
}

impl rt::Destroy for SetI16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetI16) { SetI16::destroy_2(this) }
}

impl rt::Destroy for SetI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetI8) { SetI8::destroy_2(this) }
}

impl rt::Destroy for SetU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetU8) { SetU8::destroy_2(this) }
}

impl rt::Destroy for SetU64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetU64) { SetU64::destroy(this) }
}

impl rt::Destroy for SetUsizeStrongRootAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetUsizeStrongRootAllocator) { SetUsizeStrongRootAllocator::destroy(this) }
}

impl rt::Destroy for SetNormalPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetNormalPage) { SetNormalPage::destroy(this) }
}

impl rt::Destroy for SetPositionTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPositionTableEntry) { SetPositionTableEntry::destroy(this) }
}

impl rt::Destroy for SetSmi {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetSmi) { SetSmi::destroy(this) }
}

impl rt::Destroy for SetInstructionOperandAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetInstructionOperandAllocator) { SetInstructionOperandAllocator::destroy(this) }
}

impl rt::Destroy for SetOpIndexAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetOpIndexAllocator) { SetOpIndexAllocator::destroy_2(this) }
}

impl rt::Destroy for SetNodeAllocator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetNodeAllocator_2) { SetNodeAllocator_2::destroy(this) }
}

impl rt::Destroy for SetVoid {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetVoid) { SetVoid::destroy(this) }
}

impl multiset<*mut Node> {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TreeNodeNodeAllocator::construct(&raw mut (*this).__tree, rt::zeroed!(less<*mut Node>));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TreeNodeNodeAllocator::destroy_4::<*mut Node, allocator<__tree_node<*mut Node, *mut Node>>>(
            &raw mut (*this).__tree,
        );
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator<*mut Node, *mut __tree_node<*mut Node, *mut Node>> {
        TreeNodeNodeAllocator::begin::<__tree_node<*mut Node, *mut Node>>(&raw const (*this).__tree)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator<*mut Node, *mut __tree_node<*mut Node, *mut Node>> {
        TreeNodeNodeAllocator::end::<__tree_node<*mut Node, *mut Node>>(&raw const (*this).__tree)
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { TreeNodeNodeAllocator::size(&raw const (*this).__tree) }

    #[inline]
    pub unsafe fn insert_node(
        this: *mut Self,
        __v: *mut Node,
    ) -> __tree_const_iterator<*mut Node, *mut __tree_node<*mut Node, *mut Node>> {
        __tree_const_iterator::from___tree_iterator(TreeNodeNodeAllocator::__emplace_multi::<*mut Node, _>(
            &raw mut (*this).__tree,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const *mut Node) -> usize {
        TreeNodeNodeAllocator::__count_multi(&raw const (*this).__tree, __k)
    }
}

impl rt::Destroy for multiset<*mut Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut multiset<*mut Node>) { <multiset<*mut Node>>::destroy(this) }
}

#[inline]
pub unsafe fn eq(__x: *const multiset<*mut Node>, __y: *const multiset<*mut Node>) -> bool {
    <multiset<*mut Node>>::size(__x) == <multiset<*mut Node>>::size(__y)
        && equal::<
            _,
            _,
            __tree_const_iterator<*mut Node, *mut __tree_node<*mut Node, *mut Node>>,
            _,
            UnwrapIterImplNode,
            UnwrapIterImplNode,
        >(
            <multiset<*mut Node>>::begin(__x), <multiset<*mut Node>>::end(__x), <multiset<*mut Node>>::begin(__y)
        )
}
