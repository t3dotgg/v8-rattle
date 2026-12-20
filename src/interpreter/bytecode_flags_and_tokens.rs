// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-flags-and-tokens.cc, src/interpreter/bytecode-flags-and-tokens.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::ast::ast::Literal;
use crate::src::ast::ast_value_factory::AstStringConstants;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_5, BitField};
use crate::src::common::globals::{LanguageMode, LookupHoistingMode};
use crate::src::compiler::operator::OpShl;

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

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LiteralFlag {
    Number,
    String,
    Symbol,
    Boolean,
    BigInt,
    Undefined,
    Function,
    Object,
    Other,
}

impl LiteralFlag {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Other as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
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
    pub unsafe fn encode(language_mode: LanguageMode, private_name_lookup_skips_outer_class: bool) -> i32 {
        (<BitField<LanguageMode, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(language_mode)
            | <BitField<bool, 1, 1>>::encode::<{ BIT_FIELD_SHIFT_1 }>(private_name_lookup_skips_outer_class))
            as i32
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TryFinallyContinuationToken {
    /// Fixed value tokens for paths we know we need.
    /// Fallthrough is set to -1 to make it the fallthrough case of the jump table,
    /// where the remaining cases start at 0.
    FallthroughToken = -1,
    /// TODO(leszeks): Rethrow being 0 makes it use up a valuable LdaZero, which
    /// means that other commands (such as break or return) have to use LdaSmi.
    /// This can very slightly bloat bytecode, so perhaps token values should all
    /// be shifted down by 1.
    RethrowToken = 0,
}

impl CreateArrayLiteralFlags {
    pub unsafe fn encode(use_fast_shallow_clone: bool, runtime_flags: i32) -> u8 {
        let mut result = BitField::<i32, 0, 5, u8>::encode(runtime_flags);
        result |= BitField::<bool, 5, 1, u8>::encode::<{ BIT_FIELD_SHIFT_5 }>(use_fast_shallow_clone);
        result
    }
}

impl CreateObjectLiteralFlags {
    pub unsafe fn encode(runtime_flags: i32, fast_clone_supported: bool) -> u8 {
        let mut result = BitField::<i32, 0, 5, u8>::encode(runtime_flags);
        result |= BitField::<bool, 5, 1, u8>::encode::<{ BIT_FIELD_SHIFT_5 }>(fast_clone_supported);
        result
    }
}

impl CreateClosureFlags {
    pub unsafe fn encode(is_function_scope: bool) -> u8 {
        BitField::<bool, 0, 1, u8>::encode::<{ BIT_FIELD_SHIFT_0 }>(is_function_scope)
    }
}

impl TestTypeOfFlags {
    pub unsafe fn get_flag_for_literal(ast_constants: *const AstStringConstants, literal: *mut Literal) -> LiteralFlag {
        let raw_literal = Literal::as_raw_string(literal);
        if raw_literal == AstStringConstants::number_string(ast_constants) {
            LiteralFlag::Number
        } else if raw_literal == AstStringConstants::string_string(ast_constants) {
            LiteralFlag::String
        } else if raw_literal == AstStringConstants::symbol_string(ast_constants) {
            LiteralFlag::Symbol
        } else if raw_literal == AstStringConstants::boolean_string(ast_constants) {
            LiteralFlag::Boolean
        } else if raw_literal == AstStringConstants::bigint_string(ast_constants) {
            LiteralFlag::BigInt
        } else if raw_literal == AstStringConstants::undefined_string(ast_constants) {
            LiteralFlag::Undefined
        } else if raw_literal == AstStringConstants::function_string(ast_constants) {
            LiteralFlag::Function
        } else if raw_literal == AstStringConstants::object_string(ast_constants) {
            LiteralFlag::Object
        } else {
            LiteralFlag::Other
        }
    }

    pub unsafe fn encode(literal_flag: LiteralFlag) -> u8 { literal_flag as u8 }

    // DCHECK_LE(raw_flag, static_cast<uint8_t>(LiteralFlag::kOther));
    pub unsafe fn decode(raw_flag: u8) -> LiteralFlag { LiteralFlag::from_raw(raw_flag) }

    pub unsafe fn to_string(literal_flag: LiteralFlag) -> *const i8 {
        match literal_flag {
            LiteralFlag::Number => c"number".as_ptr(),
            LiteralFlag::String => c"string".as_ptr(),
            LiteralFlag::Symbol => c"symbol".as_ptr(),
            LiteralFlag::Boolean => c"boolean".as_ptr(),
            LiteralFlag::BigInt => c"bigint".as_ptr(),
            LiteralFlag::Undefined => c"undefined".as_ptr(),
            LiteralFlag::Function => c"function".as_ptr(),
            LiteralFlag::Object => c"object".as_ptr(),
            LiteralFlag::Other => c"other".as_ptr(),
        }
    }
}

pub unsafe fn print_literal_flag(os: *mut ostream, type_: LiteralFlag) -> *mut ostream {
    print_str(os, TestTypeOfFlags::to_string(type_))
}

rt::forward!(*mut ostream as OpShl<LiteralFlag>: op_shl(os: Self, type_: LiteralFlag) -> Self = print_literal_flag);

impl StoreLookupSlotFlags {
    // DCHECK_IMPLIES(lookup_hoisting_mode == LookupHoistingMode::LegacySloppy, language_mode ==
    //     LanguageMode::Sloppy);
    pub unsafe fn encode(language_mode: LanguageMode, lookup_hoisting_mode: LookupHoistingMode) -> u8 {
        BitField::<LanguageMode, 0, 1, u8>::encode(language_mode)
            | BitField::<bool, 1, 1, u8>::encode::<{ BIT_FIELD_SHIFT_1 }>(!matches!(
                lookup_hoisting_mode,
                LookupHoistingMode::Normal
            ))
    }

    pub unsafe fn get_language_mode(flags: u8) -> LanguageMode { BitField::<LanguageMode, 0, 1, u8>::decode(flags) }

    pub unsafe fn is_lookup_hoisting_mode(flags: u8) -> bool {
        BitField::<bool, 1, 1, u8>::decode::<{ BitField::<bool, 1, 1, u8>::MASK_BOOL }>(flags)
    }
}
