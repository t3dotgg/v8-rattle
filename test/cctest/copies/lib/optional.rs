//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h, third_party/libc++/src/include/__optional/optional.h

use crate::include::v8_context::BackupIncumbentScope;
use crate::include::v8_exception::TryCatch;
use crate::lib::optional::{OptionalBackupIncumbentScope, OptionalTryCatch, __optional_destruct_base, optional_2};
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn eq(__v: Ptr<usize>, __x: Ptr<optional_2<usize>>) -> bool {
    if __x.has_value() {
        return *__v == *(*__x).deref();
    }
    false
}

impl __optional_destruct_base<BackupIncumbentScope> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_backup_incumbent_scope(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl __optional_destruct_base<TryCatch> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__engaged {
            self.__val.destroy();
        }
    }

    #[inline]
    pub unsafe fn reset_try_catch(&self) {
        if self.__engaged {
            self.__val.destroy();
            self.m().__engaged = false;
        }
    }
}

impl rt::Destroy for OptionalBackupIncumbentScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalBackupIncumbentScope) { OptionalBackupIncumbentScope::destroy(&*this) }
}

impl rt::Destroy for OptionalTryCatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalTryCatch) { OptionalTryCatch::destroy(&*this) }
}
