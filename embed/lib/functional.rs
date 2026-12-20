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
// From third_party/libc++/src/include/__functional/bind_front.h, third_party/libc++/src/include/__functional/function.h, third_party/libc++/src/include/__functional/hash.h, third_party/libc++/src/include/__functional/identity.h, third_party/libc++/src/include/__functional/invoke.h, third_party/libc++/src/include/__functional/operations.h, third_party/libc++/src/include/__functional/perfect_forward.h, third_party/libc++/src/include/__functional/ranges_operations.h
// What libv8.so has in another form than lib/functional.rs, or alone.

use super::*;
use crate::lib::utility::swap_mut_7;
use crate::src::base::logging;
use crate::src::base::once::CallOnceClosureVoid;
#[cfg(feature = "v8")]
use crate::test_::cctest::test_api;

rt::forward!(CallOnceClosureVoid as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __policy_func_2_2<T> {
    /// Inline storage for small objects.
    pub __buf: __policy_storage,
    pub __func: Option<T>,
    /// The policy that describes how to move / copy / destroy __buf_. Never
    /// null, even if the function is empty.
    pub __policy: *const __policy,
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> bool> {
    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure<_Fun: Copy>(__buf: *const __policy_storage) -> bool
    where
        _Fun: test_api::Call<bool, 0, (), ()>,
    {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut _Fun;
        __invoke_r::<*mut _Fun, bool, _Fun, (), ()>(func)
    }
}

impl __policy_func<unsafe fn(*const __policy_storage)> {
    #[inline]
    pub unsafe fn __call_func_call_once_closure_2(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CallOnceClosureVoid;
        __invoke_r_ref_void_2::<*mut CallOnceClosureVoid, CallOnceClosureVoid>(func);
    }

    #[inline]
    pub unsafe fn construct_from_call_once_closure_2(this: *mut Self, __f: *mut CallOnceClosureVoid) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CallOnceClosureVoid>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_call_once_closure_2);
        (*this).__policy = __policy::__create::<CallOnceClosureVoid>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CallOnceClosureVoid, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<CallOnceClosureVoid>()) as *mut CallOnceClosureVoid, *__f)
                    as *mut rt::c_void;
        }
    }
}

impl<T: Copy> __policy_func<unsafe fn(*const __policy_storage, T)> {
    #[inline]
    pub unsafe fn __call_func_3<U: Copy, _Fun: Copy, V: Copy, W: Copy>(__buf: *const __policy_storage, __args: U)
    where
        _Fun: type_traits::CallWithArgs<U, W>,
    {
        let func = *(*__buf).__large() as *mut _Fun;
        __invoke_r_void::<*mut _Fun, U, _Fun, V, W>(func, __args);
    }
}

impl<T: Copy> __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut T)> {
    #[inline]
    pub unsafe fn __call_func_move<U: Copy, _Fun: Copy>(__buf: *const __policy_storage, __args: U)
    where
        _Fun: type_traits::CallWithArgs<U, ()>,
    {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut _Fun;
        __invoke_r_void::<*mut _Fun, U, _Fun, U, ()>(func, __args);
    }
}

