// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/function-syntax-kind.h

use crate::lib::ostream::{basic_ostream, print_str};
use crate::src::base::address_region::PrintOpcode;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FunctionSyntaxKind {
    AnonymousExpression,
    NamedExpression,
    Declaration,
    AccessorOrMethod,
    Wrapped,
}

impl FunctionSyntaxKind {
    pub const LastFunctionSyntaxKind: Self = Self::Wrapped;
}

impl FunctionSyntaxKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn function_syntax_kind(number: u8) -> Self {
        if !matches!(number, 0..=4) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn function_syntax_kind2_string(kind: FunctionSyntaxKind) -> *const i8 {
    match kind {
        FunctionSyntaxKind::AnonymousExpression => c"AnonymousExpression".as_ptr(),
        FunctionSyntaxKind::NamedExpression => c"NamedExpression".as_ptr(),
        FunctionSyntaxKind::Declaration => c"Declaration".as_ptr(),
        FunctionSyntaxKind::AccessorOrMethod => c"AccessorOrMethod".as_ptr(),
        FunctionSyntaxKind::Wrapped => c"Wrapped".as_ptr(),
    }
}

#[inline]
pub unsafe fn print_function_syntax_kind(os: *mut basic_ostream, kind: FunctionSyntaxKind) -> *mut basic_ostream {
    print_str(os, function_syntax_kind2_string(kind))
}

impl PrintOpcode<FunctionSyntaxKind> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, kind: FunctionSyntaxKind) -> Self { print_function_syntax_kind(os, kind) }
}
