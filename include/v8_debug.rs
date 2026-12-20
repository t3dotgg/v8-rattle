// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-debug.h

use crate::experimental::redline::fast::scope::New;
use crate::include::v8_context::Context;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::Local;
use crate::include::v8_script::Location;

/// *
/// A single JavaScript stack frame.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrame {
    pub _empty: u8,
}

impl StackFrame {
    /// *
    /// Returns the number, 1-based, of the line for the associate function call.
    /// This method will return Message::NO_LINE_NUMBER_INFO if it is unable to
    /// retrieve the line number, or if LINE_NUMBER was not passed as an option
    /// when capturing the StackTrace.
    #[inline]
    pub unsafe fn get_line_number(this: *const Self) -> i32 {
        Location::get_line_number(&mut Self::get_location(this)).wrapping_add(1)
    }

    /// *
    /// Returns the 1-based column offset on the line for the associated function
    /// call.
    /// This method will return Message::NO_COLUMN_INFO if it is unable to retrieve
    /// the column number, or if COLUMN_OFFSET was not passed as an option when
    /// capturing the StackTrace.
    #[inline]
    pub unsafe fn get_column(this: *const Self) -> i32 {
        Location::get_column_number(&mut Self::get_location(this)).wrapping_add(1)
    }
}

/// *
/// Representation of a JavaScript stack trace. The information collected is a
/// snapshot of the execution stack and the information remains valid after
/// execution continues.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTrace {
    pub _empty: u8,
}

/// *
/// Flags that determine what information is placed captured for each
/// StackFrame when grabbing the current stack trace.
/// Note: these options are deprecated and we always collect all available
/// information (kDetailed).
pub type StackTraceOptions = u32;
impl StackTrace {
    pub const LINE_NUMBER: StackTraceOptions = 1;
    pub const COLUMN_OFFSET: StackTraceOptions = (1 << 1) | Self::LINE_NUMBER;
    pub const SCRIPT_NAME: StackTraceOptions = 1 << 2;
    pub const FUNCTION_NAME: StackTraceOptions = 1 << 3;
    pub const IS_EVAL: StackTraceOptions = 1 << 4;
    pub const IS_CONSTRUCTOR: StackTraceOptions = 1 << 5;
    pub const SCRIPT_NAME_OR_SOURCE_URL: StackTraceOptions = 1 << 6;
    pub const SCRIPT_ID: StackTraceOptions = 1 << 7;
    pub const EXPOSE_FRAMES_ACROSS_SECURITY_ORIGINS: StackTraceOptions = 1 << 8;
    pub const OVERVIEW: StackTraceOptions =
        Self::LINE_NUMBER | Self::COLUMN_OFFSET | Self::SCRIPT_NAME | Self::FUNCTION_NAME;
    pub const DETAILED: StackTraceOptions =
        Self::OVERVIEW | Self::IS_EVAL | Self::IS_CONSTRUCTOR | Self::SCRIPT_NAME_OR_SOURCE_URL;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptIdAndContext {
    pub id: i32,
    pub context: Local<Context>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceScriptData {
    pub id: i32,
    pub function: Local<Function>,
    pub context: Local<Context>,
}

impl ScriptIdAndContext {
    #[inline]
    pub unsafe fn new() -> Self { Self { id: 0, context: Local::<Context>::new() } }
}

impl StackTraceScriptData {
    #[inline]
    pub unsafe fn new() -> Self { Self { id: 0, function: Local::<Function>::new(), context: Local::<Context>::new() } }
}

impl New for ScriptIdAndContext {
    #[inline(always)]
    unsafe fn new() -> Self { ScriptIdAndContext::new() }
}

impl New for StackTraceScriptData {
    #[inline(always)]
    unsafe fn new() -> Self { StackTraceScriptData::new() }
}
