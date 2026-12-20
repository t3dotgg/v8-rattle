//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::imports::{assign_locale, dispose_39};
use crate::lib::locale_dir::locale;
use crate::lib::memory::__construct_at_ptr_5;
use crate::lib::optional::{
    OptionalCopyAssignBaseLocale, OptionalCopyBaseFalse, OptionalLocale, OptionalMoveAssignBaseLocale,
    OptionalMoveBaseJSFunctionDirectHandleVector, OptionalStorageBaseJSFunctionDirectHandleVector,
    __optional_destruct_base, __optional_move_base, __optional_storage_base, optional_2,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandleVector;
use crate::src::objects::js_function::JSFunction;
use crate::test_::shared::copies::lib::memory::__construct_at_locale;
use rt::offset_of;

impl __optional_destruct_base<locale> {
    #[inline]
    pub unsafe fn destroy_locale(this: *mut Self) {
        if (*this).__engaged {
            dispose_39(&raw mut (*this).__val);
        }
    }
}

impl __optional_storage_base<locale, __optional_destruct_base<locale>> {
    #[inline]
    pub unsafe fn destroy_locale(this: *mut Self) {
        __optional_destruct_base::<locale>::destroy_locale(this as *mut __optional_destruct_base<locale>);
    }

    #[inline]
    pub unsafe fn __construct_locale(this: *mut Self, __args: *mut locale) {
        __construct_at_locale(&raw mut (*this).base.__val, __args);
        (*this).base.__engaged = true;
    }

    #[inline]
    pub unsafe fn __construct_from_locale(
        this: *mut Self,
        __opt: *mut __optional_move_base<locale, __optional_destruct_base<locale>>,
    ) {
        if Self::has_value(__opt as *const Self) {
            Self::__construct_locale(this, Self::__get_move(__opt as *mut Self));
        }
    }
}

impl OptionalStorageBaseJSFunctionDirectHandleVector {
    #[inline]
    pub unsafe fn __construct_js_function(this: *mut Self, __args: *mut Isolate) {
        __construct_at_ptr_5::<DirectHandleVector<JSFunction>, *mut Isolate, Isolate>(
            &raw mut (*this).base.__val,
            __args,
        );
        (*this).base.__engaged = true;
    }
}

impl OptionalCopyBaseFalse<locale, __optional_destruct_base<locale>> {
    #[inline]
    pub unsafe fn destroy_locale(this: *mut Self) {
        __optional_storage_base::<locale, __optional_destruct_base<locale>>::destroy_locale(
            this as *mut __optional_storage_base<locale, __optional_destruct_base<locale>>,
        );
    }
}

impl __optional_move_base<locale, __optional_destruct_base<locale>> {
    #[inline]
    pub unsafe fn destroy_locale(this: *mut Self) {
        OptionalCopyBaseFalse::<locale, __optional_destruct_base<locale>>::destroy_locale(
            this as *mut OptionalCopyBaseFalse<locale, __optional_destruct_base<locale>>,
        );
    }

    #[inline]
    pub unsafe fn construct_move_locale(this: *mut Self, __opt: *mut Self) {
        let made = OptionalCopyBaseFalse::<locale, __optional_destruct_base<locale>>::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(OptionalCopyBaseFalse<locale, __optional_destruct_base<locale>>, base.base.__engaged)
                + size_of::<bool>(),
        );
        __optional_storage_base::<locale, __optional_destruct_base<locale>>::__construct_from_locale(
            &raw mut (*this).base.base,
            __opt,
        );
    }
}

impl OptionalCopyAssignBaseLocale {
    #[inline]
    pub unsafe fn destroy_locale(this: *mut Self) {
        __optional_move_base::<locale, __optional_destruct_base<locale>>::destroy_locale(
            this as *mut __optional_move_base<locale, __optional_destruct_base<locale>>,
        );
    }

    #[inline]
    pub unsafe fn construct_move_locale(this: *mut Self, other: *mut Self) {
        __optional_move_base::<locale, __optional_destruct_base<locale>>::construct_move_locale(
            this as *mut __optional_move_base<locale, __optional_destruct_base<locale>>,
            other as *mut __optional_move_base<locale, __optional_destruct_base<locale>>,
        );
    }
}

impl OptionalMoveAssignBaseLocale {
    #[inline]
    pub unsafe fn destroy_locale(this: *mut Self) {
        OptionalCopyAssignBaseLocale::destroy_locale(this as *mut OptionalCopyAssignBaseLocale);
    }

    #[inline]
    pub unsafe fn construct_move_locale(this: *mut Self, other: *mut Self) {
        OptionalCopyAssignBaseLocale::construct_move_locale(
            this as *mut OptionalCopyAssignBaseLocale,
            other as *mut OptionalCopyAssignBaseLocale,
        );
    }
}

impl OptionalLocale {
    #[inline]
    pub unsafe fn destroy_locale(this: *mut Self) {
        OptionalMoveAssignBaseLocale::destroy_locale(this as *mut OptionalMoveAssignBaseLocale);
    }

    #[inline]
    pub unsafe fn construct_move_locale(this: *mut Self, other: *mut Self) {
        OptionalMoveAssignBaseLocale::construct_move_locale(
            this as *mut OptionalMoveAssignBaseLocale,
            other as *mut OptionalMoveAssignBaseLocale,
        );
    }

    /// LWG2756
    #[inline]
    pub unsafe fn assign_v_locale(this: *mut Self, __v: *mut locale) -> *mut Self {
        if __optional_storage_base::<locale, __optional_destruct_base<locale>>::has_value(
            &raw const (*this).base.base.base.base.base,
        ) {
            assign_locale(
                __optional_storage_base::<locale, __optional_destruct_base<locale>>::__get_mut(
                    &raw mut (*this).base.base.base.base.base,
                ),
                __v,
            );
        } else {
            __optional_storage_base::<locale, __optional_destruct_base<locale>>::__construct_locale(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl optional_2<DirectHandleVector<JSFunction>, OptionalMoveBaseJSFunctionDirectHandleVector> {
    #[inline]
    pub unsafe fn emplace_isolate_ptr(
        this: *mut Self,
        __args: *mut *mut Isolate,
    ) -> *mut DirectHandleVector<JSFunction> {
        __optional_destruct_base::<DirectHandleVector<JSFunction>>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        OptionalStorageBaseJSFunctionDirectHandleVector::__construct_js_function(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        OptionalStorageBaseJSFunctionDirectHandleVector::__get_mut(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for OptionalLocale {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalLocale) { OptionalLocale::destroy_locale(this) }
}
