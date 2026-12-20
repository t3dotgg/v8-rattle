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
use crate::experimental::redline::copies::lib::memory::{__construct_at_i32, __construct_at_usize};
use crate::experimental::redline::core_::builder::BindingInfo;
use crate::experimental::redline::mutators::explore::Action;
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{
    HashNodeAction, HashNodeBindingInfo, HashTableAction, HashTableBindingInfo,
    HashTableEmplaceUniqueClosureStringTupleAction, HashTableEmplaceUniqueClosureStringView, __hash_iterator,
    __hash_node_base, __hash_node_destructor,
};
use crate::lib::memory::{
    __construct_at_i32_ptr_hash_value_type, __construct_at_usize_ptr, allocator, allocator_traits, unique_ptr_2,
};
use crate::lib::string::{HashBasicString, string};
use crate::lib::string_view::{HashStringView, string_view};
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::utility::{
    __try_key_extraction_piecewise_construct_t_tuple, __try_key_extraction_piecewise_construct_t_tuple_tuple, pair,
    piecewise_construct_t,
};

impl HashNodeAction {
    #[inline]
    pub unsafe fn construct_action(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const string>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::construct_allocator_string(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl HashTableAction {
    #[inline]
    pub unsafe fn __emplace_unique_string_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeAction>, bool> {
        __try_key_extraction_piecewise_construct_t_tuple_tuple::<string, Action, HashBasicString, ()>(
            HashTableEmplaceUniqueClosureStringTupleAction { this_: this, _of: PhantomData },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const string>,
                  __args2_3: *mut tuple_0|
                  -> pair<__hash_iterator<*mut HashNodeAction>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>>, h = Self::__construct_node_string(this, __args2, __args2_2, __args2_3));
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
    ) -> unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>>>::with_ptr_move(
            allocator_traits::allocate::<HashNodeAction>(na, 1),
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
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call(HashNodeAction::__get_value(unique_ptr_2::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_tuple_action(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>>>::with_ptr_move(
            allocator_traits::allocate::<HashNodeAction>(na, 1),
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

impl HashTableBindingInfo {
    #[inline]
    pub unsafe fn __emplace_unique_string_view(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut string_view>,
        __args_3: *mut tuple_1_2<*mut BindingInfo>,
    ) -> pair<__hash_iterator<*mut HashNodeBindingInfo>, bool> {
        __try_key_extraction_piecewise_construct_t_tuple::<
            string_view,
            tuple_1_2<*mut string_view>,
            tuple_1_2<*mut BindingInfo>,
            BindingInfo,
            HashStringView,
            equal_to<string_view>,
            allocator<pair<string_view, BindingInfo>>,
            Self,
            *const piecewise_construct_t,
            *mut tuple_1_2<*mut string_view>,
            *mut tuple_1_2<*mut BindingInfo>,
            (),
        >(
            HashTableEmplaceUniqueClosureStringView { this_: this, _of: PhantomData },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1_2<*mut string_view>,
                  __args2_3: *mut tuple_1_2<*mut BindingInfo>|
                  -> pair<__hash_iterator<*mut HashNodeBindingInfo>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>, h = Self::__construct_node_string_view(this, __args2, __args2_2, __args2_3));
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

    pub unsafe fn __construct_node_string_view(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut string_view>,
        __args_3: *mut tuple_1_2<*mut BindingInfo>,
    ) -> unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>>::with_ptr_move(
                allocator_traits::allocate::<HashNodeBindingInfo>(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_hash_value_type(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ 0,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call(HashNodeBindingInfo::__get_value(unique_ptr_2::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_binding_info(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1_2<*mut string_view>,
        __args_3: *mut tuple_1_2<*mut BindingInfo>,
    ) -> unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>>>::with_ptr_move(
                allocator_traits::allocate::<HashNodeBindingInfo>(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_ptr(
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
