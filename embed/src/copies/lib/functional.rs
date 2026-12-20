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
// From third_party/libc++/src/include/__functional/function.h, third_party/libc++/src/include/__functional/hash.h, third_party/libc++/src/include/__functional/invoke.h, third_party/libc++/src/include/__functional/operations.h, third_party/libc++/src/include/__functional/ranges_operations.h, third_party/libc++/src/include/__functional/reference_wrapper.h
// What libv8.so has in another form than src/copies/lib/functional.rs, or alone.

use super::*;
use crate::lib::functional::{__policy_func_2_2, function_35};

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)> {
    #[inline]
    pub unsafe fn __empty_func_wasm_module_object(p1: *const __policy_storage, p2: *mut VariantWasmModuleObject) {
        __throw_bad_function_call_2()
    }

    pub unsafe extern "C" fn __empty_func_c_wasm_module_object(
        p0: *const __policy_storage,
        p1: *mut VariantWasmModuleObject,
    ) {
        Self::__empty_func_wasm_module_object(p0, p1)
    }

    #[inline]
    pub unsafe fn new_125() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_c_wasm_module_object),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_148(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_238(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)> {
    #[inline]
    pub unsafe fn __empty_func_module_caching_interface(p1: *const __policy_storage, p2: *mut ModuleCachingInterface) {
        __throw_bad_function_call_2()
    }

    pub unsafe extern "C" fn __empty_func_c_module_caching_interface(
        p0: *const __policy_storage,
        p1: *mut ModuleCachingInterface,
    ) {
        Self::__empty_func_module_caching_interface(p0, p1)
    }

    #[inline]
    pub unsafe fn new_128() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_c_module_caching_interface),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_244(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)> {
    #[inline]
    pub unsafe fn __empty_func_void(p1: *const __policy_storage, p2: *mut rt::c_void, p3: *mut string_view) {
        __throw_bad_function_call_2()
    }

    pub unsafe extern "C" fn __empty_func_c_void(
        p0: *const __policy_storage,
        p1: *mut rt::c_void,
        p2: *mut string_view,
    ) {
        Self::__empty_func_void(p0, p1, p2)
    }

    #[inline]
    pub unsafe fn new_137() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_c_void),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_172(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_300(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void> {
    #[inline]
    pub unsafe fn __empty_func_str_crash_key_size(
        p1: *const __policy_storage,
        p2: *const i8,
        p3: CrashKeySize,
    ) -> *mut rt::c_void {
        __throw_bad_function_call_2()
    }

    pub unsafe extern "C" fn __empty_func_c_str(
        p0: *const __policy_storage,
        p1: *const i8,
        p2: i32,
    ) -> *mut rt::c_void {
        Self::__empty_func_str_crash_key_size(p0, p1, CrashKeySize::from_raw(p2))
    }

    #[inline]
    pub unsafe fn new_138() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_c_str),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_174(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_302(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn call_str_crash_key_size(
        this: *const Self,
        __args: *const i8,
        __args_2: CrashKeySize,
    ) -> *mut rt::c_void {
        rt::known((*this).__func)(&raw const (*this).__buf, __args, __args_2 as i32)
    }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)> {
    #[inline]
    pub unsafe fn new_copy_150(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_110(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_241(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> bool> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl function_5<__policy_func<unsafe fn(*mut string, *const __policy_storage, *const i8)>> {
    #[inline]
    pub unsafe fn call_str(ret: *mut string, this: *const Self, __args: *const i8) {
        __policy_func::call_move(ret, &raw const (*this).__f, __args);
    }
}

impl function_5<__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)>> {
    #[inline]
    pub unsafe fn call_label(this: *const Self, __args: *mut Label, __args_2: LabelDistance) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut Label, u32)>::call_label(
            &raw const (*this).__f,
            __args,
            __args_2,
        );
    }
}

impl function_35 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const i8, __args_2: CrashKeySize) -> *mut rt::c_void {
        __policy_func_2_2::<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void>::call_str_crash_key_size(&raw const (*this).__f, __args, __args_2)
    }
}

impl rt::Destroy
    for functional::function<__policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut functional::function<
            __policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)>,
        >,
    ) {
        functional::function::destroy(this)
    }
}

impl rt::Destroy for functional::function<__policy_func<unsafe fn(*const __policy_storage, f64)>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<__policy_func<unsafe fn(*const __policy_storage, f64)>>) {
        functional::function::destroy(this)
    }
}

impl rt::Destroy
    for functional::function<
        __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut functional::function<
            __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)>,
        >,
    ) {
        functional::function::destroy(this)
    }
}

impl rt::Destroy
    for functional::function<__policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut functional::function<
            __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)>,
        >,
    ) {
        functional::function::destroy(this)
    }
}

impl rt::Destroy
    for functional::function<
        __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut functional::function<
            __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)>,
        >,
    ) {
        functional::function::destroy(this)
    }
}

impl rt::Destroy for functional::function<__policy_func<unsafe fn(*const __policy_storage, *mut Handle<DebugInfo>)>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut functional::function<__policy_func<unsafe fn(*const __policy_storage, *mut Handle<DebugInfo>)>>,
    ) {
        functional::function::destroy(this)
    }
}

impl rt::Destroy
    for functional::function<__policy_func<unsafe fn(*const __policy_storage, *mut Handle<NativeContext>)>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut functional::function<__policy_func<unsafe fn(*const __policy_storage, *mut Handle<NativeContext>)>>,
    ) {
        functional::function::destroy(this)
    }
}

impl rt::Destroy for functional::function<__policy_func<unsafe fn(*const __policy_storage, *mut PromiseHandler)>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut functional::function<__policy_func<unsafe fn(*const __policy_storage, *mut PromiseHandler)>>,
    ) {
        functional::function::destroy(this)
    }
}

impl rt::Destroy for functional::function<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>)>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut functional::function<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>)>>,
    ) {
        functional::function::destroy(this)
    }
}

impl rt::Destroy for functional::function<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut functional::function<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)>>,
    ) {
        functional::function::destroy(this)
    }
}

impl rt::Destroy for functional::function<__policy_func<unsafe fn(*const __policy_storage, *mut Tagged<Map>)>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut functional::function<__policy_func<unsafe fn(*const __policy_storage, *mut Tagged<Map>)>>,
    ) {
        functional::function::destroy(this)
    }
}

impl rt::Destroy for functional::function<__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut functional::function<__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)>>,
    ) {
        functional::function::destroy(this)
    }
}

impl rt::Destroy for functional::function<__policy_func<unsafe fn(*const __policy_storage, *mut LiveRange)>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut functional::function<__policy_func<unsafe fn(*const __policy_storage, *mut LiveRange)>>,
    ) {
        functional::function::destroy(this)
    }
}

impl rt::Destroy for functional::function<__policy_func<unsafe fn(*const __policy_storage, *mut InspectedContext)>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut functional::function<__policy_func<unsafe fn(*const __policy_storage, *mut InspectedContext)>>,
    ) {
        functional::function::destroy(this)
    }
}

impl rt::Destroy
    for functional::function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut functional::function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>,
    ) {
        functional::function::destroy(this)
    }
}
