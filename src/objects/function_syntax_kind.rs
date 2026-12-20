// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/function-syntax-kind.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::logging::V8_Fatal;

pub type FunctionSyntaxKind = u8;
pub mod function_syntax_kind {
    pub const kAnonymousExpression: u8 = 0;
    pub const kNamedExpression: u8 = 1;
    pub const kDeclaration: u8 = 2;
    pub const kAccessorOrMethod: u8 = 3;
    pub const kWrapped: u8 = 4;
    pub const kLastFunctionSyntaxKind: u8 = kWrapped;
}

#[inline]
pub unsafe fn FunctionSyntaxKind2String(kind: FunctionSyntaxKind) -> *const i8 {
    match kind {
        function_syntax_kind::kAnonymousExpression => return c"AnonymousExpression".as_ptr(),
        function_syntax_kind::kNamedExpression => return c"NamedExpression".as_ptr(),
        function_syntax_kind::kDeclaration => return c"Declaration".as_ptr(),
        function_syntax_kind::kAccessorOrMethod => return c"AccessorOrMethod".as_ptr(),
        function_syntax_kind::kWrapped => return c"Wrapped".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[inline]
pub unsafe fn op_shl(os: *mut ostream, kind: FunctionSyntaxKind) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, FunctionSyntaxKind2String(kind))
}
