//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_n.h

use crate::lib::__algorithm::copy::__Cr___copy_T_T_T_122_1c141;
use crate::lib::__algorithm::copy_n::{__Cr___copy_n_T_isize_T_35_9bd7d, __Cr___copy_n_T_isize_T_35_a3d21};
use crate::lib::__algorithm::in_out_result::{
    __in_out_result, __in_out_result_0927, __in_out_result_0aba, __in_out_result_4368, __in_out_result_4490,
    __in_out_result_47f6, __in_out_result_6390, __in_out_result_9e08, __in_out_result_a6b9,
    __in_out_result_const_string_ptr_string_ptr, __in_out_result_const_u8_ptr___wrap_iter_u8_ptr, __in_out_result_d2f4,
    __in_out_result_f256,
};
use crate::lib::__iterator::move_iterator::move_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_abff1;
use crate::lib::__utility::pair::pair_span_const_u8_span_const_u8;
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::regex::sub_match;
use crate::lib::string::basic_string;
use crate::src::copies::lib::__algorithm::copy::{
    __copy_0578, __copy_2712, __copy_4315, __copy_43e5, __copy_4ab3, __copy_5057, __copy_50e9, __copy_6de6,
    __copy_c064, __copy_c0d5, __copy_const_string_ptr_5f27, __copy_const_u16_ptr_c3a0, __copy_const_u8_ptr_ba6c,
    __copy_const_u8_ptr_edfe,
};
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::wasm_code_manager::UnpublishedWasmCode;
use crate::src::wasm::wasm_serialization::DeserializationUnit;

