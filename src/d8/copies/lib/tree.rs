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

use crate::include::v8_isolate::Isolate;
use crate::lib::memory::{
    AllocatorStringPairValueTypeTreeNodeModule, AllocatorWorker, UniquePtrWorkerSharedPtrValueTypeTreeNode,
    __construct_at_ref_3, __static_fancy_pointer_cast, allocator, allocator_traits, shared_ptr,
};
use crate::lib::tree::{
    TreeCachedData, TreeConstIteratorIsolateFunction, TreeConstIteratorStringPairValueType,
    TreeConstIteratorWorkerSharedPtrValueType, TreeContextGlobalPair, TreeEmplaceUniqueClosureContext,
    TreeEmplaceUniqueClosureContext_2, TreeFunction, TreeIteratorContextGlobalPair, TreeIteratorFunction,
    TreeIteratorModuleStringPairValueType, TreeModuleStringPairValueType, TreeNodeCachedData, TreeNodeFunction,
    TreeTreeDeleterCachedData, TreeTreeDeleterContextGlobalPair, TreeTreeDeleterFunction, __tree_end_node, __tree_node,
    __tree_node_base, __tree_node_destructor, eq,
};
use crate::lib::utility::{
    PairContextGlobalFunction, PairFunction, PairStringPairConstModule, PairWorkerSharedPtrConst, pair,
};
use crate::opaque::{ValueTypeContext, ValueTypeModuleStringPair, __value_type};
use crate::src::d8::copies::lib::utility::__try_key_extraction;
use crate::src::d8::d8::Worker;

impl __tree_node_destructor<allocator<TreeNodeCachedData>> {
    #[inline]
    pub unsafe fn call_string_pair___value_type___tree_node_allocator(this: *mut Self, __p: *mut TreeNodeCachedData) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<TreeNodeCachedData>>::destroy_string_pair_pair_string_pair___value_type___tree_node_allocator(*(*this).__na, TreeNodeCachedData::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::<allocator<TreeNodeCachedData>>::deallocate::<TreeNodeCachedData>((*this).__na, __p, 1);
        }
    }
}

impl __tree_node_destructor<AllocatorWorker> {
    #[inline]
    pub unsafe fn call_worker(this: *mut Self, __p: *mut __tree_node<ValueTypeContext, PairWorkerSharedPtrConst>) {
        if (*this).__value_constructed {
            allocator_traits::<AllocatorWorker>::destroy_worker(
                *(*this).__na,
                __tree_node::<ValueTypeContext, PairWorkerSharedPtrConst>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<AllocatorWorker>::deallocate::<__tree_node<ValueTypeContext, PairWorkerSharedPtrConst>>(
                (*this).__na,
                __p,
                1,
            );
        }
    }
}

impl __tree_node_destructor<allocator<TreeNodeFunction>> {
    #[inline]
    pub unsafe fn call_isolate(this: *mut Self, __p: *mut TreeNodeFunction) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<TreeNodeFunction>>::destroy_isolate(
                *(*this).__na,
                TreeNodeFunction::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<TreeNodeFunction>>::deallocate::<TreeNodeFunction>((*this).__na, __p, 1);
        }
    }
}

impl TreeTreeDeleterCachedData {
    #[inline]
    pub unsafe fn call_cached_data(this: *mut Self, __ptr: *mut TreeNodeCachedData) {
        if __ptr.is_null() {
            return;
        }
        Self::call_cached_data(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCachedData>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<TreeNodeCachedData>>::destroy_string_pair_pair_string_pair___value_type___tree_node_allocator(*(*this).__alloc, TreeNodeCachedData::__get_value(__ptr));
        allocator_traits::<allocator<TreeNodeCachedData>>::deallocate::<TreeNodeCachedData>((*this).__alloc, __ptr, 1);
        Self::call_cached_data(this, __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCachedData>(right));
    }
}

impl TreeTreeDeleterContextGlobalPair {
    #[inline]
    pub unsafe fn call_context(this: *mut Self, __ptr: *mut __tree_node<ValueTypeContext, PairWorkerSharedPtrConst>) {
        if __ptr.is_null() {
            return;
        }
        Self::call_context(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<ValueTypeContext, PairWorkerSharedPtrConst>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<AllocatorWorker>::destroy_worker(
            *(*this).__alloc,
            __tree_node::<ValueTypeContext, PairWorkerSharedPtrConst>::__get_value(__ptr),
        );
        allocator_traits::<AllocatorWorker>::deallocate::<__tree_node<ValueTypeContext, PairWorkerSharedPtrConst>>(
            (*this).__alloc,
            __ptr,
            1,
        );
        Self::call_context(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<ValueTypeContext, PairWorkerSharedPtrConst>>(
                right,
            ),
        );
    }
}

impl TreeTreeDeleterFunction {
    #[inline]
    pub unsafe fn call_function(this: *mut Self, __ptr: *mut TreeNodeFunction) {
        if __ptr.is_null() {
            return;
        }
        Self::call_function(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, TreeNodeFunction>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<TreeNodeFunction>>::destroy_isolate(
            *(*this).__alloc,
            TreeNodeFunction::__get_value(__ptr),
        );
        allocator_traits::<allocator<TreeNodeFunction>>::deallocate::<TreeNodeFunction>((*this).__alloc, __ptr, 1);
        Self::call_function(this, __static_fancy_pointer_cast::<__tree_node_base, TreeNodeFunction>(right));
    }
}

impl TreeCachedData {
    #[inline]
    pub unsafe fn destroy_cached_data(this: *mut Self) {
        Self::destroy_with_nd_cached_data(this, Self::__root::<TreeNodeCachedData>(this));
    }

