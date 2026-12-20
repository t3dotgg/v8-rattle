// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/generate-bytecodes-builtins-list.cc

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::imports::{cerr, exit};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::fstream::ofstream;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::ios_base;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::{CmpGTImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::interpreter::bytecode_operands::{BytecodeOperands, OperandScale, op_shl_OperandScale_ref, operand_scale};
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes, bytecode};

pub const kIllegalBytecodeHandler: i32 = -1;

pub const kIllegalBytecodeHandlerEncoding: i32 = 255;

pub unsafe fn WriteBytecode(
    out: *mut ofstream,
    bytecode: Bytecode,
    operand_scale: OperandScale,
    count: *mut i32,
    offset_table: *mut i32,
    table_index: i32,
    has_tsa_version: bool,
) {
    if Bytecodes::BytecodeHasHandler(bytecode, operand_scale) {
        rt::local!(name, basic_string<i8>);
        Bytecodes::ToString_OperandScale(name, bytecode, operand_scale, rt::EMPTY.as_ptr());
        let _name = rt::guard(name);
        // The handler for Star0 is used for all short star codes. Rename it to
        // something more generic.
        if bytecode == bytecode::kStar0 {
            <basic_string<i8>>::op_assign_i8_ptr(name, c"ShortStar".as_ptr());
        }
        if has_tsa_version {
            op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c" \\\n  IF_TSA(V_TSA, V, ".as_ptr());
        } else {
            op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c" \\\n  V(".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_OperandScale_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(out as *mut ostream, name),
                            c"Handler, interpreter::OperandScale::k".as_ptr(),
                        ),
                        &raw const operand_scale,
                    ),
                    c", interpreter::Bytecode::k".as_ptr(),
                ),
                Bytecodes::ToString(bytecode),
            ),
            c")".as_ptr(),
        );
        *offset_table.offset(table_index as isize) = *count;
        *count = (*count).wrapping_add(1);
    } else {
        *offset_table.offset(table_index as isize) = kIllegalBytecodeHandler;
    }
}

