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
use crate::lib::utility::swap_mut_3;
use crate::src::base::once::CallOnceClosureVoid;
#[cfg(feature = "v8")]
use crate::include::v8_callbacks::CrashKeySize;

pub unsafe fn __is_null_2<_Fp: Copy>(p1: Ptr<_Fp>) -> bool { false }

impl __policy {
    #[inline]
    pub unsafe fn __create_2() -> Ptr<Self> { CREATE_POLICY.p() }
}

rt::forward!(CallOnceClosureVoid as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __policy_func_2_2<T> {
    /// Inline storage for small objects.
    pub __buf: __policy_storage,
    pub __func: Option<T>,
    /// The policy that describes how to move / copy / destroy __buf_. Never
    /// null, even if the function is empty.
    pub __policy: Ptr<__policy>,
}

impl<T: Copy> __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut T)> {
    #[inline]
    pub unsafe fn __empty_func_4(p1: Ptr<__policy_storage>, p2: Ptr<T>) { __throw_bad_function_call_2() }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)> {
    #[inline]
    pub unsafe fn __empty_func_5(p1: Ptr<__policy_storage>, p2: Ptr<rt::c_void>, p3: Ptr<string_view>) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn call_with_2_args(&self, __args: Ptr<rt::c_void>, __args_2: Ptr<string_view>) {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2.raw());
    }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void> {
    #[inline]
    pub unsafe fn __empty_func_6(p1: Ptr<__policy_storage>, p2: Ptr<i8>, p3: CrashKeySize) -> Ptr<rt::c_void> {
        __throw_bad_function_call_2()
    }
}

impl __policy_func<unsafe fn(*const __policy_storage)> {
    pub unsafe fn __call_func_plain_call_once_closure_5(p0: *const __policy_storage) {
        Self::__call_func_2::<CallOnceClosureVoid>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_call_once_closure_2(&self, __f: Ptr<CallOnceClosureVoid>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_call_once_closure_5);
        self.m().__policy = __policy::__create::<CallOnceClosureVoid>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CallOnceClosureVoid>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<CallOnceClosureVoid>()).cast::<CallOnceClosureVoid>(), *__f)
                    .cast();
        }
    }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> bool> {
    #[inline]
    pub unsafe fn call_3(&self) -> bool { rt::known(self.__func)(self.__buf.p().raw()) }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> u64> {
    #[inline]
    pub unsafe fn call_2(&self) -> MaybeLocal<Value> { rt::same_bytes(rt::known(self.__func)(self.__buf.p().raw())) }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)> {
    #[inline]
    pub unsafe fn call(&self, __args: Ptr<VariantWasmModuleObject>) {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw());
    }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)> {
    #[inline]
    pub unsafe fn call_compiled_wasm_module(&self, __args: Ptr<CompiledWasmModule>) {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw());
    }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)> {
    #[inline]
    pub unsafe fn call_module_caching_interface(&self, __args: Ptr<ModuleCachingInterface>) {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw());
    }
}

impl<T: Copy> __policy_func_2_2<T> {
    #[inline]
    pub unsafe fn swap(&self, __f: Ptr<Self>) {
        swap_mut_3(self.__func.p(), __f.__func.p());
        swap_mut(self.__policy.p(), __f.__policy.p());
        swap_mut(self.__buf.p(), __f.__buf.p());
    }

    #[inline]
    pub unsafe fn to_bool(&self) -> bool { !self.__policy.__is_null }
}

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)> as New_7: new() -> Self = Self::new_125);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage, usize, usize)> as New_5_2: new() -> Self = Self::new_127);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)> as New_7: new() -> Self = Self::new_128);

