// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/data.h

use crate::include::v8_local_handle::{Local, LocalVector};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::array::{__Cr_array_8103f, __Cr_array_b7f31};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::small_vector::{base_SmallVector_cb3a9, base_SmallVector_fb147};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::compiler::backend::register_allocator::{DoubleEndedSplitVector, UseInterval, UsePosition};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::handles::handles::{DirectHandle, DirectHandleSmallVector, DirectHandleVector};
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::objects::objects::Object;
use crate::src::strings::uri::ResizableBuffer_u8;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneVector};

#[inline]
pub unsafe fn __Cr_data_T_25_b71a5<T: Copy, const N: usize>(__c: *mut __Cr_array_b7f31<T, N>) -> *mut T {
    __Cr_array_b7f31::<T, N>::data(__c)
}

#[inline]
pub unsafe fn data_span_const_u8(__c: __Cr_span_af3c9<u8, *const u8>) -> *const u8 { __c.data() }

#[inline]
pub unsafe fn data_string(__c: *mut basic_string<i8>) -> *mut i8 { <basic_string<i8>>::__Cr_data_2ff9e(__c) }

#[inline]
pub unsafe fn __Cr_data_T_25_39683<T: Copy>(__c: *mut __Cr_vector_a38e9<T, allocator<T>>) -> *mut T {
    __Cr_vector_a38e9::<T, allocator<T>>::data(__c)
}

#[inline]
pub unsafe fn data_LocalVector_Value(__c: *mut LocalVector<Value>) -> *mut Local<Value> {
    LocalVector::<Value>::data(__c)
}

#[inline]
pub unsafe fn __Cr_data_T_25_42f5f<T: Copy, const N: usize, const M: usize>(
    __c: *mut base_SmallVector_fb147<T, N, M>,
) -> *mut T {
    base_SmallVector_fb147::<T, N, M>::data(__c)
}

#[inline]
pub unsafe fn __Cr_data_T_25_cb493<T: Copy, U: Copy>(__c: *mut UniqueArray<T, U>) -> U {
    UniqueArray::<T, U>::data(__c)
}

#[inline]
pub unsafe fn data_Vector_const_OpIndex(__c: base_Vector_d161b<OpIndex>) -> *const OpIndex { __c.data() }

#[inline]
pub unsafe fn data_Vector_ValueNode_ptr(__c: base_Vector_02473<*mut ValueNode>) -> *mut *mut ValueNode { __c.data() }

#[inline]
pub unsafe fn data_ResizableBuffer_u8(__c: *mut ResizableBuffer_u8) -> *const u8 { ResizableBuffer_u8::data(__c) }

#[inline]
pub unsafe fn __Cr_data_T_25_7f2cf<T: Copy, const N: usize, const M: usize>(
    __c: *mut DirectHandleSmallVector<T, N, M>,
) -> *mut DirectHandle<T> {
    DirectHandleSmallVector::<T, N, M>::data(__c)
}

#[inline]
pub unsafe fn data_DirectHandleVector_Object(__c: *mut DirectHandleVector<Object>) -> *mut DirectHandle<Object> {
    DirectHandleVector::<Object>::data(__c)
}

#[inline]
pub unsafe fn __Cr_data_T_25_f162d<T: Copy, const N: usize, const M: usize>(
    __c: *mut SmallZoneVector<T, N, M>,
) -> *mut T {
    base_SmallVector_cb3a9::<T, N, M>::data(__c as *mut base_SmallVector_cb3a9<T, N, M>)
}

#[inline]
pub unsafe fn __Cr_data_T_25_37cc3<T: Copy>(__c: *mut ZoneVector<T>) -> *mut T { ZoneVector::<T>::data(__c) }

#[inline]
pub unsafe fn data_UsePositionVector(__c: *mut DoubleEndedSplitVector<*mut UsePosition>) -> *mut *mut UsePosition {
    DoubleEndedSplitVector::<*mut UsePosition>::data(__c)
}

#[inline]
pub unsafe fn __Cr_data_T_31_2a697<T: Copy>(__c: __Cr_array_8103f<T>) -> *const T { __c.data_const() }

#[inline]
pub unsafe fn __Cr_data_T_31_57bb3<T: Copy, const N: usize>(__c: *const __Cr_array_b7f31<T, N>) -> *const T {
    __Cr_array_b7f31::<T, N>::data_const(__c)
}

#[inline]
pub unsafe fn __Cr_data_T_31_0dfef<T: Copy>(__c: __Cr_span_af3c9<T, *const T>) -> *const T { __c.data() }

#[inline]
pub unsafe fn data_string_31(__c: *const basic_string<i8>) -> *const i8 {
    <basic_string<i8>>::__Cr_data_const_40dc9(__c)
}

#[inline]
pub unsafe fn data_string_view(__c: basic_string_view<i8, char_traits_i8>) -> *const i8 { __c.data() }

#[inline]
pub unsafe fn __Cr_data_T_31_f04cd<T: Copy>(__c: *const __Cr_vector_a38e9<T, allocator<T>>) -> *const T {
    __Cr_vector_a38e9::<T, allocator<T>>::data_const(__c)
}

#[inline]
pub unsafe fn __Cr_data_T_31_d8397<T: Copy, const N: usize, const M: usize>(
    __c: *const base_SmallVector_fb147<T, N, M>,
) -> *const T {
    base_SmallVector_fb147::<T, N, M>::data_const(__c)
}

#[inline]
pub unsafe fn __Cr_data_T_31_670ef<T: Copy, U: Copy>(__c: *const UniqueArray<T, U>) -> U {
    UniqueArray::<T, U>::data(__c)
}

#[inline]
pub unsafe fn __Cr_data_T_31_1abc7<T: Copy>(__c: base_Vector_d161b<T>) -> *const T { __c.data() }

#[inline]
pub unsafe fn __Cr_data_T_31_cfca7<T: Copy>(__c: base_Vector_02473<T>) -> *mut T { __c.data() }

#[inline]
pub unsafe fn __Cr_data_T_31_4bc01<T: Copy>(__c: *const ZoneVector<T>) -> *const T { ZoneVector::<T>::data_const(__c) }

#[inline]
pub unsafe fn data_UseIntervalVector(__c: *const DoubleEndedSplitVector<UseInterval>) -> *const UseInterval {
    DoubleEndedSplitVector::<UseInterval>::data_const(__c)
}

#[inline]
pub unsafe fn data_ZoneBuffer(__c: *const ZoneBuffer) -> *mut u8 { ZoneBuffer::data(__c) }

#[inline]
pub unsafe fn __Cr_data_T_37_40e5b<_Tp: Copy, const _Sz: usize>(__array: *const [_Tp; _Sz]) -> *const _Tp {
    __array as *const _Tp
}

#[inline]
pub unsafe fn __Cr_data_T_37_2c34d<_Tp: Copy, const _Sz: usize>(__array: *mut [_Tp; _Sz]) -> *mut _Tp {
    __array as *mut _Tp
}
