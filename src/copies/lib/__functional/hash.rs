//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/hash.h

use crate::include::v8_platform::TracingController_TraceStateObserver;
use crate::lib::__functional::hash::{__Cr___hash_impl_caa6d, __Cr___hash_impl_f4add, __Cr_hash_1c9ed, __Cr_hash_27b25};
use crate::src::objects::instance_type::InstanceType;
use crate::src::regexp::regexp_bytecodes::Bytecode;
use crate::src::wasm::wasm_code_manager::NativeModule;

impl __Cr_hash_1c9ed<*mut TracingController_TraceStateObserver> {
    #[inline]
    pub unsafe fn op_assign_hash_TraceStateObserver_ptr_ref(this: *mut Self, p1: Self) -> *mut Self { this }
}

impl __Cr_hash_1c9ed<*mut NativeModule> {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

impl __Cr___hash_impl_f4add<i32> {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

impl __Cr___hash_impl_f4add<InstanceType> {
    #[inline]
    pub unsafe fn call_InstanceType(self, __v: InstanceType) -> usize {
        __Cr___hash_impl_caa6d::<u16> { _empty: 0, _of: std::marker::PhantomData }.call_u16(__v)
    }
}

impl __Cr___hash_impl_f4add<Bytecode> {
    #[inline]
    pub unsafe fn call_Bytecode(self, __v: Bytecode) -> usize {
        __Cr___hash_impl_caa6d::<u8> { _empty: 0, _of: std::marker::PhantomData }.call(__v)
    }
}

impl __Cr___hash_impl_caa6d<bool> {
    #[inline]
    pub unsafe fn call_bool(self, __v: bool) -> usize { __v as usize }
}

impl __Cr___hash_impl_caa6d<i32> {
    #[inline]
    pub unsafe fn call_i32(self, __v: i32) -> usize { __v as usize }
}

impl __Cr___hash_impl_caa6d<u8> {
    #[inline]
    pub unsafe fn call(self, __v: u8) -> usize { __v as usize }
}

impl __Cr___hash_impl_caa6d<u32> {
    #[inline]
    pub unsafe fn call_u32(self, __v: u32) -> usize { __v as usize }
}

impl __Cr___hash_impl_caa6d<u16> {
    #[inline]
    pub unsafe fn call_u16(self, __v: u16) -> usize { __v as usize }
}

impl __Cr_hash_27b25<i32> {
    #[inline]
    pub unsafe fn op_assign_hash_Builtin_ref(this: *mut Self, p1: Self) -> *mut Self {
        __Cr___hash_impl_f4add::<i32>::op_assign(
            this as *mut __Cr___hash_impl_f4add<i32>,
            __Cr___hash_impl_f4add::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        this
    }
}
