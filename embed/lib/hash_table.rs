// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__hash_table
// What libv8.so has in another form than lib/hash_table.rs, or alone.

use super::*;
use crate::lib::memory::DestroyAt;
use crate::lib::tuple::TupleIsolateMove;

impl<T: Copy, U: Copy> __hash_node_destructor<allocator<__hash_node<T, U>>> {
    #[inline]
    pub unsafe fn call_hash_node(this: *mut Self, __p: *mut __hash_node<T, U>)
    where
        *mut U: DestroyAt<(), 0>,
    {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__hash_node<T, U>>>::destroy::<_, (), 0>(
                *(*this).__na,
                __hash_node::__get_value(__p),
            );
            __destroy_at::<_, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl<T: Copy> __hash_node_destructor<allocator<__hash_node<T, T>>> {
    #[inline]
    pub unsafe fn call_hash_node_3(this: *mut Self, __p: *mut __hash_node<T, T>)
    where
        *mut T: DestroyAt<(), 0>,
    {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__hash_node<T, T>>>::destroy::<T, (), 0>(
                *(*this).__na,
                __hash_node::__get_value(__p),
            );
            __destroy_at::<_, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::deallocate_allocator((*this).__na, __p, 1);
        }
    }
}

impl<_Tp: Copy, _Hash: Copy, _Equal: Copy, T: Copy> __hash_table<_Tp, _Hash, _Equal, T> {
    #[inline]
    pub unsafe fn __deallocate_node_hash_node(this: *mut Self, __nd: *mut __hash_node<_Tp, T>)
    where
        *mut T: DestroyAt<(), 0>,
    {
        let alloc_ = Self::__node_alloc_mut(this);
        allocator_traits::<allocator<__hash_node<_Tp, T>>>::destroy::<_, (), 0>(
            *alloc_,
            __hash_node::__get_value(__nd),
        );
        __destroy_at::<_, (), (), 0>(__nd);
        allocator_traits::deallocate(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_hash_node(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut __hash_node<_Tp, T>>,
    ) where
        *mut T: DestroyAt<(), 0>,
    {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_hash_node(this, __hash_node_base::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_3(this: *mut Self)
    where
        *mut T: DestroyAt<(), 0>,
    {
        Self::__deallocate_node_list_hash_node(this, (*this).__first_node.__next);
        UniquePtrArray::destroy_2(&raw mut (*this).__bucket_list);
    }

    pub unsafe fn clear_2(this: *mut Self)
    where
        *mut T: DestroyAt<(), 0>,
    {
        if *Self::size_mut(this) > 0 {
            Self::__deallocate_node_list_hash_node(this, (*this).__first_node.__next);
            (*this).__first_node.__next = ptr::null_mut();
            let bc = Self::bucket_count(this);
            for __i in 0..bc {
                *UniquePtrArray::index(&raw const (*this).__bucket_list, __i) = ptr::null_mut();
            }
            *Self::size_mut(this) = 0;
        }
    }
}

impl<_Tp: Copy, _Hash: Copy> __hash_table<_Tp, _Hash, equal_to<_Tp>> {
    #[inline]
    pub unsafe fn __deallocate_node_hash_node_3(this: *mut Self, __nd: *mut __hash_node<_Tp, _Tp>)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        let alloc_: *mut allocator<__hash_node<_Tp, _Tp>> = Self::__node_alloc_mut(this);
        allocator_traits::<allocator<__hash_node<_Tp, _Tp>>>::destroy::<_Tp, (), 0>(
            *alloc_,
            __hash_node::__get_value(__nd),
        );
        __destroy_at::<_, (), (), 0>(__nd);
        allocator_traits::deallocate_allocator(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_hash_node_3(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>,
    ) where
        *mut _Tp: DestroyAt<(), 0>,
    {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_hash_node_3(this, __hash_node_base::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_2(this: *mut Self)
    where
        *mut _Tp: DestroyAt<(), 0>,
    {
        Self::__deallocate_node_list_hash_node_3(this, (*this).__first_node.__next);
        UniquePtrArray::destroy(&raw mut (*this).__bucket_list);
    }
}

pub type HashTableEmplaceUniqueClosureUsizeRefTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<usize, Global<Context>>,
    UnorderedMapHasherContext,
    UnorderedMapEqualContext,
    allocator<pair<usize, Global<Context>>>,
    tuple_1_2<*mut usize>,
    TupleIsolateMove,
    HashTableContext,
>;

impl<T: Copy, U: Copy> Clear for __hash_table<T, U, equal_to<T>>
where
    *mut T: DestroyAt<(), 0>,
{
    #[inline(always)]
    unsafe fn clear(this: *mut Self) { <__hash_table<T, U, equal_to<T>>>::clear_2(this) }
}
