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

use crate::lib::algorithm::{UnwrapIterImplNode, equal};
use crate::lib::functional::less;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::set::{
    RuneRangeSet, SetBasePage, SetCopyAssignable, SetF32, SetF64, SetI16, SetI32Allocator,
    SetI32RecyclingZoneAllocator, SetI64, SetI8, SetInstructionOperandAllocator, SetIsize, SetMoveAssignable,
    SetNodeAllocator_2, SetNormalPage, SetNotAssignable, SetOpIndexAllocator, SetPositionTableEntry, SetSmi,
    SetStringLengthThenLex, SetStringString, SetU16, SetU32Allocator, SetU64, SetU8, SetUsizeAllocator,
    SetUsizeStrongRootAllocator, SetVoid, SetZoneIntAllocator, multiset,
};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeBasePage, TreeCopyAssignable, TreeF32, TreeF64F64, TreeI16, TreeI32I32Allocator, TreeI64, TreeI8,
    TreeI8CharTraitsString, TreeIsize, TreeMoveAssignable, TreeNodeNodeAllocator, TreeNodeNodeAllocator_2,
    TreeNormalPage, TreeNotAssignable, TreeOpIndexAllocator, TreeSmi, TreeU16, TreeU32U32Allocator, TreeU64, TreeU8,
    TreeUsizeUsize, TreeVoid, __tree, __tree_const_iterator, __tree_iterator, __tree_node, __tree_node_2,
};
use crate::lib::utility::{
    PairBasePageTreeConstIterator, PairCopyAssignableTreeConstIterator, PairF32TreeConstIterator,
    PairF64TreeConstIterator, PairI16TreeConstIterator, PairI32TreeConstIteratorBool, PairI64TreeConstIterator,
    PairI8TreeConstIterator, PairInstructionOperandTreeConstIterator, PairIsizeTreeConstIterator,
    PairMoveAssignableTreeConstIterator, PairNodeTreeConstIterator_2, PairNormalPageTreeConstIterator,
    PairNotAssignableTreeConstIterator, PairOpIndexTreeConstIterator, PairRuneRangeTreeConstIterator,
    PairSmiTreeConstIterator, PairStringTreeConstIterator, PairU16TreeConstIterator, PairU32TreeConstIterator,
    PairU64TreeConstIterator, PairU8TreeConstIterator, PairUsizeTreeConstIterator, PairVoidTreeConstIterator,
};
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::compiler::node;
use crate::src::compiler::backend::instruction::{CompareOperandModuloType, InstructionOperand};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::heap::StrongRootAllocatorUsize;
use crate::src::heap::normal_page::NormalPage;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::regexp::regexp_nodes::Node;
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable};
use crate::third_party::re2::src::re2::prefilter::LengthThenLex;
use crate::third_party::re2::src::re2::regexp::{RuneRange, RuneRangeLess};

