//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::imports::{assign_locale, destroy_40};
use crate::lib::locale_dir::locale;
use crate::lib::memory::__construct_at_ptr_15;
use crate::lib::optional::{
    OptionalCopyAssignBaseFalse, OptionalCopyBaseLocale, OptionalJSFunction, OptionalMoveAssignBaseFalse,
    OptionalMoveBaseLocale, OptionalStorageBaseJSFunctionDirectHandleVector, OptionalStorageBaseLocale,
    __optional_destruct_base, optional_2,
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
            destroy_40(&raw mut (*this).__val);
        }
    }
}

impl OptionalStorageBaseLocale {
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
    pub unsafe fn __construct_from_locale(this: *mut Self, __opt: *mut OptionalMoveBaseLocale) {
        if Self::has_value_2(__opt as *const Self) {
            Self::__construct_locale(this, Self::__get_3(__opt as *mut Self));
        }
    }
}

impl OptionalStorageBaseJSFunctionDirectHandleVector {
    #[inline]
    pub unsafe fn __construct_isolate_ptr(this: *mut Self, __args: *mut Isolate) {
        __construct_at_ptr_15::<DirectHandleVector<JSFunction>, *mut Isolate, Isolate>(
            &raw mut (*this).base.__val,
            __args,
        );
        (*this).base.__engaged = true;
    }
}

impl OptionalCopyBaseLocale {
    #[inline]
    pub unsafe fn destroy_locale(this: *mut Self) {
        OptionalStorageBaseLocale::destroy_locale(this as *mut OptionalStorageBaseLocale);
    }
}

impl OptionalMoveBaseLocale {
    #[inline]
    pub unsafe fn destroy_locale(this: *mut Self) {
        OptionalCopyBaseLocale::destroy_locale(this as *mut OptionalCopyBaseLocale);
    }

    #[inline]
    pub unsafe fn construct_move_locale(this: *mut Self, __opt: *mut Self) {
        let made = OptionalCopyBaseLocale::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(OptionalCopyBaseLocale, base.base.__engaged) + size_of::<bool>(),
        );
        OptionalStorageBaseLocale::__construct_from_locale(&raw mut (*this).base.base, __opt);
    }
}

impl OptionalCopyAssignBaseFalse<locale, OptionalMoveBaseLocale> {
    #[inline]
    pub unsafe fn destroy_locale(this: *mut Self) {
        OptionalMoveBaseLocale::destroy_locale(this as *mut OptionalMoveBaseLocale);
    }

    #[inline]
    pub unsafe fn construct_move_locale(this: *mut Self, p1: *mut Self) {
        OptionalMoveBaseLocale::construct_move_locale(
            this as *mut OptionalMoveBaseLocale,
            p1 as *mut OptionalMoveBaseLocale,
        );
    }
}

impl OptionalMoveAssignBaseFalse<locale, OptionalMoveBaseLocale> {
    #[inline]
    pub unsafe fn destroy_locale(this: *mut Self) {
        OptionalCopyAssignBaseFalse::<locale, OptionalMoveBaseLocale>::destroy_locale(
            this as *mut OptionalCopyAssignBaseFalse<locale, OptionalMoveBaseLocale>,
        );
    }

    #[inline]
    pub unsafe fn construct_move_locale(this: *mut Self, p1: *mut Self) {
        OptionalCopyAssignBaseFalse::<locale, OptionalMoveBaseLocale>::construct_move_locale(
            this as *mut OptionalCopyAssignBaseFalse<locale, OptionalMoveBaseLocale>,
            p1 as *mut OptionalCopyAssignBaseFalse<locale, OptionalMoveBaseLocale>,
        );
    }
}

impl optional_2<locale, OptionalMoveBaseLocale> {
    #[inline]
    pub unsafe fn destroy_locale(this: *mut Self) {
        OptionalMoveAssignBaseFalse::<locale, OptionalMoveBaseLocale>::destroy_locale(
            this as *mut OptionalMoveAssignBaseFalse<locale, OptionalMoveBaseLocale>,
        );
    }

    #[inline]
    pub unsafe fn construct_move_locale(this: *mut Self, p1: *mut Self) {
        OptionalMoveAssignBaseFalse::<locale, OptionalMoveBaseLocale>::construct_move_locale(
            this as *mut OptionalMoveAssignBaseFalse<locale, OptionalMoveBaseLocale>,
            p1 as *mut OptionalMoveAssignBaseFalse<locale, OptionalMoveBaseLocale>,
        );
    }

    /// LWG2756
    #[inline]
    pub unsafe fn assign_v_locale(this: *mut Self, __v: *mut locale) -> *mut Self {
        if OptionalStorageBaseLocale::has_value_2(&raw const (*this).base.base.base.base.base) {
            assign_locale(OptionalStorageBaseLocale::__get(&raw mut (*this).base.base.base.base.base), __v);
        } else {
            OptionalStorageBaseLocale::__construct_locale(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl OptionalJSFunction {
    #[inline]
    pub unsafe fn emplace_isolate_ptr(
        this: *mut Self,
        __args: *mut *mut Isolate,
    ) -> *mut DirectHandleVector<JSFunction> {
        __optional_destruct_base::<DirectHandleVector<JSFunction>>::reset(
            &raw mut (*this).base.base.base.base.base.base,
        );
        OptionalStorageBaseJSFunctionDirectHandleVector::__construct_isolate_ptr(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        OptionalStorageBaseJSFunctionDirectHandleVector::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for optional_2<locale, OptionalMoveBaseLocale> {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_2<locale, OptionalMoveBaseLocale>) {
        optional_2::<locale, OptionalMoveBaseLocale>::destroy_locale(this)
    }
}
