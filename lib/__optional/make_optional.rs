//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/make_optional.h

use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3};
use crate::lib::__optional::optional::{
    __Cr___optional_destruct_base_85709, __Cr___optional_move_base_b371d, __Cr_optional_15d95, __Cr_optional_695cf,
    __optional_move_base_OwnedRelativeTo_0, __optional_move_base_string_0,
};
use crate::lib::string::string;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::temporal_rs_OwnedRelativeTo;

#[inline]
pub unsafe fn __Cr_make_optional_T_67_66c65<_Tp: Copy>(__v: _Tp) -> __Cr_optional_15d95<_Tp> {
    __Cr_optional_15d95::<_Tp>::__Cr_new_T_389_124fd(__v)
}

#[inline]
pub unsafe fn make_optional_string_0(
    ret: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
    __v: *mut string,
) {
    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_f6363(ret, __v);
}

#[inline]
pub unsafe fn __Cr_make_optional_T_67_cd38d<T: Copy>(
    ret: *mut __Cr_optional_695cf<
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        __Cr___optional_move_base_b371d<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            __Cr___optional_destruct_base_85709<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    __v: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
) {
    *ret = __Cr_optional_695cf::<
        __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
        __Cr___optional_move_base_b371d<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            __Cr___optional_destruct_base_85709<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >::__Cr_new_T_389_a04d9(__v);
}

#[inline]
pub unsafe fn make_optional_OwnedRelativeTo_0(
    ret: *mut __Cr_optional_695cf<temporal_rs_OwnedRelativeTo, __optional_move_base_OwnedRelativeTo_0>,
    __v: *mut temporal_rs_OwnedRelativeTo,
) {
    *ret = __Cr_optional_695cf::<temporal_rs_OwnedRelativeTo, __optional_move_base_OwnedRelativeTo_0>::new_OwnedRelativeTo_0(__v);
}

#[inline]
pub unsafe fn __Cr_make_optional_T_67_c4cbb<_Tp: Copy>(__v: *mut _Tp) -> __Cr_optional_15d95<_Tp> {
    __Cr_optional_15d95::<_Tp>::__Cr_new_T_389_566ab(__v)
}
