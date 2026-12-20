//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/remove_if.h

use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::lib::__algorithm::find_if::{
    __Cr_find_if___wrap_iter_f32_ptr_Lambda_ref___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__8925c,
    __Cr_find_if___wrap_iter_f32_ptr_Lambda_ref___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__98dff,
    __Cr_find_if___wrap_iter_f32_ptr_Lambda_ref___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__9de20,
    __Cr_find_if___wrap_iter_f32_ptr_Lambda_ref___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__cc7a6,
    __Cr_find_if___wrap_iter_f64_ptr_Lambda_ref___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__6517f,
    __Cr_find_if___wrap_iter_f64_ptr_Lambda_ref___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__bdb67,
    __Cr_find_if___wrap_iter_f64_ptr_Lambda_ref___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__c240f,
    __Cr_find_if___wrap_iter_f64_ptr_Lambda_ref___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__cbd28, find_if_1878,
    find_if_1a40, find_if_22d1, find_if_2c6a, find_if_360a, find_if_5ee7, find_if_6b5f, find_if_7bac,
    find_if_MapRef_ptr_Lambda_ref, find_if_SpillRange_ptr_ptr_Lambda_ref, find_if___wrap_iter_i8_ptr_Lambda_ref,
    find_if_af9a, find_if_ba12, find_if_d043, find_if_f6fc,
};
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_5f9c1, reverse_iterator};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter, __wrap_iter_eba5};
use crate::lib::__memory::unique_ptr::{unique_ptr_CompilationEventCallback, unique_ptr_array_PersistentNode_256};
use crate::lib::deque::{__Cr_op_eq_T_T_4611b, __deque_iterator_31f5};
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::compiler::backend::register_allocator::{OperandAssigner_AssignSpillSlots_Lambda, SpillRange};
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::js_native_context_specialization::JSNativeContextSpecialization_RemoveImpossibleMaps_Lambda;
use crate::src::compiler::turboshaft::turbolev_frontend_pipeline::NormalizePhaseName_Lambda_61;
use crate::src::compiler::turboshaft::typer::{
    FloatOperationTyper_ProductSet_Lambda_496, FloatOperationTyper_ProductSet_Lambda_499,
    FloatOperationTyper_Set_Lambda_427, FloatOperationTyper_Set_Lambda_430,
};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileInputQueue_FlushJobsForIsolate_Lambda;
use crate::src::execution::isolate::Isolate_CompactMicrotaskQueues_Lambda;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::heap::allocation_observer::{
    AllocationCounter_AllocationObserverCounter, AllocationCounter_InvokeAllocationObservers_Lambda,
};
use crate::src::heap::cppgc_internal::persistent_node::PersistentRegionBase_Iterate_Lambda;
use crate::src::heap::cppgc_internal::prefinalizer_handler::{PreFinalizer, PreFinalizerHandler_InvokePreFinalizers_Lambda};
use crate::src::heap::large_page::LargePage;
use crate::src::heap::memory_pool::{
    MemoryPool_LargePagePoolImpl_Add_Lambda, MemoryPool_LargePagePoolImpl_ReleaseUpTo_Lambda,
    MemoryPool_PoolImpl_ReleaseUpTo_Lambda, MemoryPool_PooledVirtualMemory, PooledPage,
};
use crate::src::snapshot::sort_builtins::{BuiltinsSorter_SortClusters_Lambda_150, Cluster};
use crate::src::wasm::module_compiler::CompilationStateImpl_TriggerCallbacks_Lambda;
use crate::src::wasm::wasm_engine::{WasmEngine_GetOrCreateScript_Lambda, WeakScriptHandle};

