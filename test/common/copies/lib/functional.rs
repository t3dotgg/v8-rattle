// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/function.h, third_party/libc++/src/include/__functional/operations.h

use std::marker::PhantomData;
use crate::lib::functional::{EqualToVoid, LessVoid, __is_null, __policy, __policy_func, __policy_storage, function};
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::type_traits::false_type;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::inspector::inspector_test::{ConnectSessionClosure, CreateContextClosure};
use crate::test_::inspector::isolate_data::InspectorIsolateData;
use rt::{Place as _, Ptr, Text as _};

pub static CREATE_POLICY_CONNECT_SESSION_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_connect_session_closure),
    __destroy: Some(__policy::__large_destroy_c_connect_session_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_CREATE_CONTEXT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_create_context_closure),
    __destroy: Some(__policy::__large_destroy_c_create_context_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

impl __policy {
    pub unsafe extern "C" fn __large_clone_c_create_context_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_3::<CreateContextClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_connect_session_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_3::<ConnectSessionClosure>(Ptr::new(p0)).raw()
    }

    #[inline]
    pub unsafe fn __large_destroy_create_context_closure(__s: Ptr<rt::c_void>) {
        if !__s.cast::<CreateContextClosure>().is_null() {
            __s.cast::<CreateContextClosure>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_create_context_closure(p0: *mut rt::c_void) {
        Self::__large_destroy_create_context_closure(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn __large_destroy_connect_session_closure(__s: Ptr<rt::c_void>) {
        if !__s.cast::<ConnectSessionClosure>().is_null() {
            __s.cast::<ConnectSessionClosure>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_connect_session_closure(p0: *mut rt::c_void) {
        Self::__large_destroy_connect_session_closure(Ptr::new(p0))
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)> {
    pub unsafe fn __call_func_plain_create_context_closure(p0: *const __policy_storage, p1: *mut InspectorIsolateData) {
        Self::__call_func_with_arg_2::<CreateContextClosure, Ptr<InspectorIsolateData>, _, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_connect_session_closure(
        p0: *const __policy_storage,
        p1: *mut InspectorIsolateData,
    ) {
        Self::__call_func_with_arg_2::<ConnectSessionClosure, Ptr<InspectorIsolateData>, _, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    #[inline]
    pub unsafe fn construct_from_create_context_closure(&self, __f: Ptr<CreateContextClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_create_context_closure);
        self.m().__policy = __policy::__create::<CreateContextClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<CreateContextClosure>(), CreateContextClosure::new_move(__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CreateContextClosure>()).cast::<CreateContextClosure>(),
                CreateContextClosure::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_connect_session_closure(&self, __f: Ptr<ConnectSessionClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_connect_session_closure);
        self.m().__policy = __policy::__create::<ConnectSessionClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<ConnectSessionClosure>(), ConnectSessionClosure::new_move(__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ConnectSessionClosure>()).cast::<ConnectSessionClosure>(),
                ConnectSessionClosure::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_156(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_112(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_258(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut InspectorIsolateData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut InspectorIsolateData>) {
        function::<*const __policy_storage, *mut InspectorIsolateData>::destroy(&*this)
    }
}

impl EqualToVoid {
    #[inline]
    pub unsafe fn call_i32(self, __t: i32, __u: i32) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_string_view(self, __t: string_view, __u: Ptr<string>) -> bool {
        eq(__t, __u.to_basic_string_view())
    }
}

impl LessVoid {
    #[inline]
    pub unsafe fn call_wasm_opcode(self, __t: WasmOpcode, __u: WasmOpcode) -> bool { (__t as i32) < __u as i32 }
}
