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
// From third_party/libc++/src/include/__atomic/atomic.h, third_party/libc++/src/include/__atomic/atomic_ref.h, third_party/libc++/src/include/__atomic/support/c11.h

use std::marker::PhantomData;
use crate::lib::atomic::{
    AtomicBaseFalse, MEMORY_ORDER_SEQ_CST, __atomic_base, __atomic_ref_base, __cxx_atomic_base_impl, __cxx_atomic_impl,
    __to_gcc_failure_order, __to_gcc_order, atomic, atomic_2, atomic_ref, memory_order,
};
use crate::src::wasm::well_known_imports::WellKnownImport;
use rt::{Place as _, Ptr, Text as _};

impl AtomicBaseFalse<bool, __cxx_atomic_base_impl<bool>> {
    #[inline]
    pub unsafe fn new_bool() -> Self { Self { __a: __cxx_atomic_impl::new(false), _of: PhantomData } }
}

impl AtomicBaseFalse<i32, __cxx_atomic_base_impl<i32>> {
    #[inline]
    pub unsafe fn new_i32() -> Self { Self { __a: __cxx_atomic_impl::new(0), _of: PhantomData } }
}

impl AtomicBaseFalse<u8, __cxx_atomic_base_impl<u8>> {
    #[inline]
    pub unsafe fn new_u8() -> Self { Self { __a: __cxx_atomic_impl::new(0), _of: PhantomData } }
}

impl AtomicBaseFalse<u32, __cxx_atomic_base_impl<u32>> {
    #[inline]
    pub unsafe fn new_u32() -> Self { Self { __a: __cxx_atomic_impl::new(0), _of: PhantomData } }
}

impl AtomicBaseFalse<WellKnownImport, __cxx_atomic_base_impl<WellKnownImport>> {
    #[inline]
    pub unsafe fn new_well_known_import() -> Self {
        Self { __a: __cxx_atomic_impl::new(WellKnownImport::Uninstantiated), _of: PhantomData }
    }
}

impl __atomic_base<isize> {
    #[inline]
    pub unsafe fn fetch_xor(&self, __op: isize, __m: memory_order) -> isize {
        __cxx_atomic_fetch_xor(self.__a.p().cast(), __op, __m)
    }
}

impl __atomic_base<i32> {
    #[inline]
    pub unsafe fn post_inc(&self, p1: i32) -> i32 { self.fetch_add(1, MEMORY_ORDER_SEQ_CST) }

    #[inline]
    pub unsafe fn inc(&self) -> i32 { self.fetch_add(1, MEMORY_ORDER_SEQ_CST).wrapping_add(1) }

    #[inline]
    pub unsafe fn dec(&self) -> i32 { self.fetch_sub(1, MEMORY_ORDER_SEQ_CST).wrapping_sub(1) }
}

impl __atomic_base<u32> {
    #[inline]
    pub unsafe fn post_inc(&self, p1: i32) -> u32 { self.fetch_add(1, MEMORY_ORDER_SEQ_CST) }

    #[inline]
    pub unsafe fn inc(&self) -> u32 { self.fetch_add(1, MEMORY_ORDER_SEQ_CST).wrapping_add(1) }
}

impl __atomic_base<usize> {
    #[inline]
    pub unsafe fn post_inc(&self, p1: i32) -> usize { self.fetch_add(1, MEMORY_ORDER_SEQ_CST) }

    #[inline]
    pub unsafe fn post_dec(&self, p1: i32) -> usize { self.fetch_sub(1, MEMORY_ORDER_SEQ_CST) }

    #[inline]
    pub unsafe fn inc(&self) -> usize { self.fetch_add(1, MEMORY_ORDER_SEQ_CST).wrapping_add(1) }

    #[inline]
    pub unsafe fn dec(&self) -> usize { self.fetch_sub(1, MEMORY_ORDER_SEQ_CST).wrapping_sub(1) }

    #[inline]
    pub unsafe fn add_assign(&self, __op: usize) -> usize {
        self.fetch_add(__op, MEMORY_ORDER_SEQ_CST).wrapping_add(__op)
    }

