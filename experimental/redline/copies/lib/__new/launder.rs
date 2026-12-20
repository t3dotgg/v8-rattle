//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/launder.h

use crate::experimental::redline::copies::lib::__utility::pair::{
    __Cr_pair_const_Node_ptr_Node_ptr_7c215, pair_const_Scope_ptr_e19f, pair_const_string_view_Binding_ptr,
};
use crate::experimental::redline::fast::ast::Node;
use crate::experimental::redline::fast::scope::Binding;
use crate::lib::string_view::string_view;

#[inline]
pub unsafe fn launder_const_Binding_ptr(__p: *mut *const Binding) -> *mut *const Binding { __p }

#[inline]
pub unsafe fn launder_const_Node_ptr(__p: *mut *const Node) -> *mut *const Node { __p }

#[inline]
pub unsafe fn launder_Binding_ptr(__p: *mut *mut Binding) -> *mut *mut Binding { __p }

#[inline]
pub unsafe fn launder_pair_const_Node_ptr_Node_ptr(
    __p: *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215,
) -> *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215 {
    __p
}

#[inline]
pub unsafe fn launder_9259(__p: *mut pair_const_string_view_Binding_ptr) -> *mut pair_const_string_view_Binding_ptr {
    __p
}

#[inline]
pub unsafe fn launder_cbaf(__p: *mut pair_const_Scope_ptr_e19f) -> *mut pair_const_Scope_ptr_e19f { __p }

#[inline]
pub unsafe fn launder_string_view(__p: *mut string_view) -> *mut string_view { __p }