#[inline]
pub unsafe fn __copy_n_7a8a(
    __first: *const sub_match<*const i8>,
    __n: isize,
    __result: *mut sub_match<*const i8>,
) -> __in_out_result_6390 {
    if __n <= 0 {
        return __in_out_result_6390 { __in_: __first, __out_: __result };
    }
    __copy_43e5(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_4e0d(
    __first: *const basic_string<i8>,
    __n: isize,
    __result: *mut basic_string<i8>,
) -> __in_out_result_const_string_ptr_string_ptr {
    if __n <= 0 {
        return __in_out_result_const_string_ptr_string_ptr { __in_: __first, __out_: __result };
    }
    __copy_const_string_ptr_5f27(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_6447(
    __first: *const vector_JsType,
    __n: isize,
    __result: *mut vector_JsType,
) -> __in_out_result<*const vector_JsType, *mut vector_JsType> {
    if __n <= 0 {
        return __in_out_result::<*const vector_JsType, *mut vector_JsType> { __in_: __first, __out_: __result };
    }
    __copy_6de6(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_45a0(
    __first: *const u8,
    __n: isize,
    __result: __wrap_iter<*mut u8>,
) -> __in_out_result_const_u8_ptr___wrap_iter_u8_ptr {
    if __n <= 0 {
        return __in_out_result_const_u8_ptr___wrap_iter_u8_ptr { __in_: __first, __out_: __result };
    }
    __copy_const_u8_ptr_edfe(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_d850(
    __first: *const u8,
    __n: isize,
    __result: *mut u16,
) -> __in_out_result<*const u8, *mut u16> {
    if __n <= 0 {
        return __in_out_result::<*const u8, *mut u16> { __in_: __first, __out_: __result };
    }
    __copy_const_u8_ptr_ba6c(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_b17d(
    __first: *const u16,
    __n: isize,
    __result: *mut u8,
) -> __in_out_result<*const u16, *mut u8> {
    if __n <= 0 {
        return __in_out_result::<*const u16, *mut u8> { __in_: __first, __out_: __result };
    }
    __copy_const_u16_ptr_c3a0(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_372f(
    __first: __wrap_iter<*const pair_span_const_u8_span_const_u8>,
    __n: isize,
    __result: *mut pair_span_const_u8_span_const_u8,
) -> __in_out_result_47f6 {
    if __n <= 0 {
        return __in_out_result_47f6 { __in_: __first, __out_: __result };
    }
    __copy_2712(__first, __first.__Cr_op_add_isize_const_3e81d(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_08c2(
    __first: __wrap_iter<*const u8>,
    __n: isize,
    __result: __wrap_iter<*mut u8>,
) -> __in_out_result_4368 {
    if __n <= 0 {
        return __in_out_result_4368 { __in_: __first, __out_: __result };
    }
    __Cr___copy_T_T_T_122_1c141::<u8>(__first, __first.__Cr_op_add_isize_const_3e81d(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_2615(
    __first: __wrap_iter<*mut u8>,
    __n: isize,
    __result: __wrap_iter<*mut u8>,
) -> __in_out_result_a6b9 {
    if __n <= 0 {
        return __in_out_result_a6b9 { __in_: __first, __out_: __result };
    }
    __copy_50e9(__first, __first.__Cr_op_add_isize_const_972f5(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_39f5(
    __first: __wrap_iter<*mut WasmCompilationUnit>,
    __n: isize,
    __result: *mut WasmCompilationUnit,
) -> __in_out_result_f256 {
    if __n <= 0 {
        return __in_out_result_f256 { __in_: __first, __out_: __result };
    }
    __copy_0578(__first, __first.__Cr_op_add_isize_const_972f5(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_c50d(
    __first: move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
    __n: isize,
    __result: *mut __Cr_unique_ptr_Task_abff1,
) -> __in_out_result_d2f4 {
    if __n <= 0 {
        return __in_out_result_d2f4 { __in_: __first, __out_: __result };
    }
    __copy_c0d5(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_3ce5(
    __first: move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
    __n: isize,
    __result: *mut MemoryPool_PooledVirtualMemory,
) -> __in_out_result_9e08 {
    if __n <= 0 {
        return __in_out_result_9e08 { __in_: __first, __out_: __result };
    }
    __copy_c064(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_d37e(
    __first: move_iterator<__wrap_iter<*mut PooledPage>>,
    __n: isize,
    __result: *mut PooledPage,
) -> __in_out_result_0927 {
    if __n <= 0 {
        return __in_out_result_0927 { __in_: __first, __out_: __result };
    }
    __copy_5057(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_5cf5(
    __first: move_iterator<__wrap_iter<*mut DeserializationUnit>>,
    __n: isize,
    __result: *mut DeserializationUnit,
) -> __in_out_result_4490 {
    if __n <= 0 {
        return __in_out_result_4490 { __in_: __first, __out_: __result };
    }
    __copy_4315(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_52a0(
    __first: move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>,
    __n: isize,
    __result: *mut UnpublishedWasmCode,
) -> __in_out_result_0aba {
    if __n <= 0 {
        return __in_out_result_0aba { __in_: __first, __out_: __result };
    }
    __copy_4ab3(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn copy_n_const_u8_ptr_i32_u8_ptr_0(__first: *const u8, __n: i32, __result: *mut u8) -> *mut u8 {
    let converted = __n;
    __Cr___copy_n_T_isize_T_35_a3d21::<u8>(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_const_u8_ptr_u8_e5d3(
    __first: *const u8,
    __n: u8,
    __result: __wrap_iter<*mut u8>,
) -> __wrap_iter<*mut u8> {
    let converted = __n as i32;
    __copy_n_45a0(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_const_u8_ptr_usize_u16_ptr_0(__first: *const u8, __n: usize, __result: *mut u16) -> *mut u16 {
    let converted = __n;
    __copy_n_d850(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_const_u16_ptr_usize_u8_ptr_0(__first: *const u16, __n: usize, __result: *mut u8) -> *mut u8 {
    let converted = __n;
    __copy_n_b17d(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_aa3b(
    __first: __wrap_iter<*const u8>,
    __n: i32,
    __result: __wrap_iter<*mut u8>,
) -> __wrap_iter<*mut u8> {
    let converted = __n;
    __copy_n_08c2(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_4986(
    __first: __wrap_iter<*mut u8>,
    __n: u8,
    __result: __wrap_iter<*mut u8>,
) -> __wrap_iter<*mut u8> {
    let converted = __n as i32;
    __copy_n_2615(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_usize_ptr_usize_usize_ptr_0(__first: *mut usize, __n: usize, __result: *mut usize) -> *mut usize {
    let converted = __n;
    __Cr___copy_n_T_isize_T_35_9bd7d::<usize>(__first, converted as isize, __result).__out_
}