impl<T: Copy> __policy_func<unsafe fn(*const __policy_storage, *mut T)> {
    #[inline]
    pub unsafe fn __call_func_move<_Fun: Copy>(__buf: *const __policy_storage, __args: T)
    where
        _Fun: type_traits::CallWithArgs<T, ()>,
    {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut _Fun;
        __invoke_r_void::<*mut _Fun, T, _Fun, T, ()>(func, __args);
    }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> bool> {
    #[inline]
    pub unsafe fn call_3(this: *const Self) -> bool { rt::known((*this).__func)(&raw const (*this).__buf) }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> usize> {
    #[inline]
    pub unsafe fn call_2(this: *const Self) -> MaybeLocal<Value> {
        rt::same_bytes(rt::known((*this).__func)(&raw const (*this).__buf))
    }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)> {
    #[inline]
    pub unsafe fn call_4(this: *const Self, __args: *mut VariantWasmModuleObject) {
        rt::known((*this).__func)(&raw const (*this).__buf, __args);
    }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)> {
    #[inline]
    pub unsafe fn call_compiled_wasm_module(this: *const Self, __args: *mut CompiledWasmModule) {
        rt::known((*this).__func)(&raw const (*this).__buf, __args);
    }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)> {
    #[inline]
    pub unsafe fn call_module_caching_interface(this: *const Self, __args: *mut ModuleCachingInterface) {
        rt::known((*this).__func)(&raw const (*this).__buf, __args);
    }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)> {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut rt::c_void, __args_2: *mut string_view) {
        rt::known((*this).__func)(&raw const (*this).__buf, __args, __args_2);
    }
}

impl<T: Copy> __policy_func_2_2<T> {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        swap_mut_7::<Option<T>>(&raw mut (*this).__func, &raw mut (*__f).__func);
        swap_mut::<*const __policy>(&raw mut (*this).__policy, &raw mut (*__f).__policy);
        swap_mut::<__policy_storage>(&raw mut (*this).__buf, &raw mut (*__f).__buf);
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !(*(*this).__policy).__is_null }
}

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> usize> as New_3_2: new() -> Self = __policy_func::<unsafe fn(*const __policy_storage) -> usize>::new_97);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>> as New_3_2: new() -> Self = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Boolean>>::new_106);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as New_3_2: new() -> Self = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::new_109);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> as New_3_2: new() -> Self = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<String>>::new_110);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as New_3_2: new() -> Self = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::new_112);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as New_3_2: new() -> Self = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::new_113);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>> as New_3_2: new() -> Self = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Word32T>>::new_115);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)> as New_3: new() -> Self = __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)>::new_125);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage, usize, usize)> as New_6_2: new() -> Self = __policy_func::<unsafe fn(*const __policy_storage, usize, usize)>::new_127);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)> as New_3: new() -> Self = __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)>::new_128);

