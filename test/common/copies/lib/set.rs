// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/set

use crate::lib::memory::allocator;
use crate::lib::set::{SetExpectation, SetUntypedFunctionMockerBase};
use crate::lib::tree::{TreeUntypedFunctionMockerBase, __tree, __tree_iterator, __tree_node};
use crate::lib::utility::{PairExpectationTreeConstIterator, PairUntypedFunctionMockerBaseTreeConstIterator};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    Expectation, ExpectationLess, UntypedFunctionMockerBase,
};

impl SetExpectation {
    #[inline]
    pub unsafe fn insert_copy_expectation(
        this: *mut Self,
        __v: *const Expectation,
    ) -> PairExpectationTreeConstIterator {
        PairExpectationTreeConstIterator::from_pair::<
            __tree_iterator<Expectation, *mut __tree_node<Expectation, Expectation>>,
        >(__tree::<Expectation, ExpectationLess, allocator<Expectation>>::__emplace_unique_expectation(
            &raw mut (*this).__tree,
            __v,
        ))
    }
}

impl SetUntypedFunctionMockerBase {
    #[inline]
    pub unsafe fn insert_copy_untyped_function_mocker_base(
        this: *mut Self,
        __v: *const *mut UntypedFunctionMockerBase,
    ) -> PairUntypedFunctionMockerBaseTreeConstIterator {
        PairUntypedFunctionMockerBaseTreeConstIterator::from_pair::<
            __tree_iterator<
                *mut UntypedFunctionMockerBase,
                *mut __tree_node<*mut UntypedFunctionMockerBase, *mut UntypedFunctionMockerBase>,
            >,
        >(TreeUntypedFunctionMockerBase::__emplace_unique_untyped_function_mocker_base(
            &raw mut (*this).__tree,
            __v,
        ))
    }
}
