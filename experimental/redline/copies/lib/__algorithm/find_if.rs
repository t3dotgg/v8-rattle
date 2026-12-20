// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find_if.h

use crate::experimental::redline::commands::selftest_command::RunD8FlagProfileChecks_Lambda_call_Lambda;
use crate::experimental::redline::commands::selftest_selection::{RunNodeKindChecks_Lambda_1144, UngeneratedKind};
use crate::experimental::redline::copies::lib::__algorithm::all_of::__all_of_4965_Lambda;
use crate::experimental::redline::copies::lib::__algorithm::find::{
    __find_generic_21e0_Lambda, __find_generic_24c4_Lambda, __find_generic_6c43_Lambda, __find_generic_a23b_Lambda,
    __find_generic_const_string_ptr_7c73_Lambda, __find_generic_string_ptr_718b_Lambda,
    __find_generic_string_ptr_85bc_Lambda, __find_generic_string_ptr_c46d_Lambda,
    __find_generic_string_ptr_c788_Lambda, __find_generic_string_ptr_c8b6_Lambda,
    __find_generic_string_ptr_c901_Lambda, __find_generic_string_ptr_d4dd_Lambda,
    __find_generic_string_ptr_d51e_Lambda, __find_generic_string_view_ptr_1e0d_Lambda,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Binding_ptr_ptr, __wrap_iter_BuiltinFunction_ptr, __wrap_iter_KnownKey_ptr,
    __wrap_iter_PrivateName_ptr, __wrap_iter_Statement_ptr_ptr, __wrap_iter_Variable_ptr, __wrap_iter_const_Member_ptr,
    __wrap_iter_const_ParamSpec_ptr, __wrap_iter_const_PrivateName_ptr, op_eq___wrap_iter_Binding_ptr_ptr_ref,
    op_eq___wrap_iter_BuiltinFunction_ptr_ref, op_eq___wrap_iter_KnownKey_ptr_ref,
    op_eq___wrap_iter_PrivateName_ptr_ref, op_eq___wrap_iter_Statement_ptr_ptr_ref, op_eq___wrap_iter_Variable_ptr_ref,
    op_eq___wrap_iter_const_Member_ptr_ref, op_eq___wrap_iter_const_ParamSpec_ptr_ref,
    op_eq___wrap_iter_const_PrivateName_ptr_ref,
};
use crate::experimental::redline::copies::lib::__memory::valid_range::{
    __assume_valid_range_01c8, __assume_valid_range_0445, __assume_valid_range_07d9, __assume_valid_range_0845,
    __assume_valid_range_3039, __assume_valid_range_3544, __assume_valid_range_635d, __assume_valid_range_7202,
    __assume_valid_range_a508, __assume_valid_range_a694, __assume_valid_range_a8e1, __assume_valid_range_adbc,
    __assume_valid_range_b136, __assume_valid_range_b330, __assume_valid_range_cbba, __assume_valid_range_cc10,
    __assume_valid_range_d48b, __assume_valid_range_i8_ptr_ptr_ref_i8_ptr_ptr_ref,
};
use crate::experimental::redline::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_Member_ref_Lambda_ref_Member_ref_88_66957,
    __Cr___invoke_Lambda_ref_Member_ref_Lambda_ref_Member_ref_88_a9d76,
    __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_326c7,
    __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_5a1fb,
    __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_7a9d0,
    __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_ae41b,
    __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_d8e53,
    __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_dfed5,
    __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_08ac6,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_05826,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_26182,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_29583,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_328fc,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_47201,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_652f3,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_6951d,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_6b1b8,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_7c615,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_881fa,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_a7204,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_c55db,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_ca84b,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_d60d2,
    __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_eed08,
    __Cr___invoke_Lambda_ref_string_view_ref_Lambda_ref_string_view_ref_88_4c79f,
    __Cr___invoke_Lambda_ref_string_view_ref_Lambda_ref_string_view_ref_88_6ec0c,
    __Cr___invoke_Lambda_ref_string_view_ref_Lambda_ref_string_view_ref_88_af1df,
    __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_50969,
    __Cr___invoke___identity_ref_PrivateName_ref___identity_ref_PrivateName_ref_88_336ca,
    __Cr___invoke___identity_ref_PrivateName_ref___identity_ref_PrivateName_ref_88_967b3,
    __Cr___invoke___identity_ref_string_view_ref___identity_ref_string_view_ref_88_1e90f,
    __Cr___invoke___identity_ref_string_view_ref___identity_ref_string_view_ref_88_f24f6,
    __invoke_Lambda_ref_Binding_ptr_ref, __invoke_Lambda_ref_BuiltinFunction_ref,
    __invoke_Lambda_ref_Generator_ptr_ref, __invoke_Lambda_ref_Identifier_ptr_ref, __invoke_Lambda_ref_KnownKey_ref,
    __invoke_Lambda_ref_ParamSpec_ref, __invoke_Lambda_ref_Statement_ptr_ref, __invoke_Lambda_ref_UngeneratedKind_ref,
    __invoke_Lambda_ref_Variable_ref, __invoke_Lambda_ref_i8_ptr_ref, __invoke_Lambda_ref_usize_ref,
    __invoke___identity_ref_837a, __invoke___identity_ref_Binding_ptr_ref, __invoke___identity_ref_Generator_ptr_ref,
    __invoke___identity_ref_KnownKey_ref, __invoke___identity_ref_Member_ref, __invoke___identity_ref_ParamSpec_ref,
    __invoke___identity_ref_Statement_ptr_ref, __invoke___identity_ref_Variable_ref, __invoke___identity_ref_cdde,
    __invoke___identity_ref_e0be,
};
use crate::experimental::redline::core_::builder::AddPrivateNames_Lambda;
use crate::experimental::redline::core_::environment_typed::Environment_AddTypedModel_Lambda_707;
use crate::experimental::redline::corpus::corpus::RarityState_AddFavored_Lambda;
use crate::experimental::redline::engine::amplifier::FlagsStrategy_Read_Lambda;
use crate::experimental::redline::engine::d8_flags::{
    ContainsFlag_Lambda, SanitizeD8Flags_Lambda_477, SanitizeD8Flags_Lambda_582, SanitizeD8Flags_Lambda_586,
    SanitizeD8Flags_Lambda_call_Lambda_495, SanitizeD8Flags_Lambda_call_Lambda_500,
};
use crate::experimental::redline::engine::fuzzer::Fuzzer_KeepFocused_Lambda;
use crate::experimental::redline::fast::ast::Identifier;
use crate::experimental::redline::fast::scope::ScopeAnalysis_VisibleAt_Lambda;
use crate::experimental::redline::generators::api_generators::HideEnclosingFunctions_Lambda;
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::generators::members::{
    FreePrivateName_4_Lambda, FreePrivateName_6_Lambda, GenClassMember_Lambda_1120, GenClassMember_Lambda_1125,
    OwnPrivateField_Lambda, RecordClassKeys_Lambda, ScopedPrivateNames_ctor_Lambda, ThisStore_Lambda,
};
use crate::experimental::redline::minimizer::minimizer::RemoveEmptyStatements_Lambda;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{
    __wrap_iter_const_i8_ptr, __wrap_iter_const_string_ptr, __wrap_iter_string_ptr, __wrap_iter_usize_ptr, op_eq,
    op_eq___wrap_iter_const_i8_ptr_ref,
};
use crate::lib::__memory::valid_range::__assume_valid_range_750e;
use crate::lib::__type_traits::invoke::__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_u32_ptr, op_eq___wrap_iter_const_string_ptr_ref, op_eq___wrap_iter_string_ptr_ref,
    op_eq___wrap_iter_u32_ptr_ref,
};
use crate::src::copies::lib::__memory::valid_range::{
    __Cr___assume_valid_range_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_56_146e3,
    __Cr___assume_valid_range_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_56_406c9,
    __assume_valid_range_5d03,
};
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_08364,
    __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335,
    __Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_5c1ac,
    __Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_6c0b9, __invoke___identity_ref_i8_ptr_ref,
};

