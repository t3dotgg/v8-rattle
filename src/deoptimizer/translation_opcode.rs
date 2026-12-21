// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/translation-opcode.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TranslationOpcode {
    INTERPRETED_FRAME_WITH_RETURN,
    INTERPRETED_FRAME_WITHOUT_RETURN,
    JAVASCRIPT_BUILTIN_CONTINUATION_FRAME,
    JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME,
    CONSTRUCT_CREATE_STUB_FRAME,
    CONSTRUCT_INVOKE_STUB_FRAME,
    BUILTIN_CONTINUATION_FRAME,
    JS_TO_WASM_BUILTIN_CONTINUATION_FRAME,
    WASM_INLINED_INTO_JS_FRAME,
    LIFTOFF_FRAME,
    INLINED_EXTRA_ARGUMENTS,
    ARGUMENTS_ELEMENTS,
    ARGUMENTS_LENGTH,
    REST_LENGTH,
    BEGIN_WITHOUT_FEEDBACK,
    BEGIN_WITH_FEEDBACK,
    BOOL_REGISTER,
    BOOL_STACK_SLOT,
    CAPTURED_OBJECT,
    STRING_CONCAT,
    DOUBLE_LITERAL,
    DOUBLE_REGISTER,
    DOUBLE_STACK_SLOT,
    SIMD128_STACK_SLOT,
    HOLEY_DOUBLE_LITERAL,
    HOLEY_DOUBLE_REGISTER,
    HOLEY_DOUBLE_STACK_SLOT,
    SIMD128_REGISTER,
    DUPLICATED_OBJECT,
    FLOAT_REGISTER,
    FLOAT_STACK_SLOT,
    INT32_REGISTER,
    INT32_REGISTER_WITH_OFFSET,
    INT32_STACK_SLOT,
    INT32_STACK_SLOT_WITH_OFFSET,
    INT64_REGISTER,
    INT64_STACK_SLOT,
    SIGNED_BIGINT64_REGISTER,
    SIGNED_BIGINT64_STACK_SLOT,
    UNSIGNED_BIGINT64_REGISTER,
    UNSIGNED_BIGINT64_STACK_SLOT,
    OPTIMIZED_OUT,
    LITERAL,
    REGISTER,
    TAGGED_STACK_SLOT,
    UINT32_REGISTER,
    UINT32_STACK_SLOT,
    UPDATE_FEEDBACK,
    MATCH_PREVIOUS_TRANSLATION,
}

impl TranslationOpcode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::INTERPRETED_FRAME_WITH_RETURN as i32 || number > Self::MATCH_PREVIOUS_TRANSLATION as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub const NUM_TRANSLATION_OPCODES: i32 = 49;

pub const NUM_TRANSLATION_JS_FRAME_OPCODES: i32 = 4;

pub const NUM_TRANSLATION_FRAME_OPCODES: i32 = NUM_TRANSLATION_JS_FRAME_OPCODES + 7;

#[inline]
pub unsafe fn translation_opcode_operand_count(o: TranslationOpcode) -> i32 {
    *TRANSLATION_OPCODE_OPERAND_COUNT_COUNTS.p().cast::<i32>().offset(o as isize)
}

pub static TRANSLATION_OPCODE_OPERAND_COUNT_COUNTS: rt::Const<[i32; 49]> = rt::Const::new([
    6, 4, 3, 3, 2, 1, 3, 4, 3, 3, 3, 1, 0, 0, 3, 3, 1, 1, 1, 0, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1,
    1, 1, 1, 0, 1, 1, 1, 1, 1, 2, 1,
]);

pub const MAX_TRANSLATION_OPERAND_COUNT: i32 = 6;

const _: () = assert!(0 <= MAX_TRANSLATION_OPERAND_COUNT);

const _: () = assert!(1 <= MAX_TRANSLATION_OPERAND_COUNT);

const _: () = assert!(2 <= MAX_TRANSLATION_OPERAND_COUNT);

const _: () = assert!(3 <= MAX_TRANSLATION_OPERAND_COUNT);

const _: () = assert!(4 <= MAX_TRANSLATION_OPERAND_COUNT);

const _: () = assert!(6 <= MAX_TRANSLATION_OPERAND_COUNT);

#[inline]
pub unsafe fn translation_opcode_is_begin(o: TranslationOpcode) -> bool {
    matches!(o, TranslationOpcode::BEGIN_WITH_FEEDBACK | TranslationOpcode::BEGIN_WITHOUT_FEEDBACK)
}

#[inline]
pub unsafe fn is_translation_frame_opcode(o: TranslationOpcode) -> bool {
    const { assert!(0 == TranslationOpcode::INTERPRETED_FRAME_WITH_RETURN as i32) };
    const { assert!(NUM_TRANSLATION_JS_FRAME_OPCODES < NUM_TRANSLATION_FRAME_OPCODES) };
    (o as i32) < NUM_TRANSLATION_FRAME_OPCODES
}

#[inline]
pub unsafe fn is_translation_js_frame_opcode(o: TranslationOpcode) -> bool {
    const { assert!(NUM_TRANSLATION_JS_FRAME_OPCODES == TranslationOpcode::CONSTRUCT_CREATE_STUB_FRAME as i32) };
    (o as i32) < NUM_TRANSLATION_JS_FRAME_OPCODES
}

#[inline]
pub unsafe fn is_translation_interpreter_frame_opcode(o: TranslationOpcode) -> bool {
    matches!(o, TranslationOpcode::INTERPRETED_FRAME_WITH_RETURN | TranslationOpcode::INTERPRETED_FRAME_WITHOUT_RETURN)
}
