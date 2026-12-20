//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::imports::{__Cr_dtor_6aa4e, __libcpp_verbose_abort_87ddb, op_assign_locale_ref};
use crate::lib::__locale_dir::locale::locale;
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__optional::optional::{__optional_storage_base_string, optional_string};
use crate::lib::string::string;
use crate::src::execution::isolate::Isolate;
use crate::test_::common::copies::lib::__optional::optional::{
    __optional_copy_assign_base_DirectHandleVector_JSFunction_0, __optional_copy_base_DirectHandleVector_JSFunction_0,
    __optional_destruct_base_DirectHandleVector_JSFunction_0,
    __optional_move_assign_base_DirectHandleVector_JSFunction_0, __optional_move_base_DirectHandleVector_JSFunction_0,
    __optional_storage_base_DirectHandleVector_JSFunction, optional_DirectHandleVector_JSFunction,
};
use crate::test_::common::copies::src::handles::handles::DirectHandleVector_JSFunction;
use crate::test_::shared::copies::lib::__memory::construct_at::{
    __construct_at_04fd, __construct_at_locale_locale_locale_ptr,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_locale_0 {
    pub __val_: locale,
    pub __engaged_: bool,
}

impl __optional_destruct_base_locale_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl __optional_destruct_base_locale_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            __Cr_dtor_6aa4e(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_DirectHandleVector_JSFunction_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            DirectHandleVector_JSFunction::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_locale_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(locale), __engaged_: false } }
}

impl __optional_destruct_base_DirectHandleVector_JSFunction_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(DirectHandleVector_JSFunction), __engaged_: false } }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            DirectHandleVector_JSFunction::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_locale {
    pub base: __optional_destruct_base_locale_0,
}

impl __optional_storage_base_locale {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_locale_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_locale_0::dtor(this as *mut __optional_destruct_base_locale_0);
    }
}

impl __optional_storage_base_DirectHandleVector_JSFunction {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_DirectHandleVector_JSFunction_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_DirectHandleVector_JSFunction_0::dtor(
            this as *mut __optional_destruct_base_DirectHandleVector_JSFunction_0,
        );
    }
}

impl __optional_storage_base_locale {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_DirectHandleVector_JSFunction {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_locale {
    #[inline]
    pub unsafe fn __Cr___get_f6235(this: *mut Self) -> *mut locale { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_DirectHandleVector_JSFunction {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut DirectHandleVector_JSFunction { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_locale {
    #[inline]
    pub unsafe fn __Cr___get_25a23(this: *mut Self) -> *mut locale { &raw mut (*this).base.__val_ }

    #[inline]
    pub unsafe fn __construct_locale(this: *mut Self, __args: *mut locale) {
        __construct_at_locale_locale_locale_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_DirectHandleVector_JSFunction {
    #[inline]
    pub unsafe fn __construct_Isolate_ptr(this: *mut Self, __args: *mut Isolate) {
        __construct_at_04fd(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_locale {
    #[inline]
    pub unsafe fn __construct_from___optional_move_base_locale_0(
        this: *mut Self,
        __opt: *mut __optional_move_base_locale_0,
    ) {
        if Self::has_value(&raw const (*__opt).base.base) {
            Self::__construct_locale(this, Self::__Cr___get_25a23(&raw mut (*__opt).base.base));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_locale_0 {
    pub base: __optional_storage_base_locale,
}

impl __optional_copy_base_locale_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_locale::dtor(this as *mut __optional_storage_base_locale);
    }
}

impl __optional_copy_base_DirectHandleVector_JSFunction_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_DirectHandleVector_JSFunction::dtor(
            this as *mut __optional_storage_base_DirectHandleVector_JSFunction,
        );
    }
}

impl __optional_copy_base_locale_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_locale::new() } }
}

impl __optional_copy_base_DirectHandleVector_JSFunction_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_DirectHandleVector_JSFunction::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_locale_0 {
    pub base: __optional_copy_base_locale_0,
}

impl __optional_move_base_locale_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_locale_0::dtor(this as *mut __optional_copy_base_locale_0);
    }
}

impl __optional_move_base_DirectHandleVector_JSFunction_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_DirectHandleVector_JSFunction_0::dtor(
            this as *mut __optional_copy_base_DirectHandleVector_JSFunction_0,
        );
    }
}

impl __optional_move_base_locale_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_locale_0::new() } }
}

impl __optional_move_base_DirectHandleVector_JSFunction_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_DirectHandleVector_JSFunction_0::new() } }
}

