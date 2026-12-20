// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/preparser-logger.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserLogger {
    pub end_: i32,
    /// For function entries.
    pub num_parameters_: i32,
    pub function_length_: i32,
    pub num_inner_infos_: i32,
}

impl PreParserLogger {
    #[inline]
    pub unsafe fn new() -> Self { Self { end_: -1, num_parameters_: -1, function_length_: -1, num_inner_infos_: -1 } }

    #[inline]
    pub unsafe fn LogFunction(
        this: *mut Self,
        end: i32,
        num_parameters: i32,
        function_length: i32,
        num_inner_infos: i32,
    ) {
        (*this).end_ = end;
        (*this).num_parameters_ = num_parameters;
        (*this).function_length_ = function_length;
        (*this).num_inner_infos_ = num_inner_infos;
    }

    #[inline]
    pub unsafe fn end(self) -> i32 { self.end_ }

    #[inline]
    pub unsafe fn num_parameters(self) -> i32 { self.num_parameters_ }

    #[inline]
    pub unsafe fn function_length(self) -> i32 { self.function_length_ }

    #[inline]
    pub unsafe fn num_inner_infos(self) -> i32 { self.num_inner_infos_ }
}