rt::forward!(__policy_func_117 as New_5_2: new() -> Self = Self::new_133);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructTestFastApiCallsStringClosure<JSTypedLoweringReduceJSLoadContextClosure>: construct(&self, __f: Ptr<JSTypedLoweringReduceJSLoadContextClosure>) = Self::construct_from_reduce_js_load_context_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructTestFastApiCallsStringClosure<JSTypedLoweringReduceJSLoadContextClosure_2>: construct(&self, __f: Ptr<JSTypedLoweringReduceJSLoadContextClosure_2>) = Self::construct_from_reduce_js_load_context_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as ConstructTestFastApiCallsStringClosure<ReduceStringPrototypeSubstringClosure>: construct(&self, __f: Ptr<ReduceStringPrototypeSubstringClosure>) = Self::construct_from_reduce_string_prototype_substring_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as ConstructTestFastApiCallsStringClosure<ReduceStringPrototypeSliceClosure>: construct(&self, __f: Ptr<ReduceStringPrototypeSliceClosure>) = Self::construct_from_reduce_string_prototype_slice_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as ConstructTestFastApiCallsStringClosure<ReduceArrayPrototypeIndexOfIncludesClosure>: construct(&self, __f: Ptr<ReduceArrayPrototypeIndexOfIncludesClosure>) = Self::construct_from_reduce_array_prototype_index_of_includes_closure);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as ConstructTestFastApiCallsStringClosure<ReduceNewArrayClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>: construct(&self, __f: Ptr<ReduceNewArrayClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>) = Self::construct_from_reduce_new_array_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as ConstructTestFastApiCallsStringClosure<ReduceDoubleArrayMinMaxClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>: construct(&self, __f: Ptr<ReduceDoubleArrayMinMaxClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>) = Self::construct_from_reduce_double_array_min_max_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as ConstructTestFastApiCallsStringClosure<MachineLoweringReducerCreateSubstringClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>: construct(&self, __f: Ptr<MachineLoweringReducerCreateSubstringClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>) = Self::construct_from_create_substring_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as ConstructTestFastApiCallsStringClosure<MachineLoweringReducerCreateSubstringClosure_2<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>: construct(&self, __f: Ptr<MachineLoweringReducerCreateSubstringClosure_2<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>) = Self::construct_from_create_substring_closure_4);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as ConstructTestFastApiCallsStringClosure<ReduceStringLocaleCompareIntlClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>: construct(&self, __f: Ptr<ReduceStringLocaleCompareIntlClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>) = Self::construct_from_reduce_string_locale_compare_intl_closure_2);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<CallOnceClosureVoid>: construct(&self, __f: Ptr<CallOnceClosureVoid>) = Self::construct_from_call_once_closure_2);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)> as NewCopy_8: new_copy(__f: Ptr<__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)>>) -> Self = Self::new_copy_148);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)> as NewCopy_8: new_copy(__f: Ptr<__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>>) -> Self = Self::new_copy_150);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> bool> as Destroy_3: destroy(&self) = Self::destroy);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> usize> as Destroy_3_2: destroy(&self) = Self::destroy_152);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> Handle<Object>> as Destroy_3_2: destroy(&self) = Self::destroy_163);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>> as Destroy_3_2: destroy(&self) = Self::destroy_172);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Destroy_3_2: destroy(&self) = Self::destroy_188);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> as Destroy_3_2: destroy(&self) = Self::destroy_195);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Destroy_3_2: destroy(&self) = Self::destroy_199);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Destroy_3_2: destroy(&self) = Self::destroy_202);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>> as Destroy_3_2: destroy(&self) = Self::destroy_206);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as Destroy_3_2: destroy(&self) = Self::destroy_214);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> *mut BasicBlock> as Destroy_3_2: destroy(&self) = Self::destroy_215);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)> as Destroy_9_2: destroy(&self) = Self::destroy_241);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)> as Destroy_9_2: destroy(&self) = Self::destroy_244);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)> as Destroy_9_2: destroy(&self) = Self::destroy_247);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> bool> as Call_2<bool>: call(&self) -> bool = Self::call_3);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> u64> as Call_2<MaybeLocal<Value>>: call(&self) -> MaybeLocal<Value> = Self::call_2);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)> as CallWithArgsCompiledWasmModule<CompiledWasmModule>: call(&self, __args: Ptr<CompiledWasmModule>) = Self::call_compiled_wasm_module);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)> as CallWithArgsCompiledWasmModule<ModuleCachingInterface>: call(&self, __args: Ptr<ModuleCachingInterface>) = Self::call_module_caching_interface);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage, Builtin, *mut Handle_2<Code>)> as CallWith2ArgsBuiltin<Builtin, Handle_2<Code>>: call(&self, __args: Builtin, __args_2: Ptr<Handle_2<Code>>) = Self::call_builtin);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_11_2<T> {
    pub __f: __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> T>,
}

rt::keeps!([T: Copy] function_11_2<T> = unsafe extern "C" fn(*const __policy_storage) -> T, __f.__buf, __func, __policy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_10_2<T> {
    pub __f: __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut T)>,
}

rt::keeps!([T: Copy] function_10_2<T> = unsafe extern "C" fn(*const __policy_storage, *mut T), __f.__buf, __func, __policy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_14_2 {
    pub __f: __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)>,
}

rt::keeps!(function_14_2 = unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view), __f.__buf, __func, __policy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_15_2 {
    pub __f: __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void>,
}

rt::keeps!(function_15_2 = unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void, __f.__buf, __func, __policy);

