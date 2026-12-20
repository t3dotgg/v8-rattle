// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/generate-bytecodes-builtins-list.cc

use crate::imports::{cerr, exit};
use crate::lib::fstream::basic_ofstream;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::ios_base;
use crate::lib::memory::allocator;
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::{check_eq, check_gt};
use crate::src::interpreter::bytecode_operands::{BytecodeOperands, OperandScale, operand_scale, print_operand_scale};
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};

pub const ILLEGAL_BYTECODE_HANDLER: i32 = -1;

pub const ILLEGAL_BYTECODE_HANDLER_ENCODING: i32 = 255;

pub unsafe fn write_bytecode(
    out: *mut basic_ofstream,
    bytecode: Bytecode,
    operand_scale: OperandScale,
    count: *mut i32,
    offset_table: *mut i32,
    table_index: i32,
    has_tsa_version: bool,
) {
    if Bytecodes::bytecode_has_handler(bytecode, operand_scale) {
        rt::object!(
            basic_string<i8>,
            name = Bytecodes::to_string_with_operand_scale(bytecode, operand_scale, rt::EMPTY.as_ptr())
        );
        // The handler for Star0 is used for all short star codes. Rename it to
        // something more generic.
        if matches!(bytecode, Bytecode::Star0) {
            <basic_string<i8>>::assign_str_2(name, c"ShortStar".as_ptr());
        }
        if has_tsa_version {
            print_str(out as *mut basic_ostream, c" \\\n  IF_TSA(V_TSA, V, ".as_ptr());
        } else {
            print_str(out as *mut basic_ostream, c" \\\n  V(".as_ptr());
        }
        print_str(
            print_str(
                print_str(
                    print_operand_scale(
                        print_str(
                            print_string(out as *mut basic_ostream, name),
                            c"Handler, interpreter::OperandScale::k".as_ptr(),
                        ),
                        &raw const operand_scale,
                    ),
                    c", interpreter::Bytecode::k".as_ptr(),
                ),
                Bytecodes::to_string(bytecode),
            ),
            c")".as_ptr(),
        );
        *offset_table.offset(table_index as isize) = *count;
        *count = (*count).wrapping_add(1);
    } else {
        *offset_table.offset(table_index as isize) = ILLEGAL_BYTECODE_HANDLER;
    }
}

