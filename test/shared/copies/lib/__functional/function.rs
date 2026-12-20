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
use crate::lib::__type_traits::integral_constant::true_type;
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObserver_Observation, ObservableNodeState};
use crate::src::copies::lib::__functional::function::{
    __Cr_function_fn_101aa, __Cr_function_fn_3bd7d, __Cr_function_fn_44e11, __Cr_function_fn_915f7,
    __Cr_function_fn_c1780, __function___policy_func_fn_29f0b, __function___policy_func_fn_54a6b,
    __function___policy_func_fn_67a5d, __function___policy_func_fn_c08a7, __function___policy_func_fn_e53eb,
};
use crate::src::handles::handles::Handle_Code;
use crate::src::zone::zone::Zone;
use crate::test_::common::code_assembler_tester::{
    CodeAssemblerTester_ctor_Lambda_27, CodeAssemblerTester_ctor_Lambda_28, CodeAssemblerTester_ctor_Lambda_29,
    CodeAssemblerTester_ctor_Lambda_49, CodeAssemblerTester_ctor_Lambda_50, CodeAssemblerTester_ctor_Lambda_51,
};
use crate::test_::shared::copies::lib::__type_traits::invoke::{
    __invoke_r_3325, __invoke_r_eb87, __invoke_r_void_Lambda_ref_825d, __invoke_r_void_Lambda_ref_9ccd,
};

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_ad916(p1: *const CodeAssemblerTester_ctor_Lambda_27) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_c5ef0(p1: *const CodeAssemblerTester_ctor_Lambda_28) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_2adf7(p1: *const CodeAssemblerTester_ctor_Lambda_29) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_3324d(p1: *const CodeAssemblerTester_ctor_Lambda_49) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_a91c4(p1: *const CodeAssemblerTester_ctor_Lambda_50) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_4604d(p1: *const CodeAssemblerTester_ctor_Lambda_51) -> bool {
    false
}

// True if _Fun can safely be held in __policy_storage.__small.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_6b29d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_b05f8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_61eaa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_d6645 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_98286 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_c5b6f {
    pub _empty: u8,
}

