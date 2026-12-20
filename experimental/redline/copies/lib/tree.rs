// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tree

use crate::experimental::redline::copies::lib::memory::__construct_at_string___tree_node_allocator_ref;
use crate::lib::functional::less;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::MapValueCompareI8CharTraitsStringBasicStringConst;
use crate::lib::memory::{
    AllocatorStringValueTypeTreeNodeHit, AllocatorStringValueTypeTreeNodeStringMapUsize, UniquePtrStringTreeNode,
    UniquePtrU32TreeNodeU32TreeNodeAllocatorTreeNodeDestructor, __static_fancy_pointer_cast,
    __static_fancy_pointer_cast_2, allocator, allocator_traits,
};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{
    TreeEmplaceUniqueClosureStringBasicString_2, TreeHit, TreeI8CharTraitsVoid,
    TreeInsertRangeUniqueClosureU32PtrWrapIter, TreeInsertRangeUniqueClosureU32PtrWrapIter_2, TreeIteratorI8CharTraits,
    TreeNodeI8CharTraitsString, TreeStringBasicStringConst, TreeStringMapUsize, TreeTreeDeleterHit,
    TreeTreeDeleterStringMapUsize, TreeU32U32Allocator, __tree_end_node, __tree_max, __tree_node, __tree_node_2,
    __tree_node_base, __tree_node_destructor,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{
    PairStringBasicStringConstHit, PairStringBasicStringConstStringBasicStringConst,
    PairStringBasicStringConstStringMapUsize, __try_key_extraction_insert_range_unique_closure, pair,
};
use crate::opaque::{ValueTypeHit, ValueTypeStringBasicStringConst, ValueTypeStringMapUsize};

impl TreeNodeI8CharTraitsString {
    #[inline]
    pub unsafe fn construct_string_basic_string(
        this: *mut Self,
        __na: allocator<Self>,
        __args: basic_string_view<i8, CharTraitsI8>,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_string_2::<basic_string_view<i8, CharTraitsI8>>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __tree_node_destructor<AllocatorStringValueTypeTreeNodeStringMapUsize> {
    #[inline]
    pub unsafe fn call_string___value_type___tree_node_allocator(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeStringMapUsize, PairStringBasicStringConstStringMapUsize>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<AllocatorStringValueTypeTreeNodeStringMapUsize>::destroy_string_pair_string(
                *(*this).__na,
                __tree_node::<ValueTypeStringMapUsize, PairStringBasicStringConstStringMapUsize>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<AllocatorStringValueTypeTreeNodeStringMapUsize>::deallocate::<
                __tree_node<ValueTypeStringMapUsize, PairStringBasicStringConstStringMapUsize>,
            >((*this).__na, __p, 1);
        }
    }
}

impl __tree_node_destructor<AllocatorStringValueTypeTreeNodeHit> {
    #[inline]
    pub unsafe fn call_string___value_type___tree_node_allocator(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeHit, PairStringBasicStringConstHit>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<AllocatorStringValueTypeTreeNodeHit>::destroy_string_pair_hit(
                *(*this).__na,
                __tree_node::<ValueTypeHit, PairStringBasicStringConstHit>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<AllocatorStringValueTypeTreeNodeHit>::deallocate::<
                __tree_node<ValueTypeHit, PairStringBasicStringConstHit>,
            >((*this).__na, __p, 1);
        }
    }
}

impl TreeTreeDeleterStringMapUsize {
    #[inline]
    pub unsafe fn call_string(
        this: *mut Self,
        __ptr: *mut __tree_node<ValueTypeStringMapUsize, PairStringBasicStringConstStringMapUsize>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call_string(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeStringMapUsize, PairStringBasicStringConstStringMapUsize>,
            >((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<AllocatorStringValueTypeTreeNodeStringMapUsize>::destroy_string_pair_string(
            *(*this).__alloc,
            __tree_node::<ValueTypeStringMapUsize, PairStringBasicStringConstStringMapUsize>::__get_value(__ptr),
        );
        allocator_traits::<AllocatorStringValueTypeTreeNodeStringMapUsize>::deallocate::<
            __tree_node<ValueTypeStringMapUsize, PairStringBasicStringConstStringMapUsize>,
        >((*this).__alloc, __ptr, 1);
        Self::call_string(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeStringMapUsize, PairStringBasicStringConstStringMapUsize>,
            >(right),
        );
    }
}

impl TreeTreeDeleterHit {
    #[inline]
    pub unsafe fn call_hit(this: *mut Self, __ptr: *mut __tree_node<ValueTypeHit, PairStringBasicStringConstHit>) {
        if __ptr.is_null() {
            return;
        }
        Self::call_hit(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<ValueTypeHit, PairStringBasicStringConstHit>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<AllocatorStringValueTypeTreeNodeHit>::destroy_string_pair_hit(
            *(*this).__alloc,
            __tree_node::<ValueTypeHit, PairStringBasicStringConstHit>::__get_value(__ptr),
        );
        allocator_traits::<AllocatorStringValueTypeTreeNodeHit>::deallocate::<
            __tree_node<ValueTypeHit, PairStringBasicStringConstHit>,
        >((*this).__alloc, __ptr, 1);
        Self::call_hit(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<ValueTypeHit, PairStringBasicStringConstHit>>(
                right,
            ),
        );
    }
}

impl TreeStringMapUsize {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        Self::destroy_with_nd_string(
            this,
            Self::__root::<__tree_node<ValueTypeStringMapUsize, PairStringBasicStringConstStringMapUsize>>(this),
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_string(
        this: *mut Self,
        __nd: *mut __tree_node<ValueTypeStringMapUsize, PairStringBasicStringConstStringMapUsize>,
    ) {
        TreeTreeDeleterStringMapUsize::call_string(
            &mut TreeTreeDeleterStringMapUsize::new(
                &raw mut (*this).__begin_node as *mut AllocatorStringValueTypeTreeNodeStringMapUsize,
            ),
            __nd,
        );
    }
}

impl TreeHit {
    #[inline]
    pub unsafe fn destroy_hit(this: *mut Self) {
        Self::destroy_with_nd_hit(this, Self::__root::<__tree_node<ValueTypeHit, PairStringBasicStringConstHit>>(this));
    }

    #[inline]
    pub unsafe fn destroy_with_nd_hit(
        this: *mut Self,
        __nd: *mut __tree_node<ValueTypeHit, PairStringBasicStringConstHit>,
    ) {
        TreeTreeDeleterHit::call_hit(
            &mut TreeTreeDeleterHit::new(&raw mut (*this).__begin_node as *mut AllocatorStringValueTypeTreeNodeHit),
            __nd,
        );
    }
}

impl TreeEmplaceUniqueClosureStringBasicString_2 {
    #[inline]
    pub unsafe fn call_string_view(
        this: *const Self,
        __args2: *mut basic_string_view<i8, CharTraitsI8>,
    ) -> pair<TreeIteratorI8CharTraits, bool> {
        rt::scoped!(
            UniquePtrStringTreeNode,
            h = TreeI8CharTraitsVoid::__construct_node_string_basic_string((*this).this_, __args2)
        );
        let pair { first: __parent, second: __child } = TreeI8CharTraitsVoid::__find_equal_mut_string_2(
            (*this).this_,
            TreeNodeI8CharTraitsString::__get_value(UniquePtrStringTreeNode::arrow(&raw const h)),
        );
        let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI8CharTraitsString>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            TreeI8CharTraitsVoid::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_node_base>(
                    UniquePtrStringTreeNode::get(&raw const h),
                ),
            );
            r = UniquePtrStringTreeNode::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(TreeIteratorI8CharTraits::with_p(r), inserted)
    }
}

impl TreeU32U32Allocator {
    #[inline]
    pub unsafe fn __insert_range_unique_u32(
        this: *mut Self,
        mut __first: __wrap_iter<*mut u32>,
        __last: __wrap_iter<*mut u32>,
    ) {
        if eq_wrap_iter::<u32>(__first, __last) {
            return;
        }
        if Self::__root::<__tree_node_2<u32>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left,
                __static_fancy_pointer_cast::<__tree_node_2<u32>, __tree_node_base>(
                    UniquePtrU32TreeNodeU32TreeNodeAllocatorTreeNodeDestructor::release(
                        &mut rt::scoped(Self::__construct_node::<__tree_node_2<u32>, *mut u32>(this, *__first.deref()))
                            .0,
                    ),
                ),
            );
            __wrap_iter::<*mut u32>::inc_2(&raw mut __first);
        }
        let mut max_node = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<u32>>(__tree_max(
            __static_fancy_pointer_cast::<__tree_node_2<u32>, __tree_node_base>(Self::__root::<__tree_node_2<u32>>(
                this,
            )),
        ));
        while !eq_wrap_iter::<u32>(__first, __last) {
            __try_key_extraction_insert_range_unique_closure::<
                u32,
                less<u32>,
                allocator<u32>,
                __wrap_iter<*mut u32>,
                Self,
                __tree_node_2<u32>,
                *mut u32,
                u32,
            >(
                TreeInsertRangeUniqueClosureU32PtrWrapIter {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                TreeInsertRangeUniqueClosureU32PtrWrapIter_2 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __first.deref(),
            );
            __wrap_iter::<*mut u32>::inc_2(&raw mut __first);
        }
    }
}

impl TreeInsertRangeUniqueClosureU32PtrWrapIter {
    #[inline]
    pub unsafe fn call_u32_ptr___wrap_iter(this: *const Self, __key: *const u32, __val: *mut u32) {
        if (*TreeU32U32Allocator::value_comp((*this).this_))
            .call_u32(*<__tree_node_2<u32>>::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            rt::scoped!(
                UniquePtrU32TreeNodeU32TreeNodeAllocatorTreeNodeDestructor,
                nd = TreeU32U32Allocator::__construct_node::<__tree_node_2<u32>, *mut u32>((*this).this_, *__val)
            );
            TreeU32U32Allocator::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<__tree_node_2<u32>, __tree_end_node>(*(*this).__max_node),
                &raw mut (**(*this).__max_node).__right,
                __static_fancy_pointer_cast::<__tree_node_2<u32>, __tree_node_base>(
                    UniquePtrU32TreeNodeU32TreeNodeAllocatorTreeNodeDestructor::get(&raw const nd),
                ),
            );
            *(*this).__max_node = UniquePtrU32TreeNodeU32TreeNodeAllocatorTreeNodeDestructor::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } =
                TreeU32U32Allocator::__find_equal_mut_2((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrU32TreeNodeU32TreeNodeAllocatorTreeNodeDestructor,
                    nd = TreeU32U32Allocator::__construct_node::<__tree_node_2<u32>, *mut u32>((*this).this_, *__val)
                );
                TreeU32U32Allocator::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<__tree_node_2<u32>, __tree_node_base>(
                        UniquePtrU32TreeNodeU32TreeNodeAllocatorTreeNodeDestructor::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeStringBasicStringConst {
    pub unsafe fn __move_assign_string___value_type(this: *mut Self, __t: *mut Self, p2: integral_constant<bool>) {
        Self::destroy_with_nd_value_type___tree_node_ptr(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >((*Self::__end_node(this)).__left),
        );
        (*this).__begin_node = (*__t).__begin_node;
        (*this).__end_node = (*__t).__end_node;
        Self::__move_assign_alloc(this, __t);
        (*this).__size = (*__t).__size;
        MapValueCompareI8CharTraitsStringBasicStringConst::assign_move_string(
            &raw mut (*this).__begin_node as *mut MapValueCompareI8CharTraitsStringBasicStringConst,
            &raw mut (*__t).__begin_node as *mut MapValueCompareI8CharTraitsStringBasicStringConst,
        );
        if (*this).__size == 0 {
            (*this).__begin_node = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left).__parent =
                __static_fancy_pointer_cast_2::<__tree_end_node>(Self::__end_node(this));
            (*__t).__begin_node = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left = std::ptr::null_mut::<__tree_node_base>();
            (*__t).__size = 0;
        }
    }
}

impl TreeI8CharTraitsVoid {
    pub unsafe fn __construct_node_string_basic_string(
        this: *mut Self,
        __args: *mut basic_string_view<i8, CharTraitsI8>,
    ) -> UniquePtrStringTreeNode {
        let na = Self::__node_alloc::<allocator<TreeNodeI8CharTraitsString>>(this);
        let mut h = UniquePtrStringTreeNode::with_p_move(
            allocator_traits::<allocator<TreeNodeI8CharTraitsString>>::allocate::<TreeNodeI8CharTraitsString>(na, 1),
            __tree_node_destructor::<allocator<TreeNodeI8CharTraitsString>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_string___tree_node_allocator_ref(UniquePtrStringTreeNode::deref(&raw const h), *na, *__args);
        (*UniquePtrStringTreeNode::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}