rt::forward!(__policy_func_117 as New_6_2: new() -> Self = Self::new_132);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)> as New_3: new() -> Self = __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)>::new_137);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void> as New_3: new() -> Self = __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void>::new_138);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> Handle<Object>> as Construct_2<ComputeAccessorDescriptorAccessInfoClosure>: construct(this: *mut Self, __f: *mut ComputeAccessorDescriptorAccessInfoClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> Handle<Object>>::construct_from_compute_accessor_descriptor_access_info_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> Handle<Object>> as Construct_2<ComputeDictionaryProtoAccessInfoClosure>: construct(this: *mut Self, __f: *mut ComputeDictionaryProtoAccessInfoClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> Handle<Object>>::construct_from_compute_dictionary_proto_access_info_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>> as Construct_2<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_5>: construct(this: *mut Self, __f: *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_5) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Boolean>>::construct_from_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>> as Construct_2<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_6>: construct(this: *mut Self, __f: *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_6) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Boolean>>::construct_from_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Construct_2<JSCallRuntime1Closure>: construct(this: *mut Self, __f: *mut JSCallRuntime1Closure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::construct_from_js_call_runtime1_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Construct_2<JSCallRuntime2Closure>: construct(this: *mut Self, __f: *mut JSCallRuntime2Closure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::construct_from_js_call_runtime2_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Construct_2<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2>: construct(this: *mut Self, __f: *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::construct_from_reduce_array_prototype_at_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Construct_2<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure>: construct(this: *mut Self, __f: *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::construct_from_reduce_array_prototype_sort_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Construct_2<JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::construct_from_reduce_js_call_with_array_like_or_spread_of_empty_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Construct_2<JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure_2>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure_2) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::construct_from_reduce_js_call_with_array_like_or_spread_of_empty_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Construct_2<CallPromiseExecutorClosure>: construct(this: *mut Self, __f: *mut CallPromiseExecutorClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::construct_from_call_promise_executor_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Construct_2<CallPromiseRejectClosure>: construct(this: *mut Self, __f: *mut CallPromiseRejectClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::construct_from_call_promise_reject_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Construct_2<JSCall2Closure>: construct(this: *mut Self, __f: *mut JSCall2Closure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::construct_from_js_call2_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Construct_2<JSCall3Closure>: construct(this: *mut Self, __f: *mut JSCall3Closure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::construct_from_js_call3_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Construct_2<JSCall4Closure>: construct(this: *mut Self, __f: *mut JSCall4Closure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::construct_from_js_call4_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Construct_2<CopyNodeClosure>: construct(this: *mut Self, __f: *mut CopyNodeClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::construct_from_copy_node_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Construct_2<JSTypedLoweringReduceJSLoadContextClosure_2>: construct(this: *mut Self, __f: *mut JSTypedLoweringReduceJSLoadContextClosure_2) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::construct_from_reduce_js_load_context_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Construct_2<JSTypedLoweringReduceJSLoadContextClosure_3>: construct(this: *mut Self, __f: *mut JSTypedLoweringReduceJSLoadContextClosure_3) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::construct_from_reduce_js_load_context_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Construct_2<JSTypedLoweringReduceJSLoadContextClosure_4>: construct(this: *mut Self, __f: *mut JSTypedLoweringReduceJSLoadContextClosure_4) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::construct_from_reduce_js_load_context_closure_3);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Construct_2<JSTypedLoweringReduceJSLoadContextClosure_5>: construct(this: *mut Self, __f: *mut JSTypedLoweringReduceJSLoadContextClosure_5) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::construct_from_reduce_js_load_context_closure_4);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Construct_2<JSTypedLoweringReduceJSLoadContextClosure>: construct(this: *mut Self, __f: *mut JSTypedLoweringReduceJSLoadContextClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::construct_from_reduce_js_load_context_closure_5);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Construct_2<JSTypedLoweringReduceJSLoadContextClosure_7>: construct(this: *mut Self, __f: *mut JSTypedLoweringReduceJSLoadContextClosure_7) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::construct_from_reduce_js_load_context_closure_6);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Construct_2<JSTypedLoweringReduceJSLoadContextClosure_8>: construct(this: *mut Self, __f: *mut JSTypedLoweringReduceJSLoadContextClosure_8) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::construct_from_reduce_js_load_context_closure_7);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Construct_2<JSTypedLoweringReduceJSLoadContextClosure_6>: construct(this: *mut Self, __f: *mut JSTypedLoweringReduceJSLoadContextClosure_6) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::construct_from_reduce_js_load_context_closure_8);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_3>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_3) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<String>>::construct_from_reduce_string_prototype_char_at_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeCharAtClosure>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<String>>::construct_from_reduce_string_prototype_char_at_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<String>>::construct_from_reduce_string_prototype_char_at_closure_3);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_4>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_4) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<String>>::construct_from_reduce_string_prototype_char_at_closure_4);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_7>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_7) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<String>>::construct_from_reduce_string_prototype_slice_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeSliceClosure>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<String>>::construct_from_reduce_string_prototype_slice_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<String>>::construct_from_reduce_string_prototype_slice_closure_3);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_9>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_9) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<String>>::construct_from_reduce_string_prototype_slice_closure_4);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildLengthClosure>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_length_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildLengthClosure_2>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_2) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_length_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildLengthClosure_9>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_9) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_length_closure_3);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildLengthClosure_10>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_10) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_length_closure_4);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildLengthClosure_3>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_3) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_length_closure_5);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildLengthClosure_5>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_5) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_length_closure_6);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildLengthClosure_11>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_11) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_length_closure_7);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildLengthClosure_4>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_4) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_length_closure_8);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildLengthClosure_6>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_6) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_length_closure_9);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildLengthClosure_12>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_12) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_length_closure_10);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildLengthClosure_7>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_7) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_length_closure_11);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildLengthClosure_8>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_8) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_length_closure_12);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildByteLengthClosure_8>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_8) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_byte_length_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildByteLengthClosure>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_byte_length_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildByteLengthClosure_9>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_9) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_byte_length_closure_3);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildByteLengthClosure_10>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_10) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_byte_length_closure_4);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildByteLengthClosure_2>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_2) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_byte_length_closure_5);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildByteLengthClosure_4>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_4) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_byte_length_closure_6);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildByteLengthClosure_11>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_11) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_byte_length_closure_7);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildByteLengthClosure_3>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_3) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_byte_length_closure_8);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildByteLengthClosure_5>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_5) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_byte_length_closure_9);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildByteLengthClosure_12>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_12) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_byte_length_closure_10);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildByteLengthClosure_6>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_6) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_byte_length_closure_11);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Construct_2<ArrayBufferViewAccessBuilderBuildByteLengthClosure_7>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_7) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::construct_from_build_byte_length_closure_12);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeSubstringClosure>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeSubstringClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_string_prototype_substring_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeSubstringClosure_2>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeSubstringClosure_2) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_string_prototype_substring_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_3>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_3) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_string_prototype_ends_with_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_string_prototype_ends_with_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_4>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_4) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_string_prototype_ends_with_closure_3);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_string_prototype_ends_with_closure_4);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_3>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_3) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_string_prototype_char_code_at_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_string_prototype_char_code_at_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_string_prototype_char_code_at_closure_3);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_4>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_4) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_string_prototype_char_code_at_closure_4);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_8>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_8) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_string_prototype_slice_closure_5);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_10>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_10) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_string_prototype_slice_closure_6);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_string_prototype_slice_closure_7);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_string_prototype_slice_closure_8);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_string_prototype_slice_closure_9);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5>: construct(this: *mut Self, __f: *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_string_prototype_slice_closure_10);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure>: construct(this: *mut Self, __f: *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_array_prototype_at_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_3>: construct(this: *mut Self, __f: *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_3) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_array_prototype_at_closure_3);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure>: construct(this: *mut Self, __f: *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_array_prototype_index_of_includes_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure_2>: construct(this: *mut Self, __f: *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure_2) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_array_prototype_index_of_includes_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure>: construct(this: *mut Self, __f: *mut JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_array_buffer_view_byte_length_accessor_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure_2>: construct(this: *mut Self, __f: *mut JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure_2) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_array_buffer_view_byte_length_accessor_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<JSCallReducerReduceTypedArrayPrototypeLengthClosure>: construct(this: *mut Self, __f: *mut JSCallReducerReduceTypedArrayPrototypeLengthClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_typed_array_prototype_length_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Construct_2<JSCallReducerReduceTypedArrayPrototypeLengthClosure_2>: construct(this: *mut Self, __f: *mut JSCallReducerReduceTypedArrayPrototypeLengthClosure_2) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::construct_from_reduce_typed_array_prototype_length_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>> as Construct_2<ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Word32T>>::construct_from_build_detached_or_out_of_bounds_check_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>> as Construct_2<ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Word32T>>::construct_from_build_detached_or_out_of_bounds_check_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>> as Construct_2<ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Word32T>>::construct_from_build_detached_or_out_of_bounds_check_closure_3);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>> as Construct_2<ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_4>: construct(this: *mut Self, __f: *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_4) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Word32T>>::construct_from_build_detached_or_out_of_bounds_check_closure_4);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as Construct_2<ReduceNewArrayClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>: construct(this: *mut Self, __f: *mut ReduceNewArrayClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>) = __policy_func::<unsafe fn(*const __policy_storage) -> V<Word32>>::construct_from_reduce_new_array_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as Construct_2<ReduceDoubleArrayMinMaxClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>: construct(this: *mut Self, __f: *mut ReduceDoubleArrayMinMaxClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>) = __policy_func::<unsafe fn(*const __policy_storage) -> V<Word32>>::construct_from_reduce_double_array_min_max_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as Construct_2<MachineLoweringReducerCreateSubstringClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>: construct(this: *mut Self, __f: *mut MachineLoweringReducerCreateSubstringClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>) = __policy_func::<unsafe fn(*const __policy_storage) -> V<Word32>>::construct_from_create_substring_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as Construct_2<MachineLoweringReducerCreateSubstringClosure_2<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>: construct(this: *mut Self, __f: *mut MachineLoweringReducerCreateSubstringClosure_2<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>) = __policy_func::<unsafe fn(*const __policy_storage) -> V<Word32>>::construct_from_create_substring_closure_4);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as Construct_2<ReduceStringLocaleCompareIntlClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>: construct(this: *mut Self, __f: *mut ReduceStringLocaleCompareIntlClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>) = __policy_func::<unsafe fn(*const __policy_storage) -> V<Word32>>::construct_from_reduce_string_locale_compare_intl_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as Construct_2<TurboshaftGraphBuildingInterfaceArrayCopyClosure>: construct(this: *mut Self, __f: *mut TurboshaftGraphBuildingInterfaceArrayCopyClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> V<Word32>>::construct_from_array_copy_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as Construct_2<TurboshaftGraphBuildingInterfaceArrayCopyClosure_2>: construct(this: *mut Self, __f: *mut TurboshaftGraphBuildingInterfaceArrayCopyClosure_2) = __policy_func::<unsafe fn(*const __policy_storage) -> V<Word32>>::construct_from_array_copy_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as Construct_2<ArrayFillImplClosure>: construct(this: *mut Self, __f: *mut ArrayFillImplClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> V<Word32>>::construct_from_array_fill_impl_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> *mut BasicBlock> as Construct_2<VisitJumpLoopClosure>: construct(this: *mut Self, __f: *mut VisitJumpLoopClosure) = __policy_func::<unsafe fn(*const __policy_storage) -> *mut BasicBlock>::construct_from_visit_jump_loop_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<CallOnceClosureVoid>: construct(this: *mut Self, __f: *mut CallOnceClosureVoid) = __policy_func::<unsafe fn(*const __policy_storage)>::construct_from_call_once_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>> as NewCopy_2_2: new_copy(__f: *const Self) -> Self = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Boolean>>::new_copy_116);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as NewCopy_2_2: new_copy(__f: *const Self) -> Self = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::new_copy_121);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> as NewCopy_2_2: new_copy(__f: *const Self) -> Self = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<String>>::new_copy_123);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as NewCopy_2_2: new_copy(__f: *const Self) -> Self = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::new_copy_125);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as NewCopy_2_2: new_copy(__f: *const Self) -> Self = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::new_copy_127);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>> as NewCopy_2_2: new_copy(__f: *const Self) -> Self = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Word32T>>::new_copy_129);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)> as NewCopy_2: new_copy(__f: *const Self) -> Self = __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)>::new_copy_148);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)> as NewCopy_2: new_copy(__f: *const Self) -> Self = __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>::new_copy_150);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)> as NewCopy_2: new_copy(__f: *const Self) -> Self = __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)>::new_copy_172);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void> as NewCopy_2: new_copy(__f: *const Self) -> Self = __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void>::new_copy_174);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> bool> as Destroy_2: destroy(this: *mut Self) = __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage) -> bool>::destroy);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> usize> as Destroy_3_2: destroy(this: *mut Self) = __policy_func::<unsafe fn(*const __policy_storage) -> usize>::destroy_152);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> Handle<Object>> as Destroy_3_2: destroy(this: *mut Self) = __policy_func::<unsafe fn(*const __policy_storage) -> Handle<Object>>::destroy_163);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>> as Destroy_3_2: destroy(this: *mut Self) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Boolean>>::destroy_172);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Destroy_3_2: destroy(this: *mut Self) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Object>>::destroy_187);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> as Destroy_3_2: destroy(this: *mut Self) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<String>>::destroy_194);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Destroy_3_2: destroy(this: *mut Self) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>::destroy_198);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Destroy_3_2: destroy(this: *mut Self) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Number>>::destroy_201);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>> as Destroy_3_2: destroy(this: *mut Self) = __policy_func::<unsafe fn(*const __policy_storage) -> TNode<Word32T>>::destroy_205);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as Destroy_3_2: destroy(this: *mut Self) = __policy_func::<unsafe fn(*const __policy_storage) -> V<Word32>>::destroy_213);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> *mut BasicBlock> as Destroy_3_2: destroy(this: *mut Self) = __policy_func::<unsafe fn(*const __policy_storage) -> *mut BasicBlock>::destroy_214);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)> as Destroy_2: destroy(this: *mut Self) = __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)>::destroy_238);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)> as Destroy_2: destroy(this: *mut Self) = __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>::destroy_241);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)> as Destroy_2: destroy(this: *mut Self) = __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)>::destroy_244);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)> as Destroy_2: destroy(this: *mut Self) = __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)>::destroy_300);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void> as Destroy_2: destroy(this: *mut Self) = __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void>::destroy_302);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> bool> as Call_2<bool>: call(this: *const Self) -> bool = __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage) -> bool>::call_3);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> usize> as Call_2<MaybeLocal<Value>>: call(this: *const Self) -> MaybeLocal<Value> = __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage) -> usize>::call_2);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)> as CallWithArgs<CompiledWasmModule>: call(this: *const Self, __args: *mut CompiledWasmModule) = __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>::call_compiled_wasm_module);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)> as CallWithArgs<ModuleCachingInterface>: call(this: *const Self, __args: *mut ModuleCachingInterface) = __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)>::call_module_caching_interface);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_8_2<T> {
    pub __f: __policy_func_2_2<T>,
}

