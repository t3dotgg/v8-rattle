// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/function.h

use crate::lib::__functional::function::{__Cr_function_703b7, __is_null, __policy, __policy_func, __policy_storage};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::typeinfo::type_info;
use crate::test_::common::copies::lib::__type_traits::invoke::{
    __invoke_r_void_Lambda_ref_13f1, __invoke_r_void_Lambda_ref_41ed, __invoke_r_void_Lambda_ref_4f84,
    __invoke_r_void_Lambda_ref_517f, __invoke_r_void_Lambda_ref_5db4, __invoke_r_void_Lambda_ref_60c9,
    __invoke_r_void_Lambda_ref_6337, __invoke_r_void_Lambda_ref_9cae, __invoke_r_void_Lambda_ref_c800,
    __invoke_r_void_Lambda_ref_d021, __invoke_r_void_Lambda_ref_f6bd,
};
use crate::test_::inspector::inspector_test::{
    InspectorTestMain_Lambda, UtilsExtension_CancelPauseOnNextStatement_Lambda,
    UtilsExtension_ConnectSession_Lambda_506, UtilsExtension_CreateContextGroup_Lambda,
    UtilsExtension_CreateContext_Lambda, UtilsExtension_DisconnectSession_Lambda,
    UtilsExtension_ResetContextGroup_Lambda, UtilsExtension_SchedulePauseOnNextStatement_Lambda,
    UtilsExtension_SetAdditionalConsoleApi_Lambda, UtilsExtension_Stop_Lambda, UtilsExtension_WaitForDebugger_Lambda,
};
use crate::test_::inspector::isolate_data::InspectorIsolateData;

impl __policy {
    /// Returns a pointer to a static policy object suitable for the functor
    /// type.
    #[inline]
    pub unsafe fn __function___create_Lambda_367_60101() -> *const Self {
        __function___policy___create_Lambda___policy_381_b001a.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_0651d() -> *const Self {
        __function___policy___create_Lambda___policy_381_eb952.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_5a519() -> *const Self {
        __function___policy___create_Lambda___policy_381_d8fad.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_fc3a5() -> *const Self {
        __function___policy___create_Lambda___policy_381_cb0d4.p()
    }
}

pub static __function___policy___create_Lambda___policy_381_cb0d4: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_bdab9),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_944ef),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_b001a: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_c3632),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_74b35),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_d8fad: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_762d9),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_16487),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_eb952: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_06931),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_6ca90),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

