// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/size.h

use crate::include::v8_local_handle::LocalVector;
use crate::include::v8_value::Value;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::handles::handles::DirectHandleVector;
use crate::src::objects::objects::Object;
use crate::src::strings::uri::ResizableBuffer_u8;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;

#[inline]
pub unsafe fn size_string(__c: *const basic_string<i8>) -> usize { <basic_string<i8>>::__Cr_size_const_a6eef(__c) }

#[inline]
pub unsafe fn size_string_view(__c: basic_string_view<i8, char_traits_i8>) -> usize { __c.size() }

#[inline]
pub unsafe fn size_LocalVector_Value(__c: *const LocalVector<Value>) -> usize { LocalVector::<Value>::size(__c) }

#[inline]
pub unsafe fn size_ResizableBuffer_u8(__c: *const ResizableBuffer_u8) -> usize { ResizableBuffer_u8::size(__c) }

#[inline]
pub unsafe fn size_DirectHandleVector_Object(__c: *const DirectHandleVector<Object>) -> usize {
    DirectHandleVector::<Object>::size(__c)
}

#[inline]
pub unsafe fn size_ZoneBuffer(__c: *const ZoneBuffer) -> usize { ZoneBuffer::size(__c) }
