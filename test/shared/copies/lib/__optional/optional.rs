//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::imports::{__Cr_dtor_6aa4e, op_assign_locale_ref};
use crate::lib::__locale_dir::locale::locale;
use crate::lib::__optional::optional::{
    __Cr___optional_copy_assign_base_bbc01, __Cr___optional_destruct_base_85709,
    __Cr___optional_move_assign_base_a32dd, __Cr_optional_695cf,
    __optional_copy_assign_base_DirectHandleVector_JSFunction_0, __optional_copy_base_DirectHandleVector_JSFunction_0,
    __optional_copy_base_locale_0, __optional_move_assign_base_DirectHandleVector_JSFunction_0,
    __optional_move_base_DirectHandleVector_JSFunction_0, __optional_move_base_locale_0,
    __optional_storage_base_DirectHandleVector_JSFunction, __optional_storage_base_locale,
    optional_DirectHandleVector_JSFunction,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandleVector;
use crate::src::objects::js_function::JSFunction;
use crate::test_::shared::copies::lib::__memory::construct_at::{
    __construct_at_04fd, __construct_at_locale_locale_locale_ptr,
};
use rt::offset_of;

impl __Cr___optional_destruct_base_85709<locale> {
    #[inline]
    pub unsafe fn __Cr_dtor_28c7a(this: *mut Self) {
        if (*this).__engaged_ {
            __Cr_dtor_6aa4e(&raw mut (*this).__val_);
        }
    }
}

impl __Cr___optional_destruct_base_85709<DirectHandleVector<JSFunction>> {
    #[inline]
    pub unsafe fn __Cr_dtor_7697a(this: *mut Self) {
        if (*this).__engaged_ {
            DirectHandleVector::<JSFunction>::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_f573f(this: *mut Self) {
        if (*this).__engaged_ {
            DirectHandleVector::<JSFunction>::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_storage_base_locale {
    #[inline]
    pub unsafe fn __Cr_dtor_666e5(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<locale>::__Cr_dtor_28c7a(
            this as *mut __Cr___optional_destruct_base_85709<locale>,
        );
    }

    #[inline]
    pub unsafe fn __construct_locale(this: *mut Self, __args: *mut locale) {
        __construct_at_locale_locale_locale_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_from___optional_move_base_locale_0(
        this: *mut Self,
        __opt: *mut __optional_move_base_locale_0,
    ) {
        if Self::__Cr_has_value_const_c7ad7(__opt as *const Self) {
            Self::__construct_locale(this, Self::__Cr___get_7d6cb(__opt as *mut Self));
        }
    }
}

impl __optional_storage_base_DirectHandleVector_JSFunction {
    #[inline]
    pub unsafe fn __Cr_dtor_cce7a(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<DirectHandleVector<JSFunction>>::__Cr_dtor_7697a(
            this as *mut __Cr___optional_destruct_base_85709<DirectHandleVector<JSFunction>>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_Isolate_ptr_Isolate_ptr_ref_163_dfa17(this: *mut Self, __args: *mut Isolate) {
        __construct_at_04fd(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_copy_base_locale_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_a2fb9(this: *mut Self) {
        __optional_storage_base_locale::__Cr_dtor_666e5(this as *mut __optional_storage_base_locale);
    }
}

impl __optional_copy_base_DirectHandleVector_JSFunction_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_cbcae(this: *mut Self) {
        __optional_storage_base_DirectHandleVector_JSFunction::__Cr_dtor_cce7a(
            this as *mut __optional_storage_base_DirectHandleVector_JSFunction,
        );
    }
}

impl __optional_move_base_locale_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_a6add(this: *mut Self) {
        __optional_copy_base_locale_0::__Cr_dtor_a2fb9(this as *mut __optional_copy_base_locale_0);
    }

    #[inline]
    pub unsafe fn ctor___optional_move_base_locale_0_ref(this: *mut Self, __opt: *mut Self) {
        let made_1 = __optional_copy_base_locale_0::__Cr_new_9ed1d();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(__optional_copy_base_locale_0, base.base.__engaged_) + size_of::<bool>(),
        );
        __optional_storage_base_locale::__construct_from___optional_move_base_locale_0(
            &raw mut (*this).base.base,
            __opt,
        );
    }
}

impl __optional_move_base_DirectHandleVector_JSFunction_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_88b17(this: *mut Self) {
        __optional_copy_base_DirectHandleVector_JSFunction_0::__Cr_dtor_cbcae(
            this as *mut __optional_copy_base_DirectHandleVector_JSFunction_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<locale, __optional_move_base_locale_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_0c99a(this: *mut Self) {
        __optional_move_base_locale_0::__Cr_dtor_a6add(this as *mut __optional_move_base_locale_0);
    }

    #[inline]
    pub unsafe fn ctor___optional_copy_assign_base_locale_0_ref(this: *mut Self, p1: *mut Self) {
        __optional_move_base_locale_0::ctor___optional_move_base_locale_0_ref(
            this as *mut __optional_move_base_locale_0,
            p1 as *mut __optional_move_base_locale_0,
        );
    }
}

impl __optional_copy_assign_base_DirectHandleVector_JSFunction_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_547c2(this: *mut Self) {
        __optional_move_base_DirectHandleVector_JSFunction_0::__Cr_dtor_88b17(
            this as *mut __optional_move_base_DirectHandleVector_JSFunction_0,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<locale, __optional_move_base_locale_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_ff03c(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<locale, __optional_move_base_locale_0>::__Cr_dtor_0c99a(
            this as *mut __Cr___optional_copy_assign_base_bbc01<locale, __optional_move_base_locale_0>,
        );
    }

    #[inline]
    pub unsafe fn ctor___optional_move_assign_base_locale_0_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<locale, __optional_move_base_locale_0>::ctor___optional_copy_assign_base_locale_0_ref(this as *mut __Cr___optional_copy_assign_base_bbc01<locale, __optional_move_base_locale_0>, p1 as *mut __Cr___optional_copy_assign_base_bbc01<locale, __optional_move_base_locale_0>);
    }
}

impl __optional_move_assign_base_DirectHandleVector_JSFunction_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_be429(this: *mut Self) {
        __optional_copy_assign_base_DirectHandleVector_JSFunction_0::__Cr_dtor_547c2(
            this as *mut __optional_copy_assign_base_DirectHandleVector_JSFunction_0,
        );
    }
}

impl rt::Destroy for __Cr_optional_695cf<locale, __optional_move_base_locale_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<locale, __optional_move_base_locale_0>) {
        __Cr_optional_695cf::<locale, __optional_move_base_locale_0>::__Cr_dtor_c1850(this)
    }
}

impl __Cr_optional_695cf<locale, __optional_move_base_locale_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_c1850(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<locale, __optional_move_base_locale_0>::__Cr_dtor_ff03c(
            this as *mut __Cr___optional_move_assign_base_a32dd<locale, __optional_move_base_locale_0>,
        );
    }

    #[inline]
    pub unsafe fn ctor_optional_locale_ref(this: *mut Self, p1: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<locale, __optional_move_base_locale_0>::ctor___optional_move_assign_base_locale_0_ref(this as *mut __Cr___optional_move_assign_base_a32dd<locale, __optional_move_base_locale_0>, p1 as *mut __Cr___optional_move_assign_base_a32dd<locale, __optional_move_base_locale_0>);
    }

    /// LWG2756
    #[inline]
    pub unsafe fn op_assign_locale_0(this: *mut Self, __v: *mut locale) -> *mut Self {
        if __optional_storage_base_locale::__Cr_has_value_const_c7ad7(&raw const (*this).base.base.base.base.base) {
            op_assign_locale_ref(
                __optional_storage_base_locale::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base),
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
    pub unsafe fn __Cr_dtor_83cb8(this: *mut Self) {
        __optional_move_assign_base_DirectHandleVector_JSFunction_0::__Cr_dtor_be429(
            this as *mut __optional_move_assign_base_DirectHandleVector_JSFunction_0,
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Isolate_ptr_0_Isolate_ptr_ref_467_67cab(
        this: *mut Self,
        __args: *mut *mut Isolate,
    ) -> *mut DirectHandleVector<JSFunction> {
        __Cr___optional_destruct_base_85709::<DirectHandleVector<JSFunction>>::__Cr_reset_f573f(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_DirectHandleVector_JSFunction::__Cr___construct_Isolate_ptr_Isolate_ptr_ref_163_dfa17(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_DirectHandleVector_JSFunction::__Cr___get_724cd(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}
