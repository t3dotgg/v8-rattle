// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-regexp.h

/// *
/// An instance of the built-in RegExp constructor (ECMA-262, 15.10).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExp {
    pub _empty: u8,
}

/// *
/// Regular expression flag bits. They can be or'ed to enable a set
/// of flags.
/// The kLinear value ('l') is experimental and can only be used with
/// --enable-experimental-regexp-engine.  RegExps with kLinear flag are
/// guaranteed to be executed in asymptotic linear time wrt. the length of
/// the subject string.
pub type RegExp_Flags = u32;
impl RegExp {
    pub const kNone: RegExp_Flags = 0;
    pub const kGlobal: RegExp_Flags = 1 << 0;
    pub const kIgnoreCase: RegExp_Flags = 1 << 1;
    pub const kMultiline: RegExp_Flags = 1 << 2;
    pub const kSticky: RegExp_Flags = 1 << 3;
    pub const kUnicode: RegExp_Flags = 1 << 4;
    pub const kDotAll: RegExp_Flags = 1 << 5;
    pub const kLinear: RegExp_Flags = 1 << 6;
    pub const kHasIndices: RegExp_Flags = 1 << 7;
    pub const kUnicodeSets: RegExp_Flags = 1 << 8;
}
