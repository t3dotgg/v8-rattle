// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/code-kind.cc, src/objects/code-kind.h

use crate::src::base::bounds::base_IsInRange_T_T_T_20_971a3;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::flags::flags::v8_flags;
use crate::src::utils::utils::BytecodeOffset;

pub unsafe fn CodeKindToString(kind: CodeKind) -> *const i8 {
    match kind {
        code_kind::BYTECODE_HANDLER => return c"BYTECODE_HANDLER".as_ptr(),
        code_kind::FOR_TESTING => return c"FOR_TESTING".as_ptr(),
        code_kind::FOR_TESTING_JS => return c"FOR_TESTING_JS".as_ptr(),
        code_kind::BUILTIN => return c"BUILTIN".as_ptr(),
        code_kind::REGEXP => return c"REGEXP".as_ptr(),
        code_kind::WASM_FUNCTION => return c"WASM_FUNCTION".as_ptr(),
        code_kind::WASM_TO_CAPI_FUNCTION => return c"WASM_TO_CAPI_FUNCTION".as_ptr(),
        code_kind::WASM_TO_JS_FUNCTION => return c"WASM_TO_JS_FUNCTION".as_ptr(),
        code_kind::JS_TO_WASM_FUNCTION => return c"JS_TO_WASM_FUNCTION".as_ptr(),
        code_kind::C_WASM_ENTRY => return c"C_WASM_ENTRY".as_ptr(),
        code_kind::INTERPRETED_FUNCTION => return c"INTERPRETED_FUNCTION".as_ptr(),
        code_kind::BASELINE => return c"BASELINE".as_ptr(),
        code_kind::MAGLEV => return c"MAGLEV".as_ptr(),
        code_kind::TURBOFAN_JS => return c"TURBOFAN_JS".as_ptr(),
        code_kind::WASM_STACK_ENTRY => return c"WASM_STACK_ENTRY".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// The marker is used to distinguish code variants for profiling.
pub unsafe fn CodeKindToMarker(kind: CodeKind, context_specialized: bool, osr_offset: BytecodeOffset) -> *const i8 {
    match kind {
        code_kind::INTERPRETED_FUNCTION => c"~".as_ptr(),
        code_kind::BASELINE => c"^".as_ptr(),
        code_kind::MAGLEV => {
            if !osr_offset.IsNone() {
                return c"o+".as_ptr();
            }
            if context_specialized { c"+'".as_ptr() } else { c"+".as_ptr() }
        }
        code_kind::TURBOFAN_JS => {
            if !osr_offset.IsNone() {
                return c"o*".as_ptr();
            }
            if context_specialized { c"*'".as_ptr() } else { c"*".as_ptr() }
        }
        _ => rt::EMPTY.as_ptr(),
    }
}

pub type CodeKind = u8;
pub mod code_kind {
    pub const BYTECODE_HANDLER: u8 = 0;
    pub const FOR_TESTING: u8 = 1;
    pub const FOR_TESTING_JS: u8 = 2;
    pub const BUILTIN: u8 = 3;
    pub const REGEXP: u8 = 4;
    pub const WASM_FUNCTION: u8 = 5;
    pub const WASM_TO_CAPI_FUNCTION: u8 = 6;
    pub const WASM_TO_JS_FUNCTION: u8 = 7;
    pub const JS_TO_WASM_FUNCTION: u8 = 8;
    pub const C_WASM_ENTRY: u8 = 9;
    pub const INTERPRETED_FUNCTION: u8 = 10;
    pub const BASELINE: u8 = 11;
    pub const MAGLEV: u8 = 12;
    pub const TURBOFAN_JS: u8 = 13;
    pub const WASM_STACK_ENTRY: u8 = 14;
}

const _: () = assert!(code_kind::INTERPRETED_FUNCTION < code_kind::BASELINE);

const _: () = assert!(code_kind::BASELINE < code_kind::TURBOFAN_JS);

#[inline]
pub unsafe fn CodeKindIsBaselinedJSFunction(kind: CodeKind) -> bool { kind == code_kind::BASELINE }

#[inline]
pub unsafe fn CodeKindIsUnoptimizedJSFunction(kind: CodeKind) -> bool {
    const { assert!(code_kind::INTERPRETED_FUNCTION as i32 + 1 == code_kind::BASELINE as i32) };
    base_IsInRange_T_T_T_20_971a3(kind, code_kind::INTERPRETED_FUNCTION, code_kind::BASELINE)
}

#[inline]
pub unsafe fn CodeKindIsOptimizedJSFunction(kind: CodeKind) -> bool {
    const { assert!(code_kind::MAGLEV as i32 + 1 == code_kind::TURBOFAN_JS as i32) };
    base_IsInRange_T_T_T_20_971a3(kind, code_kind::MAGLEV, code_kind::TURBOFAN_JS)
}

#[inline]
pub unsafe fn CodeKindIsJSFunction(kind: CodeKind) -> bool {
    const { assert!(code_kind::BASELINE as i32 + 1 == code_kind::MAGLEV as i32) };
    base_IsInRange_T_T_T_20_971a3(kind, code_kind::INTERPRETED_FUNCTION, code_kind::TURBOFAN_JS)
}

#[inline]
pub unsafe fn CodeKindIsBuiltinOrJSFunction(kind: CodeKind) -> bool {
    kind == code_kind::BUILTIN || CodeKindIsJSFunction(kind)
}

#[inline]
pub unsafe fn CodeKindCanDeoptimize(kind: CodeKind) -> bool {
    CodeKindIsOptimizedJSFunction(kind) || (kind == code_kind::WASM_FUNCTION && (*v8_flags.p()).wasm_deopt.to_bool())
}

/// TODO(jgruber): Rename or remove this predicate. Currently it means 'is this
/// kind stored either in the FeedbackVector cache, or in the OSR cache?'.
#[inline]
pub unsafe fn CodeKindIsStoredInOptimizedCodeCache(kind: CodeKind) -> bool {
    kind == code_kind::MAGLEV || kind == code_kind::TURBOFAN_JS
}

#[inline]
pub unsafe fn CodeKindUsesBytecodeOrInterpreterData(kind: CodeKind) -> bool { CodeKindIsBaselinedJSFunction(kind) }

#[inline]
pub unsafe fn CodeKindUsesDeoptimizationData(kind: CodeKind) -> bool { CodeKindCanDeoptimize(kind) }

#[inline]
pub unsafe fn CodeKindUsesBytecodeOffsetTable(kind: CodeKind) -> bool { kind == code_kind::BASELINE }

#[inline]
pub unsafe fn CodeKindMayLackSourcePositionTable(kind: CodeKind) -> bool {
    // Either code that uses a bytecode offset table or code that may be embedded
    // in the snapshot, in which case the source position table is cleared.
    CodeKindUsesBytecodeOffsetTable(kind)
        || kind == code_kind::BUILTIN
        || kind == code_kind::BYTECODE_HANDLER
        || kind == code_kind::FOR_TESTING
}

/// The dedicated CodeKindFlag enum represents all code kinds in a format
/// suitable for bit sets.
pub type CodeKindFlag = i32;
pub mod code_kind_flag {
    pub const BYTECODE_HANDLER: i32 = 1;
    pub const FOR_TESTING: i32 = 2;
    pub const FOR_TESTING_JS: i32 = 4;
    pub const BUILTIN: i32 = 8;
    pub const REGEXP: i32 = 16;
    pub const WASM_FUNCTION: i32 = 32;
    pub const WASM_TO_CAPI_FUNCTION: i32 = 64;
    pub const WASM_TO_JS_FUNCTION: i32 = 128;
    pub const JS_TO_WASM_FUNCTION: i32 = 256;
    pub const C_WASM_ENTRY: i32 = 512;
    pub const INTERPRETED_FUNCTION: i32 = 1024;
    pub const BASELINE: i32 = 2048;
    pub const MAGLEV: i32 = 4096;
    pub const TURBOFAN_JS: i32 = 8192;
    pub const WASM_STACK_ENTRY: i32 = 16384;
}

#[inline]
pub unsafe fn CodeKindToCodeKindFlag(kind: CodeKind) -> CodeKindFlag {
    if kind == code_kind::BYTECODE_HANDLER {
        code_kind_flag::BYTECODE_HANDLER
    } else if kind == code_kind::FOR_TESTING {
        code_kind_flag::FOR_TESTING
    } else if kind == code_kind::FOR_TESTING_JS {
        code_kind_flag::FOR_TESTING_JS
    } else if kind == code_kind::BUILTIN {
        code_kind_flag::BUILTIN
    } else if kind == code_kind::REGEXP {
        code_kind_flag::REGEXP
    } else if kind == code_kind::WASM_FUNCTION {
        code_kind_flag::WASM_FUNCTION
    } else if kind == code_kind::WASM_TO_CAPI_FUNCTION {
        code_kind_flag::WASM_TO_CAPI_FUNCTION
    } else if kind == code_kind::WASM_TO_JS_FUNCTION {
        code_kind_flag::WASM_TO_JS_FUNCTION
    } else if kind == code_kind::JS_TO_WASM_FUNCTION {
        code_kind_flag::JS_TO_WASM_FUNCTION
    } else if kind == code_kind::C_WASM_ENTRY {
        code_kind_flag::C_WASM_ENTRY
    } else if kind == code_kind::INTERPRETED_FUNCTION {
        code_kind_flag::INTERPRETED_FUNCTION
    } else if kind == code_kind::BASELINE {
        code_kind_flag::BASELINE
    } else if kind == code_kind::MAGLEV {
        code_kind_flag::MAGLEV
    } else if kind == code_kind::TURBOFAN_JS {
        code_kind_flag::TURBOFAN_JS
    } else if kind == code_kind::WASM_STACK_ENTRY {
        code_kind_flag::WASM_STACK_ENTRY
    } else {
        code_kind_flag::INTERPRETED_FUNCTION
    }
}

pub const kJSFunctionCodeKindsMask: Flags<i32> = Flags::<i32, i32> { mask_: 15360, _of: std::marker::PhantomData };

pub const kOptimizedJSFunctionCodeKindsMask: Flags<i32> =
    Flags::<i32, i32> { mask_: 12288, _of: std::marker::PhantomData };
