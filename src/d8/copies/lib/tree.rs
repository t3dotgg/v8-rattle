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

use std::ptr;
use crate::include::v8_context::Context;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_persistent_handle::Global;
use crate::lib::map::{MapValueCompareModuleTypeStringModule, MapValueCompareScriptTypeString, MapValueCompareWorker};
use crate::lib::memory::{
    UniquePtrWorkerValueType, __construct_at_ref_3, __static_fancy_pointer_cast, allocator, allocator_traits,
    shared_ptr,
};
use crate::lib::tree::{
    TreeDeleterCachedData, TreeDeleterContextPair, TreeDeleterFunction, TreeFunction, TreeNodeU32U32, __tree,
    __tree_const_iterator, __tree_end_node, __tree_iterator, __tree_node, __tree_node_base, __tree_node_destructor, eq,
};
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::utility::{
    PairIsolateConstFunction, PairStringPairConstCachedData, PairStringPairConstModule, PairWorkerConst, pair,
    piecewise_construct_t,
};
use crate::opaque::{ValueTypeCachedData, ValueTypeContext, ValueTypeFunction, ValueTypeModuleString};
use crate::src::d8::d8::Worker;

impl TreeNodeU32U32 {
    #[inline]
    pub unsafe fn construct_u32_move(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut u32>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_ref_tuple(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __tree_node<ValueTypeFunction, PairIsolateConstFunction> {
    #[inline]
    pub unsafe fn construct_isolate(
        this: *mut Self,
        __na: allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const *mut Isolate>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>>::construct_isolate(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __tree_node_destructor<allocator<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>> {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>>::destroy_string_pair_value_type(*(*this).__na, __tree_node::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node<ValueTypeContext, PairWorkerConst>>> {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node<ValueTypeContext, PairWorkerConst>) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<ValueTypeContext, PairWorkerConst>>>::destroy_worker(
                *(*this).__na,
                __tree_node::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>> {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>>::destroy_isolate(
                *(*this).__na,
                __tree_node::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl TreeDeleterCachedData {
    #[inline]
    pub unsafe fn call_cached_data(
        this: *mut Self,
        __ptr: *mut __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call_cached_data(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>>::destroy_string_pair_value_type(*(*this).__alloc, __tree_node::__get_value(__ptr));
        allocator_traits::deallocate((*this).__alloc, __ptr, 1);
        Self::call_cached_data(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>(right),
        );
    }
}

impl TreeDeleterContextPair {
    #[inline]
    pub unsafe fn call_context(this: *mut Self, __ptr: *mut __tree_node<ValueTypeContext, PairWorkerConst>) {
        if __ptr.is_null() {
            return;
        }
        Self::call_context(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<ValueTypeContext, PairWorkerConst>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<ValueTypeContext, PairWorkerConst>>>::destroy_worker(
            *(*this).__alloc,
            __tree_node::__get_value(__ptr),
        );
        allocator_traits::deallocate((*this).__alloc, __ptr, 1);
        Self::call_context(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<ValueTypeContext, PairWorkerConst>>(right),
        );
    }
}

impl TreeDeleterFunction {
    #[inline]
    pub unsafe fn call_function(this: *mut Self, __ptr: *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>) {
        if __ptr.is_null() {
            return;
        }
        Self::call_function(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<ValueTypeFunction, PairIsolateConstFunction>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>>::destroy_isolate(
            *(*this).__alloc,
            __tree_node::__get_value(__ptr),
        );
        allocator_traits::deallocate((*this).__alloc, __ptr, 1);
        Self::call_function(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<ValueTypeFunction, PairIsolateConstFunction>>(right),
        );
    }
}

impl __tree<ValueTypeCachedData, MapValueCompareScriptTypeString, allocator<PairStringPairConstCachedData>> {
    #[inline]
    pub unsafe fn destroy_cached_data(this: *mut Self) {
        Self::destroy_with_nd_cached_data(
            this,
            Self::__root::<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>(this),
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_cached_data(
        this: *mut Self,
        __nd: *mut __tree_node<ValueTypeCachedData, PairStringPairConstCachedData>,
    ) {
        TreeDeleterCachedData::call_cached_data(
            &mut TreeDeleterCachedData::new(
                &raw mut (*this).__begin_node
                    as *mut allocator<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>,
            ),
            __nd,
        );
    }

    pub unsafe fn clear_string(this: *mut Self) {
        Self::destroy_with_nd_cached_data(
            this,
            Self::__root::<__tree_node<ValueTypeCachedData, PairStringPairConstCachedData>>(this),
        );
        (*this).__size = 0;
        (*this).__begin_node = Self::__end_node_mut(this);
        (*Self::__end_node_mut(this)).__left = ptr::null_mut();
    }
}

impl __tree<ValueTypeContext, MapValueCompareWorker, allocator<PairWorkerConst>> {
    #[inline]
    pub unsafe fn destroy_context(this: *mut Self) {
        Self::destroy_with_nd_context(this, Self::__root::<__tree_node<ValueTypeContext, PairWorkerConst>>(this));
    }

    #[inline]
    pub unsafe fn destroy_with_nd_context(this: *mut Self, __nd: *mut __tree_node<ValueTypeContext, PairWorkerConst>) {
        TreeDeleterContextPair::call_context(
            &mut TreeDeleterContextPair::new(
                &raw mut (*this).__begin_node as *mut allocator<__tree_node<ValueTypeContext, PairWorkerConst>>,
            ),
            __nd,
        );
    }

    pub unsafe fn __construct_node_context(
        this: *mut Self,
        __args: *const shared_ptr<Worker>,
        __args_2: *mut pair<Global<Context>, Global<Function>>,
    ) -> UniquePtrWorkerValueType {
        let na = Self::__node_alloc_mut::<allocator<__tree_node<ValueTypeContext, PairWorkerConst>>>(this);
        let mut h = UniquePtrWorkerValueType::with_ptr_move(
            allocator_traits::allocate::<__tree_node<ValueTypeContext, PairWorkerConst>>(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_3::<
            _,
            *const shared_ptr<Worker>,
            pair<Global<Context>, Global<Function>>,
            _,
            _,
            _,
            allocator<__tree_node<ValueTypeContext, PairWorkerConst>>,
        >(UniquePtrWorkerValueType::deref(&raw const h), *na, *__args, __args_2);
        (*UniquePtrWorkerValueType::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase_worker(
        this: *mut Self,
        __p: __tree_const_iterator<ValueTypeContext, *mut __tree_node<ValueTypeContext, PairWorkerConst>>,
    ) -> __tree_iterator<ValueTypeContext, *mut __tree_node<ValueTypeContext, PairWorkerConst>> {
        let np = __tree_const_iterator::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na = Self::__node_alloc_mut::<allocator<__tree_node<ValueTypeContext, PairWorkerConst>>>(this);
        allocator_traits::<allocator<__tree_node<ValueTypeContext, PairWorkerConst>>>::destroy_worker(
            *na,
            __tree_const_iterator::deref::<PairWorkerConst>(&raw const __p) as *mut PairWorkerConst,
        );
        allocator_traits::deallocate(na, np, 1);
        r
    }

    pub unsafe fn __erase_unique_worker(this: *mut Self, __k: *const shared_ptr<Worker>) -> usize {
        let i = Self::find_mut::<_, __tree_node<ValueTypeContext, PairWorkerConst>, (), ()>(this, __k);
        if eq(i, Self::end_mut::<__tree_node<ValueTypeContext, PairWorkerConst>>(this)) {
            return 0;
        }
        Self::erase_worker(this, __tree_const_iterator::from___tree_iterator(i));
        1
    }
}

impl TreeFunction {
    #[inline]
    pub unsafe fn destroy_function(this: *mut Self) {
        Self::destroy_with_nd_function(
            this,
            Self::__root::<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>(this),
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_function(
        this: *mut Self,
        __nd: *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>,
    ) {
        TreeDeleterFunction::call_function(
            &mut TreeDeleterFunction::new(
                &raw mut (*this).__begin_node
                    as *mut allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>,
            ),
            __nd,
        );
    }

    pub unsafe fn erase_isolate(
        this: *mut Self,
        __p: __tree_const_iterator<ValueTypeFunction, *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>>,
    ) -> __tree_iterator<ValueTypeFunction, *mut __tree_node<ValueTypeFunction, PairIsolateConstFunction>> {
        let np = __tree_const_iterator::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na = Self::__node_alloc_mut::<allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>>(this);
        allocator_traits::<allocator<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>>::destroy_isolate(
            *na,
            __tree_const_iterator::deref::<PairIsolateConstFunction>(&raw const __p) as *mut PairIsolateConstFunction,
        );
        allocator_traits::deallocate(na, np, 1);
        r
    }

    pub unsafe fn __erase_unique_isolate(this: *mut Self, __k: *const *mut Isolate) -> usize {
        let i = Self::find_mut::<_, __tree_node<ValueTypeFunction, PairIsolateConstFunction>, (), ()>(this, __k);
        if eq(i, Self::end_mut::<__tree_node<ValueTypeFunction, PairIsolateConstFunction>>(this)) {
            return 0;
        }
        Self::erase_isolate(this, __tree_const_iterator::from___tree_iterator(i));
        1
    }
}

impl __tree<ValueTypeModuleString, MapValueCompareModuleTypeStringModule, allocator<PairStringPairConstModule>> {
    pub unsafe fn erase_string(
        this: *mut Self,
        __p: __tree_const_iterator<
            ValueTypeModuleString,
            *mut __tree_node<ValueTypeModuleString, PairStringPairConstModule>,
        >,
    ) -> __tree_iterator<ValueTypeModuleString, *mut __tree_node<ValueTypeModuleString, PairStringPairConstModule>>
    {
        let np = __tree_const_iterator::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na =
            Self::__node_alloc_mut::<allocator<__tree_node<ValueTypeModuleString, PairStringPairConstModule>>>(this);
        allocator_traits::destroy_string_pair_pair(
            *na,
            __tree_const_iterator::deref::<PairStringPairConstModule>(&raw const __p) as *mut PairStringPairConstModule,
        );
        allocator_traits::deallocate(na, np, 1);
        r
    }
}
