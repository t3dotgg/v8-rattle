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

use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_value::Value;
use crate::lib::__functional::function::{
    __Cr_function_703b7, __Cr_function_7c2b3, __Cr_function_8eaa9, __Cr_function_fn_101aa, __Cr_function_fn_83bf0,
    __function___policy_func_fn_09693, __function___policy_func_fn_29f0b, __function___policy_func_fn_c08a7,
    __function___policy_func_fn_e53eb, __is_null, __policy, __policy_func, __policy_storage,
};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::node::Node;
use crate::src::handles::handles::Handle;
use crate::src::objects::code::Code;
use crate::src::zone::zone::Zone;
use crate::test_::common::code_assembler_tester::{
    CodeAssemblerTester_ctor_Lambda_27, CodeAssemblerTester_ctor_Lambda_28, CodeAssemblerTester_ctor_Lambda_29,
    CodeAssemblerTester_ctor_Lambda_49, CodeAssemblerTester_ctor_Lambda_50, CodeAssemblerTester_ctor_Lambda_51,
};
use crate::test_::shared::copies::lib::__type_traits::invoke::{
    __invoke_r_3325, __invoke_r_eb87, __invoke_r_void_Lambda_ref_825d, __invoke_r_void_Lambda_ref_9ccd,
};

impl __function___policy_func_fn_29f0b {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Zone_ptr_450_5091a(
        __buf: *const __policy_storage,
        __args: *mut Zone,
    ) -> *mut CallDescriptor {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeAssemblerTester_ctor_Lambda_29;
        __invoke_r_3325(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Zone_ptr_450_385c1(
        __buf: *const __policy_storage,
        __args: *mut Zone,
    ) -> *mut CallDescriptor {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeAssemblerTester_ctor_Lambda_51;
        __invoke_r_eb87(func, __args)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_91393(
        this: *mut Self,
        __f: *mut CodeAssemblerTester_ctor_Lambda_29,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const CodeAssemblerTester_ctor_Lambda_29>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Zone_ptr_450_5091a);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut CodeAssemblerTester_ctor_Lambda_29, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeAssemblerTester_ctor_Lambda_29>())
                    as *mut CodeAssemblerTester_ctor_Lambda_29,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_30582(
        this: *mut Self,
        __f: *mut CodeAssemblerTester_ctor_Lambda_51,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const CodeAssemblerTester_ctor_Lambda_51>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Zone_ptr_450_385c1);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut CodeAssemblerTester_ctor_Lambda_51, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeAssemblerTester_ctor_Lambda_51>())
                    as *mut CodeAssemblerTester_ctor_Lambda_51,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_c08a7 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Builtin_Handle_Code_ref_45_fe086(
        __buf: *const __policy_storage,
        __args: Builtin,
        __args_3: Handle<Code>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeAssemblerTester_ctor_Lambda_28;
        __invoke_r_void_Lambda_ref_9ccd(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Builtin_Handle_Code_ref_45_121f0(
        p0: *const __policy_storage,
        p1: Builtin,
        p2: *mut Handle<Code>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Builtin_Handle_Code_ref_45_fe086(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Builtin_Handle_Code_ref_45_3ff4c(
        __buf: *const __policy_storage,
        __args: Builtin,
        __args_3: Handle<Code>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeAssemblerTester_ctor_Lambda_50;
        __invoke_r_void_Lambda_ref_825d(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Builtin_Handle_Code_ref_45_41b50(
        p0: *const __policy_storage,
        p1: Builtin,
        p2: *mut Handle<Code>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Builtin_Handle_Code_ref_45_3ff4c(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_53062(
        this: *mut Self,
        __f: *mut CodeAssemblerTester_ctor_Lambda_28,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const CodeAssemblerTester_ctor_Lambda_28>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Builtin_Handle_Code_ref_45_121f0);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut CodeAssemblerTester_ctor_Lambda_28, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeAssemblerTester_ctor_Lambda_28>())
                    as *mut CodeAssemblerTester_ctor_Lambda_28,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_0553a(
        this: *mut Self,
        __f: *mut CodeAssemblerTester_ctor_Lambda_50,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const CodeAssemblerTester_ctor_Lambda_50>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Builtin_Handle_Code_ref_45_41b50);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut CodeAssemblerTester_ctor_Lambda_50, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeAssemblerTester_ctor_Lambda_50>())
                    as *mut CodeAssemblerTester_ctor_Lambda_50,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_CodeAssemblerState_ptr_450_7992f(
        __buf: *const __policy_storage,
        __args: *mut CodeAssemblerState,
    ) {
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_CodeAssemblerState_ptr_450_7f5ab(
        __buf: *const __policy_storage,
        __args: *mut CodeAssemblerState,
    ) {
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b01e7(
        this: *mut Self,
        __f: *mut CodeAssemblerTester_ctor_Lambda_27,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const CodeAssemblerTester_ctor_Lambda_27>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_CodeAssemblerState_ptr_450_7992f);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut CodeAssemblerTester_ctor_Lambda_27;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<CodeAssemblerTester_ctor_Lambda_27>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a9e88(
        this: *mut Self,
        __f: *mut CodeAssemblerTester_ctor_Lambda_49,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const CodeAssemblerTester_ctor_Lambda_49>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_CodeAssemblerState_ptr_450_7f5ab);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut CodeAssemblerTester_ctor_Lambda_49;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<CodeAssemblerTester_ctor_Lambda_49>());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> usize> {
    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_cbeaf(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_09693 {
    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_62c01(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_18485(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Node)> {
    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_f166c(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_df8fa(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_e53eb {
    #[inline]
    pub unsafe fn __function_dtor_0d9df(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl rt::Destroy for __Cr_function_7c2b3<MaybeLocal<Value>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_7c2b3<MaybeLocal<Value>>) {
        __Cr_function_7c2b3::<MaybeLocal<Value>>::__Cr_dtor_b3582(this)
    }
}

impl rt::Destroy for __Cr_function_fn_83bf0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_83bf0) { __Cr_function_fn_83bf0::__Cr_dtor_7c992(this) }
}

impl rt::Destroy for __Cr_function_703b7<*const __policy_storage, *const Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_703b7<*const __policy_storage, *const Node>) {
        __Cr_function_703b7::<*const __policy_storage, *const Node>::__Cr_dtor_fdcd5(this)
    }
}

impl __Cr_function_7c2b3<usize> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_67fe9(p1: *const Self) -> Self {
        Self {
            __f_:
                __policy_func::<unsafe fn(*const __policy_storage) -> usize>::__function_new___policy_func_fn_ref_cbeaf(
                    &raw const (*p1).__f_,
                ),
        }
    }
}

impl __Cr_function_fn_83bf0 {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_5d366(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_09693::__function_new___policy_func_fn_ref_62c01(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7c992(this: *mut Self) {
        __function___policy_func_fn_09693::__function_dtor_18485(&raw mut (*this).__f_);
    }
}

impl __Cr_function_703b7<*const __policy_storage, *const Node> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_e8118(p1: *const Self) -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage, *const Node)>::__function_new___policy_func_fn_ref_f166c(&raw const (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fdcd5(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, *const Node)>::__function_dtor_df8fa(&raw mut (*this).__f_);
    }
}

impl __Cr_function_8eaa9<*mut Zone, *mut CallDescriptor> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_ad980(this: *mut Self, mut __f: CodeAssemblerTester_ctor_Lambda_29) {
        __function___policy_func_fn_29f0b::__function_ctor_Lambda_0_Lambda_ref_460_91393(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_82112(this: *mut Self, mut __f: CodeAssemblerTester_ctor_Lambda_51) {
        __function___policy_func_fn_29f0b::__function_ctor_Lambda_0_Lambda_ref_460_30582(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_101aa {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_eae3b(this: *mut Self, mut __f: CodeAssemblerTester_ctor_Lambda_28) {
        __function___policy_func_fn_c08a7::__function_ctor_Lambda_0_Lambda_ref_460_53062(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_84c70(this: *mut Self, mut __f: CodeAssemblerTester_ctor_Lambda_50) {
        __function___policy_func_fn_c08a7::__function_ctor_Lambda_0_Lambda_ref_460_0553a(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_dc8db(this: *mut Self, mut __f: CodeAssemblerTester_ctor_Lambda_27) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)>::__function_ctor_Lambda_0_Lambda_ref_460_b01e7(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_b06bc(this: *mut Self, mut __f: CodeAssemblerTester_ctor_Lambda_49) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)>::__function_ctor_Lambda_0_Lambda_ref_460_a9e88(&raw mut (*this).__f_, &raw mut __f);
    }
}

impl __Cr_function_7c2b3<MaybeLocal<Value>> {
    #[inline]
    pub unsafe fn __Cr_dtor_b3582(this: *mut Self) {
        __function___policy_func_fn_e53eb::__function_dtor_0d9df(&raw mut (*this).__f_);
    }
}
