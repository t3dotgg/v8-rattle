// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/parse-info.cc, src/parsing/parse-info.h
// What libv8.so has in another form than src/parsing/parse_info.rs, or alone.

use super::*;

/// A container for the inputs, configuration options, and outputs of parsing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseInfo {
    /// ------------- Inputs to parsing and scope analysis -----------------------
    pub flags: UnoptimizedCompileFlags,
    pub state: *mut UnoptimizedCompileState,
    pub reusable_state: *mut ReusableUnoptimizedCompileState,
    pub extension: *mut Extension,
    pub script_scope: *mut DeclarationScope,
    pub stack_limit: usize,
    pub parameters_end_pos: i32,
    pub max_info_id: i32,
    pub compile_hint_callback: Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>,
    pub compile_hint_callback_data: *mut rt::c_void,
    /// ----------- Inputs+Outputs of parsing and scope analysis -----------------
    pub character_stream: unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    pub consumed_preparse_data: unique_ptr<ConsumedPreparseData, default_delete<ConsumedPreparseData>>,
    pub function_name: *const AstRawString,
    pub runtime_call_stats: *mut RuntimeCallStats,
    /// Used when block coverage is enabled.
    pub source_range_map: *mut SourceRangeMap,
    /// ----------- Output of parsing and scope analysis ------------------------
    pub literal: *mut FunctionLiteral,
    pub bits: u8,
}

impl ParseInfo {
    #[inline]
    pub unsafe fn set_compile_hint_callback_and_data(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>,
        data: *mut rt::c_void,
    ) {
        (*this).compile_hint_callback = callback;
        (*this).compile_hint_callback_data = data;
    }

    #[inline]
    pub unsafe fn compile_hint_callback(
        this: *const Self,
    ) -> Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool> {
        (*this).compile_hint_callback
    }
}
