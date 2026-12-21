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

use crate::imports::__libcpp_verbose_abort;
use crate::lib::array::{array, array_0, array_0_3, array_17};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray};
use crate::lib::utility::{integer_sequence_19, integer_sequence_7};
use crate::src::codegen::machine_type::MachineType;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::unittests::copies::base::small_vector_unittest::NonTrivial;
use crate::test_::unittests::heap::local_heap_unittest::GCEpilogue;
use rt::{Place as _, Ptr, Text as _};

impl array_17 {
    #[inline]
    pub unsafe fn construct_u8(&self) {
        rt::construct_array(
            self.__elems.p().cast::<UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>>(),
            rt::len(self.__elems.p()),
            |e_1| *e_1.m() = UniquePtrArray::<DefaultDeleteArray<[u8; 0]>, u8>::new(),
        );
    }
}

impl array<GCEpilogue, 3> {
    #[inline]
    pub unsafe fn construct_gc_epilogue(&self) {
        rt::construct_array(self.__elems.p().cast::<GCEpilogue>(), rt::len(self.__elems.p()), |e_1| e_1.construct());
    }
}

impl array_0<MachineType, 2> {
    /// iterators:
    #[inline]
    pub unsafe fn begin_mut(&self) -> __wrap_iter<Ptr<MachineType>> { __wrap_iter::with_value(self.data_mut()) }

    #[inline]
    pub unsafe fn end_mut(&self) -> __wrap_iter<Ptr<MachineType>> { __wrap_iter::with_value(self.data_mut()) }

    /// element access:
    #[inline]
    pub unsafe fn index_mut(&self, p1: usize) -> Ptr<MachineType> {
        __libcpp_verbose_abort(c"%s".as_ptr(), c"array:428: libc++ Hardening assertion false failed: cannot call array<T, 0>::operator[] on a zero-sized array\n".as_ptr() as *mut i8);
    }
}

impl array_0_3<WasmValue, 20> {
    #[inline]
    pub unsafe fn begin(&self) -> __wrap_iter<Ptr<WasmValue>> { __wrap_iter::with_value(self.data()) }

    #[inline]
    pub unsafe fn end(&self) -> __wrap_iter<Ptr<WasmValue>> { __wrap_iter::with_value(self.data()) }
}

impl array_0_3<NonTrivial, 8> {
    /// capacity:
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_19(__arr: Ptr<[u8; 19]>, p2: integer_sequence_19<usize>) -> array<u8, 19> {
    array::<u8, 19> {
        __elems: [
            __arr[0], __arr[1], __arr[2], __arr[3], __arr[4], __arr[5], __arr[6], __arr[7], __arr[8], __arr[9],
            __arr[10], __arr[11], __arr[12], __arr[13], __arr[14], __arr[15], __arr[16], __arr[17], __arr[18],
        ],
    }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_7(__arr: Ptr<[u8; 7]>, p2: integer_sequence_7<usize>) -> array<u8, 7> {
    array::<u8, 7> { __elems: [__arr[0], __arr[1], __arr[2], __arr[3], __arr[4], __arr[5], __arr[6]] }
}

#[inline]
pub unsafe fn to_array_19(__arr: Ptr<[u8; 19]>) -> array<u8, 19> {
    __to_array_rvalue_impl_19(__arr, rt::zeroed!(integer_sequence_19<usize>))
}

#[inline]
pub unsafe fn to_array_7(__arr: Ptr<[u8; 7]>) -> array<u8, 7> {
    __to_array_rvalue_impl_7(__arr, rt::zeroed!(integer_sequence_7<usize>))
}
