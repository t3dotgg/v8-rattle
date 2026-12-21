// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-regexp.h

use crate::include::v8_object::Object;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// An instance of the built-in RegExp constructor (ECMA-262, 15.10).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExp {
    pub _empty: u8,
}

/// Regular expression flag bits. They can be or'ed to enable a set
/// of flags.
/// The kLinear value ('l') is experimental and can only be used with
/// --enable-experimental-regexp-engine.  RegExps with kLinear flag are
/// guaranteed to be executed in asymptotic linear time wrt. the length of
/// the subject string.
pub type RegExpFlags = u32;
impl RegExp {
    pub const NONE: RegExpFlags = 0;
    pub const GLOBAL: RegExpFlags = 1 << 0;
    pub const IGNORE_CASE: RegExpFlags = 1 << 1;
    pub const MULTILINE: RegExpFlags = 1 << 2;
    pub const STICKY: RegExpFlags = 1 << 3;
    pub const UNICODE: RegExpFlags = 1 << 4;
    pub const DOT_ALL: RegExpFlags = 1 << 5;
    pub const LINEAR: RegExpFlags = 1 << 6;
    pub const HAS_INDICES: RegExpFlags = 1 << 7;
    pub const UNICODE_SETS: RegExpFlags = 1 << 8;
}

rt::derives!(RegExp as Object);
