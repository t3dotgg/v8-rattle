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
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{
    HashNodeTestSuite, HashTableEmplaceUniqueClosureTestSuite, HashTableTestSuite, __constrain_hash_2,
    __hash_const_iterator, __hash_iterator, __hash_node, __hash_node_base, __hash_node_destructor, __hash_table,
};
use crate::lib::memory::{allocator, allocator_traits, unique_ptr_2};
use crate::lib::string::{HashBasicString, string};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{__try_key_extraction_string, pair};
use crate::test_::common::copies::lib::memory::__construct_at_i32;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSuite;
use rt::{Place as _, Ptr, Text as _};

impl HashNodeTestSuite {
    #[inline]
    pub unsafe fn construct_test_suite(
        &self,
        __hash: usize,
        __na: allocator<Self>,
        __args: Ptr<string>,
        __args_2: Ptr<Ptr<TestSuite>>,
    ) {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::construct_string_ptr_pair(__na, self.__get_value(), __args, __args_2);
    }
}

impl HashTableTestSuite {
    #[inline]
    pub unsafe fn __emplace_unique_test_suite(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<Ptr<TestSuite>>,
    ) -> pair<__hash_iterator<Ptr<HashNodeTestSuite>>, bool> {
        __try_key_extraction_string::<Ptr<string>, Ptr<Ptr<TestSuite>>, Ptr<TestSuite>>(
            HashTableEmplaceUniqueClosureTestSuite { this_: self.p(), _of: PhantomData },
            move |__args2: Ptr<string>,
                  __args2_2: Ptr<Ptr<TestSuite>>|
                  -> pair<__hash_iterator<Ptr<HashNodeTestSuite>>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeTestSuite, __hash_node_destructor<allocator<HashNodeTestSuite>>>, h = self.__construct_node_test_suite(__args2, __args2_2));
                let r = self.__node_insert_unique(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_test_suite(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<Ptr<TestSuite>>,
    ) -> unique_ptr_2<HashNodeTestSuite, __hash_node_destructor<allocator<HashNodeTestSuite>>> {
        let na = self.__node_alloc_mut();
        let mut h =
            <unique_ptr_2<HashNodeTestSuite, __hash_node_destructor<allocator<HashNodeTestSuite>>>>::with_ptr_move(
                allocator_traits::<allocator<HashNodeTestSuite>>::allocate(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32(h.deref(), /* hash = */ 0, *na, __args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        h.m().__hash = self.hash_function_mut().call(h.__get_value());
        core::mem::forget(_h);
        h
    }
}

impl __hash_table<string, HashBasicString, equal_to<string>> {
    pub unsafe fn __move_assign(&self, __u: Ptr<Self>, p2: false_type) {
        self.clear_2();
        self.__bucket_list.reset_with_ptr(__u.__bucket_list.release());
        *self.__bucket_list.get_deleter_mut().size_mut().m() = *__u.__bucket_list.get_deleter_mut().size_mut();
        *__u.__bucket_list.get_deleter_mut().size_mut().m() = 0;
        self.__move_assign_alloc(__u);
        *self.size_mut().m() = *__u.size_mut();
        self.hash_function_mut().assign_move(*__u.hash_function_mut());
        *self.max_load_factor_mut().m() = *__u.max_load_factor_mut();
        self.key_eq_mut().assign_move(*__u.key_eq_mut());
        self.m().__first_node.__next = __u.__first_node.__next;
        if *self.size_mut() > 0 {
            *self.__bucket_list.index(__constrain_hash_2(self.__first_node.__next.__hash(), self.bucket_count())).m() =
                self.__first_node.__ptr();
            __u.m().__first_node.__next = Ptr::null();
            *__u.size_mut().m() = 0;
        }
    }

    pub unsafe fn find_string_2(&self, __k: Ptr<string>) -> __hash_const_iterator<Ptr<__hash_node<string, string>>> {
        let bc = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash = self.hash_function().call(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq().call_string(nd.__upcast().__get_value(), __k) {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }
}
