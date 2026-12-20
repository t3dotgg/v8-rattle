// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/code-kind.cc, src/objects/code-kind.h

use std::marker::PhantomData;
use crate::src::base::bounds::is_in_range_code_kind;
use crate::src::base::flags::Flags;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::utils::BytecodeOffset;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CodeKind {
    BYTECODE_HANDLER,
    FOR_TESTING,
    FOR_TESTING_JS,
    BUILTIN,
    REGEXP,
    WASM_FUNCTION,
    WASM_TO_CAPI_FUNCTION,
    WASM_TO_JS_FUNCTION,
    JS_TO_WASM_FUNCTION,
    C_WASM_ENTRY,
    INTERPRETED_FUNCTION,
    BASELINE,
    MAGLEV,
    TURBOFAN_JS,
    WASM_STACK_ENTRY,
}

impl CodeKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::WASM_STACK_ENTRY as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

const _: () = assert!((CodeKind::INTERPRETED_FUNCTION as u8) < CodeKind::BASELINE as u8);

const _: () = assert!((CodeKind::BASELINE as u8) < CodeKind::TURBOFAN_JS as u8);

#[inline]
pub unsafe fn code_kind_is_baselined_js_function(kind: CodeKind) -> bool { matches!(kind, CodeKind::BASELINE) }

#[inline]
pub unsafe fn code_kind_is_unoptimized_js_function(kind: CodeKind) -> bool {
    const { assert!(CodeKind::INTERPRETED_FUNCTION as i32 + 1 == CodeKind::BASELINE as i32) };
    is_in_range_code_kind(kind, CodeKind::INTERPRETED_FUNCTION, CodeKind::BASELINE)
}

#[inline]
pub unsafe fn code_kind_is_optimized_js_function(kind: CodeKind) -> bool {
    const { assert!(CodeKind::MAGLEV as i32 + 1 == CodeKind::TURBOFAN_JS as i32) };
    is_in_range_code_kind(kind, CodeKind::MAGLEV, CodeKind::TURBOFAN_JS)
}

#[inline]
pub unsafe fn code_kind_is_js_function(kind: CodeKind) -> bool {
    const { assert!(CodeKind::BASELINE as i32 + 1 == CodeKind::MAGLEV as i32) };
    is_in_range_code_kind(kind, CodeKind::INTERPRETED_FUNCTION, CodeKind::TURBOFAN_JS)
}

#[inline]
pub unsafe fn code_kind_is_builtin_or_js_function(kind: CodeKind) -> bool {
    matches!(kind, CodeKind::BUILTIN) || code_kind_is_js_function(kind)
}

#[inline]
pub unsafe fn code_kind_can_deoptimize(kind: CodeKind) -> bool {
    code_kind_is_optimized_js_function(kind)
        || (matches!(kind, CodeKind::WASM_FUNCTION) && V8_FLAGS.wasm_deopt.to_value())
}

/// TODO(jgruber): Rename or remove this predicate. Currently it means 'is this
/// kind stored either in the FeedbackVector cache, or in the OSR cache?'.
#[inline]
pub unsafe fn code_kind_is_stored_in_optimized_code_cache(kind: CodeKind) -> bool {
    matches!(kind, CodeKind::MAGLEV | CodeKind::TURBOFAN_JS)
}

#[inline]
pub unsafe fn code_kind_uses_bytecode_or_interpreter_data(kind: CodeKind) -> bool {
    code_kind_is_baselined_js_function(kind)
}

#[inline]
pub unsafe fn code_kind_uses_deoptimization_data(kind: CodeKind) -> bool { code_kind_can_deoptimize(kind) }

#[inline]
pub unsafe fn code_kind_uses_bytecode_offset_table(kind: CodeKind) -> bool { matches!(kind, CodeKind::BASELINE) }

#[inline]
pub unsafe fn code_kind_may_lack_source_position_table(kind: CodeKind) -> bool {
    // Either code that uses a bytecode offset table or code that may be embedded
    // in the snapshot, in which case the source position table is cleared.
    code_kind_uses_bytecode_offset_table(kind)
        || matches!(kind, CodeKind::BUILTIN | CodeKind::BYTECODE_HANDLER | CodeKind::FOR_TESTING)
}

/// The dedicated CodeKindFlag enum represents all code kinds in a format
/// suitable for bit sets.
pub type CodeKindFlag = i32;
pub mod code_kind_flag {
    pub const BYTECODE_HANDLER: i32 = 1 << super::CodeKind::BYTECODE_HANDLER as i32;
    pub const FOR_TESTING: i32 = 1 << super::CodeKind::FOR_TESTING as i32;
    pub const FOR_TESTING_JS: i32 = 1 << super::CodeKind::FOR_TESTING_JS as i32;
    pub const BUILTIN: i32 = 1 << super::CodeKind::BUILTIN as i32;
    pub const REGEXP: i32 = 1 << super::CodeKind::REGEXP as i32;
    pub const WASM_FUNCTION: i32 = 1 << super::CodeKind::WASM_FUNCTION as i32;
    pub const WASM_TO_CAPI_FUNCTION: i32 = 1 << super::CodeKind::WASM_TO_CAPI_FUNCTION as i32;
    pub const WASM_TO_JS_FUNCTION: i32 = 1 << super::CodeKind::WASM_TO_JS_FUNCTION as i32;
    pub const JS_TO_WASM_FUNCTION: i32 = 1 << super::CodeKind::JS_TO_WASM_FUNCTION as i32;
    pub const C_WASM_ENTRY: i32 = 1 << super::CodeKind::C_WASM_ENTRY as i32;
    pub const INTERPRETED_FUNCTION: i32 = 1 << super::CodeKind::INTERPRETED_FUNCTION as i32;
    pub const BASELINE: i32 = 1 << super::CodeKind::BASELINE as i32;
    pub const MAGLEV: i32 = 1 << super::CodeKind::MAGLEV as i32;
    pub const TURBOFAN_JS: i32 = 1 << super::CodeKind::TURBOFAN_JS as i32;
    pub const WASM_STACK_ENTRY: i32 = 1 << super::CodeKind::WASM_STACK_ENTRY as i32;
}

