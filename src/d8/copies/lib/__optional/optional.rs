//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::include::v8_context::{Context, Context_Scope};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::{String_, String__Utf8Value};
use crate::include::v8_value_serializer::SharedValueConveyor;
use crate::lib::__optional::optional::{
    __Cr___optional_copy_assign_base_bbc01, __Cr___optional_destruct_base_85709,
    __Cr___optional_move_assign_base_a32dd, __Cr___optional_storage_base_Type_ba89e, __Cr_optional_15d95,
    __Cr_optional_695cf, __optional_copy_assign_base_UniqueArray_i8_0, __optional_copy_assign_base_string_view_1,
    __optional_copy_base_Scope_0, __optional_copy_base_SharedValueConveyor_0, __optional_copy_base_UniqueArray_i8_0,
    __optional_copy_base_Utf8Value_0, __optional_copy_base_string_view_1, __optional_destruct_base_UniqueArray_i8_0,
    __optional_destruct_base_string_view_1, __optional_move_assign_base_UniqueArray_i8_0,
    __optional_move_assign_base_string_view_1, __optional_move_base_Scope_0,
    __optional_move_base_SharedValueConveyor_0, __optional_move_base_UniqueArray_i8_0,
    __optional_move_base_Utf8Value_0, __optional_move_base_string_view_1, __optional_storage_base_Scope,
    __optional_storage_base_SharedValueConveyor, __optional_storage_base_UniqueArray_i8,
    __optional_storage_base_Utf8Value, __optional_storage_base_string_view, optional_UniqueArray_i8,
    optional_string_view,
};
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::string::string;
use crate::src::base::unique_array::UniqueArray;
use crate::src::d8::copies::lib::__memory::construct_at::{
    __construct_at_76d0, __construct_at_Scope_644e, __construct_at_Utf8Value_cb56,
};

