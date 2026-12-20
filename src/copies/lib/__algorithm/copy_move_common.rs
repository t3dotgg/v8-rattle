//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_move_common.h

use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__algorithm::copy::__copy_impl;
use crate::lib::__algorithm::copy_backward::__copy_backward_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::in_out_result::{
    __in_out_result, __in_out_result_08ad, __in_out_result_0927, __in_out_result_0aba, __in_out_result_0abd,
    __in_out_result_4490, __in_out_result_47f6, __in_out_result_6390, __in_out_result_6aa4, __in_out_result_85a9,
    __in_out_result_8d70, __in_out_result_9e08, __in_out_result_MemoryRange_ptr_b1f4,
    __in_out_result_V_Object_ptr_OpIndex_ptr, __in_out_result_a6b9, __in_out_result_bb94,
    __in_out_result_const_string_ptr_string_ptr, __in_out_result_const_u8_ptr___wrap_iter_u8_ptr, __in_out_result_d2f4,
    __in_out_result_f256, __in_out_result_f4e4, __in_out_result_string_ptr_string_ptr,
};
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::unwrap_iter::{
    __Cr___rewrap_iter_T_T_75_2e6a1, __Cr___rewrap_iter_T_T_75_3dc93, __Cr___rewrap_iter_T_T_75_b84a3,
    __Cr___unwrap_iter_T_62_4b333, __Cr___unwrap_iter_T_62_5a597, __Cr___unwrap_iter_T_62_94129,
};
use crate::lib::__algorithm::unwrap_range::{
    __Cr___rewrap_range_T_T_46_1c8f7, __Cr___rewrap_range_T_T_46_45445, __Cr___rewrap_range_T_T_46_4586f,
    __Cr___rewrap_range_T_T_46_6ca5d, __Cr___rewrap_range_T_T_46_974fb, __Cr___unwrap_range_T_T_35_4158b,
    __Cr___unwrap_range_T_T_35_8a49b, __Cr___unwrap_range_T_T_35_8c377,
};
use crate::lib::__bit_reference::__bit_iterator___bitset_2_128_0;
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::move_iterator::move_iterator;
use crate::lib::__iterator::reverse_iterator::{reverse_iterator, reverse_iterator_pair_i32_Node_ptr_ptr};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Inspectable_231ba, __Cr_unique_ptr_Task_abff1, unique_ptr_CompilationEventCallback,
    unique_ptr_CpuProfile, unique_ptr_HeapSnapshot, unique_ptr_array_PersistentNode_256,
};
use crate::lib::__string::constexpr_c_functions::__Cr___constexpr_memmove_T_T___element_count_207_60101;
use crate::lib::__utility::pair::{pair, pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8};
use crate::lib::__vector::vector::{vector_JsType, vector_MemoryRange};
use crate::lib::deque::{__deque_iterator_31f5, __deque_iterator_fe89};
use crate::lib::regex::sub_match;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::lib::tuple::tuple_ValueNode_ptr_i32;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::compiler::turboshaft::index::{OpIndex, V};
use crate::src::execution::frames::FrameSummary;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
use crate::src::inspector::v8_stack_trace_impl::StackFrame;
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_Nestability;
use crate::src::objects::objects::Object;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::wasm_code_manager::UnpublishedWasmCode;
use crate::src::wasm::wasm_debug::DebugInfoImpl_CachedDebuggingCode;
use crate::src::wasm::wasm_engine::WeakScriptHandle;
use crate::src::wasm::wasm_serialization::DeserializationUnit;

