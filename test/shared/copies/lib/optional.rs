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
use crate::lib::optional::{OptionalLocale, __optional_destruct_base, __optional_storage_base};
use crate::src::handles::handles::DirectHandleVector;
use crate::src::objects::js_function::JSFunction;
use rt::{Place as _, Ptr, Text as _};

impl __optional_destruct_base<locale> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            dispose_39(self.__val.p().raw());
        }
    }
}

impl __optional_destruct_base<DirectHandleVector<JSFunction>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_js_function(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl OptionalLocale {
    /// LWG2756
    #[inline]
    pub unsafe fn assign_value(&self, __v: Ptr<locale>) -> Ptr<Self> {
        if __optional_storage_base::<locale, __optional_destruct_base<locale>>::has_value(&self.base) {
            assign_locale(
                __optional_storage_base::<locale, __optional_destruct_base<locale>>::__get_mut(&self.base).raw(),
                __v.raw(),
            );
        } else {
            __optional_storage_base::<locale, __optional_destruct_base<locale>>::__construct_4::<locale, locale>(
                &self.base, __v,
            );
        }
        self.p()
    }
}

impl rt::Destroy for OptionalLocale {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalLocale) { OptionalLocale::destroy(&*this) }
}