impl __Cr___optional_destruct_base_85709<Context_Scope> {
    #[inline]
    pub unsafe fn __Cr_dtor_28f6e(this: *mut Self) {
        if (*this).__engaged_ {
            Context_Scope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_b6b0f(this: *mut Self) {
        if (*this).__engaged_ {
            Context_Scope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<SharedValueConveyor> {
    #[inline]
    pub unsafe fn __Cr_dtor_4ea98(this: *mut Self) {
        if (*this).__engaged_ {
            SharedValueConveyor::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_56c95(this: *mut Self) {
        if (*this).__engaged_ {
            SharedValueConveyor::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<String__Utf8Value> {
    #[inline]
    pub unsafe fn __Cr_dtor_bba3d(this: *mut Self) {
        if (*this).__engaged_ {
            String__Utf8Value::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_13d36(this: *mut Self) {
        if (*this).__engaged_ {
            String__Utf8Value::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_UniqueArray_i8_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_998cc(this: *mut Self) {
        if (*this).__engaged_ {
            UniqueArray::<i8, *mut i8>::base_dtor_4cf7b(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn ctor_UniqueArray_i8(this: *mut Self, p1: in_place_t, __args: *mut UniqueArray<i8, *mut i8>) {
        UniqueArray::<i8, *mut i8>::base_ctor_T_79_06f03(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __optional_destruct_base_string_view_1 {
    #[inline]
    pub unsafe fn new_string_ref(p1: in_place_t, __args: *const string) -> Self {
        Self { __val_: string::to_string_view(__args), __engaged_: true }
    }
}

impl __optional_storage_base_string_view {
    #[inline]
    pub unsafe fn new_in_place_t_string_ref(p1: in_place_t, p2: *const string) -> Self {
        Self { base: __optional_destruct_base_string_view_1::new_string_ref(p1, p2), _of: std::marker::PhantomData }
    }
}

impl __optional_storage_base_Scope {
    #[inline]
    pub unsafe fn __Cr_dtor_381e8(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<Context_Scope>::__Cr_dtor_28f6e(
            this as *mut __Cr___optional_destruct_base_85709<Context_Scope>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_Local_Context_ref_Local_Context_ref_163_e477f(
        this: *mut Self,
        __args: Local<Context>,
    ) {
        __construct_at_Scope_644e(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_SharedValueConveyor {
    #[inline]
    pub unsafe fn __Cr_dtor_cc952(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<SharedValueConveyor>::__Cr_dtor_4ea98(
            this as *mut __Cr___optional_destruct_base_85709<SharedValueConveyor>,
        );
    }

    #[inline]
    pub unsafe fn __construct_SharedValueConveyor(this: *mut Self, __args: *mut SharedValueConveyor) {
        __construct_at_76d0(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_Utf8Value {
    #[inline]
    pub unsafe fn __Cr_dtor_91fb4(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<String__Utf8Value>::__Cr_dtor_bba3d(
            this as *mut __Cr___optional_destruct_base_85709<String__Utf8Value>,
        );
    }

    #[inline]
    pub unsafe fn __construct_Isolate_ptr_ref_9b50(this: *mut Self, __args: *mut Isolate, __args_2: Local<String_>) {
        __construct_at_Utf8Value_cb56(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_UniqueArray_i8 {
    #[inline]
    pub unsafe fn ctor_in_place_t_UniqueArray_i8_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut UniqueArray<i8, *mut i8>,
    ) {
        __optional_destruct_base_UniqueArray_i8_0::ctor_UniqueArray_i8(
            this as *mut __optional_destruct_base_UniqueArray_i8_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_78f5f(this: *mut Self) {
        __optional_destruct_base_UniqueArray_i8_0::__Cr_dtor_998cc(
            this as *mut __optional_destruct_base_UniqueArray_i8_0,
        );
    }
}

impl __optional_copy_base_string_view_1 {
    #[inline]
    pub unsafe fn new_in_place_t_string_ref(p1: in_place_t, p2: *const string) -> Self {
        Self { base: __optional_storage_base_string_view::new_in_place_t_string_ref(p1, p2) }
    }
}

impl __optional_copy_base_Scope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_b764f(this: *mut Self) {
        __optional_storage_base_Scope::__Cr_dtor_381e8(this as *mut __optional_storage_base_Scope);
    }
}

impl __optional_copy_base_SharedValueConveyor_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_508fc(this: *mut Self) {
        __optional_storage_base_SharedValueConveyor::__Cr_dtor_cc952(
            this as *mut __optional_storage_base_SharedValueConveyor,
        );
    }
}

impl __optional_copy_base_Utf8Value_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_196c6(this: *mut Self) {
        __optional_storage_base_Utf8Value::__Cr_dtor_91fb4(this as *mut __optional_storage_base_Utf8Value);
    }
}

impl __optional_copy_base_UniqueArray_i8_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_UniqueArray_i8_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut UniqueArray<i8, *mut i8>,
    ) {
        __optional_storage_base_UniqueArray_i8::ctor_in_place_t_UniqueArray_i8_ref(
            this as *mut __optional_storage_base_UniqueArray_i8,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3d9fc(this: *mut Self) {
        __optional_storage_base_UniqueArray_i8::__Cr_dtor_78f5f(this as *mut __optional_storage_base_UniqueArray_i8);
    }
}

impl __optional_move_base_string_view_1 {
    #[inline]
    pub unsafe fn new_in_place_t_string_ref(p1: in_place_t, p2: *const string) -> Self {
        Self {
            base: __optional_copy_base_string_view_1::new_in_place_t_string_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_Scope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_731ed(this: *mut Self) {
        __optional_copy_base_Scope_0::__Cr_dtor_b764f(this as *mut __optional_copy_base_Scope_0);
    }
}

impl __optional_move_base_SharedValueConveyor_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_02306(this: *mut Self) {
        __optional_copy_base_SharedValueConveyor_0::__Cr_dtor_508fc(
            this as *mut __optional_copy_base_SharedValueConveyor_0,
        );
    }
}

impl __optional_move_base_Utf8Value_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_c1cf1(this: *mut Self) {
        __optional_copy_base_Utf8Value_0::__Cr_dtor_196c6(this as *mut __optional_copy_base_Utf8Value_0);
    }
}

impl __optional_move_base_UniqueArray_i8_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_UniqueArray_i8_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut UniqueArray<i8, *mut i8>,
    ) {
        __optional_copy_base_UniqueArray_i8_0::ctor_in_place_t_UniqueArray_i8_ref(
            this as *mut __optional_copy_base_UniqueArray_i8_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ceffc(this: *mut Self) {
        __optional_copy_base_UniqueArray_i8_0::__Cr_dtor_3d9fc(this as *mut __optional_copy_base_UniqueArray_i8_0);
    }
}

impl __optional_copy_assign_base_string_view_1 {
    #[inline]
    pub unsafe fn new_in_place_t_string_ref(p1: in_place_t, p2: *const string) -> Self {
        Self { base: __optional_move_base_string_view_1::new_in_place_t_string_ref(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_bbc01<Context_Scope, __optional_move_base_Scope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_d6007(this: *mut Self) {
        __optional_move_base_Scope_0::__Cr_dtor_731ed(this as *mut __optional_move_base_Scope_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<SharedValueConveyor, __optional_move_base_SharedValueConveyor_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_20d94(this: *mut Self) {
        __optional_move_base_SharedValueConveyor_0::__Cr_dtor_02306(
            this as *mut __optional_move_base_SharedValueConveyor_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<String__Utf8Value, __optional_move_base_Utf8Value_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_1f105(this: *mut Self) {
        __optional_move_base_Utf8Value_0::__Cr_dtor_c1cf1(this as *mut __optional_move_base_Utf8Value_0);
    }
}

impl __optional_copy_assign_base_UniqueArray_i8_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_UniqueArray_i8_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut UniqueArray<i8, *mut i8>,
    ) {
        __optional_move_base_UniqueArray_i8_0::ctor_in_place_t_UniqueArray_i8_ref(
            this as *mut __optional_move_base_UniqueArray_i8_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3cd46(this: *mut Self) {
        __optional_move_base_UniqueArray_i8_0::__Cr_dtor_ceffc(this as *mut __optional_move_base_UniqueArray_i8_0);
    }
}

impl __optional_move_assign_base_string_view_1 {
    #[inline]
    pub unsafe fn new_in_place_t_string_ref(p1: in_place_t, p2: *const string) -> Self {
        Self { base: __optional_copy_assign_base_string_view_1::new_in_place_t_string_ref(p1, p2) }
    }
}

impl __Cr___optional_move_assign_base_a32dd<Context_Scope, __optional_move_base_Scope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_7ff64(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<Context_Scope, __optional_move_base_Scope_0>::__Cr_dtor_d6007(
            this as *mut __Cr___optional_copy_assign_base_bbc01<Context_Scope, __optional_move_base_Scope_0>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<SharedValueConveyor, __optional_move_base_SharedValueConveyor_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_7341a(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<SharedValueConveyor, __optional_move_base_SharedValueConveyor_0>::__Cr_dtor_20d94(this as *mut __Cr___optional_copy_assign_base_bbc01<SharedValueConveyor, __optional_move_base_SharedValueConveyor_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<String__Utf8Value, __optional_move_base_Utf8Value_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_8318c(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<String__Utf8Value, __optional_move_base_Utf8Value_0>::__Cr_dtor_1f105(
            this as *mut __Cr___optional_copy_assign_base_bbc01<String__Utf8Value, __optional_move_base_Utf8Value_0>,
        );
    }
}

impl __optional_move_assign_base_UniqueArray_i8_0 {
    #[inline]
    pub unsafe fn ctor_in_place_t_UniqueArray_i8_ref(
        this: *mut Self,
        p1: in_place_t,
        p2: *mut UniqueArray<i8, *mut i8>,
    ) {
        __optional_copy_assign_base_UniqueArray_i8_0::ctor_in_place_t_UniqueArray_i8_ref(
            this as *mut __optional_copy_assign_base_UniqueArray_i8_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f490f(this: *mut Self) {
        __optional_copy_assign_base_UniqueArray_i8_0::__Cr_dtor_3cd46(
            this as *mut __optional_copy_assign_base_UniqueArray_i8_0,
        );
    }
}

impl rt::Destroy for __Cr_optional_695cf<Context_Scope, __optional_move_base_Scope_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<Context_Scope, __optional_move_base_Scope_0>) {
        __Cr_optional_695cf::<Context_Scope, __optional_move_base_Scope_0>::__Cr_dtor_8fd10(this)
    }
}

impl __Cr_optional_695cf<Context_Scope, __optional_move_base_Scope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_8fd10(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<Context_Scope, __optional_move_base_Scope_0>::__Cr_dtor_7ff64(
            this as *mut __Cr___optional_move_assign_base_a32dd<Context_Scope, __optional_move_base_Scope_0>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Local_Context_ref_0_Local_Context_ref_467_4e702(
        this: *mut Self,
        __args: *mut Local<Context>,
    ) -> *mut Context_Scope {
        __Cr___optional_destruct_base_85709::<Context_Scope>::__Cr_reset_b6b0f(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_Scope::__Cr___construct_Local_Context_ref_Local_Context_ref_163_e477f(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_Scope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<SharedValueConveyor, __optional_move_base_SharedValueConveyor_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_67bac(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<SharedValueConveyor, __optional_move_base_SharedValueConveyor_0>::__Cr_dtor_7341a(this as *mut __Cr___optional_move_assign_base_a32dd<SharedValueConveyor, __optional_move_base_SharedValueConveyor_0>);
    }

    #[inline]
    pub unsafe fn emplace_SharedValueConveyor_0(
        this: *mut Self,
        __args: *mut SharedValueConveyor,
    ) -> *mut SharedValueConveyor {
        __Cr___optional_destruct_base_85709::<SharedValueConveyor>::__Cr_reset_56c95(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_SharedValueConveyor::__construct_SharedValueConveyor(
            &raw mut (*this).base.base.base.base.base,
            __args,
        );
        __optional_storage_base_SharedValueConveyor::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<String__Utf8Value, __optional_move_base_Utf8Value_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_fdaa3(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<String__Utf8Value, __optional_move_base_Utf8Value_0>::__Cr_dtor_8318c(
            this as *mut __Cr___optional_move_assign_base_a32dd<String__Utf8Value, __optional_move_base_Utf8Value_0>,
        );
    }

    #[inline]
    pub unsafe fn emplace_Isolate_ptr_ref_d4cd(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local<String_>,
    ) -> *mut String__Utf8Value {
        __Cr___optional_destruct_base_85709::<String__Utf8Value>::__Cr_reset_13d36(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_Utf8Value::__construct_Isolate_ptr_ref_9b50(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            *__args_2,
        );
        __optional_storage_base_Utf8Value::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_UniqueArray_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_UniqueArray_i8) { optional_UniqueArray_i8::__Cr_dtor_05f95(this) }
}

impl optional_UniqueArray_i8 {
    #[inline]
    pub unsafe fn __Cr_dtor_05f95(this: *mut Self) {
        __optional_move_assign_base_UniqueArray_i8_0::__Cr_dtor_f490f(
            this as *mut __optional_move_assign_base_UniqueArray_i8_0,
        );
    }

    #[inline]
    pub unsafe fn ctor_UniqueArray_i8_0(this: *mut Self, __v: *mut UniqueArray<i8, *mut i8>) {
        __optional_move_assign_base_UniqueArray_i8_0::ctor_in_place_t_UniqueArray_i8_ref(
            this as *mut __optional_move_assign_base_UniqueArray_i8_0,
            in_place,
            __v,
        );
    }
}

impl optional_string_view {
    #[inline]
    pub unsafe fn new_string_ref_0(__v: *const string) -> Self {
        Self { base: __optional_move_assign_base_string_view_1::new_in_place_t_string_ref(in_place, __v) }
    }
}

impl __Cr_optional_15d95<i32> {
    #[inline]
    pub unsafe fn value_or_i32_ref_i32_ref_564(this: *mut Self, __v: *const i32) -> i32 {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__Cr___optional_storage_base_Type_ba89e::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
        } else {
            *__v
        }
    }
}
