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
use crate::src::base::once::CallOnceClosureVoid;
#[cfg(feature = "v8")]
use crate::include::v8_fast_api_calls::CFunctionInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::graph_assembler::GraphAssemblerLabel0;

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

impl<T: Copy, U: Copy, V: Copy> __policy_func<unsafe fn(*const __policy_storage, T, U) -> V> {
    #[inline]
    pub unsafe fn __call_func_with_2_args<_Fun: Copy, W: Copy, X: Copy, Y: Copy>(
        __buf: *const __policy_storage,
        __args: W,
        __args_2: X,
    ) -> Y
    where
        _Fun: CallWithContext<W, X, Y>,
    {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut _Fun;
        __invoke_r_3(func, __args, __args_2)
    }
}

impl __policy_func<unsafe fn(*const __policy_storage)> {
    #[inline]
    pub unsafe fn __call_func_call_once_closure_2(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CallOnceClosureVoid;
        __invoke_r_void(func);
    }

    #[inline]
    pub unsafe fn construct_from_call_once_closure_2(this: *mut Self, __f: *mut CallOnceClosureVoid) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CallOnceClosureVoid>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_call_once_closure_2);
        (*this).__policy = __policy::__create::<CallOnceClosureVoid>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CallOnceClosureVoid, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<CallOnceClosureVoid>()) as *mut CallOnceClosureVoid, *__f)
                    as *mut rt::c_void;
        }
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
        swap_mut_7(&raw mut (*this).__func, &raw mut (*__f).__func);
        swap_mut(&raw mut (*this).__policy, &raw mut (*__f).__policy);
        swap_mut(&raw mut (*this).__buf, &raw mut (*__f).__buf);
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !(*(*this).__policy).__is_null }
}

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)> as New: new() -> Self = Self::new_125);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)> as New: new() -> Self = Self::new_128);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)> as New_4: new() -> Self = Self::new_137);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void> as New_5: new() -> Self = Self::new_138);

rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<CallOnceClosureVoid>: construct(this: *mut Self, __f: *mut CallOnceClosureVoid) = Self::construct_from_call_once_closure_2);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)> as NewCopy: new_copy(__f: *const Self) -> Self = Self::new_copy_148);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)> as NewCopy: new_copy(__f: *const Self) -> Self = Self::new_copy_150);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)> as NewCopy_4: new_copy(__f: *const Self) -> Self = Self::new_copy_172);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void> as NewCopy_5: new_copy(__f: *const Self) -> Self = Self::new_copy_174);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)> as NewMove: new_move(__f: *mut Self) -> Self = Self::new_move_110);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> bool> as Destroy_2: destroy(this: *mut Self) = Self::destroy);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)> as Destroy: destroy(this: *mut Self) = Self::destroy_238);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)> as Destroy: destroy(this: *mut Self) = Self::destroy_241);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)> as Destroy: destroy(this: *mut Self) = Self::destroy_244);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)> as Destroy_4: destroy(this: *mut Self) = Self::destroy_300);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void> as Destroy_5: destroy(this: *mut Self) = Self::destroy_302);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> bool> as Call_2<bool>: call(this: *const Self) -> bool = Self::call_3);

impl<T: Copy> Call_2<T> for __policy_func<unsafe fn(*const __policy_storage) -> T> {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> T { __policy_func::<unsafe fn(*const __policy_storage) -> T>::call_3(this) }
}

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> usize> as Call_2<MaybeLocal<Value>>: call(this: *const Self) -> MaybeLocal<Value> = Self::call_2);

impl<T: Copy> CallWithArgs_2<T> for __policy_func<unsafe fn(*const __policy_storage, T)> {
    #[inline(always)]
    unsafe fn call(this: *const Self, __args: T) {
        __policy_func::<unsafe fn(*const __policy_storage, T)>::call_4(this, __args)
    }
}

impl<T: Copy, U: Copy> CallWith2Args<T, U> for __policy_func<unsafe fn(*const __policy_storage, T, U)> {
    #[inline(always)]
    unsafe fn call(this: *const Self, __args: T, __args_2: U) {
        __policy_func::<unsafe fn(*const __policy_storage, T, U)>::call(this, __args, __args_2)
    }
}

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)> as CallWithArgs_2<*mut VariantWasmModuleObject>: call(this: *const Self, __args: *mut VariantWasmModuleObject) = Self::call_4);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)> as CallWithArgs_2<*mut CompiledWasmModule>: call(this: *const Self, __args: *mut CompiledWasmModule) = Self::call_compiled_wasm_module);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)> as CallWithArgs_2<*mut ModuleCachingInterface>: call(this: *const Self, __args: *mut ModuleCachingInterface) = Self::call_module_caching_interface);

