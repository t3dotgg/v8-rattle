// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-flags-and-tokens.cc, src/interpreter/bytecode-flags-and-tokens.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::ast::ast::Literal;
use crate::src::ast::ast_value_factory::AstStringConstants;
use crate::src::base::bit_field::{
    BitField_bool_0_1, BitField_bool_0_1_u8, BitField_bool_1_1, BitField_bool_1_1_u8, BitField_bool_5_1_u8,
    BitField_i32_0_5_u8, base_kShift_185f4, base_kShift_41d33, base_kShift_aba77,
};
use crate::src::common::globals::{LanguageMode, LookupHoistingMode};

impl CreateArrayLiteralFlags {
    pub unsafe fn Encode(use_fast_shallow_clone: bool, runtime_flags: i32) -> u8 {
        let mut result = BitField_i32_0_5_u8::base_encode_i32_d7a86(runtime_flags);
        result |= BitField_bool_5_1_u8::base_encode_bool_14005::<{ base_kShift_aba77 }>(use_fast_shallow_clone);
        result
    }
}

impl CreateObjectLiteralFlags {
    pub unsafe fn Encode(runtime_flags: i32, fast_clone_supported: bool) -> u8 {
        let mut result = BitField_i32_0_5_u8::base_encode_i32_d7a86(runtime_flags);
        result |= BitField_bool_5_1_u8::base_encode_bool_14005::<{ base_kShift_aba77 }>(fast_clone_supported);
        result
    }
}

impl CreateClosureFlags {
    pub unsafe fn Encode(is_function_scope: bool) -> u8 {
        BitField_bool_0_1_u8::base_encode_bool_14005::<{ base_kShift_185f4 }>(is_function_scope)
    }
}

impl TestTypeOfFlags {
    pub unsafe fn GetFlagForLiteral(
        ast_constants: *const AstStringConstants,
        literal: *mut Literal,
    ) -> TestTypeOfFlags_LiteralFlag {
        let raw_literal = Literal::AsRawString(literal);
        if raw_literal == AstStringConstants::number_string(ast_constants) {
            test_type_of_flags_literal_flag::kNumber
        } else if raw_literal == AstStringConstants::string_string(ast_constants) {
            test_type_of_flags_literal_flag::kString
        } else if raw_literal == AstStringConstants::symbol_string(ast_constants) {
            test_type_of_flags_literal_flag::kSymbol
        } else if raw_literal == AstStringConstants::boolean_string(ast_constants) {
            test_type_of_flags_literal_flag::kBoolean
        } else if raw_literal == AstStringConstants::bigint_string(ast_constants) {
            test_type_of_flags_literal_flag::kBigInt
        } else if raw_literal == AstStringConstants::undefined_string(ast_constants) {
            test_type_of_flags_literal_flag::kUndefined
        } else if raw_literal == AstStringConstants::function_string(ast_constants) {
            test_type_of_flags_literal_flag::kFunction
        } else if raw_literal == AstStringConstants::object_string(ast_constants) {
            test_type_of_flags_literal_flag::kObject
        } else {
            test_type_of_flags_literal_flag::kOther
        }
    }

    pub unsafe fn Encode(literal_flag: TestTypeOfFlags_LiteralFlag) -> u8 { literal_flag }

    pub unsafe fn Decode(raw_flag: u8) -> TestTypeOfFlags_LiteralFlag { raw_flag }

    pub unsafe fn ToString(literal_flag: TestTypeOfFlags_LiteralFlag) -> *const i8 {
        match literal_flag {
            test_type_of_flags_literal_flag::kNumber => c"number".as_ptr(),
            test_type_of_flags_literal_flag::kString => c"string".as_ptr(),
            test_type_of_flags_literal_flag::kSymbol => c"symbol".as_ptr(),
            test_type_of_flags_literal_flag::kBoolean => c"boolean".as_ptr(),
            test_type_of_flags_literal_flag::kBigInt => c"bigint".as_ptr(),
            test_type_of_flags_literal_flag::kUndefined => c"undefined".as_ptr(),
            test_type_of_flags_literal_flag::kFunction => c"function".as_ptr(),
            test_type_of_flags_literal_flag::kObject => c"object".as_ptr(),
            test_type_of_flags_literal_flag::kOther => c"other".as_ptr(),
            _ => c"<invalid>".as_ptr(),
        }
    }
}

pub unsafe fn op_shl(os: *mut ostream, type_: TestTypeOfFlags_LiteralFlag) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, TestTypeOfFlags::ToString(type_))
}

impl StoreLookupSlotFlags {
    pub unsafe fn Encode(language_mode: LanguageMode, lookup_hoisting_mode: LookupHoistingMode) -> u8 {
        BitField_bool_0_1_u8::base_encode_LanguageMode_ddffa(language_mode)
            | BitField_bool_1_1_u8::base_encode_bool_14005::<{ base_kShift_41d33 }>(lookup_hoisting_mode != 0)
    }

    pub unsafe fn GetLanguageMode(flags: u8) -> LanguageMode {
        BitField_bool_0_1_u8::base_decode_u8_9a98b::<{ BitField_bool_0_1_u8::base_kMask_78c06 }>(flags)
    }

    pub unsafe fn IsLookupHoistingMode(flags: u8) -> bool {
        BitField_bool_1_1_u8::base_decode_u8_9a98b::<{ BitField_bool_1_1_u8::base_kMask_66d35 }>(flags)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateArrayLiteralFlags {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateObjectLiteralFlags {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateClosureFlags {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTypeOfFlags {
    pub _empty: u8,
}

pub type TestTypeOfFlags_LiteralFlag = u8;
pub mod test_type_of_flags_literal_flag {
    pub const kNumber: u8 = 0;
    pub const kString: u8 = 1;
    pub const kSymbol: u8 = 2;
    pub const kBoolean: u8 = 3;
    pub const kBigInt: u8 = 4;
    pub const kUndefined: u8 = 5;
    pub const kFunction: u8 = 6;
    pub const kObject: u8 = 7;
    pub const kOther: u8 = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreLookupSlotFlags {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolveEvalFlags {
    pub _empty: u8,
}

impl ResolveEvalFlags {
    #[inline]
    pub unsafe fn Encode(language_mode: LanguageMode, private_name_lookup_skips_outer_class: bool) -> i32 {
        (BitField_bool_0_1::base_encode_LanguageMode_dc14f::<{ base_kShift_185f4 }>(language_mode)
            | BitField_bool_1_1::base_encode_bool_2f93b::<{ base_kShift_41d33 }>(private_name_lookup_skips_outer_class))
            as i32
    }
}

pub type TryFinallyContinuationToken = i32;
pub mod try_finally_continuation_token {
    /// Fixed value tokens for paths we know we need.
    /// Fallthrough is set to -1 to make it the fallthrough case of the jump table,
    /// where the remaining cases start at 0.
    pub const kFallthroughToken: i32 = -1;
    /// TODO(leszeks): Rethrow being 0 makes it use up a valuable LdaZero, which
    /// means that other commands (such as break or return) have to use LdaSmi.
    /// This can very slightly bloat bytecode, so perhaps token values should all
    /// be shifted down by 1.
    pub const kRethrowToken: i32 = 0;
}
