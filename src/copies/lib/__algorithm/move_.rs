//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move.h

use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::lib::__algorithm::for_each_segment::{__for_each_segment_2658, __for_each_segment_c9ef};
use crate::lib::__algorithm::in_out_result::{
    __in_out_result, __in_out_result_08ad, __in_out_result_0abd, __in_out_result_6aa4, __in_out_result_85a9,
    __in_out_result_8d70, __in_out_result_bb94,
};
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::move_::{__Cr___move_T_T_T_111_41e95, __move_impl__ClassicAlgPolicy, __move_impl_call_Lambda};
use crate::lib::__iterator::reverse_iterator::{
    __Cr_op_ne_T_T_222_178e3, reverse_iterator, reverse_iterator_pair_i32_Node_ptr_ptr,
};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Inspectable_231ba, __Cr_unique_ptr_Task_abff1, unique_ptr_CompilationEventCallback,
    unique_ptr_CpuProfile, unique_ptr_HeapSnapshot, unique_ptr_array_PersistentNode_256,
};
use crate::lib::__utility::pair::{pair, pair_span_const_u8_f2cd};
use crate::lib::deque::{__deque_iterator_31f5, __deque_iterator_fe89, __segmented_iterator_traits};
use crate::lib::string::string;
use crate::lib::tuple::tuple_ValueNode_ptr_i32;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::copies::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters_0787, __copy_move_unwrap_iters_09c4, __copy_move_unwrap_iters_1bc0,
    __copy_move_unwrap_iters_2f9a, __copy_move_unwrap_iters_373d, __copy_move_unwrap_iters_3f2f,
    __copy_move_unwrap_iters_48a6, __copy_move_unwrap_iters_48f0, __copy_move_unwrap_iters_8dc6,
    __copy_move_unwrap_iters_94af, __copy_move_unwrap_iters_b30f, __copy_move_unwrap_iters_b47e,
    __copy_move_unwrap_iters_b82b, __copy_move_unwrap_iters_bee1, __copy_move_unwrap_iters_c19e,
    __copy_move_unwrap_iters_c287, __copy_move_unwrap_iters_c2f4, __copy_move_unwrap_iters_d7c8,
    __copy_move_unwrap_iters_e411, __copy_move_unwrap_iters_e512, __copy_move_unwrap_iters_e67b,
    __copy_move_unwrap_iters_e8ed, __copy_move_unwrap_iters_f51e, __copy_move_unwrap_iters_f954,
    __copy_move_unwrap_iters_ff04,
};
use crate::src::execution::frames::FrameSummary;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
use crate::src::inspector::v8_stack_trace_impl::StackFrame;
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_Nestability;
use crate::src::maglev::maglev_ir::Node;
use crate::src::wasm::wasm_debug::DebugInfoImpl_CachedDebuggingCode;
use crate::src::wasm::wasm_engine::WeakScriptHandle;