rt::forward!(__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)> as CallWith2Args<*mut rt::c_void, *mut string_view>: call(this: *const Self, __args: *mut rt::c_void, __args_2: *mut string_view) = Self::call);

impl<T: Copy> Swap_2 for __policy_func_2_2<T> {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, __f: *mut Self) { __policy_func_2_2::<T>::swap(this, __f) }
}

impl<T: Copy> Swap_2 for __policy_func<T> {
    #[inline(always)]
    unsafe fn swap(this: *mut Self, __f: *mut Self) { __policy_func::<T>::swap(this, __f) }
}

impl<T: Copy> ToBool_2 for __policy_func_2_2<T> {
    #[inline(always)]
    unsafe fn to_bool(this: *const Self) -> bool { __policy_func_2_2::<T>::to_bool(this) }
}

impl<T: Copy> ToBool_2 for __policy_func<T> {
    #[inline(always)]
    unsafe fn to_bool(this: *const Self) -> bool { __policy_func::<T>::to_bool(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_2<T> {
    pub __f: T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_4<T> {
    pub __f: T,
}

pub type function_13_2 = function_4<__policy_func<unsafe fn(*const __policy_storage, f64, f64) -> f64>>;

pub type function_14_2 = function_4<__policy_func<unsafe fn(*const __policy_storage, f32, f32) -> f32>>;

pub type function_15 = function_4<__policy_func<unsafe fn(*const __policy_storage, i32, i32) -> i32>>;

pub type function_16 = function_4<__policy_func<unsafe fn(*const __policy_storage, i16, i16) -> i16>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_5<T> {
    pub __f: T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function<T> {
    pub __f: T,
}

pub type function_19 = function_4<__policy_func<unsafe fn(*const __policy_storage, u32, u32) -> u32>>;

pub type function_20 = function_4<__policy_func<unsafe fn(*const __policy_storage, u16, u16) -> u16>>;

pub type function_24 =
    function_4<__policy_func<unsafe fn(*const __policy_storage, *const CFunctionInfo, *mut Node) -> *mut Node>>;

pub type function_25 =
    function_4<__policy_func<unsafe fn(*const __policy_storage, i32, *mut GraphAssemblerLabel0) -> *mut Node>>;

pub type function_30 = function_5<__policy_func<unsafe fn(*const __policy_storage, Builtin, *mut Handle<Code>)>>;

pub type function_35 =
    function_4<__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void>>;

impl<T: Copy> function_2<T> {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New_3,
    {
        Self { __f: <T as New_3>::new() }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self
    where
        T: NewCopy_2,
    {
        Self { __f: <T as NewCopy_2>::new_copy(&raw const (*other).__f) }
    }

    #[inline]
    pub unsafe fn construct<_Fp: Copy>(this: *mut Self, mut __f: _Fp)
    where
        T: Construct<_Fp>,
    {
        <T as Construct<_Fp>>::construct(&raw mut (*this).__f, &raw mut __f);
    }

    #[inline]
    pub unsafe fn construct_2<_Fp: Copy, U: Copy>(this: *mut Self, __f: U)
    where
        T: ConstructFn_3<U, _Fp>,
    {
        <T as ConstructFn_3<U, _Fp>>::construct(&raw mut (*this).__f, __f);
    }

    #[inline]
    pub unsafe fn assign_move_<_Fp: Copy>(this: *mut Self, __f: *mut _Fp) -> *mut Self
    where
        Self: rt::Destroy,
        T: Construct<_Fp> + Swap_2,
    {
        {
            rt::temp!(t, Self);
            Self::construct::<_Fp>(t.p(), *__f);
            Self::swap(t.live(), this);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy_2,
    {
        <T as Destroy_2>::destroy(&raw mut (*this).__f);
    }

    /// function modifiers:
    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self)
    where
        T: Swap_2,
    {
        <T as Swap_2>::swap(&raw mut (*this).__f, &raw mut (*__f).__f);
    }

    /// function capacity:
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool
    where
        T: ToBool_2,
    {
        <T as ToBool_2>::to_bool(&raw const (*this).__f)
    }

    /// function invocation:
    #[inline]
    pub unsafe fn call<U: Copy>(this: *const Self) -> U
    where
        T: Call_2<U>,
    {
        <T as Call_2<U>>::call(&raw const (*this).__f)
    }
}

impl<T: Copy> function<T> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New,
    {
        Self { __f: <T as New>::new() }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self
    where
        T: NewCopy,
    {
        Self { __f: <T as NewCopy>::new_copy(&raw const (*other).__f) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self
    where
        T: NewMove,
    {
        Self { __f: <T as NewMove>::new_move(&raw mut (*other).__f) }
    }

    #[inline]
    pub unsafe fn construct<_Fp: Copy>(this: *mut Self, mut __f: _Fp)
    where
        T: ConstructGenJitOptimizeClosure<_Fp>,
    {
        <T as ConstructGenJitOptimizeClosure<_Fp>>::construct(&raw mut (*this).__f, &raw mut __f);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __f: *const Self) -> *mut Self
    where
        Self: rt::Destroy,
        T: Swap_2 + NewCopy,
    {
        Self::swap(&mut rt::scoped(Self::new_copy(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy,
    {
        <T as Destroy>::destroy(&raw mut (*this).__f);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self)
    where
        T: Swap_2,
    {
        <T as Swap_2>::swap(&raw mut (*this).__f, &raw mut (*__f).__f);
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool
    where
        T: ToBool_2,
    {
        <T as ToBool_2>::to_bool(&raw const (*this).__f)
    }

    #[inline]
    pub unsafe fn call_2<U: Copy>(this: *const Self, __args: U)
    where
        T: CallWithArgs_2<U>,
    {
        <T as CallWithArgs_2<U>>::call(&raw const (*this).__f, __args);
    }

    #[inline]
    pub unsafe fn call_3<U: Copy>(this: *const Self, mut __args: U)
    where
        T: CallWithArgs_2<*mut U>,
    {
        <T as CallWithArgs_2<*mut U>>::call(&raw const (*this).__f, &raw mut __args);
    }
}

impl<T: Copy> function_4<T> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New_5,
    {
        Self { __f: <T as New_5>::new() }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self
    where
        T: NewCopy_5,
    {
        Self { __f: <T as NewCopy_5>::new_copy(&raw const (*other).__f) }
    }

    #[inline]
    pub unsafe fn construct<_Fp: Copy>(this: *mut Self, mut __f: _Fp)
    where
        T: ConstructAddClosure<_Fp>,
    {
        <T as ConstructAddClosure<_Fp>>::construct(&raw mut (*this).__f, &raw mut __f);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __f: *const Self) -> *mut Self
    where
        Self: rt::Destroy,
        T: Swap_2 + NewCopy_5,
    {
        Self::swap(&mut rt::scoped(Self::new_copy(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy_5,
    {
        <T as Destroy_5>::destroy(&raw mut (*this).__f);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self)
    where
        T: Swap_2,
    {
        <T as Swap_2>::swap(&raw mut (*this).__f, &raw mut (*__f).__f);
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool
    where
        T: ToBool_2,
    {
        <T as ToBool_2>::to_bool(&raw const (*this).__f)
    }
}

impl<T: Copy> function_5<T> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New_4,
    {
        Self { __f: <T as New_4>::new() }
    }

    #[inline]
    pub unsafe fn from_mutrtcvoid(p1: *mut rt::c_void) -> Self
    where
        T: New_4,
    {
        Self { __f: <T as New_4>::new() }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self
    where
        T: NewCopy_4,
    {
        Self { __f: <T as NewCopy_4>::new_copy(&raw const (*other).__f) }
    }

    #[inline]
    pub unsafe fn construct<_Fp: Copy>(this: *mut Self, mut __f: _Fp)
    where
        T: ConstructAvailableCollationsClosure<_Fp>,
    {
        <T as ConstructAvailableCollationsClosure<_Fp>>::construct(&raw mut (*this).__f, &raw mut __f);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __f: *const Self) -> *mut Self
    where
        Self: rt::Destroy,
        T: Swap_2 + NewCopy_4,
    {
        Self::swap(&mut rt::scoped(Self::new_copy(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy_4,
    {
        <T as Destroy_4>::destroy(&raw mut (*this).__f);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self)
    where
        T: Swap_2,
    {
        <T as Swap_2>::swap(&raw mut (*this).__f, &raw mut (*__f).__f);
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool
    where
        T: ToBool_2,
    {
        <T as ToBool_2>::to_bool(&raw const (*this).__f)
    }

    #[inline]
    pub unsafe fn call_4<U: Copy, V: Copy>(this: *const Self, __args: U, mut __args_2: V)
    where
        T: CallWith2Args<U, *mut V>,
    {
        <T as CallWith2Args<U, *mut V>>::call(&raw const (*this).__f, __args, &raw mut __args_2);
    }
}

impl<T: Copy> function_2<__policy_func<unsafe fn(*const __policy_storage) -> T>> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage) -> T>: NewMove_3,
    {
        Self {
            __f: <__policy_func<unsafe fn(*const __policy_storage) -> T> as NewMove_3>::new_move(&raw mut (*other).__f),
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __f: *const Self) -> *mut Self
    where
        Self: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage) -> T>: NewCopy_2,
    {
        Self::swap(&mut rt::scoped(Self::new_copy(__f)).0, this);
        this
    }
}

impl<T: Copy, U: Copy> function_5<__policy_func<unsafe fn(*const __policy_storage, *mut T, *mut U)>> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage, *mut T, *mut U)>: NewMove_5,
    {
        Self {
            __f: <__policy_func<unsafe fn(*const __policy_storage, *mut T, *mut U)> as NewMove_5>::new_move(
                &raw mut (*other).__f,
            ),
        }
    }

    #[inline]
    pub unsafe fn call_5(this: *const Self, mut __args: T, mut __args_2: U) {
        __policy_func::call(&raw const (*this).__f, &raw mut __args, &raw mut __args_2);
    }
}

impl<T: Copy, U: Copy, V: Copy> function_4<__policy_func<unsafe fn(*const __policy_storage, T, U) -> V>> {
    #[inline]
    pub unsafe fn construct_2<_Fp: Copy>(this: *mut Self, __f: _Fp)
    where
        __policy_func<unsafe fn(*const __policy_storage, T, U) -> V>: ConstructFn<_Fp>,
    {
        <__policy_func<unsafe fn(*const __policy_storage, T, U) -> V> as ConstructFn<_Fp>>::construct(
            &raw mut (*this).__f,
            __f,
        );
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self, __args: T, __args_2: U) -> V {
        __policy_func::<unsafe fn(*const __policy_storage, T, U) -> V>::call_6(&raw const (*this).__f, __args, __args_2)
    }
}

impl<T: Copy, U: Copy> function<__policy_func<unsafe fn(T, U)>> {
    #[inline]
    pub unsafe fn construct_2<_Fp: Copy, V: Copy>(this: *mut Self, __f: V)
    where
        __policy_func<unsafe fn(T, U)>: ConstructGenerateArrayLengthClosure<V, _Fp>,
    {
        <__policy_func<unsafe fn(T, U)> as ConstructGenerateArrayLengthClosure<V, _Fp>>::construct(
            &raw mut (*this).__f,
            __f,
        );
    }

    #[inline]
    pub unsafe fn assign_move_<_Fp: Copy>(this: *mut Self, __f: *mut _Fp) -> *mut Self
    where
        Self: rt::Destroy,
        __policy_func<unsafe fn(T, U)>: ConstructGenJitOptimizeClosure<_Fp>,
    {
        {
            rt::temp!(t, Self);
            Self::construct::<_Fp>(t.p(), *__f);
            Self::swap(t.live(), this);
        }
        this
    }
}

impl<T: Copy> function<__policy_func<unsafe fn(*const __policy_storage, *const T)>> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __f: *mut Self) -> *mut Self
    where
        __policy_func<unsafe fn(*const __policy_storage, *const T)>: Assign,
    {
        __maybe_derive_from_unary_function::assign_move(
            this as *mut __maybe_derive_from_unary_function,
            __maybe_derive_from_unary_function { _empty: 0 },
        );
        __policy_func::<unsafe fn(*const __policy_storage, *const T)>::assign_move(
            &raw mut (*this).__f,
            &raw mut (*__f).__f,
        );
        this
    }
}

impl<T: Copy, U: Copy> function<__policy_func<unsafe fn(T, *const U)>> {
    #[inline]
    pub unsafe fn assign_mutrtcvoid(this: *mut Self, p1: *mut rt::c_void) -> *mut Self
    where
        __policy_func<unsafe fn(T, *const U)>: Assign,
    {
        <__policy_func<unsafe fn(T, *const U)> as Assign>::assign(&raw mut (*this).__f, ptr::null_mut());
        this
    }
}

impl<T: Copy> function<__policy_func<unsafe fn(*mut T, *const __policy_storage)>> {
    #[inline]
    pub unsafe fn call(ret: *mut T, this: *const Self) { __policy_func::call_2(ret, &raw const (*this).__f); }
}

impl<T: Copy, U: Copy, V: Copy>
    function_5<
        __policy_func<unsafe fn(*mut result<T, TemporalError>, *const __policy_storage, *mut basic_string_view<U, V>)>,
    >
{
    #[inline]
    pub unsafe fn call(ret: *mut result<T, TemporalError>, this: *const Self, mut __args: basic_string_view<U, V>) {
        __policy_func::call_move(ret, &raw const (*this).__f, &raw mut __args);
    }
}

impl<T: Copy, U: Copy, V: Copy> function_4<__policy_func<unsafe fn(*const __policy_storage, *mut T, *mut U) -> V>> {
    #[inline]
    pub unsafe fn call_3(this: *const Self, __args: *mut T, mut __args_2: U) -> V {
        __policy_func::call_6(&raw const (*this).__f, __args, &raw mut __args_2)
    }
}

impl<T: Copy, U: Copy> function_4<__policy_func<unsafe fn(*const __policy_storage, *mut T, *mut U) -> U>> {
    #[inline]
    pub unsafe fn call(this: *const Self, mut __args: T, mut __args_2: U) -> U {
        __policy_func::call_6(&raw const (*this).__f, &raw mut __args, &raw mut __args_2)
    }
}

impl<T: Copy, U: Copy> function_5<__policy_func<unsafe fn(*const __policy_storage, T, U)>> {
    #[inline]
    pub unsafe fn call_2(this: *const Self, __args: T, __args_2: U) {
        __policy_func::call(&raw const (*this).__f, __args, __args_2);
    }
}

impl<T: Copy, U: Copy> function_5<__policy_func<unsafe fn(*const __policy_storage, *mut T, U)>> {
    #[inline]
    pub unsafe fn call_3(this: *const Self, mut __args: T, __args_2: U) {
        __policy_func::call(&raw const (*this).__f, &raw mut __args, __args_2);
    }
}

impl<T: Copy> rt::Destroy for function_2<T>
where
    T: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut function_2<T>) { function_2::<T>::destroy(this) }
}

impl<T: Copy> rt::Destroy for function_4<T>
where
    T: Destroy_5,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut function_4<T>) { function_4::<T>::destroy(this) }
}

impl<T: Copy> rt::Destroy for function_5<T>
where
    T: Destroy_4,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut function_5<T>) { function_5::<T>::destroy(this) }
}

impl<T: Copy> gmock_actions::New for function_2<T>
where
    T: New_3,
{
    #[inline(always)]
    unsafe fn new() -> Self { function_2::<T>::new() }
}

impl<T: Copy> gmock_actions::New for function<T>
where
    T: New,
{
    #[inline(always)]
    unsafe fn new() -> Self { function::<T>::new() }
}

impl<T: Copy> gmock_actions::New for function_4<T>
where
    T: New_5,
{
    #[inline(always)]
    unsafe fn new() -> Self { function_4::<T>::new() }
}

impl<T: Copy> gmock_actions::New for function_5<T>
where
    T: New_4,
{
    #[inline(always)]
    unsafe fn new() -> Self { function_5::<T>::new() }
}

impl<T: Copy> NewWithZone<*const function_2<T>, (), false, (), (), false> for function_2<T>
where
    T: NewCopy_2,
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { function_2::<T>::new_copy(other) }
}

impl<T: Copy> NewWithZone<*const function_4<T>, (), false, (), (), false> for function_4<T>
where
    T: NewCopy_5,
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { function_4::<T>::new_copy(other) }
}

impl<T: Copy> NewWithZone<*const function<T>, (), false, (), (), false> for function<T>
where
    T: NewCopy,
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { function::<T>::new_copy(other) }
}

impl<T: Copy> NewWithZone<*const function_5<T>, (), false, (), (), false> for function_5<T>
where
    T: NewCopy_4,
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { function_5::<T>::new_copy(other) }
}

impl<T: Copy> NewWithZone<*mut function<T>, (), false, (), (), false> for function<T>
where
    T: NewMove,
{
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { function::<T>::new_move(other) }
}

impl<T: Copy>
    NewWithZone<*mut function_2<__policy_func<unsafe fn(*const __policy_storage) -> T>>, (), false, (), (), false>
    for function_2<__policy_func<unsafe fn(*const __policy_storage) -> T>>
where
    __policy_func<unsafe fn(*const __policy_storage) -> T>: NewMove_3,
{
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self {
        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> T>>::new_move(other)
    }
}

impl<_Fp: Copy, T: Copy> ConstructWithGenJitOptimizeClosure<_Fp> for function<T>
where
    T: ConstructGenJitOptimizeClosure<_Fp>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __f: _Fp) { function::<T>::construct::<_Fp>(this, __f) }
}

impl<T: Copy> AssignFn for function_2<__policy_func<unsafe fn(*const __policy_storage) -> T>>
where
    Self: rt::Destroy,
    __policy_func<unsafe fn(*const __policy_storage) -> T>: NewCopy_2,
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __f: *const Self) -> *mut Self {
        function_2::<__policy_func<unsafe fn(*const __policy_storage) -> T>>::assign(this, __f)
    }
}

impl<T: Copy> AssignFn for function_4<T>
where
    Self: rt::Destroy,
    T: Swap_2 + NewCopy_5,
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, __f: *const Self) -> *mut Self { function_4::<T>::assign(this, __f) }
}

impl<T: Copy> Dtor<(), (), (), 0, 0, 0> for function_2<T>
where
    T: Destroy_2,
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { function_2::<T>::destroy(this) }
}

impl<T: Copy> Dtor<(), (), (), 0, 0, 0> for function_4<T>
where
    T: Destroy_5,
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { function_4::<T>::destroy(this) }
}

