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

use std::marker::PhantomData;
use std::ptr;
use crate::lib::hash_table::{
    HashNodeProfileDataFromFileInternal, HashTableEmplaceUniqueClosureStringTupleProfileDataFromFileInternal,
    HashTableProfileDataFromFileInternal, __hash_iterator, __hash_node_base, __hash_node_destructor,
};
use crate::lib::memory::{allocator, allocator_traits, unique_ptr_2};
use crate::lib::string::{HashBasicString, string};
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::utility::{__try_key_extraction_piecewise_construct_t_tuple_tuple, pair, piecewise_construct_t};
use crate::src::builtins::copies::lib::memory::{__construct_at_i32, __construct_at_usize};
use crate::src::builtins::profile_data_reader::ProfileDataFromFileInternal;

impl HashNodeProfileDataFromFileInternal {
    #[inline]
    pub unsafe fn construct_profile_data_from_file_internal(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const string>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::construct_allocator_string_3(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl HashTableProfileDataFromFileInternal {
    #[inline]
    pub unsafe fn __emplace_unique_string_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeProfileDataFromFileInternal>, bool> {
        __try_key_extraction_piecewise_construct_t_tuple_tuple::<string, ProfileDataFromFileInternal, HashBasicString, ()>(
            HashTableEmplaceUniqueClosureStringTupleProfileDataFromFileInternal { this_: this, _of: PhantomData },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const string>,
                  __args2_3: *mut tuple_0|
                  -> pair<__hash_iterator<*mut HashNodeProfileDataFromFileInternal>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeProfileDataFromFileInternal, __hash_node_destructor<allocator<HashNodeProfileDataFromFileInternal>>>, h = Self::__construct_node_string(this, __args2, __args2_2, __args2_3));
                let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_string(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        HashNodeProfileDataFromFileInternal,
        __hash_node_destructor<allocator<HashNodeProfileDataFromFileInternal>>,
    > {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeProfileDataFromFileInternal,
            __hash_node_destructor<allocator<HashNodeProfileDataFromFileInternal>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<HashNodeProfileDataFromFileInternal>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32(unique_ptr_2::deref(&raw const h), /* hash = */ 0, *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash = (*Self::hash_function_mut(this))
            .call(HashNodeProfileDataFromFileInternal::__get_value(unique_ptr_2::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_tuple_profile_data_from_file_internal(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        HashNodeProfileDataFromFileInternal,
        __hash_node_destructor<allocator<HashNodeProfileDataFromFileInternal>>,
    > {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            HashNodeProfileDataFromFileInternal,
            __hash_node_destructor<allocator<HashNodeProfileDataFromFileInternal>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<HashNodeProfileDataFromFileInternal>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}
