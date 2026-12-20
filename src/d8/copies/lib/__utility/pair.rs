//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::include::v8_context::Context;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::TaskRunner;
use crate::include::v8_script::{Module, ScriptType};
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696, strong_ordering,
};
use crate::lib::__compare::synth_three_way::{Lambda, __synth_three_way_};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::unique_ptr_CachedData;
use crate::lib::__utility::integer_sequence::{__integer_sequence_usize, __integer_sequence_usize_0};
use crate::lib::__utility::pair::{
    pair, pair_4c43, pair_9589, pair_Global_Context_Global_Function, pair_Global_Function_Global_Context,
    pair_Local_Context_Local_Function, pair_b085, pair_const_Global_Module_string, pair_const_string_Counter_ptr,
    pair_const_string_TimeTicks, pair_const_string_f64, pair_const_string_i32, pair_ef31,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_get_T_1086_dd313, __Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::src::base::platform::time::TimeTicks;
use crate::src::d8::d8::{Counter, ModuleType, Worker};
use crate::src::d8::d8_platforms::DelayedTasksPlatform_DelayedTaskRunner;

impl pair<pair_const_string_i32, unique_ptr_CachedData> {
    #[inline]
    pub unsafe fn __Cr_dtor_85033(this: *mut Self) {
        unique_ptr_CachedData::__Cr_dtor_32ff3(&raw mut (*this).second);
        pair_const_string_i32::__Cr_dtor_aa801(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_pair_string_ScriptType_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const pair_const_string_i32>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::ctor_pair_string_ScriptType_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn ctor_pair_string_ScriptType_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const pair_const_string_i32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        pair_const_string_i32::__Cr_ctor_T_cebc9(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const pair_const_string_i32>(__first_args),
        );
        (*this).second = unique_ptr_CachedData::new_157();
    }
}

impl pair_ef31 {
    #[inline]
    pub unsafe fn __Cr_dtor_094a4(this: *mut Self) {
        pair_Global_Context_Global_Function::__Cr_dtor_455a9(&raw mut (*this).second);
        <shared_ptr<Worker>>::dtor(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_0727(this: *mut Self, __u1: shared_ptr<Worker>, __u2: *mut pair_Global_Context_Global_Function) {
        (*this).first = <shared_ptr<Worker>>::__Cr_new_T_d58d3(__u1);
        pair_Global_Context_Global_Function::__Cr_ctor_T_21ac9(&raw mut (*this).second, __u2);
    }
}

impl rt::Destroy for pair_9589 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_9589) { pair_9589::__Cr_dtor_1d89d(this) }
}

impl rt::Destroy for pair_4c43 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_4c43) { pair_4c43::__Cr_dtor_1d89d(this) }
}

impl rt::Destroy for pair_const_string_Counter_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_Counter_ptr) { pair_const_string_Counter_ptr::__Cr_dtor_aa801(this) }
}

impl rt::Destroy for pair_Global_Context_Global_Function {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_Global_Context_Global_Function) {
        pair_Global_Context_Global_Function::__Cr_dtor_455a9(this)
    }
}

impl rt::Destroy for pair_Global_Function_Global_Context {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_Global_Function_Global_Context) {
        pair_Global_Function_Global_Context::__Cr_dtor_455a9(this)
    }
}

impl rt::Destroy for pair_const_Global_Module_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_Global_Module_string) {
        pair_const_Global_Module_string::__Cr_dtor_75147(this)
    }
}