#[inline]
pub unsafe fn code_kind_to_code_kind_flag(kind: CodeKind) -> CodeKindFlag {
    if matches!(kind, CodeKind::BYTECODE_HANDLER) {
        code_kind_flag::BYTECODE_HANDLER
    } else if matches!(kind, CodeKind::FOR_TESTING) {
        code_kind_flag::FOR_TESTING
    } else if matches!(kind, CodeKind::FOR_TESTING_JS) {
        code_kind_flag::FOR_TESTING_JS
    } else if matches!(kind, CodeKind::BUILTIN) {
        code_kind_flag::BUILTIN
    } else if matches!(kind, CodeKind::REGEXP) {
        code_kind_flag::REGEXP
    } else if matches!(kind, CodeKind::WASM_FUNCTION) {
        code_kind_flag::WASM_FUNCTION
    } else if matches!(kind, CodeKind::WASM_TO_CAPI_FUNCTION) {
        code_kind_flag::WASM_TO_CAPI_FUNCTION
    } else if matches!(kind, CodeKind::WASM_TO_JS_FUNCTION) {
        code_kind_flag::WASM_TO_JS_FUNCTION
    } else if matches!(kind, CodeKind::JS_TO_WASM_FUNCTION) {
        code_kind_flag::JS_TO_WASM_FUNCTION
    } else if matches!(kind, CodeKind::C_WASM_ENTRY) {
        code_kind_flag::C_WASM_ENTRY
    } else if matches!(kind, CodeKind::INTERPRETED_FUNCTION) {
        code_kind_flag::INTERPRETED_FUNCTION
    } else if matches!(kind, CodeKind::BASELINE) {
        code_kind_flag::BASELINE
    } else if matches!(kind, CodeKind::MAGLEV) {
        code_kind_flag::MAGLEV
    } else if matches!(kind, CodeKind::TURBOFAN_JS) {
        code_kind_flag::TURBOFAN_JS
    } else if matches!(kind, CodeKind::WASM_STACK_ENTRY) {
        code_kind_flag::WASM_STACK_ENTRY
    } else {
        code_kind_flag::INTERPRETED_FUNCTION
    }
}

pub const JS_FUNCTION_CODE_KINDS_MASK: Flags<i32, i32, i32> = Flags::<i32, i32, i32> { mask: 15360, _of: PhantomData };

pub const OPTIMIZED_JS_FUNCTION_CODE_KINDS_MASK: Flags<i32, i32, i32> =
    Flags::<i32, i32, i32> { mask: 12288, _of: PhantomData };

pub unsafe fn code_kind_to_string(kind: CodeKind) -> *const i8 {
    match kind {
        CodeKind::BYTECODE_HANDLER => c"BYTECODE_HANDLER".as_ptr(),
        CodeKind::FOR_TESTING => c"FOR_TESTING".as_ptr(),
        CodeKind::FOR_TESTING_JS => c"FOR_TESTING_JS".as_ptr(),
        CodeKind::BUILTIN => c"BUILTIN".as_ptr(),
        CodeKind::REGEXP => c"REGEXP".as_ptr(),
        CodeKind::WASM_FUNCTION => c"WASM_FUNCTION".as_ptr(),
        CodeKind::WASM_TO_CAPI_FUNCTION => c"WASM_TO_CAPI_FUNCTION".as_ptr(),
        CodeKind::WASM_TO_JS_FUNCTION => c"WASM_TO_JS_FUNCTION".as_ptr(),
        CodeKind::JS_TO_WASM_FUNCTION => c"JS_TO_WASM_FUNCTION".as_ptr(),
        CodeKind::C_WASM_ENTRY => c"C_WASM_ENTRY".as_ptr(),
        CodeKind::INTERPRETED_FUNCTION => c"INTERPRETED_FUNCTION".as_ptr(),
        CodeKind::BASELINE => c"BASELINE".as_ptr(),
        CodeKind::MAGLEV => c"MAGLEV".as_ptr(),
        CodeKind::TURBOFAN_JS => c"TURBOFAN_JS".as_ptr(),
        CodeKind::WASM_STACK_ENTRY => c"WASM_STACK_ENTRY".as_ptr(),
    }
}

/// The marker is used to distinguish code variants for profiling.
pub unsafe fn code_kind_to_marker(kind: CodeKind, context_specialized: bool, osr_offset: BytecodeOffset) -> *const i8 {
    match kind {
        CodeKind::INTERPRETED_FUNCTION => c"~".as_ptr(),
        CodeKind::BASELINE => c"^".as_ptr(),
        CodeKind::MAGLEV => {
            if !osr_offset.is_none() {
                rt::dcheck!(!context_specialized);
                return c"o+".as_ptr();
            }
            if context_specialized { c"+'".as_ptr() } else { c"+".as_ptr() }
        }
        CodeKind::TURBOFAN_JS => {
            if !osr_offset.is_none() {
                rt::dcheck!(!context_specialized);
                return c"o*".as_ptr();
            }
            if context_specialized { c"*'".as_ptr() } else { c"*".as_ptr() }
        }
        _ => rt::EMPTY.as_ptr(),
    }
}