pub unsafe fn write_header(header_filename: *const i8) {
    rt::object!(out = basic_ofstream::construct_with_s(header_filename, ios_base::OUT));
    print_str(
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(
                                        print_str(
                                            out as *mut basic_ostream,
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
    rt::local!(offset_table, [i32; (BytecodeOperands::OPERAND_SCALE_COUNT * Bytecodes::BYTECODE_COUNT) as usize]);
    let mut count: i32 = 0;
    let mut index: i32 = 0;
    let mut operand_scale = operand_scale::SINGLE;
    write_bytecode(out, Bytecode::Wide, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ExtraWide, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DebugBreakWide,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DebugBreakExtraWide,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak0, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak1, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak2, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak3, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak4, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak5, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak6, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Ldar, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaZero, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaUndefined, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaTheHole, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaTdzHole, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaTrue, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaFalse, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaConstant, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaImmutableContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaCurrentContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaCurrentContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaImmutableCurrentContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Mov, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::PushContext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::PopContext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestReferenceEqual,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestUndetectable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TestNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TestUndefined, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TestTypeOf, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaGlobal, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaGlobalInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::StaGlobal, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::StaContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::StaCurrentContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::StaContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::StaCurrentContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaLookupSlot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupGlobalSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupSlotInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupContextSlotNoCellInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupContextSlotInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupGlobalSlotInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::StaLookupSlot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetNamedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetNamedPropertyFromSuper,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetKeyedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetEnumeratedKeyedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetPrivateField,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaModuleVariable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::StaModuleVariable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SetNamedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DefineNamedOwnProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DefineNamedOwnPropertyInLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SetKeyedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DefineKeyedOwnProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::StaInArrayLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DefineKeyedOwnPropertyInLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SetPrototypeProperties,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SetPrivateField,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Add, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Sub, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Mul, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Div, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Mod, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Exp, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseOr, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseXor, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseAnd, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ShiftLeft, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ShiftRight, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ShiftRightLogical,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::Add_StringConstant_Internalize,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::AddSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::SubSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::MulSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DivSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ModSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ExpSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseOrSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseXorSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseAndSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ShiftLeftSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ShiftRightSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ShiftRightLogicalSmi,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Inc, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Dec, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Negate, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseNot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ToBooleanLogicalNot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LogicalNot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TypeOf, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DeletePropertyStrict,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DeletePropertySloppy,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetSuperConstructor,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::FindNonDefaultConstructorOrConstruct,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallAnyReceiver,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CallProperty, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CallProperty0, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CallProperty1, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CallProperty2, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallUndefinedReceiver,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallUndefinedReceiver0,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallUndefinedReceiver1,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallUndefinedReceiver2,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallWithSpread,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CallRuntime, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallRuntimeForPair,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CallJSRuntime, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::InvokeIntrinsic,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Construct, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ConstructWithSpread,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ConstructForwardAllArgs,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TestEqual, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestEqualStrict,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TestLessThan, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestGreaterThan,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestLessThanOrEqual,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestGreaterThanOrEqual,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestInstanceOf,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TestIn, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ToName, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ToNumber, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ToNumeric, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ToObject, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ToString, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ToBoolean, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateRegExpLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateArrayLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateArrayFromIterable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateEmptyArrayLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateObjectLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateEmptyObjectLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CloneObject, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetTemplateObject,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CreateClosure, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateBlockContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateCatchContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateFunctionContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateFunctionContextWithCells,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateEvalContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateWithContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateMappedArguments,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateUnmappedArguments,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateRestParameter,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::JumpLoop, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Jump, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::JumpConstant, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfNullConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfNotNullConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfUndefinedConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfNotUndefinedConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfUndefinedOrNullConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfTrueConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfFalseConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfJSReceiverConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfForInDoneConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfToBooleanTrueConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfToBooleanFalseConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfToBooleanTrue,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfToBooleanFalse,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::JumpIfTrue, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::JumpIfFalse, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::JumpIfNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::JumpIfNotNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfUndefined,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfNotUndefined,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfUndefinedOrNull,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfJSReceiver,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfForInDone,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SwitchOnSmiNoFeedback,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ForInEnumerate,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ForInPrepare, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ForInNext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ForInStep, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ForOfNext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SetPendingMessage,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Throw, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ReThrow, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Return, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ThrowReferenceErrorIfTdzHole,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ThrowSuperNotCalledIfTdzHole,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ThrowIfNotSuperConstructor,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SwitchOnGeneratorState,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SuspendGenerator,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ResumeGenerator,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::GetIterator, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ArrayDestructure,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Debugger, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::IncBlockCounter,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Abort, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star15, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star14, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star13, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star12, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star11, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star10, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star9, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star8, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star7, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star6, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star5, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star4, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star3, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star2, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star1, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star0, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Illegal, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    let single_count = count;
    operand_scale = operand_scale::DOUBLE;
    write_bytecode(out, Bytecode::Wide, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ExtraWide, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DebugBreakWide,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DebugBreakExtraWide,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak0, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak1, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak2, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak3, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak4, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak5, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak6, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Ldar, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaZero, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaUndefined, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaTheHole, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaTdzHole, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaTrue, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaFalse, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaConstant, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaImmutableContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaCurrentContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaCurrentContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaImmutableCurrentContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Mov, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::PushContext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::PopContext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestReferenceEqual,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestUndetectable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TestNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TestUndefined, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TestTypeOf, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaGlobal, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaGlobalInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::StaGlobal, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::StaContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::StaCurrentContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::StaContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::StaCurrentContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaLookupSlot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupGlobalSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupSlotInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupContextSlotNoCellInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupContextSlotInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupGlobalSlotInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::StaLookupSlot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetNamedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetNamedPropertyFromSuper,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetKeyedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetEnumeratedKeyedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetPrivateField,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaModuleVariable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::StaModuleVariable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SetNamedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DefineNamedOwnProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DefineNamedOwnPropertyInLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SetKeyedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DefineKeyedOwnProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::StaInArrayLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DefineKeyedOwnPropertyInLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SetPrototypeProperties,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SetPrivateField,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Add, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Sub, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Mul, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Div, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Mod, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Exp, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseOr, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseXor, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseAnd, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ShiftLeft, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ShiftRight, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ShiftRightLogical,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::Add_StringConstant_Internalize,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::AddSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::SubSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::MulSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DivSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ModSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ExpSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseOrSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseXorSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseAndSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ShiftLeftSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ShiftRightSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ShiftRightLogicalSmi,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Inc, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Dec, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Negate, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseNot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ToBooleanLogicalNot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LogicalNot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TypeOf, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DeletePropertyStrict,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DeletePropertySloppy,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetSuperConstructor,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::FindNonDefaultConstructorOrConstruct,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallAnyReceiver,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CallProperty, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CallProperty0, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CallProperty1, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CallProperty2, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallUndefinedReceiver,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallUndefinedReceiver0,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallUndefinedReceiver1,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallUndefinedReceiver2,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallWithSpread,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CallRuntime, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallRuntimeForPair,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CallJSRuntime, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::InvokeIntrinsic,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Construct, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ConstructWithSpread,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ConstructForwardAllArgs,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TestEqual, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestEqualStrict,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TestLessThan, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestGreaterThan,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestLessThanOrEqual,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestGreaterThanOrEqual,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestInstanceOf,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TestIn, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ToName, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ToNumber, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ToNumeric, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ToObject, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ToString, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ToBoolean, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateRegExpLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateArrayLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateArrayFromIterable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateEmptyArrayLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateObjectLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateEmptyObjectLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CloneObject, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetTemplateObject,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CreateClosure, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateBlockContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateCatchContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateFunctionContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateFunctionContextWithCells,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateEvalContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateWithContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateMappedArguments,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateUnmappedArguments,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateRestParameter,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::JumpLoop, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Jump, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::JumpConstant, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfNullConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfNotNullConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfUndefinedConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfNotUndefinedConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfUndefinedOrNullConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfTrueConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfFalseConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfJSReceiverConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfForInDoneConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfToBooleanTrueConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfToBooleanFalseConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfToBooleanTrue,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfToBooleanFalse,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::JumpIfTrue, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::JumpIfFalse, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::JumpIfNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::JumpIfNotNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfUndefined,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfNotUndefined,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfUndefinedOrNull,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfJSReceiver,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfForInDone,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SwitchOnSmiNoFeedback,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ForInEnumerate,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ForInPrepare, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ForInNext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ForInStep, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ForOfNext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SetPendingMessage,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Throw, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ReThrow, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Return, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ThrowReferenceErrorIfTdzHole,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ThrowSuperNotCalledIfTdzHole,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ThrowIfNotSuperConstructor,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SwitchOnGeneratorState,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SuspendGenerator,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ResumeGenerator,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::GetIterator, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ArrayDestructure,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Debugger, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::IncBlockCounter,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Abort, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star15, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star14, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star13, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star12, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star11, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star10, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star9, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star8, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star7, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star6, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star5, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star4, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star3, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star2, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star1, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star0, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Illegal, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    let wide_count = count.wrapping_sub(single_count);
    operand_scale = operand_scale::QUADRUPLE;
    write_bytecode(out, Bytecode::Wide, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ExtraWide, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DebugBreakWide,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DebugBreakExtraWide,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak0, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak1, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak2, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak3, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak4, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak5, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DebugBreak6, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Ldar, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaZero, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaUndefined, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaTheHole, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaTdzHole, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaTrue, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaFalse, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaConstant, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaImmutableContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaCurrentContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaCurrentContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaImmutableCurrentContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Mov, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::PushContext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::PopContext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestReferenceEqual,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestUndetectable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TestNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TestUndefined, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TestTypeOf, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaGlobal, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaGlobalInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::StaGlobal, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::StaContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::StaCurrentContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::StaContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::StaCurrentContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LdaLookupSlot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupContextSlotNoCell,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupContextSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupGlobalSlot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupSlotInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupContextSlotNoCellInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupContextSlotInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaLookupGlobalSlotInsideTypeof,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::StaLookupSlot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetNamedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetNamedPropertyFromSuper,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetKeyedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetEnumeratedKeyedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetPrivateField,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::LdaModuleVariable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::StaModuleVariable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SetNamedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DefineNamedOwnProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DefineNamedOwnPropertyInLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SetKeyedProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DefineKeyedOwnProperty,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::StaInArrayLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DefineKeyedOwnPropertyInLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SetPrototypeProperties,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SetPrivateField,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Add, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Sub, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Mul, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Div, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Mod, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Exp, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseOr, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseXor, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseAnd, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ShiftLeft, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ShiftRight, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ShiftRightLogical,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::Add_StringConstant_Internalize,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::AddSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::SubSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::MulSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::DivSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ModSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ExpSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseOrSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseXorSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseAndSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ShiftLeftSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ShiftRightSmi, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ShiftRightLogicalSmi,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Inc, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Dec, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Negate, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::BitwiseNot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ToBooleanLogicalNot,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::LogicalNot, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TypeOf, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DeletePropertyStrict,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::DeletePropertySloppy,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetSuperConstructor,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::FindNonDefaultConstructorOrConstruct,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallAnyReceiver,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CallProperty, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CallProperty0, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CallProperty1, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CallProperty2, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallUndefinedReceiver,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallUndefinedReceiver0,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallUndefinedReceiver1,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallUndefinedReceiver2,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallWithSpread,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CallRuntime, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CallRuntimeForPair,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CallJSRuntime, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::InvokeIntrinsic,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Construct, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ConstructWithSpread,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ConstructForwardAllArgs,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TestEqual, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestEqualStrict,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TestLessThan, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestGreaterThan,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestLessThanOrEqual,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestGreaterThanOrEqual,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::TestInstanceOf,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::TestIn, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ToName, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ToNumber, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ToNumeric, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ToObject, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ToString, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ToBoolean, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateRegExpLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateArrayLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateArrayFromIterable,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateEmptyArrayLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateObjectLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateEmptyObjectLiteral,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CloneObject, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::GetTemplateObject,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::CreateClosure, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateBlockContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateCatchContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateFunctionContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateFunctionContextWithCells,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateEvalContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateWithContext,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateMappedArguments,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateUnmappedArguments,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::CreateRestParameter,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::JumpLoop, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Jump, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::JumpConstant, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfNullConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfNotNullConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfUndefinedConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfNotUndefinedConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfUndefinedOrNullConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfTrueConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfFalseConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfJSReceiverConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfForInDoneConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfToBooleanTrueConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfToBooleanFalseConstant,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfToBooleanTrue,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfToBooleanFalse,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::JumpIfTrue, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::JumpIfFalse, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::JumpIfNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::JumpIfNotNull, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfUndefined,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfNotUndefined,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfUndefinedOrNull,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfJSReceiver,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::JumpIfForInDone,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SwitchOnSmiNoFeedback,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ForInEnumerate,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ForInPrepare, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ForInNext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ForInStep, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ForOfNext, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SetPendingMessage,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Throw, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::ReThrow, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Return, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ThrowReferenceErrorIfTdzHole,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ThrowSuperNotCalledIfTdzHole,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ThrowIfNotSuperConstructor,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SwitchOnGeneratorState,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::SuspendGenerator,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ResumeGenerator,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::GetIterator, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::ArrayDestructure,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Debugger, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(
        out,
        Bytecode::IncBlockCounter,
        operand_scale,
        &raw mut count,
        offset_table as *mut i32,
        index,
        false,
    );
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Abort, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star15, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star14, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star13, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star12, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star11, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star10, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star9, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star8, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star7, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star6, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star5, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star4, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star3, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star2, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star1, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Star0, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    write_bytecode(out, Bytecode::Illegal, operand_scale, &raw mut count, offset_table as *mut i32, index, false);
    index = index.wrapping_add(1);
    let extra_wide_count = count.wrapping_sub(wide_count).wrapping_sub(single_count);
    check_gt!(single_count, wide_count, c"single_count > wide_count");
    check_eq!(
        single_count,
        Bytecodes::BYTECODE_COUNT - Bytecodes::SHORT_STAR_COUNT + 1,
        c"single_count == Bytecodes::kBytecodeCount - Bytecodes::kShortStarCount + 1"
    );
    check_eq!(wide_count, extra_wide_count, c"wide_count == extra_wide_count");
    print_str(
        basic_ostream::shl_i32(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            basic_ostream::shl_i32(
                                print_str(
                                    print_str(
                                        basic_ostream::shl_i32(
                                            print_str(
                                                print_str(
                                                    basic_ostream::shl_i32(
                                                        print_str(
                                                            out as *mut basic_ostream,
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
                                ILLEGAL_BYTECODE_HANDLER_ENCODING,
                            ),
                            c";\n\n".as_ptr(),
                        ),
                        c"// Mapping from Bytecode to a dense form with all the illegal\n".as_ptr(),
                    ),
                    c"// wide Bytecodes removed. Used to index into the builtins table.\n".as_ptr(),
                ),
                c"constexpr uint8_t kWideBytecodeToBuiltinsMapping[".as_ptr(),
            ),
            Bytecodes::BYTECODE_COUNT,
        ),
        c"] = {\n".as_ptr(),
    );
    for i in Bytecodes::BYTECODE_COUNT..2 * Bytecodes::BYTECODE_COUNT {
        let mut offset = *(offset_table as *mut i32).offset(i as isize);
        if offset == ILLEGAL_BYTECODE_HANDLER {
            offset = ILLEGAL_BYTECODE_HANDLER_ENCODING;
        } else {
            offset = offset.wrapping_sub(single_count);
        }
        print_str(basic_ostream::shl_i32(out as *mut basic_ostream, offset), c", ".as_ptr());
    }
    print_str(
        print_str(
            print_str(print_str(out as *mut basic_ostream, c"};\n\n".as_ptr()), c"}  // namespace internal\n".as_ptr()),
            c"}  // namespace v8\n".as_ptr(),
        ),
        c"#endif  // V8_GEN_BUILTINS_GENERATED_BYTECODES_BUILTINS_LIST_H_\n".as_ptr(),
    );
}

/// The same list for Rust, for port/modules/builtin_definitions.rs: a handler's
/// name, the scale of its operands and its bytecode.
pub unsafe fn write_rust(filename: *const i8) {
    rt::object!(out = basic_ofstream::construct_with_s(filename, ios_base::OUT));
    print_str(out as *mut basic_ostream, c"//! The bytecode handlers. Written by bytecode_builtins_list_generator.\n\nmacro_rules! handler_list {\n    ([$($next:tt)+] $($before:tt)*) => { $($next)+! { $($before)*\n".as_ptr());
    {
        let mut t = rt::room!([OperandScale; 3]);
        *(&raw mut t as *mut OperandScale) = operand_scale::SINGLE;
        *(&raw mut t as *mut OperandScale).add(1) = operand_scale::DOUBLE;
        *(&raw mut t as *mut OperandScale).add(2) = operand_scale::QUADRUPLE;
        let range = initializer_list::<u8> { __begin: &raw mut t as *const OperandScale, __size: 3 };
        for scale in rt::values(range.begin(), range.end()) {
            for i in 0..Bytecodes::BYTECODE_COUNT {
                let bytecode = Bytecodes::from_byte(i as u8);
                if !Bytecodes::bytecode_has_handler(bytecode, scale) {
                    continue;
                }
                // The handler for Star0 is used for all short star codes.
                let mut name = rt::room!(basic_string<i8>);
                if matches!(bytecode, Bytecode::Star0) {
                    <basic_string<i8>>::construct_with_s(
                        &raw mut name,
                        c"ShortStar".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                } else {
                    Bytecodes::to_string_with_operand_scale(&raw mut name, bytecode, scale, rt::EMPTY.as_ptr());
                }
                let _name = rt::guard(&raw mut name);
                print_str(
                    basic_ostream::shl_i32(
                        print_str(
                            basic_ostream::shl_i32(
                                print_str(
                                    print_string(
                                        print_str(out as *mut basic_ostream, c"        BCH(".as_ptr()),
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
    print_str(out as *mut basic_ostream, c"    } };\n}\npub(crate) use handler_list;\n".as_ptr());
}

pub unsafe fn main_(argc: i32, argv: *mut *const i8) -> i32 {
    if argc != 2 {
        print_str(print_str(print_str(cerr.p(), c"Usage: ".as_ptr()), *argv.add(0)), c" <output filename>\n".as_ptr());
        exit(1);
    }
    if basic_string_view::<i8, CharTraitsI8>::from_s(*argv.add(1)).ends_with_str(c".rs".as_ptr()) {
        write_rust(*argv.add(1));
    } else {
        write_header(*argv.add(1));
    }
    0
}
