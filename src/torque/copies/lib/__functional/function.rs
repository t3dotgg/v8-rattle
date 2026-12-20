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

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__functional::function::{
    __Cr___throw_bad_function_call_60a50, __Cr_function_703b7, __Cr_function_fn_be217,
    __function___is_null_fn_105_b7f43, __function___policy_func_fn_99882, __is_null, __policy, __policy_func,
    __policy_storage,
};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::typeinfo::type_info;
use crate::src::torque::ast::Expression;
use crate::src::torque::copies::builtin::fn_TYPE_INFO;
use crate::src::torque::copies::lib::__type_traits::invoke::{
    __Cr___invoke_r_void_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_355_8e48b,
    __Cr___invoke_r_void_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_355_b466c,
    __Cr___invoke_r_void_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_355_cf8a1,
    __invoke_r_LocationReference_Lambda_ref, __invoke_r_void_Lambda_ref_61be, __invoke_r_void_Lambda_ref_a515,
    __invoke_r_void_fn_ref_JsonValue,
};
use crate::src::torque::implementation_visitor::{
    ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda, ImplementationVisitor_GenerateArrayLength_Lambda,
    ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519,
    ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4535,
    ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda, ImplementationVisitor_Visit_Lambda,
    Lambda_TYPE_INFO_26d87, Lambda_TYPE_INFO_2936b, Lambda_TYPE_INFO_51f16, Lambda_TYPE_INFO_cf236,
    Lambda_TYPE_INFO_e30a7, Lambda_TYPE_INFO_e71f1, LocationReference,
};
use crate::src::torque::ls::json::JsonValue;

impl __policy {
    /// Returns a pointer to a static policy object suitable for the functor
    /// type.
    #[inline]
    pub unsafe fn __function___create_Lambda_367_da7cc() -> *const Self {
        __function___policy___create_Lambda___policy_381_7643b.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_0279d() -> *const Self {
        __function___policy___create_Lambda___policy_381_9977a.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_f5e01() -> *const Self {
        __function___policy___create_Lambda___policy_381_8cca9.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_7525f() -> *const Self {
        __function___policy___create_Lambda___policy_369_c4f41.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_317a9() -> *const Self {
        __function___policy___create_Lambda___policy_381_89a16.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_55781() -> *const Self {
        __function___policy___create_Lambda___policy_369_bf2ba.p()
    }

    #[inline]
    pub unsafe fn __create_fn() -> *const Self { __policy___create_fn___policy.p() }
}

pub static __function___policy___create_Lambda___policy_369_c4f41: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: None,
    __destroy: None,
    __is_null: false,
    __type_info: Lambda_TYPE_INFO_e71f1.p() as *const type_info,
});

pub static __policy___create_fn___policy: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: None,
    __destroy: None,
    __is_null: false,
    __type_info: fn_TYPE_INFO.p() as *const type_info,
});

pub static __function___policy___create_Lambda___policy_369_bf2ba: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: None,
    __destroy: None,
    __is_null: false,
    __type_info: Lambda_TYPE_INFO_e30a7.p() as *const type_info,
});

pub static __function___policy___create_Lambda___policy_381_9977a: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_fbf86),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_fad13),
    __is_null: false,
    __type_info: Lambda_TYPE_INFO_cf236.p() as *const type_info,
});

pub static __function___policy___create_Lambda___policy_381_7643b: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_61545),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_e0cc9),
    __is_null: false,
    __type_info: Lambda_TYPE_INFO_2936b.p() as *const type_info,
});

pub static __function___policy___create_Lambda___policy_381_8cca9: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_4f9c6),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_112bc),
    __is_null: false,
    __type_info: Lambda_TYPE_INFO_26d87.p() as *const type_info,
});

pub static __function___policy___create_Lambda___policy_381_89a16: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_db344),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_5c0fa),
    __is_null: false,
    __type_info: Lambda_TYPE_INFO_51f16.p() as *const type_info,
});

