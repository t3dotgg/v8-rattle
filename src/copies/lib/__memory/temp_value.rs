//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/temp_value.h

use crate::include::v8_inspector::V8InspectorSession_Inspectable;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::temp_value::__temp_value;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_Inspectable_231ba;
use crate::lib::__utility::pair::pair_span_const_u8_f2cd;
use crate::src::wasm::wasm_debug::DebugInfoImpl_CachedDebuggingCode;

impl rt::Destroy for __temp_value<pair_span_const_u8_f2cd> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value<pair_span_const_u8_f2cd>) {
        __temp_value::<pair_span_const_u8_f2cd>::__Cr_dtor_701c0(this)
    }
}

impl rt::Destroy for __temp_value<__Cr_unique_ptr_Inspectable_231ba> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value<__Cr_unique_ptr_Inspectable_231ba>) {
        __temp_value::<__Cr_unique_ptr_Inspectable_231ba>::__Cr_dtor_682fa(this)
    }
}

impl rt::Destroy for __temp_value<DebugInfoImpl_CachedDebuggingCode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value<DebugInfoImpl_CachedDebuggingCode>) {
        __temp_value::<DebugInfoImpl_CachedDebuggingCode>::__Cr_dtor_e6551(this)
    }
}

impl __temp_value<pair_span_const_u8_f2cd> {
    #[inline]
    pub unsafe fn ctor_0724(
        this: *mut Self,
        __alloc: *mut allocator<pair_span_const_u8_f2cd>,
        __args: *mut pair_span_const_u8_f2cd,
    ) {
        (*this).__a = __alloc;
        allocator_traits::<allocator<pair_span_const_u8_f2cd>>::__Cr_construct_T_T_T_361_f184f(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_701c0(this: *mut Self) {
        allocator_traits::<allocator<pair_span_const_u8_f2cd>>::destroy_1010(*(*this).__a, Self::__addr(this));
    }
}

impl __temp_value<__Cr_unique_ptr_Inspectable_231ba> {
    #[inline]
    pub unsafe fn ctor_unique_ptr_Inspectable(
        this: *mut Self,
        __alloc: *mut allocator<__Cr_unique_ptr_Inspectable_231ba>,
        __args: *mut __Cr_unique_ptr_Inspectable_231ba,
    ) {
        (*this).__a = __alloc;
        allocator_traits::<allocator<__Cr_unique_ptr_Inspectable_231ba>>::__Cr_construct_T_T_T_361_827cb::<
            V8InspectorSession_Inspectable,
        >(*(*this).__a, Self::__addr(this), __args);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_682fa(this: *mut Self) {
        allocator_traits::<allocator<__Cr_unique_ptr_Inspectable_231ba>>::destroy_unique_ptr_Inspectable_0(
            *(*this).__a,
            Self::__addr(this),
        );
    }
}

impl __temp_value<u8> {
    #[inline]
    pub unsafe fn ctor_u16_ref(this: *mut Self, __alloc: *mut allocator<u8>, __args: u16) {
        (*this).__a = __alloc;
        allocator_traits::<allocator<u8>>::construct_u8_u16_ref_0(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value<DebugInfoImpl_CachedDebuggingCode> {
    #[inline]
    pub unsafe fn ctor_CachedDebuggingCode(
        this: *mut Self,
        __alloc: *mut allocator<DebugInfoImpl_CachedDebuggingCode>,
        __args: *mut DebugInfoImpl_CachedDebuggingCode,
    ) {
        (*this).__a = __alloc;
        allocator_traits::<allocator<DebugInfoImpl_CachedDebuggingCode>>::construct_3108(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e6551(this: *mut Self) {
        allocator_traits::<allocator<DebugInfoImpl_CachedDebuggingCode>>::destroy_CachedDebuggingCode_0(
            *(*this).__a,
            Self::__addr(this),
        );
    }
}
