// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h

use crate::lib::__algorithm::all_of::__all_of_b2a9_Lambda;
use crate::lib::__functional::identity::__identity;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::src::base::once::CallOnce_void_ptr_Lambda;
use crate::src::base::platform::platform_linux::{
    FindEnclosingMapping_Lambda, GetSharedLibraryAddresses_Lambda, MemoryRegion,
};
use crate::src::base::virtual_address_space::IsValidMappingName_Lambda;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::AssertHashEqConsistentImpl_Lambda;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::StatusRep_ToString_Lambda;
use crate::third_party::abseil_cpp::absl::status::status_builder::StatusBuilder_SetCode_Lambda;
use crate::third_party::abseil_cpp::absl::status::statusor::BadStatusOrAccess_InitWhat_Lambda;

#[inline]
pub unsafe fn __invoke_Lambda_ref(__args: *mut CallOnce_void_ptr_Lambda) { CallOnce_void_ptr_Lambda::call(__args); }

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_88_17a9a(
    __args: *mut FindEnclosingMapping_Lambda,
    __args_2: *const MemoryRegion,
) -> bool {
    FindEnclosingMapping_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_88_aace8(
    __args: *mut GetSharedLibraryAddresses_Lambda,
    __args_2: *const MemoryRegion,
) -> bool {
    GetSharedLibraryAddresses_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_bd2cc(
    __args: *mut IsValidMappingName_Lambda,
    __args_2: i8,
) -> bool {
    IsValidMappingName_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Cord_ref_Lambda_ref_string_view_ref_Cord_ref_88_bebc2(
    __args: *mut StatusRep_ToString_Lambda,
    __args_2: string_view,
    __args_3: *const Cord,
) {
    StatusRep_ToString_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Cord_ref_Lambda_ref_string_view_ref_Cord_ref_88_6fb06(
    __args: *mut StatusBuilder_SetCode_Lambda,
    __args_2: string_view,
    __args_3: *const Cord,
) {
    StatusBuilder_SetCode_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda(__args: *mut BadStatusOrAccess_InitWhat_Lambda) {
    BadStatusOrAccess_InitWhat_Lambda::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_35787(
    __args: *mut __all_of_b2a9_Lambda,
    __args_2: i8,
) -> bool {
    __all_of_b2a9_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_fn_ref_i8_ref_i8_ref(
    __args: Option<unsafe fn(i8, i8) -> bool>,
    __args_2: i8,
    __args_3: i8,
) -> bool {
    rt::known(__args)(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn_ref_i32_ref_i32_ref(
    __args: Option<unsafe fn(i32, i32) -> bool>,
    __args_2: i32,
    __args_3: i32,
) -> bool {
    rt::known(__args)(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_44ed(
    __args: *const AssertHashEqConsistentImpl_Lambda,
    __args_2: *const ctrl_t,
    __args_3: *mut rt::c_void,
) {
    AssertHashEqConsistentImpl_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_23a7b(
    __args: __identity,
    __args_2: *const i8,
) -> *const i8 {
    __args.__Cr_call_i8_ref_i8_ref_const_29_18904(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2(
    __args: __identity,
    __args_2: *const i8,
) -> *const i8 {
    __args.__Cr_call_i8_ref_i8_ref_const_29_465be(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_i32_ref(__args: __identity, __args_2: *const i32) -> *const i32 {
    __args.__Cr_call_i32_ref_i32_ref_const_29_d2084(__args_2)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_bool_0 {
    pub _empty: u8,
}

impl __invoke_void_return_wrapper_bool_0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_341_49151(
        __args: *mut FindEnclosingMapping_Lambda,
        __args_2: *const MemoryRegion,
    ) -> bool {
        __Cr___invoke_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_88_17a9a(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_341_62ba3(
        __args: *mut GetSharedLibraryAddresses_Lambda,
        __args_2: *const MemoryRegion,
    ) -> bool {
        __Cr___invoke_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_88_aace8(__args, __args_2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_void_1 {
    pub _empty: u8,
}

impl __invoke_void_return_wrapper_void_1 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_5b848(__args: *mut CallOnce_void_ptr_Lambda) {
        __invoke_Lambda_ref(__args);
    }
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_355_f5b50(
    __args: *mut FindEnclosingMapping_Lambda,
    __args_2: *const MemoryRegion,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__Cr___call_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_341_49151(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_355_61473(
    __args: *mut GetSharedLibraryAddresses_Lambda,
    __args_2: *const MemoryRegion,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__Cr___call_Lambda_ref_MemoryRegion_ref_Lambda_ref_MemoryRegion_ref_341_62ba3(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref(__args: *mut CallOnce_void_ptr_Lambda) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_5b848(__args);
}
