// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/translation-opcode.h

pub type TranslationOpcode = i32;
pub mod translation_opcode {
    pub const INTERPRETED_FRAME_WITH_RETURN: i32 = 0;
    pub const INTERPRETED_FRAME_WITHOUT_RETURN: i32 = 1;
    pub const JAVASCRIPT_BUILTIN_CONTINUATION_FRAME: i32 = 2;
    pub const JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME: i32 = 3;
    pub const CONSTRUCT_CREATE_STUB_FRAME: i32 = 4;
    pub const CONSTRUCT_INVOKE_STUB_FRAME: i32 = 5;
    pub const BUILTIN_CONTINUATION_FRAME: i32 = 6;
    pub const JS_TO_WASM_BUILTIN_CONTINUATION_FRAME: i32 = 7;
    pub const WASM_INLINED_INTO_JS_FRAME: i32 = 8;
    pub const LIFTOFF_FRAME: i32 = 9;
    pub const INLINED_EXTRA_ARGUMENTS: i32 = 10;
    pub const ARGUMENTS_ELEMENTS: i32 = 11;
    pub const ARGUMENTS_LENGTH: i32 = 12;
    pub const REST_LENGTH: i32 = 13;
    pub const BEGIN_WITHOUT_FEEDBACK: i32 = 14;
    pub const BEGIN_WITH_FEEDBACK: i32 = 15;
    pub const BOOL_REGISTER: i32 = 16;
    pub const BOOL_STACK_SLOT: i32 = 17;
    pub const CAPTURED_OBJECT: i32 = 18;
    pub const STRING_CONCAT: i32 = 19;
    pub const DOUBLE_LITERAL: i32 = 20;
    pub const DOUBLE_REGISTER: i32 = 21;
    pub const DOUBLE_STACK_SLOT: i32 = 22;
    pub const SIMD128_STACK_SLOT: i32 = 23;
    pub const HOLEY_DOUBLE_LITERAL: i32 = 24;
    pub const HOLEY_DOUBLE_REGISTER: i32 = 25;
    pub const HOLEY_DOUBLE_STACK_SLOT: i32 = 26;
    pub const SIMD128_REGISTER: i32 = 27;
    pub const DUPLICATED_OBJECT: i32 = 28;
    pub const FLOAT_REGISTER: i32 = 29;
    pub const FLOAT_STACK_SLOT: i32 = 30;
    pub const INT32_REGISTER: i32 = 31;
    pub const INT32_STACK_SLOT: i32 = 32;
    pub const INT64_REGISTER: i32 = 33;
    pub const INT64_STACK_SLOT: i32 = 34;
    pub const SIGNED_BIGINT64_REGISTER: i32 = 35;
    pub const SIGNED_BIGINT64_STACK_SLOT: i32 = 36;
    pub const UNSIGNED_BIGINT64_REGISTER: i32 = 37;
    pub const UNSIGNED_BIGINT64_STACK_SLOT: i32 = 38;
    pub const OPTIMIZED_OUT: i32 = 39;
    pub const LITERAL: i32 = 40;
    pub const REGISTER: i32 = 41;
    pub const TAGGED_STACK_SLOT: i32 = 42;
    pub const UINT32_REGISTER: i32 = 43;
    pub const UINT32_STACK_SLOT: i32 = 44;
    pub const UPDATE_FEEDBACK: i32 = 45;
    pub const MATCH_PREVIOUS_TRANSLATION: i32 = 46;
}

pub const kNumTranslationOpcodes: i32 = 47;

pub const kNumTranslationJsFrameOpcodes: i32 = 4;

pub const kNumTranslationFrameOpcodes: i32 = kNumTranslationJsFrameOpcodes + 7;

#[inline]
pub unsafe fn TranslationOpcodeOperandCount(o: TranslationOpcode) -> i32 {
    *(TranslationOpcodeOperandCount_counts.p() as *const i32).offset(o as isize)
}

pub static TranslationOpcodeOperandCount_counts: rt::Const<[i32; 47]> = rt::Const::new([
    6, 4, 3, 3, 2, 1, 3, 4, 3, 3, 3, 1, 0, 0, 3, 3, 1, 1, 1, 0, 2, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 0, 1, 1, 1, 1, 1, 2, 1,
]);

pub const kMaxTranslationOperandCount: i32 = 6;

const _: () = assert!(0 <= kMaxTranslationOperandCount);

const _: () = assert!(1 <= kMaxTranslationOperandCount);

const _: () = assert!(2 <= kMaxTranslationOperandCount);

const _: () = assert!(3 <= kMaxTranslationOperandCount);

const _: () = assert!(4 <= kMaxTranslationOperandCount);

const _: () = assert!(6 <= kMaxTranslationOperandCount);

#[inline]
pub unsafe fn TranslationOpcodeIsBegin(o: TranslationOpcode) -> bool {
    o == translation_opcode::BEGIN_WITH_FEEDBACK || o == translation_opcode::BEGIN_WITHOUT_FEEDBACK
}

#[inline]
pub unsafe fn IsTranslationFrameOpcode(o: TranslationOpcode) -> bool {
    const { assert!(0 == translation_opcode::INTERPRETED_FRAME_WITH_RETURN) };
    const { assert!(kNumTranslationJsFrameOpcodes < kNumTranslationFrameOpcodes) };
    o < kNumTranslationFrameOpcodes
}

#[inline]
pub unsafe fn IsTranslationJsFrameOpcode(o: TranslationOpcode) -> bool {
    const { assert!(kNumTranslationJsFrameOpcodes == translation_opcode::CONSTRUCT_CREATE_STUB_FRAME) };
    o < kNumTranslationJsFrameOpcodes
}

#[inline]
pub unsafe fn IsTranslationInterpreterFrameOpcode(o: TranslationOpcode) -> bool {
    o == translation_opcode::INTERPRETED_FRAME_WITH_RETURN || o == translation_opcode::INTERPRETED_FRAME_WITHOUT_RETURN
}