impl<T: Copy, U: Copy> function_2<T, U> {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn new() -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage, T) -> U>: New_2,
    {
        Self { __f: <__policy_func<unsafe fn(*const __policy_storage, T) -> U> as New_2>::new() }
    }

    /// function modifiers:
    #[inline]
    pub unsafe fn swap(&self, __f: Ptr<Self>) { self.__f.swap(__f.__f.p()); }

    /// function capacity:
    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.__f.to_bool() }

    /// function invocation:
    #[inline]
    pub unsafe fn call_2<V: Copy, W: Copy>(&self, __args: V) -> W
    where
        __policy_func<unsafe fn(*const __policy_storage, T) -> U>: CallWithArgsNode<V, W>,
    {
        <__policy_func<unsafe fn(*const __policy_storage, T) -> U> as CallWithArgsNode<V, W>>::call(&self.__f, __args)
    }
}

impl<T: Copy> function_3<T> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage) -> T>: New_3,
    {
        Self { __f: <__policy_func<unsafe fn(*const __policy_storage) -> T> as New_3>::new() }
    }

    #[inline]
    pub unsafe fn construct<_Fp: Copy>(&self, mut __f: _Fp)
    where
        __policy_func<unsafe fn(*const __policy_storage) -> T>: ConstructTestFastApiCallsStringClosure<_Fp>,
    {
        <__policy_func<unsafe fn(*const __policy_storage) -> T> as ConstructTestFastApiCallsStringClosure<_Fp>>::construct(&self.__f, __f.p());
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*const __policy_storage) -> T>: Destroy_3_2,
    {
        <__policy_func<unsafe fn(*const __policy_storage) -> T> as Destroy_3_2>::destroy(&self.__f);
    }

    #[inline]
    pub unsafe fn swap(&self, __f: Ptr<Self>) { self.__f.swap(__f.__f.p()); }

    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.__f.to_bool() }

    #[inline]
    pub unsafe fn call(&self) -> T { self.__f.call_3() }
}

impl<T: Copy, U: Copy> function_5<*const __policy_storage, T, U> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage, T, U)>: New_5_2,
    {
        Self { __f: <__policy_func<unsafe fn(*const __policy_storage, T, U)> as New_5_2>::new() }
    }
}

impl<T: Copy> function_10_2<T> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut T)>: New_7,
    {
        Self { __f: <__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut T)> as New_7>::new() }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self
    where
        __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut T)>: NewCopy_8,
    {
        Self {
            __f: <__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut T)> as NewCopy_8>::new_copy(
                other.__f.p(),
            ),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut T)>: Destroy_9_2,
    {
        <__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut T)> as Destroy_9_2>::destroy(&self.__f);
    }

    #[inline]
    pub unsafe fn call(&self, __args: Ptr<T>)
    where
        __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut T)>: CallWithArgsCompiledWasmModule<T>,
    {
        <__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut T)> as CallWithArgsCompiledWasmModule<
            T,
        >>::call(&self.__f, __args);
    }
}

impl function_14_2 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __f: __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)>::new_138() }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { __f: __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)>::new_copy_172(other.__f.p()) }
    }

    #[inline]
    pub unsafe fn assign(&self, __f: Ptr<Self>) -> Ptr<Self> {
        Ptr::to(&mut rt::scoped(Self::new_copy(__f)).0).swap(self.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.__f.destroy_303(); }

    #[inline]
    pub unsafe fn swap(&self, __f: Ptr<Self>) { self.__f.swap(__f.__f.p()); }

    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.__f.to_bool() }

    #[inline]
    pub unsafe fn call_3(&self, __args: Ptr<rt::c_void>, mut __args_2: string_view) {
        self.__f.call_with_2_args(__args, __args_2.p());
    }
}

impl function_15_2 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __f: __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void>::new_139() }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { __f: __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void>::new_copy_174(other.__f.p()) }
    }

    #[inline]
    pub unsafe fn assign(&self, __f: Ptr<Self>) -> Ptr<Self> {
        Ptr::to(&mut rt::scoped(Self::new_copy(__f)).0).swap(self.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.__f.destroy_305(); }

    #[inline]
    pub unsafe fn swap(&self, __f: Ptr<Self>) { self.__f.swap(__f.__f.p()); }

    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.__f.to_bool() }
}

impl function_5<*mut string, *const __policy_storage, *const i8> {
    #[inline]
    pub unsafe fn from_ptrrtcvoid(p1: Ptr<rt::c_void>) -> Self {
        Self { __f: __policy_func::<unsafe fn(*mut string, *const __policy_storage, *const i8)>::new_8() }
    }
}