impl __policy {
    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_c3632(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<UtilsExtension_SchedulePauseOnNextStatement_Lambda>(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_a67b6(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const UtilsExtension_CreateContext_Lambda;
        let p_1 = rt::operator_new(size_of::<UtilsExtension_CreateContext_Lambda>())
            as *mut UtilsExtension_CreateContext_Lambda;
        UtilsExtension_CreateContext_Lambda::ctor(p_1, f);
        p_1 as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_06931(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_a67b6(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_4fb1e(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const UtilsExtension_ConnectSession_Lambda_506;
        let p_1 = rt::operator_new(size_of::<UtilsExtension_ConnectSession_Lambda_506>())
            as *mut UtilsExtension_ConnectSession_Lambda_506;
        UtilsExtension_ConnectSession_Lambda_506::ctor(p_1, f);
        p_1 as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_762d9(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_4fb1e(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_bdab9(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<UtilsExtension_DisconnectSession_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_74b35(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<UtilsExtension_SchedulePauseOnNextStatement_Lambda>(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_54678(__s: *mut rt::c_void) {
        if !(__s as *mut UtilsExtension_CreateContext_Lambda).is_null() {
            UtilsExtension_CreateContext_Lambda::dtor(__s as *mut UtilsExtension_CreateContext_Lambda);
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_6ca90(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_54678(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_5a709(__s: *mut rt::c_void) {
        if !(__s as *mut UtilsExtension_ConnectSession_Lambda_506).is_null() {
            UtilsExtension_ConnectSession_Lambda_506::dtor(__s as *mut UtilsExtension_ConnectSession_Lambda_506);
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_16487(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_5a709(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_944ef(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<UtilsExtension_DisconnectSession_Lambda>(p0)
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_62df7(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut InspectorTestMain_Lambda;
        __invoke_r_void_Lambda_ref_5db4(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_790b5(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = *(*__buf).__large() as *mut UtilsExtension_SchedulePauseOnNextStatement_Lambda;
        __invoke_r_void_Lambda_ref_c800(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_16786(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut UtilsExtension_CancelPauseOnNextStatement_Lambda;
        __invoke_r_void_Lambda_ref_41ed(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_fe671(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut UtilsExtension_Stop_Lambda;
        __invoke_r_void_Lambda_ref_60c9(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_14040(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut UtilsExtension_SetAdditionalConsoleApi_Lambda;
        __invoke_r_void_Lambda_ref_517f(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_2bb68(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut UtilsExtension_CreateContextGroup_Lambda;
        __invoke_r_void_Lambda_ref_d021(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_2f5d2(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = *(*__buf).__large() as *mut UtilsExtension_CreateContext_Lambda;
        __invoke_r_void_Lambda_ref_9cae(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_1ecd7(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut UtilsExtension_ResetContextGroup_Lambda;
        __invoke_r_void_Lambda_ref_f6bd(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_2e5f9(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = *(*__buf).__large() as *mut UtilsExtension_ConnectSession_Lambda_506;
        __invoke_r_void_Lambda_ref_4f84(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_fcb93(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = *(*__buf).__large() as *mut UtilsExtension_DisconnectSession_Lambda;
        __invoke_r_void_Lambda_ref_6337(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_ec7f2(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut UtilsExtension_WaitForDebugger_Lambda;
        __invoke_r_void_Lambda_ref_13f1(func, __args);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_8629d(this: *mut Self, __f: *mut InspectorTestMain_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const InspectorTestMain_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_62df7);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut InspectorTestMain_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<InspectorTestMain_Lambda>()) as *mut InspectorTestMain_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_7358e(
        this: *mut Self,
        __f: *mut UtilsExtension_SchedulePauseOnNextStatement_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const UtilsExtension_SchedulePauseOnNextStatement_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_790b5);
        (*this).__policy_ = __policy::__function___create_Lambda_367_60101();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut UtilsExtension_SchedulePauseOnNextStatement_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<UtilsExtension_SchedulePauseOnNextStatement_Lambda>())
                    as *mut UtilsExtension_SchedulePauseOnNextStatement_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_8d8c7(
        this: *mut Self,
        __f: *mut UtilsExtension_CancelPauseOnNextStatement_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const UtilsExtension_CancelPauseOnNextStatement_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_16786);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut UtilsExtension_CancelPauseOnNextStatement_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<UtilsExtension_CancelPauseOnNextStatement_Lambda>())
                    as *mut UtilsExtension_CancelPauseOnNextStatement_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b291d(this: *mut Self, __f: *mut UtilsExtension_Stop_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const UtilsExtension_Stop_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_fe671);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut UtilsExtension_Stop_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<UtilsExtension_Stop_Lambda>()) as *mut UtilsExtension_Stop_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_25149(
        this: *mut Self,
        __f: *mut UtilsExtension_SetAdditionalConsoleApi_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const UtilsExtension_SetAdditionalConsoleApi_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_14040);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut UtilsExtension_SetAdditionalConsoleApi_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<UtilsExtension_SetAdditionalConsoleApi_Lambda>())
                    as *mut UtilsExtension_SetAdditionalConsoleApi_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d4820(
        this: *mut Self,
        __f: *mut UtilsExtension_CreateContextGroup_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const UtilsExtension_CreateContextGroup_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_2bb68);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut UtilsExtension_CreateContextGroup_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<UtilsExtension_CreateContextGroup_Lambda>())
                    as *mut UtilsExtension_CreateContextGroup_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f7069(
        this: *mut Self,
        __f: *mut UtilsExtension_CreateContext_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const UtilsExtension_CreateContext_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_2f5d2);
        (*this).__policy_ = __policy::__function___create_Lambda_367_0651d();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut UtilsExtension_CreateContext_Lambda,
                UtilsExtension_CreateContext_Lambda::new(__f),
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<UtilsExtension_CreateContext_Lambda>())
                    as *mut UtilsExtension_CreateContext_Lambda,
                UtilsExtension_CreateContext_Lambda::new(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_39d53(
        this: *mut Self,
        __f: *mut UtilsExtension_ResetContextGroup_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const UtilsExtension_ResetContextGroup_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_1ecd7);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut UtilsExtension_ResetContextGroup_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<UtilsExtension_ResetContextGroup_Lambda>())
                    as *mut UtilsExtension_ResetContextGroup_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_16676(
        this: *mut Self,
        __f: *mut UtilsExtension_ConnectSession_Lambda_506,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const UtilsExtension_ConnectSession_Lambda_506>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_2e5f9);
        (*this).__policy_ = __policy::__function___create_Lambda_367_5a519();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut UtilsExtension_ConnectSession_Lambda_506,
                UtilsExtension_ConnectSession_Lambda_506::new(__f),
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<UtilsExtension_ConnectSession_Lambda_506>())
                    as *mut UtilsExtension_ConnectSession_Lambda_506,
                UtilsExtension_ConnectSession_Lambda_506::new(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_9c079(
        this: *mut Self,
        __f: *mut UtilsExtension_DisconnectSession_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const UtilsExtension_DisconnectSession_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_fcb93);
        (*this).__policy_ = __policy::__function___create_Lambda_367_fc3a5();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut UtilsExtension_DisconnectSession_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<UtilsExtension_DisconnectSession_Lambda>())
                    as *mut UtilsExtension_DisconnectSession_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_6ac7e(
        this: *mut Self,
        __f: *mut UtilsExtension_WaitForDebugger_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const UtilsExtension_WaitForDebugger_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_ec7f2);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut UtilsExtension_WaitForDebugger_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<UtilsExtension_WaitForDebugger_Lambda>())
                    as *mut UtilsExtension_WaitForDebugger_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_a247e(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_23707(__f: *mut Self) -> Self {
        let this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__destroy.is_some() {
            (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
            (*__f).__func_ = None;
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_bdfed(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl rt::Destroy for __Cr_function_703b7<*const __policy_storage, *mut InspectorIsolateData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_703b7<*const __policy_storage, *mut InspectorIsolateData>) {
        __Cr_function_703b7::<*const __policy_storage, *mut InspectorIsolateData>::__Cr_dtor_2f8d3(this)
    }
}

impl __Cr_function_703b7<*const __policy_storage, *mut InspectorIsolateData> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_c540c(p1: *const Self) -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_new___policy_func_fn_ref_a247e(&raw const (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_149b3(p1: *mut Self) -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_new___policy_func_fn_ref_23707(&raw mut (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_34267(this: *mut Self, mut __f: InspectorTestMain_Lambda) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_ctor_Lambda_0_Lambda_ref_460_8629d(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_23c53(
        this: *mut Self,
        mut __f: UtilsExtension_SchedulePauseOnNextStatement_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_ctor_Lambda_0_Lambda_ref_460_7358e(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2b575(
        this: *mut Self,
        mut __f: UtilsExtension_CancelPauseOnNextStatement_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_ctor_Lambda_0_Lambda_ref_460_8d8c7(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d3bbd(this: *mut Self, mut __f: UtilsExtension_Stop_Lambda) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_ctor_Lambda_0_Lambda_ref_460_b291d(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_3ba7c(
        this: *mut Self,
        mut __f: UtilsExtension_SetAdditionalConsoleApi_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_ctor_Lambda_0_Lambda_ref_460_25149(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_394ef(
        this: *mut Self,
        mut __f: UtilsExtension_CreateContextGroup_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_ctor_Lambda_0_Lambda_ref_460_d4820(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_5a394(
        this: *mut Self,
        __f: *mut UtilsExtension_CreateContext_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_ctor_Lambda_0_Lambda_ref_460_f7069(&raw mut (*this).__f_, __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4d8f3(
        this: *mut Self,
        mut __f: UtilsExtension_ResetContextGroup_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_ctor_Lambda_0_Lambda_ref_460_39d53(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_bfc8f(
        this: *mut Self,
        __f: *mut UtilsExtension_ConnectSession_Lambda_506,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_ctor_Lambda_0_Lambda_ref_460_16676(&raw mut (*this).__f_, __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_36be0(
        this: *mut Self,
        mut __f: UtilsExtension_DisconnectSession_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_ctor_Lambda_0_Lambda_ref_460_9c079(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c4370(
        this: *mut Self,
        mut __f: UtilsExtension_WaitForDebugger_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_ctor_Lambda_0_Lambda_ref_460_6ac7e(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2f8d3(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_dtor_bdfed(
            &raw mut (*this).__f_,
        );
    }
}
