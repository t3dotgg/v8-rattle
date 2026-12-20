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

use crate::experimental::redline::commands::selftest_selection::UngeneratedKind;
use crate::experimental::redline::copies::lib::__utility::pair::pair_Slot_Statement_ptr;
use crate::experimental::redline::core_::builder::{KnownKey, PrivateName, Variable};
use crate::experimental::redline::core_::environment::BuiltinFunction;
use crate::experimental::redline::core_::selection::ParamSpec;
use crate::experimental::redline::engine::fuzzer::Fuzzer_TargetFlagEntry;
use crate::experimental::redline::fast::ast::{Identifier, Statement};
use crate::experimental::redline::fast::scope::Binding;
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::generators::members::ClassMemberPlan_Member;
use crate::lib::__functional::identity::__identity;
use crate::lib::string_view::string_view;

impl __identity {
    #[inline]
    pub unsafe fn call_UngeneratedKind_ref(self, __t: *const UngeneratedKind) -> *const UngeneratedKind { __t }

    #[inline]
    pub unsafe fn call_Member_ref(self, __t: *const ClassMemberPlan_Member) -> *const ClassMemberPlan_Member { __t }

    #[inline]
    pub unsafe fn call_ParamSpec_ref(self, __t: *const ParamSpec) -> *const ParamSpec { __t }

    #[inline]
    pub unsafe fn __Cr_call_PrivateName_ref_PrivateName_ref_const_29_6d030(
        self,
        __t: *const PrivateName,
    ) -> *const PrivateName {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_string_view_ref_string_view_ref_const_29_a809e(
        self,
        __t: *const string_view,
    ) -> *const string_view {
        __t
    }

    #[inline]
    pub unsafe fn call_BuiltinFunction_ref(self, __t: *mut BuiltinFunction) -> *mut BuiltinFunction { __t }

    #[inline]
    pub unsafe fn call_TargetFlagEntry_ref(self, __t: *mut Fuzzer_TargetFlagEntry) -> *mut Fuzzer_TargetFlagEntry {
        __t
    }

    #[inline]
    pub unsafe fn call_Generator_ptr_ref(self, __t: *mut *mut Generator) -> *mut *mut Generator { __t }

    #[inline]
    pub unsafe fn call_KnownKey_ref(self, __t: *mut KnownKey) -> *mut KnownKey { __t }

    #[inline]
    pub unsafe fn __Cr_call_PrivateName_ref_PrivateName_ref_const_29_f666f(
        self,
        __t: *mut PrivateName,
    ) -> *mut PrivateName {
        __t
    }

    #[inline]
    pub unsafe fn call_Variable_ref(self, __t: *mut Variable) -> *mut Variable { __t }

    #[inline]
    pub unsafe fn call_Binding_ptr_ref(self, __t: *mut *mut Binding) -> *mut *mut Binding { __t }

    #[inline]
    pub unsafe fn call_Identifier_ptr_ref(self, __t: *mut *mut Identifier) -> *mut *mut Identifier { __t }

    #[inline]
    pub unsafe fn call_Statement_ptr_ref(self, __t: *mut *mut Statement) -> *mut *mut Statement { __t }

    #[inline]
    pub unsafe fn call_pair_Slot_Statement_ptr_ref(
        self,
        __t: *mut pair_Slot_Statement_ptr,
    ) -> *mut pair_Slot_Statement_ptr {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_string_view_ref_string_view_ref_const_29_e4765(
        self,
        __t: *mut string_view,
    ) -> *mut string_view {
        __t
    }
}