pub unsafe fn WriteHeader(header_filename: *const i8) {
    rt::local!(out, ofstream);
    ofstream::ctor_i8_ptr(out, header_filename, ios_base::out);
    let _out = rt::guard(out);
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            out as *mut ostream,
                                            c"// Automatically generated from interpreter/bytecodes.h\n".as_ptr(),
                                        ),
                                        c"// The following list macro is used to populate the builtins list\n".as_ptr(),
                                    ),
                                    c"// with the bytecode handlers\n\n".as_ptr(),
                                ),
                                c"#ifndef V8_GEN_BUILTINS_GENERATED_BYTECODES_BUILTINS_LIST_H_\n".as_ptr(),
                            ),
                            c"#define V8_GEN_BUILTINS_GENERATED_BYTECODES_BUILTINS_LIST_H_\n\n".as_ptr(),
                        ),
                        c"#include <stdint.h>\n\n".as_ptr(),
                    ),
                    c"#include \"src/common/globals.h\"\n\n".as_ptr(),
                ),
                c"namespace v8 {\n".as_ptr(),
            ),
            c"namespace internal {\n\n".as_ptr(),
        ),
        c"#define BUILTIN_LIST_BYTECODE_HANDLERS(V_TSA, V)".as_ptr(),
    );
    rt::local!(offset_table, [i32; (BytecodeOperands::kOperandScaleCount * Bytecodes::kBytecodeCount) as usize]);
    let mut count: i32 = 0;
    let mut index: i32 = 0;
    let mut operand_scale = operand_scale::kSingle;
    WriteBytecode(out, bytecode::kWide, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kExtraWide, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDebugBreakWide,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDebugBreakExtraWide,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak0, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak1, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak2, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak3, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak4, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak5, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak6, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdar, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaZero, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaUndefined, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaTheHole, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaTdzHole, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaTrue, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaFalse, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaConstant, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaImmutableContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaCurrentContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaCurrentContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaImmutableCurrentContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kMov, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kPushContext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kPopContext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestReferenceEqual,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestUndetectable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTestNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTestUndefined, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTestTypeOf, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaGlobal, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaGlobalInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStaGlobal, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kStaContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kStaCurrentContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kStaContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kStaCurrentContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaLookupSlot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupGlobalSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupSlotInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupContextSlotNoCellInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupContextSlotInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupGlobalSlotInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStaLookupSlot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetNamedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetNamedPropertyFromSuper,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetKeyedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetEnumeratedKeyedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetPrivateField,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaModuleVariable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kStaModuleVariable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSetNamedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDefineNamedOwnProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDefineNamedOwnPropertyInLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSetKeyedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDefineKeyedOwnProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kStaInArrayLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDefineKeyedOwnPropertyInLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSetPrototypeProperties,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSetPrivateField,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kAdd, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kSub, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kMul, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDiv, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kMod, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kExp, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseOr, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseXor, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseAnd, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kShiftLeft, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kShiftRight, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kShiftRightLogical,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kAdd_StringConstant_Internalize,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kAddSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kSubSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kMulSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDivSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kModSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kExpSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseOrSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseXorSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseAndSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kShiftLeftSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kShiftRightSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kShiftRightLogicalSmi,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kInc, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDec, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kNegate, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseNot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kToBooleanLogicalNot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLogicalNot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTypeOf, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDeletePropertyStrict,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDeletePropertySloppy,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetSuperConstructor,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kFindNonDefaultConstructorOrConstruct,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallAnyReceiver,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCallProperty, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCallProperty0, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCallProperty1, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCallProperty2, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallUndefinedReceiver,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallUndefinedReceiver0,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallUndefinedReceiver1,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallUndefinedReceiver2,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallWithSpread,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCallRuntime, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallRuntimeForPair,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCallJSRuntime, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kInvokeIntrinsic,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kConstruct, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kConstructWithSpread,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kConstructForwardAllArgs,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTestEqual, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestEqualStrict,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTestLessThan, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestGreaterThan,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestLessThanOrEqual,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestGreaterThanOrEqual,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestInstanceOf,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTestIn, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kToName, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kToNumber, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kToNumeric, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kToObject, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kToString, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kToBoolean, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateRegExpLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateArrayLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateArrayFromIterable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateEmptyArrayLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateObjectLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateEmptyObjectLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCloneObject, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetTemplateObject,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCreateClosure, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateBlockContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateCatchContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateFunctionContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateFunctionContextWithCells,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateEvalContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateWithContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateMappedArguments,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateUnmappedArguments,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateRestParameter,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJumpLoop, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJump, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJumpConstant, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfNullConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfNotNullConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfUndefinedConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfNotUndefinedConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfUndefinedOrNullConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfTrueConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfFalseConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfJSReceiverConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfForInDoneConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfToBooleanTrueConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfToBooleanFalseConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfToBooleanTrue,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfToBooleanFalse,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJumpIfTrue, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJumpIfFalse, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJumpIfNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJumpIfNotNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfUndefined,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfNotUndefined,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfUndefinedOrNull,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfJSReceiver,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfForInDone,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSwitchOnSmiNoFeedback,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kForInEnumerate,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kForInPrepare, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kForInNext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kForInStep, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kForOfNext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSetPendingMessage,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kThrow, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kReThrow, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kReturn, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kThrowReferenceErrorIfTdzHole,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kThrowSuperNotCalledIfTdzHole,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kThrowSuperAlreadyCalledIfNotTdzHole,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kThrowIfNotSuperConstructor,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSwitchOnGeneratorState,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSuspendGenerator,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kResumeGenerator,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kGetIterator, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kArrayDestructure,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugger, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kIncBlockCounter,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kAbort, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar15, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar14, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar13, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar12, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar11, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar10, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar9, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar8, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar7, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar6, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar5, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar4, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar3, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar2, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar1, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar0, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kIllegal, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    let single_count = count;
    operand_scale = operand_scale::kDouble;
    WriteBytecode(out, bytecode::kWide, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kExtraWide, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDebugBreakWide,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDebugBreakExtraWide,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak0, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak1, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak2, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak3, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak4, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak5, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak6, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdar, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaZero, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaUndefined, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaTheHole, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaTdzHole, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaTrue, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaFalse, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaConstant, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaImmutableContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaCurrentContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaCurrentContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaImmutableCurrentContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kMov, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kPushContext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kPopContext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestReferenceEqual,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestUndetectable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTestNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTestUndefined, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTestTypeOf, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaGlobal, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaGlobalInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStaGlobal, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kStaContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kStaCurrentContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kStaContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kStaCurrentContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaLookupSlot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupGlobalSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupSlotInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupContextSlotNoCellInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupContextSlotInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupGlobalSlotInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStaLookupSlot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetNamedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetNamedPropertyFromSuper,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetKeyedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetEnumeratedKeyedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetPrivateField,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaModuleVariable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kStaModuleVariable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSetNamedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDefineNamedOwnProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDefineNamedOwnPropertyInLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSetKeyedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDefineKeyedOwnProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kStaInArrayLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDefineKeyedOwnPropertyInLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSetPrototypeProperties,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSetPrivateField,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kAdd, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kSub, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kMul, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDiv, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kMod, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kExp, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseOr, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseXor, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseAnd, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kShiftLeft, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kShiftRight, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kShiftRightLogical,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kAdd_StringConstant_Internalize,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kAddSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kSubSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kMulSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDivSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kModSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kExpSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseOrSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseXorSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseAndSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kShiftLeftSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kShiftRightSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kShiftRightLogicalSmi,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kInc, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDec, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kNegate, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseNot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kToBooleanLogicalNot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLogicalNot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTypeOf, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDeletePropertyStrict,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDeletePropertySloppy,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetSuperConstructor,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kFindNonDefaultConstructorOrConstruct,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallAnyReceiver,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCallProperty, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCallProperty0, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCallProperty1, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCallProperty2, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallUndefinedReceiver,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallUndefinedReceiver0,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallUndefinedReceiver1,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallUndefinedReceiver2,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallWithSpread,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCallRuntime, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallRuntimeForPair,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCallJSRuntime, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kInvokeIntrinsic,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kConstruct, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kConstructWithSpread,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kConstructForwardAllArgs,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTestEqual, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestEqualStrict,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTestLessThan, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestGreaterThan,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestLessThanOrEqual,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestGreaterThanOrEqual,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestInstanceOf,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTestIn, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kToName, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kToNumber, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kToNumeric, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kToObject, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kToString, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kToBoolean, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateRegExpLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateArrayLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateArrayFromIterable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateEmptyArrayLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateObjectLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateEmptyObjectLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCloneObject, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetTemplateObject,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCreateClosure, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateBlockContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateCatchContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateFunctionContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateFunctionContextWithCells,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateEvalContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateWithContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateMappedArguments,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateUnmappedArguments,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateRestParameter,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJumpLoop, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJump, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJumpConstant, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfNullConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfNotNullConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfUndefinedConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfNotUndefinedConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfUndefinedOrNullConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfTrueConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfFalseConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfJSReceiverConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfForInDoneConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfToBooleanTrueConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfToBooleanFalseConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfToBooleanTrue,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfToBooleanFalse,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJumpIfTrue, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJumpIfFalse, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJumpIfNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJumpIfNotNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfUndefined,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfNotUndefined,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfUndefinedOrNull,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfJSReceiver,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfForInDone,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSwitchOnSmiNoFeedback,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kForInEnumerate,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kForInPrepare, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kForInNext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kForInStep, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kForOfNext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSetPendingMessage,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kThrow, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kReThrow, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kReturn, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kThrowReferenceErrorIfTdzHole,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kThrowSuperNotCalledIfTdzHole,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kThrowSuperAlreadyCalledIfNotTdzHole,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kThrowIfNotSuperConstructor,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSwitchOnGeneratorState,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSuspendGenerator,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kResumeGenerator,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kGetIterator, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kArrayDestructure,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugger, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kIncBlockCounter,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kAbort, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar15, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar14, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar13, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar12, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar11, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar10, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar9, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar8, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar7, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar6, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar5, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar4, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar3, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar2, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar1, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar0, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kIllegal, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    let wide_count = count.wrapping_sub(single_count);
    operand_scale = operand_scale::kQuadruple;
    WriteBytecode(out, bytecode::kWide, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kExtraWide, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDebugBreakWide,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDebugBreakExtraWide,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak0, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak1, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak2, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak3, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak4, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak5, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugBreak6, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdar, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaZero, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaUndefined, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaTheHole, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaTdzHole, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaTrue, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaFalse, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaConstant, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaImmutableContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaCurrentContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaCurrentContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaImmutableCurrentContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kMov, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kPushContext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kPopContext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestReferenceEqual,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestUndetectable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTestNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTestUndefined, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTestTypeOf, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaGlobal, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaGlobalInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStaGlobal, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kStaContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kStaCurrentContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kStaContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kStaCurrentContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLdaLookupSlot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupGlobalSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupSlotInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupContextSlotNoCellInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupContextSlotInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaLookupGlobalSlotInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStaLookupSlot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetNamedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetNamedPropertyFromSuper,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetKeyedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetEnumeratedKeyedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetPrivateField,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kLdaModuleVariable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kStaModuleVariable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSetNamedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDefineNamedOwnProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDefineNamedOwnPropertyInLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSetKeyedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDefineKeyedOwnProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kStaInArrayLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDefineKeyedOwnPropertyInLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSetPrototypeProperties,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSetPrivateField,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kAdd, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kSub, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kMul, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDiv, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kMod, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kExp, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseOr, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseXor, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseAnd, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kShiftLeft, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kShiftRight, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kShiftRightLogical,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kAdd_StringConstant_Internalize,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kAddSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kSubSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kMulSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDivSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kModSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kExpSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseOrSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseXorSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseAndSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kShiftLeftSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kShiftRightSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kShiftRightLogicalSmi,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kInc, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDec, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kNegate, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kBitwiseNot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kToBooleanLogicalNot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kLogicalNot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTypeOf, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDeletePropertyStrict,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kDeletePropertySloppy,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetSuperConstructor,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kFindNonDefaultConstructorOrConstruct,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallAnyReceiver,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCallProperty, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCallProperty0, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCallProperty1, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCallProperty2, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallUndefinedReceiver,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallUndefinedReceiver0,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallUndefinedReceiver1,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallUndefinedReceiver2,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallWithSpread,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCallRuntime, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCallRuntimeForPair,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCallJSRuntime, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kInvokeIntrinsic,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kConstruct, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kConstructWithSpread,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kConstructForwardAllArgs,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTestEqual, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestEqualStrict,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTestLessThan, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestGreaterThan,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestLessThanOrEqual,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestGreaterThanOrEqual,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kTestInstanceOf,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kTestIn, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kToName, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kToNumber, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kToNumeric, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kToObject, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kToString, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kToBoolean, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateRegExpLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateArrayLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateArrayFromIterable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateEmptyArrayLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateObjectLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateEmptyObjectLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCloneObject, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kGetTemplateObject,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kCreateClosure, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateBlockContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateCatchContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateFunctionContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateFunctionContextWithCells,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateEvalContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateWithContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateMappedArguments,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateUnmappedArguments,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kCreateRestParameter,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJumpLoop, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJump, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJumpConstant, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfNullConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfNotNullConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfUndefinedConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfNotUndefinedConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfUndefinedOrNullConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfTrueConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfFalseConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfJSReceiverConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfForInDoneConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfToBooleanTrueConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfToBooleanFalseConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfToBooleanTrue,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfToBooleanFalse,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJumpIfTrue, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJumpIfFalse, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJumpIfNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kJumpIfNotNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfUndefined,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfNotUndefined,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfUndefinedOrNull,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfJSReceiver,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kJumpIfForInDone,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSwitchOnSmiNoFeedback,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kForInEnumerate,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kForInPrepare, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kForInNext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kForInStep, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kForOfNext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSetPendingMessage,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kThrow, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kReThrow, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kReturn, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kThrowReferenceErrorIfTdzHole,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kThrowSuperNotCalledIfTdzHole,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kThrowSuperAlreadyCalledIfNotTdzHole,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kThrowIfNotSuperConstructor,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSwitchOnGeneratorState,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kSuspendGenerator,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kResumeGenerator,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kGetIterator, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kArrayDestructure,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kDebugger, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(
        out,
        bytecode::kIncBlockCounter,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kAbort, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar15, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar14, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar13, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar12, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar11, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar10, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar9, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar8, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar7, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar6, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar5, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar4, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar3, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar2, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar1, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kStar0, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    WriteBytecode(out, bytecode::kIllegal, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    let extra_wide_count = count.wrapping_sub(wide_count).wrapping_sub(single_count);
    let _cmp = CmpGTImpl_i32_i32(single_count, wide_count);
    rt::check!(_cmp, V8_Fatal, c"single_count > wide_count");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(single_count, Bytecodes::kBytecodeCount - Bytecodes::kShortStarCount + 1);
    rt::check!(_cmp, V8_Fatal, c"single_count == Bytecodes::kBytecodeCount - Bytecodes::kShortStarCount + 1");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(wide_count, extra_wide_count);
    rt::check!(_cmp, V8_Fatal, c"wide_count == extra_wide_count");
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        ostream::op_shl_i32(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    ostream::op_shl_i32(
                                                        op_shl_char_traits_i8_i8_ptr(
                                                            out as *mut ostream,
                                                            c"\n\nconstexpr int kNumberOfBytecodeHandlers = ".as_ptr(),
                                                        ),
                                                        single_count,
                                                    ),
                                                    c";\n".as_ptr(),
                                                ),
                                                c"constexpr int kNumberOfWideBytecodeHandlers = ".as_ptr(),
                                            ),
                                            wide_count,
                                        ),
                                        c";\n\n".as_ptr(),
                                    ),
                                    c"constexpr uint8_t kIllegalBytecodeHandlerEncoding = ".as_ptr(),
                                ),
                                kIllegalBytecodeHandlerEncoding,
                            ),
                            c";\n\n".as_ptr(),
                        ),
                        c"// Mapping from Bytecode to a dense form with all the illegal\n".as_ptr(),
                    ),
                    c"// wide Bytecodes removed. Used to index into the builtins table.\n".as_ptr(),
                ),
                c"constexpr uint8_t kWideBytecodeToBuiltinsMapping[".as_ptr(),
            ),
            Bytecodes::kBytecodeCount,
        ),
        c"] = {\n".as_ptr(),
    );
    for i in Bytecodes::kBytecodeCount..2 * Bytecodes::kBytecodeCount {
        let mut offset = *(offset_table as *mut i32).offset(i as isize);
        if offset == kIllegalBytecodeHandler {
            offset = kIllegalBytecodeHandlerEncoding;
        } else {
            offset = offset.wrapping_sub(single_count);
        }
        op_shl_char_traits_i8_i8_ptr(ostream::op_shl_i32(out as *mut ostream, offset), c", ".as_ptr());
    }
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"};\n\n".as_ptr()),
                c"}  // namespace internal\n".as_ptr(),
            ),
            c"}  // namespace v8\n".as_ptr(),
        ),
        c"#endif  // V8_GEN_BUILTINS_GENERATED_BYTECODES_BUILTINS_LIST_H_\n".as_ptr(),
    );
}

