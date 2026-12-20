// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/array

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_local_handle::Local_Value;
use crate::include::v8_persistent_handle::Global_Object;
use crate::src::copies::lib::__utility::integer_sequence::{
    integer_sequence_usize_0_1, integer_sequence_usize_0_1_2, integer_sequence_usize_0_1_2_3,
    integer_sequence_usize_0_1_2_3_4_5, integer_sequence_usize_0_1_2_3_4_5_6_7_8_9,
};
use crate::src::copies::lib::array::{array_i8_30, array_i8_64};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_1000 {
    pub __elems_: [i8; 1000],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_16 {
    pub __elems_: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_200 {
    pub __elems_: [i8; 200],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_i8_221 {
    pub __elems_: [i8; 221],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_array_i8_16_100 {
    pub __elems_: [array_i8_16; 100],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_u8_1024 {
    pub __elems_: [u8; 1024],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Global_Object_10 {
    pub __elems_: [Global_Object; 10],
}

impl rt::Destroy for array_Global_Object_10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut array_Global_Object_10) { array_Global_Object_10::dtor(this) }
}

impl array_Global_Object_10 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { __elems_: [rt::zeroed!(Global_Object); 10] };
        rt::construct_array(&raw mut this.__elems_ as *mut Global_Object, 10usize, |e_1| *e_1 = Global_Object::new());
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { rt::destroy_array(&raw mut (*this).__elems_ as *mut Global_Object, 10usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Local_Value_10 {
    pub __elems_: [Local_Value; 10],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Local_Value_2 {
    pub __elems_: [Local_Value; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Local_Value_3 {
    pub __elems_: [Local_Value; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Local_Value_4 {
    pub __elems_: [Local_Value; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_Local_Value_6 {
    pub __elems_: [Local_Value; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_void_ptr_255 {
    pub __elems_: [*mut rt::c_void; 255],
}

impl array_Local_Value_3 {
    // capacity:
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 3 }
}

impl array_i8_64 {
    // element access:
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut i8 {
        rt::check!(
            __n < 64,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut i8).add(__n)
    }
}

impl array_array_i8_16_100 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut array_i8_16 {
        rt::check!(
            __n < 100,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut array_i8_16).add(__n)
    }
}

impl array_Global_Object_10 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut Global_Object {
        rt::check!(
            __n < 10,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut Global_Object).add(__n)
    }
}

impl array_void_ptr_255 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const *mut rt::c_void {
        rt::check!(
            __n < 255,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const *mut rt::c_void).add(__n)
    }
}

impl array_i8_1000 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_16 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_200 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_221 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_i8_30 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { &raw mut (*this).__elems_ as *mut i8 }
}

impl array_u8_1024 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u8 { &raw mut (*this).__elems_ as *mut u8 }
}

impl array_Local_Value_10 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Local_Value { &raw mut (*this).__elems_ as *mut Local_Value }
}

impl array_Local_Value_2 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Local_Value { &raw mut (*this).__elems_ as *mut Local_Value }
}

impl array_Local_Value_3 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Local_Value { &raw mut (*this).__elems_ as *mut Local_Value }
}

impl array_Local_Value_4 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Local_Value { &raw mut (*this).__elems_ as *mut Local_Value }
}

impl array_Local_Value_6 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Local_Value { &raw mut (*this).__elems_ as *mut Local_Value }
}

impl array_void_ptr_255 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut rt::c_void { &raw mut (*this).__elems_ as *mut *mut rt::c_void }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_Local_Value_10_0_d0f6(
    __arr: *mut [Local_Value; 10],
    p2: integer_sequence_usize_0_1_2_3_4_5_6_7_8_9,
) -> array_Local_Value_10 {
    array_Local_Value_10 {
        __elems_: [
            (*__arr)[0],
            (*__arr)[1],
            (*__arr)[2],
            (*__arr)[3],
            (*__arr)[4],
            (*__arr)[5],
            (*__arr)[6],
            (*__arr)[7],
            (*__arr)[8],
            (*__arr)[9],
        ],
    }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_Local_Value_2_0_1(
    __arr: *mut [Local_Value; 2],
    p2: integer_sequence_usize_0_1,
) -> array_Local_Value_2 {
    array_Local_Value_2 { __elems_: [(*__arr)[0], (*__arr)[1]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_Local_Value_3_0_1_2(
    __arr: *mut [Local_Value; 3],
    p2: integer_sequence_usize_0_1_2,
) -> array_Local_Value_3 {
    array_Local_Value_3 { __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_Local_Value_4_0_1_2_3(
    __arr: *mut [Local_Value; 4],
    p2: integer_sequence_usize_0_1_2_3,
) -> array_Local_Value_4 {
    array_Local_Value_4 { __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_Local_Value_6_0_1_2_3_4_5(
    __arr: *mut [Local_Value; 6],
    p2: integer_sequence_usize_0_1_2_3_4_5,
) -> array_Local_Value_6 {
    array_Local_Value_6 { __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3], (*__arr)[4], (*__arr)[5]] }
}

#[inline]
pub unsafe fn to_array_Local_Value_10(__arr: *mut [Local_Value; 10]) -> array_Local_Value_10 {
    __to_array_rvalue_impl_Local_Value_10_0_d0f6(__arr, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5_6_7_8_9))
}

#[inline]
pub unsafe fn to_array_Local_Value_2(__arr: *mut [Local_Value; 2]) -> array_Local_Value_2 {
    __to_array_rvalue_impl_Local_Value_2_0_1(__arr, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline]
pub unsafe fn to_array_Local_Value_3(__arr: *mut [Local_Value; 3]) -> array_Local_Value_3 {
    __to_array_rvalue_impl_Local_Value_3_0_1_2(__arr, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn to_array_Local_Value_4(__arr: *mut [Local_Value; 4]) -> array_Local_Value_4 {
    __to_array_rvalue_impl_Local_Value_4_0_1_2_3(__arr, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn to_array_Local_Value_6(__arr: *mut [Local_Value; 6]) -> array_Local_Value_6 {
    __to_array_rvalue_impl_Local_Value_6_0_1_2_3_4_5(__arr, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5))
}
