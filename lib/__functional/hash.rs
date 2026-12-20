//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/hash.h

use crate::imports::__hash_memory;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_hash_1c9ed<A0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<A0>,
}

impl<A0: Copy> __Cr_hash_1c9ed<A0> {
    #[inline]
    pub unsafe fn call(self, __v: A0) -> usize {
        let mut u = rt::room::<hash_call_Union<A0>>();
        u.__t = __v;
        __hash_memory(&raw mut u as *const rt::c_void, size_of::<hash_call_Union<A0>>())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_call_Union<A0> {
    pub __t: A0,
}

impl<A0: Copy> hash_call_Union<A0> {
    #[inline(always)]
    pub unsafe fn __a(&self) -> *mut usize { &raw const self.__t as *mut usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___hash_impl_f4add<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

impl __Cr___hash_impl_f4add<i32> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_call_T_const_14ba7(self, __v: i32) -> usize {
        __Cr___hash_impl_caa6d::<i32> { _empty: 0, _of: std::marker::PhantomData }.call_i32(__v)
    }
}

impl __Cr___hash_impl_f4add<u32> {
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn __Cr_call_T_const_d430f(self, __v: u32) -> usize {
        __Cr___hash_impl_caa6d::<u32> { _empty: 0, _of: std::marker::PhantomData }.call_u32(__v)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___hash_impl_caa6d<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

impl<_Tp: Copy> __Cr___hash_impl_caa6d<_Tp> {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

impl __Cr___hash_impl_caa6d<usize> {
    #[inline]
    pub unsafe fn call_usize(self, __v: usize) -> usize { __v }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_hash_27b25<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

impl<_Tp: Copy> __Cr_hash_27b25<_Tp> {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self {
        __Cr___hash_impl_caa6d::<_Tp>::op_assign(
            this as *mut __Cr___hash_impl_caa6d<_Tp>,
            __Cr___hash_impl_caa6d::<_Tp> { _empty: 0, _of: std::marker::PhantomData },
        );
        this
    }
}
