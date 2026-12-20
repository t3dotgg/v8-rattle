// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/in_out_result.h

use crate::lib::__iterator::ostream_iterator::ostream_iterator_string;
use crate::lib::__iterator::wrap_iter::__wrap_iter_string_ptr;
use crate::lib::string::string;
use crate::src::d8::async_hooks_wrapper::AsyncContext;
use crate::src::d8::copies::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::src::d8::copies::lib::tuple::tuple_Global_Promise_67ea;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e94b {
    pub __in_: __wrap_iter_string_ptr,
    pub __out_: ostream_iterator_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_string_ptr_a778 {
    pub __in_: *mut string,
    pub __out_: ostream_iterator_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_ac9c {
    pub __in_: *mut tuple_Global_Promise_67ea,
    pub __out_: *mut tuple_Global_Promise_67ea,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_da2f {
    pub __in_: *mut unique_ptr_SerializationData,
    pub __out_: *mut unique_ptr_SerializationData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_1bf1 {
    pub __in_: *mut *mut AsyncContext,
    pub __out_: *mut *mut AsyncContext,
}
