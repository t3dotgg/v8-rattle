//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//                        Kokkos v. 4.0
//       Copyright (2022) National Technology & Engineering
//               Solutions of Sandia, LLC (NTESS).
//
// Under the terms of Contract DE-NA0003525 with NTESS,
// the U.S. Government retains certain rights in this software.
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/atomic.h, third_party/libc++/src/include/__atomic/atomic_flag.h, third_party/libc++/src/include/__atomic/atomic_ref.h, third_party/libc++/src/include/__atomic/clear_padding.h, third_party/libc++/src/include/__atomic/fence.h, third_party/libc++/src/include/__atomic/memory_order.h, third_party/libc++/src/include/__atomic/support.h, third_party/libc++/src/include/__atomic/support/c11.h, third_party/libc++/src/include/__atomic/to_gcc_order.h
// What libv8.so has in another form than lib/atomic.rs, or alone.

use super::*;

impl __atomic_base<Option<unsafe extern "C" fn()>, CxxAtomicBaseImplFn> {
    #[inline]
    pub unsafe fn store_fn(this: *mut Self, __d: Option<unsafe extern "C" fn()>, __m: memory_order) {
        __cxx_atomic_store_fn(&raw mut (*this).__a as *mut CxxAtomicBaseImplFn, __d, __m);
    }

    #[inline]
    pub unsafe fn load_fn(this: *const Self, __m: memory_order) -> Option<unsafe extern "C" fn()> {
        __cxx_atomic_load_fn(&raw mut (*(this as *mut Self)).__a as *const CxxAtomicBaseImplFn, __m)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicPtr<_Tp, T> {
    pub base: __atomic_base<_Tp, T>,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type AtomicPtrI32 =
    AtomicPtr<*mut atomic<i32, AtomicBaseTrue<i32>>, __cxx_atomic_base_impl<*mut atomic<i32, AtomicBaseTrue<i32>>>>;

pub type AtomicPtrFn = AtomicPtr<
    Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>,
    __cxx_atomic_base_impl<Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>>,
>;

pub type AtomicPtrMemoryRange = AtomicPtr<
    *mut vector<MemoryRange, allocator<MemoryRange>>,
    __cxx_atomic_base_impl<*mut vector<MemoryRange, allocator<MemoryRange>>>,
>;

pub type AtomicPtrFn_2 = AtomicPtr<
    Option<unsafe fn(LogSeverity, *const i8, i32, *const string)>,
    __cxx_atomic_base_impl<Option<unsafe fn(LogSeverity, *const i8, i32, *const string)>>,
>;

pub type AtomicPtrFn_3 =
    AtomicPtr<Option<unsafe fn(*const i8, usize)>, __cxx_atomic_base_impl<Option<unsafe fn(*const i8, usize)>>>;

impl<_Tp: Copy> AtomicPtr<_Tp, __cxx_atomic_base_impl<_Tp>> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        __atomic_base<_Tp, __cxx_atomic_base_impl<_Tp>>: New_4,
    {
        Self { base: <__atomic_base<_Tp, __cxx_atomic_base_impl<_Tp>> as New_4>::new(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_d(__d: _Tp) -> Self {
        Self { base: __atomic_base::<_Tp, __cxx_atomic_base_impl<_Tp>>::from_d(__d), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __d: _Tp) -> _Tp {
        __atomic_base::<_Tp, __cxx_atomic_base_impl<_Tp>>::store(
            this as *mut __atomic_base<_Tp, __cxx_atomic_base_impl<_Tp>>,
            __d,
            MEMORY_ORDER_SEQ_CST,
        );
        __d
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CxxAtomicBaseImplFn {
    pub __a_value: Option<unsafe extern "C" fn()>,
}

pub unsafe fn __cxx_atomic_store_fn(
    __a: *mut CxxAtomicBaseImplFn,
    __val: Option<unsafe extern "C" fn()>,
    __order: memory_order,
) {
    rt::atomic_store(&raw mut (*__a).__a_value, __val, __order as i32);
}

pub unsafe fn __cxx_atomic_load_fn(
    __a: *const CxxAtomicBaseImplFn,
    __order: memory_order,
) -> Option<unsafe extern "C" fn()> {
    rt::atomic_load(&raw const (*__a).__a_value, __order as i32)
}