impl function_10_2<CompiledWasmModule> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { __f: __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>::new_move_110(other.__f.p()) }
    }
}

impl<T: Copy, U: Copy> function<T, *const U> {
    #[inline]
    pub unsafe fn assign(&self, __f: Ptr<Self>) -> Ptr<Self>
    where
        Self: rt::Destroy,
        __policy_func<unsafe fn(T, *const U)>: NewCopy,
    {
        Ptr::to(&mut rt::scoped(Self::new_copy(__f)).0).swap(self.p());
        self.p()
    }
}

impl function_10_2<VariantWasmModuleObject> {
    #[inline]
    pub unsafe fn assign(&self, __f: Ptr<Self>) -> Ptr<Self> {
        Ptr::to(&mut rt::scoped(Self::new_copy(__f)).0).swap(self.p());
        self.p()
    }

    #[inline]
    pub unsafe fn swap(&self, __f: Ptr<Self>) { self.__f.swap(__f.__f.p()); }

    #[inline]
    pub unsafe fn call_2(&self, mut __args: VariantWasmModuleObject) { self.__f.call(__args.p()); }
}

impl function_40 {
    #[inline]
    pub unsafe fn assign(&self, __f: Ptr<Self>) -> Ptr<Self> {
        Ptr::to(&mut rt::scoped(Self::new_copy(__f)).0).swap(self.p());
        self.p()
    }

    #[inline]
    pub unsafe fn swap(&self, __f: Ptr<Self>) { self.__f.swap(__f.__f.p()); }
}

impl<T: Copy> function_11_2<T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> T>: Destroy_3,
    {
        <__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> T> as Destroy_3>::destroy(&self.__f);
    }

    #[inline]
    pub unsafe fn call<U: Copy>(&self) -> U
    where
        __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> T>: Call_2<U>,
    {
        <__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> T> as Call_2<U>>::call(&self.__f)
    }
}

impl function_10_2<ModuleCachingInterface> {
    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.__f.to_bool() }
}

impl<T: Copy, U: Copy> function_5<*const __policy_storage, T, *mut U> {
    #[inline]
    pub unsafe fn call_3<V: Copy>(&self, __args: V, mut __args_2: U)
    where
        __policy_func<unsafe fn(*const __policy_storage, T, *mut U)>: CallWith2ArgsBuiltin<V, U>,
    {
        <__policy_func<unsafe fn(*const __policy_storage, T, *mut U)> as CallWith2ArgsBuiltin<V, U>>::call(
            &self.__f,
            __args,
            __args_2.p(),
        );
    }
}

impl<T: Copy> rt::Destroy for function_11_2<T>
where
    __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> T>: Destroy_3,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut function_11_2<T>) { function_11_2::<T>::destroy(&*this) }
}

impl<T: Copy> rt::Destroy for function_3<T>
where
    __policy_func<unsafe fn(*const __policy_storage) -> T>: Destroy_3_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut function_3<T>) { function_3::<T>::destroy(&*this) }
}

impl rt::Destroy for function_14_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut function_14_2) { function_14_2::destroy(&*this) }
}

impl rt::Destroy for function_15_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut function_15_2) { function_15_2::destroy(&*this) }
}

pub trait New_5_2: Sized {
    unsafe fn new() -> Self;
}

pub trait New_7: Sized {
    unsafe fn new() -> Self;
}

impl<T: Copy, U: Copy> gmock_actions::New for function_5<*const __policy_storage, T, U>
where
    __policy_func<unsafe fn(*const __policy_storage, T, U)>: New_5_2,
{
    #[inline(always)]
    unsafe fn new() -> Self { function_5::<*const __policy_storage, T, U>::new() }
}

pub trait NewCopy_8: Sized {
    unsafe fn new_copy(__f: Ptr<Self>) -> Self;
}

pub trait ConstructTestFastApiCallsStringClosure<_Fp>: Sized {
    unsafe fn construct(&self, __f: Ptr<_Fp>);
}

pub trait Destroy_3_2: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_9_2: Sized {
    unsafe fn destroy(&self);
}

pub trait Call_2<T>: Sized {
    unsafe fn call(&self) -> T;
}

pub trait CallWithArgsCompiledWasmModule<T>: Sized {
    unsafe fn call(&self, __args: Ptr<T>);
}

pub trait CallWith2ArgsBuiltin<T, U>: Sized {
    unsafe fn call(&self, __args: T, __args_2: Ptr<U>);
}

impl __identity {
    #[inline]
    pub unsafe fn call_fn(
        self,
        __t: Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>>,
    ) -> Ptr<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate)>> {
        __t
    }
}
