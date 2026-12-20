//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_n.h

use crate::include::v8_profiler::{AllocationProfile_Sample, CpuProfileDeoptFrame};
use crate::lib::__algorithm::in_out_result::{
    __in_out_result_const_i8_ptr_i8_ptr, __in_out_result_const_string_ptr_string_ptr,
};
use crate::lib::__utility::pair::pair_i32_i32;
use crate::lib::regex::csub_match;
use crate::lib::string::string;
use crate::lib::variant::variant_HistogramUpdate_4b84;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
use crate::src::copies::lib::__algorithm::copy::{
    __copy_0578, __copy_2712, __copy_2e7b, __copy_3eb0, __copy_4315, __copy_43e5, __copy_4ab3, __copy_4b1a,
    __copy_5057, __copy_50e9, __copy_57a2, __copy_6de6, __copy_7b0a, __copy_7b88, __copy_7cff, __copy_92fd,
    __copy_Flag_ptr_Flag_ptr_Flag_ptr, __copy_WasmCode_ptr_ptr_659b, __copy_a45a, __copy_b4a7, __copy_c064,
    __copy_c0d5, __copy_const_Sample_ptr_1ad9, __copy_const_i8_ptr_const_i8_ptr_i8_ptr, __copy_const_string_ptr_5f27,
    __copy_const_u16_ptr_5bb5, __copy_const_u16_ptr_c3a0, __copy_const_u16_ptr_ebd1, __copy_const_u8_ptr_ba6c,
    __copy_const_u8_ptr_const_u8_ptr_u8_ptr, __copy_const_u8_ptr_edfe, __copy_const_usize_ptr_0ba6, __copy_dafb,
    __copy_ee20, __copy_f617, __copy_u8_ptr_u8_ptr_u8_ptr, __copy_usize_ptr_usize_ptr_usize_ptr,
};
use crate::src::copies::lib::__algorithm::in_out_result::{
    __Cr___in_out_result_const_u16_ptr_u16_ptr_2fa4a, __Cr___in_out_result_const_u16_ptr_u16_ptr_6c530,
    __in_out_result_0927, __in_out_result_0aba, __in_out_result_1e5b, __in_out_result_2b4f, __in_out_result_3610,
    __in_out_result_4111, __in_out_result_4368, __in_out_result_4490, __in_out_result_46bb, __in_out_result_47f6,
    __in_out_result_4952, __in_out_result_6390, __in_out_result_67ed, __in_out_result_96be, __in_out_result_9906,
    __in_out_result_9e08, __in_out_result_Flag_ptr_Flag_ptr, __in_out_result_WasmCode_ptr_ptr_36d3,
    __in_out_result___wrap_iter_const_u8_ptr_u8_ptr, __in_out_result___wrap_iter_u8_ptr_u8_ptr, __in_out_result_a516,
    __in_out_result_a6b9, __in_out_result_const_Sample_ptr_Sample_ptr, __in_out_result_const_u16_ptr_u8_ptr,
    __in_out_result_const_u8_ptr___wrap_iter_u8_ptr, __in_out_result_const_u8_ptr_u16_ptr,
    __in_out_result_const_u8_ptr_u8_ptr, __in_out_result_const_usize_ptr_usize_ptr, __in_out_result_d2dd,
    __in_out_result_d2f4, __in_out_result_f256, __in_out_result_u8_ptr_u8_ptr, __in_out_result_usize_ptr_usize_ptr,
};
use crate::src::copies::lib::__iterator::move_iterator::{
    move_iterator_02cd, move_iterator_1808, move_iterator_9eee, move_iterator___wrap_iter_PooledPage_ptr,
    move_iterator___wrap_iter_unique_ptr_Task_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_545b, __wrap_iter_6549, __wrap_iter_769d, __wrap_iter_AddressRegion_ptr, __wrap_iter_BasePage_ptr_ptr,
    __wrap_iter_Tagged_HeapObject_ptr, __wrap_iter_WasmCompilationUnit_ptr, __wrap_iter_const_u8_ptr,
    __wrap_iter_u8_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_abff1;
use crate::src::copies::lib::__utility::pair::{pair_span_const_u8_span_const_u8, pair_usize_const_i8_ptr};
use crate::src::copies::lib::__vector::vector::vector_u8;
use crate::src::flags::flags_impl::Flag;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::heap::read_only_spaces::ReadOnlyPage;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::{UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_serialization::DeserializationUnit;

#[inline]
pub unsafe fn __copy_n_2a6e(__first: *const i8, __n: isize, __result: *mut i8) -> __in_out_result_const_i8_ptr_i8_ptr {
    if __n <= 0 {
        return __in_out_result_const_i8_ptr_i8_ptr { __in_: __first, __out_: __result };
    }
    __copy_const_i8_ptr_const_i8_ptr_i8_ptr(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_2e64(
    __first: *const u16,
    __n: isize,
    __result: *mut u16,
) -> __Cr___in_out_result_const_u16_ptr_u16_ptr_6c530 {
    if __n <= 0 {
        return __Cr___in_out_result_const_u16_ptr_u16_ptr_6c530 { __in_: __first, __out_: __result };
    }
    __copy_const_u16_ptr_ebd1(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_7a8a(__first: *const csub_match, __n: isize, __result: *mut csub_match) -> __in_out_result_6390 {
    if __n <= 0 {
        return __in_out_result_6390 { __in_: __first, __out_: __result };
    }
    __copy_43e5(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_bf7a(
    __first: *const pair_i32_i32,
    __n: isize,
    __result: *mut pair_i32_i32,
) -> __in_out_result_d2dd {
    if __n <= 0 {
        return __in_out_result_d2dd { __in_: __first, __out_: __result };
    }
    __copy_b4a7(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_39a7(
    __first: *const pair_usize_const_i8_ptr,
    __n: isize,
    __result: *mut pair_usize_const_i8_ptr,
) -> __in_out_result_2b4f {
    if __n <= 0 {
        return __in_out_result_2b4f { __in_: __first, __out_: __result };
    }
    __copy_57a2(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_4e0d(
    __first: *const string,
    __n: isize,
    __result: *mut string,
) -> __in_out_result_const_string_ptr_string_ptr {
    if __n <= 0 {
        return __in_out_result_const_string_ptr_string_ptr { __in_: __first, __out_: __result };
    }
    __copy_const_string_ptr_5f27(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_6447(__first: *const vector_u8, __n: isize, __result: *mut vector_u8) -> __in_out_result_67ed {
    if __n <= 0 {
        return __in_out_result_67ed { __in_: __first, __out_: __result };
    }
    __copy_6de6(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_45a0(
    __first: *const u8,
    __n: isize,
    __result: __wrap_iter_u8_ptr,
) -> __in_out_result_const_u8_ptr___wrap_iter_u8_ptr {
    if __n <= 0 {
        return __in_out_result_const_u8_ptr___wrap_iter_u8_ptr { __in_: __first, __out_: __result };
    }
    __copy_const_u8_ptr_edfe(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_8803(__first: *const u8, __n: isize, __result: *mut u8) -> __in_out_result_const_u8_ptr_u8_ptr {
    if __n <= 0 {
        return __in_out_result_const_u8_ptr_u8_ptr { __in_: __first, __out_: __result };
    }
    __copy_const_u8_ptr_const_u8_ptr_u8_ptr(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_d850(
    __first: *const u8,
    __n: isize,
    __result: *mut u16,
) -> __in_out_result_const_u8_ptr_u16_ptr {
    if __n <= 0 {
        return __in_out_result_const_u8_ptr_u16_ptr { __in_: __first, __out_: __result };
    }
    __copy_const_u8_ptr_ba6c(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_103a(
    __first: *const usize,
    __n: isize,
    __result: *mut usize,
) -> __in_out_result_const_usize_ptr_usize_ptr {
    if __n <= 0 {
        return __in_out_result_const_usize_ptr_usize_ptr { __in_: __first, __out_: __result };
    }
    __copy_const_usize_ptr_0ba6(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_b17d(
    __first: *const u16,
    __n: isize,
    __result: *mut u8,
) -> __in_out_result_const_u16_ptr_u8_ptr {
    if __n <= 0 {
        return __in_out_result_const_u16_ptr_u8_ptr { __in_: __first, __out_: __result };
    }
    __copy_const_u16_ptr_c3a0(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_e1c7(
    __first: *const u16,
    __n: isize,
    __result: *mut u16,
) -> __Cr___in_out_result_const_u16_ptr_u16_ptr_2fa4a {
    if __n <= 0 {
        return __Cr___in_out_result_const_u16_ptr_u16_ptr_2fa4a { __in_: __first, __out_: __result };
    }
    __copy_const_u16_ptr_5bb5(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_fcda(
    __first: *const AllocationProfile_Sample,
    __n: isize,
    __result: *mut AllocationProfile_Sample,
) -> __in_out_result_const_Sample_ptr_Sample_ptr {
    if __n <= 0 {
        return __in_out_result_const_Sample_ptr_Sample_ptr { __in_: __first, __out_: __result };
    }
    __copy_const_Sample_ptr_1ad9(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_aa42(
    __first: *const CpuProfileDeoptFrame,
    __n: isize,
    __result: *mut CpuProfileDeoptFrame,
) -> __in_out_result_46bb {
    if __n <= 0 {
        return __in_out_result_46bb { __in_: __first, __out_: __result };
    }
    __copy_a45a(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_c1f2(__first: *const ValueType, __n: isize, __result: *mut ValueType) -> __in_out_result_3610 {
    if __n <= 0 {
        return __in_out_result_3610 { __in_: __first, __out_: __result };
    }
    __copy_f617(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_372f(
    __first: __wrap_iter_6549,
    __n: isize,
    __result: *mut pair_span_const_u8_span_const_u8,
) -> __in_out_result_47f6 {
    if __n <= 0 {
        return __in_out_result_47f6 { __in_: __first, __out_: __result };
    }
    __copy_2712(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_08c2(
    __first: __wrap_iter_const_u8_ptr,
    __n: isize,
    __result: __wrap_iter_u8_ptr,
) -> __in_out_result_4368 {
    if __n <= 0 {
        return __in_out_result_4368 { __in_: __first, __out_: __result };
    }
    __copy_7b88(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_dfcf(
    __first: __wrap_iter_const_u8_ptr,
    __n: isize,
    __result: *mut u8,
) -> __in_out_result___wrap_iter_const_u8_ptr_u8_ptr {
    if __n <= 0 {
        return __in_out_result___wrap_iter_const_u8_ptr_u8_ptr { __in_: __first, __out_: __result };
    }
    __copy_7b0a(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_328d(
    __first: __wrap_iter_769d,
    __n: isize,
    __result: *mut DiscriminatedUnion_f0d8,
) -> __in_out_result_4952 {
    if __n <= 0 {
        return __in_out_result_4952 { __in_: __first, __out_: __result };
    }
    __copy_4b1a(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_dcda(
    __first: __wrap_iter_BasePage_ptr_ptr,
    __n: isize,
    __result: *mut *mut BasePage,
) -> __in_out_result_a516 {
    if __n <= 0 {
        return __in_out_result_a516 { __in_: __first, __out_: __result };
    }
    __copy_2e7b(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_a1c8(
    __first: __wrap_iter_545b,
    __n: isize,
    __result: *mut variant_HistogramUpdate_4b84,
) -> __in_out_result_96be {
    if __n <= 0 {
        return __in_out_result_96be { __in_: __first, __out_: __result };
    }
    __copy_dafb(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_2615(
    __first: __wrap_iter_u8_ptr,
    __n: isize,
    __result: __wrap_iter_u8_ptr,
) -> __in_out_result_a6b9 {
    if __n <= 0 {
        return __in_out_result_a6b9 { __in_: __first, __out_: __result };
    }
    __copy_50e9(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_bcfa(
    __first: __wrap_iter_u8_ptr,
    __n: isize,
    __result: *mut u8,
) -> __in_out_result___wrap_iter_u8_ptr_u8_ptr {
    if __n <= 0 {
        return __in_out_result___wrap_iter_u8_ptr_u8_ptr { __in_: __first, __out_: __result };
    }
    __copy_92fd(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_0114(
    __first: __wrap_iter_AddressRegion_ptr,
    __n: isize,
    __result: *mut AddressRegion,
) -> __in_out_result_4111 {
    if __n <= 0 {
        return __in_out_result_4111 { __in_: __first, __out_: __result };
    }
    __copy_7cff(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_5a80(
    __first: __wrap_iter_Tagged_HeapObject_ptr,
    __n: isize,
    __result: *mut Tagged_HeapObject,
) -> __in_out_result_9906 {
    if __n <= 0 {
        return __in_out_result_9906 { __in_: __first, __out_: __result };
    }
    __copy_3eb0(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_39f5(
    __first: __wrap_iter_WasmCompilationUnit_ptr,
    __n: isize,
    __result: *mut WasmCompilationUnit,
) -> __in_out_result_f256 {
    if __n <= 0 {
        return __in_out_result_f256 { __in_: __first, __out_: __result };
    }
    __copy_0578(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_c50d(
    __first: move_iterator___wrap_iter_unique_ptr_Task_ptr,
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
    __first: move_iterator_1808,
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
    __first: move_iterator___wrap_iter_PooledPage_ptr,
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
    __first: move_iterator_9eee,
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
    __first: move_iterator_02cd,
    __n: isize,
    __result: *mut UnpublishedWasmCode,
) -> __in_out_result_0aba {
    if __n <= 0 {
        return __in_out_result_0aba { __in_: __first, __out_: __result };
    }
    __copy_4ab3(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_ba58(__first: *mut u8, __n: isize, __result: *mut u8) -> __in_out_result_u8_ptr_u8_ptr {
    if __n <= 0 {
        return __in_out_result_u8_ptr_u8_ptr { __in_: __first, __out_: __result };
    }
    __copy_u8_ptr_u8_ptr_u8_ptr(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_6e04(
    __first: *mut usize,
    __n: isize,
    __result: *mut usize,
) -> __in_out_result_usize_ptr_usize_ptr {
    if __n <= 0 {
        return __in_out_result_usize_ptr_usize_ptr { __in_: __first, __out_: __result };
    }
    __copy_usize_ptr_usize_ptr_usize_ptr(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_a1f1(__first: *mut Flag, __n: isize, __result: *mut Flag) -> __in_out_result_Flag_ptr_Flag_ptr {
    if __n <= 0 {
        return __in_out_result_Flag_ptr_Flag_ptr { __in_: __first, __out_: __result };
    }
    __copy_Flag_ptr_Flag_ptr_Flag_ptr(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_5c78(
    __first: *const *mut ReadOnlyPage,
    __n: isize,
    __result: *mut *mut ReadOnlyPage,
) -> __in_out_result_1e5b {
    if __n <= 0 {
        return __in_out_result_1e5b { __in_: __first, __out_: __result };
    }
    __copy_ee20(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_c79e(
    __first: *mut *mut WasmCode,
    __n: isize,
    __result: *mut *mut WasmCode,
) -> __in_out_result_WasmCode_ptr_ptr_36d3 {
    if __n <= 0 {
        return __in_out_result_WasmCode_ptr_ptr_36d3 { __in_: __first, __out_: __result };
    }
    __copy_WasmCode_ptr_ptr_659b(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn copy_n_const_i8_ptr_i32_i8_ptr_0(__first: *const i8, __n: i32, __result: *mut i8) -> *mut i8 {
    let converted = __n;
    __copy_n_2a6e(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_const_u8_ptr_i32_u8_ptr_0(__first: *const u8, __n: i32, __result: *mut u8) -> *mut u8 {
    let converted = __n;
    __copy_n_8803(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_const_u8_ptr_u8_e5d3(
    __first: *const u8,
    __n: u8,
    __result: __wrap_iter_u8_ptr,
) -> __wrap_iter_u8_ptr {
    let converted = __n as i32;
    __copy_n_45a0(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_const_u8_ptr_usize_u8_ptr_0(__first: *const u8, __n: usize, __result: *mut u8) -> *mut u8 {
    let converted = __n;
    __copy_n_8803(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_const_u8_ptr_usize_u16_ptr_0(__first: *const u8, __n: usize, __result: *mut u16) -> *mut u16 {
    let converted = __n;
    __copy_n_d850(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_const_usize_ptr_da9b(__first: *const usize, __n: usize, __result: *mut usize) -> *mut usize {
    let converted = __n;
    __copy_n_103a(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_const_u16_ptr_usize_u8_ptr_0(__first: *const u16, __n: usize, __result: *mut u8) -> *mut u8 {
    let converted = __n;
    __copy_n_b17d(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_const_u16_ptr_usize_u16_ptr_0(__first: *const u16, __n: usize, __result: *mut u16) -> *mut u16 {
    let converted = __n;
    __copy_n_e1c7(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_ba84(__first: *const ValueType, __n: usize, __result: *mut ValueType) -> *mut ValueType {
    let converted = __n;
    __copy_n_c1f2(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_aa3b(
    __first: __wrap_iter_const_u8_ptr,
    __n: i32,
    __result: __wrap_iter_u8_ptr,
) -> __wrap_iter_u8_ptr {
    let converted = __n;
    __copy_n_08c2(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_4986(__first: __wrap_iter_u8_ptr, __n: u8, __result: __wrap_iter_u8_ptr) -> __wrap_iter_u8_ptr {
    let converted = __n as i32;
    __copy_n_2615(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_usize_ptr_i32_usize_ptr_0(__first: *mut usize, __n: i32, __result: *mut usize) -> *mut usize {
    let converted = __n;
    __copy_n_6e04(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_usize_ptr_usize_usize_ptr_0(__first: *mut usize, __n: usize, __result: *mut usize) -> *mut usize {
    let converted = __n;
    __copy_n_6e04(__first, converted as isize, __result).__out_
}