/// The same list for Rust, for port/modules/builtin_definitions.rs: a handler's
/// name, the scale of its operands and its bytecode.
pub unsafe fn WriteRust(filename: *const i8) {
    rt::local!(out, ofstream);
    ofstream::ctor_i8_ptr(out, filename, ios_base::out);
    let _out = rt::guard(out);
    op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"//! The bytecode handlers. Written by bytecode_builtins_list_generator.\n\nmacro_rules! handler_list {\n    ([$($next:tt)+] $($before:tt)*) => { $($next)+! { $($before)*\n".as_ptr());
    {
        let mut t_1 = rt::room!([OperandScale; 3]);
        *(&raw mut t_1 as *mut OperandScale) = operand_scale::kSingle;
        *(&raw mut t_1 as *mut OperandScale).add(1) = operand_scale::kDouble;
        *(&raw mut t_1 as *mut OperandScale).add(2) = operand_scale::kQuadruple;
        let range_1 = initializer_list::<u8> { __begin_: &raw mut t_1 as *const OperandScale, __size_: 3 };
        for scale in rt::values(range_1.begin(), range_1.end()) {
            for i in 0..Bytecodes::kBytecodeCount {
                let bytecode = Bytecodes::FromByte(i as u8);
                if !Bytecodes::BytecodeHasHandler(bytecode, scale) {
                    continue;
                }
                // The handler for Star0 is used for all short star codes.
                let mut name = rt::room!(basic_string<i8>);
                if bytecode == bytecode::kStar0 {
                    <basic_string<i8>>::ctor_0(&raw mut name, c"ShortStar".as_ptr(), rt::zeroed!(allocator<i8>));
                } else {
                    Bytecodes::ToString_OperandScale(&raw mut name, bytecode, scale, rt::EMPTY.as_ptr());
                }
                let _name = rt::guard(&raw mut name);
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"        BCH(".as_ptr()),
                                        &raw const name,
                                    ),
                                    c"Handler, ".as_ptr(),
                                ),
                                scale as i32,
                            ),
                            c", ".as_ptr(),
                        ),
                        i,
                    ),
                    c")\n".as_ptr(),
                );
            }
        }
    }
    op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"    } };\n}\npub(crate) use handler_list;\n".as_ptr());
}

pub unsafe fn main_(argc: i32, argv: *mut *const i8) -> i32 {
    if argc != 2 {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Usage: ".as_ptr()), *argv.add(0)),
            c" <output filename>\n".as_ptr(),
        );
        exit(1);
    }
    if basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(*argv.add(1)).ends_with(c".rs".as_ptr()) {
        WriteRust(*argv.add(1));
    } else {
        WriteHeader(*argv.add(1));
    }
    0
}
