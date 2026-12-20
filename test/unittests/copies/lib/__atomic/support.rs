//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/support.h

pub mod c11;

use crate::include::v8_unwinder::MemoryRange;
use crate::lib::third_party::abseil_cpp::absl::flags::internal::flag::MaskedPointer;
use crate::test_::unittests::copies::lib::__atomic::support::c11::{
    __Cr___cxx_atomic_base_impl_fn_549ab, __Cr___cxx_atomic_base_impl_fn_7ba8d, __Cr___cxx_atomic_base_impl_fn_e92cf,
    __cxx_atomic_base_impl_CompressedPointer, __cxx_atomic_base_impl_MaskedPointer,
    __cxx_atomic_base_impl_MemoryRange_ptr, __cxx_atomic_base_impl_RawPointer, __cxx_atomic_base_impl_State_ptr,
};
use crate::third_party::re2::src::re2::dfa::DFA_State;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_MaskedPointer {
    pub base: __cxx_atomic_base_impl_MaskedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_CompressedPointer {
    pub base: __cxx_atomic_base_impl_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_RawPointer {
    pub base: __cxx_atomic_base_impl_RawPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_State_ptr {
    pub base: __cxx_atomic_base_impl_State_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __cxx_atomic_impl_MemoryRange_ptr {
    pub base: __cxx_atomic_base_impl_MemoryRange_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_fn_acf02 {
    pub base: __Cr___cxx_atomic_base_impl_fn_e92cf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_fn_df2fd {
    pub base: __Cr___cxx_atomic_base_impl_fn_549ab,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___cxx_atomic_impl_fn_df35f {
    pub base: __Cr___cxx_atomic_base_impl_fn_7ba8d,
}

impl __cxx_atomic_impl_MaskedPointer {
    #[inline]
    pub unsafe fn new(__value: MaskedPointer) -> Self {
        Self { base: __cxx_atomic_base_impl_MaskedPointer::new(__value) }
    }
}

impl __cxx_atomic_impl_State_ptr {
    #[inline]
    pub unsafe fn new(__value: *mut DFA_State) -> Self { Self { base: __cxx_atomic_base_impl_State_ptr::new(__value) } }
}

impl __cxx_atomic_impl_MemoryRange_ptr {
    #[inline]
    pub unsafe fn new(__value: *mut MemoryRange) -> Self {
        Self { base: __cxx_atomic_base_impl_MemoryRange_ptr::new(__value) }
    }
}
