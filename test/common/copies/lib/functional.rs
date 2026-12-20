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

use crate::lib::functional::{EqualToVoid, LessVoid, __is_null, __policy, __policy_func, __policy_storage, function};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::type_traits::{__invoke_r_void_3, integral_constant};
use crate::lib::typeinfo::type_info;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::common::copies::lib::type_traits::__invoke_r;
use crate::test_::inspector::inspector_test::{
    CreateContextClosure, InspectorTestMainClosure, SetAdditionalConsoleApiClosure, StopClosure,
    UtilsExtensionCancelPauseOnNextStatementClosure, UtilsExtensionConnectSessionClosure,
    UtilsExtensionCreateContextGroupClosure, UtilsExtensionDisconnectSessionClosure,
    UtilsExtensionResetContextGroupClosure, UtilsExtensionSchedulePauseOnNextStatementClosure, WaitForDebuggerClosure,
};
use crate::test_::inspector::isolate_data::InspectorIsolateData;

pub static CREATE_POLICY_DISCONNECT_SESSION_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_disconnect_session_closure_2),
    __destroy: Some(__policy::__large_destroy_c_disconnect_session_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_SCHEDULE_PAUSE_ON_NEXT_STATEMENT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_schedule_pause_on_next_statement_closure_2),
    __destroy: Some(__policy::__large_destroy_c_schedule_pause_on_next_statement_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_CONNECT_SESSION_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_connect_session_closure_2),
    __destroy: Some(__policy::__large_destroy_c_connect_session_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_CREATE_CONTEXT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_create_context_closure),
    __destroy: Some(__policy::__large_destroy_c_create_context_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

impl __policy {
    pub unsafe extern "C" fn __large_clone_c_schedule_pause_on_next_statement_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<UtilsExtensionSchedulePauseOnNextStatementClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_create_context_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<CreateContextClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_connect_session_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_2::<UtilsExtensionConnectSessionClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_disconnect_session_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<UtilsExtensionDisconnectSessionClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_schedule_pause_on_next_statement_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<UtilsExtensionSchedulePauseOnNextStatementClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_create_context_closure(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<CreateContextClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_connect_session_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<UtilsExtensionConnectSessionClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_disconnect_session_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<UtilsExtensionDisconnectSessionClosure>(p0)
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)> {
    #[inline]
    pub unsafe fn __call_func_inspector_test_main_closure(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut InspectorTestMainClosure;
        __invoke_r_void_3::<
            *mut InspectorTestMainClosure,
            *mut InspectorIsolateData,
            InspectorTestMainClosure,
            *mut InspectorIsolateData,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_schedule_pause_on_next_statement_closure_2(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = *(*__buf).__large() as *mut UtilsExtensionSchedulePauseOnNextStatementClosure;
        __invoke_r_void_3::<
            *mut UtilsExtensionSchedulePauseOnNextStatementClosure,
            *mut InspectorIsolateData,
            UtilsExtensionSchedulePauseOnNextStatementClosure,
            *mut InspectorIsolateData,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_cancel_pause_on_next_statement_closure_2(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut UtilsExtensionCancelPauseOnNextStatementClosure;
        __invoke_r_void_3::<
            *mut UtilsExtensionCancelPauseOnNextStatementClosure,
            *mut InspectorIsolateData,
            UtilsExtensionCancelPauseOnNextStatementClosure,
            *mut InspectorIsolateData,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_stop_closure(__buf: *const __policy_storage, __args: *mut InspectorIsolateData) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut StopClosure;
        __invoke_r_void_3::<*mut StopClosure, *mut InspectorIsolateData, StopClosure, *mut InspectorIsolateData, ()>(
            func, __args,
        );
    }

    #[inline]
    pub unsafe fn __call_func_set_additional_console_api_closure(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SetAdditionalConsoleApiClosure;
        __invoke_r_void_3::<
            *mut SetAdditionalConsoleApiClosure,
            *mut InspectorIsolateData,
            SetAdditionalConsoleApiClosure,
            *mut InspectorIsolateData,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_create_context_group_closure_2(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut UtilsExtensionCreateContextGroupClosure;
        __invoke_r_void_3::<
            *mut UtilsExtensionCreateContextGroupClosure,
            *mut InspectorIsolateData,
            UtilsExtensionCreateContextGroupClosure,
            *mut InspectorIsolateData,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_create_context_closure(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = *(*__buf).__large() as *mut CreateContextClosure;
        __invoke_r_void_3::<
            *mut CreateContextClosure,
            *mut InspectorIsolateData,
            CreateContextClosure,
            *mut InspectorIsolateData,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_reset_context_group_closure_2(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut UtilsExtensionResetContextGroupClosure;
        __invoke_r_void_3::<
            *mut UtilsExtensionResetContextGroupClosure,
            *mut InspectorIsolateData,
            UtilsExtensionResetContextGroupClosure,
            *mut InspectorIsolateData,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_connect_session_closure_2(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = *(*__buf).__large() as *mut UtilsExtensionConnectSessionClosure;
        __invoke_r(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_disconnect_session_closure_2(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = *(*__buf).__large() as *mut UtilsExtensionDisconnectSessionClosure;
        __invoke_r_void_3::<
            *mut UtilsExtensionDisconnectSessionClosure,
            *mut InspectorIsolateData,
            UtilsExtensionDisconnectSessionClosure,
            *mut InspectorIsolateData,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_wait_for_debugger_closure(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut WaitForDebuggerClosure;
        __invoke_r_void_3::<
            *mut WaitForDebuggerClosure,
            *mut InspectorIsolateData,
            WaitForDebuggerClosure,
            *mut InspectorIsolateData,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_inspector_test_main_closure(this: *mut Self, __f: *mut InspectorTestMainClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const InspectorTestMainClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_inspector_test_main_closure);
        (*this).__policy = __policy::__create::<InspectorTestMainClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut InspectorTestMainClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<InspectorTestMainClosure>()) as *mut InspectorTestMainClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_schedule_pause_on_next_statement_closure_2(
        this: *mut Self,
        __f: *mut UtilsExtensionSchedulePauseOnNextStatementClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const UtilsExtensionSchedulePauseOnNextStatementClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_schedule_pause_on_next_statement_closure_2);
        (*this).__policy = __policy::__create::<UtilsExtensionSchedulePauseOnNextStatementClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut UtilsExtensionSchedulePauseOnNextStatementClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<UtilsExtensionSchedulePauseOnNextStatementClosure>())
                    as *mut UtilsExtensionSchedulePauseOnNextStatementClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_cancel_pause_on_next_statement_closure_2(
        this: *mut Self,
        __f: *mut UtilsExtensionCancelPauseOnNextStatementClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const UtilsExtensionCancelPauseOnNextStatementClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_cancel_pause_on_next_statement_closure_2);
        (*this).__policy = __policy::__create::<UtilsExtensionCancelPauseOnNextStatementClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut UtilsExtensionCancelPauseOnNextStatementClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<UtilsExtensionCancelPauseOnNextStatementClosure>())
                    as *mut UtilsExtensionCancelPauseOnNextStatementClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_stop_closure(this: *mut Self, __f: *mut StopClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const StopClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_stop_closure);
        (*this).__policy = __policy::__create::<StopClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut StopClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<StopClosure>()) as *mut StopClosure, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_set_additional_console_api_closure(
        this: *mut Self,
        __f: *mut SetAdditionalConsoleApiClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const SetAdditionalConsoleApiClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_set_additional_console_api_closure);
        (*this).__policy = __policy::__create::<SetAdditionalConsoleApiClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut SetAdditionalConsoleApiClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SetAdditionalConsoleApiClosure>()) as *mut SetAdditionalConsoleApiClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_create_context_group_closure_2(
        this: *mut Self,
        __f: *mut UtilsExtensionCreateContextGroupClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const UtilsExtensionCreateContextGroupClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_create_context_group_closure_2);
        (*this).__policy = __policy::__create::<UtilsExtensionCreateContextGroupClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut UtilsExtensionCreateContextGroupClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<UtilsExtensionCreateContextGroupClosure>())
                    as *mut UtilsExtensionCreateContextGroupClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_create_context_closure(this: *mut Self, __f: *mut CreateContextClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CreateContextClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_create_context_closure);
        (*this).__policy = __policy::__create::<CreateContextClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut CreateContextClosure,
                CreateContextClosure::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CreateContextClosure>()) as *mut CreateContextClosure,
                CreateContextClosure::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reset_context_group_closure_2(
        this: *mut Self,
        __f: *mut UtilsExtensionResetContextGroupClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const UtilsExtensionResetContextGroupClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reset_context_group_closure_2);
        (*this).__policy = __policy::__create::<UtilsExtensionResetContextGroupClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut UtilsExtensionResetContextGroupClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<UtilsExtensionResetContextGroupClosure>())
                    as *mut UtilsExtensionResetContextGroupClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_connect_session_closure_2(
        this: *mut Self,
        __f: *mut UtilsExtensionConnectSessionClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const UtilsExtensionConnectSessionClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_connect_session_closure_2);
        (*this).__policy = __policy::__create::<UtilsExtensionConnectSessionClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut UtilsExtensionConnectSessionClosure,
                UtilsExtensionConnectSessionClosure::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<UtilsExtensionConnectSessionClosure>())
                    as *mut UtilsExtensionConnectSessionClosure,
                UtilsExtensionConnectSessionClosure::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_disconnect_session_closure_2(
        this: *mut Self,
        __f: *mut UtilsExtensionDisconnectSessionClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const UtilsExtensionDisconnectSessionClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_disconnect_session_closure_2);
        (*this).__policy = __policy::__create::<UtilsExtensionDisconnectSessionClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut UtilsExtensionDisconnectSessionClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<UtilsExtensionDisconnectSessionClosure>())
                    as *mut UtilsExtensionDisconnectSessionClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_wait_for_debugger_closure(this: *mut Self, __f: *mut WaitForDebuggerClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const WaitForDebuggerClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_wait_for_debugger_closure);
        (*this).__policy = __policy::__create::<WaitForDebuggerClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut WaitForDebuggerClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<WaitForDebuggerClosure>()) as *mut WaitForDebuggerClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut InspectorIsolateData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut InspectorIsolateData>) {
        function::<*const __policy_storage, *mut InspectorIsolateData>::destroy(this)
    }
}

impl EqualToVoid {
    #[inline]
    pub unsafe fn call_i32(self, __t: i32, __u: i32) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_string_view(
        self,
        __t: basic_string_view<i8, CharTraitsI8>,
        __u: *const basic_string<i8>,
    ) -> bool {
        eq(__t, <basic_string<i8>>::to_string_view(__u))
    }
}

impl LessVoid {
    #[inline]
    pub unsafe fn call_wasm_opcode(self, __t: WasmOpcode, __u: WasmOpcode) -> bool { (__t as i32) < __u as i32 }
}
