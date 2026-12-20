// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/function-syntax-kind.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::compiler::operator::PrintOpcode;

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
    pub const LAST_FUNCTION_SYNTAX_KIND: Self = Self::Wrapped;
}

impl FunctionSyntaxKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::LAST_FUNCTION_SYNTAX_KIND as u8 {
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
pub unsafe fn print_function_syntax_kind(os: *mut ostream, kind: FunctionSyntaxKind) -> *mut ostream {
    print_str(os, function_syntax_kind2_string(kind))
}

rt::forward!(*mut ostream as PrintOpcode<FunctionSyntaxKind>: print_opcode(os: Self, kind: FunctionSyntaxKind) -> Self = print_function_syntax_kind);
