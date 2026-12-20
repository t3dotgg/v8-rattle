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

use crate::lib::__iterator::iter_move::__fn;
use crate::lib::string::string;
use crate::src::torque::ast::Identifier;
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::map::JsonObject;
use crate::src::torque::types::Type;

impl __fn {
    #[inline]
    pub unsafe fn call_JsonObject_ptr_ptr_ref(self, __i: *mut *const JsonObject) -> *mut *const JsonObject { __i }

    #[inline]
    pub unsafe fn call_Type_ptr_ptr_ref(self, __i: *mut *const Type) -> *mut *const Type { __i }

    #[inline]
    pub unsafe fn __iter_move_call_string_ptr_ptr_ref_string_ptr_ptr_ref_const_73_a2c75(
        self,
        __i: *mut *mut string,
    ) -> *mut *mut string {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_call_string_ptr_ref_string_ptr_ref_const_73_c3e9d(self, __i: *mut string) -> *mut string {
        __i
    }

    #[inline]
    pub unsafe fn call_Block_ptr_ptr_ptr_ref(self, __i: *mut *mut *mut Block) -> *mut *mut *mut Block { __i }

    #[inline]
    pub unsafe fn call_Identifier_ptr_ptr_ref(self, __i: *mut *mut Identifier) -> *mut *mut Identifier { __i }
}