impl __policy {
    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_891f7(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const ImplementationVisitor_GenerateArrayLength_Lambda;
        ({
            let p_1 = rt::operator_new(size_of::<ImplementationVisitor_GenerateArrayLength_Lambda>())
                as *mut ImplementationVisitor_GenerateArrayLength_Lambda;
            ImplementationVisitor_GenerateArrayLength_Lambda::torque_ctor_Lambda_ref_cb5d4(p_1, f);
            p_1
        }) as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_61545(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_891f7(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_c201b(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda;
        ({
            let p_1 = rt::operator_new(size_of::<ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda>())
                as *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda;
            ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda::torque_ctor_Lambda_ref_0d1dd(p_1, f);
            p_1
        }) as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_fbf86(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_c201b(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_4f9c6(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<ImplementationVisitor_Visit_Lambda>(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_9fb2e(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519;
        ({
            let p_1 = rt::operator_new(size_of::<ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519>())
                as *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519;
            ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519::torque_ctor_Lambda_ref_91b85(p_1, f);
            p_1
        }) as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_db344(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_9fb2e(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_cc113(__s: *mut rt::c_void) {
        if !(__s as *mut ImplementationVisitor_GenerateArrayLength_Lambda).is_null() {
            ImplementationVisitor_GenerateArrayLength_Lambda::dtor(
                __s as *mut ImplementationVisitor_GenerateArrayLength_Lambda,
            );
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_e0cc9(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_cc113(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_fd56c(__s: *mut rt::c_void) {
        if !(__s as *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda).is_null() {
            ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda::dtor(
                __s as *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda,
            );
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_fad13(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_fd56c(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_112bc(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<ImplementationVisitor_Visit_Lambda>(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_1fdad(__s: *mut rt::c_void) {
        if !(__s as *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519).is_null() {
            ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519::dtor(
                __s as *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519,
            );
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_5c0fa(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_1fdad(p0)
    }
}

impl rt::Destroy for __policy_func<unsafe fn(*mut LocationReference, *const __policy_storage)> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __policy_func<unsafe fn(*mut LocationReference, *const __policy_storage)>) {
        __policy_func::<unsafe fn(*mut LocationReference, *const __policy_storage)>::__function_dtor_cd8ba(this)
    }
}

impl rt::Destroy for __policy_func<unsafe fn(*const __policy_storage, *mut ostream)> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __policy_func<unsafe fn(*const __policy_storage, *mut ostream)>) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut ostream)>::__function_dtor_08ded(this)
    }
}

impl rt::Destroy for __function___policy_func_fn_99882 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __function___policy_func_fn_99882) {
        __function___policy_func_fn_99882::__function_dtor_68a5b(this)
    }
}

impl rt::Destroy for __policy_func<unsafe fn(*const __policy_storage, *mut Expression)> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __policy_func<unsafe fn(*const __policy_storage, *mut Expression)>) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut Expression)>::__function_dtor_08362(this)
    }
}

impl rt::Destroy for __policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)>) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut JsonValue)>::__function_dtor_13bcd(this)
    }
}

impl __function___policy_func_fn_99882 {
    #[inline]
    pub unsafe fn __empty_func_ostream_ref(p1: *const __policy_storage, p2: *mut ostream, p3: usize, p4: usize) {
        __Cr___throw_bad_function_call_60a50()
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ostream_ref_usize_usize_45_18485(
        __buf: *const __policy_storage,
        __args: *mut ostream,
        __args_3: usize,
        __args_4: usize,
    ) {
        let func = *(*__buf).__large() as *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda;
        __invoke_r_void_Lambda_ref_a515(func, __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ostream_ref_usize_usize_45_e9a3a(
        __buf: *const __policy_storage,
        __args: *mut ostream,
        __args_3: usize,
        __args_4: usize,
    ) {
        let func = *(*__buf).__large() as *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519;
        __invoke_r_void_Lambda_ref_61be(func, __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __function_new_bdbda() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func_ostream_ref),
            __policy_: __policy::__function___create_empty_3616a(),
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_db7d4(
        this: *mut Self,
        __f: *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_3616a();
        if __is_null::<*const ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ostream_ref_usize_usize_45_18485);
        (*this).__policy_ = __policy::__function___create_Lambda_367_0279d();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            let p_1 =
                &raw mut (*this).__buf_.__small as *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda;
            ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda::torque_ctor_Lambda_ref_084cf(p_1, __f);
        } else {
            *(*this).__buf_.__large() = {
                let p_2 = rt::operator_new(size_of::<ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda>())
                    as *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda;

                ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda::torque_ctor_Lambda_ref_084cf(p_2, __f);
                p_2
            } as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f3040(
        this: *mut Self,
        __f: *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_3616a();
        if __is_null::<*const ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ostream_ref_usize_usize_45_e9a3a);
        (*this).__policy_ = __policy::__function___create_Lambda_367_317a9();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            let p_1 = &raw mut (*this).__buf_.__small
                as *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519;
            ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519::torque_ctor_Lambda_ref_f3768(p_1, __f);
        } else {
            *(*this).__buf_.__large() = {
                let p_2 =
                    rt::operator_new(size_of::<ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519>())
                        as *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519;

                ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519::torque_ctor_Lambda_ref_f3768(
                    p_2, __f,
                );
                p_2
            } as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_68a5b(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }

    #[inline]
    pub unsafe fn __function_op_assign___policy_func_fn_ref_58630(this: *mut Self, __f: *mut Self) -> *mut Self {
        Self::__function_op_assign_mutrtcvoid_701f6(this, std::ptr::null_mut::<rt::c_void>());
        (*this).__buf_ = (*__f).__buf_;
        (*this).__func_ = (*__f).__func_;
        (*this).__policy_ = (*__f).__policy_;
        (*__f).__policy_ = __policy::__function___create_empty_3616a();
        (*__f).__func_ = None;
        this
    }

    #[inline]
    pub unsafe fn __function_op_assign_mutrtcvoid_701f6(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy_;
        (*this).__policy_ = __policy::__function___create_empty_3616a();
        (*this).__func_ = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf_.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut LocationReference, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_de4a1(
        ret: *mut LocationReference,
        __buf: *const __policy_storage,
    ) {
        let func = *(*__buf).__large() as *mut ImplementationVisitor_GenerateArrayLength_Lambda;
        rt::ok!(__invoke_r_LocationReference_Lambda_ref(ret, func));
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_da9ea(
        this: *mut Self,
        __f: *mut ImplementationVisitor_GenerateArrayLength_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_3616a();
        if __is_null::<*const ImplementationVisitor_GenerateArrayLength_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_de4a1);
        (*this).__policy_ = __policy::__function___create_Lambda_367_da7cc();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            let p_1 = &raw mut (*this).__buf_.__small as *mut ImplementationVisitor_GenerateArrayLength_Lambda;
            ImplementationVisitor_GenerateArrayLength_Lambda::torque_ctor_Lambda_ref_7093e(p_1, __f);
        } else {
            *(*this).__buf_.__large() = {
                let p_2 = rt::operator_new(size_of::<ImplementationVisitor_GenerateArrayLength_Lambda>())
                    as *mut ImplementationVisitor_GenerateArrayLength_Lambda;

                ImplementationVisitor_GenerateArrayLength_Lambda::torque_ctor_Lambda_ref_7093e(p_2, __f);
                p_2
            } as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_8e709(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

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
    pub unsafe fn __function_dtor_cd8ba(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }

    #[inline]
    pub unsafe fn __function_call_const_db354(ret: *mut LocationReference, this: *const Self) {
        rt::ok!(rt::known((*this).__func_)(ret, &raw const (*this).__buf_));
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut ostream)> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ostream_ref_450_504e9(
        __buf: *const __policy_storage,
        __args: *mut ostream,
    ) {
        let func = *(*__buf).__large() as *mut ImplementationVisitor_Visit_Lambda;
        rt::ok!(__Cr___invoke_r_void_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_355_8e48b(func, __args));
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ostream_ref_450_9c9fb(
        __buf: *const __policy_storage,
        __args: *mut ostream,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda;
        __Cr___invoke_r_void_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_355_b466c(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ostream_ref_450_92ea1(
        __buf: *const __policy_storage,
        __args: *mut ostream,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4535;
        __Cr___invoke_r_void_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_355_cf8a1(func, __args);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_781de(
        this: *mut Self,
        __f: *mut ImplementationVisitor_Visit_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_3616a();
        if __is_null::<*const ImplementationVisitor_Visit_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_ostream_ref_450_504e9);
        (*this).__policy_ = __policy::__function___create_Lambda_367_f5e01();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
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
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_6035a(
        this: *mut Self,
        __f: *mut ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_3616a();
        if __is_null::<*const ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_ostream_ref_450_9c9fb);
        (*this).__policy_ = __policy::__function___create_Lambda_367_7525f();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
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
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b337f(
        this: *mut Self,
        __f: *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4535,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_3616a();
        if __is_null::<*const ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4535>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_ostream_ref_450_92ea1);
        (*this).__policy_ = __policy::__function___create_Lambda_367_55781();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4535,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4535>())
                    as *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4535,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_08ded(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }

    #[inline]
    pub unsafe fn call_ostream_ref(this: *const Self, __args: *mut ostream) {
        rt::ok!(rt::known((*this).__func_)(&raw const (*this).__buf_, __args));
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)> {
    #[inline]
    pub unsafe fn __call_func_fn_JsonValue_ref(__buf: *const __policy_storage, __args: *mut JsonValue) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Option<unsafe fn(*mut JsonValue)>;
        __invoke_r_void_fn_ref_JsonValue(*func, __args);
    }

    #[inline]
    pub unsafe fn __function_ctor_fn_0_fn_ref_460_2d0de(this: *mut Self, __f: Option<unsafe fn(*mut JsonValue)>) {
        (*this).__policy_ = __policy::__function___create_empty_3616a();
        if __function___is_null_fn_105_b7f43::<JsonValue>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_fn_JsonValue_ref);
        (*this).__policy_ = __policy::__create_fn();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Option<unsafe fn(*mut JsonValue)>, __f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(*mut JsonValue)>>())
                    as *mut Option<unsafe fn(*mut JsonValue)>,
                __f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_f0ba4(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_13bcd(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Expression)> {
    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_0ca2f(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_08362(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl rt::Destroy for __Cr_function_703b7<*mut LocationReference, *const __policy_storage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_703b7<*mut LocationReference, *const __policy_storage>) {
        __Cr_function_703b7::<*mut LocationReference, *const __policy_storage>::__Cr_dtor_534b0(this)
    }
}

impl rt::Destroy for __Cr_function_703b7<*const __policy_storage, *mut ostream> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_703b7<*const __policy_storage, *mut ostream>) {
        __Cr_function_703b7::<*const __policy_storage, *mut ostream>::__Cr_dtor_03192(this)
    }
}

impl rt::Destroy for __Cr_function_fn_be217 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_be217) { __Cr_function_fn_be217::__Cr_dtor_f8eff(this) }
}

impl rt::Destroy for __Cr_function_703b7<*const __policy_storage, *mut Expression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_703b7<*const __policy_storage, *mut Expression>) {
        __Cr_function_703b7::<*const __policy_storage, *mut Expression>::__Cr_dtor_06e52(this)
    }
}

impl rt::Destroy for __Cr_function_703b7<*const __policy_storage, *mut JsonValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_703b7<*const __policy_storage, *mut JsonValue>) {
        __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_dtor_a2667(this)
    }
}

impl __Cr_function_fn_be217 {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn new() -> Self { Self { __f_: __function___policy_func_fn_99882::__function_new_bdbda() } }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_da9db(
        this: *mut Self,
        __f: *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda,
    ) {
        __function___policy_func_fn_99882::__function_ctor_Lambda_0_Lambda_ref_460_db7d4(&raw mut (*this).__f_, __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_98390(
        this: *mut Self,
        __f: *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519,
    ) {
        __function___policy_func_fn_99882::__function_ctor_Lambda_0_Lambda_ref_460_f3040(&raw mut (*this).__f_, __f);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __f: *mut Self) -> *mut Self {
        __function___policy_func_fn_99882::__function_op_assign___policy_func_fn_ref_58630(
            &raw mut (*this).__f_,
            &raw mut (*__f).__f_,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f8eff(this: *mut Self) {
        __function___policy_func_fn_99882::__function_dtor_68a5b(&raw mut (*this).__f_);
    }
}

impl __Cr_function_703b7<*mut LocationReference, *const __policy_storage> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_842cc(p1: *const Self) -> Self {
        Self { __f_: __policy_func::<unsafe fn(*mut LocationReference, *const __policy_storage)>::__function_new___policy_func_fn_ref_8e709(&raw const (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_dcadf(p1: *mut Self) -> Self {
        Self { __f_: __policy_func::<unsafe fn(*mut LocationReference, *const __policy_storage)>::__function_new___policy_func_fn_ref_849c8(&raw mut (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_56b7d(
        this: *mut Self,
        __f: *mut ImplementationVisitor_GenerateArrayLength_Lambda,
    ) {
        __policy_func::<unsafe fn(*mut LocationReference, *const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_da9ea(&raw mut (*this).__f_, __f);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_534b0(this: *mut Self) {
        __policy_func::<unsafe fn(*mut LocationReference, *const __policy_storage)>::__function_dtor_cd8ba(
            &raw mut (*this).__f_,
        );
    }

    /// function invocation:
    #[inline]
    pub unsafe fn __Cr_call_const_3eebf(ret: *mut LocationReference, this: *const Self) {
        rt::ok!(
            __policy_func::<unsafe fn(*mut LocationReference, *const __policy_storage)>::__function_call_const_db354(
                ret,
                &raw const (*this).__f_
            )
        );
    }
}

impl __Cr_function_703b7<*const __policy_storage, *mut Expression> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_dd096(p1: *const Self) -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage, *mut Expression)>::__function_new___policy_func_fn_ref_0ca2f(&raw const (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_06e52(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut Expression)>::__function_dtor_08362(
            &raw mut (*this).__f_,
        );
    }
}

impl __Cr_function_703b7<*const __policy_storage, *mut JsonValue> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_6707f(p1: *const Self) -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage, *mut JsonValue)>::__function_new___policy_func_fn_ref_f0ba4(&raw const (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_fn_void_fn_647_1b380(this: *mut Self, __f: Option<unsafe fn(*mut JsonValue)>) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut JsonValue)>::__function_ctor_fn_0_fn_ref_460_2d0de(
            &raw mut (*this).__f_,
            __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a2667(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut JsonValue)>::__function_dtor_13bcd(
            &raw mut (*this).__f_,
        );
    }
}

impl __Cr_function_703b7<*const __policy_storage, *mut ostream> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_68128(this: *mut Self, mut __f: ImplementationVisitor_Visit_Lambda) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut ostream)>::__function_ctor_Lambda_0_Lambda_ref_460_781de(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_6d52b(
        this: *mut Self,
        mut __f: ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut ostream)>::__function_ctor_Lambda_0_Lambda_ref_460_6035a(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_5feba(
        this: *mut Self,
        mut __f: ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4535,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut ostream)>::__function_ctor_Lambda_0_Lambda_ref_460_b337f(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_03192(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut ostream)>::__function_dtor_08ded(&raw mut (*this).__f_);
    }

    #[inline]
    pub unsafe fn call_ostream_ref(this: *const Self, __args: *mut ostream) {
        rt::ok!(__policy_func::<unsafe fn(*const __policy_storage, *mut ostream)>::call_ostream_ref(
            &raw const (*this).__f_,
            __args
        ));
    }
}