impl __optional_move_base_locale_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_locale_0::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 9usize);
        __optional_storage_base_locale::__construct_from___optional_move_base_locale_0(
            &raw mut (*this).base.base,
            __opt,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_locale_0 {
    pub base: __optional_move_base_locale_0,
}

impl __optional_copy_assign_base_locale_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_locale_0::dtor(this as *mut __optional_move_base_locale_0);
    }
}

impl __optional_copy_assign_base_DirectHandleVector_JSFunction_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_DirectHandleVector_JSFunction_0::dtor(
            this as *mut __optional_move_base_DirectHandleVector_JSFunction_0,
        );
    }
}

impl __optional_copy_assign_base_locale_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_locale_0::new() } }
}

impl __optional_copy_assign_base_DirectHandleVector_JSFunction_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_DirectHandleVector_JSFunction_0::new() } }
}

impl __optional_copy_assign_base_locale_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_move_base_locale_0::ctor(
            this as *mut __optional_move_base_locale_0,
            p1 as *mut __optional_move_base_locale_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_locale_0 {
    pub base: __optional_copy_assign_base_locale_0,
}

impl __optional_move_assign_base_locale_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_locale_0::dtor(this as *mut __optional_copy_assign_base_locale_0);
    }
}

impl __optional_move_assign_base_DirectHandleVector_JSFunction_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_DirectHandleVector_JSFunction_0::dtor(
            this as *mut __optional_copy_assign_base_DirectHandleVector_JSFunction_0,
        );
    }
}

impl __optional_move_assign_base_locale_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_locale_0::new() } }
}

impl __optional_move_assign_base_DirectHandleVector_JSFunction_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_DirectHandleVector_JSFunction_0::new() } }
}

impl __optional_move_assign_base_locale_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_copy_assign_base_locale_0::ctor(
            this as *mut __optional_copy_assign_base_locale_0,
            p1 as *mut __optional_copy_assign_base_locale_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_locale {
    pub base: __optional_move_assign_base_locale_0,
}

impl rt::Destroy for optional_locale {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_locale) { optional_locale::dtor(this) }
}

impl optional_locale {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_locale_0::dtor(this as *mut __optional_move_assign_base_locale_0);
    }
}

impl optional_DirectHandleVector_JSFunction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_DirectHandleVector_JSFunction_0::dtor(
            this as *mut __optional_move_assign_base_DirectHandleVector_JSFunction_0,
        );
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_DirectHandleVector_JSFunction_0::new() } }
}

impl optional_locale {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        __optional_move_assign_base_locale_0::ctor(
            this as *mut __optional_move_assign_base_locale_0,
            p1 as *mut __optional_move_assign_base_locale_0,
        );
    }

    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_locale_0::new() } }

    // LWG2756
    #[inline]
    pub unsafe fn op_assign_locale_0(this: *mut Self, __v: *mut locale) -> *mut Self {
        if __optional_storage_base_locale::has_value(&raw const (*this).base.base.base.base.base) {
            op_assign_locale_ref(
                __optional_storage_base_locale::__Cr___get_f6235(&raw mut (*this).base.base.base.base.base),
                __v,
            );
        } else {
            __optional_storage_base_locale::__construct_locale(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl optional_DirectHandleVector_JSFunction {
    #[inline]
    pub unsafe fn emplace_Isolate_ptr_0(
        this: *mut Self,
        __args: *mut *mut Isolate,
    ) -> *mut DirectHandleVector_JSFunction {
        __optional_destruct_base_DirectHandleVector_JSFunction_0::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_DirectHandleVector_JSFunction::__construct_Isolate_ptr(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_DirectHandleVector_JSFunction::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_locale {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut locale {
        rt::check!(__optional_storage_base_locale::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_locale::__Cr___get_f6235(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_DirectHandleVector_JSFunction {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut DirectHandleVector_JSFunction {
        rt::check!(__optional_storage_base_DirectHandleVector_JSFunction::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_DirectHandleVector_JSFunction::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_string {
    #[inline]
    pub unsafe fn __Cr_op_deref_8257c(this: *mut Self) -> *mut string {
        rt::check!(__optional_storage_base_string::__Cr_has_value_const_df46b(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:509: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_string::__Cr___get_c045b(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_DirectHandleVector_JSFunction {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut DirectHandleVector_JSFunction {
        rt::check!(__optional_storage_base_DirectHandleVector_JSFunction::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_DirectHandleVector_JSFunction::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_locale {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base_locale::has_value(&raw const (*this).base.base.base.base.base)
    }
}
