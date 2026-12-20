// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find.h

use crate::lib::__algorithm::unwrap_iter::{
    __Cr___rewrap_iter_T_T_75_2e6a1, __Cr___rewrap_iter_T_T_75_3dc93, __Cr___rewrap_iter_T_T_75_4682f,
    __Cr___rewrap_iter_T_T_75_b84a3, __Cr___unwrap_iter_T_62_4b333, __Cr___unwrap_iter_T_62_5a597,
    __Cr___unwrap_iter_T_62_94129,
};
use crate::lib::__bit::countr::__countr_zero_usize;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__string::constexpr_c_functions::__constexpr_memchr;
use crate::lib::__utility::pair::{op_eq_pair_fn_void_ptr_ref, pair};
use crate::lib::cwchar::__constexpr_wmemchr;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
#[cfg(feature = "v8")]
use crate::include::v8_array_buffer::ArrayBuffer;
#[cfg(feature = "v8")]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::Local;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::{Global, PersistentBase};
#[cfg(feature = "v8")]
use crate::lib::__algorithm::find_if::{
    __Cr___find_if_T_T_Lambda_ref___identity_ref_26_2a10f, __Cr___find_if_T_T_Lambda_ref___identity_ref_26_568c3,
    __Cr___find_if_T_T_Lambda_ref___identity_ref_26_6657d, __Cr___find_if_T_T_Lambda_ref___identity_ref_26_7426f,
    __Cr___find_if_T_T_Lambda_ref___identity_ref_26_96885, __find_if_pair_fn_void_ptr_ptr, __find_if_string_ptr,
};
#[cfg(feature = "v8")]
use crate::lib::__bit::invert_if::{__invert_if_0_usize, __invert_if_1_usize};
#[cfg(feature = "v8")]
use crate::lib::__bit_reference::{__bit_iterator, __middle_mask_usize, __trailing_mask_usize, op_sub};
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::unique_ptr_DictionaryValue;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{MapRef, op_eq};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::objects::backing_store::BackingStore;

