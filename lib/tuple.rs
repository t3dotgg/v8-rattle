// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/tuple

use crate::lib::__tuple::ignore::__ignore_type;
use crate::lib::__utility::pair::{pair_FindInfo_687e, pair_usize_usize};
use crate::lib::string::string;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::NonIterableBitMask_u32_16;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::FindInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_FindInfo_ref_0 {
    pub __value_: *mut FindInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_leaf_0_string_ref_0_a892f {
    pub __value_: *const string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_leaf_0_usize_ref_0_6f980 {
    pub __value_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_leaf_0_string_ref_0_f8c4e {
    pub __value_: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___tuple_leaf_0_usize_ref_0_0486f {
    pub __value_: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_usize_0 {
    pub __value_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_1_2418 {
    pub __value_: *mut NonIterableBitMask_u32_16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_1___ignore_type_ref_0 {
    pub __value_: *const __ignore_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_1_usize_ref_0 {
    pub __value_: *mut usize,
}

impl __tuple_leaf_0_FindInfo_ref_0 {
    #[inline]
    pub unsafe fn new_FindInfo_ref_0(__t: *mut FindInfo) -> Self { Self { __value_: __t } }
}

impl __Cr___tuple_leaf_0_usize_ref_0_6f980 {
    #[inline]
    pub unsafe fn new_usize_ref_0(__t: *const usize) -> Self { Self { __value_: __t } }
}

impl __Cr___tuple_leaf_0_string_ref_0_f8c4e {
    #[inline]
    pub unsafe fn __Cr_new_string_0_string_ref_373_0aa0c(__t: *mut string) -> Self { Self { __value_: __t } }
}

impl __Cr___tuple_leaf_0_usize_ref_0_0486f {
    #[inline]
    pub unsafe fn __Cr_new_usize_ref_0_usize_ref_373_57eee(__t: *mut usize) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_1_2418 {
    #[inline]
    pub unsafe fn new_NonIterableBitMask_u32_16_ref_0(__t: *mut NonIterableBitMask_u32_16) -> Self {
        Self { __value_: __t }
    }
}

impl __tuple_leaf_1_usize_ref_0 {
    #[inline]
    pub unsafe fn __Cr_new_usize_ref_0_usize_ref_373_77321(__t: *mut usize) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_FindInfo_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut FindInfo { (*this).__value_ }
}

impl __Cr___tuple_leaf_0_string_ref_0_f8c4e {
    #[inline]
    pub unsafe fn __Cr_get_02457(this: *mut Self) -> *mut string { (*this).__value_ }
}

impl __Cr___tuple_leaf_0_usize_ref_0_0486f {
    #[inline]
    pub unsafe fn __Cr_get_81deb(this: *mut Self) -> *mut usize { (*this).__value_ }
}

impl __tuple_leaf_1_2418 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut NonIterableBitMask_u32_16 { (*this).__value_ }
}

impl __tuple_leaf_1_usize_ref_0 {
    #[inline]
    pub unsafe fn __Cr_get_fa6fd(this: *mut Self) -> *mut usize { (*this).__value_ }
}

impl __Cr___tuple_leaf_0_usize_ref_0_6f980 {
    #[inline]
    pub unsafe fn get_const(this: *const Self) -> *const usize { (*this).__value_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __forward_args {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __from_tuple {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_38c1 {
    pub base___tuple_leaf_0_FindInfo_ref_0: __tuple_leaf_0_FindInfo_ref_0,
    pub base___tuple_leaf_1_2418: __tuple_leaf_1_2418,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_56d6 {
    pub base___tuple_leaf_0_usize_ref_0: __Cr___tuple_leaf_0_usize_ref_0_0486f,
    pub base___tuple_leaf_1___ignore_type_ref_0: __tuple_leaf_1___ignore_type_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_b185 {
    pub base___tuple_leaf_0_usize_ref_0: __Cr___tuple_leaf_0_usize_ref_0_0486f,
    pub base___tuple_leaf_1_usize_ref_0: __tuple_leaf_1_usize_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_cf74 {
    pub base: __Cr___tuple_leaf_0_string_ref_0_a892f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_cbb7 {
    pub base: __Cr___tuple_leaf_0_usize_ref_0_6f980,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_2414 {
    pub base: __Cr___tuple_leaf_0_string_ref_0_f8c4e,
}

impl __tuple_impl_38c1 {
    #[inline]
    pub unsafe fn new_FindInfo_ref_8afe(
        p1: __forward_args,
        __args: *mut FindInfo,
        __args_3: *mut NonIterableBitMask_u32_16,
    ) -> Self {
        Self {
            base___tuple_leaf_0_FindInfo_ref_0: __tuple_leaf_0_FindInfo_ref_0::new_FindInfo_ref_0(__args),
            base___tuple_leaf_1_2418: __tuple_leaf_1_2418::new_NonIterableBitMask_u32_16_ref_0(__args_3),
        }
    }
}

impl __tuple_impl_b185 {
    #[inline]
    pub unsafe fn __Cr_new_usize_ref_usize_ref___forward_args_usize_ref_usize_ref_496_9d537(
        p1: __forward_args,
        __args: *mut usize,
        __args_3: *mut usize,
    ) -> Self {
        Self {
            base___tuple_leaf_0_usize_ref_0:
                __Cr___tuple_leaf_0_usize_ref_0_0486f::__Cr_new_usize_ref_0_usize_ref_373_57eee(__args),
            base___tuple_leaf_1_usize_ref_0: __tuple_leaf_1_usize_ref_0::__Cr_new_usize_ref_0_usize_ref_373_77321(
                __args_3,
            ),
        }
    }
}

impl __tuple_impl_cbb7 {
    #[inline]
    pub unsafe fn new_usize_ref(p1: __forward_args, __args: *const usize) -> Self {
        Self { base: __Cr___tuple_leaf_0_usize_ref_0_6f980::new_usize_ref_0(__args) }
    }
}

impl __tuple_impl_2414 {
    #[inline]
    pub unsafe fn __Cr_new_string___forward_args_string_ref_496_bc187(p1: __forward_args, __args: *mut string) -> Self {
        Self { base: __Cr___tuple_leaf_0_string_ref_0_f8c4e::__Cr_new_string_0_string_ref_373_0aa0c(__args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_FindInfo_ref_e4d3 {
    pub __base_: __tuple_impl_38c1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_string_ref_3e9f0 {
    pub __base_: __tuple_impl_cf74,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_usize_ref {
    pub __base_: __tuple_impl_cbb7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_tuple_string_ref_7c4f5 {
    pub __base_: __tuple_impl_2414,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_usize_ref___ignore_type_ref {
    pub __base_: __tuple_impl_56d6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_usize_ref_usize_ref {
    pub __base_: __tuple_impl_b185,
}

impl tuple_FindInfo_ref_e4d3 {
    // tuple(const T&...) constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn new__And_0(__t: *mut FindInfo, __t_2: *mut NonIterableBitMask_u32_16) -> Self {
        Self { __base_: __tuple_impl_38c1::new_FindInfo_ref_8afe(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl tuple_usize_ref {
    #[inline]
    pub unsafe fn new__And_0(__t: *const usize) -> Self {
        Self { __base_: __tuple_impl_cbb7::new_usize_ref(__forward_args { _empty: 0 }, __t) }
    }
}

impl tuple_usize_ref_usize_ref {
    #[inline]
    pub unsafe fn __Cr_new__And_0_usize_ref_usize_ref_596_df891(__t: *mut usize, __t_2: *mut usize) -> Self {
        Self {
            __base_: __tuple_impl_b185::__Cr_new_usize_ref_usize_ref___forward_args_usize_ref_usize_ref_496_9d537(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl __Cr_tuple_string_ref_7c4f5 {
    #[inline]
    pub unsafe fn __Cr_new_string_0_string_ref_617_44141(__u: *mut string) -> Self {
        Self {
            __base_: __tuple_impl_2414::__Cr_new_string___forward_args_string_ref_496_bc187(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }
}

impl tuple_FindInfo_ref_e4d3 {
    #[inline]
    pub unsafe fn op_assign_FindInfo_aaee(this: *mut Self, __pair: *mut pair_FindInfo_687e) -> *mut Self {
        *get_0_FindInfo_ref_247f(this) = (*__pair).first;
        *get_1_FindInfo_ref_1860(this) = (*__pair).second;
        this
    }
}

impl tuple_usize_ref_usize_ref {
    #[inline]
    pub unsafe fn __Cr_op_assign_usize_usize_0_pair_usize_usize_ref_924_8fe7b(
        this: *mut Self,
        __pair: *mut pair_usize_usize,
    ) -> *mut Self {
        *get_0_usize_ref_usize_ref(this) = (*__pair).first;
        *get_1_usize_ref_usize_ref(this) = (*__pair).second;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple {
    pub _empty: u8,
}

#[inline]
pub unsafe fn get_0_FindInfo_ref_247f(__t: *mut tuple_FindInfo_ref_e4d3) -> *mut FindInfo {
    __tuple_leaf_0_FindInfo_ref_0::get(&raw mut (*__t).__base_.base___tuple_leaf_0_FindInfo_ref_0)
}

#[inline]
pub unsafe fn get_0_string_ref(__t: *mut __Cr_tuple_string_ref_7c4f5) -> *mut string {
    __Cr___tuple_leaf_0_string_ref_0_f8c4e::__Cr_get_02457(&raw mut (*__t).__base_.base)
}

#[inline]
pub unsafe fn get_0_usize_ref_usize_ref(__t: *mut tuple_usize_ref_usize_ref) -> *mut usize {
    __Cr___tuple_leaf_0_usize_ref_0_0486f::__Cr_get_81deb(&raw mut (*__t).__base_.base___tuple_leaf_0_usize_ref_0)
}

#[inline]
pub unsafe fn get_1_FindInfo_ref_1860(__t: *mut tuple_FindInfo_ref_e4d3) -> *mut NonIterableBitMask_u32_16 {
    __tuple_leaf_1_2418::get(&raw mut (*__t).__base_.base___tuple_leaf_1_2418)
}

#[inline]
pub unsafe fn get_1_usize_ref_usize_ref(__t: *mut tuple_usize_ref_usize_ref) -> *mut usize {
    __tuple_leaf_1_usize_ref_0::__Cr_get_fa6fd(&raw mut (*__t).__base_.base___tuple_leaf_1_usize_ref_0)
}

#[inline]
pub unsafe fn get_0_usize_ref(__t: *const tuple_usize_ref) -> *const usize {
    __Cr___tuple_leaf_0_usize_ref_0_6f980::get_const(&raw const (*__t).__base_.base)
}

#[inline]
pub unsafe fn tie_FindInfo_e5b3(__t: *mut FindInfo, __t_2: *mut NonIterableBitMask_u32_16) -> tuple_FindInfo_ref_e4d3 {
    tuple_FindInfo_ref_e4d3::new__And_0(__t, __t_2)
}

#[inline]
pub unsafe fn tie_const_usize(__t: *const usize) -> tuple_usize_ref { tuple_usize_ref::new__And_0(__t) }

#[inline]
pub unsafe fn tie_usize_usize(__t: *mut usize, __t_2: *mut usize) -> tuple_usize_ref_usize_ref {
    tuple_usize_ref_usize_ref::__Cr_new__And_0_usize_ref_usize_ref_596_df891(__t, __t_2)
}

#[inline]
pub unsafe fn forward_as_tuple() -> tuple { rt::zeroed!(tuple) }

#[inline]
pub unsafe fn forward_as_tuple_string(__t: *mut string) -> __Cr_tuple_string_ref_7c4f5 {
    __Cr_tuple_string_ref_7c4f5::__Cr_new_string_0_string_ref_617_44141(__t)
}