impl<T: Copy> function_8_2<T> {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn new() -> Self
    where
        __policy_func_2_2<T>: New_3,
    {
        Self { __f: <__policy_func_2_2<T> as New_3>::new() }
    }

    #[inline]
    pub unsafe fn from_mutrtcvoid(p1: *mut rt::c_void) -> Self
    where
        __policy_func_2_2<T>: New_3,
    {
        Self { __f: <__policy_func_2_2<T> as New_3>::new() }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self
    where
        __policy_func_2_2<T>: NewCopy_2,
    {
        Self { __f: <__policy_func_2_2<T> as NewCopy_2>::new_copy(&raw const (*other).__f) }
    }

    #[inline]
    pub unsafe fn construct<_Fp: Copy>(this: *mut Self, mut __f: _Fp)
    where
        __policy_func_2_2<T>: Construct<_Fp>,
    {
        <__policy_func_2_2<T> as Construct<_Fp>>::construct(&raw mut (*this).__f, &raw mut __f);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __f: *const Self) -> *mut Self
    where
        Self: rt::Destroy,
        __policy_func_2_2<T>: NewCopy_2,
    {
        Self::swap(&mut rt::scoped(Self::new_copy(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        __policy_func_2_2<T>: Destroy_2,
    {
        <__policy_func_2_2<T> as Destroy_2>::destroy(&raw mut (*this).__f);
    }

    /// function modifiers:
    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        __policy_func_2_2::<T>::swap(&raw mut (*this).__f, &raw mut (*__f).__f);
    }

    /// function capacity:
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { __policy_func_2_2::<T>::to_bool(&raw const (*this).__f) }
}

impl<T: Copy, U: Copy> function_3<T, U> {
    /// function invocation:
    #[inline]
    pub unsafe fn call(this: *const Self, __args: T) -> U {
        __policy_func::<unsafe fn(*const __policy_storage, T) -> U>::call_5(&raw const (*this).__f, __args)
    }
}

impl<T: Copy> function_2<T> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage) -> T>: New_3_2,
    {
        Self { __f: <__policy_func<unsafe fn(*const __policy_storage) -> T> as New_3_2>::new() }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage) -> T>: NewCopy_2_2,
    {
        Self {
            __f: <__policy_func<unsafe fn(*const __policy_storage) -> T> as NewCopy_2_2>::new_copy(
                &raw const (*other).__f,
            ),
        }
    }

    #[inline]
    pub unsafe fn construct<_Fp: Copy>(this: *mut Self, mut __f: _Fp)
    where
        __policy_func<unsafe fn(*const __policy_storage) -> T>: Construct_2<_Fp>,
    {
        <__policy_func<unsafe fn(*const __policy_storage) -> T> as Construct_2<_Fp>>::construct(
            &raw mut (*this).__f,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __f: *const Self) -> *mut Self
    where
        Self: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage) -> T>: NewCopy_2_2,
    {
        Self::swap(&mut rt::scoped(Self::new_copy(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        __policy_func<unsafe fn(*const __policy_storage) -> T>: Destroy_3_2,
    {
        <__policy_func<unsafe fn(*const __policy_storage) -> T> as Destroy_3_2>::destroy(&raw mut (*this).__f);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage) -> T>::swap(&raw mut (*this).__f, &raw mut (*__f).__f);
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __policy_func::<unsafe fn(*const __policy_storage) -> T>::to_bool(&raw const (*this).__f)
    }

    #[inline]
    pub unsafe fn call(this: *const Self) -> T {
        __policy_func::<unsafe fn(*const __policy_storage) -> T>::call_3(&raw const (*this).__f)
    }
}

impl<T: Copy, U: Copy> function_5<*const __policy_storage, T, U> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage, T, U)>: New_6_2,
    {
        Self { __f: <__policy_func<unsafe fn(*const __policy_storage, T, U)> as New_6_2>::new() }
    }
}

impl function_5<*mut string, *const __policy_storage, *const i8> {
    #[inline]
    pub unsafe fn from_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __f: __policy_func::<unsafe fn(*mut string, *const __policy_storage, *const i8)>::new_8() }
    }
}

impl function_8_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __f: __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>::new_move_110(&raw mut (*other).__f) }
    }
}