impl __move_impl__ClassicAlgPolicy {
    #[inline]
    pub unsafe fn call_b986(
        self,
        mut __first: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
        __last: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
        mut __result: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    ) -> __in_out_result_85a9 {
        while __first != __last {
            BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::internal_op_assign_T_4863d(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
                    BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
                >(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_85a9 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_539e(
        self,
        mut __first: *mut pair_span_const_u8_f2cd,
        __last: *mut pair_span_const_u8_f2cd,
        mut __result: *mut pair_span_const_u8_f2cd,
    ) -> __in_out_result<*mut pair_span_const_u8_f2cd, *mut pair_span_const_u8_f2cd> {
        while __first != __last {
            pair_span_const_u8_f2cd::op_assign_pair_span_const_u8_f2cd_ref(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair_span_const_u8_f2cd>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut pair_span_const_u8_f2cd, *mut pair_span_const_u8_f2cd> {
            __in_: __first,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn call_2055(
        self,
        mut __first: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
        __last: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
        mut __result: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    ) -> __in_out_result_6aa4 {
        while __first != __last {
            pair::<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>::op_assign_pair_Nestability_unique_ptr_Task_ref(__result, _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>>(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_6aa4 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_2721(
        self,
        mut __first: reverse_iterator_pair_i32_Node_ptr_ptr,
        __last: reverse_iterator_pair_i32_Node_ptr_ptr,
        mut __result: reverse_iterator_pair_i32_Node_ptr_ptr,
    ) -> __in_out_result<reverse_iterator_pair_i32_Node_ptr_ptr, reverse_iterator_pair_i32_Node_ptr_ptr> {
        while __Cr_op_ne_T_T_222_178e3::<pair<i32, *mut Node>>(__first, __last) {
            pair::<i32, *mut Node>::__Cr_op_assign_T_a1b69(
                __result.__Cr_op_deref_const_71233(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<pair<i32, *mut Node>>(__first),
            );
            reverse_iterator_pair_i32_Node_ptr_ptr::__Cr_op_inc_a5871(&raw mut __first);
            reverse_iterator_pair_i32_Node_ptr_ptr::__Cr_op_inc_a5871(&raw mut __result);
        }
        __in_out_result::<reverse_iterator_pair_i32_Node_ptr_ptr, reverse_iterator_pair_i32_Node_ptr_ptr> {
            __in_: __first,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn call_1404(
        self,
        mut __first: reverse_iterator<*mut pair_span_const_u8_f2cd>,
        __last: reverse_iterator<*mut pair_span_const_u8_f2cd>,
        mut __result: reverse_iterator<__wrap_iter<*mut pair_span_const_u8_f2cd>>,
    ) -> __in_out_result_08ad {
        while __Cr_op_ne_T_T_222_178e3::<pair_span_const_u8_f2cd>(__first, __last) {
            pair_span_const_u8_f2cd::op_assign_pair_span_const_u8_f2cd_ref(
                __result.__Cr_op_deref_const_390b9(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<pair_span_const_u8_f2cd>(__first),
            );
            reverse_iterator::<*mut pair_span_const_u8_f2cd>::__Cr_op_inc_a5871(&raw mut __first);
            reverse_iterator::<__wrap_iter<*mut pair_span_const_u8_f2cd>>::__Cr_op_inc_993af(&raw mut __result);
        }
        __in_out_result_08ad { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_179f(
        self,
        mut __first: *mut shared_ptr<StackFrame, *mut StackFrame>,
        __last: *mut shared_ptr<StackFrame, *mut StackFrame>,
        mut __result: *mut shared_ptr<StackFrame, *mut StackFrame>,
    ) -> __in_out_result_bb94 {
        while __first != __last {
            shared_ptr::<StackFrame, *mut StackFrame>::__Cr_op_assign_T_9eac1(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<shared_ptr<StackFrame, *mut StackFrame>>(
                    __first,
                ),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_bb94 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_ead3(
        self,
        mut __first: *mut tuple_ValueNode_ptr_i32,
        __last: *mut tuple_ValueNode_ptr_i32,
        mut __result: *mut tuple_ValueNode_ptr_i32,
    ) -> __in_out_result<*mut tuple_ValueNode_ptr_i32, *mut tuple_ValueNode_ptr_i32> {
        while __first != __last {
            tuple_ValueNode_ptr_i32::__Cr_op_assign_tuple_ValueNode_ptr_i32_ref_95695(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<tuple_ValueNode_ptr_i32>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut tuple_ValueNode_ptr_i32, *mut tuple_ValueNode_ptr_i32> {
            __in_: __first,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn call_ecdd(
        self,
        mut __first: *mut unique_ptr_array_PersistentNode_256,
        __last: *mut unique_ptr_array_PersistentNode_256,
        mut __result: *mut unique_ptr_array_PersistentNode_256,
    ) -> __in_out_result<*mut unique_ptr_array_PersistentNode_256, *mut unique_ptr_array_PersistentNode_256> {
        while __first != __last {
            unique_ptr_array_PersistentNode_256::__Cr_op_assign_T_93b4f(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<unique_ptr_array_PersistentNode_256>(
                    __first,
                ),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut unique_ptr_array_PersistentNode_256, *mut unique_ptr_array_PersistentNode_256> {
            __in_: __first,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn call_0752(
        self,
        mut __first: *mut unique_ptr_CpuProfile,
        __last: *mut unique_ptr_CpuProfile,
        mut __result: *mut unique_ptr_CpuProfile,
    ) -> __in_out_result<*mut unique_ptr_CpuProfile, *mut unique_ptr_CpuProfile> {
        while __first != __last {
            unique_ptr_CpuProfile::op_assign_unique_ptr_CpuProfile_ref(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<unique_ptr_CpuProfile>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut unique_ptr_CpuProfile, *mut unique_ptr_CpuProfile> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_40a0(
        self,
        mut __first: *mut unique_ptr_HeapSnapshot,
        __last: *mut unique_ptr_HeapSnapshot,
        mut __result: *mut unique_ptr_HeapSnapshot,
    ) -> __in_out_result<*mut unique_ptr_HeapSnapshot, *mut unique_ptr_HeapSnapshot> {
        while __first != __last {
            unique_ptr_HeapSnapshot::op_assign_unique_ptr_HeapSnapshot_ref(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<unique_ptr_HeapSnapshot>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut unique_ptr_HeapSnapshot, *mut unique_ptr_HeapSnapshot> {
            __in_: __first,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn call_0987(
        self,
        mut __first: *mut unique_ptr_CompilationEventCallback,
        __last: *mut unique_ptr_CompilationEventCallback,
        mut __result: *mut unique_ptr_CompilationEventCallback,
    ) -> __in_out_result<*mut unique_ptr_CompilationEventCallback, *mut unique_ptr_CompilationEventCallback> {
        while __first != __last {
            unique_ptr_CompilationEventCallback::op_assign_unique_ptr_CompilationEventCallback_ref(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<unique_ptr_CompilationEventCallback>(
                    __first,
                ),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut unique_ptr_CompilationEventCallback, *mut unique_ptr_CompilationEventCallback> {
            __in_: __first,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn call_e5d8(
        self,
        mut __first: *mut __Cr_unique_ptr_Inspectable_231ba,
        __last: *mut __Cr_unique_ptr_Inspectable_231ba,
        mut __result: *mut __Cr_unique_ptr_Inspectable_231ba,
    ) -> __in_out_result<*mut __Cr_unique_ptr_Inspectable_231ba, *mut __Cr_unique_ptr_Inspectable_231ba> {
        while __first != __last {
            __Cr_unique_ptr_Inspectable_231ba::op_assign_unique_ptr_Inspectable_ref(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<__Cr_unique_ptr_Inspectable_231ba>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut __Cr_unique_ptr_Inspectable_231ba, *mut __Cr_unique_ptr_Inspectable_231ba> {
            __in_: __first,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn call_FrameSummary_ptr_567b(
        self,
        mut __first: *mut FrameSummary,
        __last: *mut FrameSummary,
        mut __result: *mut FrameSummary,
    ) -> __in_out_result<*mut FrameSummary, *mut FrameSummary> {
        while __first != __last {
            *__result = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<FrameSummary>(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut FrameSummary, *mut FrameSummary> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_9f2f(
        self,
        mut __first: *mut MemoryPool_PooledVirtualMemory,
        __last: *mut MemoryPool_PooledVirtualMemory,
        mut __result: *mut MemoryPool_PooledVirtualMemory,
    ) -> __in_out_result<*mut MemoryPool_PooledVirtualMemory, *mut MemoryPool_PooledVirtualMemory> {
        while __first != __last {
            MemoryPool_PooledVirtualMemory::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<MemoryPool_PooledVirtualMemory>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut MemoryPool_PooledVirtualMemory, *mut MemoryPool_PooledVirtualMemory> {
            __in_: __first,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn call_PooledPage_ptr_1026(
        self,
        mut __first: *mut PooledPage,
        __last: *mut PooledPage,
        mut __result: *mut PooledPage,
    ) -> __in_out_result<*mut PooledPage, *mut PooledPage> {
        while __first != __last {
            PooledPage::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<PooledPage>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut PooledPage, *mut PooledPage> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_75b2(
        self,
        mut __first: *mut WeakScriptHandle,
        __last: *mut WeakScriptHandle,
        mut __result: *mut WeakScriptHandle,
    ) -> __in_out_result<*mut WeakScriptHandle, *mut WeakScriptHandle> {
        while __first != __last {
            WeakScriptHandle::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<WeakScriptHandle>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut WeakScriptHandle, *mut WeakScriptHandle> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_97a6(
        self,
        mut __first: *mut DebugInfoImpl_CachedDebuggingCode,
        __last: *mut DebugInfoImpl_CachedDebuggingCode,
        mut __result: *mut DebugInfoImpl_CachedDebuggingCode,
    ) -> __in_out_result<*mut DebugInfoImpl_CachedDebuggingCode, *mut DebugInfoImpl_CachedDebuggingCode> {
        while __first != __last {
            DebugInfoImpl_CachedDebuggingCode::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<DebugInfoImpl_CachedDebuggingCode>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut DebugInfoImpl_CachedDebuggingCode, *mut DebugInfoImpl_CachedDebuggingCode> {
            __in_: __first,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn call_String16_ptr_0054(
        self,
        mut __first: *mut String16,
        __last: *mut String16,
        mut __result: *mut String16,
    ) -> __in_out_result<*mut String16, *mut String16> {
        while __first != __last {
            String16::v8_inspector_op_assign_String16_ref_3cee2(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<String16>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut String16, *mut String16> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_5aa5(
        self,
        mut __first: *mut V8ProfilerAgentImpl_ProfileDescriptor,
        __last: *mut V8ProfilerAgentImpl_ProfileDescriptor,
        mut __result: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    ) -> __in_out_result<*mut V8ProfilerAgentImpl_ProfileDescriptor, *mut V8ProfilerAgentImpl_ProfileDescriptor> {
        while __first != __last {
            V8ProfilerAgentImpl_ProfileDescriptor::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<V8ProfilerAgentImpl_ProfileDescriptor>(
                    __first,
                ),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut V8ProfilerAgentImpl_ProfileDescriptor, *mut V8ProfilerAgentImpl_ProfileDescriptor> {
            __in_: __first,
            __out_: __result,
        }
    }

    #[inline]
    pub unsafe fn call_b94c(
        self,
        __first: __deque_iterator_fe89,
        __last: __deque_iterator_fe89,
        mut __result: __deque_iterator_fe89,
    ) -> __in_out_result<__deque_iterator_fe89, __deque_iterator_fe89> {
        __for_each_segment_2658(
            __first,
            __last,
            __move_impl_call_Lambda::<__deque_iterator_fe89> { __result: &raw mut __result },
        );
        __in_out_result::<__deque_iterator_fe89, __deque_iterator_fe89> { __in_: __last, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_f0f5(
        self,
        __first: __deque_iterator_31f5,
        __last: __deque_iterator_31f5,
        mut __result: __deque_iterator_31f5,
    ) -> __in_out_result<__deque_iterator_31f5, __deque_iterator_31f5> {
        __for_each_segment_c9ef(
            __first,
            __last,
            __move_impl_call_Lambda::<__deque_iterator_31f5> { __result: &raw mut __result },
        );
        __in_out_result::<__deque_iterator_31f5, __deque_iterator_31f5> { __in_: __last, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_cc83(
        self,
        mut __first: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
        __last: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
        __result: __deque_iterator_fe89,
    ) -> __in_out_result_8d70 {
        if __first == __last {
            return __in_out_result_8d70 { __in_: __first, __out_: __result };
        }
        let mut local_first = __segmented_iterator_traits::<__deque_iterator_fe89>::__local(__result);
        let mut segment_iterator = __segmented_iterator_traits::<__deque_iterator_fe89>::__segment(__result);
        loop {
            let local_last = __segmented_iterator_traits::<__deque_iterator_fe89>::__end::<32>(segment_iterator);
            let size: isize = rt::ptr_diff(local_last, local_first).min(rt::ptr_diff(__last, __first));
            let iters = __move_aa91(__first, __first.offset(size), local_first);
            __first = iters.__in_;
            if __first == __last {
                return __in_out_result_8d70 {
                    __in_: __first,
                    __out_: __segmented_iterator_traits::<__deque_iterator_fe89>::__compose::<32>(
                        segment_iterator,
                        iters.__out_,
                    ),
                };
            }
            segment_iterator = segment_iterator.add(1);
            local_first = __segmented_iterator_traits::<__deque_iterator_fe89>::__begin(segment_iterator);
        }
    }

    #[inline]
    pub unsafe fn call_2182(
        self,
        mut __first: *mut *mut TurbofanCompilationJob,
        __last: *mut *mut TurbofanCompilationJob,
        __result: __deque_iterator_31f5,
    ) -> __in_out_result<*mut *mut TurbofanCompilationJob, __deque_iterator_31f5> {
        if __first == __last {
            return __in_out_result::<*mut *mut TurbofanCompilationJob, __deque_iterator_31f5> {
                __in_: __first,
                __out_: __result,
            };
        }
        let mut local_first = __segmented_iterator_traits::<__deque_iterator_31f5>::__local(__result);
        let mut segment_iterator = __segmented_iterator_traits::<__deque_iterator_31f5>::__segment(__result);
        loop {
            let local_last = __segmented_iterator_traits::<__deque_iterator_31f5>::__end::<64>(segment_iterator);
            let size: isize = rt::ptr_diff(local_last, local_first).min(rt::ptr_diff(__last, __first));
            let iters =
                __Cr___move_T_T_T_111_41e95::<*mut TurbofanCompilationJob>(__first, __first.offset(size), local_first);
            __first = iters.__in_;
            if __first == __last {
                return __in_out_result::<*mut *mut TurbofanCompilationJob, __deque_iterator_31f5> {
                    __in_: __first,
                    __out_: __segmented_iterator_traits::<__deque_iterator_31f5>::__compose::<64>(
                        segment_iterator,
                        iters.__out_,
                    ),
                };
            }
            segment_iterator = segment_iterator.add(1);
            local_first = __segmented_iterator_traits::<__deque_iterator_31f5>::__begin(segment_iterator);
        }
    }
}

impl __move_impl_call_Lambda<__deque_iterator_fe89> {
    #[inline]
    pub unsafe fn call_pair_Nestability_unique_ptr_Task_ptr(
        this: *const Self,
        __lfirst: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
        __llast: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    ) {
        *(*this).__result = __move_9f8f(__lfirst, __llast, *(*this).__result).__out_;
    }
}

impl __move_impl_call_Lambda<__deque_iterator_31f5> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lfirst: *mut *mut TurbofanCompilationJob,
        __llast: *mut *mut TurbofanCompilationJob,
    ) {
        *(*this).__result = __move_67a7(__lfirst, __llast, *(*this).__result).__out_;
    }
}

#[inline]
pub unsafe fn __move_4f60(
    __first: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    __last: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    __result: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
) -> __in_out_result_85a9 {
    __copy_move_unwrap_iters_e67b(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_4a52(
    __first: __deque_iterator_fe89,
    __last: __deque_iterator_fe89,
    __result: __deque_iterator_fe89,
) -> __in_out_result<__deque_iterator_fe89, __deque_iterator_fe89> {
    __copy_move_unwrap_iters_e512(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_354b(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __result: __deque_iterator_31f5,
) -> __in_out_result<__deque_iterator_31f5, __deque_iterator_31f5> {
    __copy_move_unwrap_iters_f954(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_4558(
    __first: *mut pair_span_const_u8_f2cd,
    __last: *mut pair_span_const_u8_f2cd,
    __result: __wrap_iter<*mut pair_span_const_u8_f2cd>,
) -> __in_out_result_0abd {
    __copy_move_unwrap_iters_48f0(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_65c5(
    __first: *mut pair_span_const_u8_f2cd,
    __last: *mut pair_span_const_u8_f2cd,
    __result: *mut pair_span_const_u8_f2cd,
) -> __in_out_result<*mut pair_span_const_u8_f2cd, *mut pair_span_const_u8_f2cd> {
    __copy_move_unwrap_iters_b82b(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_9f8f(
    __first: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    __last: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    __result: __deque_iterator_fe89,
) -> __in_out_result_8d70 {
    __copy_move_unwrap_iters_3f2f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_aa91(
    __first: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    __last: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
    __result: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>,
) -> __in_out_result_6aa4 {
    __copy_move_unwrap_iters_0787(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_2b92(
    __first: reverse_iterator_pair_i32_Node_ptr_ptr,
    __last: reverse_iterator_pair_i32_Node_ptr_ptr,
    __result: reverse_iterator_pair_i32_Node_ptr_ptr,
) -> __in_out_result<reverse_iterator_pair_i32_Node_ptr_ptr, reverse_iterator_pair_i32_Node_ptr_ptr> {
    __copy_move_unwrap_iters_ff04(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_922e(
    __first: reverse_iterator<*mut pair_span_const_u8_f2cd>,
    __last: reverse_iterator<*mut pair_span_const_u8_f2cd>,
    __result: reverse_iterator<__wrap_iter<*mut pair_span_const_u8_f2cd>>,
) -> __in_out_result_08ad {
    __copy_move_unwrap_iters_94af(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_1783(
    __first: *mut shared_ptr<StackFrame, *mut StackFrame>,
    __last: *mut shared_ptr<StackFrame, *mut StackFrame>,
    __result: *mut shared_ptr<StackFrame, *mut StackFrame>,
) -> __in_out_result_bb94 {
    __copy_move_unwrap_iters_c2f4(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_f5f5(
    __first: *mut string,
    __last: *mut string,
    __result: *mut string,
) -> __in_out_result<*mut string, *mut string> {
    __copy_move_unwrap_iters_8dc6(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_8408(
    __first: *mut tuple_ValueNode_ptr_i32,
    __last: *mut tuple_ValueNode_ptr_i32,
    __result: *mut tuple_ValueNode_ptr_i32,
) -> __in_out_result<*mut tuple_ValueNode_ptr_i32, *mut tuple_ValueNode_ptr_i32> {
    __copy_move_unwrap_iters_c287(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_6bbc(
    __first: *mut unique_ptr_array_PersistentNode_256,
    __last: *mut unique_ptr_array_PersistentNode_256,
    __result: *mut unique_ptr_array_PersistentNode_256,
) -> __in_out_result<*mut unique_ptr_array_PersistentNode_256, *mut unique_ptr_array_PersistentNode_256> {
    __copy_move_unwrap_iters_b47e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_749f(
    __first: *mut unique_ptr_CpuProfile,
    __last: *mut unique_ptr_CpuProfile,
    __result: *mut unique_ptr_CpuProfile,
) -> __in_out_result<*mut unique_ptr_CpuProfile, *mut unique_ptr_CpuProfile> {
    __copy_move_unwrap_iters_e8ed(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_65c2(
    __first: *mut unique_ptr_HeapSnapshot,
    __last: *mut unique_ptr_HeapSnapshot,
    __result: *mut unique_ptr_HeapSnapshot,
) -> __in_out_result<*mut unique_ptr_HeapSnapshot, *mut unique_ptr_HeapSnapshot> {
    __copy_move_unwrap_iters_b30f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_d2e7(
    __first: *mut unique_ptr_CompilationEventCallback,
    __last: *mut unique_ptr_CompilationEventCallback,
    __result: *mut unique_ptr_CompilationEventCallback,
) -> __in_out_result<*mut unique_ptr_CompilationEventCallback, *mut unique_ptr_CompilationEventCallback> {
    __copy_move_unwrap_iters_48a6(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_1839(
    __first: *mut __Cr_unique_ptr_Inspectable_231ba,
    __last: *mut __Cr_unique_ptr_Inspectable_231ba,
    __result: *mut __Cr_unique_ptr_Inspectable_231ba,
) -> __in_out_result<*mut __Cr_unique_ptr_Inspectable_231ba, *mut __Cr_unique_ptr_Inspectable_231ba> {
    __copy_move_unwrap_iters_373d(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_bd1b(
    __first: *mut FrameSummary,
    __last: *mut FrameSummary,
    __result: *mut FrameSummary,
) -> __in_out_result<*mut FrameSummary, *mut FrameSummary> {
    __copy_move_unwrap_iters_f51e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_06a3(
    __first: *mut MemoryPool_PooledVirtualMemory,
    __last: *mut MemoryPool_PooledVirtualMemory,
    __result: *mut MemoryPool_PooledVirtualMemory,
) -> __in_out_result<*mut MemoryPool_PooledVirtualMemory, *mut MemoryPool_PooledVirtualMemory> {
    __copy_move_unwrap_iters_2f9a(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_883e(
    __first: *mut PooledPage,
    __last: *mut PooledPage,
    __result: *mut PooledPage,
) -> __in_out_result<*mut PooledPage, *mut PooledPage> {
    __copy_move_unwrap_iters_1bc0(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_67a7(
    __first: *mut *mut TurbofanCompilationJob,
    __last: *mut *mut TurbofanCompilationJob,
    __result: __deque_iterator_31f5,
) -> __in_out_result<*mut *mut TurbofanCompilationJob, __deque_iterator_31f5> {
    __copy_move_unwrap_iters_e411(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_f5f1(
    __first: *mut WeakScriptHandle,
    __last: *mut WeakScriptHandle,
    __result: *mut WeakScriptHandle,
) -> __in_out_result<*mut WeakScriptHandle, *mut WeakScriptHandle> {
    __copy_move_unwrap_iters_09c4(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_cc1f(
    __first: *mut DebugInfoImpl_CachedDebuggingCode,
    __last: *mut DebugInfoImpl_CachedDebuggingCode,
    __result: *mut DebugInfoImpl_CachedDebuggingCode,
) -> __in_out_result<*mut DebugInfoImpl_CachedDebuggingCode, *mut DebugInfoImpl_CachedDebuggingCode> {
    __copy_move_unwrap_iters_bee1(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_80e1(
    __first: *mut String16,
    __last: *mut String16,
    __result: *mut String16,
) -> __in_out_result<*mut String16, *mut String16> {
    __copy_move_unwrap_iters_d7c8(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_2020(
    __first: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __last: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __result: *mut V8ProfilerAgentImpl_ProfileDescriptor,
) -> __in_out_result<*mut V8ProfilerAgentImpl_ProfileDescriptor, *mut V8ProfilerAgentImpl_ProfileDescriptor> {
    __copy_move_unwrap_iters_c19e(__first, __last, __result)
}

#[inline]
pub unsafe fn move__1907(
    __first: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    __last: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    __result: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
) -> *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy> {
    __move_4f60(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__8742(
    __first: __deque_iterator_fe89,
    __last: __deque_iterator_fe89,
    __result: __deque_iterator_fe89,
) -> __deque_iterator_fe89 {
    __move_4a52(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__16c9(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __result: __deque_iterator_31f5,
) -> __deque_iterator_31f5 {
    __move_354b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__3fea(
    __first: *mut pair_span_const_u8_f2cd,
    __last: *mut pair_span_const_u8_f2cd,
    __result: *mut pair_span_const_u8_f2cd,
) -> *mut pair_span_const_u8_f2cd {
    __move_65c5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__ab07(
    __first: *mut shared_ptr<StackFrame, *mut StackFrame>,
    __last: *mut shared_ptr<StackFrame, *mut StackFrame>,
    __result: *mut shared_ptr<StackFrame, *mut StackFrame>,
) -> *mut shared_ptr<StackFrame, *mut StackFrame> {
    __move_1783(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__string_ptr_string_ptr(
    __first: *mut string,
    __last: *mut string,
    __result: *mut string,
) -> *mut string {
    __move_f5f5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__4720(
    __first: *mut tuple_ValueNode_ptr_i32,
    __last: *mut tuple_ValueNode_ptr_i32,
    __result: *mut tuple_ValueNode_ptr_i32,
) -> *mut tuple_ValueNode_ptr_i32 {
    __move_8408(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__536f(
    __first: *mut unique_ptr_array_PersistentNode_256,
    __last: *mut unique_ptr_array_PersistentNode_256,
    __result: *mut unique_ptr_array_PersistentNode_256,
) -> *mut unique_ptr_array_PersistentNode_256 {
    __move_6bbc(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__75ca(
    __first: *mut unique_ptr_CpuProfile,
    __last: *mut unique_ptr_CpuProfile,
    __result: *mut unique_ptr_CpuProfile,
) -> *mut unique_ptr_CpuProfile {
    __move_749f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__824c(
    __first: *mut unique_ptr_HeapSnapshot,
    __last: *mut unique_ptr_HeapSnapshot,
    __result: *mut unique_ptr_HeapSnapshot,
) -> *mut unique_ptr_HeapSnapshot {
    __move_65c2(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__211a(
    __first: *mut unique_ptr_CompilationEventCallback,
    __last: *mut unique_ptr_CompilationEventCallback,
    __result: *mut unique_ptr_CompilationEventCallback,
) -> *mut unique_ptr_CompilationEventCallback {
    __move_d2e7(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__18ce(
    __first: *mut __Cr_unique_ptr_Inspectable_231ba,
    __last: *mut __Cr_unique_ptr_Inspectable_231ba,
    __result: *mut __Cr_unique_ptr_Inspectable_231ba,
) -> *mut __Cr_unique_ptr_Inspectable_231ba {
    __move_1839(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__FrameSummary_ptr_23cb(
    __first: *mut FrameSummary,
    __last: *mut FrameSummary,
    __result: *mut FrameSummary,
) -> *mut FrameSummary {
    __move_bd1b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__addd(
    __first: *mut MemoryPool_PooledVirtualMemory,
    __last: *mut MemoryPool_PooledVirtualMemory,
    __result: *mut MemoryPool_PooledVirtualMemory,
) -> *mut MemoryPool_PooledVirtualMemory {
    __move_06a3(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__PooledPage_ptr_PooledPage_ptr(
    __first: *mut PooledPage,
    __last: *mut PooledPage,
    __result: *mut PooledPage,
) -> *mut PooledPage {
    __move_883e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__89fb(
    __first: *mut WeakScriptHandle,
    __last: *mut WeakScriptHandle,
    __result: *mut WeakScriptHandle,
) -> *mut WeakScriptHandle {
    __move_f5f1(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__bc55(
    __first: *mut DebugInfoImpl_CachedDebuggingCode,
    __last: *mut DebugInfoImpl_CachedDebuggingCode,
    __result: *mut DebugInfoImpl_CachedDebuggingCode,
) -> *mut DebugInfoImpl_CachedDebuggingCode {
    __move_cc1f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__String16_ptr_String16_ptr(
    __first: *mut String16,
    __last: *mut String16,
    __result: *mut String16,
) -> *mut String16 {
    __move_80e1(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__7932(
    __first: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __last: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __result: *mut V8ProfilerAgentImpl_ProfileDescriptor,
) -> *mut V8ProfilerAgentImpl_ProfileDescriptor {
    __move_2020(__first, __last, __result).__out_
}
