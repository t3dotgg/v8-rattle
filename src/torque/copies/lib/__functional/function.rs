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

use crate::lib::__functional::function::{__Cr___throw_bad_function_call_60a50, __policy, __policy_storage};
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::typeinfo::type_info;
use crate::src::torque::ast::Expression;
use crate::src::torque::copies::builtin::fn_TYPE_INFO;
use crate::src::torque::copies::lib::__type_traits::invoke::{
    __Cr___invoke_r_void_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_355_4c756,
    __Cr___invoke_r_void_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_355_6bbdb,
    __Cr___invoke_r_void_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_355_a01bb,
    __invoke_r_LocationReference_Lambda_ref, __invoke_r_void_Lambda_ref_213f, __invoke_r_void_Lambda_ref_3361,
    __invoke_r_void_fn_ref_JsonValue,
};
use crate::src::torque::implementation_visitor::{
    ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda, ImplementationVisitor_GenerateArrayLength_Lambda,
    ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503,
    ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519,
    ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda, ImplementationVisitor_Visit_Lambda,
    Lambda_TYPE_INFO_28103, Lambda_TYPE_INFO_39638, Lambda_TYPE_INFO_3a95b, Lambda_TYPE_INFO_8383a,
    Lambda_TYPE_INFO_95f8e, Lambda_TYPE_INFO_a26dd, LocationReference,
};
use crate::src::torque::ls::json::JsonValue;

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_d9c4d(
    p1: *const ImplementationVisitor_GenerateArrayLength_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_796e8(
    p1: *const ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_900b2(p1: *const ImplementationVisitor_Visit_Lambda) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_4adf7(
    p1: *const ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_f2477(
    p1: *const ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_36770(
    p1: *const ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519,
) -> bool {
    false
}

pub unsafe fn __is_null_fn(__ptr: Option<unsafe fn(*mut JsonValue)>) -> bool { !__ptr.is_some() }

// True if _Fun can safely be held in __policy_storage.__small.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_2fa08 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_df6e0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_441d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_7110b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_47cce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_d8b65 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __use_small_storage_fn {
    pub _empty: u8,
}

impl __policy {
    // Returns a pointer to a static policy object suitable for the functor
    // type.
    #[inline]
    pub unsafe fn __function___create_Lambda_367_21b6b() -> *const Self {
        __function___policy___create_Lambda___policy_381_9fa43.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_a3586() -> *const Self {
        __function___policy___create_Lambda___policy_381_2be99.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_37cd3() -> *const Self {
        __function___policy___create_Lambda___policy_381_f8dcd.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_8eb44() -> *const Self {
        __function___policy___create_Lambda___policy_369_5797b.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_6c7cf() -> *const Self {
        __function___policy___create_Lambda___policy_381_9b038.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_cb741() -> *const Self {
        __function___policy___create_Lambda___policy_369_9ce87.p()
    }

    #[inline]
    pub unsafe fn __function___create_fn_367_5b108() -> *const Self { __policy___create_fn___policy.p() }
}

pub static __function___policy___create_Lambda___policy_369_5797b: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: None,
    __destroy: None,
    __is_null: false,
    __type_info: Lambda_TYPE_INFO_39638.p() as *const type_info,
});

pub static __function___policy___create_Lambda___policy_369_9ce87: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: None,
    __destroy: None,
    __is_null: false,
    __type_info: Lambda_TYPE_INFO_95f8e.p() as *const type_info,
});

pub static __policy___create_fn___policy: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: None,
    __destroy: None,
    __is_null: false,
    __type_info: fn_TYPE_INFO.p() as *const type_info,
});

pub static __function___policy___create_Lambda___policy_381_f8dcd: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_fe679),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_71aa8),
    __is_null: false,
    __type_info: Lambda_TYPE_INFO_a26dd.p() as *const type_info,
});

pub static __function___policy___create_Lambda___policy_381_2be99: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_a7bfe),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_4aae4),
    __is_null: false,
    __type_info: Lambda_TYPE_INFO_3a95b.p() as *const type_info,
});

pub static __function___policy___create_Lambda___policy_381_9fa43: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_a0e70),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_e5660),
    __is_null: false,
    __type_info: Lambda_TYPE_INFO_28103.p() as *const type_info,
});

pub static __function___policy___create_Lambda___policy_381_9b038: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_8977e),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_3865b),
    __is_null: false,
    __type_info: Lambda_TYPE_INFO_8383a.p() as *const type_info,
});

