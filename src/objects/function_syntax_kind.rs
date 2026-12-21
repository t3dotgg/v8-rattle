// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/function-syntax-kind.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::compiler::operator::OpShl;
use rt::{Place as _, Ptr, Text as _};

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
pub unsafe fn function_syntax_kind2_string(kind: FunctionSyntaxKind) -> Ptr<i8> {
    match kind {
        FunctionSyntaxKind::AnonymousExpression => c"AnonymousExpression".p(),
        FunctionSyntaxKind::NamedExpression => c"NamedExpression".p(),
        FunctionSyntaxKind::Declaration => c"Declaration".p(),
        FunctionSyntaxKind::AccessorOrMethod => c"AccessorOrMethod".p(),
        FunctionSyntaxKind::Wrapped => c"Wrapped".p(),
    }
}

#[inline]
pub unsafe fn print_function_syntax_kind(os: Ptr<ostream>, kind: FunctionSyntaxKind) -> Ptr<ostream> {
    print_str(os, function_syntax_kind2_string(kind))
}

rt::forward!(Ptr<ostream> as OpShl<FunctionSyntaxKind>: op_shl(os: Self, kind: FunctionSyntaxKind) -> Self = print_function_syntax_kind);
