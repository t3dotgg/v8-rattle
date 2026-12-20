// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-maybe.h

use crate::src::common::globals::LanguageMode;

// *
// A simple Maybe type, representing an object which may or may not have a
// value, see https://hackage.haskell.org/package/base/docs/Data-Maybe.html.
//
// If an API method returns a Maybe<>, the API method can potentially fail
// either because an exception is thrown, or because an exception is pending,
// e.g. because a previous API call threw an exception that hasn't been caught
// yet, or because a TerminateExecution exception was thrown. In that case, a
// "Nothing" value is returned.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Maybe_LanguageMode {
    pub has_value_: bool,
    pub value_: LanguageMode,
}

impl Maybe_LanguageMode {
    #[inline]
    pub unsafe fn new() -> Self { Self { has_value_: false, value_: false } }

    #[inline(always)]
    pub unsafe fn IsJust(self) -> bool { self.has_value_ }

    #[inline(always)]
    pub unsafe fn To(this: *const Self, out: *mut LanguageMode) -> bool {
        if (*this).IsJust() {
            *out = (*this).value_;
        }
        (*this).IsJust()
    }

    #[inline]
    pub unsafe fn new_LanguageMode_ref(t: LanguageMode) -> Self { Self { has_value_: true, value_: t } }
}

#[inline]
pub unsafe fn Nothing_LanguageMode() -> Maybe_LanguageMode { Maybe_LanguageMode::new() }

#[inline]
pub unsafe fn Just_LanguageMode(t: LanguageMode) -> Maybe_LanguageMode { Maybe_LanguageMode::new_LanguageMode_ref(t) }