impl<T: Copy> Dtor<(), (), (), 0, 0, 0> for function_5<T>
where
    T: Destroy_4,
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { function_5::<T>::destroy(this) }
}

impl<T: Copy> Dtor<(), (), (), 0, 0, 0> for function<T>
where
    T: Destroy,
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { function::<T>::destroy(this) }
}

pub trait Swap_2: Sized {
    unsafe fn swap(this: *mut Self, __f: *mut Self);
}

impl<T: Copy> Swap for function_2<T>
where
    T: Swap_2,
{
    #[inline(always)]
    unsafe fn swap(this: *mut Self, __f: *mut Self) { function_2::<T>::swap(this, __f) }
}

pub trait ToBool_2: Sized {
    unsafe fn to_bool(this: *const Self) -> bool;
}

impl<T: Copy> ToBool for function_2<T>
where
    T: ToBool_2,
{
    #[inline(always)]
    unsafe fn to_bool(this: *const Self) -> bool { function_2::<T>::to_bool(this) }
}

impl<T: Copy> ToBool for function_5<T>
where
    T: ToBool_2,
{
    #[inline(always)]
    unsafe fn to_bool(this: *const Self) -> bool { function_5::<T>::to_bool(this) }
}

impl<T: Copy> ToBool for function<T>
where
    T: ToBool_2,
{
    #[inline(always)]
    unsafe fn to_bool(this: *const Self) -> bool { function::<T>::to_bool(this) }
}

