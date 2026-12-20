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

use crate::lib::__functional::function::{__policy, __policy_storage};
use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::typeinfo::type_info;
use crate::test_::common::copies::lib::__type_traits::invoke::{
    __invoke_r_void_Lambda_ref_13f1, __invoke_r_void_Lambda_ref_41ed, __invoke_r_void_Lambda_ref_4f84,
    __invoke_r_void_Lambda_ref_517f, __invoke_r_void_Lambda_ref_5db4, __invoke_r_void_Lambda_ref_60c9,
    __invoke_r_void_Lambda_ref_6337, __invoke_r_void_Lambda_ref_77bf, __invoke_r_void_Lambda_ref_7c48,
    __invoke_r_void_Lambda_ref_91a3, __invoke_r_void_Lambda_ref_92b2, __invoke_r_void_Lambda_ref_9cae,
    __invoke_r_void_Lambda_ref_b86d, __invoke_r_void_Lambda_ref_c800, __invoke_r_void_Lambda_ref_c9b8,
    __invoke_r_void_Lambda_ref_d021, __invoke_r_void_Lambda_ref_e2ce, __invoke_r_void_Lambda_ref_f6bd,
};
use crate::test_::fuzzer::inspector_fuzzer::{
    FuzzInspector_Lambda, UtilsExtension_CancelPauseOnNextStatement_Lambda, UtilsExtension_ConnectSession_Lambda,
    UtilsExtension_CreateContextGroup_Lambda, UtilsExtension_DisconnectSession_Lambda,
    UtilsExtension_ResetContextGroup_Lambda, UtilsExtension_SchedulePauseOnNextStatement_Lambda,
};
use crate::test_::inspector::inspector_test::{
    InspectorTestMain_Lambda, UtilsExtension_ConnectSession_Lambda_506, UtilsExtension_CreateContext_Lambda,
    UtilsExtension_SetAdditionalConsoleApi_Lambda, UtilsExtension_Stop_Lambda, UtilsExtension_WaitForDebugger_Lambda,
};
use crate::test_::inspector::isolate_data::InspectorIsolateData;

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_49e93(
    p1: *const UtilsExtension_SchedulePauseOnNextStatement_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_74ed7(
    p1: *const UtilsExtension_CancelPauseOnNextStatement_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_33737(
    p1: *const UtilsExtension_CreateContextGroup_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_cd943(
    p1: *const UtilsExtension_ResetContextGroup_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_fd72d(
    p1: *const UtilsExtension_ConnectSession_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_4f6e8(
    p1: *const UtilsExtension_DisconnectSession_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_754b2(p1: *const FuzzInspector_Lambda) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_6832e(p1: *const InspectorTestMain_Lambda) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_14ac1(
    p1: *const crate::test_::inspector::inspector_test::UtilsExtension_SchedulePauseOnNextStatement_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_4aad2(
    p1: *const crate::test_::inspector::inspector_test::UtilsExtension_CancelPauseOnNextStatement_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_1c064(p1: *const UtilsExtension_Stop_Lambda) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_e3bfe(
    p1: *const UtilsExtension_SetAdditionalConsoleApi_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_ddcfb(
    p1: *const crate::test_::inspector::inspector_test::UtilsExtension_CreateContextGroup_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_abeff(p1: *const UtilsExtension_CreateContext_Lambda) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_2ca71(
    p1: *const crate::test_::inspector::inspector_test::UtilsExtension_ResetContextGroup_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_dfa2d(
    p1: *const UtilsExtension_ConnectSession_Lambda_506,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_9a4c5(
    p1: *const crate::test_::inspector::inspector_test::UtilsExtension_DisconnectSession_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_112ad(
    p1: *const UtilsExtension_WaitForDebugger_Lambda,
) -> bool {
    false
}

// True if _Fun can safely be held in __policy_storage.__small.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_f83e2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_afd2f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_182ff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_da319 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_bcb03 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_75a18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_b6779 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_ad563 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_c18d7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_8e469 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_59a42 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_daa10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_55b91 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_511c3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_5c478 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_a71a2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_c7493 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_6085a {
    pub _empty: u8,
}

impl __policy {
    // Returns a pointer to a static policy object suitable for the functor
    // type.
    #[inline]
    pub unsafe fn __function___create_Lambda_367_e1e18() -> *const Self {
        __function___policy___create_Lambda___policy_381_5edca.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_62ee3() -> *const Self {
        __function___policy___create_Lambda___policy_369_11106.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_9b05e() -> *const Self {
        __function___policy___create_Lambda___policy_369_36307.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_c0aac() -> *const Self {
        __function___policy___create_Lambda___policy_369_af62d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_c1a96() -> *const Self {
        __function___policy___create_Lambda___policy_381_1fa6c.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_db7d0() -> *const Self {
        __function___policy___create_Lambda___policy_381_b05b5.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_10129() -> *const Self {
        __function___policy___create_Lambda___policy_369_539ae.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_5a0c2() -> *const Self {
        __function___policy___create_Lambda___policy_369_0de5d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_60101() -> *const Self {
        __function___policy___create_Lambda___policy_381_b001a.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_fda80() -> *const Self {
        __function___policy___create_Lambda___policy_369_36566.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_0fc15() -> *const Self {
        __function___policy___create_Lambda___policy_369_1c8e1.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_2c02c() -> *const Self {
        __function___policy___create_Lambda___policy_369_d95ad.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_db82c() -> *const Self {
        __function___policy___create_Lambda___policy_369_40cfb.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_0651d() -> *const Self {
        __function___policy___create_Lambda___policy_381_eb952.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_b59bd() -> *const Self {
        __function___policy___create_Lambda___policy_369_b6724.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_5a519() -> *const Self {
        __function___policy___create_Lambda___policy_381_d8fad.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_fc3a5() -> *const Self {
        __function___policy___create_Lambda___policy_381_cb0d4.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_6959e() -> *const Self {
        __function___policy___create_Lambda___policy_369_cb292.p()
    }
}

pub static __function___policy___create_Lambda___policy_369_36566: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_d95ad: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_539ae: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_11106: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_40cfb: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_0de5d: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_cb292: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_36307: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_1c8e1: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_af62d: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_b6724: rt::Const<__policy> = rt::Const::new(rt::zeroed());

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

pub static __function___policy___create_Lambda___policy_381_5edca: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_ae864),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_8b416),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

impl __policy {
    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_2769a(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const UtilsExtension_SchedulePauseOnNextStatement_Lambda;
        rt::new_at(
            rt::operator_new(size_of::<UtilsExtension_SchedulePauseOnNextStatement_Lambda>())
                as *mut UtilsExtension_SchedulePauseOnNextStatement_Lambda,
            *f,
        ) as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_ae864(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_2769a(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_7af43(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const UtilsExtension_ConnectSession_Lambda;
        rt::new_at(
            rt::operator_new(size_of::<UtilsExtension_ConnectSession_Lambda>())
                as *mut UtilsExtension_ConnectSession_Lambda,
            *f,
        ) as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_9550a(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_7af43(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_0558a(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const UtilsExtension_DisconnectSession_Lambda;
        rt::new_at(
            rt::operator_new(size_of::<UtilsExtension_DisconnectSession_Lambda>())
                as *mut UtilsExtension_DisconnectSession_Lambda,
            *f,
        ) as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_e9ca4(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_0558a(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_1c30d(__s: *const rt::c_void) -> *mut rt::c_void {
        let f =
            __s as *const crate::test_::inspector::inspector_test::UtilsExtension_SchedulePauseOnNextStatement_Lambda;
        rt::new_at(
            rt::operator_new(size_of::<
                crate::test_::inspector::inspector_test::UtilsExtension_SchedulePauseOnNextStatement_Lambda,
            >())
                as *mut crate::test_::inspector::inspector_test::UtilsExtension_SchedulePauseOnNextStatement_Lambda,
            *f,
        ) as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_c3632(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_1c30d(p0)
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

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_c3818(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const crate::test_::inspector::inspector_test::UtilsExtension_DisconnectSession_Lambda;
        rt::new_at(
            rt::operator_new(
                size_of::<crate::test_::inspector::inspector_test::UtilsExtension_DisconnectSession_Lambda>(),
            ) as *mut crate::test_::inspector::inspector_test::UtilsExtension_DisconnectSession_Lambda,
            *f,
        ) as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_bdab9(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_c3818(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_b11f4(__s: *mut rt::c_void) {
        if !(__s as *mut UtilsExtension_SchedulePauseOnNextStatement_Lambda).is_null() {
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_8b416(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_b11f4(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_b096a(__s: *mut rt::c_void) {
        if !(__s as *mut UtilsExtension_ConnectSession_Lambda).is_null() {
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_4a609(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_b096a(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_0bcb5(__s: *mut rt::c_void) {
        if !(__s as *mut UtilsExtension_DisconnectSession_Lambda).is_null() {
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_0ab17(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_0bcb5(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_9ccfd(__s: *mut rt::c_void) {
        if !(__s as *mut crate::test_::inspector::inspector_test::UtilsExtension_SchedulePauseOnNextStatement_Lambda)
            .is_null()
        {
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_74b35(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_9ccfd(p0)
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

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_21a08(__s: *mut rt::c_void) {
        if !(__s as *mut crate::test_::inspector::inspector_test::UtilsExtension_DisconnectSession_Lambda).is_null() {
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_944ef(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_21a08(p0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __policy_func_fn {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

impl __policy_func_fn {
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
        let func = *(*__buf).__large()
            as *mut crate::test_::inspector::inspector_test::UtilsExtension_SchedulePauseOnNextStatement_Lambda;
        __invoke_r_void_Lambda_ref_c800(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_16786(
        __buf: *const __policy_storage,
        __args: *mut InspectorIsolateData,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut crate::test_::inspector::inspector_test::UtilsExtension_CancelPauseOnNextStatement_Lambda;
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
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut crate::test_::inspector::inspector_test::UtilsExtension_CreateContextGroup_Lambda;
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
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut crate::test_::inspector::inspector_test::UtilsExtension_ResetContextGroup_Lambda;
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
        let func = *(*__buf).__large()
            as *mut crate::test_::inspector::inspector_test::UtilsExtension_DisconnectSession_Lambda;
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
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_87bb8(
        this: *mut Self,
        __f: *mut UtilsExtension_SchedulePauseOnNextStatement_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_49e93(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_9b29c);
        (*this).__policy_ = __policy::__function___create_Lambda_367_e1e18();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_f83e2)
            as *mut __function___use_small_storage_Lambda_f83e2 as *const false_type))
            .__Cr_to_bool_const_97821()
        {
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
        if __function___is_null_Lambda_Lambda_ref_100_74ed7(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_7d680);
        (*this).__policy_ = __policy::__function___create_Lambda_367_62ee3();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_afd2f)
            as *mut __function___use_small_storage_Lambda_afd2f as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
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
        if __function___is_null_Lambda_Lambda_ref_100_33737(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_48e43);
        (*this).__policy_ = __policy::__function___create_Lambda_367_9b05e();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_182ff)
            as *mut __function___use_small_storage_Lambda_182ff as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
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
        if __function___is_null_Lambda_Lambda_ref_100_cd943(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_397d1);
        (*this).__policy_ = __policy::__function___create_Lambda_367_c0aac();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_da319)
            as *mut __function___use_small_storage_Lambda_da319 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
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
        if __function___is_null_Lambda_Lambda_ref_100_fd72d(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_fd851);
        (*this).__policy_ = __policy::__function___create_Lambda_367_c1a96();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_bcb03)
            as *mut __function___use_small_storage_Lambda_bcb03 as *const false_type))
            .__Cr_to_bool_const_97821()
        {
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
        if __function___is_null_Lambda_Lambda_ref_100_4f6e8(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_7f676);
        (*this).__policy_ = __policy::__function___create_Lambda_367_db7d0();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_75a18)
            as *mut __function___use_small_storage_Lambda_75a18 as *const false_type))
            .__Cr_to_bool_const_97821()
        {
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
        if __function___is_null_Lambda_Lambda_ref_100_754b2(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_44bc8);
        (*this).__policy_ = __policy::__function___create_Lambda_367_10129();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_b6779)
            as *mut __function___use_small_storage_Lambda_b6779 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut FuzzInspector_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() =
                rt::new_at(rt::operator_new(size_of::<FuzzInspector_Lambda>()) as *mut FuzzInspector_Lambda, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_8629d(this: *mut Self, __f: *mut InspectorTestMain_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_6832e(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_62df7);
        (*this).__policy_ = __policy::__function___create_Lambda_367_5a0c2();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_ad563)
            as *mut __function___use_small_storage_Lambda_ad563 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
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
        __f: *mut crate::test_::inspector::inspector_test::UtilsExtension_SchedulePauseOnNextStatement_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_14ac1(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_790b5);
        (*this).__policy_ = __policy::__function___create_Lambda_367_60101();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_c18d7)
            as *mut __function___use_small_storage_Lambda_c18d7 as *const false_type))
            .__Cr_to_bool_const_97821()
        {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut crate::test_::inspector::inspector_test::UtilsExtension_SchedulePauseOnNextStatement_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    crate::test_::inspector::inspector_test::UtilsExtension_SchedulePauseOnNextStatement_Lambda,
                >())
                    as *mut crate::test_::inspector::inspector_test::UtilsExtension_SchedulePauseOnNextStatement_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_8d8c7(
        this: *mut Self,
        __f: *mut crate::test_::inspector::inspector_test::UtilsExtension_CancelPauseOnNextStatement_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_4aad2(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_16786);
        (*this).__policy_ = __policy::__function___create_Lambda_367_fda80();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_8e469)
            as *mut __function___use_small_storage_Lambda_8e469 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut crate::test_::inspector::inspector_test::UtilsExtension_CancelPauseOnNextStatement_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    crate::test_::inspector::inspector_test::UtilsExtension_CancelPauseOnNextStatement_Lambda,
                >())
                    as *mut crate::test_::inspector::inspector_test::UtilsExtension_CancelPauseOnNextStatement_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b291d(this: *mut Self, __f: *mut UtilsExtension_Stop_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_1c064(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_fe671);
        (*this).__policy_ = __policy::__function___create_Lambda_367_0fc15();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_59a42)
            as *mut __function___use_small_storage_Lambda_59a42 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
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
        if __function___is_null_Lambda_Lambda_ref_100_e3bfe(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_14040);
        (*this).__policy_ = __policy::__function___create_Lambda_367_2c02c();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_daa10)
            as *mut __function___use_small_storage_Lambda_daa10 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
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
        __f: *mut crate::test_::inspector::inspector_test::UtilsExtension_CreateContextGroup_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_ddcfb(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_2bb68);
        (*this).__policy_ = __policy::__function___create_Lambda_367_db82c();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_55b91)
            as *mut __function___use_small_storage_Lambda_55b91 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut crate::test_::inspector::inspector_test::UtilsExtension_CreateContextGroup_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    crate::test_::inspector::inspector_test::UtilsExtension_CreateContextGroup_Lambda,
                >())
                    as *mut crate::test_::inspector::inspector_test::UtilsExtension_CreateContextGroup_Lambda,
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
        if __function___is_null_Lambda_Lambda_ref_100_abeff(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_2f5d2);
        (*this).__policy_ = __policy::__function___create_Lambda_367_0651d();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_511c3)
            as *mut __function___use_small_storage_Lambda_511c3 as *const false_type))
            .__Cr_to_bool_const_97821()
        {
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
        __f: *mut crate::test_::inspector::inspector_test::UtilsExtension_ResetContextGroup_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_2ca71(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_1ecd7);
        (*this).__policy_ = __policy::__function___create_Lambda_367_b59bd();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_5c478)
            as *mut __function___use_small_storage_Lambda_5c478 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut crate::test_::inspector::inspector_test::UtilsExtension_ResetContextGroup_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    crate::test_::inspector::inspector_test::UtilsExtension_ResetContextGroup_Lambda,
                >())
                    as *mut crate::test_::inspector::inspector_test::UtilsExtension_ResetContextGroup_Lambda,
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
        if __function___is_null_Lambda_Lambda_ref_100_dfa2d(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_2e5f9);
        (*this).__policy_ = __policy::__function___create_Lambda_367_5a519();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_a71a2)
            as *mut __function___use_small_storage_Lambda_a71a2 as *const false_type))
            .__Cr_to_bool_const_97821()
        {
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
        __f: *mut crate::test_::inspector::inspector_test::UtilsExtension_DisconnectSession_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_9a4c5(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_fcb93);
        (*this).__policy_ = __policy::__function___create_Lambda_367_fc3a5();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_c7493)
            as *mut __function___use_small_storage_Lambda_c7493 as *const false_type))
            .__Cr_to_bool_const_97821()
        {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut crate::test_::inspector::inspector_test::UtilsExtension_DisconnectSession_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    crate::test_::inspector::inspector_test::UtilsExtension_DisconnectSession_Lambda,
                >())
                    as *mut crate::test_::inspector::inspector_test::UtilsExtension_DisconnectSession_Lambda,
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
        if __function___is_null_Lambda_Lambda_ref_100_112ad(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectorIsolateData_ptr_4_ec7f2);
        (*this).__policy_ = __policy::__function___create_Lambda_367_6959e();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_6085a)
            as *mut __function___use_small_storage_Lambda_6085a as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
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
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut InspectorIsolateData) {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_fn {
    pub __f_: __policy_func_fn,
}

impl rt::Destroy for function_fn {
    #[inline(always)]
    unsafe fn destroy(this: *mut function_fn) { function_fn::dtor(this) }
}

impl function_fn {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_c540c(p1: *const Self) -> Self {
        Self { __f_: __policy_func_fn::__function_new___policy_func_fn_ref_a247e(&raw const (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_149b3(p1: *mut Self) -> Self {
        Self { __f_: __policy_func_fn::__function_new___policy_func_fn_ref_23707(&raw mut (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_0fd89(
        this: *mut Self,
        mut __f: UtilsExtension_SchedulePauseOnNextStatement_Lambda,
    ) {
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_87bb8(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_0edda(
        this: *mut Self,
        mut __f: UtilsExtension_CancelPauseOnNextStatement_Lambda,
    ) {
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_7b0f9(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_bfdc9(
        this: *mut Self,
        mut __f: UtilsExtension_CreateContextGroup_Lambda,
    ) {
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_6b429(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_bfe37(
        this: *mut Self,
        mut __f: UtilsExtension_ResetContextGroup_Lambda,
    ) {
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_db688(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1c7d0(
        this: *mut Self,
        mut __f: UtilsExtension_ConnectSession_Lambda,
    ) {
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_cf484(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a746f(
        this: *mut Self,
        mut __f: UtilsExtension_DisconnectSession_Lambda,
    ) {
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_b648b(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1530b(this: *mut Self, mut __f: FuzzInspector_Lambda) {
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_c1ff2(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_34267(this: *mut Self, mut __f: InspectorTestMain_Lambda) {
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_8629d(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_23c53(
        this: *mut Self,
        mut __f: crate::test_::inspector::inspector_test::UtilsExtension_SchedulePauseOnNextStatement_Lambda,
    ) {
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_7358e(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2b575(
        this: *mut Self,
        mut __f: crate::test_::inspector::inspector_test::UtilsExtension_CancelPauseOnNextStatement_Lambda,
    ) {
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_8d8c7(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d3bbd(this: *mut Self, mut __f: UtilsExtension_Stop_Lambda) {
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_b291d(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_3ba7c(
        this: *mut Self,
        mut __f: UtilsExtension_SetAdditionalConsoleApi_Lambda,
    ) {
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_25149(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_394ef(
        this: *mut Self,
        mut __f: crate::test_::inspector::inspector_test::UtilsExtension_CreateContextGroup_Lambda,
    ) {
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_d4820(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_5a394(
        this: *mut Self,
        __f: *mut UtilsExtension_CreateContext_Lambda,
    ) {
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_f7069(&raw mut (*this).__f_, __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4d8f3(
        this: *mut Self,
        mut __f: crate::test_::inspector::inspector_test::UtilsExtension_ResetContextGroup_Lambda,
    ) {
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_39d53(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_bfc8f(
        this: *mut Self,
        __f: *mut UtilsExtension_ConnectSession_Lambda_506,
    ) {
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_16676(&raw mut (*this).__f_, __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_36be0(
        this: *mut Self,
        mut __f: crate::test_::inspector::inspector_test::UtilsExtension_DisconnectSession_Lambda,
    ) {
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_9c079(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c4370(
        this: *mut Self,
        mut __f: UtilsExtension_WaitForDebugger_Lambda,
    ) {
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_6ac7e(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __policy_func_fn::dtor(&raw mut (*this).__f_); }

    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut InspectorIsolateData) {
        __policy_func_fn::call(&raw const (*this).__f_, __args);
    }
}
