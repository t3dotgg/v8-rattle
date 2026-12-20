// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-maybe.h

use crate::include::v8_maybe::Maybe;
use crate::src::common::globals::LanguageMode;

impl Maybe<LanguageMode> {
    #[inline]
    pub unsafe fn new_language_mode() -> Self { Self { has_value: false, value: LanguageMode::Sloppy } }
}

#[inline]
pub unsafe fn nothing() -> Maybe<LanguageMode> { Maybe::<LanguageMode>::new_language_mode() }