impl pair<*mut Isolate, pair_Global_Function_Global_Context> {
    #[inline]
    pub unsafe fn __Cr_dtor_d8b08(this: *mut Self) {
        pair_Global_Function_Global_Context::__Cr_dtor_455a9(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_new_Isolate_ptr_ref_piecewise_construct_t_tuple_Isolate_ptr_ref_tup_000ed(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const *mut Isolate>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_Isolate_ptr_ref_0_piecewise_construct_t_tuple_Isolate_ptr_ref_ref_40738(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_Isolate_ptr_ref_0_piecewise_construct_t_tuple_Isolate_ptr_ref_ref_40738(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const *mut Isolate>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const *mut Isolate>(__first_args),
            second: pair_Global_Function_Global_Context::new_d413(),
        }
    }
}

impl pair_Global_Function_Global_Context {
    #[inline]
    pub unsafe fn new_d413() -> Self { Self { first: Global::<Function>::new(), second: Global::<Context>::new() } }

    #[inline]
    pub unsafe fn op_assign_pair_Global_Function_Global_Context_ref(this: *mut Self, __p: *mut Self) -> *mut Self {
        Global::<Function>::op_assign(&raw mut (*this).first, &raw mut (*__p).first);
        Global::<Context>::op_assign(&raw mut (*this).second, &raw mut (*__p).second);
        this
    }
}

impl pair_Local_Context_Local_Function {
    #[inline]
    pub unsafe fn new_0cbb() -> Self { Self { first: Local::<Context>::new(), second: Local::<Function>::new() } }
}

impl pair_const_string_i32 {
    #[inline]
    pub unsafe fn ctor_i8_ptr_ScriptType_ref_0(this: *mut Self, __u1: *mut i8, __u2: *mut ScriptType) {
        <basic_string<i8>>::ctor_0(&raw mut (*this).first, __u1, rt::zeroed!(allocator<i8>));
        (*this).second = *__u2;
    }
}

impl pair_const_Global_Module_string {
    #[inline]
    pub unsafe fn ctor_Global_Module_string_ref_0(
        this: *mut Self,
        __u1: *mut Global<Module>,
        __u2: *const basic_string<i8>,
    ) {
        Global::<Module>::ctor(&raw mut (*this).first, __u1);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn ctor_Global_Module_string_0(this: *mut Self, __p: *mut Self) {
        Global::<Module>::ctor(&raw mut (*this).first, &raw mut (*__p).first);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl pair_const_string_Counter_ptr {
    #[inline]
    pub unsafe fn ctor_const_string_Counter_ptr_0(this: *mut Self, __p: *const pair_const_string_Counter_ptr) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*__p).first);
        (*this).second = (*__p).second;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_f6717(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_656cc(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_656cc(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*mut basic_string<i8>>(__first_args),
        );
        (*this).second = std::ptr::null_mut::<Counter>();
    }
}

impl pair_const_string_f64 {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_a41cf(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_946f5(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_946f5(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*mut basic_string<i8>>(__first_args),
        );
        (*this).second = 0.0;
    }
}

impl pair_const_string_TimeTicks {
    #[inline]
    pub unsafe fn ctor_string_ref_TimeTicks_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        mut __second_args: __Cr_tuple_39ed7<*mut TimeTicks>,
    ) {
        Self::ctor_string_ref_TimeTicks_ref_0_0(
            this,
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0),
        );
    }

    #[inline]
    pub unsafe fn ctor_string_ref_TimeTicks_ref_0_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: *mut __Cr_tuple_39ed7<*mut TimeTicks>,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );
        (*this).second = *__Cr_get_T_1086_dd313::<*mut TimeTicks>(__second_args);
    }
}

impl pair_b085 {
    #[inline]
    pub unsafe fn new_TaskRunner_ptr_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut *mut TaskRunner>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::new_TaskRunner_ptr_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn new_TaskRunner_ptr_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut *mut TaskRunner>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*mut *mut TaskRunner>(__first_args),
            second: weak_ptr::<DelayedTasksPlatform_DelayedTaskRunner>::new(),
        }
    }
}

#[inline]
pub unsafe fn op_cmp_string_879d(
    __x: *const pair_const_string_Counter_ptr,
    __y: *const pair_const_string_Counter_ptr,
) -> strong_ordering {
    let c = Lambda::call_string_string(__synth_three_way_.p(), &raw const (*__x).first, &raw const (*__y).first);
    if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(c, _CmpUnspecifiedParam { _empty: 0 }) {
        return c;
    }
    Lambda::__Cr_call_T_T_const_28_7435d::<Counter>(__synth_three_way_.p(), (*__x).second, (*__y).second)
}

#[inline]
pub unsafe fn make_pair_string_ref_ModuleType_ref(
    ret: *mut pair_const_string_i32,
    __t1: *const basic_string<i8>,
    __t2: *mut ModuleType,
) {
    pair_const_string_i32::__Cr_ctor_string_ref_T_155_d60c1(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_Global_Module_string_ref(
    ret: *mut pair_const_Global_Module_string,
    __t1: *mut Global<Module>,
    __t2: *const basic_string<i8>,
) {
    pair_const_Global_Module_string::ctor_Global_Module_string_ref_0(ret, __t1, __t2);
}
