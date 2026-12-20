//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/fill.h

use crate::lib::__algorithm::fill_n::{
    __Cr___fill_n_T_i32_T_39_6e8cf, __Cr___fill_n_T_isize_T_39_69c9f, __Cr___fill_n_T_isize_T_39_d75cd,
};
use crate::lib::__iterator::wrap_iter::{__Cr_op_sub_T_T_218_cf9af, __wrap_iter};
use crate::src::copies::lib::__algorithm::fill_n::{
    __fill_n_5f3d, __fill_n___wrap_iter_u8_ptr_isize_i32_0, __fill_n_u8_ptr_isize_i32_0, __fill_n_usize_ptr_isize_i32_0,
};
use crate::src::heap::cppgc_internal::free_list::FreeList_Entry;
use crate::src::objects::slots::{UnalignedSlot, internal_op_sub_T_T_030b3, internal_op_sub_T_T_db621};

#[inline]
pub unsafe fn __Cr___fill_T_T_T_51_045a3<_Tp: Copy>(
    __first: *mut _Tp,
    __last: *mut _Tp,
    __value: *const _Tp,
) -> *mut _Tp {
    __Cr___fill_n_T_isize_T_39_d75cd::<_Tp>(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __Cr___fill_T_T_T_51_e5091<_Tp: Copy>(
    __first: __wrap_iter<*mut _Tp>,
    __last: __wrap_iter<*mut _Tp>,
    __value: *const _Tp,
) -> __wrap_iter<*mut _Tp> {
    __Cr___fill_n_T_isize_T_39_69c9f::<_Tp>(__first, __Cr_op_sub_T_T_218_cf9af::<_Tp>(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_410e(
    __first: __wrap_iter<*mut *mut FreeList_Entry>,
    __last: __wrap_iter<*mut *mut FreeList_Entry>,
    __value: *const *mut rt::c_void,
) -> __wrap_iter<*mut *mut FreeList_Entry> {
    __fill_n_5f3d(__first, __Cr_op_sub_T_T_218_cf9af::<*mut FreeList_Entry>(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill___wrap_iter_u8_ptr_i32_0(
    __first: __wrap_iter<*mut u8>,
    __last: __wrap_iter<*mut u8>,
    __value: *const i32,
) -> __wrap_iter<*mut u8> {
    __fill_n___wrap_iter_u8_ptr_isize_i32_0(__first, __Cr_op_sub_T_T_218_cf9af::<u8>(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_u8_ptr_i32_0(__first: *mut u8, __last: *mut u8, __value: *const i32) -> *mut u8 {
    __fill_n_u8_ptr_isize_i32_0(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __fill_usize_ptr_i32_0(__first: *mut usize, __last: *mut usize, __value: *const i32) -> *mut usize {
    __fill_n_usize_ptr_isize_i32_0(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn __Cr___fill_T_T_T_51_91d2d<_Tp: Copy, const N: usize>(
    __first: UnalignedSlot<_Tp>,
    __last: UnalignedSlot<_Tp>,
    __value: *const _Tp,
) -> UnalignedSlot<_Tp> {
    __Cr___fill_n_T_i32_T_39_6e8cf::<_Tp, N>(__first, internal_op_sub_T_T_db621::<_Tp>(__last, __first), __value)
}

#[inline]
pub unsafe fn __Cr___fill_T_T_T_51_34961<_Tp: Copy, const N: usize>(
    __first: UnalignedSlot<_Tp>,
    __last: UnalignedSlot<_Tp>,
    __value: *const _Tp,
) -> UnalignedSlot<_Tp> {
    __Cr___fill_n_T_i32_T_39_6e8cf::<_Tp, N>(__first, internal_op_sub_T_T_030b3::<_Tp>(__last, __first), __value)
}

#[inline]
pub unsafe fn __Cr_fill_T_T_T_57_ecb6f<_Tp: Copy>(__first: *mut _Tp, __last: *mut _Tp, __value: *const _Tp) {
    __Cr___fill_T_T_T_51_045a3::<_Tp>(__first, __last, __value);
}

#[inline]
pub unsafe fn __Cr_fill_T_T_T_57_2509d<_Tp: Copy>(
    __first: __wrap_iter<*mut _Tp>,
    __last: __wrap_iter<*mut _Tp>,
    __value: *const _Tp,
) {
    __Cr___fill_T_T_T_51_e5091::<_Tp>(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_78a7(
    __first: __wrap_iter<*mut *mut FreeList_Entry>,
    __last: __wrap_iter<*mut *mut FreeList_Entry>,
    __value: *const *mut rt::c_void,
) {
    __fill_410e(__first, __last, __value);
}

#[inline]
pub unsafe fn fill___wrap_iter_u8_ptr_i32(
    __first: __wrap_iter<*mut u8>,
    __last: __wrap_iter<*mut u8>,
    __value: *const i32,
) {
    __fill___wrap_iter_u8_ptr_i32_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_u8_ptr_i32(__first: *mut u8, __last: *mut u8, __value: *const i32) {
    __fill_u8_ptr_i32_0(__first, __last, __value);
}

#[inline]
pub unsafe fn fill_usize_ptr_i32(__first: *mut usize, __last: *mut usize, __value: *const i32) {
    __fill_usize_ptr_i32_0(__first, __last, __value);
}

#[inline]
pub unsafe fn __Cr_fill_T_T_T_57_e7e0f<_Tp: Copy, const N: usize>(
    __first: UnalignedSlot<_Tp>,
    __last: UnalignedSlot<_Tp>,
    __value: *const _Tp,
) {
    __Cr___fill_T_T_T_51_91d2d::<_Tp, N>(__first, __last, __value);
}

#[inline]
pub unsafe fn __Cr_fill_T_T_T_57_88c2b<_Tp: Copy, const N: usize>(
    __first: UnalignedSlot<_Tp>,
    __last: UnalignedSlot<_Tp>,
    __value: *const _Tp,
) {
    __Cr___fill_T_T_T_51_34961::<_Tp, N>(__first, __last, __value);
}
