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
// From third_party/libc++/src/include/__functional/function.h, third_party/libc++/src/include/__functional/hash.h, third_party/libc++/src/include/__functional/operations.h, third_party/libc++/src/include/__functional/ranges_operations.h, third_party/libc++/src/include/__functional/reference_wrapper.h
// What libv8.so has in another form than src/copies/lib/functional.rs, or alone.

use super::*;
use crate::lib::functional::{Destroy_9_2, __policy_func_2_2, function_10_2, function_15_2};

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut VariantWasmModuleObject)> {
    pub unsafe extern "C" fn __empty_func_c_wasm_module_object(
        p0: *const __policy_storage,
        p1: *mut VariantWasmModuleObject,
    ) {
        Self::__empty_func_4(Ptr::new(p0), Ptr::new(p1))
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
    pub unsafe fn new_copy_148(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_241(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut ModuleCachingInterface)> {
    pub unsafe extern "C" fn __empty_func_c_module_caching_interface(
        p0: *const __policy_storage,
        p1: *mut ModuleCachingInterface,
    ) {
        Self::__empty_func_4(Ptr::new(p0), Ptr::new(p1))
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
    pub unsafe fn destroy_247(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut rt::c_void, *mut string_view)> {
    pub unsafe extern "C" fn __empty_func_c_void(
        p0: *const __policy_storage,
        p1: *mut rt::c_void,
        p2: *mut string_view,
    ) {
        Self::__empty_func_5(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn new_138() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_c_void),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_172(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_303(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void> {
    pub unsafe extern "C" fn __empty_func_c_str(
        p0: *const __policy_storage,
        p1: *const i8,
        p2: i32,
    ) -> *mut rt::c_void {
        Self::__empty_func_6(Ptr::new(p0), Ptr::new(p1), CrashKeySize::from_raw(p2)).raw()
    }

    #[inline]
    pub unsafe fn new_139() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_c_str),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_174(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_305(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_str_crash_key_size(&self, __args: Ptr<i8>, __args_2: CrashKeySize) -> Ptr<rt::c_void> {
        Ptr::new(rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2 as i32))
    }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut CompiledWasmModule)> {
    #[inline]
    pub unsafe fn new_copy_150(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_110(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_244(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage) -> bool> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl function_15_2 {
    #[inline]
    pub unsafe fn call(&self, __args: Ptr<i8>, __args_2: CrashKeySize) -> Ptr<rt::c_void> {
        self.__f.call_str_crash_key_size(__args, __args_2)
    }
}

impl<T: Copy> rt::Destroy for function_10_2<T>
where
    __policy_func_2_2<unsafe extern "C" fn(*const __policy_storage, *mut T)>: Destroy_9_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut function_10_2<T>) { function_10_2::<T>::destroy(&*this) }
}
