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

use crate::lib::functional::{__is_null, __policy, __policy_func, __policy_storage, not_equal_to};
use crate::lib::string::{basic_string, eq};
use crate::lib::type_traits::{__invoke_r_void_3, integral_constant};
use crate::lib::typeinfo::type_info;
use crate::test_::fuzzer::inspector_fuzzer::{
    FuzzInspectorClosure, UtilsExtensionCancelPauseOnNextStatementClosure, UtilsExtensionConnectSessionClosure,
    UtilsExtensionCreateContextGroupClosure, UtilsExtensionDisconnectSessionClosure,
    UtilsExtensionResetContextGroupClosure, UtilsExtensionSchedulePauseOnNextStatementClosure,
};
use crate::test_::inspector::isolate_data::InspectorIsolateData;

pub static CREATE_POLICY_CONNECT_SESSION_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_connect_session_closure),
    __destroy: Some(__policy::__large_destroy_c_connect_session_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_DISCONNECT_SESSION_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_disconnect_session_closure),
    __destroy: Some(__policy::__large_destroy_c_disconnect_session_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_SCHEDULE_PAUSE_ON_NEXT_STATEMENT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_schedule_pause_on_next_statement_closure),
    __destroy: Some(__policy::__large_destroy_c_schedule_pause_on_next_statement_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

impl __policy {
    pub unsafe extern "C" fn __large_clone_c_schedule_pause_on_next_statement_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<UtilsExtensionSchedulePauseOnNextStatementClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_connect_session_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<UtilsExtensionConnectSessionClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_disconnect_session_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<UtilsExtensionDisconnectSessionClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_schedule_pause_on_next_statement_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<UtilsExtensionSchedulePauseOnNextStatementClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_connect_session_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<UtilsExtensionConnectSessionClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_disconnect_session_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<UtilsExtensionDisconnectSessionClosure>(p0)
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)> {
    #[inline]
    pub unsafe fn __call_func_schedule_pause_on_next_statement_closure(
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
    pub unsafe fn __call_func_cancel_pause_on_next_statement_closure(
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
    pub unsafe fn __call_func_create_context_group_closure(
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
    pub unsafe fn __call_func_reset_context_group_closure(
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
    pub unsafe fn __call_func_connect_session_closure(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = *(*__buf).__large() as *mut UtilsExtensionConnectSessionClosure;
        __invoke_r_void_3::<
            *mut UtilsExtensionConnectSessionClosure,
            *mut InspectorIsolateData,
            UtilsExtensionConnectSessionClosure,
            *mut InspectorIsolateData,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_disconnect_session_closure(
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
    pub unsafe fn __call_func_fuzz_inspector_closure(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut FuzzInspectorClosure;
        __invoke_r_void_3::<
            *mut FuzzInspectorClosure,
            *mut InspectorIsolateData,
            FuzzInspectorClosure,
            *mut InspectorIsolateData,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_schedule_pause_on_next_statement_closure(
        this: *mut Self,
        __f: *mut UtilsExtensionSchedulePauseOnNextStatementClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const UtilsExtensionSchedulePauseOnNextStatementClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_schedule_pause_on_next_statement_closure);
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
    pub unsafe fn construct_from_cancel_pause_on_next_statement_closure(
        this: *mut Self,
        __f: *mut UtilsExtensionCancelPauseOnNextStatementClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const UtilsExtensionCancelPauseOnNextStatementClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_cancel_pause_on_next_statement_closure);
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
    pub unsafe fn construct_from_create_context_group_closure(
        this: *mut Self,
        __f: *mut UtilsExtensionCreateContextGroupClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const UtilsExtensionCreateContextGroupClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_create_context_group_closure);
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
    pub unsafe fn construct_from_reset_context_group_closure(
        this: *mut Self,
        __f: *mut UtilsExtensionResetContextGroupClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const UtilsExtensionResetContextGroupClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reset_context_group_closure);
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
    pub unsafe fn construct_from_connect_session_closure(
        this: *mut Self,
        __f: *mut UtilsExtensionConnectSessionClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const UtilsExtensionConnectSessionClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_connect_session_closure);
        (*this).__policy = __policy::__create::<UtilsExtensionConnectSessionClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut UtilsExtensionConnectSessionClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<UtilsExtensionConnectSessionClosure>())
                    as *mut UtilsExtensionConnectSessionClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_disconnect_session_closure(
        this: *mut Self,
        __f: *mut UtilsExtensionDisconnectSessionClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const UtilsExtensionDisconnectSessionClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_disconnect_session_closure);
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
    pub unsafe fn construct_from_fuzz_inspector_closure(this: *mut Self, __f: *mut FuzzInspectorClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const FuzzInspectorClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_fuzz_inspector_closure);
        (*this).__policy = __policy::__create::<FuzzInspectorClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut FuzzInspectorClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<FuzzInspectorClosure>()) as *mut FuzzInspectorClosure, *__f)
                    as *mut rt::c_void;
        }
    }
}

impl not_equal_to {
    #[inline]
    pub unsafe fn call_i32(self, __t: i32, __u: i32) -> bool { __t != __u }

    #[inline]
    pub unsafe fn call_string(self, __t: *const basic_string<i8>, __u: *const basic_string<i8>) -> bool {
        !eq(__t, __u)
    }
}
