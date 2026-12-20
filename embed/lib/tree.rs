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
// What libv8.so has in another form than lib/tree.rs, or alone.

use super::*;

impl<T: Copy, U: Copy> __tree_node<__value_type<T, U>, pair<T, U>> {
    #[inline]
    pub unsafe fn construct_ref_pair_2<V: Copy, _Alloc: Copy>(this: *mut Self, __na: V, __args: *mut pair<T, U>)
    where
        pair<T, U>: ConstructMove<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<_Alloc>::construct_ref_5::<V, pair<T, U>, *mut pair<T, U>, 0>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl __tree_node_destructor<allocator<__tree_node<ValueTypeTask, PairF64Const>>> {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node<ValueTypeTask, PairF64Const>) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<ValueTypeTask, PairF64Const>>>::destroy_pair_6_2::<f64>(
                *(*this).__na,
                __tree_node::<ValueTypeTask, PairF64Const>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__tree_node<ValueTypeTask, PairF64Const>>>::deallocate::<
                __tree_node<ValueTypeTask, PairF64Const>,
            >((*this).__na, __p, 1);
        }
    }
}

impl TreeDeleterTask {
    #[inline]
    pub unsafe fn call_task(this: *mut Self, __ptr: *mut __tree_node<ValueTypeTask, PairF64Const>) {
        if __ptr.is_null() {
            return;
        }
        Self::call_task(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<ValueTypeTask, PairF64Const>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<ValueTypeTask, PairF64Const>>>::destroy_pair_6_2::<f64>(
            *(*this).__alloc,
            __tree_node::<ValueTypeTask, PairF64Const>::__get_value(__ptr),
        );
        allocator_traits::<allocator<__tree_node<ValueTypeTask, PairF64Const>>>::deallocate::<
            __tree_node<ValueTypeTask, PairF64Const>,
        >((*this).__alloc, __ptr, 1);
        Self::call_task(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<ValueTypeTask, PairF64Const>>(right),
        );
    }
}

impl TreeTask {
    #[inline]
    pub unsafe fn destroy_task(this: *mut Self) {
        Self::destroy_with_nd_task(this, Self::__root::<__tree_node<ValueTypeTask, PairF64Const>>(this));
    }

    #[inline]
    pub unsafe fn destroy_with_nd_task(this: *mut Self, __nd: *mut __tree_node<ValueTypeTask, PairF64Const>) {
        TreeDeleterTask::call_task(
            &mut TreeDeleterTask::new(
                &raw mut (*this).__begin_node as *mut allocator<__tree_node<ValueTypeTask, PairF64Const>>,
            ),
            __nd,
        );
    }

    pub unsafe fn erase_f64(
        this: *mut Self,
        __p: __tree_const_iterator<ValueTypeTask, *mut __tree_node<ValueTypeTask, PairF64Const>>,
    ) -> __tree_iterator<ValueTypeTask, *mut __tree_node<ValueTypeTask, PairF64Const>> {
        let np = __tree_const_iterator::<ValueTypeTask, *mut __tree_node<ValueTypeTask, PairF64Const>>::__get_np(
            &raw const __p,
        );
        let r = Self::__remove_node_pointer::<__tree_node<ValueTypeTask, PairF64Const>>(this, np);
        let na = Self::__node_alloc_mut::<allocator<__tree_node<ValueTypeTask, PairF64Const>>>(this);
        allocator_traits::<allocator<__tree_node<ValueTypeTask, PairF64Const>>>::destroy_pair_6_2::<f64>(
            *na,
            __tree_const_iterator::<ValueTypeTask, *mut __tree_node<ValueTypeTask, PairF64Const>>::deref::<PairF64Const>(
                &raw const __p,
            ) as *mut PairF64Const,
        );
        allocator_traits::<allocator<__tree_node<ValueTypeTask, PairF64Const>>>::deallocate::<
            __tree_node<ValueTypeTask, PairF64Const>,
        >(na, np, 1);
        r
    }
}

impl<T: Copy>
    __tree_2<
        __value_type<T, ZoneVector<T>>,
        __map_value_compare<T, pair<T, ZoneVector<T>>, less<T>>,
        ZoneAllocator<pair<T, ZoneVector<T>>>,
        ZoneAllocator<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>,
    >
{
    pub unsafe fn __construct_node_pair_3(
        this: *mut Self,
        __args: *mut pair<T, ZoneVector<T>>,
    ) -> unique_ptr_2<
        __tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>,
        __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>>,
    >
    where
        unique_ptr_2<
            __tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>>,
        >: rt::Destroy,
        pair<T, ZoneVector<T>>: ConstructMove<*mut pair<T, ZoneVector<T>>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>, __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>>>>::with_p_move(allocator_traits::<ZoneAllocator<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>>::allocate::<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>(na, 1), __tree_node_destructor::<ZoneAllocator<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>>::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_value_type_pair_2::<
            T,
            ZoneVector<T>,
            *mut ZoneAllocator<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>,
            ZoneAllocator<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>,
        >(
            <unique_ptr_2<
                __tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>,
                __tree_node_destructor<
                    ZoneAllocator<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>,
                >,
            >>::deref(&raw const h),
            na,
            __args,
        );
        (*<unique_ptr_2<
            __tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>,
            __tree_node_destructor<ZoneAllocator<__tree_node<__value_type<T, ZoneVector<T>>, pair<T, ZoneVector<T>>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}
