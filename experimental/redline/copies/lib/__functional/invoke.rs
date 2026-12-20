// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/invoke.h

use crate::experimental::redline::copies::lib::__type_traits::invoke::{
    __invoke_14cd, __invoke_20ee, __invoke_ca4e, __invoke_e766,
};
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey_Hash_Node_ptr_1_0, HashKey_Hash_Scope_ptr_1_0, container_internal_HashKey_Hash_Binding_ptr_1_0_28521,
    container_internal_HashKey_Hash_Binding_ptr_1_0_6cfcb,
};

#[inline]
pub unsafe fn invoke_51d5(__f: *mut container_internal_HashKey_Hash_Binding_ptr_1_0_28521, __args: usize) -> usize {
    __invoke_14cd(__f, __args)
}

#[inline]
pub unsafe fn invoke_94c7(__f: *mut HashKey_Hash_Node_ptr_1_0, __args: usize) -> usize { __invoke_e766(__f, __args) }

#[inline]
pub unsafe fn invoke_78ce(__f: *mut container_internal_HashKey_Hash_Binding_ptr_1_0_6cfcb, __args: usize) -> usize {
    __invoke_20ee(__f, __args)
}

#[inline]
pub unsafe fn invoke_5602(__f: *mut HashKey_Hash_Scope_ptr_1_0, __args: usize) -> usize { __invoke_ca4e(__f, __args) }