impl<T: Copy, U: Copy> function<T, *const U> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __f: *const Self) -> *mut Self
    where
        Self: rt::Destroy,
        __policy_func<unsafe fn(T, *const U)>: NewCopy,
    {
        Self::swap(&mut rt::scoped(Self::new_copy(__f)).0, this);
        this
    }
}

impl function_40 {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __f: *const Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_copy(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        __policy_func_117::swap(&raw mut (*this).__f, &raw mut (*__f).__f);
    }
}

impl<T: Copy> function_8_2<unsafe extern "C" fn(*const __policy_storage) -> T> {
    #[inline]
    pub unsafe fn call<U: Copy>(this: *const Self) -> U
    where
        __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> T>: Call_2<U>,
    {
        <__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> T> as Call_2<U>>::call(
            &raw const (*this).__f,
        )
    }
}

impl function_8_2<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)> {
    #[inline]
    pub unsafe fn call_wasm_module_object(this: *const Self, mut __args: VariantWasmModuleObject) {
        __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)>::call_4(
            &raw const (*this).__f,
            &raw mut __args,
        );
    }
}

impl<T: Copy> function_8_2<unsafe extern "C" fn(*const __policy_storage, *mut T)> {
    #[inline]
    pub unsafe fn call_2(this: *const Self, __args: *mut T)
    where
        __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut T)>: CallWithArgs<T>,
    {
        <__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut T)> as CallWithArgs<T>>::call(
            &raw const (*this).__f,
            __args,
        );
    }
}

