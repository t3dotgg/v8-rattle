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
use crate::test_::fuzzer::copies::lib::__type_traits::invoke::{
    __invoke_r_void_Lambda_ref_77bf, __invoke_r_void_Lambda_ref_7c48, __invoke_r_void_Lambda_ref_91a3,
    __invoke_r_void_Lambda_ref_92b2, __invoke_r_void_Lambda_ref_b86d, __invoke_r_void_Lambda_ref_c9b8,
    __invoke_r_void_Lambda_ref_e2ce,
};
use crate::test_::fuzzer::inspector_fuzzer::{
    FuzzInspector_Lambda, UtilsExtension_CancelPauseOnNextStatement_Lambda, UtilsExtension_ConnectSession_Lambda,
    UtilsExtension_CreateContextGroup_Lambda, UtilsExtension_DisconnectSession_Lambda,
    UtilsExtension_ResetContextGroup_Lambda, UtilsExtension_SchedulePauseOnNextStatement_Lambda,
};
use crate::test_::inspector::isolate_data::InspectorIsolateData;

impl __policy {
    /// Returns a pointer to a static policy object suitable for the functor
    /// type.
    #[inline]
    pub unsafe fn __function___create_Lambda_367_e1e18() -> *const Self {
        __function___policy___create_Lambda___policy_381_5edca.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_c1a96() -> *const Self {
        __function___policy___create_Lambda___policy_381_1fa6c.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_db7d0() -> *const Self {
        __function___policy___create_Lambda___policy_381_b05b5.p()
    }
}

pub static __function___policy___create_Lambda___policy_381_1fa6c: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_9550a),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_4a609),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_b05b5: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_e9ca4),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_0ab17),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_5edca: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_ae864),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_8b416),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

impl __policy {
    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_ae864(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<UtilsExtension_SchedulePauseOnNextStatement_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_9550a(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<UtilsExtension_ConnectSession_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_e9ca4(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<UtilsExtension_DisconnectSession_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_8b416(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<UtilsExtension_SchedulePauseOnNextStatement_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_4a609(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<UtilsExtension_ConnectSession_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_0ab17(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<UtilsExtension_DisconnectSession_Lambda>(p0)
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_9b29c(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = *(*__buf).__large() as *mut UtilsExtension_SchedulePauseOnNextStatement_Lambda;
        __invoke_r_void_Lambda_ref_92b2(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_7d680(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut UtilsExtension_CancelPauseOnNextStatement_Lambda;
        __invoke_r_void_Lambda_ref_77bf(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_48e43(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut UtilsExtension_CreateContextGroup_Lambda;
        __invoke_r_void_Lambda_ref_7c48(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_397d1(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut UtilsExtension_ResetContextGroup_Lambda;
        __invoke_r_void_Lambda_ref_91a3(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_fd851(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = *(*__buf).__large() as *mut UtilsExtension_ConnectSession_Lambda;
        __invoke_r_void_Lambda_ref_c9b8(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_7f676(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = *(*__buf).__large() as *mut UtilsExtension_DisconnectSession_Lambda;
        __invoke_r_void_Lambda_ref_e2ce(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_44bc8(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut FuzzInspector_Lambda;
        __invoke_r_void_Lambda_ref_b86d(func, __args);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_87bb8(
        this: *mut Self,
        __f: *mut UtilsExtension_SchedulePauseOnNextStatement_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const UtilsExtension_SchedulePauseOnNextStatement_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_9b29c);
        (*this).__policy_ = __policy::__function___create_Lambda_367_e1e18();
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
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_7b0f9(
        this: *mut Self,
        __f: *mut UtilsExtension_CancelPauseOnNextStatement_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const UtilsExtension_CancelPauseOnNextStatement_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_7d680);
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
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_6b429(
        this: *mut Self,
        __f: *mut UtilsExtension_CreateContextGroup_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const UtilsExtension_CreateContextGroup_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_48e43);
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
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_db688(
        this: *mut Self,
        __f: *mut UtilsExtension_ResetContextGroup_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const UtilsExtension_ResetContextGroup_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_397d1);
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
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_cf484(
        this: *mut Self,
        __f: *mut UtilsExtension_ConnectSession_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const UtilsExtension_ConnectSession_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_fd851);
        (*this).__policy_ = __policy::__function___create_Lambda_367_c1a96();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut UtilsExtension_ConnectSession_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<UtilsExtension_ConnectSession_Lambda>())
                    as *mut UtilsExtension_ConnectSession_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b648b(
        this: *mut Self,
        __f: *mut UtilsExtension_DisconnectSession_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const UtilsExtension_DisconnectSession_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_7f676);
        (*this).__policy_ = __policy::__function___create_Lambda_367_db7d0();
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
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c1ff2(this: *mut Self, __f: *mut FuzzInspector_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const FuzzInspector_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_44bc8);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut FuzzInspector_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() =
                rt::new_at(rt::operator_new(size_of::<FuzzInspector_Lambda>()) as *mut FuzzInspector_Lambda, *__f)
                    as *mut rt::c_void;
        }
    }
}

impl __Cr_function_703b7<*const __policy_storage, *mut InspectorIsolateData> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_0fd89(
        this: *mut Self,
        mut __f: UtilsExtension_SchedulePauseOnNextStatement_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_ctor_Lambda_0_Lambda_ref_460_87bb8(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_0edda(
        this: *mut Self,
        mut __f: UtilsExtension_CancelPauseOnNextStatement_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_ctor_Lambda_0_Lambda_ref_460_7b0f9(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_bfdc9(
        this: *mut Self,
        mut __f: UtilsExtension_CreateContextGroup_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_ctor_Lambda_0_Lambda_ref_460_6b429(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_bfe37(
        this: *mut Self,
        mut __f: UtilsExtension_ResetContextGroup_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_ctor_Lambda_0_Lambda_ref_460_db688(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1c7d0(
        this: *mut Self,
        mut __f: UtilsExtension_ConnectSession_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_ctor_Lambda_0_Lambda_ref_460_cf484(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a746f(
        this: *mut Self,
        mut __f: UtilsExtension_DisconnectSession_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_ctor_Lambda_0_Lambda_ref_460_b648b(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1530b(this: *mut Self, mut __f: FuzzInspector_Lambda) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>::__function_ctor_Lambda_0_Lambda_ref_460_c1ff2(&raw mut (*this).__f_, &raw mut __f);
    }
}
