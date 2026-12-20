// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/back_insert_iterator.h

use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__vector::vector::{
    vector_Matcher_BasicBlock_ptr_ref, vector_Matcher_Node_ptr_ref, vector_Matcher_i32_ref, vector_Matcher_string_ref,
    vector_Matcher_u32_ref, vector_Matcher_u8_ref,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::schedule::BasicBlock;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_i32_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{Matcher, Matcher_string_ref};

impl back_insert_iterator<vector_Matcher_i32_ref> {
    #[inline]
    pub unsafe fn op_assign_Matcher_i32_ref_ref(this: *mut Self, __value: *mut Matcher_i32_ref) -> *mut Self {
        vector_Matcher_i32_ref::push_back_Matcher_i32_ref_ref((*this).container, __value);
        this
    }
}

impl back_insert_iterator<vector_Matcher_string_ref> {
    #[inline]
    pub unsafe fn op_assign_Matcher_string_ref_ref(this: *mut Self, __value: *mut Matcher_string_ref) -> *mut Self {
        vector_Matcher_string_ref::push_back_Matcher_string_ref_ref((*this).container, __value);
        this
    }
}

impl back_insert_iterator<vector_Matcher_u8_ref> {
    #[inline]
    pub unsafe fn op_assign_Matcher_u8_ref_ref(this: *mut Self, __value: *mut Matcher<*const u8, u8>) -> *mut Self {
        vector_Matcher_u8_ref::push_back_Matcher_u8_ref_ref((*this).container, __value);
        this
    }
}

impl back_insert_iterator<vector_Matcher_u32_ref> {
    #[inline]
    pub unsafe fn op_assign_Matcher_u32_ref_ref(this: *mut Self, __value: *mut Matcher<*const u32, u32>) -> *mut Self {
        vector_Matcher_u32_ref::push_back_Matcher_u32_ref_ref((*this).container, __value);
        this
    }
}

impl back_insert_iterator<vector_Matcher_BasicBlock_ptr_ref> {
    #[inline]
    pub unsafe fn op_assign_Matcher_BasicBlock_ptr_ref_ref(
        this: *mut Self,
        __value: *mut Matcher<*const *mut BasicBlock, *mut BasicBlock>,
    ) -> *mut Self {
        vector_Matcher_BasicBlock_ptr_ref::push_back_Matcher_BasicBlock_ptr_ref_ref((*this).container, __value);
        this
    }
}

impl back_insert_iterator<vector_Matcher_Node_ptr_ref> {
    #[inline]
    pub unsafe fn op_assign_Matcher_Node_ptr_ref_ref(
        this: *mut Self,
        __value: *mut Matcher<*const *mut Node, *mut Node>,
    ) -> *mut Self {
        vector_Matcher_Node_ptr_ref::push_back_Matcher_Node_ptr_ref_ref((*this).container, __value);
        this
    }
}