impl function_5<*const __policy_storage, Builtin, *mut Handle<Code>> {
    #[inline]
    pub unsafe fn call_4(this: *const Self, __args: Builtin, mut __args_2: Handle<Code>) {
        __policy_func::<unsafe fn(*const __policy_storage, Builtin, *mut Handle<Code>)>::call(
            &raw const (*this).__f,
            __args,
            &raw mut __args_2,
        );
    }
}

impl function_8_2<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)> {
    #[inline]
    pub unsafe fn call_4(this: *const Self, __args: *mut rt::c_void, mut __args_2: string_view) {
        __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)>::call(
            &raw const (*this).__f,
            __args,
            &raw mut __args_2,
        );
    }
}

impl<T: Copy> rt::Destroy for function_8_2<T>
where
    __policy_func_2_2<T>: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut function_8_2<T>) { function_8_2::<T>::destroy(this) }
}

impl<T: Copy> rt::Destroy for function_2<T>
where
    __policy_func<unsafe fn(*const __policy_storage) -> T>: Destroy_3_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut function_2<T>) { function_2::<T>::destroy(this) }
}

pub trait New_3_2: Sized {
    unsafe fn new() -> Self;
}

pub trait New_6_2: Sized {
    unsafe fn new() -> Self;
}

impl<T: Copy> gmock_actions::New for function_2<T>
where
    __policy_func<unsafe fn(*const __policy_storage) -> T>: New_3_2,
{
    #[inline(always)]
    unsafe fn new() -> Self { function_2::<T>::new() }
}

