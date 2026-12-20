// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/allocator_traits.h, third_party/libc++/src/include/__memory/assume_aligned.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/destroy.h, third_party/libc++/src/include/__memory/destruct_n.h, third_party/libc++/src/include/__memory/is_sufficiently_aligned.h, third_party/libc++/src/include/__memory/shared_ptr.h, third_party/libc++/src/include/__memory/temp_value.h, third_party/libc++/src/include/__memory/uninitialized_algorithms.h, third_party/libc++/src/include/__memory/unique_ptr.h
// What libv8.so has in another form than src/copies/lib/memory.rs, or alone.

use super::*;
use crate::lib::functional::{__policy_func, function_30};

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_i8(
    __alloc: *mut allocator<UniqueArray<i8>>,
    __first: *mut UniqueArray<i8>,
    __last: *mut UniqueArray<i8>,
    mut __result: *mut UniqueArray<i8>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<AllocatorDestroyRangeReverseI8UniqueArray>);
        __make_exception_guard(
            &raw mut guard,
            AllocatorDestroyRangeReverseI8UniqueArray::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::construct_unique_array(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
        __allocator_destroy(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_pattern_data(
    __alloc: *mut allocator<PatternData>,
    __first: *mut PatternData,
    __last: *mut PatternData,
    mut __result: *mut PatternData,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(
            __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<PatternData>, *mut PatternData>>
        );
        __make_exception_guard(
            &raw mut guard,
            AllocatorDestroyRangeReverse::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::construct_with_arg_allocator_6(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
        __allocator_destroy(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_pattern_item(
    __alloc: *mut allocator<PatternItem>,
    __first: *mut PatternItem,
    __last: *mut PatternItem,
    mut __result: *mut PatternItem,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(
            __exception_guard_noexceptions<AllocatorDestroyRangeReverse<allocator<PatternItem>, *mut PatternItem>>
        );
        __make_exception_guard(
            &raw mut guard,
            AllocatorDestroyRangeReverse::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::construct_with_arg_allocator_3(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::__complete(&raw mut guard);
        __allocator_destroy(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn make_unique_parallel_item(
    __args: *const i8,
    __args_2: *mut function_5<__policy_func<unsafe fn(*const __policy_storage, *mut ParallelItem, *mut JobDelegate)>>,
    __args_3: *mut ParallelItemList,
) -> unique_ptr<ParallelItem, default_delete<ParallelItem>> {
    rt::temp!(t, function_5<__policy_func<unsafe fn(*const __policy_storage, *mut ParallelItem, *mut JobDelegate)>>);
    rt::temp!(t_2, ParallelItemList);
    let p = rt::operator_new(size_of::<ParallelItem>()) as *mut ParallelItem;
    ParallelItem::construct(
        p,
        __args,
        {
            *t.p() = function_5::new_move(__args_2);
            t.live()
        },
        {
            ParallelItemList::construct_move::<{ INLINE_SIZE_4 }, 32>(t_2.p(), __args_3);
            t_2.live()
        },
    );
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_background_compile_task(
    data: *mut ScriptStreamingData,
    isolate: *mut isolate::Isolate,
    type_: ScriptType,
    options: ScriptCompilerCompileOptions,
    compilation_details: *mut CompilationDetails,
    compile_hint_callback: Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>,
    compile_hint_callback_data: *mut rt::c_void,
) -> unique_ptr<BackgroundCompileTask, default_delete<BackgroundCompileTask>> {
    let p = rt::operator_new(size_of::<BackgroundCompileTask>()) as *mut BackgroundCompileTask;
    BackgroundCompileTask::construct_with_streamed_data(
        p,
        data,
        isolate,
        type_,
        options,
        compilation_details,
        compile_hint_callback,
        compile_hint_callback_data,
    );
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_jit_logger(
    isolate: *mut isolate::Isolate,
    code_event_handler: Option<unsafe extern "C" fn(*const JitCodeEvent)>,
) -> unique_ptr<JitLogger, default_delete<JitLogger>> {
    let p = rt::operator_new(size_of::<JitLogger>()) as *mut JitLogger;
    JitLogger::construct(p, isolate, code_event_handler);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_code_assembler_turboshaft_compilation_job(
    __args: *mut isolate::Isolate,
    __args_2: Builtin,
    __args_3: *mut function<__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)>>,
    __args_4: *mut function_30,
    __args_5: *mut AssemblerOptions,
    __args_6: *mut function_3<*mut Zone, *mut CallDescriptor>,
    __args_7: *mut CodeKind,
    __args_8: *mut *const i8,
    __args_9: *mut *mut rt::c_void,
    __args_10: *mut i32,
) -> unique_ptr<CodeAssemblerTurboshaftCompilationJob, default_delete<CodeAssemblerTurboshaftCompilationJob>> {
    rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)>>);
    rt::temp!(t_2, function_30);
    rt::temp!(t_3, function_3<*mut Zone, *mut CallDescriptor>);
    let p = rt::operator_new(size_of::<CodeAssemblerTurboshaftCompilationJob>())
        as *mut CodeAssemblerTurboshaftCompilationJob;
    CodeAssemblerTurboshaftCompilationJob::construct(
        p,
        __args,
        __args_2,
        {
            *t.p() = function::new_copy(__args_3);
            t.live()
        },
        {
            *t_2.p() = function_30::new_copy(__args_4);
            t_2.live()
        },
        __args_5,
        {
            *t_3.p() = function_3::new_copy(__args_6);
            t_3.live()
        },
        *__args_7,
        *__args_8,
        ptr::null(),
        *__args_10,
    );
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_turboshaft_assembler_builtin_compilation_job(
    __args: *mut isolate::Isolate,
    __args_2: Builtin,
    __args_3: *mut function_9<*mut PipelineData, *mut isolate::Isolate, *mut Graph, *mut Zone>,
    __args_4: *mut function_30,
    __args_5: *const AssemblerOptions,
    __args_6: *mut NewBytecodeHandlerCompilationJobTSAClosure,
    __args_7: *mut CodeKind,
    __args_8: *mut *const i8,
    __args_9: *mut BytecodeHandlerData,
    __args_10: *mut *const ProfileDataFromFile,
    __args_11: *mut i32,
) -> unique_ptr<TurboshaftAssemblerBuiltinCompilationJob, default_delete<TurboshaftAssemblerBuiltinCompilationJob>> {
    rt::temp!(t, function_9<*mut PipelineData, *mut isolate::Isolate, *mut Graph, *mut Zone>);
    rt::temp!(t_3, function_30);
    rt::temp!(t_2, function_3<*mut Zone, *mut CallDescriptor>);
    let p = rt::operator_new(size_of::<TurboshaftAssemblerBuiltinCompilationJob>())
        as *mut TurboshaftAssemblerBuiltinCompilationJob;
    TurboshaftAssemblerBuiltinCompilationJob::construct(
        p,
        __args,
        __args_2,
        {
            *t.p() = function_9::new_copy(__args_3);
            t.live()
        },
        {
            *t_3.p() = function_30::new_copy(__args_4);
            t_3.live()
        },
        __args_5,
        {
            function_3::<*mut Zone, *mut CallDescriptor>::construct_2(t_2.p(), *__args_6);
            t_2.live()
        },
        *__args_7,
        *__args_8,
        *__args_9,
        *__args_10,
        *__args_11,
    );
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_call_more_functions_can_be_serialized_callback(
    __args: shared_ptr<NativeModule>,
    __args_2: *mut function<__policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)>>,
) -> unique_ptr<CallMoreFunctionsCanBeSerializedCallback, default_delete<CallMoreFunctionsCanBeSerializedCallback>> {
    rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)>>);
    let p = rt::operator_new(size_of::<CallMoreFunctionsCanBeSerializedCallback>())
        as *mut CallMoreFunctionsCanBeSerializedCallback;
    CallMoreFunctionsCanBeSerializedCallback::construct(p, weak_ptr::from_shared_ptr(__args), {
        *t.p() = function::new_move(__args_2);
        t.live()
    });
    unique_ptr::with_ptr(p)
}
