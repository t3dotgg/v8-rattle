// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-debug.h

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
    /// This method will return Message::kNoLineNumberInfo if it is unable to
    /// retrieve the line number, or if kLineNumber was not passed as an option
    /// when capturing the StackTrace.
    #[inline]
    pub unsafe fn GetLineNumber(this: *const Self) -> i32 {
        Location::GetLineNumber(&mut Self::GetLocation(this)).wrapping_add(1)
    }

    /// *
    /// Returns the 1-based column offset on the line for the associated function
    /// call.
    /// This method will return Message::kNoColumnInfo if it is unable to retrieve
    /// the column number, or if kColumnOffset was not passed as an option when
    /// capturing the StackTrace.
    #[inline]
    pub unsafe fn GetColumn(this: *const Self) -> i32 {
        Location::GetColumnNumber(&mut Self::GetLocation(this)).wrapping_add(1)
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
pub type StackTrace_StackTraceOptions = u32;
impl StackTrace {
    pub const kLineNumber: StackTrace_StackTraceOptions = 1;
    pub const kColumnOffset: StackTrace_StackTraceOptions = (1 << 1) | StackTrace::kLineNumber;
    pub const kScriptName: StackTrace_StackTraceOptions = 1 << 2;
    pub const kFunctionName: StackTrace_StackTraceOptions = 1 << 3;
    pub const kIsEval: StackTrace_StackTraceOptions = 1 << 4;
    pub const kIsConstructor: StackTrace_StackTraceOptions = 1 << 5;
    pub const kScriptNameOrSourceURL: StackTrace_StackTraceOptions = 1 << 6;
    pub const kScriptId: StackTrace_StackTraceOptions = 1 << 7;
    pub const kExposeFramesAcrossSecurityOrigins: StackTrace_StackTraceOptions = 1 << 8;
    pub const kOverview: StackTrace_StackTraceOptions =
        StackTrace::kLineNumber | StackTrace::kColumnOffset | StackTrace::kScriptName | StackTrace::kFunctionName;
    pub const kDetailed: StackTrace_StackTraceOptions =
        StackTrace::kOverview | StackTrace::kIsEval | StackTrace::kIsConstructor | StackTrace::kScriptNameOrSourceURL;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTrace_ScriptIdAndContext {
    pub id: i32,
    pub context: Local<Context>,
}

impl StackTrace_ScriptIdAndContext {
    #[inline]
    pub unsafe fn new() -> Self { Self { id: 0, context: Local::<Context>::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTrace_ScriptData {
    pub id: i32,
    pub function: Local<Function>,
    pub context: Local<Context>,
}

impl StackTrace_ScriptData {
    #[inline]
    pub unsafe fn new() -> Self { Self { id: 0, function: Local::<Function>::new(), context: Local::<Context>::new() } }
}
