// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/identity.h

use crate::lib::__functional::identity::__identity;
use crate::lib::string::string;
use crate::src::torque::ast::ClassFieldExpression;
use crate::src::torque::cfg::Block;
use crate::src::torque::declarable::{ExternMacro, Method};
use crate::src::torque::types::Type;

impl __identity {
    #[inline]
    pub unsafe fn __Cr_call_i8_ptr_ref_i8_ptr_ref_const_29_c4755(self, __t: *const *const i8) -> *const *const i8 {
        __t
    }

    #[inline]
    pub unsafe fn call_ExternMacro_ptr_ref(self, __t: *mut *const ExternMacro) -> *mut *const ExternMacro { __t }

    #[inline]
    pub unsafe fn __Cr_call_Type_ptr_ref_Type_ptr_ref_const_29_40e69(self, __t: *mut *const Type) -> *mut *const Type {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_Type_ptr_ref_Type_ptr_ref_const_29_1dd38(
        self,
        __t: *const *const Type,
    ) -> *const *const Type {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_29_d50b8(self, __t: *mut string) -> *mut string { __t }

    #[inline]
    pub unsafe fn __Cr_call_usize_ref_usize_ref_const_29_44178(self, __t: *mut usize) -> *mut usize { __t }

    #[inline]
    pub unsafe fn __Cr_call_Block_ptr_ref_Block_ptr_ref_const_29_77e56(self, __t: *mut *mut Block) -> *mut *mut Block {
        __t
    }

    #[inline]
    pub unsafe fn call_ClassFieldExpression_ref(self, __t: *mut ClassFieldExpression) -> *mut ClassFieldExpression {
        __t
    }

    #[inline]
    pub unsafe fn call_Method_ptr_ref(self, __t: *const *mut Method) -> *const *mut Method { __t }
}