#[inline]
pub unsafe fn __copy_backward_trivial_impl_const_usize_usize(
    __first: *const usize,
    __last: *const usize,
    mut __result: *mut usize,
) -> __in_out_result<*const usize, *mut usize> {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __Cr___constexpr_memmove_T_T___element_count_207_60101::<usize>(__result, __first, n);
    __in_out_result::<*const usize, *mut usize> { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_4ca6(
    __first: *const usize,
    __last: *const usize,
    __out_first: *mut usize,
) -> __in_out_result<*const usize, *mut usize> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const usize>(__first, __last);
    let result = rt::zeroed!(__copy_backward_impl__ClassicAlgPolicy).call_const_usize_usize_0(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut usize>(__out_first),
    );
    __in_out_result::<*const usize, *mut usize> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<usize>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<usize>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_a874(
    __first: *const sub_match<*const i8>,
    __last: *const sub_match<*const i8>,
    __out_first: *mut sub_match<*const i8>,
) -> __in_out_result_6390 {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const sub_match<*const i8>>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_9673(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut sub_match<*const i8>>(__out_first),
    );
    __in_out_result_6390 {
        __in_: __Cr___rewrap_range_T_T_46_45445::<sub_match<*const i8>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<sub_match<*const i8>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_7c0b(
    __first: *const basic_string<i8>,
    __last: *const basic_string<i8>,
    __out_first: *mut basic_string<i8>,
) -> __in_out_result_const_string_ptr_string_ptr {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const basic_string<i8>>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_string_ptr(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__out_first),
    );
    __in_out_result_const_string_ptr_string_ptr {
        __in_: __Cr___rewrap_range_T_T_46_45445::<basic_string<i8>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<basic_string<i8>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_6055(
    __first: *const vector_JsType,
    __last: *const vector_JsType,
    __out_first: *mut vector_JsType,
) -> __in_out_result<*const vector_JsType, *mut vector_JsType> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const vector_JsType>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_9a38(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut vector_JsType>(__out_first),
    );
    __in_out_result::<*const vector_JsType, *mut vector_JsType> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<vector_JsType>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<vector_JsType>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_1770(
    __first: *const u8,
    __last: *const u8,
    __out_first: __wrap_iter<*mut u8>,
) -> __in_out_result_const_u8_ptr___wrap_iter_u8_ptr {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const u8>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_115_c2c5b::<u8>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_94129::<*mut u8>(__out_first),
    );
    __in_out_result_const_u8_ptr___wrap_iter_u8_ptr {
        __in_: __Cr___rewrap_range_T_T_46_45445::<u8>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_b84a3::<u8>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_4730(
    __first: *const u8,
    __last: *const u8,
    __out_first: *mut u16,
) -> __in_out_result<*const u8, *mut u16> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const u8>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_const_u8_ptr_eae5(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut u16>(__out_first),
    );
    __in_out_result::<*const u8, *mut u16> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<u8>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<u16>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_bed8(
    __first: *const u16,
    __last: *const u16,
    __out_first: *mut u8,
) -> __in_out_result<*const u16, *mut u8> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const u16>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_const_u16_ptr_dec5(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut u8>(__out_first),
    );
    __in_out_result::<*const u16, *mut u8> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<u16>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<u8>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_55db(
    __first: __bit_iterator___bitset_2_128_0,
    __last: __bit_iterator___bitset_2_128_0,
    __out_first: __bit_iterator___bitset_2_128_0,
) -> __in_out_result<__bit_iterator___bitset_2_128_0, __bit_iterator___bitset_2_128_0> {
    let range = __Cr___unwrap_range_T_T_35_8a49b::<__bit_iterator___bitset_2_128_0>(__first, __last);
    let result = __copy_impl::call_ee52(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<__bit_iterator___bitset_2_128_0>(__out_first),
    );
    __in_out_result::<__bit_iterator___bitset_2_128_0, __bit_iterator___bitset_2_128_0> {
        __in_: __Cr___rewrap_range_T_T_46_974fb::<__bit_iterator___bitset_2_128_0>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<__bit_iterator___bitset_2_128_0>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_02d8(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __out_first: back_insert_iterator<basic_string<i8>>,
) -> __in_out_result_f4e4 {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*const i8>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_const_i8_ptr_a69a(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<back_insert_iterator<basic_string<i8>>>(__out_first),
    );
    __in_out_result_f4e4 {
        __in_: __Cr___rewrap_range_T_T_46_6ca5d::<i8>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<back_insert_iterator<basic_string<i8>>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_15f3(
    __first: __wrap_iter<*const pair_span_const_u8_span_const_u8>,
    __last: __wrap_iter<*const pair_span_const_u8_span_const_u8>,
    __out_first: *mut pair_span_const_u8_span_const_u8,
) -> __in_out_result_47f6 {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*const pair_span_const_u8_span_const_u8>(__first, __last);
    let result = rt::zeroed!(__copy_impl)
        .__Cr_call_T_T_T_const_50_0d9b7::<__Cr_span_af3c9<u8, *const u8>, __Cr_span_af3c9<u8, *const u8>>(
            range.first,
            range.second,
            __Cr___unwrap_iter_T_62_5a597::<*mut pair_span_const_u8_span_const_u8>(__out_first),
        );
    __in_out_result_47f6 {
        __in_: __Cr___rewrap_range_T_T_46_6ca5d::<pair_span_const_u8_span_const_u8>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<pair_span_const_u8_span_const_u8>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_e3f8(
    __first: __wrap_iter<*mut u8>,
    __last: __wrap_iter<*mut u8>,
    __out_first: __wrap_iter<*mut u8>,
) -> __in_out_result_a6b9 {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*mut u8>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_115_5fc7b::<u8>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_94129::<*mut u8>(__out_first),
    );
    __in_out_result_a6b9 {
        __in_: __Cr___rewrap_range_T_T_46_4586f::<u8>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_b84a3::<u8>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_c07e(
    __first: __wrap_iter<*mut WasmCompilationUnit>,
    __last: __wrap_iter<*mut WasmCompilationUnit>,
    __out_first: *mut WasmCompilationUnit,
) -> __in_out_result_f256 {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*mut WasmCompilationUnit>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_115_f4c73::<WasmCompilationUnit, 7>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut WasmCompilationUnit>(__out_first),
    );
    __in_out_result_f256 {
        __in_: __Cr___rewrap_range_T_T_46_4586f::<WasmCompilationUnit>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<WasmCompilationUnit>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_2162(
    __first: move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
    __last: move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
    __out_first: *mut __Cr_unique_ptr_Task_abff1,
) -> __in_out_result_d2f4 {
    let range = __Cr___unwrap_range_T_T_35_8a49b::<move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>>(
        __first, __last,
    );
    let result = rt::zeroed!(__copy_impl).call_00b7(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut __Cr_unique_ptr_Task_abff1>(__out_first),
    );
    __in_out_result_d2f4 {
        __in_: __Cr___rewrap_range_T_T_46_974fb::<move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>>(
            __first,
            result.__in_,
        ),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<__Cr_unique_ptr_Task_abff1>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_89db(
    __first: move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
    __last: move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
    __out_first: *mut MemoryPool_PooledVirtualMemory,
) -> __in_out_result_9e08 {
    let range = __Cr___unwrap_range_T_T_35_8a49b::<move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>>(
        __first, __last,
    );
    let result = rt::zeroed!(__copy_impl).call_ce3b(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut MemoryPool_PooledVirtualMemory>(__out_first),
    );
    __in_out_result_9e08 {
        __in_: __Cr___rewrap_range_T_T_46_974fb::<move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>>(
            __first,
            result.__in_,
        ),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<MemoryPool_PooledVirtualMemory>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_2d9d(
    __first: move_iterator<__wrap_iter<*mut PooledPage>>,
    __last: move_iterator<__wrap_iter<*mut PooledPage>>,
    __out_first: *mut PooledPage,
) -> __in_out_result_0927 {
    let range = __Cr___unwrap_range_T_T_35_8a49b::<move_iterator<__wrap_iter<*mut PooledPage>>>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_5fa2(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut PooledPage>(__out_first),
    );
    __in_out_result_0927 {
        __in_: __Cr___rewrap_range_T_T_46_974fb::<move_iterator<__wrap_iter<*mut PooledPage>>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<PooledPage>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_3b9a(
    __first: move_iterator<__wrap_iter<*mut DeserializationUnit>>,
    __last: move_iterator<__wrap_iter<*mut DeserializationUnit>>,
    __out_first: *mut DeserializationUnit,
) -> __in_out_result_4490 {
    let range =
        __Cr___unwrap_range_T_T_35_8a49b::<move_iterator<__wrap_iter<*mut DeserializationUnit>>>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_ce68(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DeserializationUnit>(__out_first),
    );
    __in_out_result_4490 {
        __in_: __Cr___rewrap_range_T_T_46_974fb::<move_iterator<__wrap_iter<*mut DeserializationUnit>>>(
            __first,
            result.__in_,
        ),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<DeserializationUnit>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_14d5(
    __first: move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>,
    __last: move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>,
    __out_first: *mut UnpublishedWasmCode,
) -> __in_out_result_0aba {
    let range =
        __Cr___unwrap_range_T_T_35_8a49b::<move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_6078(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut UnpublishedWasmCode>(__out_first),
    );
    __in_out_result_0aba {
        __in_: __Cr___rewrap_range_T_T_46_974fb::<move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>>(
            __first,
            result.__in_,
        ),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<UnpublishedWasmCode>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_963a(
    __first: *mut MemoryRange,
    __last: *mut MemoryRange,
    __out_first: back_insert_iterator<vector_MemoryRange>,
) -> __in_out_result_MemoryRange_ptr_b1f4 {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut MemoryRange>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_50_aced5::<MemoryRange>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<back_insert_iterator<vector_MemoryRange>>(__out_first),
    );
    __in_out_result_MemoryRange_ptr_b1f4 {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<MemoryRange>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<back_insert_iterator<vector_MemoryRange>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_bd15(
    __first: *mut V<Object>,
    __last: *mut V<Object>,
    __out_first: *mut OpIndex,
) -> __in_out_result_V_Object_ptr_OpIndex_ptr {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut V<Object>>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_V_Object_ptr_5687(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut OpIndex>(__out_first),
    );
    __in_out_result_V_Object_ptr_OpIndex_ptr {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<V<Object>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<OpIndex>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_0fe4(
    __first: __deque_iterator_fe89,
    __last: __deque_iterator_fe89,
    __out_first: __deque_iterator_fe89,
) -> __in_out_result<__deque_iterator_fe89, __deque_iterator_fe89> {
    let range = __Cr___unwrap_range_T_T_35_8a49b::<__deque_iterator_fe89>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_0616(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<__deque_iterator_fe89>(__out_first),
    );
    __in_out_result::<__deque_iterator_fe89, __deque_iterator_fe89> {
        __in_: __Cr___rewrap_range_T_T_46_974fb::<__deque_iterator_fe89>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<__deque_iterator_fe89>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_69a7(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __out_first: __deque_iterator_31f5,
) -> __in_out_result<__deque_iterator_31f5, __deque_iterator_31f5> {
    let range = __Cr___unwrap_range_T_T_35_8a49b::<__deque_iterator_31f5>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_680b(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<__deque_iterator_31f5>(__out_first),
    );
    __in_out_result::<__deque_iterator_31f5, __deque_iterator_31f5> {
        __in_: __Cr___rewrap_range_T_T_46_974fb::<__deque_iterator_31f5>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<__deque_iterator_31f5>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_04be(
    __first: *mut pair_span_const_u8_span_const_u8,
    __last: *mut pair_span_const_u8_span_const_u8,
    __out_first: *mut pair_span_const_u8_span_const_u8,
) -> __in_out_result<*mut pair_span_const_u8_span_const_u8, *mut pair_span_const_u8_span_const_u8> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut pair_span_const_u8_span_const_u8>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_d43f(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut pair_span_const_u8_span_const_u8>(__out_first),
    );
    __in_out_result::<*mut pair_span_const_u8_span_const_u8, *mut pair_span_const_u8_span_const_u8> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<pair_span_const_u8_span_const_u8>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<pair_span_const_u8_span_const_u8>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_788c(
    __first: *mut pair_span_const_u8_f2cd,
    __last: *mut pair_span_const_u8_f2cd,
    __out_first: *mut pair_span_const_u8_f2cd,
) -> __in_out_result<*mut pair_span_const_u8_f2cd, *mut pair_span_const_u8_f2cd> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut pair_span_const_u8_f2cd>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_48ba(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut pair_span_const_u8_f2cd>(__out_first),
    );
    __in_out_result::<*mut pair_span_const_u8_f2cd, *mut pair_span_const_u8_f2cd> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<pair_span_const_u8_f2cd>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<pair_span_const_u8_f2cd>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2766(
    __first: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    __last: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    __out_first: __deque_iterator_fe89,
) -> __in_out_result_8d70 {
    let range = __Cr___unwrap_range_T_T_35_8c377::<
        *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    >(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_93d6(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<__deque_iterator_fe89>(__out_first),
    );
    __in_out_result_8d70 {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<
            pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
        >(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<__deque_iterator_fe89>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ec99(
    __first: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    __last: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    __out_first: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
) -> __in_out_result_6aa4 {
    let range = __Cr___unwrap_range_T_T_35_8c377::<
        *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    >(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_8660(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>>(
            __out_first,
        ),
    );
    __in_out_result_6aa4 {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<
            pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
        >(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<
            pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
        >(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_3969(
    __first: *mut basic_string<i8>,
    __last: *mut basic_string<i8>,
    __out_first: *mut basic_string<i8>,
) -> __in_out_result_string_ptr_string_ptr {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut basic_string<i8>>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .__Cr_call_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_const_45_e8550(
            range.first,
            range.second,
            __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__out_first),
        );
    __in_out_result_string_ptr_string_ptr {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<basic_string<i8>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<basic_string<i8>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_d85e(
    __first: *mut __Cr_unique_ptr_Task_abff1,
    __last: *mut __Cr_unique_ptr_Task_abff1,
    __out_first: *mut __Cr_unique_ptr_Task_abff1,
) -> __in_out_result<*mut __Cr_unique_ptr_Task_abff1, *mut __Cr_unique_ptr_Task_abff1> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut __Cr_unique_ptr_Task_abff1>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_1e63(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut __Cr_unique_ptr_Task_abff1>(__out_first),
    );
    __in_out_result::<*mut __Cr_unique_ptr_Task_abff1, *mut __Cr_unique_ptr_Task_abff1> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<__Cr_unique_ptr_Task_abff1>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<__Cr_unique_ptr_Task_abff1>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_7c22(
    __first: *mut __Cr_unique_ptr_Inspectable_231ba,
    __last: *mut __Cr_unique_ptr_Inspectable_231ba,
    __out_first: *mut __Cr_unique_ptr_Inspectable_231ba,
) -> __in_out_result<*mut __Cr_unique_ptr_Inspectable_231ba, *mut __Cr_unique_ptr_Inspectable_231ba> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut __Cr_unique_ptr_Inspectable_231ba>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_219b(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut __Cr_unique_ptr_Inspectable_231ba>(__out_first),
    );
    __in_out_result::<*mut __Cr_unique_ptr_Inspectable_231ba, *mut __Cr_unique_ptr_Inspectable_231ba> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<__Cr_unique_ptr_Inspectable_231ba>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<__Cr_unique_ptr_Inspectable_231ba>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_6ce6(
    __first: *mut MemoryPool_PooledVirtualMemory,
    __last: *mut MemoryPool_PooledVirtualMemory,
    __out_first: *mut MemoryPool_PooledVirtualMemory,
) -> __in_out_result<*mut MemoryPool_PooledVirtualMemory, *mut MemoryPool_PooledVirtualMemory> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut MemoryPool_PooledVirtualMemory>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_1e8f(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut MemoryPool_PooledVirtualMemory>(__out_first),
    );
    __in_out_result::<*mut MemoryPool_PooledVirtualMemory, *mut MemoryPool_PooledVirtualMemory> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<MemoryPool_PooledVirtualMemory>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<MemoryPool_PooledVirtualMemory>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_016e(
    __first: *mut PooledPage,
    __last: *mut PooledPage,
    __out_first: *mut PooledPage,
) -> __in_out_result<*mut PooledPage, *mut PooledPage> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut PooledPage>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_PooledPage_ptr_e9cf(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut PooledPage>(__out_first),
    );
    __in_out_result::<*mut PooledPage, *mut PooledPage> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<PooledPage>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<PooledPage>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_a0fc(
    __first: *mut *mut TurbofanCompilationJob,
    __last: *mut *mut TurbofanCompilationJob,
    __out_first: __deque_iterator_31f5,
) -> __in_out_result<*mut *mut TurbofanCompilationJob, __deque_iterator_31f5> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut *mut TurbofanCompilationJob>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_4107(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<__deque_iterator_31f5>(__out_first),
    );
    __in_out_result::<*mut *mut TurbofanCompilationJob, __deque_iterator_31f5> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<*mut TurbofanCompilationJob>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<__deque_iterator_31f5>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_d770(
    __first: *mut DebugInfoImpl_CachedDebuggingCode,
    __last: *mut DebugInfoImpl_CachedDebuggingCode,
    __out_first: *mut DebugInfoImpl_CachedDebuggingCode,
) -> __in_out_result<*mut DebugInfoImpl_CachedDebuggingCode, *mut DebugInfoImpl_CachedDebuggingCode> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut DebugInfoImpl_CachedDebuggingCode>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_5db4(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DebugInfoImpl_CachedDebuggingCode>(__out_first),
    );
    __in_out_result::<*mut DebugInfoImpl_CachedDebuggingCode, *mut DebugInfoImpl_CachedDebuggingCode> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<DebugInfoImpl_CachedDebuggingCode>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<DebugInfoImpl_CachedDebuggingCode>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_4216(
    __first: *mut DeserializationUnit,
    __last: *mut DeserializationUnit,
    __out_first: *mut DeserializationUnit,
) -> __in_out_result<*mut DeserializationUnit, *mut DeserializationUnit> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut DeserializationUnit>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_5835(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DeserializationUnit>(__out_first),
    );
    __in_out_result::<*mut DeserializationUnit, *mut DeserializationUnit> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<DeserializationUnit>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<DeserializationUnit>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_d4ec(
    __first: *mut UnpublishedWasmCode,
    __last: *mut UnpublishedWasmCode,
    __out_first: *mut UnpublishedWasmCode,
) -> __in_out_result<*mut UnpublishedWasmCode, *mut UnpublishedWasmCode> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut UnpublishedWasmCode>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_1191(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut UnpublishedWasmCode>(__out_first),
    );
    __in_out_result::<*mut UnpublishedWasmCode, *mut UnpublishedWasmCode> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<UnpublishedWasmCode>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<UnpublishedWasmCode>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e67b(
    __first: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    __last: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    __out_first: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
) -> __in_out_result_85a9 {
    let range =
        __Cr___unwrap_range_T_T_35_8c377::<*mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_b986(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>(__out_first),
    );
    __in_out_result_85a9 {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>(
            __first,
            result.__in_,
        ),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>(
            __out_first,
            result.__out_,
        ),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e512(
    __first: __deque_iterator_fe89,
    __last: __deque_iterator_fe89,
    __out_first: __deque_iterator_fe89,
) -> __in_out_result<__deque_iterator_fe89, __deque_iterator_fe89> {
    let range = __Cr___unwrap_range_T_T_35_8a49b::<__deque_iterator_fe89>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_b94c(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<__deque_iterator_fe89>(__out_first),
    );
    __in_out_result::<__deque_iterator_fe89, __deque_iterator_fe89> {
        __in_: __Cr___rewrap_range_T_T_46_974fb::<__deque_iterator_fe89>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<__deque_iterator_fe89>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f954(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __out_first: __deque_iterator_31f5,
) -> __in_out_result<__deque_iterator_31f5, __deque_iterator_31f5> {
    let range = __Cr___unwrap_range_T_T_35_8a49b::<__deque_iterator_31f5>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_f0f5(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<__deque_iterator_31f5>(__out_first),
    );
    __in_out_result::<__deque_iterator_31f5, __deque_iterator_31f5> {
        __in_: __Cr___rewrap_range_T_T_46_974fb::<__deque_iterator_31f5>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<__deque_iterator_31f5>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_48f0(
    __first: *mut pair_span_const_u8_f2cd,
    __last: *mut pair_span_const_u8_f2cd,
    __out_first: __wrap_iter<*mut pair_span_const_u8_f2cd>,
) -> __in_out_result_0abd {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut pair_span_const_u8_f2cd>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_539e(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_94129::<*mut pair_span_const_u8_f2cd>(__out_first),
    );
    __in_out_result_0abd {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<pair_span_const_u8_f2cd>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_b84a3::<pair_span_const_u8_f2cd>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b82b(
    __first: *mut pair_span_const_u8_f2cd,
    __last: *mut pair_span_const_u8_f2cd,
    __out_first: *mut pair_span_const_u8_f2cd,
) -> __in_out_result<*mut pair_span_const_u8_f2cd, *mut pair_span_const_u8_f2cd> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut pair_span_const_u8_f2cd>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_539e(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut pair_span_const_u8_f2cd>(__out_first),
    );
    __in_out_result::<*mut pair_span_const_u8_f2cd, *mut pair_span_const_u8_f2cd> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<pair_span_const_u8_f2cd>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<pair_span_const_u8_f2cd>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_3f2f(
    __first: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    __last: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    __out_first: __deque_iterator_fe89,
) -> __in_out_result_8d70 {
    let range = __Cr___unwrap_range_T_T_35_8c377::<
        *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    >(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_cc83(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<__deque_iterator_fe89>(__out_first),
    );
    __in_out_result_8d70 {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<
            pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
        >(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<__deque_iterator_fe89>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_0787(
    __first: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    __last: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    __out_first: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
) -> __in_out_result_6aa4 {
    let range = __Cr___unwrap_range_T_T_35_8c377::<
        *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    >(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_2055(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>>(
            __out_first,
        ),
    );
    __in_out_result_6aa4 {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<
            pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
        >(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<
            pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
        >(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ff04(
    __first: reverse_iterator_pair_i32_Node_ptr_ptr,
    __last: reverse_iterator_pair_i32_Node_ptr_ptr,
    __out_first: reverse_iterator_pair_i32_Node_ptr_ptr,
) -> __in_out_result<reverse_iterator_pair_i32_Node_ptr_ptr, reverse_iterator_pair_i32_Node_ptr_ptr> {
    let range = __Cr___unwrap_range_T_T_35_8a49b::<reverse_iterator_pair_i32_Node_ptr_ptr>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_2721(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<reverse_iterator_pair_i32_Node_ptr_ptr>(__out_first),
    );
    __in_out_result::<reverse_iterator_pair_i32_Node_ptr_ptr, reverse_iterator_pair_i32_Node_ptr_ptr> {
        __in_: __Cr___rewrap_range_T_T_46_974fb::<reverse_iterator_pair_i32_Node_ptr_ptr>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<reverse_iterator_pair_i32_Node_ptr_ptr>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_94af(
    __first: reverse_iterator<*mut pair_span_const_u8_f2cd>,
    __last: reverse_iterator<*mut pair_span_const_u8_f2cd>,
    __out_first: reverse_iterator<__wrap_iter<*mut pair_span_const_u8_f2cd>>,
) -> __in_out_result_08ad {
    let range = __Cr___unwrap_range_T_T_35_8a49b::<reverse_iterator<*mut pair_span_const_u8_f2cd>>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_1404(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<reverse_iterator<__wrap_iter<*mut pair_span_const_u8_f2cd>>>(__out_first),
    );
    __in_out_result_08ad {
        __in_: __Cr___rewrap_range_T_T_46_974fb::<reverse_iterator<*mut pair_span_const_u8_f2cd>>(
            __first,
            result.__in_,
        ),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<reverse_iterator<__wrap_iter<*mut pair_span_const_u8_f2cd>>>(
            __out_first,
            result.__out_,
        ),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c2f4(
    __first: *mut shared_ptr<StackFrame>,
    __last: *mut shared_ptr<StackFrame>,
    __out_first: *mut shared_ptr<StackFrame>,
) -> __in_out_result_bb94 {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut shared_ptr<StackFrame>>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_179f(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut shared_ptr<StackFrame>>(__out_first),
    );
    __in_out_result_bb94 {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<shared_ptr<StackFrame>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<shared_ptr<StackFrame>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8dc6(
    __first: *mut basic_string<i8>,
    __last: *mut basic_string<i8>,
    __out_first: *mut basic_string<i8>,
) -> __in_out_result_string_ptr_string_ptr {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut basic_string<i8>>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_string_ptr(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__out_first),
    );
    __in_out_result_string_ptr_string_ptr {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<basic_string<i8>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<basic_string<i8>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c287(
    __first: *mut tuple_ValueNode_ptr_i32,
    __last: *mut tuple_ValueNode_ptr_i32,
    __out_first: *mut tuple_ValueNode_ptr_i32,
) -> __in_out_result<*mut tuple_ValueNode_ptr_i32, *mut tuple_ValueNode_ptr_i32> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut tuple_ValueNode_ptr_i32>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_ead3(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_ValueNode_ptr_i32>(__out_first),
    );
    __in_out_result::<*mut tuple_ValueNode_ptr_i32, *mut tuple_ValueNode_ptr_i32> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<tuple_ValueNode_ptr_i32>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<tuple_ValueNode_ptr_i32>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b47e(
    __first: *mut unique_ptr_array_PersistentNode_256,
    __last: *mut unique_ptr_array_PersistentNode_256,
    __out_first: *mut unique_ptr_array_PersistentNode_256,
) -> __in_out_result<*mut unique_ptr_array_PersistentNode_256, *mut unique_ptr_array_PersistentNode_256> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut unique_ptr_array_PersistentNode_256>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_ecdd(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut unique_ptr_array_PersistentNode_256>(__out_first),
    );
    __in_out_result::<*mut unique_ptr_array_PersistentNode_256, *mut unique_ptr_array_PersistentNode_256> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<unique_ptr_array_PersistentNode_256>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<unique_ptr_array_PersistentNode_256>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e8ed(
    __first: *mut unique_ptr_CpuProfile,
    __last: *mut unique_ptr_CpuProfile,
    __out_first: *mut unique_ptr_CpuProfile,
) -> __in_out_result<*mut unique_ptr_CpuProfile, *mut unique_ptr_CpuProfile> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut unique_ptr_CpuProfile>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_0752(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut unique_ptr_CpuProfile>(__out_first),
    );
    __in_out_result::<*mut unique_ptr_CpuProfile, *mut unique_ptr_CpuProfile> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<unique_ptr_CpuProfile>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<unique_ptr_CpuProfile>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b30f(
    __first: *mut unique_ptr_HeapSnapshot,
    __last: *mut unique_ptr_HeapSnapshot,
    __out_first: *mut unique_ptr_HeapSnapshot,
) -> __in_out_result<*mut unique_ptr_HeapSnapshot, *mut unique_ptr_HeapSnapshot> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut unique_ptr_HeapSnapshot>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_40a0(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut unique_ptr_HeapSnapshot>(__out_first),
    );
    __in_out_result::<*mut unique_ptr_HeapSnapshot, *mut unique_ptr_HeapSnapshot> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<unique_ptr_HeapSnapshot>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<unique_ptr_HeapSnapshot>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_48a6(
    __first: *mut unique_ptr_CompilationEventCallback,
    __last: *mut unique_ptr_CompilationEventCallback,
    __out_first: *mut unique_ptr_CompilationEventCallback,
) -> __in_out_result<*mut unique_ptr_CompilationEventCallback, *mut unique_ptr_CompilationEventCallback> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut unique_ptr_CompilationEventCallback>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_0987(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut unique_ptr_CompilationEventCallback>(__out_first),
    );
    __in_out_result::<*mut unique_ptr_CompilationEventCallback, *mut unique_ptr_CompilationEventCallback> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<unique_ptr_CompilationEventCallback>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<unique_ptr_CompilationEventCallback>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_373d(
    __first: *mut __Cr_unique_ptr_Inspectable_231ba,
    __last: *mut __Cr_unique_ptr_Inspectable_231ba,
    __out_first: *mut __Cr_unique_ptr_Inspectable_231ba,
) -> __in_out_result<*mut __Cr_unique_ptr_Inspectable_231ba, *mut __Cr_unique_ptr_Inspectable_231ba> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut __Cr_unique_ptr_Inspectable_231ba>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_e5d8(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut __Cr_unique_ptr_Inspectable_231ba>(__out_first),
    );
    __in_out_result::<*mut __Cr_unique_ptr_Inspectable_231ba, *mut __Cr_unique_ptr_Inspectable_231ba> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<__Cr_unique_ptr_Inspectable_231ba>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<__Cr_unique_ptr_Inspectable_231ba>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f51e(
    __first: *mut FrameSummary,
    __last: *mut FrameSummary,
    __out_first: *mut FrameSummary,
) -> __in_out_result<*mut FrameSummary, *mut FrameSummary> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut FrameSummary>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_FrameSummary_ptr_567b(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut FrameSummary>(__out_first),
    );
    __in_out_result::<*mut FrameSummary, *mut FrameSummary> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<FrameSummary>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<FrameSummary>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2f9a(
    __first: *mut MemoryPool_PooledVirtualMemory,
    __last: *mut MemoryPool_PooledVirtualMemory,
    __out_first: *mut MemoryPool_PooledVirtualMemory,
) -> __in_out_result<*mut MemoryPool_PooledVirtualMemory, *mut MemoryPool_PooledVirtualMemory> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut MemoryPool_PooledVirtualMemory>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_9f2f(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut MemoryPool_PooledVirtualMemory>(__out_first),
    );
    __in_out_result::<*mut MemoryPool_PooledVirtualMemory, *mut MemoryPool_PooledVirtualMemory> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<MemoryPool_PooledVirtualMemory>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<MemoryPool_PooledVirtualMemory>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_1bc0(
    __first: *mut PooledPage,
    __last: *mut PooledPage,
    __out_first: *mut PooledPage,
) -> __in_out_result<*mut PooledPage, *mut PooledPage> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut PooledPage>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_PooledPage_ptr_1026(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut PooledPage>(__out_first),
    );
    __in_out_result::<*mut PooledPage, *mut PooledPage> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<PooledPage>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<PooledPage>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e411(
    __first: *mut *mut TurbofanCompilationJob,
    __last: *mut *mut TurbofanCompilationJob,
    __out_first: __deque_iterator_31f5,
) -> __in_out_result<*mut *mut TurbofanCompilationJob, __deque_iterator_31f5> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut *mut TurbofanCompilationJob>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_2182(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<__deque_iterator_31f5>(__out_first),
    );
    __in_out_result::<*mut *mut TurbofanCompilationJob, __deque_iterator_31f5> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<*mut TurbofanCompilationJob>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<__deque_iterator_31f5>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_09c4(
    __first: *mut WeakScriptHandle,
    __last: *mut WeakScriptHandle,
    __out_first: *mut WeakScriptHandle,
) -> __in_out_result<*mut WeakScriptHandle, *mut WeakScriptHandle> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut WeakScriptHandle>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_75b2(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut WeakScriptHandle>(__out_first),
    );
    __in_out_result::<*mut WeakScriptHandle, *mut WeakScriptHandle> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<WeakScriptHandle>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<WeakScriptHandle>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_bee1(
    __first: *mut DebugInfoImpl_CachedDebuggingCode,
    __last: *mut DebugInfoImpl_CachedDebuggingCode,
    __out_first: *mut DebugInfoImpl_CachedDebuggingCode,
) -> __in_out_result<*mut DebugInfoImpl_CachedDebuggingCode, *mut DebugInfoImpl_CachedDebuggingCode> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut DebugInfoImpl_CachedDebuggingCode>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_97a6(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DebugInfoImpl_CachedDebuggingCode>(__out_first),
    );
    __in_out_result::<*mut DebugInfoImpl_CachedDebuggingCode, *mut DebugInfoImpl_CachedDebuggingCode> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<DebugInfoImpl_CachedDebuggingCode>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<DebugInfoImpl_CachedDebuggingCode>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_d7c8(
    __first: *mut String16,
    __last: *mut String16,
    __out_first: *mut String16,
) -> __in_out_result<*mut String16, *mut String16> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut String16>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_String16_ptr_0054(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut String16>(__out_first),
    );
    __in_out_result::<*mut String16, *mut String16> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<String16>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<String16>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c19e(
    __first: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __last: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __out_first: *mut V8ProfilerAgentImpl_ProfileDescriptor,
) -> __in_out_result<*mut V8ProfilerAgentImpl_ProfileDescriptor, *mut V8ProfilerAgentImpl_ProfileDescriptor> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut V8ProfilerAgentImpl_ProfileDescriptor>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_5aa5(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut V8ProfilerAgentImpl_ProfileDescriptor>(__out_first),
    );
    __in_out_result::<*mut V8ProfilerAgentImpl_ProfileDescriptor, *mut V8ProfilerAgentImpl_ProfileDescriptor> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<V8ProfilerAgentImpl_ProfileDescriptor>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<V8ProfilerAgentImpl_ProfileDescriptor>(__out_first, result.__out_),
    }
}
