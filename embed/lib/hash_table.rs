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
use crate::lib::memory::{__construct_at_i32_usize, __construct_at_usize_usize_hash_value_type};

impl<T: Copy, U: Copy> __hash_node<__hash_value_type<T, U>, pair<T, U>> {
    #[inline]
    pub unsafe fn construct_hash_value_type_zone_allocator(
        this: *mut Self,
        __hash: usize,
        __na: *mut ZoneAllocator<Self>,
        __args: *mut pair<T, U>,
    ) where
        pair<T, U>: ConstructMove<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>::with_next(std::ptr::null_mut::<
                __hash_node_base<*mut Self>,
            >());
        (*this).__hash = __hash;
        allocator_traits::<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::construct_ref_5::<
            *mut ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            pair<T, U>,
            *mut pair<T, U>,
            0,
        >(__na, Self::__get_value(this), __args);
    }
}

impl HashNodeContext {
    #[inline]
    pub unsafe fn construct_context(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut usize>,
        __args_3: tuple_2<*mut *mut v8_isolate::Isolate, *mut Local<Context>>,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_allocator_tuple_pair_3_2::<
            usize,
            Global<Context>,
            tuple_2<*mut *mut v8_isolate::Isolate, *mut Local<Context>>,
            *mut v8_isolate::Isolate,
            Local<Context>,
        >(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    HashTableZoneAllocator<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, W>,
        __unordered_map_equal<T, pair<T, U>, W, V>,
        pair<T, U>,
    >
{
    pub unsafe fn __construct_node_hash_pair(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair<T, U>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: ConstructMove<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_p_move(
            allocator_traits::<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate::<
                __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            >(na, 1),
            __hash_node_destructor::<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_zone_allocator::<T, U>(
            <unique_ptr_2<
                __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
            >>::deref(&raw const h),
            /* hash = */ __hash,
            na,
            __args,
        );
        (*<unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<T: Copy, U: Copy, V: Copy>
    __hash_table<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        pair<T, U>,
    >
{
    pub unsafe fn __construct_node_hash_2<_Args1: Copy, W: Copy>(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                _Args1,
                tuple_0,
                W,
            >,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_p_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate::<
                __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            >(na, 1),
            __hash_node_destructor::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_5::<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            usize,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            piecewise_construct_t,
            _Args1,
            tuple_0,
            W,
        >(
            <unique_ptr_2<
                __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
            >>::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<T: Copy>
    __hash_table<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
        pair<usize, T>,
    >
{
    #[inline]
    pub unsafe fn __emplace_unique_usize_tuple_piecewise_construct_t<U: Copy>(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const usize>,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
        >: rt::Destroy,
        Self: ConstructNodeHashPiecewiseConstructT<tuple_1<*const usize>, tuple_0, usize, T, U>,
        *mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>,
                piecewise_construct_t,
                tuple_1<*const usize>,
                tuple_0,
                U,
            >,
    {
        __try_key_extraction_tuple_usize::<T, U>(HashTableEmplaceUniqueClosureTuple::<__hash_value_type<usize, T>, __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>, __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>, allocator<pair<usize, T>>, tuple_1<*const usize>, tuple_0, __hash_table<__hash_value_type<usize, T>, __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>, __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>, pair<usize, T>>> { this_: this, _of: std::marker::PhantomData }, move |__args2: *const piecewise_construct_t, __args2_2: *mut tuple_1<*const usize>, __args2_3: *mut tuple_0| -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>>, h = Self::__construct_node_tuple::<U>(this, __args2, __args2_2, __args2_3));
            let r = Self::__node_insert_unique_usize(this, <unique_ptr_2<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>>>::get(&raw const h));
            if r.second {
                <unique_ptr_2<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>>>::release(&raw mut h);
            }
            r
        }, __args, __args_2, __args_3)
    }

    pub unsafe fn __construct_node_tuple<U: Copy>(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const usize>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
        >: rt::Destroy,
        *mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>,
                piecewise_construct_t,
                tuple_1<*const usize>,
                tuple_0,
                U,
            >,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
        >>::with_p_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>::allocate::<
                __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
            >(na, 1),
            __hash_node_destructor::<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>::new(
                na, false,
            ),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            usize,
            T,
            allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>,
            tuple_1<*const usize>,
            tuple_0,
            U,
        >(
            <unique_ptr_2<
                __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
                __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
            >>::deref(&raw const h),
            /* hash = */ 0,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<
            __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        (*<unique_ptr_2<
            __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
        >>::arrow(&raw const h))
        .__hash = (*Self::hash_function_mut(this)).call_usize(
            __hash_node::<__hash_value_type<usize, T>, pair<usize, T>>::__get_value(<unique_ptr_2<
                __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
                __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
            >>::arrow(&raw const h)),
        );
        core::mem::forget(_h);
        h
    }
}

impl<T: Copy>
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
        __unordered_map_hasher<
            *const BasicBlock,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
            HashPtr<*const BasicBlock>,
            equal_to<*const BasicBlock>,
        >,
        __unordered_map_equal<
            *const BasicBlock,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
            equal_to<*const BasicBlock>,
            HashPtr<*const BasicBlock>,
        >,
        allocator<pair<*const BasicBlock, vector<T, allocator<T>>>>,
        tuple_1<*const *const BasicBlock>,
        tuple_0,
        __hash_table<
            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
            __unordered_map_hasher<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                HashPtr<*const BasicBlock>,
                equal_to<*const BasicBlock>,
            >,
            __unordered_map_equal<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                equal_to<*const BasicBlock>,
                HashPtr<*const BasicBlock>,
            >,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn call_basic_block(
        this: *const Self,
        __key: *const *const BasicBlock,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const *const BasicBlock>,
        __args2_3: *mut tuple_0,
    ) -> pair<
        __hash_iterator<
            *mut __hash_node<
                __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
            >,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __hash_node<
                __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                        pair<*const BasicBlock, vector<T, allocator<T>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        let hash = (*__hash_table::<
            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
            __unordered_map_hasher<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                HashPtr<*const BasicBlock>,
                equal_to<*const BasicBlock>,
            >,
            __unordered_map_equal<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                equal_to<*const BasicBlock>,
                HashPtr<*const BasicBlock>,
            >,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
        >::hash_function_mut((*this).this_))
        .call_x(*__key);
        let mut bc = __hash_table::<
            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
            __unordered_map_hasher<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                HashPtr<*const BasicBlock>,
                equal_to<*const BasicBlock>,
            >,
            __unordered_map_equal<
                *const BasicBlock,
                pair<*const BasicBlock, vector<T, allocator<T>>>,
                equal_to<*const BasicBlock>,
                HashPtr<*const BasicBlock>,
            >,
            pair<*const BasicBlock, vector<T, allocator<T>>>,
        >::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<
            __hash_node_base<
                *mut __hash_node<
                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                >,
            >,
        >();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::<
                    __bucket_list_deallocator<
                        allocator<
                            *mut __hash_node_base<
                                *mut __hash_node<
                                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                                >,
                            >,
                        >,
                    >,
                    *mut __hash_node_base<
                        *mut __hash_node<
                            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                        >,
                    >,
                >::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<
                            *mut __hash_node<
                                __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                pair<*const BasicBlock, vector<T, allocator<T>>>,
                            >,
                        >::__hash(nd)
                            == hash
                            || __constrain_hash_2(
                                __hash_node_base::<
                                    *mut __hash_node<
                                        __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                        pair<*const BasicBlock, vector<T, allocator<T>>>,
                                    >,
                                >::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<
                            *mut __hash_node<
                                __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                pair<*const BasicBlock, vector<T, allocator<T>>>,
                            >,
                        >::__hash(nd)
                            == hash
                            && (*__hash_table::<
                                __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                __unordered_map_hasher<
                                    *const BasicBlock,
                                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                                    HashPtr<*const BasicBlock>,
                                    equal_to<*const BasicBlock>,
                                >,
                                __unordered_map_equal<
                                    *const BasicBlock,
                                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                                    equal_to<*const BasicBlock>,
                                    HashPtr<*const BasicBlock>,
                                >,
                                pair<*const BasicBlock, vector<T, allocator<T>>>,
                            >::key_eq_mut((*this).this_))
                            .call_y_ptr(
                                __hash_node::<
                                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                                >::__get_value(__hash_node_base::<
                                    *mut __hash_node<
                                        __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                        pair<*const BasicBlock, vector<T, allocator<T>>>,
                                    >,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<
                            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                        >,
                        __hash_node_destructor<
                            allocator<
                                __hash_node<
                                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                                >,
                            >,
                        >,
                    >,
                    h = __hash_table::<
                        __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                        __unordered_map_hasher<
                            *const BasicBlock,
                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                            HashPtr<*const BasicBlock>,
                            equal_to<*const BasicBlock>,
                        >,
                        __unordered_map_equal<
                            *const BasicBlock,
                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                            equal_to<*const BasicBlock>,
                            HashPtr<*const BasicBlock>,
                        >,
                        pair<*const BasicBlock, vector<T, allocator<T>>>,
                    >::__construct_node_hash_2::<tuple_1<*const *const BasicBlock>, ()>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_2,
                        __args2_3
                    )
                );
                if (*__hash_table::<
                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                    __unordered_map_hasher<
                        *const BasicBlock,
                        pair<*const BasicBlock, vector<T, allocator<T>>>,
                        HashPtr<*const BasicBlock>,
                        equal_to<*const BasicBlock>,
                    >,
                    __unordered_map_equal<
                        *const BasicBlock,
                        pair<*const BasicBlock, vector<T, allocator<T>>>,
                        equal_to<*const BasicBlock>,
                        HashPtr<*const BasicBlock>,
                    >,
                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                >::size_mut((*this).this_))
                .wrapping_add(1) as f32
                    > bc as f32
                        * *__hash_table::<
                            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                            __unordered_map_hasher<
                                *const BasicBlock,
                                pair<*const BasicBlock, vector<T, allocator<T>>>,
                                HashPtr<*const BasicBlock>,
                                equal_to<*const BasicBlock>,
                            >,
                            __unordered_map_equal<
                                *const BasicBlock,
                                pair<*const BasicBlock, vector<T, allocator<T>>>,
                                equal_to<*const BasicBlock>,
                                HashPtr<*const BasicBlock>,
                            >,
                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                        >::max_load_factor_mut((*this).this_)
                {
                    __hash_table::<
                        __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                        __unordered_map_hasher<
                            *const BasicBlock,
                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                            HashPtr<*const BasicBlock>,
                            equal_to<*const BasicBlock>,
                        >,
                        __unordered_map_equal<
                            *const BasicBlock,
                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                            equal_to<*const BasicBlock>,
                            HashPtr<*const BasicBlock>,
                        >,
                        pair<*const BasicBlock, vector<T, allocator<T>>>,
                    >::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::<
                                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                    __unordered_map_hasher<
                                        *const BasicBlock,
                                        pair<*const BasicBlock, vector<T, allocator<T>>>,
                                        HashPtr<*const BasicBlock>,
                                        equal_to<*const BasicBlock>,
                                    >,
                                    __unordered_map_equal<
                                        *const BasicBlock,
                                        pair<*const BasicBlock, vector<T, allocator<T>>>,
                                        equal_to<*const BasicBlock>,
                                        HashPtr<*const BasicBlock>,
                                    >,
                                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                                >::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                    / *__hash_table::<
                                        __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                        __unordered_map_hasher<
                                            *const BasicBlock,
                                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                                            HashPtr<*const BasicBlock>,
                                            equal_to<*const BasicBlock>,
                                        >,
                                        __unordered_map_equal<
                                            *const BasicBlock,
                                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                                            equal_to<*const BasicBlock>,
                                            HashPtr<*const BasicBlock>,
                                        >,
                                        pair<*const BasicBlock, vector<T, allocator<T>>>,
                                    >::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::<
                        __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                        __unordered_map_hasher<
                            *const BasicBlock,
                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                            HashPtr<*const BasicBlock>,
                            equal_to<*const BasicBlock>,
                        >,
                        __unordered_map_equal<
                            *const BasicBlock,
                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                            equal_to<*const BasicBlock>,
                            HashPtr<*const BasicBlock>,
                        >,
                        pair<*const BasicBlock, vector<T, allocator<T>>>,
                    >::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::<
                    __bucket_list_deallocator<
                        allocator<
                            *mut __hash_node_base<
                                *mut __hash_node<
                                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                                >,
                            >,
                        >,
                    >,
                    *mut __hash_node_base<
                        *mut __hash_node<
                            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                        >,
                    >,
                >::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<
                        *mut __hash_node<
                            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                        >,
                    >::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<
                        __hash_node<
                            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                        >,
                        __hash_node_destructor<
                            allocator<
                                __hash_node<
                                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                                >,
                            >,
                        >,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<
                                __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                pair<*const BasicBlock, vector<T, allocator<T>>>,
                            >,
                        >))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<
                        *mut __hash_node<
                            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                        >,
                    >::__ptr(<unique_ptr_2<
                        __hash_node<
                            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                        >,
                        __hash_node_destructor<
                            allocator<
                                __hash_node<
                                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                                >,
                            >,
                        >,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<
                                __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                pair<*const BasicBlock, vector<T, allocator<T>>>,
                            >,
                        >);
                    // fix up __bucket_list_
                    *UniquePtrArray::<
                        __bucket_list_deallocator<
                            allocator<
                                *mut __hash_node_base<
                                    *mut __hash_node<
                                        __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                        pair<*const BasicBlock, vector<T, allocator<T>>>,
                                    >,
                                >,
                            >,
                        >,
                        *mut __hash_node_base<
                            *mut __hash_node<
                                __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                pair<*const BasicBlock, vector<T, allocator<T>>>,
                            >,
                        >,
                    >::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<
                        __hash_node<
                            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                        >,
                        __hash_node_destructor<
                            allocator<
                                __hash_node<
                                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                                >,
                            >,
                        >,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<
                                __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                pair<*const BasicBlock, vector<T, allocator<T>>>,
                            >,
                        >))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::<
                            __bucket_list_deallocator<
                                allocator<
                                    *mut __hash_node_base<
                                        *mut __hash_node<
                                            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                                        >,
                                    >,
                                >,
                            >,
                            *mut __hash_node_base<
                                *mut __hash_node<
                                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                                >,
                            >,
                        >::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<
                                    *mut __hash_node<
                                        __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                        pair<*const BasicBlock, vector<T, allocator<T>>>,
                                    >,
                                >::__hash(
                                    (*(<unique_ptr_2<
                                        __hash_node<
                                            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                                        >,
                                        __hash_node_destructor<
                                            allocator<
                                                __hash_node<
                                                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                                                >,
                                            >,
                                        >,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<
                                                __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                                pair<*const BasicBlock, vector<T, allocator<T>>>,
                                            >,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<
                            *mut __hash_node<
                                __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                pair<*const BasicBlock, vector<T, allocator<T>>>,
                            >,
                        >::__ptr(<unique_ptr_2<
                            __hash_node<
                                __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                pair<*const BasicBlock, vector<T, allocator<T>>>,
                            >,
                            __hash_node_destructor<
                                allocator<
                                    __hash_node<
                                        __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                        pair<*const BasicBlock, vector<T, allocator<T>>>,
                                    >,
                                >,
                            >,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<
                                *mut __hash_node<
                                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                                >,
                            >);
                    }
                } else {
                    (*(<unique_ptr_2<
                        __hash_node<
                            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                        >,
                        __hash_node_destructor<
                            allocator<
                                __hash_node<
                                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                                >,
                            >,
                        >,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<
                                __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                pair<*const BasicBlock, vector<T, allocator<T>>>,
                            >,
                        >))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        __hash_node<
                            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                        >,
                        __hash_node_destructor<
                            allocator<
                                __hash_node<
                                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                                >,
                            >,
                        >,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<
                                __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                pair<*const BasicBlock, vector<T, allocator<T>>>,
                            >,
                        >;
                }
                nd = <unique_ptr_2<
                    __hash_node<
                        __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                        pair<*const BasicBlock, vector<T, allocator<T>>>,
                    >,
                    __hash_node_destructor<
                        allocator<
                            __hash_node<
                                __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                                pair<*const BasicBlock, vector<T, allocator<T>>>,
                            >,
                        >,
                    >,
                >>::release(&raw mut h)
                    as *mut __hash_node_base<
                        *mut __hash_node<
                            __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                            pair<*const BasicBlock, vector<T, allocator<T>>>,
                        >,
                    >;
                // increment size
                let p = __hash_table::<
                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                    __unordered_map_hasher<
                        *const BasicBlock,
                        pair<*const BasicBlock, vector<T, allocator<T>>>,
                        HashPtr<*const BasicBlock>,
                        equal_to<*const BasicBlock>,
                    >,
                    __unordered_map_equal<
                        *const BasicBlock,
                        pair<*const BasicBlock, vector<T, allocator<T>>>,
                        equal_to<*const BasicBlock>,
                        HashPtr<*const BasicBlock>,
                    >,
                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                >::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(
            __hash_iterator::<
                *mut __hash_node<
                    __hash_value_type<*const BasicBlock, vector<T, allocator<T>>>,
                    pair<*const BasicBlock, vector<T, allocator<T>>>,
                >,
            >::with_node(nd),
            inserted,
        )
    }
}

impl<T: Copy, _Args1: Copy>
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<u32, T>,
        __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
        __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
        allocator<pair<u32, T>>,
        _Args1,
        tuple_0,
        __hash_table<
            __hash_value_type<u32, T>,
            __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
            __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
            pair<u32, T>,
        >,
    >
{
    #[inline]
    pub unsafe fn call_u32<U: Copy>(
        this: *const Self,
        __key: *const u32,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut _Args1,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<u32, T>, pair<u32, T>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>,
        >: rt::Destroy,
        *mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>,
                piecewise_construct_t,
                _Args1,
                tuple_0,
                U,
            >,
    {
        let hash = (*__hash_table::<
            __hash_value_type<u32, T>,
            __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
            __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
            pair<u32, T>,
        >::hash_function_mut((*this).this_))
        .call_x(*__key);
        let mut bc = __hash_table::<
            __hash_value_type<u32, T>,
            __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
            __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
            pair<u32, T>,
        >::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd =
            std::ptr::null_mut::<__hash_node_base<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::<
                    __bucket_list_deallocator<
                        allocator<*mut __hash_node_base<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>,
                    >,
                    *mut __hash_node_base<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>,
                >::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>::__hash(nd)
                            == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>::__hash(
                                    nd,
                                ),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>::__hash(nd) == hash && (*__hash_table::<__hash_value_type<u32, T>, __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>, __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>, pair<u32, T>>::key_eq_mut((*this).this_)).call_y_u32(__hash_node::<__hash_value_type<u32, T>, pair<u32, T>>::__get_value(__hash_node_base::<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<u32, T>, pair<u32, T>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>,
                    >,
                    h = __hash_table::<
                        __hash_value_type<u32, T>,
                        __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
                        __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
                        pair<u32, T>,
                    >::__construct_node_hash_2::<_Args1, U>(
                        (*this).this_, hash, __args2, __args2_2, __args2_3
                    )
                );
                if (*__hash_table::<
                    __hash_value_type<u32, T>,
                    __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
                    __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
                    pair<u32, T>,
                >::size_mut((*this).this_))
                .wrapping_add(1) as f32
                    > bc as f32
                        * *__hash_table::<
                            __hash_value_type<u32, T>,
                            __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
                            __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
                            pair<u32, T>,
                        >::max_load_factor_mut((*this).this_)
                {
                    __hash_table::<
                        __hash_value_type<u32, T>,
                        __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
                        __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
                        pair<u32, T>,
                    >::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::<
                                    __hash_value_type<u32, T>,
                                    __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
                                    __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
                                    pair<u32, T>,
                                >::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                    / *__hash_table::<
                                        __hash_value_type<u32, T>,
                                        __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
                                        __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
                                        pair<u32, T>,
                                    >::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::<
                        __hash_value_type<u32, T>,
                        __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
                        __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
                        pair<u32, T>,
                    >::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::<
                    __bucket_list_deallocator<
                        allocator<*mut __hash_node_base<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>,
                    >,
                    *mut __hash_node_base<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>,
                >::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(<unique_ptr_2<
                        __hash_node<__hash_value_type<u32, T>, pair<u32, T>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>::__ptr(
                        <unique_ptr_2<
                            __hash_node<__hash_value_type<u32, T>, pair<u32, T>>,
                            __hash_node_destructor<allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrArray::<
                        __bucket_list_deallocator<
                            allocator<*mut __hash_node_base<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>,
                        >,
                        *mut __hash_node_base<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>,
                    >::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<
                        __hash_node<__hash_value_type<u32, T>, pair<u32, T>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::<
                            __bucket_list_deallocator<
                                allocator<
                                    *mut __hash_node_base<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>,
                                >,
                            >,
                            *mut __hash_node_base<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>,
                        >::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>::__hash(
                                    (*(<unique_ptr_2<
                                        __hash_node<__hash_value_type<u32, T>, pair<u32, T>>,
                                        __hash_node_destructor<
                                            allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>,
                                        >,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>::__ptr(
                            <unique_ptr_2<
                                __hash_node<__hash_value_type<u32, T>, pair<u32, T>>,
                                __hash_node_destructor<allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>,
                            >>::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>,
                        );
                    }
                } else {
                    (*(<unique_ptr_2<
                        __hash_node<__hash_value_type<u32, T>, pair<u32, T>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        __hash_node<__hash_value_type<u32, T>, pair<u32, T>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>;
                }
                nd = <unique_ptr_2<
                    __hash_node<__hash_value_type<u32, T>, pair<u32, T>>,
                    __hash_node_destructor<allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>,
                >>::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>;
                // increment size
                let p = __hash_table::<
                    __hash_value_type<u32, T>,
                    __unordered_map_hasher<u32, pair<u32, T>, functional::hash<u32>, equal_to<u32>>,
                    __unordered_map_equal<u32, pair<u32, T>, equal_to<u32>, functional::hash<u32>>,
                    pair<u32, T>,
                >::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(
            __hash_iterator::<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>::with_node(nd),
            inserted,
        )
    }
}

impl<T: Copy, _Args1: Copy, _Args2: Copy>
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
        allocator<pair<usize, T>>,
        _Args1,
        _Args2,
        __hash_table<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
            pair<usize, T>,
        >,
    >
{
    #[inline]
    pub unsafe fn call<U: Copy>(
        this: *const Self,
        __key: *const usize,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut _Args1,
        __args2_3: *mut _Args2,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
        >: rt::Destroy,
        __hash_table<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
            pair<usize, T>,
        >: ConstructNodeHashPiecewiseConstructT<_Args1, _Args2, usize, T, U>,
    {
        let hash = (*__hash_table::<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
            pair<usize, T>,
        >::hash_function_mut((*this).this_))
        .call_x(*__key);
        let mut bc = __hash_table::<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
            pair<usize, T>,
        >::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd =
            std::ptr::null_mut::<__hash_node_base<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::<
                    __bucket_list_deallocator<
                        allocator<*mut __hash_node_base<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
                    >,
                    *mut __hash_node_base<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>,
                >::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null() && (__hash_node_base::<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>::__hash(nd) == hash || __constrain_hash_2(__hash_node_base::<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>::__hash(nd), bc) == chash) {
                        if __hash_node_base::<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>::__hash(nd) == hash && (*__hash_table::<__hash_value_type<usize, T>, __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>, __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>, pair<usize, T>>::key_eq_mut((*this).this_)).call_y_usize(__hash_node::<__hash_value_type<usize, T>, pair<usize, T>>::__get_value(__hash_node_base::<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
                    >,
                    h = <__hash_table<
                        __hash_value_type<usize, T>,
                        __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
                        __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
                        pair<usize, T>,
                    > as ConstructNodeHashPiecewiseConstructT<_Args1, _Args2, usize, T, U>>::__construct_node_hash(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_2,
                        __args2_3
                    )
                );
                if (*__hash_table::<
                    __hash_value_type<usize, T>,
                    __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
                    __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
                    pair<usize, T>,
                >::size_mut((*this).this_))
                .wrapping_add(1) as f32
                    > bc as f32
                        * *__hash_table::<
                            __hash_value_type<usize, T>,
                            __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
                            __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
                            pair<usize, T>,
                        >::max_load_factor_mut((*this).this_)
                {
                    __hash_table::<
                        __hash_value_type<usize, T>,
                        __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
                        __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
                        pair<usize, T>,
                    >::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::<
                                    __hash_value_type<usize, T>,
                                    __unordered_map_hasher<
                                        usize,
                                        pair<usize, T>,
                                        functional::hash<usize>,
                                        equal_to<usize>,
                                    >,
                                    __unordered_map_equal<
                                        usize,
                                        pair<usize, T>,
                                        equal_to<usize>,
                                        functional::hash<usize>,
                                    >,
                                    pair<usize, T>,
                                >::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                    / *__hash_table::<
                                        __hash_value_type<usize, T>,
                                        __unordered_map_hasher<
                                            usize,
                                            pair<usize, T>,
                                            functional::hash<usize>,
                                            equal_to<usize>,
                                        >,
                                        __unordered_map_equal<
                                            usize,
                                            pair<usize, T>,
                                            equal_to<usize>,
                                            functional::hash<usize>,
                                        >,
                                        pair<usize, T>,
                                    >::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::<
                        __hash_value_type<usize, T>,
                        __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
                        __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
                        pair<usize, T>,
                    >::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::<
                    __bucket_list_deallocator<
                        allocator<*mut __hash_node_base<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
                    >,
                    *mut __hash_node_base<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>,
                >::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(<unique_ptr_2<
                        __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>::__ptr(
                            <unique_ptr_2<
                                __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
                                __hash_node_destructor<
                                    allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>,
                                >,
                            >>::get(&raw const h)
                                as *mut __hash_node_base<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>,
                        );
                    // fix up __bucket_list_
                    *UniquePtrArray::<
                        __bucket_list_deallocator<
                            allocator<
                                *mut __hash_node_base<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>,
                            >,
                        >,
                        *mut __hash_node_base<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>,
                    >::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<
                        __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::<__bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>>, *mut __hash_node_base<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>::__hash((*(<unique_ptr_2<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>)).__next), bc)) = __hash_node_base::<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>::__ptr(<unique_ptr_2<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>>>::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>);
                    }
                } else {
                    (*(<unique_ptr_2<
                        __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>;
                }
                nd = <unique_ptr_2<
                    __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
                    __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
                >>::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>;
                // increment size
                let p = __hash_table::<
                    __hash_value_type<usize, T>,
                    __unordered_map_hasher<usize, pair<usize, T>, functional::hash<usize>, equal_to<usize>>,
                    __unordered_map_equal<usize, pair<usize, T>, equal_to<usize>, functional::hash<usize>>,
                    pair<usize, T>,
                >::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(
            __hash_iterator::<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>::with_node(nd),
            inserted,
        )
    }
}

impl<T: Copy, U: Copy, _Args1: Copy>
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<*mut T, U>,
        __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
        allocator<pair<*mut T, U>>,
        _Args1,
        tuple_0,
        __hash_table<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
            pair<*mut T, U>,
        >,
    >
{
    #[inline]
    pub unsafe fn call<V: Copy>(
        this: *const Self,
        __key: *const *mut T,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut _Args1,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>,
        >: rt::Destroy,
        *mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>,
                piecewise_construct_t,
                _Args1,
                tuple_0,
                V,
            >,
    {
        let hash = (*__hash_table::<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
            pair<*mut T, U>,
        >::hash_function_mut((*this).this_))
        .call_x(*__key);
        let mut bc = __hash_table::<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
            pair<*mut T, U>,
        >::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd =
            std::ptr::null_mut::<__hash_node_base<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::<
                    __bucket_list_deallocator<
                        allocator<
                            *mut __hash_node_base<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>,
                        >,
                    >,
                    *mut __hash_node_base<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>,
                >::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null() && (__hash_node_base::<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>::__hash(nd) == hash || __constrain_hash_2(__hash_node_base::<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>::__hash(nd), bc) == chash) {
                        if __hash_node_base::<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>::__hash(nd) == hash && (*__hash_table::<__hash_value_type<*mut T, U>, __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>, __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>, pair<*mut T, U>>::key_eq_mut((*this).this_)).call_y_ptr(__hash_node::<__hash_value_type<*mut T, U>, pair<*mut T, U>>::__get_value(__hash_node_base::<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>,
                    >,
                    h = __hash_table::<
                        __hash_value_type<*mut T, U>,
                        __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
                        __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
                        pair<*mut T, U>,
                    >::__construct_node_hash_2::<_Args1, V>(
                        (*this).this_, hash, __args2, __args2_2, __args2_3
                    )
                );
                if (*__hash_table::<
                    __hash_value_type<*mut T, U>,
                    __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
                    __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
                    pair<*mut T, U>,
                >::size_mut((*this).this_))
                .wrapping_add(1) as f32
                    > bc as f32
                        * *__hash_table::<
                            __hash_value_type<*mut T, U>,
                            __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
                            __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
                            pair<*mut T, U>,
                        >::max_load_factor_mut((*this).this_)
                {
                    __hash_table::<
                        __hash_value_type<*mut T, U>,
                        __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
                        __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
                        pair<*mut T, U>,
                    >::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::<
                                    __hash_value_type<*mut T, U>,
                                    __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
                                    __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
                                    pair<*mut T, U>,
                                >::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                    / *__hash_table::<
                                        __hash_value_type<*mut T, U>,
                                        __unordered_map_hasher<
                                            *mut T,
                                            pair<*mut T, U>,
                                            HashPtr<*mut T>,
                                            equal_to<*mut T>,
                                        >,
                                        __unordered_map_equal<
                                            *mut T,
                                            pair<*mut T, U>,
                                            equal_to<*mut T>,
                                            HashPtr<*mut T>,
                                        >,
                                        pair<*mut T, U>,
                                    >::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::<
                        __hash_value_type<*mut T, U>,
                        __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
                        __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
                        pair<*mut T, U>,
                    >::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::<
                    __bucket_list_deallocator<
                        allocator<
                            *mut __hash_node_base<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>,
                        >,
                    >,
                    *mut __hash_node_base<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>,
                >::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(<unique_ptr_2<
                        __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        __hash_node_base::<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>::__ptr(
                            <unique_ptr_2<
                                __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
                                __hash_node_destructor<
                                    allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>,
                                >,
                            >>::get(&raw const h)
                                as *mut __hash_node_base<
                                    *mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
                                >,
                        );
                    // fix up __bucket_list_
                    *UniquePtrArray::<
                        __bucket_list_deallocator<
                            allocator<
                                *mut __hash_node_base<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>,
                            >,
                        >,
                        *mut __hash_node_base<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>,
                    >::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<
                        __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::<__bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>>, *mut __hash_node_base<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>::__hash((*(<unique_ptr_2<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>)).__next), bc)) = __hash_node_base::<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>::__ptr(<unique_ptr_2<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>>>::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>);
                    }
                } else {
                    (*(<unique_ptr_2<
                        __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>;
                }
                nd = <unique_ptr_2<
                    __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
                    __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>,
                >>::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>;
                // increment size
                let p = __hash_table::<
                    __hash_value_type<*mut T, U>,
                    __unordered_map_hasher<*mut T, pair<*mut T, U>, HashPtr<*mut T>, equal_to<*mut T>>,
                    __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, HashPtr<*mut T>>,
                    pair<*mut T, U>,
                >::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(
            __hash_iterator::<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>::with_node(nd),
            inserted,
        )
    }
}

impl<_Args1: Copy>
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<InstanceType, UnorderedMapI32String>,
        UnorderedMapHasherStringUnorderedMap,
        UnorderedMapEqualStringUnorderedMap,
        allocator<pair<InstanceType, UnorderedMapI32String>>,
        _Args1,
        tuple_0,
        HashTableStringUnorderedMap,
    >
{
    #[inline]
    pub unsafe fn call<T: Copy>(
        this: *const Self,
        __key: *const InstanceType,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut _Args1,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeStringUnorderedMap>, bool>
    where
        pair<InstanceType, UnorderedMapI32String>: NewPiecewiseConstructT<_Args1, T>,
    {
        let hash = (*HashTableStringUnorderedMap::hash_function_mut((*this).this_)).call_x(*__key);
        let mut bc = HashTableStringUnorderedMap::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeStringUnorderedMap>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayInstanceType::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeStringUnorderedMap>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeStringUnorderedMap>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeStringUnorderedMap>::__hash(nd) == hash
                            && (*HashTableStringUnorderedMap::key_eq_mut((*this).this_)).call_y(
                                HashNodeStringUnorderedMap::__get_value(__hash_node_base::<
                                    *mut HashNodeStringUnorderedMap,
                                >::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeStringUnorderedMap, __hash_node_destructor<allocator<HashNodeStringUnorderedMap>>>, h = HashTableStringUnorderedMap::__construct_node_hash_2::<_Args1, T>((*this).this_, hash, __args2, __args2_2, __args2_3));
                if (*HashTableStringUnorderedMap::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableStringUnorderedMap::max_load_factor_mut((*this).this_)
                {
                    HashTableStringUnorderedMap::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableStringUnorderedMap::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableStringUnorderedMap::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableStringUnorderedMap::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayInstanceType::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeStringUnorderedMap>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(<unique_ptr_2<
                        HashNodeStringUnorderedMap,
                        __hash_node_destructor<allocator<HashNodeStringUnorderedMap>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeStringUnorderedMap>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeStringUnorderedMap>::__ptr(<unique_ptr_2<
                        HashNodeStringUnorderedMap,
                        __hash_node_destructor<allocator<HashNodeStringUnorderedMap>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeStringUnorderedMap>);
                    // fix up __bucket_list_
                    *UniquePtrArrayInstanceType::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<
                        HashNodeStringUnorderedMap,
                        __hash_node_destructor<allocator<HashNodeStringUnorderedMap>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeStringUnorderedMap>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayInstanceType::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeStringUnorderedMap>::__hash(
                                    (*(<unique_ptr_2<
                                        HashNodeStringUnorderedMap,
                                        __hash_node_destructor<allocator<HashNodeStringUnorderedMap>>,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeStringUnorderedMap>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeStringUnorderedMap>::__ptr(<unique_ptr_2<
                            HashNodeStringUnorderedMap,
                            __hash_node_destructor<allocator<HashNodeStringUnorderedMap>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeStringUnorderedMap>);
                    }
                } else {
                    (*(<unique_ptr_2<
                        HashNodeStringUnorderedMap,
                        __hash_node_destructor<allocator<HashNodeStringUnorderedMap>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeStringUnorderedMap>))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeStringUnorderedMap,
                        __hash_node_destructor<allocator<HashNodeStringUnorderedMap>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeStringUnorderedMap>;
                }
                nd = <unique_ptr_2<
                    HashNodeStringUnorderedMap,
                    __hash_node_destructor<allocator<HashNodeStringUnorderedMap>>,
                >>::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeStringUnorderedMap>;
                // increment size
                let p = HashTableStringUnorderedMap::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeStringUnorderedMap>::with_node(nd), inserted)
    }
}

impl<T: Copy, U: Copy>
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<
            *mut T,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
            HashPtr<*mut T>,
            equal_to<*mut T>,
        >,
        __unordered_map_equal<
            *mut T,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
            equal_to<*mut T>,
            HashPtr<*mut T>,
        >,
        allocator<pair<*mut T, unique_ptr<U, default_delete<U>>>>,
        tuple_1<*const *mut T>,
        tuple_0,
        __hash_table<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                HashPtr<*mut T>,
                equal_to<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                equal_to<*mut T>,
                HashPtr<*mut T>,
            >,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn call_ptr_ptr_2(
        this: *const Self,
        __key: *const *mut T,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const *mut T>,
        __args2_3: *mut tuple_0,
    ) -> pair<
        __hash_iterator<
            *mut __hash_node<
                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
            >,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __hash_node<
                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        let hash = (*__hash_table::<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                HashPtr<*mut T>,
                equal_to<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                equal_to<*mut T>,
                HashPtr<*mut T>,
            >,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >::hash_function_mut((*this).this_))
        .call_x(*__key);
        let mut bc = __hash_table::<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                HashPtr<*mut T>,
                equal_to<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                equal_to<*mut T>,
                HashPtr<*mut T>,
            >,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<
            __hash_node_base<
                *mut __hash_node<
                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::<
                    __bucket_list_deallocator<
                        allocator<
                            *mut __hash_node_base<
                                *mut __hash_node<
                                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                >,
                            >,
                        >,
                    >,
                    *mut __hash_node_base<
                        *mut __hash_node<
                            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                        >,
                    >,
                >::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<
                            *mut __hash_node<
                                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            >,
                        >::__hash(nd)
                            == hash
                            || __constrain_hash_2(
                                __hash_node_base::<
                                    *mut __hash_node<
                                        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                    >,
                                >::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<
                            *mut __hash_node<
                                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            >,
                        >::__hash(nd)
                            == hash
                            && (*__hash_table::<
                                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                __unordered_map_hasher<
                                    *mut T,
                                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                    HashPtr<*mut T>,
                                    equal_to<*mut T>,
                                >,
                                __unordered_map_equal<
                                    *mut T,
                                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                    equal_to<*mut T>,
                                    HashPtr<*mut T>,
                                >,
                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            >::key_eq_mut((*this).this_))
                            .call_y(
                                *__hash_node::<
                                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                >::__get_value(__hash_node_base::<
                                    *mut __hash_node<
                                        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                    >,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<
                            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                        >,
                        __hash_node_destructor<
                            allocator<
                                __hash_node<
                                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                >,
                            >,
                        >,
                    >,
                    h = __hash_table::<
                        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                        __unordered_map_hasher<
                            *mut T,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            HashPtr<*mut T>,
                            equal_to<*mut T>,
                        >,
                        __unordered_map_equal<
                            *mut T,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            equal_to<*mut T>,
                            HashPtr<*mut T>,
                        >,
                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                    >::__construct_node_hash_2::<tuple_1<*const *mut T>, ()>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_2,
                        __args2_3
                    )
                );
                if (*__hash_table::<
                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                    __unordered_map_hasher<
                        *mut T,
                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                        HashPtr<*mut T>,
                        equal_to<*mut T>,
                    >,
                    __unordered_map_equal<
                        *mut T,
                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                        equal_to<*mut T>,
                        HashPtr<*mut T>,
                    >,
                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                >::size_mut((*this).this_))
                .wrapping_add(1) as f32
                    > bc as f32
                        * *__hash_table::<
                            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                            __unordered_map_hasher<
                                *mut T,
                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                HashPtr<*mut T>,
                                equal_to<*mut T>,
                            >,
                            __unordered_map_equal<
                                *mut T,
                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                equal_to<*mut T>,
                                HashPtr<*mut T>,
                            >,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                        >::max_load_factor_mut((*this).this_)
                {
                    __hash_table::<
                        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                        __unordered_map_hasher<
                            *mut T,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            HashPtr<*mut T>,
                            equal_to<*mut T>,
                        >,
                        __unordered_map_equal<
                            *mut T,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            equal_to<*mut T>,
                            HashPtr<*mut T>,
                        >,
                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                    >::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::<
                                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                    __unordered_map_hasher<
                                        *mut T,
                                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                        HashPtr<*mut T>,
                                        equal_to<*mut T>,
                                    >,
                                    __unordered_map_equal<
                                        *mut T,
                                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                        equal_to<*mut T>,
                                        HashPtr<*mut T>,
                                    >,
                                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                >::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                    / *__hash_table::<
                                        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                        __unordered_map_hasher<
                                            *mut T,
                                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                            HashPtr<*mut T>,
                                            equal_to<*mut T>,
                                        >,
                                        __unordered_map_equal<
                                            *mut T,
                                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                            equal_to<*mut T>,
                                            HashPtr<*mut T>,
                                        >,
                                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                    >::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::<
                        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                        __unordered_map_hasher<
                            *mut T,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            HashPtr<*mut T>,
                            equal_to<*mut T>,
                        >,
                        __unordered_map_equal<
                            *mut T,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            equal_to<*mut T>,
                            HashPtr<*mut T>,
                        >,
                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                    >::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::<
                    __bucket_list_deallocator<
                        allocator<
                            *mut __hash_node_base<
                                *mut __hash_node<
                                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                >,
                            >,
                        >,
                    >,
                    *mut __hash_node_base<
                        *mut __hash_node<
                            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                        >,
                    >,
                >::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<
                        *mut __hash_node<
                            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                        >,
                    >::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(<unique_ptr_2<
                        __hash_node<
                            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                        >,
                        __hash_node_destructor<
                            allocator<
                                __hash_node<
                                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                >,
                            >,
                        >,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<
                                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            >,
                        >))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<
                        *mut __hash_node<
                            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                        >,
                    >::__ptr(<unique_ptr_2<
                        __hash_node<
                            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                        >,
                        __hash_node_destructor<
                            allocator<
                                __hash_node<
                                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                >,
                            >,
                        >,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<
                                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            >,
                        >);
                    // fix up __bucket_list_
                    *UniquePtrArray::<
                        __bucket_list_deallocator<
                            allocator<
                                *mut __hash_node_base<
                                    *mut __hash_node<
                                        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                    >,
                                >,
                            >,
                        >,
                        *mut __hash_node_base<
                            *mut __hash_node<
                                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            >,
                        >,
                    >::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<
                        __hash_node<
                            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                        >,
                        __hash_node_destructor<
                            allocator<
                                __hash_node<
                                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                >,
                            >,
                        >,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<
                                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            >,
                        >))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::<
                            __bucket_list_deallocator<
                                allocator<
                                    *mut __hash_node_base<
                                        *mut __hash_node<
                                            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                        >,
                                    >,
                                >,
                            >,
                            *mut __hash_node_base<
                                *mut __hash_node<
                                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                >,
                            >,
                        >::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<
                                    *mut __hash_node<
                                        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                    >,
                                >::__hash(
                                    (*(<unique_ptr_2<
                                        __hash_node<
                                            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                        >,
                                        __hash_node_destructor<
                                            allocator<
                                                __hash_node<
                                                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                                >,
                                            >,
                                        >,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<
                                                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                            >,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<
                            *mut __hash_node<
                                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            >,
                        >::__ptr(<unique_ptr_2<
                            __hash_node<
                                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            >,
                            __hash_node_destructor<
                                allocator<
                                    __hash_node<
                                        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                    >,
                                >,
                            >,
                        >>::get(&raw const h)
                            as *mut __hash_node_base<
                                *mut __hash_node<
                                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                >,
                            >);
                    }
                } else {
                    (*(<unique_ptr_2<
                        __hash_node<
                            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                        >,
                        __hash_node_destructor<
                            allocator<
                                __hash_node<
                                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                >,
                            >,
                        >,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<
                                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            >,
                        >))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        __hash_node<
                            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                        >,
                        __hash_node_destructor<
                            allocator<
                                __hash_node<
                                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                >,
                            >,
                        >,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<
                                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            >,
                        >;
                }
                nd = <unique_ptr_2<
                    __hash_node<
                        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                    >,
                    __hash_node_destructor<
                        allocator<
                            __hash_node<
                                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            >,
                        >,
                    >,
                >>::release(&raw mut h)
                    as *mut __hash_node_base<
                        *mut __hash_node<
                            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                        >,
                    >;
                // increment size
                let p = __hash_table::<
                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                    __unordered_map_hasher<
                        *mut T,
                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                        HashPtr<*mut T>,
                        equal_to<*mut T>,
                    >,
                    __unordered_map_equal<
                        *mut T,
                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                        equal_to<*mut T>,
                        HashPtr<*mut T>,
                    >,
                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                >::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(
            __hash_iterator::<
                *mut __hash_node<
                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                >,
            >::with_node(nd),
            inserted,
        )
    }
}

impl<T: Copy, _Args1: Copy>
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<String16, T>,
        __unordered_map_hasher<String16, pair<String16, T>, HashString16, equal_to<String16>>,
        __unordered_map_equal<String16, pair<String16, T>, equal_to<String16>, HashString16>,
        allocator<pair<String16, T>>,
        _Args1,
        tuple_0,
        __hash_table<
            __hash_value_type<String16, T>,
            __unordered_map_hasher<String16, pair<String16, T>, HashString16, equal_to<String16>>,
            __unordered_map_equal<String16, pair<String16, T>, equal_to<String16>, HashString16>,
            pair<String16, T>,
        >,
    >
{
    #[inline]
    pub unsafe fn call<U: Copy>(
        this: *const Self,
        __key: *const String16,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut _Args1,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<String16, T>, pair<String16, T>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<String16, T>, pair<String16, T>>>>,
        >: rt::Destroy,
        *mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<String16, T>, pair<String16, T>>>,
                piecewise_construct_t,
                _Args1,
                tuple_0,
                U,
            >,
    {
        let hash = (*__hash_table::<
            __hash_value_type<String16, T>,
            __unordered_map_hasher<String16, pair<String16, T>, HashString16, equal_to<String16>>,
            __unordered_map_equal<String16, pair<String16, T>, equal_to<String16>, HashString16>,
            pair<String16, T>,
        >::hash_function_mut((*this).this_))
        .call_x(__key);
        let mut bc = __hash_table::<
            __hash_value_type<String16, T>,
            __unordered_map_hasher<String16, pair<String16, T>, HashString16, equal_to<String16>>,
            __unordered_map_equal<String16, pair<String16, T>, equal_to<String16>, HashString16>,
            pair<String16, T>,
        >::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<
            __hash_node_base<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>,
        >();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::<
                    __bucket_list_deallocator<
                        allocator<
                            *mut __hash_node_base<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>,
                        >,
                    >,
                    *mut __hash_node_base<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>,
                >::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null() && (__hash_node_base::<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>::__hash(nd) == hash || __constrain_hash_2(__hash_node_base::<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>::__hash(nd), bc) == chash) {
                        if __hash_node_base::<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>::__hash(nd) == hash && (*__hash_table::<__hash_value_type<String16, T>, __unordered_map_hasher<String16, pair<String16, T>, HashString16, equal_to<String16>>, __unordered_map_equal<String16, pair<String16, T>, equal_to<String16>, HashString16>, pair<String16, T>>::key_eq_mut((*this).this_)).call_y_pair_2(__hash_node::<__hash_value_type<String16, T>, pair<String16, T>>::__get_value(__hash_node_base::<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>::__upcast(nd)), __key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<String16, T>, pair<String16, T>>,
                        __hash_node_destructor<
                            allocator<__hash_node<__hash_value_type<String16, T>, pair<String16, T>>>,
                        >,
                    >,
                    h = __hash_table::<
                        __hash_value_type<String16, T>,
                        __unordered_map_hasher<String16, pair<String16, T>, HashString16, equal_to<String16>>,
                        __unordered_map_equal<String16, pair<String16, T>, equal_to<String16>, HashString16>,
                        pair<String16, T>,
                    >::__construct_node_hash_2::<_Args1, U>(
                        (*this).this_, hash, __args2, __args2_2, __args2_3
                    )
                );
                if (*__hash_table::<
                    __hash_value_type<String16, T>,
                    __unordered_map_hasher<String16, pair<String16, T>, HashString16, equal_to<String16>>,
                    __unordered_map_equal<String16, pair<String16, T>, equal_to<String16>, HashString16>,
                    pair<String16, T>,
                >::size_mut((*this).this_))
                .wrapping_add(1) as f32
                    > bc as f32
                        * *__hash_table::<
                            __hash_value_type<String16, T>,
                            __unordered_map_hasher<String16, pair<String16, T>, HashString16, equal_to<String16>>,
                            __unordered_map_equal<String16, pair<String16, T>, equal_to<String16>, HashString16>,
                            pair<String16, T>,
                        >::max_load_factor_mut((*this).this_)
                {
                    __hash_table::<
                        __hash_value_type<String16, T>,
                        __unordered_map_hasher<String16, pair<String16, T>, HashString16, equal_to<String16>>,
                        __unordered_map_equal<String16, pair<String16, T>, equal_to<String16>, HashString16>,
                        pair<String16, T>,
                    >::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::<
                                    __hash_value_type<String16, T>,
                                    __unordered_map_hasher<
                                        String16,
                                        pair<String16, T>,
                                        HashString16,
                                        equal_to<String16>,
                                    >,
                                    __unordered_map_equal<
                                        String16,
                                        pair<String16, T>,
                                        equal_to<String16>,
                                        HashString16,
                                    >,
                                    pair<String16, T>,
                                >::size_mut((*this).this_))
                                .wrapping_add(1) as f32
                                    / *__hash_table::<
                                        __hash_value_type<String16, T>,
                                        __unordered_map_hasher<
                                            String16,
                                            pair<String16, T>,
                                            HashString16,
                                            equal_to<String16>,
                                        >,
                                        __unordered_map_equal<
                                            String16,
                                            pair<String16, T>,
                                            equal_to<String16>,
                                            HashString16,
                                        >,
                                        pair<String16, T>,
                                    >::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::<
                        __hash_value_type<String16, T>,
                        __unordered_map_hasher<String16, pair<String16, T>, HashString16, equal_to<String16>>,
                        __unordered_map_equal<String16, pair<String16, T>, equal_to<String16>, HashString16>,
                        pair<String16, T>,
                    >::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::<
                    __bucket_list_deallocator<
                        allocator<
                            *mut __hash_node_base<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>,
                        >,
                    >,
                    *mut __hash_node_base<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>,
                >::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(<unique_ptr_2<
                        __hash_node<__hash_value_type<String16, T>, pair<String16, T>>,
                        __hash_node_destructor<
                            allocator<__hash_node<__hash_value_type<String16, T>, pair<String16, T>>>,
                        >,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>,
                        >))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<
                        *mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>,
                    >::__ptr(<unique_ptr_2<
                        __hash_node<__hash_value_type<String16, T>, pair<String16, T>>,
                        __hash_node_destructor<
                            allocator<__hash_node<__hash_value_type<String16, T>, pair<String16, T>>>,
                        >,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>);
                    // fix up __bucket_list_
                    *UniquePtrArray::<
                        __bucket_list_deallocator<
                            allocator<
                                *mut __hash_node_base<
                                    *mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>,
                                >,
                            >,
                        >,
                        *mut __hash_node_base<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>,
                    >::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<
                        __hash_node<__hash_value_type<String16, T>, pair<String16, T>>,
                        __hash_node_destructor<
                            allocator<__hash_node<__hash_value_type<String16, T>, pair<String16, T>>>,
                        >,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::<__bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>>>, *mut __hash_node_base<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>>::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>::__hash((*(<unique_ptr_2<__hash_node<__hash_value_type<String16, T>, pair<String16, T>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<String16, T>, pair<String16, T>>>>>>::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>)).__next), bc)) = __hash_node_base::<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>::__ptr(<unique_ptr_2<__hash_node<__hash_value_type<String16, T>, pair<String16, T>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<String16, T>, pair<String16, T>>>>>>::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>);
                    }
                } else {
                    (*(<unique_ptr_2<
                        __hash_node<__hash_value_type<String16, T>, pair<String16, T>>,
                        __hash_node_destructor<
                            allocator<__hash_node<__hash_value_type<String16, T>, pair<String16, T>>>,
                        >,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>,
                        >))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        __hash_node<__hash_value_type<String16, T>, pair<String16, T>>,
                        __hash_node_destructor<
                            allocator<__hash_node<__hash_value_type<String16, T>, pair<String16, T>>>,
                        >,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>;
                }
                nd = <unique_ptr_2<
                    __hash_node<__hash_value_type<String16, T>, pair<String16, T>>,
                    __hash_node_destructor<allocator<__hash_node<__hash_value_type<String16, T>, pair<String16, T>>>>,
                >>::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>;
                // increment size
                let p = __hash_table::<
                    __hash_value_type<String16, T>,
                    __unordered_map_hasher<String16, pair<String16, T>, HashString16, equal_to<String16>>,
                    __unordered_map_equal<String16, pair<String16, T>, equal_to<String16>, HashString16>,
                    pair<String16, T>,
                >::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(
            __hash_iterator::<*mut __hash_node<__hash_value_type<String16, T>, pair<String16, T>>>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableContext {
    pub unsafe fn __construct_node_usize_ref(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut usize>,
        __args_3: *mut tuple_2<*mut *mut v8_isolate::Isolate, *mut Local<Context>>,
    ) -> unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>>>::with_p_move(
            allocator_traits::<allocator<HashNodeContext>>::allocate::<HashNodeContext>(na, 1),
            __hash_node_destructor::<allocator<HashNodeContext>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_usize(
            <unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>>>::deref(&raw const h),
            /* hash = */ 0,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        (*<unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>>>::arrow(&raw const h))
            .__hash = (*Self::hash_function_mut(this)).call_usize(HashNodeContext::__get_value(<unique_ptr_2<
            HashNodeContext,
            __hash_node_destructor<allocator<HashNodeContext>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_usize_ref(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut usize>,
        __args_3: *mut tuple_2<*mut *mut v8_isolate::Isolate, *mut Local<Context>>,
    ) -> unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>>>::with_p_move(
            allocator_traits::<allocator<HashNodeContext>>::allocate::<HashNodeContext>(na, 1),
            __hash_node_destructor::<allocator<HashNodeContext>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_usize_hash_value_type(
            <unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>>>::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>>>::get_deleter(
            &raw mut h,
        ))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

rt::forward!(HashTableValue as ConstructNodePiecewiseConstructT<*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0, i32, Global<v8_value::Value>, tuple_1<*const i32>, tuple_0, ()>: __construct_node(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const i32>, __args_3: *mut tuple_0) -> unique_ptr_2<HashNodeValue, __hash_node_destructor<allocator<HashNodeValue>>> = Self::__construct_node_tuple_tuple::<tuple_1<*const i32>, ()>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    ConstructNodeHashPiecewiseConstructT<T, tuple_0, U, vector<V, allocator<V>>, X>
    for __hash_table<
        __hash_value_type<U, vector<V, allocator<V>>>,
        __unordered_map_hasher<U, pair<U, vector<V, allocator<V>>>, W, equal_to<U>>,
        __unordered_map_equal<U, pair<U, vector<V, allocator<V>>>, equal_to<U>, W>,
        pair<U, vector<V, allocator<V>>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<U, vector<V, allocator<V>>>, pair<U, vector<V, allocator<V>>>>,
        __hash_node_destructor<
            allocator<__hash_node<__hash_value_type<U, vector<V, allocator<V>>>, pair<U, vector<V, allocator<V>>>>>,
        >,
    >: rt::Destroy,
    *mut __hash_node<__hash_value_type<U, vector<V, allocator<V>>>, pair<U, vector<V, allocator<V>>>>:
        ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<U, vector<V, allocator<V>>>, pair<U, vector<V, allocator<V>>>>>,
                piecewise_construct_t,
                T,
                tuple_0,
                X,
            >,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<U, vector<V, allocator<V>>>, pair<U, vector<V, allocator<V>>>>,
        __hash_node_destructor<
            allocator<__hash_node<__hash_value_type<U, vector<V, allocator<V>>>, pair<U, vector<V, allocator<V>>>>>,
        >,
    > {
        __hash_table::<
            __hash_value_type<U, vector<V, allocator<V>>>,
            __unordered_map_hasher<U, pair<U, vector<V, allocator<V>>>, W, equal_to<U>>,
            __unordered_map_equal<U, pair<U, vector<V, allocator<V>>>, equal_to<U>, W>,
            pair<U, vector<V, allocator<V>>>,
        >::__construct_node_hash_2::<T, X>(this, __hash, __args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    ConstructNodeHashPiecewiseConstructT<tuple_1<*const T>, tuple_0, T, unique_ptr<U, default_delete<U>>, ()>
    for __hash_table<
        __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<T, pair<T, unique_ptr<U, default_delete<U>>>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, unique_ptr<U, default_delete<U>>>, equal_to<T>, V>,
        pair<T, unique_ptr<U, default_delete<U>>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, unique_ptr<U, default_delete<U>>>, pair<T, unique_ptr<U, default_delete<U>>>>,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >,
    >: rt::Destroy,
    *mut __hash_node<__hash_value_type<T, unique_ptr<U, default_delete<U>>>, pair<T, unique_ptr<U, default_delete<U>>>>:
        ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<
                    __hash_node<
                        __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
                        pair<T, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
                piecewise_construct_t,
                tuple_1<*const T>,
                tuple_0,
                (),
            >,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const T>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, unique_ptr<U, default_delete<U>>>, pair<T, unique_ptr<U, default_delete<U>>>>,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >,
    > {
        __hash_table::<
            __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<T, pair<T, unique_ptr<U, default_delete<U>>>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, unique_ptr<U, default_delete<U>>>, equal_to<T>, V>,
            pair<T, unique_ptr<U, default_delete<U>>>,
        >::__construct_node_hash_2::<tuple_1<*const T>, ()>(this, __hash, __args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy, V: Copy> ConstructNodeHashPiecewiseConstructT<tuple_1<*const T>, tuple_0, T, shared_ptr<U>, ()>
    for __hash_table<
        __hash_value_type<T, shared_ptr<U>>,
        __unordered_map_hasher<T, pair<T, shared_ptr<U>>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, shared_ptr<U>>, equal_to<T>, V>,
        pair<T, shared_ptr<U>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, shared_ptr<U>>, pair<T, shared_ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, shared_ptr<U>>, pair<T, shared_ptr<U>>>>>,
    >: rt::Destroy,
    *mut __hash_node<__hash_value_type<T, shared_ptr<U>>, pair<T, shared_ptr<U>>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<T, shared_ptr<U>>, pair<T, shared_ptr<U>>>>,
            piecewise_construct_t,
            tuple_1<*const T>,
            tuple_0,
            (),
        >,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const T>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, shared_ptr<U>>, pair<T, shared_ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, shared_ptr<U>>, pair<T, shared_ptr<U>>>>>,
    > {
        __hash_table::<
            __hash_value_type<T, shared_ptr<U>>,
            __unordered_map_hasher<T, pair<T, shared_ptr<U>>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, shared_ptr<U>>, equal_to<T>, V>,
            pair<T, shared_ptr<U>>,
        >::__construct_node_hash_2::<tuple_1<*const T>, ()>(this, __hash, __args, __args_2, __args_3)
    }
}

rt::forward!(HashTableValue as ConstructNodeHashPiecewiseConstructT<tuple_1<*const i32>, tuple_0, i32, Global<v8_value::Value>, ()>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const i32>, __args_3: *mut tuple_0) -> unique_ptr_2<HashNodeValue, __hash_node_destructor<allocator<HashNodeValue>>> = Self::__construct_node_hash_2::<tuple_1<*const i32>, ()>);

impl<T: Copy, U: Copy> ConstructNodeHashPiecewiseConstructT<T, tuple_0, i32, String16, U> for HashTableString16
where
    pair<i32, String16>: NewPiecewiseConstructT<T, U>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeString16, __hash_node_destructor<allocator<HashNodeString16>>> {
        HashTableString16::__construct_node_hash_2::<T, U>(this, __hash, __args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy> ConstructNodeHashPiecewiseConstructT<T, tuple_0, string, i32, U> for HashTableI32String
where
    string: NewWithZone<U, (), false, (), (), false>,
    *mut T: Get<U>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>> {
        HashTableI32String::__construct_node_hash_2::<T, U>(this, __hash, __args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ConstructNodeHashPiecewiseConstructT<T, tuple_0, U, *mut V, X>
    for __hash_table<
        __hash_value_type<U, *mut V>,
        __unordered_map_hasher<U, pair<U, *mut V>, W, equal_to<U>>,
        __unordered_map_equal<U, pair<U, *mut V>, equal_to<U>, W>,
        pair<U, *mut V>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<U, *mut V>, pair<U, *mut V>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<U, *mut V>, pair<U, *mut V>>>>,
    >: rt::Destroy,
    *mut __hash_node<__hash_value_type<U, *mut V>, pair<U, *mut V>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<U, *mut V>, pair<U, *mut V>>>,
            piecewise_construct_t,
            T,
            tuple_0,
            X,
        >,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<U, *mut V>, pair<U, *mut V>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<U, *mut V>, pair<U, *mut V>>>>,
    > {
        __hash_table::<
            __hash_value_type<U, *mut V>,
            __unordered_map_hasher<U, pair<U, *mut V>, W, equal_to<U>>,
            __unordered_map_equal<U, pair<U, *mut V>, equal_to<U>, W>,
            pair<U, *mut V>,
        >::__construct_node_hash_2::<T, X>(this, __hash, __args, __args_2, __args_3)
    }
}

rt::forward!(HashTableInstanceType as ConstructNodeHashPiecewiseConstructT<tuple_1_2<*mut string>, tuple_0, string, InstanceType, ()>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *const piecewise_construct_t, __args_2: *mut tuple_1_2<*mut string>, __args_3: *mut tuple_0) -> unique_ptr_2<HashNodeInstanceType, __hash_node_destructor<allocator<HashNodeInstanceType>>> = Self::__construct_node_hash_2::<tuple_1_2<*mut string>, ()>);

impl<T: Copy, U: Copy> ConstructNodeHashPiecewiseConstructT<T, tuple_0, u32, FunctionTypeFeedback, U>
    for HashTableFunctionTypeFeedback
where
    pair<u32, FunctionTypeFeedback>: NewPiecewiseConstructT<T, U>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeFunctionTypeFeedback, __hash_node_destructor<allocator<HashNodeFunctionTypeFeedback>>>
    {
        HashTableFunctionTypeFeedback::__construct_node_hash_2::<T, U>(this, __hash, __args, __args_2, __args_3)
    }
}

rt::forward!(__hash_table<HashValueTypeI8, UnorderedMapHasherI8Array, UnorderedMapEqualI8Array, PairUsizeConstI8> as ConstructNodeHashPiecewiseConstructT<tuple_1<*const usize>, tuple_0, usize, UniquePtrArray_2<[i8; 0], *mut i8>, ()>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const usize>, __args_3: *mut tuple_0) -> UniquePtrUsizeHashValueTypeI8 = Self::__construct_node_hash_2::<tuple_1<*const usize>, ()>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ConstructNodeHashPiecewiseConstructT<T, tuple_0, U, weak_ptr<V>, X>
    for __hash_table<
        __hash_value_type<U, weak_ptr<V>>,
        __unordered_map_hasher<U, pair<U, weak_ptr<V>>, W, equal_to<U>>,
        __unordered_map_equal<U, pair<U, weak_ptr<V>>, equal_to<U>, W>,
        pair<U, weak_ptr<V>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<U, weak_ptr<V>>, pair<U, weak_ptr<V>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<U, weak_ptr<V>>, pair<U, weak_ptr<V>>>>>,
    >: rt::Destroy,
    pair<U, weak_ptr<V>>: NewPiecewiseConstructT<T, X>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<U, weak_ptr<V>>, pair<U, weak_ptr<V>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<U, weak_ptr<V>>, pair<U, weak_ptr<V>>>>>,
    > {
        __hash_table::<
            __hash_value_type<U, weak_ptr<V>>,
            __unordered_map_hasher<U, pair<U, weak_ptr<V>>, W, equal_to<U>>,
            __unordered_map_equal<U, pair<U, weak_ptr<V>>, equal_to<U>, W>,
            pair<U, weak_ptr<V>>,
        >::__construct_node_hash_2::<T, X>(this, __hash, __args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy> ConstructNodeHashPiecewiseConstructT<T, tuple_0, InstanceType, UnorderedMapI32String, U>
    for HashTableStringUnorderedMap
where
    pair<InstanceType, UnorderedMapI32String>: NewPiecewiseConstructT<T, U>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeStringUnorderedMap, __hash_node_destructor<allocator<HashNodeStringUnorderedMap>>> {
        HashTableStringUnorderedMap::__construct_node_hash_2::<T, U>(this, __hash, __args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy> ConstructNodeHashPiecewiseConstructT<T, tuple_0, *mut Isolate, PerIsolateDebugData, U>
    for HashTablePerIsolateDebugData
where
    pair<*mut Isolate, PerIsolateDebugData>: NewPiecewiseConstructT<T, U>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodePerIsolateDebugData, __hash_node_destructor<allocator<HashNodePerIsolateDebugData>>> {
        HashTablePerIsolateDebugData::__construct_node_hash_2::<T, U>(this, __hash, __args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy> ConstructNodeHashPiecewiseConstructT<T, tuple_0, *mut NativeModule, CodeToLogPerModule, U>
    for HashTableCodeToLogPerModule
where
    pair<*mut NativeModule, CodeToLogPerModule>: NewPiecewiseConstructT<T, U>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeCodeToLogPerModule, __hash_node_destructor<allocator<HashNodeCodeToLogPerModule>>> {
        HashTableCodeToLogPerModule::__construct_node_hash_2::<T, U>(this, __hash, __args, __args_2, __args_3)
    }
}

rt::forward!(HashTableI32UnorderedSet as ConstructNodeHashPiecewiseConstructT<tuple_1<*const String16>, tuple_0, String16, UnorderedSetI32EqualTo, ()>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const String16>, __args_3: *mut tuple_0) -> unique_ptr_2<HashNodeI32UnorderedSet, __hash_node_destructor<allocator<HashNodeI32UnorderedSet>>> = Self::__construct_node_hash_2::<tuple_1<*const String16>, ()>);

rt::forward!(HashTableContext as ConstructNodeHashPiecewiseConstructT<tuple_1_2<*mut usize>, tuple_2<*mut *mut v8_isolate::Isolate, *mut Local<Context>>, usize, Global<Context>, ()>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *const piecewise_construct_t, __args_2: *mut tuple_1_2<*mut usize>, __args_3: *mut tuple_2<*mut *mut v8_isolate::Isolate, *mut Local<Context>>) -> unique_ptr_2<HashNodeContext, __hash_node_destructor<allocator<HashNodeContext>>> = Self::__construct_node_hash_usize_ref);
