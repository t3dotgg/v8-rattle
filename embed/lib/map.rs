// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map
// What libv8.so has in another form than lib/map.rs, or alone.

use super::*;
use crate::lib::memory::DestroyAt;
use crate::src::base::growing_circular_queue::Allocate;

impl<_Key: Copy, _Tp: Copy, _Compare: Copy, T: Copy> MapPairZoneAllocator<_Key, _Tp, _Compare, T> {
    #[inline]
    pub unsafe fn emplace_2<_Args0: Copy, _Args1: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: *mut U,
        __args_2: *mut V,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>: rt::Destroy,
        __priority_tag_0: TryKeyExtractionImplWithWithoutKeyU32<
                _Key,
                U,
                V,
                _Tp,
                T,
                U,
                V,
                pair<__tree_iterator<__value_type<_Key, _Tp>, *mut T>, bool>,
                _Args0,
                _Args1,
            >,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqualAstRawString<_Key, (), ()> + FindEqualAstRawString<pair<_Key, _Tp>, (), ()>,
        ZoneAllocator<T>: Allocate<T>,
        T: ConstructWithNaWrapperTypeInfo<*mut ZoneAllocator<T>, U, V, ZoneAllocator<T>, _Args0, _Args1>
            + GetValue<pair<_Key, _Tp>>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>::from_pair(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, _Compare>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::__emplace_unique_3::<
            _Args0,
            _Args1,
            U,
            V,
        >(
            &raw mut (*this).__tree,
            __args,
            __args_2,
        ))
    }
}

impl<_Key: Copy, _Tp: Copy> map<_Key, _Tp, less<_Key>, allocator<pair<_Key, _Tp>>> {
    #[inline]
    pub unsafe fn erase_tree_iterator_value_type___tree_iterator___map_iterator(
        this: *mut Self,
        __p: __map_iterator<
            __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
        >,
    ) -> __map_iterator<
        __tree_iterator<__value_type<_Key, _Tp>, *mut __tree_node<__value_type<_Key, _Tp>, pair<_Key, _Tp>>>,
    >
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        __map_iterator::from___value_type(__tree::erase_tree_const_iterator(
            &raw mut (*this).__tree,
            __tree_const_iterator::from___tree_iterator(__p.__i),
        ))
    }
}

impl<_Key: Copy, _Tp: Copy, T: Copy> MapPairZoneAllocator<_Key, _Tp, less<_Key>, T> {
    #[inline]
    pub unsafe fn insert_pair_3<U: Copy, V: Copy>(
        this: *mut Self,
        __v: *mut pair<_Key, _Tp>,
    ) -> pair<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImpl<
                _Key,
                *mut pair<_Key, _Tp>,
                __value_type<_Key, _Tp>,
                T,
                *mut pair<_Key, _Tp>,
                pair<__tree_iterator<__value_type<_Key, _Tp>, *mut T>, bool>,
                pair<_Key, _Tp>,
            >,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqualAstRawString<_Key, U, V> + FindEqualAstRawString<pair<_Key, _Tp>, (), ()>,
        ZoneAllocator<T>: Allocate<T>,
        T: ConstructWithNa<*mut ZoneAllocator<T>, pair<_Key, _Tp>, ZoneAllocator<T>, pair<_Key, _Tp>>
            + GetValue<pair<_Key, _Tp>>,
    {
        pair::<__map_iterator<__tree_iterator<__value_type<_Key, _Tp>, *mut T>>, bool>::from_pair(__tree_2::<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >::__emplace_unique_5::<
            pair<_Key, _Tp>,
            _Key,
            U,
            V,
            (),
            (),
        >(
            &raw mut (*this).__tree,
            __v,
        ))
    }

