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

use crate::lib::hash_table::{
    HashNodeProfileDataFromFileInternal, HashTableProfileDataFromFileInternal, __hash_node_base, __hash_node_destructor,
};
use crate::lib::memory::{allocator, allocator_traits, unique_ptr_2};
use crate::lib::string::string;
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::utility::piecewise_construct_t;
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
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_allocator_string_3::<ProfileDataFromFileInternal>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl HashTableProfileDataFromFileInternal {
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
        >>::with_p_move(
            allocator_traits::<allocator<HashNodeProfileDataFromFileInternal>>::allocate::<
                HashNodeProfileDataFromFileInternal,
            >(na, 1),
            __hash_node_destructor::<allocator<HashNodeProfileDataFromFileInternal>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32(
            <unique_ptr_2<
                HashNodeProfileDataFromFileInternal,
                __hash_node_destructor<allocator<HashNodeProfileDataFromFileInternal>>,
            >>::deref(&raw const h),
            /* hash = */ 0,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<
            HashNodeProfileDataFromFileInternal,
            __hash_node_destructor<allocator<HashNodeProfileDataFromFileInternal>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        (*<unique_ptr_2<
            HashNodeProfileDataFromFileInternal,
            __hash_node_destructor<allocator<HashNodeProfileDataFromFileInternal>>,
        >>::arrow(&raw const h))
        .__hash =
            (*Self::hash_function_mut(this)).call(HashNodeProfileDataFromFileInternal::__get_value(<unique_ptr_2<
                HashNodeProfileDataFromFileInternal,
                __hash_node_destructor<allocator<HashNodeProfileDataFromFileInternal>>,
            >>::arrow(
                &raw const h
            )));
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
        >>::with_p_move(
            allocator_traits::<allocator<HashNodeProfileDataFromFileInternal>>::allocate::<
                HashNodeProfileDataFromFileInternal,
            >(na, 1),
            __hash_node_destructor::<allocator<HashNodeProfileDataFromFileInternal>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize(
            <unique_ptr_2<
                HashNodeProfileDataFromFileInternal,
                __hash_node_destructor<allocator<HashNodeProfileDataFromFileInternal>>,
            >>::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*<unique_ptr_2<
            HashNodeProfileDataFromFileInternal,
            __hash_node_destructor<allocator<HashNodeProfileDataFromFileInternal>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}
