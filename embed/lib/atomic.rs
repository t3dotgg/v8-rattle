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

impl AtomicBaseFalse<Option<unsafe extern "C" fn()>, CxxAtomicBaseImplFn> {
    #[inline]
    pub unsafe fn store_fn(&self, __d: Option<unsafe extern "C" fn()>, __m: memory_order) {
        __cxx_atomic_store_fn(self.__a.p().cast(), __d, __m);
    }

    #[inline]
    pub unsafe fn load_fn(&self, __m: memory_order) -> Option<unsafe extern "C" fn()> {
        __cxx_atomic_load_fn(self.__a.p().cast(), __m)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicPtr<_Tp, T> {
    pub base: AtomicBaseFalse<_Tp, T>,
    pub _of: PhantomData<_Tp>,
}

rt::derives!([_Tp: Copy, T: Copy] AtomicPtr<_Tp, T>, base: AtomicBaseFalse<_Tp, T>);

pub type AtomicPtrI32 =
    AtomicPtr<Ptr<atomic<i32, __atomic_base<i32>>>, __cxx_atomic_base_impl<Ptr<atomic<i32, __atomic_base<i32>>>>>;

pub type AtomicPtrFn = AtomicPtr<
    Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>,
    __cxx_atomic_base_impl<Option<unsafe fn(*mut OptionalStringBasicString, string_view, *const Cord)>>,
>;

pub type AtomicPtrMemoryRange = AtomicPtr<
    Ptr<vector<MemoryRange, allocator<MemoryRange>>>,
    __cxx_atomic_base_impl<Ptr<vector<MemoryRange, allocator<MemoryRange>>>>,
>;

pub type AtomicPtrFn_2 = AtomicPtr<
    Option<unsafe fn(LogSeverity, *const i8, i32, *const string)>,
    __cxx_atomic_base_impl<Option<unsafe fn(LogSeverity, *const i8, i32, *const string)>>,
>;

pub type AtomicPtrFn_3 =
    AtomicPtr<Option<unsafe fn(*const i8, usize)>, __cxx_atomic_base_impl<Option<unsafe fn(*const i8, usize)>>>;

impl<T: Copy> AtomicPtr<Ptr<T>, __cxx_atomic_base_impl<Ptr<T>>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: AtomicBaseFalse::new_2(), _of: PhantomData } }

    #[inline]
    pub unsafe fn assign(&self, __d: Ptr<T>) -> Ptr<T> {
        self.store(__d, MEMORY_ORDER_SEQ_CST);
        __d
    }
}

impl<_Tp: Copy> AtomicPtr<_Tp, __cxx_atomic_base_impl<_Tp>> {
    #[inline]
    pub unsafe fn from_value(__d: _Tp) -> Self {
        Self { base: AtomicBaseFalse::<_Tp, __cxx_atomic_base_impl<_Tp>>::from_value(__d), _of: PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CxxAtomicBaseImplFn {
    pub __a_value: Option<unsafe extern "C" fn()>,
}

pub unsafe fn __cxx_atomic_store_fn(
    __a: Ptr<CxxAtomicBaseImplFn>,
    __val: Option<unsafe extern "C" fn()>,
    __order: memory_order,
) {
    rt::atomic_store(__a.__a_value.p(), __val, __order as i32);
}

pub unsafe fn __cxx_atomic_load_fn(
    __a: Ptr<CxxAtomicBaseImplFn>,
    __order: memory_order,
) -> Option<unsafe extern "C" fn()> {
    rt::atomic_load(__a.__a_value.p(), __order as i32)
}