impl<T: Copy, U: Copy> gmock_actions::New for function_5<*const __policy_storage, T, U>
where
    __policy_func<unsafe fn(*const __policy_storage, T, U)>: New_6_2,
{
    #[inline(always)]
    unsafe fn new() -> Self { function_5::<*const __policy_storage, T, U>::new() }
}

pub trait NewCopy_2_2: Sized {
    unsafe fn new_copy(__f: *const Self) -> Self;
}

impl<T: Copy> NewWithZone<*const function_8_2<T>, (), false, (), (), false> for function_8_2<T>
where
    __policy_func_2_2<T>: NewCopy_2,
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { function_8_2::<T>::new_copy(other) }
}

impl<T: Copy> NewWithZone<*const function_2<T>, (), false, (), (), false> for function_2<T>
where
    __policy_func<unsafe fn(*const __policy_storage) -> T>: NewCopy_2_2,
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { function_2::<T>::new_copy(other) }
}

pub trait Construct_2<_Fp>: Sized {
    unsafe fn construct(this: *mut Self, __f: *mut _Fp);
}

impl<T: Copy> AssignFn for function_2<T>
where
    Self: rt::Destroy,
    __policy_func<unsafe fn(*const __policy_storage) -> T>: NewCopy_2_2,
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __f: *const Self) -> *mut Self { function_2::<T>::assign(this, __f) }
}