impl SetPositionTableEntry {
    #[inline]
    pub unsafe fn construct_with_f(
        this: *mut Self,
        __f: __wrap_iter<*const PositionTableEntry>,
        __l: __wrap_iter<*const PositionTableEntry>,
        __comp: PositionTableEntryComparer,
    ) {
        __tree::<PositionTableEntry, PositionTableEntryComparer, allocator<PositionTableEntry>>::construct(
            &raw mut (*this).__tree,
            __comp,
        );
        Self::insert_copy_with_last::<__wrap_iter<*const PositionTableEntry>>(this, __f, __l);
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
        PairUsizeTreeConstIterator::from_pair::<__tree_iterator<usize, *mut __tree_node<usize, usize>>>(
            __tree::<usize, less<usize>, StrongRootAllocatorUsize>::__emplace_unique(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetCopyAssignable {
    #[inline]
    pub unsafe fn insert_copy_copy_assignable(
        this: *mut Self,
        __v: *const *const CopyAssignable,
    ) -> PairCopyAssignableTreeConstIterator {
        PairCopyAssignableTreeConstIterator::from_pair::<
            __tree_iterator<*const CopyAssignable, *mut __tree_node<*const CopyAssignable, *const CopyAssignable>>,
        >(TreeCopyAssignable::__emplace_unique_copy_assignable(&raw mut (*this).__tree, __v))
    }
}

impl SetMoveAssignable {
    #[inline]
    pub unsafe fn insert_copy_move_assignable(
        this: *mut Self,
        __v: *const *const MoveAssignable,
    ) -> PairMoveAssignableTreeConstIterator {
        PairMoveAssignableTreeConstIterator::from_pair::<
            __tree_iterator<*const MoveAssignable, *mut __tree_node<*const MoveAssignable, *const MoveAssignable>>,
        >(TreeMoveAssignable::__emplace_unique_move_assignable(&raw mut (*this).__tree, __v))
    }
}

impl SetNotAssignable {
    #[inline]
    pub unsafe fn insert_copy_not_assignable(
        this: *mut Self,
        __v: *const *const NotAssignable,
    ) -> PairNotAssignableTreeConstIterator {
        PairNotAssignableTreeConstIterator::from_pair::<
            __tree_iterator<*const NotAssignable, *mut __tree_node<*const NotAssignable, *const NotAssignable>>,
        >(TreeNotAssignable::__emplace_unique_not_assignable(&raw mut (*this).__tree, __v))
    }
}

impl SetBasePage {
    #[inline]
    pub unsafe fn insert_copy_base_page(this: *mut Self, __v: *const *mut BasePage) -> PairBasePageTreeConstIterator {
        PairBasePageTreeConstIterator::from_pair::<
            __tree_iterator<*mut BasePage, *mut __tree_node<*mut BasePage, *mut BasePage>>,
        >(TreeBasePage::__emplace_unique_base_page(&raw mut (*this).__tree, __v))
    }
}

impl SetF64 {
    #[inline]
    pub unsafe fn insert_copy_f64(this: *mut Self, __v: *const f64) -> PairF64TreeConstIterator {
        PairF64TreeConstIterator::from_pair::<__tree_iterator<f64, *mut __tree_node<f64, f64>>>(
            TreeF64F64::__emplace_unique_f64(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetF32 {
    #[inline]
    pub unsafe fn insert_copy_f32(this: *mut Self, __v: *const f32) -> PairF32TreeConstIterator {
        PairF32TreeConstIterator::from_pair::<__tree_iterator<f32, *mut __tree_node_2<f32>>>(
            TreeF32::__emplace_unique_f32(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetI64 {
    #[inline]
    pub unsafe fn insert_copy_i64(this: *mut Self, __v: *const i64) -> PairI64TreeConstIterator {
        PairI64TreeConstIterator::from_pair::<__tree_iterator<i64, *mut __tree_node<i64, i64>>>(
            TreeI64::__emplace_unique_i64(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetIsize {
    #[inline]
    pub unsafe fn insert_copy_isize(this: *mut Self, __v: *const isize) -> PairIsizeTreeConstIterator {
        PairIsizeTreeConstIterator::from_pair::<__tree_iterator<isize, *mut __tree_node<isize, isize>>>(
            TreeIsize::__emplace_unique_isize(&raw mut (*this).__tree, __v),
        )
    }

    #[inline]
    pub unsafe fn insert_isize(this: *mut Self, __v: *mut isize) -> PairIsizeTreeConstIterator {
        PairIsizeTreeConstIterator::from_pair::<__tree_iterator<isize, *mut __tree_node<isize, isize>>>(
            TreeIsize::__emplace_unique_isize_move(&raw mut (*this).__tree, __v),
        )
    }
}

impl RuneRangeSet {
    #[inline]
    pub unsafe fn insert_copy_rune_range(this: *mut Self, __v: *const RuneRange) -> PairRuneRangeTreeConstIterator {
        PairRuneRangeTreeConstIterator::from_pair::<__tree_iterator<RuneRange, *mut __tree_node_2<RuneRange>>>(
            __tree::<RuneRange, RuneRangeLess, allocator<RuneRange>>::__emplace_unique_rune_range(
                &raw mut (*this).__tree,
                __v,
            ),
        )
    }

    #[inline]
    pub unsafe fn insert_rune_range_less(this: *mut Self, __v: *mut RuneRange) -> PairRuneRangeTreeConstIterator {
        PairRuneRangeTreeConstIterator::from_pair::<__tree_iterator<RuneRange, *mut __tree_node_2<RuneRange>>>(
            __tree::<RuneRange, RuneRangeLess, allocator<RuneRange>>::__emplace_unique_rune_range_move(
                &raw mut (*this).__tree,
                __v,
            ),
        )
    }
}

impl SetI16 {
    #[inline]
    pub unsafe fn insert_copy_i16(this: *mut Self, __v: *const i16) -> PairI16TreeConstIterator {
        PairI16TreeConstIterator::from_pair::<__tree_iterator<i16, *mut __tree_node_2<i16>>>(
            TreeI16::__emplace_unique_i16(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetI8 {
    #[inline]
    pub unsafe fn insert_copy_i8(this: *mut Self, __v: *const i8) -> PairI8TreeConstIterator {
        PairI8TreeConstIterator::from_pair::<__tree_iterator<i8, *mut __tree_node_2<i8>>>(TreeI8::__emplace_unique_i8(
            &raw mut (*this).__tree,
            __v,
        ))
    }
}

impl SetU8 {
    #[inline]
    pub unsafe fn insert_copy_u8(this: *mut Self, __v: *const u8) -> PairU8TreeConstIterator {
        PairU8TreeConstIterator::from_pair::<__tree_iterator<u8, *mut __tree_node_2<u8>>>(TreeU8::__emplace_unique_u8(
            &raw mut (*this).__tree,
            __v,
        ))
    }
}

impl SetU64 {
    #[inline]
    pub unsafe fn insert_copy_u64(this: *mut Self, __v: *const u64) -> PairU64TreeConstIterator {
        PairU64TreeConstIterator::from_pair::<__tree_iterator<u64, *mut __tree_node<u64, u64>>>(
            TreeU64::__emplace_unique_u64(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetU16 {
    #[inline]
    pub unsafe fn insert_copy_u16(this: *mut Self, __v: *const u16) -> PairU16TreeConstIterator {
        PairU16TreeConstIterator::from_pair::<__tree_iterator<u16, *mut __tree_node_2<u16>>>(
            TreeU16::__emplace_unique_u16(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetInstructionOperandAllocator {
    #[inline]
    pub unsafe fn insert_copy_instruction_operand(
        this: *mut Self,
        __v: *const InstructionOperand,
    ) -> PairInstructionOperandTreeConstIterator {
        PairInstructionOperandTreeConstIterator::from_pair::<__tree_iterator<InstructionOperand, *mut __tree_node<InstructionOperand, InstructionOperand>>>(__tree::<InstructionOperand, CompareOperandModuloType, allocator<InstructionOperand>>::__emplace_unique_instruction_operand(&raw mut (*this).__tree, __v))
    }
}

impl SetOpIndexAllocator {
    #[inline]
    pub unsafe fn insert_copy_op_index(this: *mut Self, __v: *const OpIndex) -> PairOpIndexTreeConstIterator {
        PairOpIndexTreeConstIterator::from_pair::<__tree_iterator<OpIndex, *mut __tree_node_2<OpIndex>>>(
            TreeOpIndexAllocator::__emplace_unique_op_index(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetNodeAllocator_2 {
    #[inline]
    pub unsafe fn insert_copy_node(this: *mut Self, __v: *const *mut Node) -> PairNodeTreeConstIterator_2 {
        PairNodeTreeConstIterator_2::from_pair::<__tree_iterator<*mut Node, *mut __tree_node<*mut Node, *mut Node>>>(
            TreeNodeNodeAllocator_2::__emplace_unique_node(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetI32Allocator {
    #[inline]
    pub unsafe fn insert_i32(this: *mut Self, __v: *mut i32) -> PairI32TreeConstIteratorBool {
        PairI32TreeConstIteratorBool::from_pair::<__tree_iterator<i32, *mut __tree_node_2<i32>>>(
            TreeI32I32Allocator::__emplace_unique_i32_move(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetStringLengthThenLex {
    #[inline]
    pub unsafe fn insert_length_then_lex(this: *mut Self, __v: *mut string) -> PairStringTreeConstIterator {
        PairStringTreeConstIterator::from_pair::<__tree_iterator<string, *mut __tree_node<string, string>>>(
            __tree::<string, LengthThenLex, allocator<string>>::__emplace_unique_string_basic_string_length_then_lex(
                &raw mut (*this).__tree,
                __v,
            ),
        )
    }

    #[inline]
    pub unsafe fn erase_string(
        this: *mut Self,
        __p: __tree_const_iterator<string, *mut __tree_node<string, string>>,
    ) -> __tree_const_iterator<string, *mut __tree_node<string, string>> {
        __tree_const_iterator::<string, *mut __tree_node<string, string>>::from___tree_iterator(
            __tree::<string, LengthThenLex, allocator<string>>::erase_tree_const_iterator(&raw mut (*this).__tree, __p),
        )
    }
}

impl SetU32Allocator {
    #[inline]
    pub unsafe fn insert_u32(this: *mut Self, __v: *mut u32) -> PairU32TreeConstIterator {
        PairU32TreeConstIterator::from_pair::<__tree_iterator<u32, *mut __tree_node_2<u32>>>(
            TreeU32U32Allocator::__emplace_unique_u32_move(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetUsizeAllocator {
    #[inline]
    pub unsafe fn insert_usize(this: *mut Self, __v: *mut usize) -> PairUsizeTreeConstIterator {
        PairUsizeTreeConstIterator::from_pair::<__tree_iterator<usize, *mut __tree_node<usize, usize>>>(
            TreeUsizeUsize::__emplace_unique_usize_move(&raw mut (*this).__tree, __v),
        )
    }

    #[inline]
    pub unsafe fn erase_k_usize(this: *mut Self, __k: *const usize) -> usize {
        TreeUsizeUsize::__erase_unique_usize(&raw mut (*this).__tree, __k)
    }
}

impl SetNormalPage {
    #[inline]
    pub unsafe fn insert_normal_page(this: *mut Self, __v: *mut *mut NormalPage) -> PairNormalPageTreeConstIterator {
        PairNormalPageTreeConstIterator::from_pair::<
            __tree_iterator<*mut NormalPage, *mut __tree_node<*mut NormalPage, *mut NormalPage>>,
        >(TreeNormalPage::__emplace_unique_normal_page(&raw mut (*this).__tree, __v))
    }
}

impl SetSmi {
    #[inline]
    pub unsafe fn insert_smi(this: *mut Self, __v: *mut TaggedSmi) -> PairSmiTreeConstIterator {
        PairSmiTreeConstIterator::from_pair::<__tree_iterator<TaggedSmi, *mut __tree_node<TaggedSmi, TaggedSmi>>>(
            TreeSmi::__emplace_unique_smi(&raw mut (*this).__tree, __v),
        )
    }
}

impl SetVoid {
    #[inline]
    pub unsafe fn insert_void(this: *mut Self, __v: *mut *mut rt::c_void) -> PairVoidTreeConstIterator {
        PairVoidTreeConstIterator::from_pair::<
            __tree_iterator<*mut rt::c_void, *mut __tree_node<*mut rt::c_void, *mut rt::c_void>>,
        >(TreeVoid::__emplace_unique_void_move(&raw mut (*this).__tree, __v))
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

impl multiset<*mut node::Node> {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TreeNodeNodeAllocator::construct(&raw mut (*this).__tree, rt::zeroed!(less<*mut node::Node>));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TreeNodeNodeAllocator::destroy_4::<*mut node::Node, allocator<__tree_node<*mut node::Node, *mut node::Node>>>(
            &raw mut (*this).__tree,
        );
    }

    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> __tree_const_iterator<*mut node::Node, *mut __tree_node<*mut node::Node, *mut node::Node>> {
        TreeNodeNodeAllocator::begin::<__tree_node<*mut node::Node, *mut node::Node>>(&raw const (*this).__tree)
    }

    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> __tree_const_iterator<*mut node::Node, *mut __tree_node<*mut node::Node, *mut node::Node>> {
        TreeNodeNodeAllocator::end::<__tree_node<*mut node::Node, *mut node::Node>>(&raw const (*this).__tree)
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { TreeNodeNodeAllocator::size(&raw const (*this).__tree) }

    #[inline]
    pub unsafe fn insert_node(
        this: *mut Self,
        __v: *mut node::Node,
    ) -> __tree_const_iterator<*mut node::Node, *mut __tree_node<*mut node::Node, *mut node::Node>> {
        __tree_const_iterator::<*mut node::Node, *mut __tree_node<*mut node::Node, *mut node::Node>>::from___tree_iterator(TreeNodeNodeAllocator::__emplace_multi::<*mut node::Node>(&raw mut (*this).__tree, __v))
    }

    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const *mut node::Node) -> usize {
        TreeNodeNodeAllocator::__count_multi(&raw const (*this).__tree, __k)
    }
}

impl rt::Destroy for multiset<*mut node::Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut multiset<*mut node::Node>) { <multiset<*mut node::Node>>::destroy(this) }
}

#[inline]
pub unsafe fn eq(__x: *const multiset<*mut node::Node>, __y: *const multiset<*mut node::Node>) -> bool {
    <multiset<*mut node::Node>>::size(__x) == <multiset<*mut node::Node>>::size(__y)
        && equal::<
            __tree_const_iterator<*mut node::Node, *mut __tree_node<*mut node::Node, *mut node::Node>>,
            __tree_const_iterator<*mut node::Node, *mut __tree_node<*mut node::Node, *mut node::Node>>,
            __tree_const_iterator<*mut node::Node, *mut __tree_node<*mut node::Node, *mut node::Node>>,
            __tree_const_iterator<*mut node::Node, *mut __tree_node<*mut node::Node, *mut node::Node>>,
            UnwrapIterImplNode,
            UnwrapIterImplNode,
        >(
            <multiset<*mut node::Node>>::begin(__x),
            <multiset<*mut node::Node>>::end(__x),
            <multiset<*mut node::Node>>::begin(__y),
        )
}