impl<T: Copy> ToBool for function_4<T>
where
    T: ToBool_2,
{
    #[inline(always)]
    unsafe fn to_bool(this: *const Self) -> bool { function_4::<T>::to_bool(this) }
}

pub trait Call_2<T>: Sized {
    unsafe fn call(this: *const Self) -> T;
}

pub trait CallWithArgs_2<T>: Sized {
    unsafe fn call(this: *const Self, __args: T);
}

pub trait CallWith2Args<T, U>: Sized {
    unsafe fn call(this: *const Self, __args: T, __args_2: U);
}

impl<U: Copy, T: Copy> type_traits::Call<U, 0> for function_2<T>
where
    T: Call_2<U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> U { function_2::<T>::call::<U>(this) }
}

impl<T: Copy> Call_3<T> for function<__policy_func<unsafe fn(*mut T, *const __policy_storage)>> {
    #[inline(always)]
    unsafe fn call(ret: *mut T, this: *const Self) {
        function::<__policy_func<unsafe fn(*mut T, *const __policy_storage)>>::call(ret, this)
    }
}

impl<U: Copy, T: Copy> type_traits::CallWithArgs<U, ()> for function<T>
where
    T: CallWithArgs_2<U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, __args: U) { function::<T>::call_2::<U>(this, __args) }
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
    __invoke_with_arg_2(__f);
}

#[inline]
pub unsafe fn invoke_fn<T: Copy>(
    ret: *mut T,
    __f: *mut function<__policy_func<unsafe fn(*mut T, *const __policy_storage)>>,
) {
    __invoke_with_arg_5(ret, __f);
}
