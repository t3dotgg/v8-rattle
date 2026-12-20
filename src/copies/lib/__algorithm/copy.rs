//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy.h

use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__algorithm::copy::{__Cr___copy_T_T_T_122_e2ef9, __copy_impl};
use crate::lib::__algorithm::in_out_result::{
    __in_out_result, __in_out_result_0927, __in_out_result_0aba, __in_out_result_4490, __in_out_result_47f6,
    __in_out_result_6390, __in_out_result_9e08, __in_out_result_MemoryRange_ptr_b1f4,
    __in_out_result_V_Object_ptr_OpIndex_ptr, __in_out_result_a6b9, __in_out_result_const_i8_ptr_88eb,
    __in_out_result_const_string_ptr_string_ptr, __in_out_result_const_u8_ptr___wrap_iter_u8_ptr, __in_out_result_d2f4,
    __in_out_result_f256, __in_out_result_f4e4,
};
use crate::lib::__bit_reference::{__bit_iterator___bitset_2_128_0, __specialized_algorithm___copy_e852};
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::move_iterator::{move_iterator, op_eq};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_abff1;
use crate::lib::__utility::pair::pair_span_const_u8_span_const_u8;
use crate::lib::__vector::vector::{vector_JsType, vector_MemoryRange};
use crate::lib::regex::sub_match;
use crate::lib::string::basic_string;
use crate::src::compiler::turboshaft::index::{OpIndex, V};
use crate::src::copies::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters___copy_impl_02d8, __copy_move_unwrap_iters___copy_impl_14d5,
    __copy_move_unwrap_iters___copy_impl_15f3, __copy_move_unwrap_iters___copy_impl_1770,
    __copy_move_unwrap_iters___copy_impl_2162, __copy_move_unwrap_iters___copy_impl_2d9d,
    __copy_move_unwrap_iters___copy_impl_3b9a, __copy_move_unwrap_iters___copy_impl_4730,
    __copy_move_unwrap_iters___copy_impl_55db, __copy_move_unwrap_iters___copy_impl_6055,
    __copy_move_unwrap_iters___copy_impl_7c0b, __copy_move_unwrap_iters___copy_impl_89db,
    __copy_move_unwrap_iters___copy_impl_963a, __copy_move_unwrap_iters___copy_impl_a874,
    __copy_move_unwrap_iters___copy_impl_bd15, __copy_move_unwrap_iters___copy_impl_bed8,
    __copy_move_unwrap_iters___copy_impl_c07e, __copy_move_unwrap_iters___copy_impl_e3f8,
};
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::objects::objects::Object;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::wasm_code_manager::UnpublishedWasmCode;
use crate::src::wasm::wasm_serialization::DeserializationUnit;

