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

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::cppgc::member::BasicMember_df47;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::unique_ptr::unique_ptr_u8_array;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::integer_sequence::{
    __Cr_integer_sequence_092f5, __Cr_integer_sequence_67d9b, __Cr_integer_sequence_703dd, integer_sequence_usize_0,
};
use crate::lib::array::{
    __Cr_array_389e5, __Cr_array_8103f, __Cr_array_b7f31, array_DirectHandle_Map_7, array_string_view_1,
};
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::machine_type::MachineType;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::map::Map;
use crate::src::regexp::regexp_ast::CharacterRange;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::heap::local_heap_unittest::GCEpilogue;

impl __Cr_array_b7f31<BasicMember_df47, 16> {
    #[inline]
    pub unsafe fn __Cr_new_a987a() -> Self {
        Self {
            __elems_: {
                rt::local!(v_1, [BasicMember_df47; 16]);
                rt::construct_array(v_1 as *mut BasicMember_df47, rt::len(v_1), |e_2| {
                    *e_2 = BasicMember_df47::internal_new_0c6a5()
                });
                *v_1
            },
        }
    }
}

impl __Cr_array_b7f31<unique_ptr_u8_array, 17> {
    #[inline]
    pub unsafe fn __Cr_ctor_7ae34(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).__elems_ as *mut unique_ptr_u8_array,
            rt::len(&raw const (*this).__elems_),
            |e_1| *e_1 = unique_ptr_u8_array::__Cr_new_435_2f58f(),
        );
    }
}

impl __Cr_array_b7f31<GCEpilogue, 3> {
    #[inline]
    pub unsafe fn __Cr_ctor_2059c(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).__elems_ as *mut GCEpilogue,
            rt::len(&raw const (*this).__elems_),
            |e_1| GCEpilogue::ctor(e_1),
        );
    }
}

impl array_DirectHandle_Map_7 {
    #[inline]
    pub unsafe fn __Cr_new_a448e() -> Self {
        Self {
            __elems_: {
                rt::local!(v_1, [DirectHandle<Map>; 7]);
                rt::construct_array(v_1 as *mut DirectHandle<Map>, rt::len(v_1), |e_2| {
                    *e_2 = DirectHandle::<Map>::new()
                });
                *v_1
            },
        }
    }
}

impl __Cr_array_b7f31<CharacterRange, 1> {
    #[inline]
    pub unsafe fn __Cr_new_cf022() -> Self {
        Self {
            __elems_: {
                let mut v_1 = rt::room!([CharacterRange; 1]);
                rt::construct_array(&raw mut v_1 as *mut CharacterRange, rt::len(&raw const v_1), |e_2| {
                    *e_2 = CharacterRange::new()
                });
                v_1
            },
        }
    }
}

impl __Cr_array_8103f<MachineType, 2> {
    /// iterators:
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut MachineType> {
        __wrap_iter::<*mut MachineType>::new_T(Self::data(this))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter<*mut MachineType> {
        __wrap_iter::<*mut MachineType>::new_T(Self::data(this))
    }

    /// element access:
    #[inline]
    pub unsafe fn op_index(this: *mut Self, p1: usize) -> *mut MachineType {
        __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"array:428: libc++ Hardening assertion false failed: cannot call array<T, 0>::operator[] on a zero-sized array\n".as_ptr())
    }
}

impl __Cr_array_389e5<WasmValue, 20> {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut WasmValue> {
        __wrap_iter::<*mut WasmValue>::new_T(Self::data(this))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter<*mut WasmValue> {
        __wrap_iter::<*mut WasmValue>::new_T(Self::data(this))
    }
}

impl __Cr_array_389e5<NonTrivial_i32, 8> {
    /// capacity:
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_const_string_view_1_0(
    __arr: *const [basic_string_view<i8, char_traits_i8>; 1],
    p2: integer_sequence_usize_0,
) -> array_string_view_1 {
    array_string_view_1 { __elems_: [(*__arr)[0]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_u8_19_0_1_2_3_4_7d87(
    __arr: *mut [u8; 19],
    p2: __Cr_integer_sequence_703dd<usize>,
) -> __Cr_array_b7f31<u8, 19> {
    __Cr_array_b7f31::<u8, 19> {
        __elems_: [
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
pub unsafe fn __to_array_rvalue_impl_u8_5_0_1_2_3_4(
    __arr: *mut [u8; 5],
    p2: __Cr_integer_sequence_092f5<usize>,
) -> __Cr_array_b7f31<u8, 5> {
    __Cr_array_b7f31::<u8, 5> { __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3], (*__arr)[4]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_u8_7_0_1_2_3_4_5_6(
    __arr: *mut [u8; 7],
    p2: __Cr_integer_sequence_67d9b<usize>,
) -> __Cr_array_b7f31<u8, 7> {
    __Cr_array_b7f31::<u8, 7> {
        __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3], (*__arr)[4], (*__arr)[5], (*__arr)[6]],
    }
}

#[inline]
pub unsafe fn to_array_const_string_view_1(
    __arr: *const [basic_string_view<i8, char_traits_i8>; 1],
) -> array_string_view_1 {
    __to_array_rvalue_impl_const_string_view_1_0(__arr, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn to_array_u8_19(__arr: *mut [u8; 19]) -> __Cr_array_b7f31<u8, 19> {
    __to_array_rvalue_impl_u8_19_0_1_2_3_4_7d87(__arr, rt::zeroed!(__Cr_integer_sequence_703dd<usize>))
}

#[inline]
pub unsafe fn to_array_u8_5(__arr: *mut [u8; 5]) -> __Cr_array_b7f31<u8, 5> {
    __to_array_rvalue_impl_u8_5_0_1_2_3_4(__arr, rt::zeroed!(__Cr_integer_sequence_092f5<usize>))
}

#[inline]
pub unsafe fn to_array_u8_7(__arr: *mut [u8; 7]) -> __Cr_array_b7f31<u8, 7> {
    __to_array_rvalue_impl_u8_7_0_1_2_3_4_5_6(__arr, rt::zeroed!(__Cr_integer_sequence_67d9b<usize>))
}