    #[inline]
    pub unsafe fn sub_assign(&self, __op: usize) -> usize {
        self.fetch_sub(__op, MEMORY_ORDER_SEQ_CST).wrapping_sub(__op)
    }
}

impl __atomic_base<u8> {
    #[inline]
    pub unsafe fn bitand_assign(&self, __op: u8) -> u8 { self.fetch_and(__op, MEMORY_ORDER_SEQ_CST) & __op }

    #[inline]
    pub unsafe fn bitor_assign(&self, __op: u8) -> u8 { self.fetch_or(__op, MEMORY_ORDER_SEQ_CST) | __op }
}

impl atomic_2<f64> {
    #[inline]
    pub unsafe fn new(__d: f64) -> Self { Self { base: AtomicBaseFalse::from_value(__d) } }
}

pub unsafe fn atomic_store(__o: Ptr<atomic<isize, __atomic_base<isize>>>, __d: isize) {
    __o.store(__d, MEMORY_ORDER_SEQ_CST);
}

pub unsafe fn atomic_load(__o: Ptr<atomic<isize, __atomic_base<isize>>>) -> isize { __o.load(MEMORY_ORDER_SEQ_CST) }

pub unsafe fn atomic_load_explicit(__o: Ptr<atomic<usize, __atomic_base<usize>>>, __m: memory_order) -> usize {
    __o.load(__m)
}

pub unsafe fn atomic_exchange(__o: Ptr<atomic<isize, __atomic_base<isize>>>, __d: isize) -> isize {
    __o.exchange(__d, MEMORY_ORDER_SEQ_CST)
}

pub unsafe fn atomic_compare_exchange_strong(
    __o: Ptr<atomic<usize, __atomic_base<usize>>>,
    __e: Ptr<usize>,
    __d: usize,
) -> bool {
    __o.compare_exchange_strong(__e, __d, MEMORY_ORDER_SEQ_CST)
}

pub unsafe fn atomic_fetch_add(__o: Ptr<atomic<isize, __atomic_base<isize>>>, __op: isize) -> isize {
    __o.fetch_add(__op, MEMORY_ORDER_SEQ_CST)
}

pub unsafe fn atomic_fetch_sub(__o: Ptr<atomic<isize, __atomic_base<isize>>>, __op: isize) -> isize {
    __o.fetch_sub(__op, MEMORY_ORDER_SEQ_CST)
}

pub unsafe fn atomic_fetch_and(__o: Ptr<atomic<isize, __atomic_base<isize>>>, __op: isize) -> isize {
    __o.fetch_and(__op, MEMORY_ORDER_SEQ_CST)
}

pub unsafe fn atomic_fetch_or(__o: Ptr<atomic<isize, __atomic_base<isize>>>, __op: isize) -> isize {
    __o.fetch_or(__op, MEMORY_ORDER_SEQ_CST)
}

pub unsafe fn atomic_fetch_xor(__o: Ptr<atomic<isize, __atomic_base<isize>>>, __op: isize) -> isize {
    __o.fetch_xor(__op, MEMORY_ORDER_SEQ_CST)
}

impl __atomic_ref_base<u16> {
    #[inline]
    pub unsafe fn __compare_exchange(
        __ptr: Ptr<u16>,
        __expected: Ptr<u16>,
        __desired: Ptr<u16>,
        __is_weak: bool,
        __success: i32,
        __failure: i32,
    ) -> bool {
        // NOLINT(readability-simplify-boolean-expr)
        rt::atomic_compare_exchange_strong(__ptr, __expected, *__desired, __success, __failure)
    }

    #[inline(always)]
    pub unsafe fn store(this: Self, __desired: u16, __order: memory_order) {
        rt::atomic_store(this.__ptr, __desired, __to_gcc_order(__order))
    }

    #[inline(always)]
    pub unsafe fn load(this: Self, __order: memory_order) -> u16 {
        rt::atomic_load(this.__ptr, __to_gcc_order(__order))
    }