impl __policy {
    // Returns a pointer to a static policy object suitable for the functor
    // type.
    #[inline]
    pub unsafe fn __function___create_Lambda_367_c3f87() -> *const Self {
        __function___policy___create_Lambda___policy_369_7fda7.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_2c506() -> *const Self {
        __function___policy___create_Lambda___policy_369_a7e34.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_63395() -> *const Self {
        __function___policy___create_Lambda___policy_369_d7d2d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_ec647() -> *const Self {
        __function___policy___create_Lambda___policy_369_6f73d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_5791e() -> *const Self {
        __function___policy___create_Lambda___policy_369_35871.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_da359() -> *const Self {
        __function___policy___create_Lambda___policy_369_475d3.p()
    }
}

pub static __function___policy___create_Lambda___policy_369_6f73d: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_a7e34: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_35871: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_d7d2d: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_475d3: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_7fda7: rt::Const<__policy> = rt::Const::new(rt::zeroed());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_09693 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_:
        Option<unsafe fn(*const __policy_storage, *const Node, *const ObservableNodeState) -> NodeObserver_Observation>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_a21a3 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *const Node)>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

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
}

impl __function___policy_func_fn_c08a7 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Builtin_Handle_Code_ref_45_fe086(
        __buf: *const __policy_storage,
        __args: Builtin,
        __args_3: Handle_Code,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeAssemblerTester_ctor_Lambda_28;
        __invoke_r_void_Lambda_ref_9ccd(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Builtin_Handle_Code_ref_45_121f0(
        p0: *const __policy_storage,
        p1: Builtin,
        p2: *mut Handle_Code,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Builtin_Handle_Code_ref_45_fe086(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Builtin_Handle_Code_ref_45_3ff4c(
        __buf: *const __policy_storage,
        __args: Builtin,
        __args_3: Handle_Code,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeAssemblerTester_ctor_Lambda_50;
        __invoke_r_void_Lambda_ref_825d(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Builtin_Handle_Code_ref_45_41b50(
        p0: *const __policy_storage,
        p1: Builtin,
        p2: *mut Handle_Code,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Builtin_Handle_Code_ref_45_3ff4c(p0, p1, *p2)
    }
}

impl __function___policy_func_fn_67a5d {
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
}

impl __function___policy_func_fn_29f0b {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_91393(
        this: *mut Self,
        __f: *mut CodeAssemblerTester_ctor_Lambda_29,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_2adf7(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Zone_ptr_450_5091a);
        (*this).__policy_ = __policy::__function___create_Lambda_367_63395();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_61eaa)
            as *mut __function___use_small_storage_Lambda_61eaa as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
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
        if __function___is_null_Lambda_Lambda_ref_100_4604d(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Zone_ptr_450_385c1);
        (*this).__policy_ = __policy::__function___create_Lambda_367_da359();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_c5b6f)
            as *mut __function___use_small_storage_Lambda_c5b6f as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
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
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_53062(
        this: *mut Self,
        __f: *mut CodeAssemblerTester_ctor_Lambda_28,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_c5ef0(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Builtin_Handle_Code_ref_45_121f0);
        (*this).__policy_ = __policy::__function___create_Lambda_367_2c506();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_b05f8)
            as *mut __function___use_small_storage_Lambda_b05f8 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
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
        if __function___is_null_Lambda_Lambda_ref_100_a91c4(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Builtin_Handle_Code_ref_45_41b50);
        (*this).__policy_ = __policy::__function___create_Lambda_367_5791e();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_98286)
            as *mut __function___use_small_storage_Lambda_98286 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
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

impl __function___policy_func_fn_67a5d {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b01e7(
        this: *mut Self,
        __f: *mut CodeAssemblerTester_ctor_Lambda_27,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_ad916(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_CodeAssemblerState_ptr_450_7992f);
        (*this).__policy_ = __policy::__function___create_Lambda_367_c3f87();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_6b29d)
            as *mut __function___use_small_storage_Lambda_6b29d as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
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
        if __function___is_null_Lambda_Lambda_ref_100_3324d(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_CodeAssemblerState_ptr_450_7f5ab);
        (*this).__policy_ = __policy::__function___create_Lambda_367_ec647();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_d6645)
            as *mut __function___use_small_storage_Lambda_d6645 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut CodeAssemblerTester_ctor_Lambda_49;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<CodeAssemblerTester_ctor_Lambda_49>());
        }
    }
}

impl __function___policy_func_fn_54a6b {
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
    pub unsafe fn new(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_a21a3 {
    #[inline]
    pub unsafe fn new(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_e53eb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_09693 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_a21a3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_09693 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __args: *const Node,
        __args_2: *const ObservableNodeState,
    ) -> NodeObserver_Observation {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2)
    }
}

impl __function___policy_func_fn_a21a3 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const Node) {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args);
    }
}

impl rt::Destroy for __Cr_function_fn_3bd7d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_3bd7d) { __Cr_function_fn_3bd7d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_83bf0 {
    pub __f_: __function___policy_func_fn_09693,
}

impl rt::Destroy for __Cr_function_fn_83bf0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_83bf0) { __Cr_function_fn_83bf0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_addf3 {
    pub __f_: __function___policy_func_fn_a21a3,
}

impl rt::Destroy for __Cr_function_fn_addf3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_addf3) { __Cr_function_fn_addf3::dtor(this) }
}

impl __Cr_function_fn_44e11 {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_67fe9(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_54a6b::__function_new___policy_func_fn_ref_cbeaf(&raw const (*p1).__f_),
        }
    }
}

impl __Cr_function_fn_83bf0 {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self { __f_: __function___policy_func_fn_09693::new(&raw const (*p1).__f_) }
    }
}

impl __Cr_function_fn_addf3 {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self { __f_: __function___policy_func_fn_a21a3::new(&raw const (*p1).__f_) }
    }
}

impl __Cr_function_fn_c1780 {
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

impl __Cr_function_fn_915f7 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_dc8db(this: *mut Self, mut __f: CodeAssemblerTester_ctor_Lambda_27) {
        __function___policy_func_fn_67a5d::__function_ctor_Lambda_0_Lambda_ref_460_b01e7(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_b06bc(this: *mut Self, mut __f: CodeAssemblerTester_ctor_Lambda_49) {
        __function___policy_func_fn_67a5d::__function_ctor_Lambda_0_Lambda_ref_460_a9e88(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_3bd7d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_e53eb::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_83bf0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_09693::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_addf3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_a21a3::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_83bf0 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __args: *const Node,
        __args_2: *const ObservableNodeState,
    ) -> NodeObserver_Observation {
        __function___policy_func_fn_09693::call(&raw const (*this).__f_, __args, __args_2)
    }
}

impl __Cr_function_fn_addf3 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const Node) {
        __function___policy_func_fn_a21a3::call(&raw const (*this).__f_, __args);
    }
}
