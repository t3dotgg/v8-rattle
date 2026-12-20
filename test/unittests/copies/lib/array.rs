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
use crate::lib::array::{Array0, Array0_3, ArrayStringView1, array};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::UniquePtrU8ArrayU8;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::{IntegerSequence0_2_2, IntegerSequence0_2_5, IntegerSequenceUsize, integer_sequence_3};
use crate::src::codegen::machine_type::MachineType;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial;
use crate::test_::unittests::heap::local_heap_unittest::GCEpilogue;

impl array<UniquePtrU8ArrayU8, 17> {
    #[inline]
    pub unsafe fn construct_u8(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).__elems as *mut UniquePtrU8ArrayU8,
            rt::len(&raw const (*this).__elems),
            |e_1| *e_1 = UniquePtrU8ArrayU8::new(),
        );
    }
}

impl array<GCEpilogue, 3> {
    #[inline]
    pub unsafe fn construct_gc_epilogue(this: *mut Self) {
        rt::construct_array(&raw mut (*this).__elems as *mut GCEpilogue, rt::len(&raw const (*this).__elems), |e_1| {
            GCEpilogue::construct(e_1)
        });
    }
}

impl Array0<MachineType, 2> {
    /// iterators:
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut MachineType> {
        __wrap_iter::<*mut MachineType>::with_x(Self::data(this))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter<*mut MachineType> {
        __wrap_iter::<*mut MachineType>::with_x(Self::data(this))
    }

    /// element access:
    #[inline]
    pub unsafe fn index(this: *mut Self, p1: usize) -> *mut MachineType {
        __libcpp_verbose_abort(c"%s".as_ptr(), c"array:428: libc++ Hardening assertion false failed: cannot call array<T, 0>::operator[] on a zero-sized array\n".as_ptr());
    }
}

impl Array0_3<WasmValue, 20> {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut WasmValue> {
        __wrap_iter::<*mut WasmValue>::with_x(Self::data(this))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter<*mut WasmValue> {
        __wrap_iter::<*mut WasmValue>::with_x(Self::data(this))
    }
}

impl Array0_3<NonTrivial, 8> {
    /// capacity:
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_1(
    __arr: *const [basic_string_view<i8, CharTraitsI8>; 1],
    p2: IntegerSequenceUsize,
) -> ArrayStringView1 {
    ArrayStringView1 { __elems: [(*__arr)[0]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_19(__arr: *mut [u8; 19], p2: IntegerSequence0_2_5<usize>) -> array<u8, 19> {
    array::<u8, 19> {
        __elems: [
            (*__arr)[0],
            (*__arr)[1],
            (*__arr)[2],
            (*__arr)[3],
            (*__arr)[4],
            (*__arr)[5],
            (*__arr)[6],
            (*__arr)[7],
            (*__arr)[8],
            (*__arr)[9],
            (*__arr)[10],
            (*__arr)[11],
            (*__arr)[12],
            (*__arr)[13],
            (*__arr)[14],
            (*__arr)[15],
            (*__arr)[16],
            (*__arr)[17],
            (*__arr)[18],
        ],
    }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_5(__arr: *mut [u8; 5], p2: integer_sequence_3<usize>) -> array<u8, 5> {
    array::<u8, 5> { __elems: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3], (*__arr)[4]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_7(__arr: *mut [u8; 7], p2: IntegerSequence0_2_2<usize>) -> array<u8, 7> {
    array::<u8, 7> {
        __elems: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3], (*__arr)[4], (*__arr)[5], (*__arr)[6]],
    }
}

#[inline]
pub unsafe fn to_array_19(__arr: *mut [u8; 19]) -> array<u8, 19> {
    __to_array_rvalue_impl_19(__arr, rt::zeroed!(IntegerSequence0_2_5<usize>))
}

#[inline]
pub unsafe fn to_array_7(__arr: *mut [u8; 7]) -> array<u8, 7> {
    __to_array_rvalue_impl_7(__arr, rt::zeroed!(IntegerSequence0_2_2<usize>))
}
