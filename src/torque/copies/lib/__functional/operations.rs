// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/operations.h

use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6};
use crate::lib::__functional::operations::{
    __Cr_equal_to_7c429, __Cr_less_755af, __Cr_less_8c751, equal_to_pair_usize_Symbol_ptr,
};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::vector_const_Type_ptr;
use crate::lib::string::{basic_string, op_cmp_i8_char_traits_i8_allocator_i8_string_ref};
use crate::src::torque::copies::lib::__utility::pair::op_eq_usize_Symbol_ptr_3289;
use crate::src::torque::copies::lib::__vector::comparison::op_eq_const_Type_ptr_2185;
use crate::src::torque::earley_parser::{Item, Symbol};
use crate::src::torque::global_context::{CppInclude, op_lt};
use crate::src::torque::instructions::DefinitionLocation;
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::{BuiltinPointerType, UnionType};

impl equal_to_pair_usize_Symbol_ptr {
    #[inline]
    pub unsafe fn call_pair_usize_Symbol_ptr_ref(
        self,
        __x: pair<usize, *mut Symbol>,
        __y: pair<usize, *mut Symbol>,
    ) -> bool {
        op_eq_usize_Symbol_ptr_3289(__x, __y)
    }
}

impl __Cr_equal_to_7c429<vector_const_Type_ptr> {
    #[inline]
    pub unsafe fn call_vector_const_Type_ptr_ref(
        self,
        __x: *const vector_const_Type_ptr,
        __y: *const vector_const_Type_ptr,
    ) -> bool {
        op_eq_const_Type_ptr_2185(__x, __y)
    }
}

impl __Cr_equal_to_7c429<BuiltinPointerType> {
    #[inline]
    pub unsafe fn call_BuiltinPointerType_ref(
        self,
        __x: *const BuiltinPointerType,
        __y: *const BuiltinPointerType,
    ) -> bool {
        BuiltinPointerType::op_eq(__x, __y)
    }
}

impl __Cr_equal_to_7c429<Item> {
    #[inline]
    pub unsafe fn call_Item_ref(self, __x: *const Item, __y: *const Item) -> bool { Item::op_eq(__x, __y) }
}

impl __Cr_equal_to_7c429<UnionType> {
    #[inline]
    pub unsafe fn call_UnionType_ref(self, __x: *const UnionType, __y: *const UnionType) -> bool {
        UnionType::op_eq(__x, __y)
    }
}

impl __Cr_less_755af<basic_string<i8>> {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_50c87(
        self,
        __x: *const basic_string<i8>,
        __y: *const basic_string<i8>,
    ) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6(
            op_cmp_i8_char_traits_i8_allocator_i8_string_ref(__x, __y),
            _CmpUnspecifiedParam { _empty: 0 },
        )
    }
}

impl __Cr_less_755af<SourceId> {
    #[inline]
    pub unsafe fn call_SourceId_ref(self, __x: SourceId, __y: SourceId) -> bool { __x.op_lt(__y) }
}

impl __Cr_less_8c751 {
    #[inline]
    pub unsafe fn call_fn_ref_fn_ref(
        self,
        __t: Option<unsafe fn(*mut *const i8) -> bool>,
        __u: Option<unsafe fn(*mut *const i8) -> bool>,
    ) -> bool {
        rt::fn_address(__t) < rt::fn_address(__u)
    }

    #[inline]
    pub unsafe fn call_CppInclude_ref_CppInclude_ref(self, __t: *const CppInclude, __u: *const CppInclude) -> bool {
        op_lt(__t, __u)
    }

    #[inline]
    pub unsafe fn call_4b02(self, __t: *const DefinitionLocation, __u: *const DefinitionLocation) -> bool {
        DefinitionLocation::op_lt(__t, __u)
    }

    #[inline]
    pub unsafe fn call_SourceId_ref_SourceId_ref(self, __t: SourceId, __u: SourceId) -> bool { __t.op_lt(__u) }
}