#[inline]
pub unsafe fn remove_if_c66d(
    mut __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    mut __pred: OptimizingCompileInputQueue_FlushJobsForIsolate_Lambda,
) -> __deque_iterator_31f5 {
    __first = find_if_ba12(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_4611b::<*mut TurbofanCompilationJob>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __deque_iterator_31f5::__Cr_op_inc_f0405::<64>(&raw mut i) as *const __deque_iterator_31f5;
            __Cr_op_eq_T_T_4611b::<*mut TurbofanCompilationJob>(*p_1, __last)
        } {
            if !OptimizingCompileInputQueue_FlushJobsForIsolate_Lambda::call(&raw const __pred, *i.op_deref()) {
                *__first.op_deref() = *i.op_deref();
                __deque_iterator_31f5::__Cr_op_inc_f0405::<64>(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if___wrap_iter_i8_ptr_Lambda(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __pred: NormalizePhaseName_Lambda_61,
) -> __wrap_iter<*mut i8> {
    __first = find_if___wrap_iter_i8_ptr_Lambda_ref(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_bc68b::<i8>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut i8>;
            __Cr_op_eq_T_T_bc68b::<i8>(*p_1, __last)
        } {
            if !NormalizePhaseName_Lambda_61::call(&raw const __pred, *i.op_deref()) {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_5896(
    mut __first: __wrap_iter_eba5,
    __last: __wrap_iter_eba5,
    mut __pred: Isolate_CompactMicrotaskQueues_Lambda,
) -> __wrap_iter_eba5 {
    __first = find_if_f6fc(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_bc68b::<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter_eba5::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter_eba5;
            __Cr_op_eq_T_T_bc68b::<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>(*p_1, __last)
        } {
            if !Isolate_CompactMicrotaskQueues_Lambda::call_5312(&raw const __pred, i.op_deref()) {
                BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::internal_op_assign_T_4863d(
                    __first.op_deref(),
                    i.op_deref(),
                );
                __wrap_iter_eba5::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __Cr_remove_if___wrap_iter_f64_ptr_Lambda___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__4f55f(
    mut __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    mut __pred: FloatOperationTyper_Set_Lambda_427<64>,
) -> __wrap_iter<*mut f64> {
    __first = __Cr_find_if___wrap_iter_f64_ptr_Lambda_ref___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__cbd28(
        __first,
        __last,
        &raw mut __pred,
    );
    if !__Cr_op_eq_T_T_bc68b::<f64>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut f64>;
            __Cr_op_eq_T_T_bc68b::<f64>(*p_1, __last)
        } {
            if !FloatOperationTyper_Set_Lambda_427::<64>::call_f64(&raw const __pred, *i.op_deref()) {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __Cr_remove_if___wrap_iter_f64_ptr_Lambda___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__4ae20(
    mut __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    mut __pred: FloatOperationTyper_Set_Lambda_430<64>,
) -> __wrap_iter<*mut f64> {
    __first = __Cr_find_if___wrap_iter_f64_ptr_Lambda_ref___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__bdb67(
        __first,
        __last,
        &raw mut __pred,
    );
    if !__Cr_op_eq_T_T_bc68b::<f64>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut f64>;
            __Cr_op_eq_T_T_bc68b::<f64>(*p_1, __last)
        } {
            if !FloatOperationTyper_Set_Lambda_430::<64>::call_f64(&raw const __pred, *i.op_deref()) {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __Cr_remove_if___wrap_iter_f64_ptr_Lambda___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__b000f(
    mut __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    mut __pred: FloatOperationTyper_ProductSet_Lambda_496<64>,
) -> __wrap_iter<*mut f64> {
    __first = __Cr_find_if___wrap_iter_f64_ptr_Lambda_ref___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__c240f(
        __first,
        __last,
        &raw mut __pred,
    );
    if !__Cr_op_eq_T_T_bc68b::<f64>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut f64>;
            __Cr_op_eq_T_T_bc68b::<f64>(*p_1, __last)
        } {
            if !FloatOperationTyper_ProductSet_Lambda_496::<64>::call_f64(&raw const __pred, *i.op_deref()) {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __Cr_remove_if___wrap_iter_f64_ptr_Lambda___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__a2700(
    mut __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    mut __pred: FloatOperationTyper_ProductSet_Lambda_499<64>,
) -> __wrap_iter<*mut f64> {
    __first = __Cr_find_if___wrap_iter_f64_ptr_Lambda_ref___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__6517f(
        __first,
        __last,
        &raw mut __pred,
    );
    if !__Cr_op_eq_T_T_bc68b::<f64>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut f64>;
            __Cr_op_eq_T_T_bc68b::<f64>(*p_1, __last)
        } {
            if !FloatOperationTyper_ProductSet_Lambda_499::<64>::call_f64(&raw const __pred, *i.op_deref()) {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __Cr_remove_if___wrap_iter_f32_ptr_Lambda___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__9c411(
    mut __first: __wrap_iter<*mut f32>,
    __last: __wrap_iter<*mut f32>,
    mut __pred: FloatOperationTyper_Set_Lambda_427<32>,
) -> __wrap_iter<*mut f32> {
    __first = __Cr_find_if___wrap_iter_f32_ptr_Lambda_ref___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__98dff(
        __first,
        __last,
        &raw mut __pred,
    );
    if !__Cr_op_eq_T_T_bc68b::<f32>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut f32>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut f32>;
            __Cr_op_eq_T_T_bc68b::<f32>(*p_1, __last)
        } {
            if !FloatOperationTyper_Set_Lambda_427::<32>::call(&raw const __pred, *i.op_deref()) {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter::<*mut f32>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __Cr_remove_if___wrap_iter_f32_ptr_Lambda___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__060db(
    mut __first: __wrap_iter<*mut f32>,
    __last: __wrap_iter<*mut f32>,
    mut __pred: FloatOperationTyper_Set_Lambda_430<32>,
) -> __wrap_iter<*mut f32> {
    __first = __Cr_find_if___wrap_iter_f32_ptr_Lambda_ref___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__9de20(
        __first,
        __last,
        &raw mut __pred,
    );
    if !__Cr_op_eq_T_T_bc68b::<f32>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut f32>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut f32>;
            __Cr_op_eq_T_T_bc68b::<f32>(*p_1, __last)
        } {
            if !FloatOperationTyper_Set_Lambda_430::<32>::call(&raw const __pred, *i.op_deref()) {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter::<*mut f32>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __Cr_remove_if___wrap_iter_f32_ptr_Lambda___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__52627(
    mut __first: __wrap_iter<*mut f32>,
    __last: __wrap_iter<*mut f32>,
    mut __pred: FloatOperationTyper_ProductSet_Lambda_496<32>,
) -> __wrap_iter<*mut f32> {
    __first = __Cr_find_if___wrap_iter_f32_ptr_Lambda_ref___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__cc7a6(
        __first,
        __last,
        &raw mut __pred,
    );
    if !__Cr_op_eq_T_T_bc68b::<f32>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut f32>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut f32>;
            __Cr_op_eq_T_T_bc68b::<f32>(*p_1, __last)
        } {
            if !FloatOperationTyper_ProductSet_Lambda_496::<32>::call(&raw const __pred, *i.op_deref()) {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter::<*mut f32>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn __Cr_remove_if___wrap_iter_f32_ptr_Lambda___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__6eab2(
    mut __first: __wrap_iter<*mut f32>,
    __last: __wrap_iter<*mut f32>,
    mut __pred: FloatOperationTyper_ProductSet_Lambda_499<32>,
) -> __wrap_iter<*mut f32> {
    __first = __Cr_find_if___wrap_iter_f32_ptr_Lambda_ref___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__8925c(
        __first,
        __last,
        &raw mut __pred,
    );
    if !__Cr_op_eq_T_T_bc68b::<f32>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut f32>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut f32>;
            __Cr_op_eq_T_T_bc68b::<f32>(*p_1, __last)
        } {
            if !FloatOperationTyper_ProductSet_Lambda_499::<32>::call(&raw const __pred, *i.op_deref()) {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter::<*mut f32>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_6f48(
    mut __first: __wrap_iter<*mut unique_ptr_array_PersistentNode_256>,
    __last: __wrap_iter<*mut unique_ptr_array_PersistentNode_256>,
    mut __pred: PersistentRegionBase_Iterate_Lambda,
) -> __wrap_iter<*mut unique_ptr_array_PersistentNode_256> {
    __first = find_if_360a(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_bc68b::<unique_ptr_array_PersistentNode_256>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut unique_ptr_array_PersistentNode_256>::__Cr_op_inc_0be8d(&raw mut i)
                as *const __wrap_iter<*mut unique_ptr_array_PersistentNode_256>;
            __Cr_op_eq_T_T_bc68b::<unique_ptr_array_PersistentNode_256>(*p_1, __last)
        } {
            if !PersistentRegionBase_Iterate_Lambda::call_4139(&raw const __pred, *i.op_deref()) {
                unique_ptr_array_PersistentNode_256::__Cr_op_assign_T_93b4f(__first.op_deref(), i.op_deref());
                __wrap_iter::<*mut unique_ptr_array_PersistentNode_256>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_9047(
    mut __first: __wrap_iter<*mut unique_ptr_CompilationEventCallback>,
    __last: __wrap_iter<*mut unique_ptr_CompilationEventCallback>,
    mut __pred: CompilationStateImpl_TriggerCallbacks_Lambda,
) -> __wrap_iter<*mut unique_ptr_CompilationEventCallback> {
    __first = find_if_5ee7(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_bc68b::<unique_ptr_CompilationEventCallback>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut unique_ptr_CompilationEventCallback>::__Cr_op_inc_0be8d(&raw mut i)
                as *const __wrap_iter<*mut unique_ptr_CompilationEventCallback>;
            __Cr_op_eq_T_T_bc68b::<unique_ptr_CompilationEventCallback>(*p_1, __last)
        } {
            if !CompilationStateImpl_TriggerCallbacks_Lambda::call_b590(&raw const __pred, *i.op_deref()) {
                unique_ptr_CompilationEventCallback::op_assign_unique_ptr_CompilationEventCallback_ref(
                    __first.op_deref(),
                    i.op_deref(),
                );
                __wrap_iter::<*mut unique_ptr_CompilationEventCallback>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_6ff9(
    mut __first: __wrap_iter<*mut AllocationCounter_AllocationObserverCounter>,
    __last: __wrap_iter<*mut AllocationCounter_AllocationObserverCounter>,
    mut __pred: AllocationCounter_InvokeAllocationObservers_Lambda,
) -> __wrap_iter<*mut AllocationCounter_AllocationObserverCounter> {
    __first = find_if_d043(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_bc68b::<AllocationCounter_AllocationObserverCounter>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut AllocationCounter_AllocationObserverCounter>::__Cr_op_inc_0be8d(&raw mut i)
                as *const __wrap_iter<*mut AllocationCounter_AllocationObserverCounter>;
            __Cr_op_eq_T_T_bc68b::<AllocationCounter_AllocationObserverCounter>(*p_1, __last)
        } {
            if !AllocationCounter_InvokeAllocationObservers_Lambda::call(&raw const __pred, i.op_deref()) {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter::<*mut AllocationCounter_AllocationObserverCounter>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_5508(
    mut __first: __wrap_iter<*mut *mut Cluster>,
    __last: __wrap_iter<*mut *mut Cluster>,
    mut __pred: BuiltinsSorter_SortClusters_Lambda_150,
) -> __wrap_iter<*mut *mut Cluster> {
    __first = find_if_1878(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_bc68b::<*mut Cluster>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut *mut Cluster>::__Cr_op_inc_0be8d(&raw mut i)
                as *const __wrap_iter<*mut *mut Cluster>;
            __Cr_op_eq_T_T_bc68b::<*mut Cluster>(*p_1, __last)
        } {
            if !BuiltinsSorter_SortClusters_Lambda_150::call(&raw const __pred, *i.op_deref()) {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter::<*mut *mut Cluster>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_249f(
    mut __first: __wrap_iter<*mut *mut LargePage>,
    __last: __wrap_iter<*mut *mut LargePage>,
    mut __pred: MemoryPool_LargePagePoolImpl_Add_Lambda,
) -> __wrap_iter<*mut *mut LargePage> {
    __first = find_if_6b5f(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_bc68b::<*mut LargePage>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut *mut LargePage>::__Cr_op_inc_0be8d(&raw mut i)
                as *const __wrap_iter<*mut *mut LargePage>;
            __Cr_op_eq_T_T_bc68b::<*mut LargePage>(*p_1, __last)
        } {
            if !MemoryPool_LargePagePoolImpl_Add_Lambda::call(&raw const __pred, *i.op_deref()) {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter::<*mut *mut LargePage>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_3fa8(
    mut __first: __wrap_iter<*mut MemoryPool_PooledVirtualMemory>,
    __last: __wrap_iter<*mut MemoryPool_PooledVirtualMemory>,
    mut __pred: MemoryPool_PoolImpl_ReleaseUpTo_Lambda<MemoryPool_PooledVirtualMemory>,
) -> __wrap_iter<*mut MemoryPool_PooledVirtualMemory> {
    __first = find_if_7bac(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_bc68b::<MemoryPool_PooledVirtualMemory>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut MemoryPool_PooledVirtualMemory>::__Cr_op_inc_0be8d(&raw mut i)
                as *const __wrap_iter<*mut MemoryPool_PooledVirtualMemory>;
            __Cr_op_eq_T_T_bc68b::<MemoryPool_PooledVirtualMemory>(*p_1, __last)
        } {
            if !MemoryPool_PoolImpl_ReleaseUpTo_Lambda::<MemoryPool_PooledVirtualMemory>::call_PooledVirtualMemory_ref(
                &raw const __pred,
                i.op_deref(),
            ) {
                MemoryPool_PooledVirtualMemory::op_assign(__first.op_deref(), i.op_deref());
                __wrap_iter::<*mut MemoryPool_PooledVirtualMemory>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_347e(
    mut __first: __wrap_iter<*mut PooledPage>,
    __last: __wrap_iter<*mut PooledPage>,
    mut __pred: MemoryPool_PoolImpl_ReleaseUpTo_Lambda<PooledPage>,
) -> __wrap_iter<*mut PooledPage> {
    __first = find_if_2c6a(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_bc68b::<PooledPage>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 =
                __wrap_iter::<*mut PooledPage>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut PooledPage>;
            __Cr_op_eq_T_T_bc68b::<PooledPage>(*p_1, __last)
        } {
            if !MemoryPool_PoolImpl_ReleaseUpTo_Lambda::<PooledPage>::call(&raw const __pred, i.op_deref()) {
                PooledPage::op_assign(__first.op_deref(), i.op_deref());
                __wrap_iter::<*mut PooledPage>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_4f2d(
    mut __first: __wrap_iter<*mut PooledPage>,
    __last: __wrap_iter<*mut PooledPage>,
    mut __pred: MemoryPool_LargePagePoolImpl_ReleaseUpTo_Lambda,
) -> __wrap_iter<*mut PooledPage> {
    __first = find_if_22d1(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_bc68b::<PooledPage>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 =
                __wrap_iter::<*mut PooledPage>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut PooledPage>;
            __Cr_op_eq_T_T_bc68b::<PooledPage>(*p_1, __last)
        } {
            if !MemoryPool_LargePagePoolImpl_ReleaseUpTo_Lambda::call_PooledPage(&raw const __pred, i.op_deref()) {
                PooledPage::op_assign(__first.op_deref(), i.op_deref());
                __wrap_iter::<*mut PooledPage>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_09ab(
    mut __first: __wrap_iter<*mut WeakScriptHandle>,
    __last: __wrap_iter<*mut WeakScriptHandle>,
    mut __pred: WasmEngine_GetOrCreateScript_Lambda,
) -> __wrap_iter<*mut WeakScriptHandle> {
    __first = find_if_af9a(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_bc68b::<WeakScriptHandle>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut WeakScriptHandle>::__Cr_op_inc_0be8d(&raw mut i)
                as *const __wrap_iter<*mut WeakScriptHandle>;
            __Cr_op_eq_T_T_bc68b::<WeakScriptHandle>(*p_1, __last)
        } {
            if !WasmEngine_GetOrCreateScript_Lambda::call(&raw const __pred, i.op_deref()) {
                WeakScriptHandle::op_assign(__first.op_deref(), i.op_deref());
                __wrap_iter::<*mut WeakScriptHandle>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_2c14(
    mut __first: reverse_iterator<__wrap_iter<*mut PreFinalizer>>,
    __last: reverse_iterator<__wrap_iter<*mut PreFinalizer>>,
    mut __pred: PreFinalizerHandler_InvokePreFinalizers_Lambda,
) -> reverse_iterator<__wrap_iter<*mut PreFinalizer>> {
    __first = find_if_1a40(__first, __last, &raw mut __pred);
    if __Cr_op_ne_T_T_222_5f9c1::<PreFinalizer>(__first, __last) {
        let mut i = __first;
        while {
            let p_1 = reverse_iterator::<__wrap_iter<*mut PreFinalizer>>::__Cr_op_inc_993af(&raw mut i)
                as *const reverse_iterator<__wrap_iter<*mut PreFinalizer>>;
            __Cr_op_ne_T_T_222_5f9c1::<PreFinalizer>(*p_1, __last)
        } {
            if !PreFinalizerHandler_InvokePreFinalizers_Lambda::call(&raw const __pred, *i.__Cr_op_deref_const_390b9())
            {
                *__first.__Cr_op_deref_const_390b9() = *i.__Cr_op_deref_const_390b9();
                reverse_iterator::<__wrap_iter<*mut PreFinalizer>>::__Cr_op_inc_993af(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_MapRef_ptr_Lambda(
    mut __first: *mut MapRef,
    __last: *mut MapRef,
    mut __pred: JSNativeContextSpecialization_RemoveImpossibleMaps_Lambda,
) -> *mut MapRef {
    __first = find_if_MapRef_ptr_Lambda_ref(__first, __last, &raw mut __pred);
    if __first != __last {
        let mut i = __first;
        while {
            i = i.add(1);
            i
        } != __last
        {
            if !JSNativeContextSpecialization_RemoveImpossibleMaps_Lambda::call(&raw const __pred, *i) {
                *__first = *i;
                __first = __first.add(1);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn remove_if_SpillRange_ptr_ptr_Lambda(
    mut __first: *mut *mut SpillRange,
    __last: *mut *mut SpillRange,
    mut __pred: OperandAssigner_AssignSpillSlots_Lambda,
) -> *mut *mut SpillRange {
    __first = find_if_SpillRange_ptr_ptr_Lambda_ref(__first, __last, &raw mut __pred);
    if __first != __last {
        let mut i = __first;
        while {
            i = i.add(1);
            i
        } != __last
        {
            if !OperandAssigner_AssignSpillSlots_Lambda::call(&raw const __pred, *i) {
                *__first = *i;
                __first = __first.add(1);
            }
        }
    }
    __first
}