    #[inline]
    pub unsafe fn compare_exchange_strong(
        self,
        __expected: Ptr<u16>,
        mut __desired: u16,
        __order: memory_order,
    ) -> bool {
        Self::__compare_exchange(
            self.__ptr,
            __expected,
            __desired.p(),
            false,
            __to_gcc_order(__order),
            __to_gcc_failure_order(__order),
        )
    }
}

impl __atomic_ref_base<u8> {
    #[inline(always)]
    pub unsafe fn store(this: Self, __desired: u8, __order: memory_order) {
        rt::atomic_store(this.__ptr, __desired, __to_gcc_order(__order))
    }

    #[inline(always)]
    pub unsafe fn load(this: Self, __order: memory_order) -> u8 { rt::atomic_load(this.__ptr, __to_gcc_order(__order)) }
}

impl __atomic_ref_base<u32> {
    #[inline(always)]
    pub unsafe fn store(this: Self, __desired: u32, __order: memory_order) {
        rt::atomic_store(this.__ptr, __desired, __to_gcc_order(__order))
    }
}

impl __atomic_ref_base<usize> {
    #[inline(always)]
    pub unsafe fn store(this: Self, __desired: usize, __order: memory_order) {
        rt::atomic_store(this.__ptr, __desired, __to_gcc_order(__order))
    }
}

impl atomic_ref<i32> {
    #[inline]
    pub unsafe fn fetch_add(self, __arg: i32, __order: memory_order) -> i32 {
        rt::atomic_fetch_add(self.__ptr, __arg, __to_gcc_order(__order))
    }
}

impl atomic_ref<isize> {
    #[inline]
    pub unsafe fn fetch_add(self, __arg: isize, __order: memory_order) -> isize {
        rt::atomic_fetch_add(self.__ptr, __arg, __to_gcc_order(__order))
    }

    #[inline]
    pub unsafe fn fetch_or(self, __arg: isize, __order: memory_order) -> isize {
        rt::atomic_fetch_or(self.__ptr, __arg, __to_gcc_order(__order))
    }
}

pub unsafe fn __cxx_atomic_fetch_add_isize(
    __a: Ptr<__cxx_atomic_base_impl<isize>>,
    __delta: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_fetch_add(__a.__a_value.p(), __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_add_u32(
    __a: Ptr<__cxx_atomic_base_impl<u32>>,
    __delta: u32,
    __order: memory_order,
) -> u32 {
    rt::atomic_fetch_add(__a.__a_value.p(), __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_sub_isize(
    __a: Ptr<__cxx_atomic_base_impl<isize>>,
    __delta: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_fetch_sub(__a.__a_value.p(), __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_sub_u32(
    __a: Ptr<__cxx_atomic_base_impl<u32>>,
    __delta: u32,
    __order: memory_order,
) -> u32 {
    rt::atomic_fetch_sub(__a.__a_value.p(), __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_and_isize(
    __a: Ptr<__cxx_atomic_base_impl<isize>>,
    __pattern: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_fetch_and(__a.__a_value.p(), __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_and_u8(
    __a: Ptr<__cxx_atomic_base_impl<u8>>,
    __pattern: u8,
    __order: memory_order,
) -> u8 {
    rt::atomic_fetch_and(__a.__a_value.p(), __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_and_u32(
    __a: Ptr<__cxx_atomic_base_impl<u32>>,
    __pattern: u32,
    __order: memory_order,
) -> u32 {
    rt::atomic_fetch_and(__a.__a_value.p(), __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_or_isize(
    __a: Ptr<__cxx_atomic_base_impl<isize>>,
    __pattern: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_fetch_or(__a.__a_value.p(), __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_or_u8(
    __a: Ptr<__cxx_atomic_base_impl<u8>>,
    __pattern: u8,
    __order: memory_order,
) -> u8 {
    rt::atomic_fetch_or(__a.__a_value.p(), __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_or_u32(
    __a: Ptr<__cxx_atomic_base_impl<u32>>,
    __pattern: u32,
    __order: memory_order,
) -> u32 {
    rt::atomic_fetch_or(__a.__a_value.p(), __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_xor(
    __a: Ptr<__cxx_atomic_base_impl<isize>>,
    __pattern: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_fetch_xor(__a.__a_value.p(), __pattern, __order as i32)
}
