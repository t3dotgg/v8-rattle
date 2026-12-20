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

use crate::lib::algorithm::{UnwrapIterImplFalse, equal};
use crate::lib::functional::less;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::AllocatorNodePtrTreeNode;
use crate::lib::set::{
    SetBasePage, SetF32, SetF64, SetI16, SetI32RecyclingZoneAllocator, SetI64, SetI8, SetInstructionOperandAllocator,
    SetIsize, SetNodePtrAllocator_2, SetNormalPage, SetOpIndexAllocator, SetPositionTableEntry, SetSmi,
    SetStringLengthThenLex, SetStringString, SetU64, SetU8, SetUsizeStrongRootAllocator, SetVoid, SetZoneIntAllocator,
    multiset,
};
use crate::lib::tree::{
    TreeCompareOperandModuloType, TreeConstIteratorInstructionOperand, TreeConstIteratorNodePtr,
    TreeConstIteratorStringBasicString, TreeI8CharTraitsLengthThenLex, TreeI8CharTraitsString,
    TreeIteratorInstructionOperand_2, TreeNodePtrNodePtrAllocator, TreePositionTableEntryComparer,
    TreeUsizeUsizeStrongRootAllocator, __tree_node,
};
use crate::lib::utility::{__lazy_synth_three_way_comparator, pair};
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::compiler::backend::instruction::{CompareOperandModuloType, InstructionOperand};
use crate::src::compiler::node::Node;
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;

impl SetPositionTableEntry {
    #[inline]
    pub unsafe fn construct_with_f(
        this: *mut Self,
        __f: __wrap_iter<*const PositionTableEntry>,
        __l: __wrap_iter<*const PositionTableEntry>,
        __comp: PositionTableEntryComparer,
    ) {
        TreePositionTableEntryComparer::construct(&raw mut (*this).__tree, __comp);
        Self::insert_with_last::<__wrap_iter<*const PositionTableEntry>, (), ()>(this, __f, __l);
    }
}

impl SetStringString {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __s: *const Self) -> *mut Self {
        TreeI8CharTraitsString::assign_string_basic_string(&raw mut (*this).__tree, &raw const (*__s).__tree);
        this
    }
}

impl SetUsizeStrongRootAllocator {
    #[inline]
    pub unsafe fn destroy_usize(this: *mut Self) {
        TreeUsizeUsizeStrongRootAllocator::destroy_usize(&raw mut (*this).__tree);
    }
}

impl SetInstructionOperandAllocator {
    #[inline]
    pub unsafe fn insert_instruction_operand(
        this: *mut Self,
        __v: *const InstructionOperand,
    ) -> pair<TreeConstIteratorInstructionOperand, bool> {
        pair::<TreeConstIteratorInstructionOperand, bool>::from_pair_move::<TreeIteratorInstructionOperand_2>(
            TreeCompareOperandModuloType::__emplace_unique_5::<
                __tree_node<InstructionOperand, InstructionOperand>,
                __lazy_synth_three_way_comparator<CompareOperandModuloType, InstructionOperand>,
                (),
            >(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetStringLengthThenLex {
    #[inline]
    pub unsafe fn erase_string(
        this: *mut Self,
        __p: TreeConstIteratorStringBasicString,
    ) -> TreeConstIteratorStringBasicString {
        TreeConstIteratorStringBasicString::from___tree_iterator(
            TreeI8CharTraitsLengthThenLex::erase_tree_const_iterator(&raw mut (*this).__tree, __p),
        )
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
    unsafe fn destroy(this: *mut SetZoneIntAllocator) { SetZoneIntAllocator::destroy_5(this) }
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
    unsafe fn destroy(this: *mut SetUsizeStrongRootAllocator) { SetUsizeStrongRootAllocator::destroy_usize(this) }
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

impl rt::Destroy for SetNodePtrAllocator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetNodePtrAllocator_2) { SetNodePtrAllocator_2::destroy(this) }
}

impl rt::Destroy for SetVoid {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetVoid) { SetVoid::destroy(this) }
}

impl multiset<*mut Node> {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TreeNodePtrNodePtrAllocator::construct(&raw mut (*this).__tree, rt::zeroed!(less<*mut Node>));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TreeNodePtrNodePtrAllocator::destroy_3::<*mut Node, AllocatorNodePtrTreeNode>(&raw mut (*this).__tree);
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> TreeConstIteratorNodePtr {
        TreeNodePtrNodePtrAllocator::begin_const::<__tree_node<*mut Node, *mut Node>>(&raw const (*this).__tree)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> TreeConstIteratorNodePtr {
        TreeNodePtrNodePtrAllocator::end_const::<__tree_node<*mut Node, *mut Node>>(&raw const (*this).__tree)
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { TreeNodePtrNodePtrAllocator::size(&raw const (*this).__tree) }

    #[inline]
    pub unsafe fn insert_node(this: *mut Self, __v: *mut Node) -> TreeConstIteratorNodePtr {
        TreeConstIteratorNodePtr::from___tree_iterator(TreeNodePtrNodePtrAllocator::__emplace_multi::<
            *mut Node,
            *mut Node,
        >(&raw mut (*this).__tree, __v))
    }

    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const *mut Node) -> usize {
        TreeNodePtrNodePtrAllocator::__count_multi(&raw const (*this).__tree, __k)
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
            TreeConstIteratorNodePtr,
            TreeConstIteratorNodePtr,
            TreeConstIteratorNodePtr,
            TreeConstIteratorNodePtr,
            UnwrapIterImplFalse<TreeConstIteratorNodePtr>,
            UnwrapIterImplFalse<TreeConstIteratorNodePtr>,
        >(
            <multiset<*mut Node>>::begin_const(__x),
            <multiset<*mut Node>>::end(__x),
            <multiset<*mut Node>>::begin_const(__y),
        )
}
