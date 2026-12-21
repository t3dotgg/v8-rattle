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
    pub state: Ptr<UnoptimizedCompileState>,
    pub reusable_state: Ptr<ReusableUnoptimizedCompileState>,
    pub extension: Ptr<Extension>,
    pub script_scope: Ptr<DeclarationScope>,
    pub stack_limit: usize,
    pub parameters_end_pos: i32,
    pub max_info_id: i32,
    pub compile_hint_callback: Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>,
    pub compile_hint_callback_data: Ptr<rt::c_void>,
    /// ----------- Inputs+Outputs of parsing and scope analysis -----------------
    pub character_stream: unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    pub consumed_preparse_data: unique_ptr<ConsumedPreparseData, default_delete<ConsumedPreparseData>>,
    pub parallel_preparser: unique_ptr<ParallelPreparser, default_delete<ParallelPreparser>>,
    pub function_name: Ptr<AstRawString>,
    pub runtime_call_stats: Ptr<RuntimeCallStats>,
    /// Used when block coverage is enabled.
    pub source_range_map: Ptr<SourceRangeMap>,
    /// ----------- Output of parsing and scope analysis ------------------------
    pub literal: Ptr<FunctionLiteral>,
    pub bits: u8,
}

impl ParseInfo {
    #[inline]
    pub unsafe fn set_compile_hint_callback_and_data(
        &self,
        callback: Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>,
        data: Ptr<rt::c_void>,
    ) {
        self.m().compile_hint_callback = callback;
        self.m().compile_hint_callback_data = data;
    }

    #[inline]
    pub unsafe fn compile_hint_callback(&self) -> Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool> {
        self.compile_hint_callback
    }
}
