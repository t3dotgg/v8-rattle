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
use crate::lib::memory::DestroyAt;

impl<T: Copy, U: Copy> __tree_node_destructor<allocator<__tree_node<T, U>>> {
    #[inline]
    pub unsafe fn call_tree_node_2<V: Copy>(this: *mut Self, __p: *mut __tree_node<T, U>)
    where
        *mut U: DestroyAt<V, 0>,
    {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<T, U>>>::destroy::<_, V, 0>(
                *(*this).__na,
                __tree_node::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }

    #[inline]
    pub unsafe fn call_tree_node_3(this: *mut Self, __p: *mut __tree_node<T, U>)
    where
        *mut U: DestroyAt<(), 0>,
    {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<T, U>>>::destroy::<U, (), 0>(
                *(*this).__na,
                __tree_node::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::deallocate_allocator((*this).__na, __p, 1);
        }
    }
}

impl<T: Copy, U: Copy>
    __tree_node_destructor<
        allocator<__tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>>,
    >
{
    #[inline]
    pub unsafe fn call_value_type_3(
        this: *mut Self,
        __p: *mut __tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>,
    ) where
        *mut U: DestroyAt<(), 0>,
    {
        if (*this).__value_constructed {
            allocator_traits::destroy_pair_4(*(*this).__na, __tree_node::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl<T: Copy, U: Copy, V: Copy> memory::Call<__tree_node<T, U>, V>
    for __tree_node_destructor<allocator<__tree_node<T, U>>>
where
    *mut U: DestroyAt<V, 0>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, __p: *mut __tree_node<T, U>) {
        __tree_node_destructor::<allocator<__tree_node<T, U>>>::call_tree_node_2::<V>(this, __p)
    }
}

impl<_Tp: Copy, _Compare: Copy, T: Copy> __tree_deleter<_Tp, _Compare, allocator<T>, allocator<__tree_node<_Tp, T>>> {
    #[inline]
    pub unsafe fn call_tree_node_3<U: Copy>(this: *mut Self, __ptr: *mut __tree_node<_Tp, T>)
    where
        *mut T: DestroyAt<U, 0>,
    {
        if __ptr.is_null() {
            return;
        }
        Self::call_tree_node_3::<U>(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<_Tp, T>>>::destroy::<_, U, 0>(
            *(*this).__alloc,
            __tree_node::__get_value(__ptr),
        );
        allocator_traits::deallocate((*this).__alloc, __ptr, 1);
        Self::call_tree_node_3::<U>(this, __static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(right));
    }

    #[inline]
    pub unsafe fn call_tree_node_4(this: *mut Self, __ptr: *mut __tree_node<_Tp, T>)
    where
        *mut T: DestroyAt<(), 0>,
    {
        if __ptr.is_null() {
            return;
        }
        Self::call_tree_node_4(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<_Tp, T>>>::destroy::<T, (), 0>(
            *(*this).__alloc,
            __tree_node::__get_value(__ptr),
        );
        allocator_traits::deallocate_allocator((*this).__alloc, __ptr, 1);
        Self::call_tree_node_4(this, __static_fancy_pointer_cast::<_, __tree_node<_Tp, T>>(right));
    }
}

impl<T: Copy, U: Copy>
    __tree_deleter<
        __value_type<T, vector<U, allocator<U>>>,
        __map_value_compare<T, pair<T, vector<U, allocator<U>>>, less<T>>,
        allocator<pair<T, vector<U, allocator<U>>>>,
        allocator<__tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>>,
    >
{
    #[inline]
    pub unsafe fn call_value_type_3(
        this: *mut Self,
        __ptr: *mut __tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>,
    ) where
        *mut U: DestroyAt<(), 0>,
    {
        if __ptr.is_null() {
            return;
        }
        Self::call_value_type_3(
            this,
            __static_fancy_pointer_cast::<
                _,
                __tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>,
            >((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::destroy_pair_4(*(*this).__alloc, __tree_node::__get_value(__ptr));
        allocator_traits::deallocate((*this).__alloc, __ptr, 1);
        Self::call_value_type_3(
            this,
            __static_fancy_pointer_cast::<
                _,
                __tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>,
            >(right),
        );
    }
}

impl<_Tp: Copy, _Compare: Copy, T: Copy, U: Copy> __tree_2<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<U>> {
    #[inline]
    pub unsafe fn __emplace_unique_5<_Args0: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        __args: *mut T,
    ) -> pair<__tree_iterator<_Tp, *mut U>, bool>
    where
        unique_ptr_2<U, __tree_node_destructor<ZoneAllocator<U>>>: rt::Destroy,
        __priority_tag_1:
            TryKeyExtractionImpl<V, *mut T, _Tp, U, *mut T, pair<__tree_iterator<_Tp, *mut U>, bool>, _Args0>,
        Self: FindEqualAstRawString<V, W, X> + FindEqualAstRawString<T, Y, Z>,
        ZoneAllocator<U>: Allocate<U>,
        U: ConstructWithNa<*mut ZoneAllocator<U>, T, ZoneAllocator<U>, _Args0> + GetValue<T>,
    {
        __try_key_extraction::<V, _Args0, _, _Tp, U, *mut T>(
            move |__key: *const V, __args2: *mut T| -> pair<__tree_iterator<_Tp, *mut U>, bool> {
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<V, W, X>>::__find_equal(this, __key);
                let mut r = __static_fancy_pointer_cast::<_, U>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<U, __tree_node_destructor<ZoneAllocator<U>>>, h = Self::__construct_node_6::<_Args0>(this, __args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<_Tp, *mut U>::with___tree_node(r), inserted)
            },
            move |__args2: *mut T| -> pair<__tree_iterator<_Tp, *mut U>, bool> {
                rt::scoped!(unique_ptr_2<U, __tree_node_destructor<ZoneAllocator<U>>>, h = Self::__construct_node_6::<_Args0>(this, __args2));
                let pair { first: __parent, second: __child } = <Self as FindEqualAstRawString<T, Y, Z>>::__find_equal(
                    this,
                    <U as GetValue<T>>::__get_value(unique_ptr_2::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<_, U>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<_Tp, *mut U>::with___tree_node(r), inserted)
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __copy_construct_tree_tree_node_ptr(this: *mut Self, __src: *mut U) -> *mut U
    where
        unique_ptr_2<U, __tree_node_destructor<ZoneAllocator<U>>>: rt::Destroy,
        Self: ConstructFromTreeBlock<U, T>,
        ZoneAllocator<U>: Allocate<U>,
        U: ConstructWithNa<*mut ZoneAllocator<U>, T, ZoneAllocator<U>, *const T>,
    {
        <Self as ConstructFromTreeBlock<U, T>>::__construct_from_tree(this, __src, move |__val: *const T| {
            Self::__construct_node::<T, U>(this, __val)
        })
    }

    pub unsafe fn __construct_node_6<_Args0: Copy>(
        this: *mut Self,
        __args: *mut T,
    ) -> unique_ptr_2<U, __tree_node_destructor<ZoneAllocator<U>>>
    where
        unique_ptr_2<U, __tree_node_destructor<ZoneAllocator<U>>>: rt::Destroy,
        ZoneAllocator<U>: Allocate<U>,
        U: ConstructWithNa<*mut ZoneAllocator<U>, T, ZoneAllocator<U>, _Args0>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<U, __tree_node_destructor<ZoneAllocator<U>>>>::with_ptr_move(
            allocator_traits::<ZoneAllocator<U>>::allocate::<U>(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_tree_node::<_, _Args0, _, _, ZoneAllocator<U>>(
            unique_ptr_2::deref(&raw const h),
            na,
            *__args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<_Tp: Copy, _Compare: Copy, T: Copy> __tree<_Tp, _Compare, allocator<T>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        *mut T: DestroyAt<(), 0>,
    {
        Self::destroy_with_nd_tree_node_2(this, Self::__root::<__tree_node<_Tp, T>>(this));
    }

    #[inline]
    pub unsafe fn destroy_with_nd_tree_node_2(this: *mut Self, __nd: *mut __tree_node<_Tp, T>)
    where
        *mut T: DestroyAt<(), 0>,
    {
        __tree_deleter::<_Tp, _Compare, allocator<T>, allocator<__tree_node<_Tp, T>>>::call_tree_node_4(
            &mut __tree_deleter::<_Tp, _Compare, allocator<T>, allocator<__tree_node<_Tp, T>>>::new(
                &raw mut (*this).__begin_node as *mut allocator<__tree_node<_Tp, T>>,
            ),
            __nd,
        );
    }

    pub unsafe fn __construct_node<_Args0: Copy, U: Copy>(
        this: *mut Self,
        __args: T,
    ) -> unique_ptr_2<U, __tree_node_destructor<allocator<U>>>
    where
        unique_ptr_2<U, __tree_node_destructor<allocator<U>>>: rt::Destroy,
        allocator<U>: Allocate<U>,
        U: ConstructWithNa<allocator<U>, T, allocator<U>, _Args0>,
    {
        let na = Self::__node_alloc_mut::<allocator<U>>(this);
        let mut h = <unique_ptr_2<U, __tree_node_destructor<allocator<U>>>>::with_ptr_move(
            allocator_traits::<allocator<U>>::allocate::<U>(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_tree_node::<_, _Args0, _, _, allocator<U>>(unique_ptr_2::deref(&raw const h), *na, __args);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase_tree_const_iterator(
        this: *mut Self,
        __p: __tree_const_iterator<_Tp, *mut __tree_node<_Tp, T>>,
    ) -> __tree_iterator<_Tp, *mut __tree_node<_Tp, T>>
    where
        *mut T: DestroyAt<(), 0>,
    {
        let np = __tree_const_iterator::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na = Self::__node_alloc_mut::<allocator<__tree_node<_Tp, T>>>(this);
        allocator_traits::<allocator<__tree_node<_Tp, T>>>::destroy::<_, (), 0>(
            *na,
            __tree_const_iterator::deref::<T>(&raw const __p) as *mut T,
        );
        allocator_traits::deallocate(na, np, 1);
        r
    }

    pub unsafe fn __erase_unique_2<_Key: Copy>(this: *mut Self, __k: *const _Key) -> usize
    where
        Self: FindEqual<_Key, (), ()>,
        *mut T: DestroyAt<(), 0>,
    {
        let i = Self::find_mut::<_Key, __tree_node<_Tp, T>, (), ()>(this, __k);
        if eq(i, Self::end_mut::<__tree_node<_Tp, T>>(this)) {
            return 0;
        }
        Self::erase_tree_const_iterator(this, __tree_const_iterator::from___tree_iterator(i));
        1
    }
}

impl<_Tp: Copy, _Compare: Copy> __tree<_Tp, _Compare, allocator<_Tp>> {
    #[inline]
    pub unsafe fn __emplace_hint_unique_move<T: Copy>(
        this: *mut Self,
        __p: __tree_const_iterator<_Tp, *mut T>,
        __args: *mut _Tp,
    ) -> pair<__tree_iterator<_Tp, *mut T>, bool>
    where
        unique_ptr_2<T, __tree_node_destructor<allocator<T>>>: rt::Destroy,
        __priority_tag_1:
            TryKeyExtractionImpl<_Tp, *mut _Tp, _Tp, T, _Tp, pair<__tree_iterator<_Tp, *mut T>, bool>, _Tp>,
        Self: FindEqualWithHint<_Tp, T, _Tp, ()>,
        allocator<T>: Allocate<T>,
        T: ConstructWithNa<allocator<T>, _Tp, allocator<T>, _Tp> + GetValue<_Tp>,
    {
        __try_key_extraction::<_Tp, _Tp, _, _Tp, T, _Tp>(
            move |__key: *const _Tp, __args2: *mut _Tp| -> pair<__tree_iterator<_Tp, *mut T>, bool> {
                let mut dummy = ptr::null_mut::<__tree_node_base>();
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualWithHint<_Tp, T, _Tp, ()>>::__find_equal(this, __p, &raw mut dummy, __key);
                let mut r = __static_fancy_pointer_cast::<_, T>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<T, __tree_node_destructor<allocator<T>>>, h = Self::__construct_node::<_Tp, T>(this, *__args2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<_Tp, *mut T>::with___tree_node(r), inserted)
            },
            move |__args2: _Tp| -> pair<__tree_iterator<_Tp, *mut T>, bool> {
                rt::scoped!(unique_ptr_2<T, __tree_node_destructor<allocator<T>>>, h = Self::__construct_node::<_Tp, T>(this, __args2));
                let mut dummy = ptr::null_mut::<__tree_node_base>();
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualWithHint<_Tp, T, _Tp, ()>>::__find_equal(
                        this,
                        __p,
                        &raw mut dummy,
                        <T as GetValue<_Tp>>::__get_value(unique_ptr_2::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<_, T>(*__child);
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                }
                pair::with_u1(__tree_iterator::<_Tp, *mut T>::with___tree_node(r), (*__child).is_null())
            },
            __args,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy>
    __tree<__value_type<T, U>, __map_value_compare<T, pair<T, U>, V>, allocator<pair<T, U>>>
{
    pub unsafe fn __construct_node_tuple_tuple_3<_Args1: Copy, W: Copy>(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: _Args1,
        __args_3: tuple_0,
    ) -> unique_ptr_2<W, __tree_node_destructor<allocator<W>>>
    where
        unique_ptr_2<W, __tree_node_destructor<allocator<W>>>: rt::Destroy,
        allocator<W>: Allocate<W>,
        *mut W: ConstructAtI32PiecewiseConstructT<
                allocator<W>,
                piecewise_construct_t,
                _Args1,
                tuple_0,
                *mut allocator<W>,
                *const piecewise_construct_t,
                _Args1,
                tuple_0,
                (),
                0,
            >,
    {
        let na = Self::__node_alloc_mut::<allocator<W>>(this);
        let mut h = <unique_ptr_2<W, __tree_node_destructor<allocator<W>>>>::with_ptr_move(
            allocator_traits::<allocator<W>>::allocate::<W>(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        <*mut W as ConstructAtI32PiecewiseConstructT<
            allocator<W>,
            piecewise_construct_t,
            _Args1,
            tuple_0,
            *mut allocator<W>,
            *const piecewise_construct_t,
            _Args1,
            tuple_0,
            (),
            0,
        >>::__construct_at(unique_ptr_2::deref(&raw const h), *na, __args, __args_2, __args_3);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<T: Copy, U: Copy>
    __tree<
        __value_type<T, vector<U, allocator<U>>>,
        __map_value_compare<T, pair<T, vector<U, allocator<U>>>, less<T>>,
        allocator<pair<T, vector<U, allocator<U>>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        *mut U: DestroyAt<(), 0>,
    {
        Self::destroy_with_nd_value_type_3(
            this,
            Self::__root::<__tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>>(
                this,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_value_type_3(
        this: *mut Self,
        __nd: *mut __tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>,
    ) where
        *mut U: DestroyAt<(), 0>,
    {
        __tree_deleter::<
            __value_type<T, vector<U, allocator<U>>>,
            __map_value_compare<T, pair<T, vector<U, allocator<U>>>, less<T>>,
            allocator<pair<T, vector<U, allocator<U>>>>,
            allocator<__tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>>,
        >::call_value_type_3(
            &mut __tree_deleter::<
                __value_type<T, vector<U, allocator<U>>>,
                __map_value_compare<T, pair<T, vector<U, allocator<U>>>, less<T>>,
                allocator<pair<T, vector<U, allocator<U>>>>,
                allocator<__tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>>,
            >::new(
                &raw mut (*this).__begin_node
                    as *mut allocator<
                        __tree_node<__value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>,
                    >,
            ),
            __nd,
        );
    }
}

impl<T: Copy, U: Copy> __tree<__value_type<T, U>, __map_value_compare<T, pair<T, U>, less<T>>, allocator<pair<T, U>>> {
    #[inline]
    pub unsafe fn __emplace_unique_tuple_tuple_2<_Args1: Copy, V: Copy>(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: tuple_0,
    ) -> pair<__tree_iterator<__value_type<T, U>, *mut V>, bool>
    where
        unique_ptr_2<V, __tree_node_destructor<allocator<V>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplWithPc<
                T,
                piecewise_construct_t,
                _Args1,
                tuple_0,
                U,
                V,
                piecewise_construct_t,
                _Args1,
                tuple_0,
                pair<__tree_iterator<__value_type<T, U>, *mut V>, bool>,
                tuple_0,
            >,
        Self: FindEqual<T, (), ()> + FindEqual<pair<T, U>, (), ()>,
        allocator<V>: Allocate<V>,
        *mut V: ConstructAtI32PiecewiseConstructT<
                allocator<V>,
                piecewise_construct_t,
                _Args1,
                tuple_0,
                *mut allocator<V>,
                *const piecewise_construct_t,
                _Args1,
                tuple_0,
                (),
                0,
            >,
        V: GetValue<pair<T, U>>,
    {
        __try_key_extraction_tuple::<T, _, tuple_0, _, _, U, V, piecewise_construct_t, _Args1, tuple_0>(
            move |__key: *const T,
                  __args2: piecewise_construct_t,
                  __args2_2: *mut _Args1,
                  __args2_3: tuple_0|
                  -> pair<__tree_iterator<__value_type<T, U>, *mut V>, bool> {
                let pair { first: __parent, second: __child } =
                    <Self as FindEqual<T, (), ()>>::__find_equal(this, __key);
                let mut r = __static_fancy_pointer_cast::<_, V>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<V, __tree_node_destructor<allocator<V>>>, h = Self::__construct_node_tuple_tuple_3::<_Args1, V>(this, __args2, *__args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, *mut V>::with___tree_node(r), inserted)
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: _Args1,
                  __args2_3: tuple_0|
                  -> pair<__tree_iterator<__value_type<T, U>, *mut V>, bool> {
                rt::scoped!(unique_ptr_2<V, __tree_node_destructor<allocator<V>>>, h = Self::__construct_node_tuple_tuple_3::<_Args1, V>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = <Self as FindEqual<pair<T, U>, (), ()>>::__find_equal(
                    this,
                    <V as GetValue<pair<T, U>>>::__get_value(unique_ptr_2::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<_, V>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, *mut V>::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_2<_Args0: Copy, _Args1: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        __args: V,
        __args_2: W,
    ) -> X
    where
        X: rt::Destroy
            + NewWithValue<Y, __tree_node_destructor<allocator<Y>>>
            + Deref<Y, *mut Y>
            + GetDeleter<__tree_node_destructor<allocator<Y>>>,
        allocator<Y>: Allocate<Y>,
        Y: ConstructWithNaWrapperTypeInfo<allocator<Y>, V, W, allocator<Y>, _Args0, _Args1>,
    {
        let na = Self::__node_alloc_mut::<allocator<Y>>(this);
        let mut h = <X as NewWithValue<Y, __tree_node_destructor<allocator<Y>>>>::new(
            allocator_traits::<allocator<Y>>::allocate::<Y>(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_3::<_, _Args0, _Args1, _, _, _, allocator<Y>>(
            <X as Deref<Y, *mut Y>>::deref(&raw const h),
            *na,
            __args,
            __args_2,
        );
        (*<X as GetDeleter<__tree_node_destructor<allocator<Y>>>>::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    __tree_2<__value_type<T, U>, __map_value_compare<T, pair<T, U>, V>, ZoneAllocator<pair<T, U>>, ZoneAllocator<W>>
{
    #[inline]
    pub unsafe fn __emplace_unique_3<_Args0: Copy, _Args1: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        __args: *mut X,
        __args_2: *mut Y,
    ) -> pair<__tree_iterator<__value_type<T, U>, *mut W>, bool>
    where
        unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>: rt::Destroy,
        __priority_tag_0: TryKeyExtractionImplWithWithoutKeyU32<
                T,
                X,
                Y,
                U,
                W,
                X,
                Y,
                pair<__tree_iterator<__value_type<T, U>, *mut W>, bool>,
                _Args0,
                _Args1,
            >,
        Self: FindEqualAstRawString<T, (), ()> + FindEqualAstRawString<pair<T, U>, (), ()>,
        ZoneAllocator<W>: Allocate<W>,
        W: ConstructWithNaWrapperTypeInfo<*mut ZoneAllocator<W>, X, Y, ZoneAllocator<W>, _Args0, _Args1>
            + GetValue<pair<T, U>>,
    {
        __try_key_extraction_closure_2::<T, _Args0, _Args1, X, Y, U, W, _, _>(
            move |__key: *const T,
                  __args2: *mut X,
                  __args2_2: *mut Y|
                  -> pair<__tree_iterator<__value_type<T, U>, *mut W>, bool> {
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<T, (), ()>>::__find_equal(this, __key);
                let mut r = __static_fancy_pointer_cast::<_, W>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>, h = Self::__construct_node_2::<_Args0, _Args1, X, Y>(this, __args2, __args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, *mut W>::with___tree_node(r), inserted)
            },
            move |__args2: *mut X, __args2_2: *mut Y| -> pair<__tree_iterator<__value_type<T, U>, *mut W>, bool> {
                rt::scoped!(unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>, h = Self::__construct_node_2::<_Args0, _Args1, X, Y>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } =
                    <Self as FindEqualAstRawString<pair<T, U>, (), ()>>::__find_equal(
                        this,
                        <W as GetValue<pair<T, U>>>::__get_value(unique_ptr_2::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<_, W>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                    inserted = true;
                }
                pair::with_u1(__tree_iterator::<__value_type<T, U>, *mut W>::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_ref_2(
        this: *mut Self,
        __args: *const T,
        __args_2: *mut U,
    ) -> unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>
    where
        unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>: rt::Destroy,
        ZoneAllocator<W>: Allocate<W>,
        W: ConstructWithNaWrapperTypeInfo<*mut ZoneAllocator<W>, T, U, ZoneAllocator<W>, *const T, *mut U>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>>::with_ptr_move(
            allocator_traits::<ZoneAllocator<W>>::allocate::<W>(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_3::<_, *const T, *mut U, _, _, _, ZoneAllocator<W>>(
            unique_ptr_2::deref(&raw const h),
            na,
            *__args,
            *__args_2,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_2<_Args0: Copy, _Args1: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        __args: *mut X,
        __args_2: *mut Y,
    ) -> unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>
    where
        unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>: rt::Destroy,
        ZoneAllocator<W>: Allocate<W>,
        W: ConstructWithNaWrapperTypeInfo<*mut ZoneAllocator<W>, X, Y, ZoneAllocator<W>, _Args0, _Args1>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>>::with_ptr_move(
            allocator_traits::<ZoneAllocator<W>>::allocate::<W>(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_3::<_, _Args0, _Args1, _, _, _, ZoneAllocator<W>>(
            unique_ptr_2::deref(&raw const h),
            na,
            *__args,
            *__args_2,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_tuple<_Args1: Copy, _Args2: Copy, const N: usize>(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut _Args2,
    ) -> unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>
    where
        unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>: rt::Destroy,
        ZoneAllocator<W>: Allocate<W>,
        *mut W: ConstructAtI32PiecewiseConstructT<
                *mut ZoneAllocator<W>,
                piecewise_construct_t,
                _Args1,
                _Args2,
                *mut ZoneAllocator<W>,
                *const piecewise_construct_t,
                _Args1,
                _Args2,
                (),
                N,
            >,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>>::with_ptr_move(
            allocator_traits::<ZoneAllocator<W>>::allocate::<W>(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        <*mut W as ConstructAtI32PiecewiseConstructT<
            *mut ZoneAllocator<W>,
            piecewise_construct_t,
            _Args1,
            _Args2,
            *mut ZoneAllocator<W>,
            *const piecewise_construct_t,
            _Args1,
            _Args2,
            (),
            N,
        >>::__construct_at(unique_ptr_2::deref(&raw const h), na, *__args, *__args_2, *__args_3);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<T: Copy, U: Copy, V: Copy>
    __tree_2<
        __value_type<T, U>,
        __map_value_compare<T, pair<T, U>, less<T>>,
        ZoneAllocator<pair<T, U>>,
        ZoneAllocator<V>,
    >
{
    pub unsafe fn __construct_node_4(
        this: *mut Self,
        __args: *const T,
        __args_2: *const U,
    ) -> unique_ptr_2<V, __tree_node_destructor<ZoneAllocator<V>>>
    where
        unique_ptr_2<V, __tree_node_destructor<ZoneAllocator<V>>>: rt::Destroy,
        ZoneAllocator<V>: Allocate<V>,
        V: ConstructWithNaWrapperTypeInfo<*mut ZoneAllocator<V>, T, U, ZoneAllocator<V>, *const T, *const U>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<V, __tree_node_destructor<ZoneAllocator<V>>>>::with_ptr_move(
            allocator_traits::<ZoneAllocator<V>>::allocate::<V>(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_3::<_, *const T, *const U, _, _, _, ZoneAllocator<V>>(
            unique_ptr_2::deref(&raw const h),
            na,
            *__args,
            *__args_2,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<T: Copy, _Tp: Copy, U: Copy, _Args0: Copy, _Compare: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    EmplaceUnique<*mut T, _Tp, U, _Args0, V, W, X, Y, Z> for __tree_2<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<U>>
where
    unique_ptr_2<U, __tree_node_destructor<ZoneAllocator<U>>>: rt::Destroy,
    __priority_tag_1: TryKeyExtractionImpl<V, *mut T, _Tp, U, *mut T, pair<__tree_iterator<_Tp, *mut U>, bool>, _Args0>,
    Self: FindEqualAstRawString<V, W, X> + FindEqualAstRawString<T, Y, Z>,
    ZoneAllocator<U>: Allocate<U>,
    U: ConstructWithNa<*mut ZoneAllocator<U>, T, ZoneAllocator<U>, _Args0> + GetValue<T>,
{
    #[inline(always)]
    unsafe fn __emplace_unique(this: *mut Self, __args: *mut T) -> pair<__tree_iterator<_Tp, *mut U>, bool> {
        __tree_2::<_Tp, _Compare, ZoneAllocator<T>, ZoneAllocator<U>>::__emplace_unique_5::<_Args0, V, W, X, Y, Z>(
            this, __args,
        )
    }
}

impl<_Tp: Copy, T: Copy, _Compare: Copy, U: Copy> memory::Call<__tree_node<_Tp, T>, U>
    for __tree_deleter<_Tp, _Compare, allocator<T>, allocator<__tree_node<_Tp, T>>>
where
    *mut T: DestroyAt<U, 0>,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, __ptr: *mut __tree_node<_Tp, T>) {
        __tree_deleter::<_Tp, _Compare, allocator<T>, allocator<__tree_node<_Tp, T>>>::call_tree_node_3::<U>(
            this, __ptr,
        )
    }
}

impl<T: Copy, U: Copy, W: Copy, V: Copy> ConstructNodeAstRawString<*const T, *mut U, W, *const T, *mut U>
    for __tree_2<__value_type<T, U>, __map_value_compare<T, pair<T, U>, V>, ZoneAllocator<pair<T, U>>, ZoneAllocator<W>>
where
    unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>: rt::Destroy,
    ZoneAllocator<W>: Allocate<W>,
    W: ConstructWithNaWrapperTypeInfo<*mut ZoneAllocator<W>, T, U, ZoneAllocator<W>, *const T, *mut U>,
{
    #[inline(always)]
    unsafe fn __construct_node(
        this: *mut Self,
        __args: *const T,
        __args_2: *mut U,
    ) -> unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>> {
        __tree_2::<__value_type<T, U>, __map_value_compare<T, pair<T, U>, V>, ZoneAllocator<pair<T, U>>, ZoneAllocator<W>>::__construct_node_ref_2(this, __args, __args_2)
    }
}

impl<X: Copy, Y: Copy, W: Copy, _Args0: Copy, _Args1: Copy, T: Copy, U: Copy, V: Copy>
    ConstructNodeAstRawString<*mut X, *mut Y, W, _Args0, _Args1>
    for __tree_2<__value_type<T, U>, __map_value_compare<T, pair<T, U>, V>, ZoneAllocator<pair<T, U>>, ZoneAllocator<W>>
where
    unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>>: rt::Destroy,
    ZoneAllocator<W>: Allocate<W>,
    W: ConstructWithNaWrapperTypeInfo<*mut ZoneAllocator<W>, X, Y, ZoneAllocator<W>, _Args0, _Args1>,
{
    #[inline(always)]
    unsafe fn __construct_node(
        this: *mut Self,
        __args: *mut X,
        __args_2: *mut Y,
    ) -> unique_ptr_2<W, __tree_node_destructor<ZoneAllocator<W>>> {
        __tree_2::<__value_type<T, U>, __map_value_compare<T, pair<T, U>, V>, ZoneAllocator<pair<T, U>>, ZoneAllocator<W>>::__construct_node_2::<_Args0, _Args1, X, Y>(this, __args, __args_2)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ConstructNodePiecewiseConstructTF64<T, tuple_0, U>
    for __tree_2<__value_type<V, W>, __map_value_compare<V, pair<V, W>, X>, ZoneAllocator<pair<V, W>>, ZoneAllocator<U>>
where
    unique_ptr_2<U, __tree_node_destructor<ZoneAllocator<U>>>: rt::Destroy,
    ZoneAllocator<U>: Allocate<U>,
    *mut U: ConstructAtI32PiecewiseConstructT<
            *mut ZoneAllocator<U>,
            piecewise_construct_t,
            T,
            tuple_0,
            *mut ZoneAllocator<U>,
            *const piecewise_construct_t,
            T,
            tuple_0,
            (),
            0,
        >,
{
    #[inline(always)]
    unsafe fn __construct_node(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<U, __tree_node_destructor<ZoneAllocator<U>>> {
        __tree_2::<__value_type<V, W>, __map_value_compare<V, pair<V, W>, X>, ZoneAllocator<pair<V, W>>, ZoneAllocator<U>>::__construct_node_tuple::<T, tuple_0, 0>(this, __args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy, V: Copy> ConstructNodeAstRawString<*const T, *const U, V, *const T, *const U>
    for __tree_2<
        __value_type<T, U>,
        __map_value_compare<T, pair<T, U>, less<T>>,
        ZoneAllocator<pair<T, U>>,
        ZoneAllocator<V>,
    >
where
    unique_ptr_2<V, __tree_node_destructor<ZoneAllocator<V>>>: rt::Destroy,
    ZoneAllocator<V>: Allocate<V>,
    V: ConstructWithNaWrapperTypeInfo<*mut ZoneAllocator<V>, T, U, ZoneAllocator<V>, *const T, *const U>,
{
    #[inline(always)]
    unsafe fn __construct_node(
        this: *mut Self,
        __args: *const T,
        __args_2: *const U,
    ) -> unique_ptr_2<V, __tree_node_destructor<ZoneAllocator<V>>> {
        __tree_2::<
            __value_type<T, U>,
            __map_value_compare<T, pair<T, U>, less<T>>,
            ZoneAllocator<pair<T, U>>,
            ZoneAllocator<V>,
        >::__construct_node_4(this, __args, __args_2)
    }
}