pub trait Destroy_3_2: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl<T: Copy> v8_maybe::Destroy<(), (), (), 0, 0, 0> for function_8_2<T>
where
    __policy_func_2_2<T>: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { function_8_2::<T>::destroy(this) }
}

impl<T: Copy> v8_maybe::Destroy<(), (), (), 0, 0, 0> for function_2<T>
where
    __policy_func<unsafe fn(*const __policy_storage) -> T>: Destroy_3_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { function_2::<T>::destroy(this) }
}

pub trait Call_2<T>: Sized {
    unsafe fn call(this: *const Self) -> T;
}

pub trait CallWithArgs<T>: Sized {
    unsafe fn call(this: *const Self, __args: *mut T);
}

impl<U: Copy, T: Copy> test_api::Call<U, 0, (), ()> for function_8_2<unsafe extern "C" fn(*const __policy_storage) -> T>
where
    __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> T>: Call_2<U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> U {
        function_8_2::<unsafe extern "C" fn(*const __policy_storage) -> T>::call::<U>(this)
    }
}

impl<T: Copy> test_api::Call<T, 0, (), ()> for function_2<T> {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> T { function_2::<T>::call(this) }
}

impl<T: Copy> type_traits::CallWithArgs<T, ()> for function<*const __policy_storage, T> {
    #[inline(always)]
    unsafe fn call(this: *const Self, __args: T) { function::<*const __policy_storage, T>::call_2(this, __args) }
}

impl __identity {
    #[inline]
    pub unsafe fn call_fn(
        self,
        __t: *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>,
    ) -> *mut Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)> {
        __t
    }
}

#[inline]
pub unsafe fn invoke_8<T: Copy>(__f: *mut T)
where
    T: type_traits::Call_2,
{
    __invoke_3::<T>(__f);
}

#[inline]
pub unsafe fn invoke<T: Copy, U: Copy, V: Copy>(__f: *mut T, __args: U)
where
    T: CallWithAlt<U, V, 0, (), 0, 0>,
{
    __invoke::<T, U, V, 0, (), 0, 0>(__f, __args);
}

#[inline]
pub unsafe fn invoke_string_view_run_command_closure<T: Copy>(__f: *mut T, __args: string_view)
where
    T: type_traits::CallWithArgs<string_view, ()>,
{
    __invoke_18::<T, string_view, ()>(__f, __args);
}

impl<_Tp: Copy> equal_to<_Tp> {
    #[inline]
    pub unsafe fn call_3<T: Copy, U: Copy>(self, __x: _Tp, __y: _Tp) -> bool
    where
        _Tp: logging::EqWithLhs<T, U>,
    {
        <_Tp as logging::EqWithLhs<T, U>>::eq(__x, __y)
    }
}

impl EqualToVoid {
    #[inline]
    pub unsafe fn call<T: Copy>(self, __t: *const string, __u: *const T) -> bool
    where
        *const string: EqWithLhs<T>,
    {
        <*const string as EqWithLhs<T>>::eq(__t, __u)
    }
}

pub trait EqWithLhs<T>: Sized {
    unsafe fn eq(__lhs: *const string, __rhs: *const T) -> bool;
}