impl __copy_impl {
    #[inline]
    pub unsafe fn call_const_i8_ptr_a69a(
        self,
        mut __first: *const i8,
        __last: *const i8,
        mut __result: back_insert_iterator<basic_string<i8>>,
    ) -> __in_out_result_const_i8_ptr_88eb {
        while __first != __last {
            back_insert_iterator::<basic_string<i8>>::__Cr_op_assign_i8_ref_99c2d(
                back_insert_iterator::<basic_string<i8>>::op_deref(&raw mut __result),
                *__first,
            );
            __first = __first.add(1);
        }
        __in_out_result_const_i8_ptr_88eb { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_9673(
        self,
        mut __first: *const sub_match<*const i8>,
        __last: *const sub_match<*const i8>,
        mut __result: *mut sub_match<*const i8>,
    ) -> __in_out_result_6390 {
        while __first != __last {
            sub_match::<*const i8>::op_assign(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_6390 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_9a38(
        self,
        mut __first: *const vector_JsType,
        __last: *const vector_JsType,
        mut __result: *mut vector_JsType,
    ) -> __in_out_result<*const vector_JsType, *mut vector_JsType> {
        while __first != __last {
            vector_JsType::__Cr_op_assign_T_13919(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*const vector_JsType, *mut vector_JsType> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_const_u8_ptr_eae5(
        self,
        mut __first: *const u8,
        __last: *const u8,
        mut __result: *mut u16,
    ) -> __in_out_result<*const u8, *mut u16> {
        while __first != __last {
            *__result = *__first as u16;
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*const u8, *mut u16> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_const_u16_ptr_dec5(
        self,
        mut __first: *const u16,
        __last: *const u16,
        mut __result: *mut u8,
    ) -> __in_out_result<*const u16, *mut u8> {
        while __first != __last {
            *__result = *__first as u8;
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*const u16, *mut u8> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_00b7(
        self,
        mut __first: move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
        __last: move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
        mut __result: *mut __Cr_unique_ptr_Task_abff1,
    ) -> __in_out_result_d2f4 {
        while !op_eq::<__Cr_unique_ptr_Task_abff1>(&raw const __first, &raw const __last) {
            __Cr_unique_ptr_Task_abff1::__Cr_op_assign_unique_ptr_Task_ref_7f4da(
                __result,
                move_iterator::<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>::__Cr_op_deref_const_9ff97(
                    &raw const __first,
                ),
            );
            move_iterator::<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>::__Cr_op_inc_ce03f(&raw mut __first);
            __result = __result.add(1);
        }
        __in_out_result_d2f4 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_ce3b(
        self,
        mut __first: move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
        __last: move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
        mut __result: *mut MemoryPool_PooledVirtualMemory,
    ) -> __in_out_result_9e08 {
        while !op_eq::<MemoryPool_PooledVirtualMemory>(&raw const __first, &raw const __last) {
            MemoryPool_PooledVirtualMemory::op_assign(
                __result,
                move_iterator::<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>::__Cr_op_deref_const_9ff97(
                    &raw const __first,
                ),
            );
            move_iterator::<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>::__Cr_op_inc_ce03f(&raw mut __first);
            __result = __result.add(1);
        }
        __in_out_result_9e08 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_5fa2(
        self,
        mut __first: move_iterator<__wrap_iter<*mut PooledPage>>,
        __last: move_iterator<__wrap_iter<*mut PooledPage>>,
        mut __result: *mut PooledPage,
    ) -> __in_out_result_0927 {
        while !op_eq::<PooledPage>(&raw const __first, &raw const __last) {
            PooledPage::op_assign(
                __result,
                move_iterator::<__wrap_iter<*mut PooledPage>>::__Cr_op_deref_const_9ff97(&raw const __first),
            );
            move_iterator::<__wrap_iter<*mut PooledPage>>::__Cr_op_inc_ce03f(&raw mut __first);
            __result = __result.add(1);
        }
        __in_out_result_0927 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_ce68(
        self,
        mut __first: move_iterator<__wrap_iter<*mut DeserializationUnit>>,
        __last: move_iterator<__wrap_iter<*mut DeserializationUnit>>,
        mut __result: *mut DeserializationUnit,
    ) -> __in_out_result_4490 {
        while !op_eq::<DeserializationUnit>(&raw const __first, &raw const __last) {
            DeserializationUnit::op_assign(
                __result,
                move_iterator::<__wrap_iter<*mut DeserializationUnit>>::__Cr_op_deref_const_9ff97(&raw const __first),
            );
            move_iterator::<__wrap_iter<*mut DeserializationUnit>>::__Cr_op_inc_ce03f(&raw mut __first);
            __result = __result.add(1);
        }
        __in_out_result_4490 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_6078(
        self,
        mut __first: move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>,
        __last: move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>,
        mut __result: *mut UnpublishedWasmCode,
    ) -> __in_out_result_0aba {
        while !op_eq::<UnpublishedWasmCode>(&raw const __first, &raw const __last) {
            UnpublishedWasmCode::op_assign(
                __result,
                move_iterator::<__wrap_iter<*mut UnpublishedWasmCode>>::__Cr_op_deref_const_9ff97(&raw const __first),
            );
            move_iterator::<__wrap_iter<*mut UnpublishedWasmCode>>::__Cr_op_inc_ce03f(&raw mut __first);
            __result = __result.add(1);
        }
        __in_out_result_0aba { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_V_Object_ptr_5687(
        self,
        mut __first: *mut V<Object>,
        __last: *mut V<Object>,
        mut __result: *mut OpIndex,
    ) -> __in_out_result_V_Object_ptr_OpIndex_ptr {
        while __first != __last {
            *__result = (*__first).base;
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_V_Object_ptr_OpIndex_ptr { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_ee52(
        __first: __bit_iterator___bitset_2_128_0,
        __last: __bit_iterator___bitset_2_128_0,
        __result: __bit_iterator___bitset_2_128_0,
    ) -> __in_out_result<__bit_iterator___bitset_2_128_0, __bit_iterator___bitset_2_128_0> {
        __specialized_algorithm___copy_e852::call___bit_iterator___bitset_2_128_0(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __copy_43e5(
    __first: *const sub_match<*const i8>,
    __last: *const sub_match<*const i8>,
    __result: *mut sub_match<*const i8>,
) -> __in_out_result_6390 {
    __copy_move_unwrap_iters___copy_impl_a874(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_string_ptr_5f27(
    __first: *const basic_string<i8>,
    __last: *const basic_string<i8>,
    __result: *mut basic_string<i8>,
) -> __in_out_result_const_string_ptr_string_ptr {
    __copy_move_unwrap_iters___copy_impl_7c0b(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_6de6(
    __first: *const vector_JsType,
    __last: *const vector_JsType,
    __result: *mut vector_JsType,
) -> __in_out_result<*const vector_JsType, *mut vector_JsType> {
    __copy_move_unwrap_iters___copy_impl_6055(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_u8_ptr_edfe(
    __first: *const u8,
    __last: *const u8,
    __result: __wrap_iter<*mut u8>,
) -> __in_out_result_const_u8_ptr___wrap_iter_u8_ptr {
    __copy_move_unwrap_iters___copy_impl_1770(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_u8_ptr_ba6c(
    __first: *const u8,
    __last: *const u8,
    __result: *mut u16,
) -> __in_out_result<*const u8, *mut u16> {
    __copy_move_unwrap_iters___copy_impl_4730(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_u16_ptr_c3a0(
    __first: *const u16,
    __last: *const u16,
    __result: *mut u8,
) -> __in_out_result<*const u16, *mut u8> {
    __copy_move_unwrap_iters___copy_impl_bed8(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_9e23(
    __first: __bit_iterator___bitset_2_128_0,
    __last: __bit_iterator___bitset_2_128_0,
    __result: __bit_iterator___bitset_2_128_0,
) -> __in_out_result<__bit_iterator___bitset_2_128_0, __bit_iterator___bitset_2_128_0> {
    __copy_move_unwrap_iters___copy_impl_55db(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_c8e7(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __result: back_insert_iterator<basic_string<i8>>,
) -> __in_out_result_f4e4 {
    __copy_move_unwrap_iters___copy_impl_02d8(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_2712(
    __first: __wrap_iter<*const pair_span_const_u8_span_const_u8>,
    __last: __wrap_iter<*const pair_span_const_u8_span_const_u8>,
    __result: *mut pair_span_const_u8_span_const_u8,
) -> __in_out_result_47f6 {
    __copy_move_unwrap_iters___copy_impl_15f3(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_50e9(
    __first: __wrap_iter<*mut u8>,
    __last: __wrap_iter<*mut u8>,
    __result: __wrap_iter<*mut u8>,
) -> __in_out_result_a6b9 {
    __copy_move_unwrap_iters___copy_impl_e3f8(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_0578(
    __first: __wrap_iter<*mut WasmCompilationUnit>,
    __last: __wrap_iter<*mut WasmCompilationUnit>,
    __result: *mut WasmCompilationUnit,
) -> __in_out_result_f256 {
    __copy_move_unwrap_iters___copy_impl_c07e(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_c0d5(
    __first: move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
    __last: move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
    __result: *mut __Cr_unique_ptr_Task_abff1,
) -> __in_out_result_d2f4 {
    __copy_move_unwrap_iters___copy_impl_2162(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_c064(
    __first: move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
    __last: move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
    __result: *mut MemoryPool_PooledVirtualMemory,
) -> __in_out_result_9e08 {
    __copy_move_unwrap_iters___copy_impl_89db(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_5057(
    __first: move_iterator<__wrap_iter<*mut PooledPage>>,
    __last: move_iterator<__wrap_iter<*mut PooledPage>>,
    __result: *mut PooledPage,
) -> __in_out_result_0927 {
    __copy_move_unwrap_iters___copy_impl_2d9d(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_4315(
    __first: move_iterator<__wrap_iter<*mut DeserializationUnit>>,
    __last: move_iterator<__wrap_iter<*mut DeserializationUnit>>,
    __result: *mut DeserializationUnit,
) -> __in_out_result_4490 {
    __copy_move_unwrap_iters___copy_impl_3b9a(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_4ab3(
    __first: move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>,
    __last: move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>,
    __result: *mut UnpublishedWasmCode,
) -> __in_out_result_0aba {
    __copy_move_unwrap_iters___copy_impl_14d5(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_MemoryRange_ptr_09d1(
    __first: *mut MemoryRange,
    __last: *mut MemoryRange,
    __result: back_insert_iterator<vector_MemoryRange>,
) -> __in_out_result_MemoryRange_ptr_b1f4 {
    __copy_move_unwrap_iters___copy_impl_963a(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_V_Object_ptr_020b(
    __first: *mut V<Object>,
    __last: *mut V<Object>,
    __result: *mut OpIndex,
) -> __in_out_result_V_Object_ptr_OpIndex_ptr {
    __copy_move_unwrap_iters___copy_impl_bd15(__first, __last, __result)
}

#[inline]
pub unsafe fn copy_const_u8_ptr___wrap_iter_u8_ptr(
    __first: *const u8,
    __last: *const u8,
    __result: __wrap_iter<*mut u8>,
) -> __wrap_iter<*mut u8> {
    __copy_const_u8_ptr_edfe(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_845c(
    __first: __bit_iterator___bitset_2_128_0,
    __last: __bit_iterator___bitset_2_128_0,
    __result: __bit_iterator___bitset_2_128_0,
) -> __bit_iterator___bitset_2_128_0 {
    __copy_9e23(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_ab45(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __result: back_insert_iterator<basic_string<i8>>,
) -> back_insert_iterator<basic_string<i8>> {
    __copy_c8e7(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_14cb(
    __first: __wrap_iter<*mut MemoryRange>,
    __last: __wrap_iter<*mut MemoryRange>,
    __result: back_insert_iterator<vector_MemoryRange>,
) -> back_insert_iterator<vector_MemoryRange> {
    __Cr___copy_T_T_T_122_e2ef9::<MemoryRange>(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_MemoryRange_ptr_33fe(
    __first: *mut MemoryRange,
    __last: *mut MemoryRange,
    __result: back_insert_iterator<vector_MemoryRange>,
) -> back_insert_iterator<vector_MemoryRange> {
    __copy_MemoryRange_ptr_09d1(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_V_Object_ptr_OpIndex_ptr(
    __first: *mut V<Object>,
    __last: *mut V<Object>,
    __result: *mut OpIndex,
) -> *mut OpIndex {
    __copy_V_Object_ptr_020b(__first, __last, __result).__out_
}
