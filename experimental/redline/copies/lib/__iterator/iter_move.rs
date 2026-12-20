// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/iter_move.h

use crate::experimental::redline::copies::lib::__vector::vector::vector_ArgSpec;
use crate::experimental::redline::core_::builder::Variable;
use crate::experimental::redline::fast::ast::{Expression, Node, Statement, SwitchCase};
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::lib::__iterator::iter_move::__fn;
use crate::lib::string::string;

impl __fn {
    #[inline]
    pub unsafe fn call_Variable_ptr_ref(self, __i: *mut Variable) -> *mut Variable { __i }

    #[inline]
    pub unsafe fn call_Binding_ptr_ptr_ref(self, __i: *mut *mut Binding) -> *mut *mut Binding { __i }

    #[inline]
    pub unsafe fn call_Expression_ptr_ptr_ref(self, __i: *mut *mut Expression) -> *mut *mut Expression { __i }

    #[inline]
    pub unsafe fn __iter_move_call_Node_ptr_ptr_ref_Node_ptr_ptr_ref_const_73_4e698(
        self,
        __i: *mut *mut Node,
    ) -> *mut *mut Node {
        __i
    }

    #[inline]
    pub unsafe fn call_Scope_ptr_ptr_ref(self, __i: *mut *mut Scope) -> *mut *mut Scope { __i }

    #[inline]
    pub unsafe fn call_Statement_ptr_ptr_ref(self, __i: *mut *mut Statement) -> *mut *mut Statement { __i }

    #[inline]
    pub unsafe fn call_SwitchCase_ptr_ptr_ref(self, __i: *mut *mut SwitchCase) -> *mut *mut SwitchCase { __i }

    #[inline]
    pub unsafe fn __iter_move_call_string_ptr_ptr_ref_string_ptr_ptr_ref_const_73_60b16(
        self,
        __i: *mut *mut string,
    ) -> *mut *mut string {
        __i
    }

    #[inline]
    pub unsafe fn call_vector_ArgSpec_ptr_ptr_ref(self, __i: *mut *mut vector_ArgSpec) -> *mut *mut vector_ArgSpec {
        __i
    }

    #[inline]
    pub unsafe fn call_usize_ptr_ref(self, __i: *mut usize) -> *mut usize { __i }
}
