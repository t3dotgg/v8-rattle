//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move_backward.h

use crate::lib::__algorithm::for_each_segment::{__for_each_segment_backward_1b66, __for_each_segment_backward_f52c};
use crate::lib::__algorithm::in_out_result::{
    __in_out_result, __in_out_result_6aa4, __in_out_result_8d70, __in_out_result_string_ptr_string_ptr,
};
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::move_backward::{
    __Cr___move_backward_T_T_T_117_78beb, __move_backward_impl__ClassicAlgPolicy, __move_backward_impl_call_Lambda,
};
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Inspectable_231ba, __Cr_unique_ptr_Task_abff1};
use crate::lib::__utility::pair::{pair, pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8};
use crate::lib::deque::{__deque_iterator_31f5, __deque_iterator_fe89, __segmented_iterator_traits};
use crate::lib::string::basic_string;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::copies::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters_016e, __copy_move_unwrap_iters_04be, __copy_move_unwrap_iters_0fe4,
    __copy_move_unwrap_iters_2766, __copy_move_unwrap_iters_3969, __copy_move_unwrap_iters_4216,
    __copy_move_unwrap_iters_69a7, __copy_move_unwrap_iters_6ce6, __copy_move_unwrap_iters_788c,
    __copy_move_unwrap_iters_7c22, __copy_move_unwrap_iters_a0fc, __copy_move_unwrap_iters_d4ec,
    __copy_move_unwrap_iters_d770, __copy_move_unwrap_iters_d85e, __copy_move_unwrap_iters_ec99,
};
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_Nestability;
use crate::src::wasm::wasm_code_manager::UnpublishedWasmCode;
use crate::src::wasm::wasm_debug::DebugInfoImpl_CachedDebuggingCode;
use crate::src::wasm::wasm_serialization::DeserializationUnit;