/// generic implementation
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___find_generic_T_T_T___identity_ref_51_a41f5(
    __first: *const u16,
    __last: *const u16,
    __value: *const u16,
    __proj: __identity,
) -> *const u16 {
    __Cr___find_if_T_T_Lambda_ref___identity_ref_26_2a10f(
        __first,
        __last,
        &mut __find_generic_Lambda::<*const u16, u16> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___find_generic_T_T_T___identity_ref_51_9754b<T: Copy>(
    __first: *const *const T,
    __last: *const *const T,
    __value: *const *const T,
    __proj: __identity,
) -> *const *const T {
    __Cr___find_if_T_T_Lambda_ref___identity_ref_26_7426f::<T>(
        __first,
        __last,
        &mut __find_generic_Lambda::<*const *const T, *const T> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___find_generic_T_T_T___identity_ref_51_efdeb<T: Copy>(
    __first: *mut *mut T,
    __last: *mut *mut T,
    __value: *const *mut T,
    __proj: __identity,
) -> *mut *mut T {
    __Cr___find_if_T_T_Lambda_ref___identity_ref_26_568c3::<T>(
        __first,
        __last,
        &mut __find_generic_Lambda::<*mut *mut T, *mut T> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___find_generic_T_T_T___identity_ref_51_020a3<T: Copy, U: Copy>(
    __first: *mut *mut T,
    __last: *mut *mut T,
    __value: *const *mut U,
    __proj: __identity,
) -> *mut *mut T {
    __Cr___find_if_T_T_Lambda_ref___identity_ref_26_96885::<T, U>(
        __first,
        __last,
        &mut __find_generic_Lambda::<*mut *mut T, *mut U> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_generic_pair_fn_void_ptr_ptr<T: Copy>(
    __first: *mut pair<Option<T>, *mut rt::c_void>,
    __last: *mut pair<Option<T>, *mut rt::c_void>,
    __value: *const pair<Option<T>, *mut rt::c_void>,
    __proj: __identity,
) -> *mut pair<Option<T>, *mut rt::c_void> {
    __find_if_pair_fn_void_ptr_ptr::<T>(
        __first,
        __last,
        &mut __find_generic_Lambda::<*mut pair<Option<T>, *mut rt::c_void>, pair<Option<T>, *mut rt::c_void>> {
            __value,
            _of: std::marker::PhantomData,
        },
        __proj,
    )
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __find_generic_string_ptr<const N: usize>(
    __first: *mut basic_string<i8>,
    __last: *mut basic_string<i8>,
    __value: *const [i8; N],
    __proj: __identity,
) -> *mut basic_string<i8> {
    __find_if_string_ptr::<N>(
        __first,
        __last,
        &mut __find_generic_Lambda::<*mut basic_string<i8>, [i8; N]> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___find_generic_T_T_T___identity_ref_51_f15cb<T: Copy>(
    __first: *mut Global<T>,
    __last: *mut Global<T>,
    __value: *const Local<T>,
    __proj: __identity,
) -> *mut Global<T> {
    __Cr___find_if_T_T_Lambda_ref___identity_ref_26_6657d::<T>(
        __first,
        __last,
        &mut __find_generic_Lambda::<*mut Global<T>, Local<T>> { __value, _of: std::marker::PhantomData },
        __proj,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_Lambda<_Iter, _Tp> {
    pub __value: *const _Tp,
    pub _of: std::marker::PhantomData<_Iter>,
}

pub type __find_generic_string_view_ptr_1e0d_Lambda =
    __find_generic_Lambda<*mut basic_string_view<i8, char_traits_i8>, basic_string_view<i8, char_traits_i8>>;

pub type __find_generic_const_i8_ptr_ptr_62c5_Lambda =
    __find_generic_Lambda<*const *const i8, basic_string_view<i8, char_traits_i8>>;

pub type __find_generic_a23b_Lambda =
    __find_generic_Lambda<*const basic_string_view<i8, char_traits_i8>, basic_string_view<i8, char_traits_i8>>;

#[cfg(feature = "v8")]
pub type __find_generic_288f_Lambda =
    __find_generic_Lambda<*mut pair<String16, unique_ptr_DictionaryValue>, pair<String16, unique_ptr_DictionaryValue>>;

#[cfg(feature = "shell")]
pub type __find_generic_ac3d_Lambda = __find_generic_Lambda<*mut Global<ArrayBuffer>, Local<ArrayBuffer>>;

#[cfg(feature = "testing")]
pub type __find_generic_2fd1_Lambda = __find_generic_Lambda<*mut Global<Context>, Local<Context>>;

pub type __find_generic_const_string_ptr_6678_Lambda = __find_generic_Lambda<*const basic_string<i8>, basic_string<i8>>;

pub type __find_generic_string_ptr_acbf_Lambda = __find_generic_Lambda<*mut basic_string<i8>, basic_string<i8>>;

pub type __find_generic_const_i8_ptr_ptr_09ec_Lambda = __find_generic_Lambda<*const *const i8, basic_string<i8>>;

pub type __find_generic_6c43_Lambda =
    __find_generic_Lambda<*const basic_string_view<i8, char_traits_i8>, basic_string<i8>>;

#[cfg(feature = "v8")]
pub type __find_generic_715b_Lambda = __find_generic_Lambda<*mut shared_ptr<BackingStore>, shared_ptr<BackingStore>>;

pub type __find_generic_string_ptr_c788_Lambda = __find_generic_Lambda<*mut basic_string<i8>, [i8; 15]>;

pub type __find_generic_string_ptr_718b_Lambda = __find_generic_Lambda<*mut basic_string<i8>, [i8; 16]>;

pub type __find_generic_string_ptr_c46d_Lambda = __find_generic_Lambda<*mut basic_string<i8>, [i8; 19]>;

pub type __find_generic_string_ptr_c901_Lambda = __find_generic_Lambda<*mut basic_string<i8>, [i8; 21]>;

pub type __find_generic_const_string_ptr_7c73_Lambda = __find_generic_Lambda<*const basic_string<i8>, [i8; 21]>;

pub type __find_generic_string_ptr_d51e_Lambda = __find_generic_Lambda<*mut basic_string<i8>, [i8; 23]>;

pub type __find_generic_string_ptr_d4dd_Lambda = __find_generic_Lambda<*mut basic_string<i8>, [i8; 24]>;

pub type __find_generic_string_ptr_c8b6_Lambda = __find_generic_Lambda<*mut basic_string<i8>, [i8; 29]>;

pub type __find_generic_string_ptr_85bc_Lambda = __find_generic_Lambda<*mut basic_string<i8>, [i8; 43]>;

impl __find_generic_Lambda<*const u16, u16> {
    #[inline]
    pub unsafe fn __Cr_call_T_const_55_4f299(this: *const Self, __val: u16) -> bool { __val == *(*this).__value }
}

impl<_Iter: Copy, T: Copy> __find_generic_Lambda<_Iter, *const T> {
    #[inline]
    pub unsafe fn __Cr_call_T_const_55_d7eff(this: *const Self, __val: *const T) -> bool { __val == *(*this).__value }

    #[inline]
    pub unsafe fn __Cr_call_T_const_55_895ef(this: *const Self, __val: *mut T) -> bool {
        __val as *const T == *(*this).__value
    }
}

impl<_Iter: Copy> __find_generic_Lambda<_Iter, basic_string_view<i8, char_traits_i8>> {
    #[inline]
    pub unsafe fn call_string_view_ref_const_55(
        this: *const Self,
        __val: basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        op_eq_i8_char_traits_i8_1(__val, *(*this).__value)
    }
}

impl<_Iter: Copy> __find_generic_Lambda<_Iter, usize> {
    #[inline]
    pub unsafe fn call_usize_ref(this: *const Self, __val: usize) -> bool { __val == *(*this).__value }
}

#[cfg(feature = "v8")]
impl<_Iter: Copy> __find_generic_Lambda<_Iter, MapRef> {
    #[inline]
    pub unsafe fn call_MapRef_ref(this: *const Self, __val: MapRef) -> bool {
        op_eq(__val.base.base, (*(*this).__value).base.base)
    }
}

impl<_Iter: Copy, T: Copy> __find_generic_Lambda<_Iter, *mut T> {
    #[inline]
    pub unsafe fn __Cr_call_T_const_55_e8459(this: *const Self, __val: *mut T) -> bool { __val == *(*this).__value }
}

impl<T: Copy, U: Copy> __find_generic_Lambda<*mut *mut T, *mut U> {
    #[inline]
    pub unsafe fn __Cr_call_T_const_55_39be7(this: *const Self, __val: *mut T) -> bool {
        __val == *(*this).__value as *mut T
    }
}

impl<T: Copy> __find_generic_Lambda<*mut pair<Option<T>, *mut rt::c_void>, pair<Option<T>, *mut rt::c_void>> {
    #[inline]
    pub unsafe fn call_pair_fn_void_ptr_ref(this: *const Self, __val: pair<Option<T>, *mut rt::c_void>) -> bool {
        op_eq_pair_fn_void_ptr_ref::<T>(__val, *(*this).__value)
    }
}

impl<const N: usize> __find_generic_Lambda<*mut basic_string<i8>, [i8; N]> {
    #[inline]
    pub unsafe fn call_string_ref_const_55(this: *const Self, __val: *mut basic_string<i8>) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8(__val, (*this).__value as *const i8)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __find_generic_Lambda<*mut Global<T>, Local<T>> {
    #[inline]
    pub unsafe fn __Cr_call_T_const_55_2cb4b(this: *const Self, __val: *mut Global<T>) -> bool {
        PersistentBase::<T>::op_eq_125(__val as *const PersistentBase<T>, (*this).__value)
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __find_BasePage_ptr_ptr<T: Copy>(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __value: *const *mut T,
    __proj: __identity,
) -> *mut *mut BasePage {
    __Cr___find_generic_T_T_T___identity_ref_51_020a3::<BasePage, T>(__first, __last, __value, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_pair_fn_void_ptr_ptr<T: Copy>(
    __first: *mut pair<Option<T>, *mut rt::c_void>,
    __last: *mut pair<Option<T>, *mut rt::c_void>,
    __value: *const pair<Option<T>, *mut rt::c_void>,
    __proj: __identity,
) -> *mut pair<Option<T>, *mut rt::c_void> {
    __find_generic_pair_fn_void_ptr_ptr::<T>(__first, __last, __value, __proj)
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __find_string_ptr<const N: usize>(
    __first: *mut basic_string<i8>,
    __last: *mut basic_string<i8>,
    __value: *const [i8; N],
    __proj: __identity,
) -> *mut basic_string<i8> {
    __find_generic_string_ptr::<N>(__first, __last, __value, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find<T: Copy>(
    __first: *mut Global<T>,
    __last: *mut Global<T>,
    __value: *const Local<T>,
    __proj: __identity,
) -> *mut Global<T> {
    __Cr___find_generic_T_T_T___identity_ref_51_f15cb::<T>(__first, __last, __value, __proj)
}

/// trivially equality comparable implementations
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___find_T_T_T___identity_ref_123_b0853<T: Copy>(
    __first: *const *const T,
    __last: *const *const T,
    __value: *const *const T,
    p4: __identity,
) -> *const *const T {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let proj = rt::room!(__identity);
    __Cr___find_generic_T_T_T___identity_ref_51_9754b::<T>(__first, __last, __value, proj)
}

#[inline]
pub unsafe fn __Cr___find_T_T_T___identity_ref_123_b4a03<_Tp: Copy>(
    __first: *const _Tp,
    __last: *const _Tp,
    __value: _Tp,
    p4: __identity,
) -> *const _Tp {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let ret_ = __constexpr_wmemchr::<_Tp>(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __Cr___find_T_T_T___identity_ref_123_a9817<_Tp: Copy>(
    __first: *const _Tp,
    __last: *const _Tp,
    __value: _Tp,
    p4: __identity,
) -> *const _Tp {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let ret_ = __constexpr_memchr::<_Tp>(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___find_T_T_T___identity_ref_123_c40a9<T: Copy>(
    __first: *mut *mut T,
    __last: *mut *mut T,
    __value: *const *mut T,
    p4: __identity,
) -> *mut *mut T {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let proj = rt::room!(__identity);
    __Cr___find_generic_T_T_T___identity_ref_51_efdeb::<T>(__first, __last, __value, proj)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __find_void_ptr_ptr<T: Copy>(
    __first: *mut *mut rt::c_void,
    __last: *mut *mut rt::c_void,
    __value: *const *mut T,
    p4: __identity,
) -> *mut *mut rt::c_void {
    // wmemchr is very slow on apple platforms - we can do significantly better on our own.
    // TODO: Remove this special-case once Apple's wmemchr is fixed.
    let proj = rt::room!(__identity);
    __Cr___find_generic_T_T_T___identity_ref_51_020a3::<rt::c_void, T>(__first, __last, __value, proj)
}

/// __bit_iterator implementation
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___find_bool_T_usize_169_511c5<_Cp: Copy>(
    mut __first: __bit_iterator<_Cp, true>,
    mut __n: usize,
) -> __bit_iterator<_Cp, true> {
    let bits_per_word: i32 = 64;
    // do first partial word
    if __first.__ctz_ != 0 {
        let clz_f = (bits_per_word as u32).wrapping_sub(__first.__ctz_) as usize;
        let dn = clz_f.min(__n);
        let m = __middle_mask_usize(clz_f.wrapping_sub(dn) as u32, __first.__ctz_);
        let b = __invert_if_1_usize(*__first.__seg_) & m;
        if b != 0 {
            return <__bit_iterator<_Cp, true>>::new(__first.__seg_, __countr_zero_usize(b) as u32);
        }
        if __n == dn {
            return __first.__Cr_op_add_isize_const_30cd3(__n as isize);
        }
        __n = __n.wrapping_sub(dn);
        __first.__seg_ = __first.__seg_.add(1);
    }
    // do middle whole words
    while __n >= bits_per_word as usize {
        let b_2 = __invert_if_1_usize(*__first.__seg_);
        if b_2 != 0 {
            return <__bit_iterator<_Cp, true>>::new(__first.__seg_, __countr_zero_usize(b_2) as u32);
        }
        __first.__seg_ = __first.__seg_.add(1);
        __n = __n.wrapping_sub(bits_per_word as usize);
    }
    // do last partial word
    if __n > 0 {
        let m_2 = __trailing_mask_usize((bits_per_word as usize).wrapping_sub(__n) as u32);
        let b_3 = __invert_if_1_usize(*__first.__seg_) & m_2;
        if b_3 != 0 {
            return <__bit_iterator<_Cp, true>>::new(__first.__seg_, __countr_zero_usize(b_3) as u32);
        }
    }
    <__bit_iterator<_Cp, true>>::new(__first.__seg_, __n as u32)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___find_bool_T_usize_169_7801d<_Cp: Copy>(
    mut __first: __bit_iterator<_Cp, true>,
    mut __n: usize,
) -> __bit_iterator<_Cp, true> {
    let bits_per_word: i32 = 64;
    // do first partial word
    if __first.__ctz_ != 0 {
        let clz_f = (bits_per_word as u32).wrapping_sub(__first.__ctz_) as usize;
        let dn = clz_f.min(__n);
        let m = __middle_mask_usize(clz_f.wrapping_sub(dn) as u32, __first.__ctz_);
        let b = __invert_if_0_usize(*__first.__seg_) & m;
        if b != 0 {
            return <__bit_iterator<_Cp, true>>::new(__first.__seg_, __countr_zero_usize(b) as u32);
        }
        if __n == dn {
            return __first.__Cr_op_add_isize_const_30cd3(__n as isize);
        }
        __n = __n.wrapping_sub(dn);
        __first.__seg_ = __first.__seg_.add(1);
    }
    // do middle whole words
    while __n >= bits_per_word as usize {
        let b_2 = __invert_if_0_usize(*__first.__seg_);
        if b_2 != 0 {
            return <__bit_iterator<_Cp, true>>::new(__first.__seg_, __countr_zero_usize(b_2) as u32);
        }
        __first.__seg_ = __first.__seg_.add(1);
        __n = __n.wrapping_sub(bits_per_word as usize);
    }
    // do last partial word
    if __n > 0 {
        let m_2 = __trailing_mask_usize((bits_per_word as usize).wrapping_sub(__n) as u32);
        let b_3 = __invert_if_0_usize(*__first.__seg_) & m_2;
        if b_3 != 0 {
            return <__bit_iterator<_Cp, true>>::new(__first.__seg_, __countr_zero_usize(b_3) as u32);
        }
    }
    <__bit_iterator<_Cp, true>>::new(__first.__seg_, __n as u32)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __find_bool_ref<_Cp: Copy>(
    __first: __bit_iterator<_Cp, true>,
    __last: __bit_iterator<_Cp, true>,
    __value: bool,
    p4: __identity,
) -> __bit_iterator<_Cp, true> {
    if __value {
        return __Cr___find_bool_T_usize_169_7801d::<_Cp>(__first, op_sub::<_Cp>(__last, __first) as usize);
    }
    __Cr___find_bool_T_usize_169_511c5::<_Cp>(__first, op_sub::<_Cp>(__last, __first) as usize)
}

/// public API
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn find_bool_ref<T: Copy>(
    __first: __bit_iterator<T, true>,
    __last: __bit_iterator<T, true>,
    __value: bool,
) -> __bit_iterator<T, true> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_2e6a1::<__bit_iterator<T, true>>(
        __first,
        __find_bool_ref::<T>(
            __Cr___unwrap_iter_T_62_4b333::<__bit_iterator<T, true>>(__first),
            __Cr___unwrap_iter_T_62_4b333::<__bit_iterator<T, true>>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn __Cr_find_T_T_T_232_6855b(
    __first: __wrap_iter<*const u32>,
    __last: __wrap_iter<*const u32>,
    __value: u32,
) -> __wrap_iter<*const u32> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_4682f::<u32>(
        __first,
        __Cr___find_T_T_T___identity_ref_123_b4a03::<u32>(
            __Cr___unwrap_iter_T_62_94129::<*const u32>(__first),
            __Cr___unwrap_iter_T_62_94129::<*const u32>(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn __Cr_find_T_T_T_232_cd1c3<_Tp: Copy>(
    __first: __wrap_iter<*const _Tp>,
    __last: __wrap_iter<*const _Tp>,
    __value: _Tp,
) -> __wrap_iter<*const _Tp> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_4682f::<_Tp>(
        __first,
        __Cr___find_T_T_T___identity_ref_123_a9817::<_Tp>(
            __Cr___unwrap_iter_T_62_94129::<*const _Tp>(__first),
            __Cr___unwrap_iter_T_62_94129::<*const _Tp>(__last),
            __value,
            proj,
        ),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_find_T_T_T_232_a6d55<T: Copy>(
    __first: __wrap_iter<*mut *mut T>,
    __last: __wrap_iter<*mut *mut T>,
    __value: *const *mut T,
) -> __wrap_iter<*mut *mut T> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_b84a3::<*mut T>(
        __first,
        __Cr___find_T_T_T___identity_ref_123_c40a9::<T>(
            __Cr___unwrap_iter_T_62_94129::<*mut *mut T>(__first),
            __Cr___unwrap_iter_T_62_94129::<*mut *mut T>(__last),
            __value,
            proj,
        ),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn find___wrap_iter_BasePage_ptr_ptr<T: Copy>(
    __first: __wrap_iter<*mut *mut BasePage>,
    __last: __wrap_iter<*mut *mut BasePage>,
    __value: *const *mut T,
) -> __wrap_iter<*mut *mut BasePage> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_b84a3::<*mut BasePage>(
        __first,
        __find_BasePage_ptr_ptr::<T>(
            __Cr___unwrap_iter_T_62_94129::<*mut *mut BasePage>(__first),
            __Cr___unwrap_iter_T_62_94129::<*mut *mut BasePage>(__last),
            __value,
            proj,
        ),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn find___wrap_iter_pair_fn_void_ptr_ptr<T: Copy>(
    __first: __wrap_iter<*mut pair<Option<T>, *mut rt::c_void>>,
    __last: __wrap_iter<*mut pair<Option<T>, *mut rt::c_void>>,
    __value: *const pair<Option<T>, *mut rt::c_void>,
) -> __wrap_iter<*mut pair<Option<T>, *mut rt::c_void>> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_b84a3::<pair<Option<T>, *mut rt::c_void>>(
        __first,
        __find_pair_fn_void_ptr_ptr::<T>(
            __Cr___unwrap_iter_T_62_94129::<*mut pair<Option<T>, *mut rt::c_void>>(__first),
            __Cr___unwrap_iter_T_62_94129::<*mut pair<Option<T>, *mut rt::c_void>>(__last),
            __value,
            proj,
        ),
    )
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn find___wrap_iter_string_ptr<const N: usize>(
    __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
    __value: *const [i8; N],
) -> __wrap_iter<*mut basic_string<i8>> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_b84a3::<basic_string<i8>>(
        __first,
        __find_string_ptr::<N>(
            __Cr___unwrap_iter_T_62_94129::<*mut basic_string<i8>>(__first),
            __Cr___unwrap_iter_T_62_94129::<*mut basic_string<i8>>(__last),
            __value,
            proj,
        ),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_find_T_T_T_232_bfb45<T: Copy>(
    __first: __wrap_iter<*mut Global<T>>,
    __last: __wrap_iter<*mut Global<T>>,
    __value: *const Local<T>,
) -> __wrap_iter<*mut Global<T>> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_b84a3::<Global<T>>(
        __first,
        __find::<T>(
            __Cr___unwrap_iter_T_62_94129::<*mut Global<T>>(__first),
            __Cr___unwrap_iter_T_62_94129::<*mut Global<T>>(__last),
            __value,
            proj,
        ),
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn find___wrap_iter_void_ptr_ptr<T: Copy>(
    __first: __wrap_iter<*mut *mut rt::c_void>,
    __last: __wrap_iter<*mut *mut rt::c_void>,
    __value: *const *mut T,
) -> __wrap_iter<*mut *mut rt::c_void> {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_b84a3::<*mut rt::c_void>(
        __first,
        __find_void_ptr_ptr::<T>(
            __Cr___unwrap_iter_T_62_94129::<*mut *mut rt::c_void>(__first),
            __Cr___unwrap_iter_T_62_94129::<*mut *mut rt::c_void>(__last),
            __value,
            proj,
        ),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_find_T_T_T_232_68ed5<T: Copy>(
    __first: *mut *mut T,
    __last: *mut *mut T,
    __value: *const *mut T,
) -> *mut *mut T {
    let proj = rt::room!(__identity);
    __Cr___rewrap_iter_T_T_75_3dc93::<*mut T>(
        __first,
        __Cr___find_T_T_T___identity_ref_123_c40a9::<T>(
            __Cr___unwrap_iter_T_62_5a597::<*mut *mut T>(__first),
            __Cr___unwrap_iter_T_62_5a597::<*mut *mut T>(__last),
            __value,
            proj,
        ),
    )
}