    pub unsafe fn index_copy(this: *mut Self, __k: *const _Key) -> *mut _Tp
    where
        unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>: rt::Destroy,
        T: GetValue<pair<_Key, _Tp>>,
        __priority_tag_1: TryKeyExtractionImplWithPc<
                _Key,
                *const piecewise_construct_t,
                tuple_1<*const _Key>,
                *mut tuple_0,
                _Tp,
                T,
                *const piecewise_construct_t,
                *mut tuple_1<*const _Key>,
                *mut tuple_0,
                pair<__tree_iterator<__value_type<_Key, _Tp>, *mut T>, bool>,
                tuple_0,
            >,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqualAstRawString<_Key, (), ()> + FindEqualAstRawString<pair<_Key, _Tp>, (), ()>,
        ZoneAllocator<T>: Allocate<T>,
        *mut T: ConstructAtI32PiecewiseConstructT<
                *mut ZoneAllocator<T>,
                piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                *mut ZoneAllocator<T>,
                *const piecewise_construct_t,
                tuple_1<*const _Key>,
                tuple_0,
                (),
                0,
            >,
    {
        &raw mut (*__tree_iterator::<__value_type<_Key, _Tp>, *mut T>::arrow(
            &__tree_2::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
                ZoneAllocator<pair<_Key, _Tp>>,
                ZoneAllocator<T>,
            >::__emplace_unique_piecewise_construct_t::<tuple_1<*const _Key>, tuple_0, (), ()>(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const _Key>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn index(this: *mut Self, __k: *mut _Key) -> *mut _Tp
    where
        unique_ptr_2<T, __tree_node_destructor<ZoneAllocator<T>>>: rt::Destroy,
        T: GetValue<pair<_Key, _Tp>>,
        __priority_tag_1: TryKeyExtractionImplWithPc<
                _Key,
                *const piecewise_construct_t,
                tuple_1_2<*mut _Key>,
                *mut tuple_0,
                _Tp,
                T,
                *const piecewise_construct_t,
                *mut tuple_1_2<*mut _Key>,
                *mut tuple_0,
                pair<__tree_iterator<__value_type<_Key, _Tp>, *mut T>, bool>,
                tuple_0,
            >,
        __tree_2<
            __value_type<_Key, _Tp>,
            __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
            ZoneAllocator<pair<_Key, _Tp>>,
            ZoneAllocator<T>,
        >: FindEqualAstRawString<_Key, (), ()> + FindEqualAstRawString<pair<_Key, _Tp>, (), ()>,
        ZoneAllocator<T>: Allocate<T>,
        *mut T: ConstructAtI32PiecewiseConstructT<
                *mut ZoneAllocator<T>,
                piecewise_construct_t,
                tuple_1_2<*mut _Key>,
                tuple_0,
                *mut ZoneAllocator<T>,
                *const piecewise_construct_t,
                tuple_1_2<*mut _Key>,
                tuple_0,
                (),
                0,
            >,
    {
        &raw mut (*__tree_iterator::<__value_type<_Key, _Tp>, *mut T>::arrow(
            &__tree_2::<
                __value_type<_Key, _Tp>,
                __map_value_compare<_Key, pair<_Key, _Tp>, less<_Key>>,
                ZoneAllocator<pair<_Key, _Tp>>,
                ZoneAllocator<T>,
            >::__emplace_unique_piecewise_construct_t::<tuple_1_2<*mut _Key>, tuple_0, (), ()>(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_2::<_Key, _, tuple_1_2<*mut _Key>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl<_Key: Copy, T: Copy>
    map<_Key, vector<T, allocator<T>>, less<_Key>, allocator<pair<_Key, vector<T, allocator<T>>>>>
{
    #[inline]
    pub unsafe fn destroy_8(this: *mut Self)
    where
        *mut T: DestroyAt<(), 0>,
    {
        __tree::<
            __value_type<_Key, vector<T, allocator<T>>>,
            __map_value_compare<_Key, pair<_Key, vector<T, allocator<T>>>, less<_Key>>,
            allocator<pair<_Key, vector<T, allocator<T>>>>,
        >::destroy_6(&raw mut (*this).__tree);
    }
}