impl __move_backward_impl__ClassicAlgPolicy {
    #[inline]
    pub unsafe fn call_d43f(
        self,
        __first: *mut pair_span_const_u8_span_const_u8,
        __last: *mut pair_span_const_u8_span_const_u8,
        mut __result: *mut pair_span_const_u8_span_const_u8,
    ) -> __in_out_result<*mut pair_span_const_u8_span_const_u8, *mut pair_span_const_u8_span_const_u8> {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<*mut pair_span_const_u8_span_const_u8>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 =
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair_span_const_u8_span_const_u8>(last_iter);
            __result = __result.sub(1);
            pair_span_const_u8_span_const_u8::__Cr_op_assign_T_a1b69(__result, a_1);
        }
        __in_out_result::<*mut pair_span_const_u8_span_const_u8, *mut pair_span_const_u8_span_const_u8> {
            __in_: original_last_iter,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn call_48ba(
        self,
        __first: *mut pair_span_const_u8_f2cd,
        __last: *mut pair_span_const_u8_f2cd,
        mut __result: *mut pair_span_const_u8_f2cd,
    ) -> __in_out_result<*mut pair_span_const_u8_f2cd, *mut pair_span_const_u8_f2cd> {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<*mut pair_span_const_u8_f2cd>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair_span_const_u8_f2cd>(last_iter);
            __result = __result.sub(1);
            pair_span_const_u8_f2cd::op_assign_pair_span_const_u8_f2cd_ref(__result, a_1);
        }
        __in_out_result::<*mut pair_span_const_u8_f2cd, *mut pair_span_const_u8_f2cd> {
            __in_: original_last_iter,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn call_8660(
        self,
        __first: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
        __last: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
        mut __result: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    ) -> __in_out_result_6aa4 {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<
            *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
        >(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
                pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
            >(last_iter);
            __result = __result.sub(1);
            pair::<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>::op_assign_pair_Nestability_unique_ptr_Task_ref(__result, a_1);
        }
        __in_out_result_6aa4 { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn __Cr_call_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_const_45_e8550(
        self,
        __first: *mut basic_string<i8>,
        __last: *mut basic_string<i8>,
        mut __result: *mut basic_string<i8>,
    ) -> __in_out_result_string_ptr_string_ptr {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<*mut basic_string<i8>>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(last_iter);
            __result = __result.sub(1);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(__result, a_1);
        }
        __in_out_result_string_ptr_string_ptr { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_1e63(
        self,
        __first: *mut __Cr_unique_ptr_Task_abff1,
        __last: *mut __Cr_unique_ptr_Task_abff1,
        mut __result: *mut __Cr_unique_ptr_Task_abff1,
    ) -> __in_out_result<*mut __Cr_unique_ptr_Task_abff1, *mut __Cr_unique_ptr_Task_abff1> {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<*mut __Cr_unique_ptr_Task_abff1>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<__Cr_unique_ptr_Task_abff1>(last_iter);
            __result = __result.sub(1);
            __Cr_unique_ptr_Task_abff1::__Cr_op_assign_unique_ptr_Task_ref_7f4da(__result, a_1);
        }
        __in_out_result::<*mut __Cr_unique_ptr_Task_abff1, *mut __Cr_unique_ptr_Task_abff1> {
            __in_: original_last_iter,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn call_219b(
        self,
        __first: *mut __Cr_unique_ptr_Inspectable_231ba,
        __last: *mut __Cr_unique_ptr_Inspectable_231ba,
        mut __result: *mut __Cr_unique_ptr_Inspectable_231ba,
    ) -> __in_out_result<*mut __Cr_unique_ptr_Inspectable_231ba, *mut __Cr_unique_ptr_Inspectable_231ba> {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<*mut __Cr_unique_ptr_Inspectable_231ba>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<__Cr_unique_ptr_Inspectable_231ba>(
                last_iter,
            );
            __result = __result.sub(1);
            __Cr_unique_ptr_Inspectable_231ba::op_assign_unique_ptr_Inspectable_ref(__result, a_1);
        }
        __in_out_result::<*mut __Cr_unique_ptr_Inspectable_231ba, *mut __Cr_unique_ptr_Inspectable_231ba> {
            __in_: original_last_iter,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn call_1e8f(
        self,
        __first: *mut MemoryPool_PooledVirtualMemory,
        __last: *mut MemoryPool_PooledVirtualMemory,
        mut __result: *mut MemoryPool_PooledVirtualMemory,
    ) -> __in_out_result<*mut MemoryPool_PooledVirtualMemory, *mut MemoryPool_PooledVirtualMemory> {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<*mut MemoryPool_PooledVirtualMemory>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 =
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<MemoryPool_PooledVirtualMemory>(last_iter);
            __result = __result.sub(1);
            MemoryPool_PooledVirtualMemory::op_assign(__result, a_1);
        }
        __in_out_result::<*mut MemoryPool_PooledVirtualMemory, *mut MemoryPool_PooledVirtualMemory> {
            __in_: original_last_iter,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn call_PooledPage_ptr_e9cf(
        self,
        __first: *mut PooledPage,
        __last: *mut PooledPage,
        mut __result: *mut PooledPage,
    ) -> __in_out_result<*mut PooledPage, *mut PooledPage> {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<*mut PooledPage>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<PooledPage>(last_iter);
            __result = __result.sub(1);
            PooledPage::op_assign(__result, a_1);
        }
        __in_out_result::<*mut PooledPage, *mut PooledPage> { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_5db4(
        self,
        __first: *mut DebugInfoImpl_CachedDebuggingCode,
        __last: *mut DebugInfoImpl_CachedDebuggingCode,
        mut __result: *mut DebugInfoImpl_CachedDebuggingCode,
    ) -> __in_out_result<*mut DebugInfoImpl_CachedDebuggingCode, *mut DebugInfoImpl_CachedDebuggingCode> {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<*mut DebugInfoImpl_CachedDebuggingCode>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<DebugInfoImpl_CachedDebuggingCode>(
                last_iter,
            );
            __result = __result.sub(1);
            DebugInfoImpl_CachedDebuggingCode::op_assign(__result, a_1);
        }
        __in_out_result::<*mut DebugInfoImpl_CachedDebuggingCode, *mut DebugInfoImpl_CachedDebuggingCode> {
            __in_: original_last_iter,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn call_5835(
        self,
        __first: *mut DeserializationUnit,
        __last: *mut DeserializationUnit,
        mut __result: *mut DeserializationUnit,
    ) -> __in_out_result<*mut DeserializationUnit, *mut DeserializationUnit> {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<*mut DeserializationUnit>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<DeserializationUnit>(last_iter);
            __result = __result.sub(1);
            DeserializationUnit::op_assign(__result, a_1);
        }
        __in_out_result::<*mut DeserializationUnit, *mut DeserializationUnit> {
            __in_: original_last_iter,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn call_1191(
        self,
        __first: *mut UnpublishedWasmCode,
        __last: *mut UnpublishedWasmCode,
        mut __result: *mut UnpublishedWasmCode,
    ) -> __in_out_result<*mut UnpublishedWasmCode, *mut UnpublishedWasmCode> {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next::<*mut UnpublishedWasmCode>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<UnpublishedWasmCode>(last_iter);
            __result = __result.sub(1);
            UnpublishedWasmCode::op_assign(__result, a_1);
        }
        __in_out_result::<*mut UnpublishedWasmCode, *mut UnpublishedWasmCode> {
            __in_: original_last_iter,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn call_0616(
        self,
        __first: __deque_iterator_fe89,
        __last: __deque_iterator_fe89,
        mut __result: __deque_iterator_fe89,
    ) -> __in_out_result<__deque_iterator_fe89, __deque_iterator_fe89> {
        __for_each_segment_backward_1b66(
            __first,
            __last,
            __move_backward_impl_call_Lambda::<__deque_iterator_fe89> { __result: &raw mut __result },
        );
        __in_out_result::<__deque_iterator_fe89, __deque_iterator_fe89> { __in_: __last, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_680b(
        self,
        __first: __deque_iterator_31f5,
        __last: __deque_iterator_31f5,
        mut __result: __deque_iterator_31f5,
    ) -> __in_out_result<__deque_iterator_31f5, __deque_iterator_31f5> {
        __for_each_segment_backward_f52c(
            __first,
            __last,
            __move_backward_impl_call_Lambda::<__deque_iterator_31f5> { __result: &raw mut __result },
        );
        __in_out_result::<__deque_iterator_31f5, __deque_iterator_31f5> { __in_: __last, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_93d6(
        self,
        __first: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
        mut __last: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
        __result: __deque_iterator_fe89,
    ) -> __in_out_result_8d70 {
        // When the range contains no elements, __result might not be a valid iterator
        if __first == __last {
            return __in_out_result_8d70 { __in_: __first, __out_: __result };
        }
        let orig_last = __last;
        let mut local_last = __segmented_iterator_traits::<__deque_iterator_fe89>::__local(__result);
        let mut segment_iterator = __segmented_iterator_traits::<__deque_iterator_fe89>::__segment(__result);
        loop {
            let local_first = __segmented_iterator_traits::<__deque_iterator_fe89>::__begin(segment_iterator);
            let size: isize = rt::ptr_diff(local_last, local_first).min(rt::ptr_diff(__last, __first));
            let iter = __move_backward_73bb(__last.offset(size.wrapping_neg()), __last, local_last).__out_;
            __last = __last.offset(size.wrapping_neg());
            if __first == __last {
                return __in_out_result_8d70 {
                    __in_: orig_last,
                    __out_: __segmented_iterator_traits::<__deque_iterator_fe89>::__compose::<32>(
                        segment_iterator,
                        iter,
                    ),
                };
            }
            segment_iterator = segment_iterator.sub(1);
            local_last = __segmented_iterator_traits::<__deque_iterator_fe89>::__end::<32>(segment_iterator);
        }
    }

    #[inline]
    pub unsafe fn call_4107(
        self,
        __first: *mut *mut TurbofanCompilationJob,
        mut __last: *mut *mut TurbofanCompilationJob,
        __result: __deque_iterator_31f5,
    ) -> __in_out_result<*mut *mut TurbofanCompilationJob, __deque_iterator_31f5> {
        // When the range contains no elements, __result might not be a valid iterator
        if __first == __last {
            return __in_out_result::<*mut *mut TurbofanCompilationJob, __deque_iterator_31f5> {
                __in_: __first,
                __out_: __result,
            };
        }
        let orig_last = __last;
        let mut local_last = __segmented_iterator_traits::<__deque_iterator_31f5>::__local(__result);
        let mut segment_iterator = __segmented_iterator_traits::<__deque_iterator_31f5>::__segment(__result);
        loop {
            let local_first = __segmented_iterator_traits::<__deque_iterator_31f5>::__begin(segment_iterator);
            let size: isize = rt::ptr_diff(local_last, local_first).min(rt::ptr_diff(__last, __first));
            let iter = __Cr___move_backward_T_T_T_117_78beb::<*mut TurbofanCompilationJob>(
                __last.offset(size.wrapping_neg()),
                __last,
                local_last,
            )
            .__out_;
            __last = __last.offset(size.wrapping_neg());
            if __first == __last {
                return __in_out_result::<*mut *mut TurbofanCompilationJob, __deque_iterator_31f5> {
                    __in_: orig_last,
                    __out_: __segmented_iterator_traits::<__deque_iterator_31f5>::__compose::<64>(
                        segment_iterator,
                        iter,
                    ),
                };
            }
            segment_iterator = segment_iterator.sub(1);
            local_last = __segmented_iterator_traits::<__deque_iterator_31f5>::__end::<64>(segment_iterator);
        }
    }
}

impl __move_backward_impl_call_Lambda<__deque_iterator_fe89> {
    #[inline]
    pub unsafe fn call_pair_Nestability_unique_ptr_Task_ptr(
        this: *const Self,
        __lfirst: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
        __llast: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    ) {
        *(*this).__result = __move_backward_8831(__lfirst, __llast, *(*this).__result).__out_;
    }
}

impl __move_backward_impl_call_Lambda<__deque_iterator_31f5> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lfirst: *mut *mut TurbofanCompilationJob,
        __llast: *mut *mut TurbofanCompilationJob,
    ) {
        *(*this).__result = __move_backward_6d34(__lfirst, __llast, *(*this).__result).__out_;
    }
}

#[inline]
pub unsafe fn __move_backward_63a6(
    __first: __deque_iterator_fe89,
    __last: __deque_iterator_fe89,
    __result: __deque_iterator_fe89,
) -> __in_out_result<__deque_iterator_fe89, __deque_iterator_fe89> {
    __copy_move_unwrap_iters_0fe4(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_8a11(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __result: __deque_iterator_31f5,
) -> __in_out_result<__deque_iterator_31f5, __deque_iterator_31f5> {
    __copy_move_unwrap_iters_69a7(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_8830(
    __first: *mut pair_span_const_u8_span_const_u8,
    __last: *mut pair_span_const_u8_span_const_u8,
    __result: *mut pair_span_const_u8_span_const_u8,
) -> __in_out_result<*mut pair_span_const_u8_span_const_u8, *mut pair_span_const_u8_span_const_u8> {
    __copy_move_unwrap_iters_04be(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_b91e(
    __first: *mut pair_span_const_u8_f2cd,
    __last: *mut pair_span_const_u8_f2cd,
    __result: *mut pair_span_const_u8_f2cd,
) -> __in_out_result<*mut pair_span_const_u8_f2cd, *mut pair_span_const_u8_f2cd> {
    __copy_move_unwrap_iters_788c(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_8831(
    __first: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    __last: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    __result: __deque_iterator_fe89,
) -> __in_out_result_8d70 {
    __copy_move_unwrap_iters_2766(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_73bb(
    __first: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    __last: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    __result: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
) -> __in_out_result_6aa4 {
    __copy_move_unwrap_iters_ec99(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_1469(
    __first: *mut basic_string<i8>,
    __last: *mut basic_string<i8>,
    __result: *mut basic_string<i8>,
) -> __in_out_result_string_ptr_string_ptr {
    __copy_move_unwrap_iters_3969(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_1f4d(
    __first: *mut __Cr_unique_ptr_Task_abff1,
    __last: *mut __Cr_unique_ptr_Task_abff1,
    __result: *mut __Cr_unique_ptr_Task_abff1,
) -> __in_out_result<*mut __Cr_unique_ptr_Task_abff1, *mut __Cr_unique_ptr_Task_abff1> {
    __copy_move_unwrap_iters_d85e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_b6d4(
    __first: *mut __Cr_unique_ptr_Inspectable_231ba,
    __last: *mut __Cr_unique_ptr_Inspectable_231ba,
    __result: *mut __Cr_unique_ptr_Inspectable_231ba,
) -> __in_out_result<*mut __Cr_unique_ptr_Inspectable_231ba, *mut __Cr_unique_ptr_Inspectable_231ba> {
    __copy_move_unwrap_iters_7c22(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_05b5(
    __first: *mut MemoryPool_PooledVirtualMemory,
    __last: *mut MemoryPool_PooledVirtualMemory,
    __result: *mut MemoryPool_PooledVirtualMemory,
) -> __in_out_result<*mut MemoryPool_PooledVirtualMemory, *mut MemoryPool_PooledVirtualMemory> {
    __copy_move_unwrap_iters_6ce6(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_a5a6(
    __first: *mut PooledPage,
    __last: *mut PooledPage,
    __result: *mut PooledPage,
) -> __in_out_result<*mut PooledPage, *mut PooledPage> {
    __copy_move_unwrap_iters_016e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_6d34(
    __first: *mut *mut TurbofanCompilationJob,
    __last: *mut *mut TurbofanCompilationJob,
    __result: __deque_iterator_31f5,
) -> __in_out_result<*mut *mut TurbofanCompilationJob, __deque_iterator_31f5> {
    __copy_move_unwrap_iters_a0fc(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_5eaa(
    __first: *mut DebugInfoImpl_CachedDebuggingCode,
    __last: *mut DebugInfoImpl_CachedDebuggingCode,
    __result: *mut DebugInfoImpl_CachedDebuggingCode,
) -> __in_out_result<*mut DebugInfoImpl_CachedDebuggingCode, *mut DebugInfoImpl_CachedDebuggingCode> {
    __copy_move_unwrap_iters_d770(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_2de0(
    __first: *mut DeserializationUnit,
    __last: *mut DeserializationUnit,
    __result: *mut DeserializationUnit,
) -> __in_out_result<*mut DeserializationUnit, *mut DeserializationUnit> {
    __copy_move_unwrap_iters_4216(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_95c4(
    __first: *mut UnpublishedWasmCode,
    __last: *mut UnpublishedWasmCode,
    __result: *mut UnpublishedWasmCode,
) -> __in_out_result<*mut UnpublishedWasmCode, *mut UnpublishedWasmCode> {
    __copy_move_unwrap_iters_d4ec(__first, __last, __result)
}

#[inline]
pub unsafe fn move_backward_db85(
    __first: __deque_iterator_fe89,
    __last: __deque_iterator_fe89,
    __result: __deque_iterator_fe89,
) -> __deque_iterator_fe89 {
    __move_backward_63a6(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_0746(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __result: __deque_iterator_31f5,
) -> __deque_iterator_31f5 {
    __move_backward_8a11(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_ed48(
    __first: *mut pair_span_const_u8_span_const_u8,
    __last: *mut pair_span_const_u8_span_const_u8,
    __result: *mut pair_span_const_u8_span_const_u8,
) -> *mut pair_span_const_u8_span_const_u8 {
    __move_backward_8830(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_5b5a(
    __first: *mut pair_span_const_u8_f2cd,
    __last: *mut pair_span_const_u8_f2cd,
    __result: *mut pair_span_const_u8_f2cd,
) -> *mut pair_span_const_u8_f2cd {
    __move_backward_b91e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_string_ptr_string_ptr(
    __first: *mut basic_string<i8>,
    __last: *mut basic_string<i8>,
    __result: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    __move_backward_1469(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_95f7(
    __first: *mut __Cr_unique_ptr_Task_abff1,
    __last: *mut __Cr_unique_ptr_Task_abff1,
    __result: *mut __Cr_unique_ptr_Task_abff1,
) -> *mut __Cr_unique_ptr_Task_abff1 {
    __move_backward_1f4d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_511e(
    __first: *mut __Cr_unique_ptr_Inspectable_231ba,
    __last: *mut __Cr_unique_ptr_Inspectable_231ba,
    __result: *mut __Cr_unique_ptr_Inspectable_231ba,
) -> *mut __Cr_unique_ptr_Inspectable_231ba {
    __move_backward_b6d4(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_5b2c(
    __first: *mut MemoryPool_PooledVirtualMemory,
    __last: *mut MemoryPool_PooledVirtualMemory,
    __result: *mut MemoryPool_PooledVirtualMemory,
) -> *mut MemoryPool_PooledVirtualMemory {
    __move_backward_05b5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_PooledPage_ptr_PooledPage_ptr(
    __first: *mut PooledPage,
    __last: *mut PooledPage,
    __result: *mut PooledPage,
) -> *mut PooledPage {
    __move_backward_a5a6(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_215c(
    __first: *mut DebugInfoImpl_CachedDebuggingCode,
    __last: *mut DebugInfoImpl_CachedDebuggingCode,
    __result: *mut DebugInfoImpl_CachedDebuggingCode,
) -> *mut DebugInfoImpl_CachedDebuggingCode {
    __move_backward_5eaa(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_2515(
    __first: *mut DeserializationUnit,
    __last: *mut DeserializationUnit,
    __result: *mut DeserializationUnit,
) -> *mut DeserializationUnit {
    __move_backward_2de0(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_f0c5(
    __first: *mut UnpublishedWasmCode,
    __last: *mut UnpublishedWasmCode,
    __result: *mut UnpublishedWasmCode,
) -> *mut UnpublishedWasmCode {
    __move_backward_95c4(__first, __last, __result).__out_
}