#[inline]
pub unsafe fn __find_if_const_i8_ptr_ptr_4c83(
    mut __first: *const *const i8,
    mut __last: *const *const i8,
    __pred: *mut RunD8FlagProfileChecks_Lambda_call_Lambda,
    __proj: *mut __identity,
) -> *const *const i8 {
    __assume_valid_range_i8_ptr_ptr_ref_i8_ptr_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_i8_ptr_ref(__pred, *__invoke___identity_ref_i8_ptr_ref(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_4c55(
    mut __first: *const UngeneratedKind,
    mut __last: *const UngeneratedKind,
    __pred: *mut RunNodeKindChecks_Lambda_1144,
    __proj: *mut __identity,
) -> *const UngeneratedKind {
    __assume_valid_range_01c8(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_UngeneratedKind_ref(__pred, *__invoke___identity_ref_837a(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_string_ptr_9544(
    mut __first: *const string,
    mut __last: *const string,
    __pred: *mut __find_generic_const_string_ptr_7c73_Lambda,
    __proj: *mut __identity,
) -> *const string {
    __Cr___assume_valid_range_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_56_406c9(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_c55db(
            __pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_08364(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_c006(
    mut __first: *const string_view,
    mut __last: *const string_view,
    __pred: *mut __find_generic_6c43_Lambda,
    __proj: *mut __identity,
) -> *const string_view {
    __assume_valid_range_0845(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_string_view_ref_Lambda_ref_string_view_ref_88_4c79f(
            __pred,
            *__Cr___invoke___identity_ref_string_view_ref___identity_ref_string_view_ref_88_f24f6(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_8350(
    mut __first: *const string_view,
    mut __last: *const string_view,
    __pred: *mut __find_generic_a23b_Lambda,
    __proj: *mut __identity,
) -> *const string_view {
    __assume_valid_range_0845(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_string_view_ref_Lambda_ref_string_view_ref_88_6ec0c(
            __pred,
            *__Cr___invoke___identity_ref_string_view_ref___identity_ref_string_view_ref_88_f24f6(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_bfab(
    mut __first: *mut *mut Generator,
    mut __last: *mut *mut Generator,
    __pred: *mut __find_generic_21e0_Lambda,
    __proj: *mut __identity,
) -> *mut *mut Generator {
    __assume_valid_range_7202(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_Generator_ptr_ref(__pred, *__invoke___identity_ref_Generator_ptr_ref(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_52bc(
    mut __first: *mut *mut Identifier,
    mut __last: *mut *mut Identifier,
    __pred: *mut __find_generic_24c4_Lambda,
    __proj: *mut __identity,
) -> *mut *mut Identifier {
    __assume_valid_range_b330(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_Identifier_ptr_ref(__pred, *__invoke___identity_ref_cdde(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_3720(
    mut __first: __wrap_iter_const_i8_ptr,
    mut __last: __wrap_iter_const_i8_ptr,
    __pred: *mut __all_of_4965_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_i8_ptr {
    __assume_valid_range_750e(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_i8_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_08ac6(
            __pred,
            *__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2(
                *__proj,
                __first.__Cr_op_deref_const_ec9da(),
            ),
        ) {
            break;
        }
        __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_7dc8(
    mut __first: __wrap_iter_const_Member_ptr,
    mut __last: __wrap_iter_const_Member_ptr,
    __pred: *mut OwnPrivateField_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_Member_ptr {
    __assume_valid_range_adbc(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_Member_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_Member_ref_Lambda_ref_Member_ref_88_a9d76(
            __pred,
            __invoke___identity_ref_Member_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_const_Member_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_07b2(
    mut __first: __wrap_iter_const_Member_ptr,
    mut __last: __wrap_iter_const_Member_ptr,
    __pred: *mut ThisStore_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_Member_ptr {
    __assume_valid_range_adbc(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_Member_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_Member_ref_Lambda_ref_Member_ref_88_66957(
            __pred,
            __invoke___identity_ref_Member_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_const_Member_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_1dc0(
    mut __first: __wrap_iter_const_ParamSpec_ptr,
    mut __last: __wrap_iter_const_ParamSpec_ptr,
    __pred: *mut FlagsStrategy_Read_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_ParamSpec_ptr {
    __assume_valid_range_0445(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_ParamSpec_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_ParamSpec_ref(__pred, __invoke___identity_ref_ParamSpec_ref(*__proj, __first.op_deref()))
        {
            break;
        }
        __wrap_iter_const_ParamSpec_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_e859(
    mut __first: __wrap_iter_const_PrivateName_ptr,
    mut __last: __wrap_iter_const_PrivateName_ptr,
    __pred: *mut FreePrivateName_6_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_PrivateName_ptr {
    __assume_valid_range_a694(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_PrivateName_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_dfed5(
            __pred,
            __Cr___invoke___identity_ref_PrivateName_ref___identity_ref_PrivateName_ref_88_336ca(
                *__proj,
                __first.op_deref(),
            ),
        ) {
            break;
        }
        __wrap_iter_const_PrivateName_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_d34f(
    mut __first: __wrap_iter_const_PrivateName_ptr,
    mut __last: __wrap_iter_const_PrivateName_ptr,
    __pred: *mut FreePrivateName_4_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_PrivateName_ptr {
    __assume_valid_range_a694(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_PrivateName_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_5a1fb(
            __pred,
            __Cr___invoke___identity_ref_PrivateName_ref___identity_ref_PrivateName_ref_88_336ca(
                *__proj,
                __first.op_deref(),
            ),
        ) {
            break;
        }
        __wrap_iter_const_PrivateName_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_5309(
    mut __first: __wrap_iter_const_PrivateName_ptr,
    mut __last: __wrap_iter_const_PrivateName_ptr,
    __pred: *mut ScopedPrivateNames_ctor_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_PrivateName_ptr {
    __assume_valid_range_a694(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_PrivateName_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_7a9d0(
            __pred,
            __Cr___invoke___identity_ref_PrivateName_ref___identity_ref_PrivateName_ref_88_336ca(
                *__proj,
                __first.op_deref(),
            ),
        ) {
            break;
        }
        __wrap_iter_const_PrivateName_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_7d4d(
    mut __first: __wrap_iter_const_string_ptr,
    mut __last: __wrap_iter_const_string_ptr,
    __pred: *mut ContainsFlag_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_string_ptr {
    __assume_valid_range_5d03(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_string_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_7c615(
            __pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_08364(
                *__proj,
                __first.__Cr_op_deref_const_9c544(),
            ),
        ) {
            break;
        }
        __wrap_iter_const_string_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_7dbd(
    mut __first: __wrap_iter_BuiltinFunction_ptr,
    mut __last: __wrap_iter_BuiltinFunction_ptr,
    __pred: *mut Environment_AddTypedModel_Lambda_707,
    __proj: *mut __identity,
) -> __wrap_iter_BuiltinFunction_ptr {
    __assume_valid_range_a508(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_BuiltinFunction_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_BuiltinFunction_ref(__pred, __invoke___identity_ref_e0be(*__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter_BuiltinFunction_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_9351(
    mut __first: __wrap_iter_KnownKey_ptr,
    mut __last: __wrap_iter_KnownKey_ptr,
    __pred: *mut RecordClassKeys_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_KnownKey_ptr {
    __assume_valid_range_07d9(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_KnownKey_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_KnownKey_ref(__pred, __invoke___identity_ref_KnownKey_ref(*__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter_KnownKey_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_97e7(
    mut __first: __wrap_iter_PrivateName_ptr,
    mut __last: __wrap_iter_PrivateName_ptr,
    __pred: *mut AddPrivateNames_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_PrivateName_ptr {
    __assume_valid_range_3544(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_PrivateName_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_d8e53(
            __pred,
            __Cr___invoke___identity_ref_PrivateName_ref___identity_ref_PrivateName_ref_88_967b3(
                *__proj,
                __first.op_deref(),
            ),
        ) {
            break;
        }
        __wrap_iter_PrivateName_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_8ba7(
    mut __first: __wrap_iter_PrivateName_ptr,
    mut __last: __wrap_iter_PrivateName_ptr,
    __pred: *mut GenClassMember_Lambda_1120,
    __proj: *mut __identity,
) -> __wrap_iter_PrivateName_ptr {
    __assume_valid_range_3544(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_PrivateName_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_326c7(
            __pred,
            __Cr___invoke___identity_ref_PrivateName_ref___identity_ref_PrivateName_ref_88_967b3(
                *__proj,
                __first.op_deref(),
            ),
        ) {
            break;
        }
        __wrap_iter_PrivateName_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_d15b(
    mut __first: __wrap_iter_PrivateName_ptr,
    mut __last: __wrap_iter_PrivateName_ptr,
    __pred: *mut GenClassMember_Lambda_1125,
    __proj: *mut __identity,
) -> __wrap_iter_PrivateName_ptr {
    __assume_valid_range_3544(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_PrivateName_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_PrivateName_ref_Lambda_ref_PrivateName_ref_88_ae41b(
            __pred,
            __Cr___invoke___identity_ref_PrivateName_ref___identity_ref_PrivateName_ref_88_967b3(
                *__proj,
                __first.op_deref(),
            ),
        ) {
            break;
        }
        __wrap_iter_PrivateName_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_3e27(
    mut __first: __wrap_iter_Variable_ptr,
    mut __last: __wrap_iter_Variable_ptr,
    __pred: *mut HideEnclosingFunctions_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_Variable_ptr {
    __assume_valid_range_cc10(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_Variable_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_Variable_ref(__pred, __invoke___identity_ref_Variable_ref(*__proj, __first.op_deref())) {
            break;
        }
        __wrap_iter_Variable_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_039d(
    mut __first: __wrap_iter_Binding_ptr_ptr,
    mut __last: __wrap_iter_Binding_ptr_ptr,
    __pred: *mut ScopeAnalysis_VisibleAt_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_Binding_ptr_ptr {
    __assume_valid_range_d48b(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_Binding_ptr_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_Binding_ptr_ref(
            __pred,
            *__invoke___identity_ref_Binding_ptr_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_Binding_ptr_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_8e3b(
    mut __first: __wrap_iter_Statement_ptr_ptr,
    mut __last: __wrap_iter_Statement_ptr_ptr,
    __pred: *mut RemoveEmptyStatements_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_Statement_ptr_ptr {
    __assume_valid_range_3039(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_Statement_ptr_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_Statement_ptr_ref(
            __pred,
            *__invoke___identity_ref_Statement_ptr_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_Statement_ptr_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_90f2(
    mut __first: __wrap_iter_string_ptr,
    mut __last: __wrap_iter_string_ptr,
    __pred: *mut SanitizeD8Flags_Lambda_477,
    __proj: *mut __identity,
) -> __wrap_iter_string_ptr {
    __assume_valid_range_b136(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_string_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_6951d(
            __pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335(
                *__proj,
                __first.__Cr_op_deref_const_52dff(),
            ),
        ) {
            break;
        }
        __wrap_iter_string_ptr::__Cr_op_inc_949d8(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_3e0b(
    mut __first: __wrap_iter_string_ptr,
    mut __last: __wrap_iter_string_ptr,
    __pred: *mut SanitizeD8Flags_Lambda_call_Lambda_495,
    __proj: *mut __identity,
) -> __wrap_iter_string_ptr {
    __assume_valid_range_b136(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_string_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_328fc(
            __pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335(
                *__proj,
                __first.__Cr_op_deref_const_52dff(),
            ),
        ) {
            break;
        }
        __wrap_iter_string_ptr::__Cr_op_inc_949d8(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ccd6(
    mut __first: __wrap_iter_string_ptr,
    mut __last: __wrap_iter_string_ptr,
    __pred: *mut SanitizeD8Flags_Lambda_call_Lambda_500,
    __proj: *mut __identity,
) -> __wrap_iter_string_ptr {
    __assume_valid_range_b136(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_string_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_ca84b(
            __pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335(
                *__proj,
                __first.__Cr_op_deref_const_52dff(),
            ),
        ) {
            break;
        }
        __wrap_iter_string_ptr::__Cr_op_inc_949d8(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ed06(
    mut __first: __wrap_iter_string_ptr,
    mut __last: __wrap_iter_string_ptr,
    __pred: *mut SanitizeD8Flags_Lambda_582,
    __proj: *mut __identity,
) -> __wrap_iter_string_ptr {
    __assume_valid_range_b136(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_string_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_6b1b8(
            __pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335(
                *__proj,
                __first.__Cr_op_deref_const_52dff(),
            ),
        ) {
            break;
        }
        __wrap_iter_string_ptr::__Cr_op_inc_949d8(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_2e33(
    mut __first: __wrap_iter_string_ptr,
    mut __last: __wrap_iter_string_ptr,
    __pred: *mut SanitizeD8Flags_Lambda_586,
    __proj: *mut __identity,
) -> __wrap_iter_string_ptr {
    __assume_valid_range_b136(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_string_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_652f3(
            __pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335(
                *__proj,
                __first.__Cr_op_deref_const_52dff(),
            ),
        ) {
            break;
        }
        __wrap_iter_string_ptr::__Cr_op_inc_949d8(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_c717(
    mut __first: __wrap_iter_u32_ptr,
    mut __last: __wrap_iter_u32_ptr,
    __pred: *mut Fuzzer_KeepFocused_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_u32_ptr {
    __assume_valid_range_a8e1(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_u32_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_50969(
            __pred,
            *__Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_5c1ac(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_u32_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_64c4(
    mut __first: __wrap_iter_usize_ptr,
    mut __last: __wrap_iter_usize_ptr,
    __pred: *mut RarityState_AddFavored_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_usize_ptr {
    __assume_valid_range_cbba(&raw mut __first, &raw mut __last);
    while !op_eq(__first, __last) {
        if __invoke_Lambda_ref_usize_ref(
            __pred,
            *__Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_6c0b9(
                *__proj,
                __first.__Cr_op_deref_const_74620(),
            ),
        ) {
            break;
        }
        __wrap_iter_usize_ptr::__Cr_op_inc_53a73(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_string_ptr_bffb(
    mut __first: *mut string,
    mut __last: *mut string,
    __pred: *mut __find_generic_string_ptr_85bc_Lambda,
    __proj: *mut __identity,
) -> *mut string {
    __Cr___assume_valid_range_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_56_146e3(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_a7204(
            __pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_string_ptr_6c20(
    mut __first: *mut string,
    mut __last: *mut string,
    __pred: *mut __find_generic_string_ptr_c901_Lambda,
    __proj: *mut __identity,
) -> *mut string {
    __Cr___assume_valid_range_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_56_146e3(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_881fa(
            __pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_string_ptr_64ec(
    mut __first: *mut string,
    mut __last: *mut string,
    __pred: *mut __find_generic_string_ptr_c46d_Lambda,
    __proj: *mut __identity,
) -> *mut string {
    __Cr___assume_valid_range_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_56_146e3(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_05826(
            __pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_string_ptr_8cb6(
    mut __first: *mut string,
    mut __last: *mut string,
    __pred: *mut __find_generic_string_ptr_c788_Lambda,
    __proj: *mut __identity,
) -> *mut string {
    __Cr___assume_valid_range_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_56_146e3(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_29583(
            __pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_string_ptr_6a54(
    mut __first: *mut string,
    mut __last: *mut string,
    __pred: *mut __find_generic_string_ptr_d4dd_Lambda,
    __proj: *mut __identity,
) -> *mut string {
    __Cr___assume_valid_range_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_56_146e3(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_26182(
            __pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_string_ptr_1950(
    mut __first: *mut string,
    mut __last: *mut string,
    __pred: *mut __find_generic_string_ptr_718b_Lambda,
    __proj: *mut __identity,
) -> *mut string {
    __Cr___assume_valid_range_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_56_146e3(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_d60d2(
            __pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_string_ptr_833f(
    mut __first: *mut string,
    mut __last: *mut string,
    __pred: *mut __find_generic_string_ptr_c8b6_Lambda,
    __proj: *mut __identity,
) -> *mut string {
    __Cr___assume_valid_range_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_56_146e3(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_eed08(
            __pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_string_ptr_395c(
    mut __first: *mut string,
    mut __last: *mut string,
    __pred: *mut __find_generic_string_ptr_d51e_Lambda,
    __proj: *mut __identity,
) -> *mut string {
    __Cr___assume_valid_range_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_56_146e3(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_47201(
            __pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_string_view_ptr_d956(
    mut __first: *mut string_view,
    mut __last: *mut string_view,
    __pred: *mut __find_generic_string_view_ptr_1e0d_Lambda,
    __proj: *mut __identity,
) -> *mut string_view {
    __assume_valid_range_635d(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_string_view_ref_Lambda_ref_string_view_ref_88_af1df(
            __pred,
            *__Cr___invoke___identity_ref_string_view_ref___identity_ref_string_view_ref_88_1e90f(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn find_if_6722(
    __first: __wrap_iter_BuiltinFunction_ptr,
    __last: __wrap_iter_BuiltinFunction_ptr,
    __pred: *mut Environment_AddTypedModel_Lambda_707,
) -> __wrap_iter_BuiltinFunction_ptr {
    __find_if_7dbd(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_307e(
    __first: __wrap_iter_PrivateName_ptr,
    __last: __wrap_iter_PrivateName_ptr,
    mut __pred: AddPrivateNames_Lambda,
) -> __wrap_iter_PrivateName_ptr {
    __find_if_97e7(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_ec07(
    __first: __wrap_iter_PrivateName_ptr,
    __last: __wrap_iter_PrivateName_ptr,
    __pred: *mut GenClassMember_Lambda_1125,
) -> __wrap_iter_PrivateName_ptr {
    __find_if_d15b(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_13c1(
    __first: __wrap_iter_Variable_ptr,
    __last: __wrap_iter_Variable_ptr,
    __pred: *mut HideEnclosingFunctions_Lambda,
) -> __wrap_iter_Variable_ptr {
    __find_if_3e27(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_b44f(
    __first: __wrap_iter_Binding_ptr_ptr,
    __last: __wrap_iter_Binding_ptr_ptr,
    __pred: *mut ScopeAnalysis_VisibleAt_Lambda,
) -> __wrap_iter_Binding_ptr_ptr {
    __find_if_039d(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_be8c(
    __first: __wrap_iter_Statement_ptr_ptr,
    __last: __wrap_iter_Statement_ptr_ptr,
    __pred: *mut RemoveEmptyStatements_Lambda,
) -> __wrap_iter_Statement_ptr_ptr {
    __find_if_8e3b(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_bad4(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __pred: *mut SanitizeD8Flags_Lambda_call_Lambda_495,
) -> __wrap_iter_string_ptr {
    __find_if_3e0b(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_9435(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __pred: *mut SanitizeD8Flags_Lambda_call_Lambda_500,
) -> __wrap_iter_string_ptr {
    __find_if_ccd6(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if___wrap_iter_string_ptr_Lambda___wrap_iter_string_ptr___wrap_iter_string_ptr_L_a7fe5(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    mut __pred: SanitizeD8Flags_Lambda_582,
) -> __wrap_iter_string_ptr {
    __find_if_ed06(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn __Cr_find_if___wrap_iter_string_ptr_Lambda___wrap_iter_string_ptr___wrap_iter_string_ptr_L_9f9e0(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    mut __pred: SanitizeD8Flags_Lambda_586,
) -> __wrap_iter_string_ptr {
    __find_if_2e33(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if___wrap_iter_u32_ptr_Lambda_ref(
    __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    __pred: *mut Fuzzer_KeepFocused_Lambda,
) -> __wrap_iter_u32_ptr {
    __find_if_c717(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if___wrap_iter_usize_ptr_Lambda(
    __first: __wrap_iter_usize_ptr,
    __last: __wrap_iter_usize_ptr,
    mut __pred: RarityState_AddFavored_Lambda,
) -> __wrap_iter_usize_ptr {
    __find_if_64c4(__first, __last, &raw mut __pred, &mut rt::zeroed!(__identity))
}
