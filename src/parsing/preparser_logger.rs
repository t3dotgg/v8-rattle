// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/preparser-logger.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserLogger {
    pub end: i32,
    /// For function entries.
    pub num_parameters: i32,
    pub function_length: i32,
    pub num_inner_infos: i32,
}

impl PreParserLogger {
    #[inline]
    pub unsafe fn new() -> Self { Self { end: -1, num_parameters: -1, function_length: -1, num_inner_infos: -1 } }

    #[inline]
    pub unsafe fn log_function(
        this: *mut Self,
        end: i32,
        num_parameters: i32,
        function_length: i32,
        num_inner_infos: i32,
    ) {
        (*this).end = end;
        (*this).num_parameters = num_parameters;
        (*this).function_length = function_length;
        (*this).num_inner_infos = num_inner_infos;
    }

    #[inline]
    pub unsafe fn end(self) -> i32 { self.end }

    #[inline]
    pub unsafe fn num_parameters(self) -> i32 { self.num_parameters }

    #[inline]
    pub unsafe fn function_length(self) -> i32 { self.function_length }

    #[inline]
    pub unsafe fn num_inner_infos(self) -> i32 { self.num_inner_infos }
}
