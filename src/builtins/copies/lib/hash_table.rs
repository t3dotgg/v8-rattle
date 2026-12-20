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
    HashNodeBaseString_15, HashTableProfileDataFromFileInternal, __hash_node, __hash_node_destructor,
};
use crate::lib::memory::{
    AllocatorStringHashValueTypeHashNodeProfileDataFromFileInternal,
    UniquePtrStringHashValueTypeHashNodeProfileDataFromFileInternal, allocator_traits,
};
use crate::lib::string::basic_string;
use crate::lib::tuple::{tuple, tuple_5};
use crate::lib::utility::{PairStringBasicStringConstProfileDataFromFileInternal, piecewise_construct_t};
use crate::opaque::HashValueTypeProfileDataFromFileInternal;
use crate::src::builtins::copies::lib::memory::__construct_at_string;
use crate::src::builtins::profile_data_reader::ProfileDataFromFileInternal;

impl __hash_node<HashValueTypeProfileDataFromFileInternal, PairStringBasicStringConstProfileDataFromFileInternal> {
    #[inline]
    pub unsafe fn construct_profile_data_from_file_internal(
        this: *mut Self,
        __hash: usize,
        __na: AllocatorStringHashValueTypeHashNodeProfileDataFromFileInternal,
        __args: piecewise_construct_t,
        __args_4: tuple<*const basic_string<i8>>,
        __args_5: tuple_5,
    ) {
        *(this as *mut HashNodeBaseString_15) =
            HashNodeBaseString_15::with_next(std::ptr::null_mut::<HashNodeBaseString_15>());
        (*this).__hash = __hash;
        allocator_traits::<AllocatorStringHashValueTypeHashNodeProfileDataFromFileInternal>::construct_allocator_ref_tuple_pair_5::<basic_string<i8>, ProfileDataFromFileInternal, *const basic_string<i8>>(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl HashTableProfileDataFromFileInternal {
    pub unsafe fn __construct_node_hash_string_tuple(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut tuple<*const basic_string<i8>>,
        __args_4: *mut tuple_5,
    ) -> UniquePtrStringHashValueTypeHashNodeProfileDataFromFileInternal {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrStringHashValueTypeHashNodeProfileDataFromFileInternal::with_p_move(
            allocator_traits::<AllocatorStringHashValueTypeHashNodeProfileDataFromFileInternal>::allocate::<
                __hash_node<
                    HashValueTypeProfileDataFromFileInternal,
                    PairStringBasicStringConstProfileDataFromFileInternal,
                >,
            >(na, 1),
            __hash_node_destructor::<AllocatorStringHashValueTypeHashNodeProfileDataFromFileInternal>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_string(
            UniquePtrStringHashValueTypeHashNodeProfileDataFromFileInternal::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_3,
            *__args_4,
        );
        (*UniquePtrStringHashValueTypeHashNodeProfileDataFromFileInternal::get_deleter(&raw mut h))
            .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}