impl __policy {
    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_fb98b(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const ImplementationVisitor_GenerateArrayLength_Lambda;
        ({
            let p_1 = rt::operator_new(size_of::<ImplementationVisitor_GenerateArrayLength_Lambda>())
                as *mut ImplementationVisitor_GenerateArrayLength_Lambda;
            ImplementationVisitor_GenerateArrayLength_Lambda::torque_ctor_Lambda_ref_d8f7d(p_1, f);
            p_1
        }) as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_a0e70(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_fb98b(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_56fe5(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda;
        ({
            let p_1 = rt::operator_new(size_of::<ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda>())
                as *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda;
            ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda::torque_ctor_Lambda_ref_56632(p_1, f);
            p_1
        }) as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_a7bfe(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_56fe5(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_a0832(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const ImplementationVisitor_Visit_Lambda;
        rt::new_at(
            rt::operator_new(size_of::<ImplementationVisitor_Visit_Lambda>())
                as *mut ImplementationVisitor_Visit_Lambda,
            *f,
        ) as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_fe679(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_a0832(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_97ede(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503;
        ({
            let p_1 = rt::operator_new(size_of::<ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503>())
                as *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503;
            ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503::torque_ctor_Lambda_ref_c1a75(p_1, f);
            p_1
        }) as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_8977e(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_97ede(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_9f629(__s: *mut rt::c_void) {
        if !(__s as *mut ImplementationVisitor_GenerateArrayLength_Lambda).is_null() {
            ImplementationVisitor_GenerateArrayLength_Lambda::dtor(
                __s as *mut ImplementationVisitor_GenerateArrayLength_Lambda,
            );
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_e5660(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_9f629(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_973a6(__s: *mut rt::c_void) {
        if !(__s as *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda).is_null() {
            ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda::dtor(
                __s as *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda,
            );
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_4aae4(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_973a6(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_70971(__s: *mut rt::c_void) {
        if !(__s as *mut ImplementationVisitor_Visit_Lambda).is_null() {
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_71aa8(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_70971(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_55f93(__s: *mut rt::c_void) {
        if !(__s as *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503).is_null() {
            ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503::dtor(
                __s as *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503,
            );
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_3865b(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_55f93(p0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_0792c {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*mut LocationReference, *const __policy_storage)>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

impl rt::Destroy for __function___policy_func_fn_0792c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __function___policy_func_fn_0792c) { __function___policy_func_fn_0792c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_0650d {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *mut ostream)>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

impl rt::Destroy for __function___policy_func_fn_0650d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __function___policy_func_fn_0650d) { __function___policy_func_fn_0650d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_99882 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *mut ostream, usize, usize)>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

impl rt::Destroy for __function___policy_func_fn_99882 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __function___policy_func_fn_99882) { __function___policy_func_fn_99882::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_2f97e {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *mut Expression)>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

impl rt::Destroy for __function___policy_func_fn_2f97e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __function___policy_func_fn_2f97e) { __function___policy_func_fn_2f97e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_2a6a2 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *mut JsonValue)>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

impl rt::Destroy for __function___policy_func_fn_2a6a2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __function___policy_func_fn_2a6a2) { __function___policy_func_fn_2a6a2::dtor(this) }
}

impl __function___policy_func_fn_99882 {
    #[inline]
    pub unsafe fn __empty_func(p1: *const __policy_storage, p2: *mut ostream, p3: usize, p4: usize) {
        __Cr___throw_bad_function_call_60a50()
    }
}

impl __function___policy_func_fn_0792c {
    #[inline]
    pub unsafe fn __call_func_Lambda(ret: *mut LocationReference, __buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut ImplementationVisitor_GenerateArrayLength_Lambda;
        rt::ok!(__invoke_r_LocationReference_Lambda_ref(ret, func));
    }
}

impl __function___policy_func_fn_0650d {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ostream_ref_450_ddf0f(
        __buf: *const __policy_storage,
        __args: *mut ostream,
    ) {
        let func = *(*__buf).__large() as *mut ImplementationVisitor_Visit_Lambda;
        rt::ok!(__Cr___invoke_r_void_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_355_a01bb(func, __args));
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ostream_ref_450_04788(
        __buf: *const __policy_storage,
        __args: *mut ostream,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda;
        __Cr___invoke_r_void_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_355_4c756(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ostream_ref_450_351bf(
        __buf: *const __policy_storage,
        __args: *mut ostream,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519;
        __Cr___invoke_r_void_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_355_6bbdb(func, __args);
    }
}

impl __function___policy_func_fn_99882 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ostream_ref_usize_usize_45_e1bf6(
        __buf: *const __policy_storage,
        __args: *mut ostream,
        __args_3: usize,
        __args_4: usize,
    ) {
        let func = *(*__buf).__large() as *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda;
        __invoke_r_void_Lambda_ref_213f(func, __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ostream_ref_usize_usize_45_78b7f(
        __buf: *const __policy_storage,
        __args: *mut ostream,
        __args_3: usize,
        __args_4: usize,
    ) {
        let func = *(*__buf).__large() as *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503;
        __invoke_r_void_Lambda_ref_3361(func, __args, __args_3, __args_4);
    }
}

impl __function___policy_func_fn_2a6a2 {
    #[inline]
    pub unsafe fn __call_func_fn(__buf: *const __policy_storage, __args: *mut JsonValue) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Option<unsafe fn(*mut JsonValue)>;
        __invoke_r_void_fn_ref_JsonValue(*func, __args);
    }
}

impl __function___policy_func_fn_99882 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func),
            __policy_: __policy::__function___create_empty_3616a(),
        }
    }
}

impl __function___policy_func_fn_0792c {
    #[inline]
    pub unsafe fn ctor_Lambda_0(this: *mut Self, __f: *mut ImplementationVisitor_GenerateArrayLength_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_3616a();
        if __function___is_null_Lambda_Lambda_ref_100_d9c4d(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda);
        (*this).__policy_ = __policy::__function___create_Lambda_367_21b6b();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_2fa08)
            as *mut __function___use_small_storage_Lambda_2fa08 as *const false_type))
            .__Cr_to_bool_const_7d5b0()
        {
            let p_1 = &raw mut (*this).__buf_.__small as *mut ImplementationVisitor_GenerateArrayLength_Lambda;
            ImplementationVisitor_GenerateArrayLength_Lambda::torque_ctor_Lambda_ref_a469e(p_1, __f);
            p_1;
        } else {
            *(*this).__buf_.__large() = {
                let p_2 = rt::operator_new(size_of::<ImplementationVisitor_GenerateArrayLength_Lambda>())
                    as *mut ImplementationVisitor_GenerateArrayLength_Lambda;
                ImplementationVisitor_GenerateArrayLength_Lambda::torque_ctor_Lambda_ref_a469e(p_2, __f);
                p_2
            } as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_0650d {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_efdbe(
        this: *mut Self,
        __f: *mut ImplementationVisitor_Visit_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_3616a();
        if __function___is_null_Lambda_Lambda_ref_100_900b2(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_ostream_ref_450_ddf0f);
        (*this).__policy_ = __policy::__function___create_Lambda_367_37cd3();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_441d1)
            as *mut __function___use_small_storage_Lambda_441d1 as *const false_type))
            .__Cr_to_bool_const_7d5b0()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut ImplementationVisitor_Visit_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ImplementationVisitor_Visit_Lambda>())
                    as *mut ImplementationVisitor_Visit_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a8196(
        this: *mut Self,
        __f: *mut ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_3616a();
        if __function___is_null_Lambda_Lambda_ref_100_4adf7(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_ostream_ref_450_04788);
        (*this).__policy_ = __policy::__function___create_Lambda_367_8eb44();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_7110b)
            as *mut __function___use_small_storage_Lambda_7110b as *const true_type))
            .__Cr_to_bool_const_fffb3()
        {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda>())
                    as *mut ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_31a96(
        this: *mut Self,
        __f: *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_3616a();
        if __function___is_null_Lambda_Lambda_ref_100_36770(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_ostream_ref_450_351bf);
        (*this).__policy_ = __policy::__function___create_Lambda_367_cb741();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_d8b65)
            as *mut __function___use_small_storage_Lambda_d8b65 as *const true_type))
            .__Cr_to_bool_const_fffb3()
        {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519>())
                    as *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_99882 {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_ca53d(
        this: *mut Self,
        __f: *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_3616a();
        if __function___is_null_Lambda_Lambda_ref_100_796e8(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ostream_ref_usize_usize_45_e1bf6);
        (*this).__policy_ = __policy::__function___create_Lambda_367_a3586();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_df6e0)
            as *mut __function___use_small_storage_Lambda_df6e0 as *const false_type))
            .__Cr_to_bool_const_7d5b0()
        {
            let p_1 =
                &raw mut (*this).__buf_.__small as *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda;
            ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda::torque_ctor_Lambda_ref_057d2(p_1, __f);
            p_1;
        } else {
            *(*this).__buf_.__large() = {
                let p_2 = rt::operator_new(size_of::<ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda>())
                    as *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda;
                ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda::torque_ctor_Lambda_ref_057d2(p_2, __f);
                p_2
            } as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b515f(
        this: *mut Self,
        __f: *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_3616a();
        if __function___is_null_Lambda_Lambda_ref_100_f2477(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ostream_ref_usize_usize_45_78b7f);
        (*this).__policy_ = __policy::__function___create_Lambda_367_6c7cf();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_47cce)
            as *mut __function___use_small_storage_Lambda_47cce as *const false_type))
            .__Cr_to_bool_const_7d5b0()
        {
            let p_1 = &raw mut (*this).__buf_.__small
                as *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503;
            ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503::torque_ctor_Lambda_ref_39dc0(p_1, __f);
            p_1;
        } else {
            *(*this).__buf_.__large() = {
                let p_2 =
                    rt::operator_new(size_of::<ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503>())
                        as *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503;
                ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503::torque_ctor_Lambda_ref_39dc0(
                    p_2, __f,
                );
                p_2
            } as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_2a6a2 {
    #[inline]
    pub unsafe fn ctor_fn_0(this: *mut Self, __f: Option<unsafe fn(*mut JsonValue)>) {
        (*this).__policy_ = __policy::__function___create_empty_3616a();
        if __is_null_fn(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_fn);
        (*this).__policy_ = __policy::__function___create_fn_367_5b108();
        if (*(&mut rt::zeroed!(__use_small_storage_fn) as *mut __use_small_storage_fn as *const true_type))
            .__Cr_to_bool_const_fffb3()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Option<unsafe fn(*mut JsonValue)>, __f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(*mut JsonValue)>>())
                    as *mut Option<unsafe fn(*mut JsonValue)>,
                __f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_0792c {
    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_8e709(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_2f97e {
    #[inline]
    pub unsafe fn new(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_2a6a2 {
    #[inline]
    pub unsafe fn new(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_0792c {
    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_849c8(__f: *mut Self) -> Self {
        let this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__destroy.is_some() {
            (*__f).__policy_ = __policy::__function___create_empty_3616a();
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
}

impl __function___policy_func_fn_0650d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_99882 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_2f97e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_2a6a2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_99882 {
    #[inline]
    pub unsafe fn op_assign___policy_func_fn_ref(this: *mut Self, __f: *mut Self) -> *mut Self {
        Self::op_assign(this, std::ptr::null_mut::<rt::c_void>());
        (*this).__buf_ = (*__f).__buf_;
        (*this).__func_ = (*__f).__func_;
        (*this).__policy_ = (*__f).__policy_;
        (*__f).__policy_ = __policy::__function___create_empty_3616a();
        (*__f).__func_ = None;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy_;
        (*this).__policy_ = __policy::__function___create_empty_3616a();
        (*this).__func_ = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_0792c {
    #[inline]
    pub unsafe fn call(ret: *mut LocationReference, this: *const Self) {
        rt::ok!(rt::known((*this).__func_)(ret, &raw const (*this).__buf_));
    }
}

impl __function___policy_func_fn_0650d {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut ostream) {
        rt::ok!(rt::known((*this).__func_)(&raw const (*this).__buf_, __args));
    }
}

impl __function___policy_func_fn_99882 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut ostream, __args_2: usize, __args_3: usize) {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2, __args_3);
    }
}

impl __function___policy_func_fn_2f97e {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut Expression) {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args);
    }
}

impl __function___policy_func_fn_2a6a2 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut JsonValue) {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args);
    }
}

impl __function___policy_func_fn_0650d {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !(*(*this).__policy_).__is_null }
}

impl __function___policy_func_fn_99882 {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !(*(*this).__policy_).__is_null }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_c4f1c {
    pub __f_: __function___policy_func_fn_0792c,
}

impl rt::Destroy for __Cr_function_fn_c4f1c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_c4f1c) { __Cr_function_fn_c4f1c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_43edc {
    pub __f_: __function___policy_func_fn_0650d,
}

impl rt::Destroy for __Cr_function_fn_43edc {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_43edc) { __Cr_function_fn_43edc::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_be217 {
    pub __f_: __function___policy_func_fn_99882,
}

impl rt::Destroy for __Cr_function_fn_be217 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_be217) { __Cr_function_fn_be217::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_083e4 {
    pub __f_: __function___policy_func_fn_2f97e,
}

impl rt::Destroy for __Cr_function_fn_083e4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_083e4) { __Cr_function_fn_083e4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_b67cf {
    pub __f_: __function___policy_func_fn_2a6a2,
}

impl rt::Destroy for __Cr_function_fn_b67cf {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_b67cf) { __Cr_function_fn_b67cf::dtor(this) }
}

impl __Cr_function_fn_be217 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __f_: __function___policy_func_fn_99882::new() } }
}

impl __Cr_function_fn_c4f1c {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_842cc(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_0792c::__function_new___policy_func_fn_ref_8e709(&raw const (*p1).__f_),
        }
    }
}

impl __Cr_function_fn_083e4 {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self { __f_: __function___policy_func_fn_2f97e::new(&raw const (*p1).__f_) }
    }
}

impl __Cr_function_fn_b67cf {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self { __f_: __function___policy_func_fn_2a6a2::new(&raw const (*p1).__f_) }
    }
}

impl __Cr_function_fn_c4f1c {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_dcadf(p1: *mut Self) -> Self {
        Self { __f_: __function___policy_func_fn_0792c::__function_new___policy_func_fn_ref_849c8(&raw mut (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn ctor_Lambda_void(this: *mut Self, __f: *mut ImplementationVisitor_GenerateArrayLength_Lambda) {
        __function___policy_func_fn_0792c::ctor_Lambda_0(&raw mut (*this).__f_, __f);
    }
}

impl __Cr_function_fn_43edc {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d9457(this: *mut Self, mut __f: ImplementationVisitor_Visit_Lambda) {
        __function___policy_func_fn_0650d::__function_ctor_Lambda_0_Lambda_ref_460_efdbe(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_dacea(
        this: *mut Self,
        mut __f: ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda,
    ) {
        __function___policy_func_fn_0650d::__function_ctor_Lambda_0_Lambda_ref_460_a8196(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d27a8(
        this: *mut Self,
        mut __f: ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519,
    ) {
        __function___policy_func_fn_0650d::__function_ctor_Lambda_0_Lambda_ref_460_31a96(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_be217 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2240d(
        this: *mut Self,
        __f: *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda,
    ) {
        __function___policy_func_fn_99882::__function_ctor_Lambda_0_Lambda_ref_460_ca53d(&raw mut (*this).__f_, __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2f1cb(
        this: *mut Self,
        __f: *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503,
    ) {
        __function___policy_func_fn_99882::__function_ctor_Lambda_0_Lambda_ref_460_b515f(&raw mut (*this).__f_, __f);
    }
}

impl __Cr_function_fn_b67cf {
    #[inline]
    pub unsafe fn ctor_fn_void(this: *mut Self, __f: Option<unsafe fn(*mut JsonValue)>) {
        __function___policy_func_fn_2a6a2::ctor_fn_0(&raw mut (*this).__f_, __f);
    }
}

impl __Cr_function_fn_be217 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __f: *mut Self) -> *mut Self {
        __function___policy_func_fn_99882::op_assign___policy_func_fn_ref(&raw mut (*this).__f_, &raw mut (*__f).__f_);
        this
    }
}

impl __Cr_function_fn_c4f1c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_0792c::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_43edc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_0650d::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_be217 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_99882::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_083e4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_2f97e::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_b67cf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_2a6a2::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_43edc {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __function___policy_func_fn_0650d::to_bool(&raw const (*this).__f_)
    }
}

impl __Cr_function_fn_be217 {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __function___policy_func_fn_99882::to_bool(&raw const (*this).__f_)
    }
}

impl __Cr_function_fn_c4f1c {
    #[inline]
    pub unsafe fn call(ret: *mut LocationReference, this: *const Self) {
        rt::ok!(__function___policy_func_fn_0792c::call(ret, &raw const (*this).__f_));
    }
}

impl __Cr_function_fn_43edc {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut ostream) {
        rt::ok!(__function___policy_func_fn_0650d::call(&raw const (*this).__f_, __args));
    }
}

impl __Cr_function_fn_be217 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut ostream, __args_2: usize, __args_3: usize) {
        __function___policy_func_fn_99882::call(&raw const (*this).__f_, __args, __args_2, __args_3);
    }
}

impl __Cr_function_fn_083e4 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut Expression) {
        __function___policy_func_fn_2f97e::call(&raw const (*this).__f_, __args);
    }
}

impl __Cr_function_fn_b67cf {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut JsonValue) {
        __function___policy_func_fn_2a6a2::call(&raw const (*this).__f_, __args);
    }
}