    #[inline]
    pub unsafe fn destroy_with_nd_cached_data(this: *mut Self, __nd: *mut TreeNodeCachedData) {
        TreeTreeDeleterCachedData::call_cached_data(
            &mut TreeTreeDeleterCachedData::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeCachedData>),
            __nd,
        );
    }

    pub unsafe fn clear_string(this: *mut Self) {
        Self::destroy_with_nd_cached_data(this, Self::__root::<TreeNodeCachedData>(this));
        (*this).__size = 0;
        (*this).__begin_node = Self::__end_node(this);
        (*Self::__end_node(this)).__left = std::ptr::null_mut::<__tree_node_base>();
    }
}

impl TreeContextGlobalPair {
    #[inline]
    pub unsafe fn destroy_context(this: *mut Self) {
        Self::destroy_with_nd_context(
            this,
            Self::__root::<__tree_node<ValueTypeContext, PairWorkerSharedPtrConst>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_worker(
        this: *mut Self,
        __args: *const shared_ptr<Worker>,
        __args_2: *mut PairContextGlobalFunction,
    ) -> pair<TreeIteratorContextGlobalPair, bool> {
        __try_key_extraction(
            TreeEmplaceUniqueClosureContext { this_: this, _of: std::marker::PhantomData },
            TreeEmplaceUniqueClosureContext_2 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn destroy_with_nd_context(
        this: *mut Self,
        __nd: *mut __tree_node<ValueTypeContext, PairWorkerSharedPtrConst>,
    ) {
        TreeTreeDeleterContextGlobalPair::call_context(
            &mut TreeTreeDeleterContextGlobalPair::new(&raw mut (*this).__begin_node as *mut AllocatorWorker),
            __nd,
        );
    }

    pub unsafe fn __construct_node_context(
        this: *mut Self,
        __args: *const shared_ptr<Worker>,
        __args_2: *mut PairContextGlobalFunction,
    ) -> UniquePtrWorkerSharedPtrValueTypeTreeNode {
        let na = Self::__node_alloc::<AllocatorWorker>(this);
        let mut h = UniquePtrWorkerSharedPtrValueTypeTreeNode::with_p_move(
            allocator_traits::<AllocatorWorker>::allocate::<__tree_node<ValueTypeContext, PairWorkerSharedPtrConst>>(
                na, 1,
            ),
            __tree_node_destructor::<AllocatorWorker>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_3::<
            __tree_node<ValueTypeContext, PairWorkerSharedPtrConst>,
            AllocatorWorker,
            shared_ptr<Worker>,
            *mut PairContextGlobalFunction,
            AllocatorWorker,
            *const shared_ptr<Worker>,
            PairContextGlobalFunction,
        >(UniquePtrWorkerSharedPtrValueTypeTreeNode::deref(&raw const h), *na, *__args, __args_2);
        (*UniquePtrWorkerSharedPtrValueTypeTreeNode::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase_worker(
        this: *mut Self,
        __p: TreeConstIteratorWorkerSharedPtrValueType,
    ) -> TreeIteratorContextGlobalPair {
        let np = TreeConstIteratorWorkerSharedPtrValueType::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer::<__tree_node<ValueTypeContext, PairWorkerSharedPtrConst>>(this, np);
        let na = Self::__node_alloc::<AllocatorWorker>(this);
        allocator_traits::<AllocatorWorker>::destroy_worker(
            *na,
            TreeConstIteratorWorkerSharedPtrValueType::deref::<PairWorkerSharedPtrConst>(&raw const __p)
                as *mut PairWorkerSharedPtrConst,
        );
        allocator_traits::<AllocatorWorker>::deallocate::<__tree_node<ValueTypeContext, PairWorkerSharedPtrConst>>(
            na, np, 1,
        );
        r
    }

    pub unsafe fn __erase_unique_worker(this: *mut Self, __k: *const shared_ptr<Worker>) -> usize {
        let i = Self::find::<shared_ptr<Worker>, __tree_node<ValueTypeContext, PairWorkerSharedPtrConst>, (), ()>(
            this, __k,
        );
        if eq::<ValueTypeContext, __tree_node<ValueTypeContext, PairWorkerSharedPtrConst>>(
            i,
            Self::end::<__tree_node<ValueTypeContext, PairWorkerSharedPtrConst>>(this),
        ) {
            return 0;
        }
        Self::erase_worker(this, TreeConstIteratorWorkerSharedPtrValueType::from___tree_iterator(i));
        1
    }
}

impl TreeFunction {
    #[inline]
    pub unsafe fn destroy_function(this: *mut Self) {
        Self::destroy_with_nd_function(this, Self::__root::<TreeNodeFunction>(this));
    }

    #[inline]
    pub unsafe fn destroy_with_nd_function(this: *mut Self, __nd: *mut TreeNodeFunction) {
        TreeTreeDeleterFunction::call_function(
            &mut TreeTreeDeleterFunction::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeFunction>),
            __nd,
        );
    }

    pub unsafe fn erase_isolate(this: *mut Self, __p: TreeConstIteratorIsolateFunction) -> TreeIteratorFunction {
        let np = TreeConstIteratorIsolateFunction::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer::<TreeNodeFunction>(this, np);
        let na = Self::__node_alloc::<allocator<TreeNodeFunction>>(this);
        allocator_traits::<allocator<TreeNodeFunction>>::destroy_isolate(
            *na,
            TreeConstIteratorIsolateFunction::deref::<pair<*mut Isolate, PairFunction>>(&raw const __p)
                as *mut pair<*mut Isolate, PairFunction>,
        );
        allocator_traits::<allocator<TreeNodeFunction>>::deallocate::<TreeNodeFunction>(na, np, 1);
        r
    }

    pub unsafe fn __erase_unique_isolate(this: *mut Self, __k: *const *mut Isolate) -> usize {
        let i = Self::find::<*mut Isolate, TreeNodeFunction, (), ()>(this, __k);
        if eq::<__value_type<*mut Isolate, PairFunction>, TreeNodeFunction>(i, Self::end::<TreeNodeFunction>(this)) {
            return 0;
        }
        Self::erase_isolate(this, TreeConstIteratorIsolateFunction::from___tree_iterator(i));
        1
    }
}

impl TreeEmplaceUniqueClosureContext {
    #[inline]
    pub unsafe fn call_worker(
        this: *const Self,
        __key: *const shared_ptr<Worker>,
        __args2: *const shared_ptr<Worker>,
        __args2_3: *mut PairContextGlobalFunction,
    ) -> pair<TreeIteratorContextGlobalPair, bool> {
        let pair { first: __parent, second: __child } =
            TreeContextGlobalPair::__find_equal_mut_9::<Worker, Worker>((*this).this_, __key);
        let mut r = __static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node<ValueTypeContext, PairWorkerSharedPtrConst>,
        >(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                UniquePtrWorkerSharedPtrValueTypeTreeNode,
                h = TreeContextGlobalPair::__construct_node_context((*this).this_, __args2, __args2_3)
            );
            TreeContextGlobalPair::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<__tree_node<ValueTypeContext, PairWorkerSharedPtrConst>, __tree_node_base>(
                    UniquePtrWorkerSharedPtrValueTypeTreeNode::get(&raw const h),
                ),
            );
            r = UniquePtrWorkerSharedPtrValueTypeTreeNode::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(TreeIteratorContextGlobalPair::with_p(r), inserted)
    }
}

impl TreeModuleStringPairValueType {
    pub unsafe fn erase_string(
        this: *mut Self,
        __p: TreeConstIteratorStringPairValueType,
    ) -> TreeIteratorModuleStringPairValueType {
        let np = TreeConstIteratorStringPairValueType::__get_np(&raw const __p);
        let r =
            Self::__remove_node_pointer::<__tree_node<ValueTypeModuleStringPair, PairStringPairConstModule>>(this, np);
        let na = Self::__node_alloc::<AllocatorStringPairValueTypeTreeNodeModule>(this);
        allocator_traits::<AllocatorStringPairValueTypeTreeNodeModule>::destroy_string_pair_pair_string_pair___value_type___tree_node_allocator_ref(*na, TreeConstIteratorStringPairValueType::deref::<PairStringPairConstModule>(&raw const __p) as *mut PairStringPairConstModule);
        allocator_traits::<AllocatorStringPairValueTypeTreeNodeModule>::deallocate::<
            __tree_node<ValueTypeModuleStringPair, PairStringPairConstModule>,
        >(na, np, 1);
        r
    }
}
