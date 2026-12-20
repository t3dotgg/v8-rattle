// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-interpreter.cc, src/regexp/regexp-interpreter.h
// What libv8.so has in another form than src/regexp/regexp_interpreter.rs, or alone.

use super::*;

impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
        tuple<i16, i32, u32>,
        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_36<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
        ops_2: integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
        ops_3: integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
    ) -> tuple<i16, i32, u32> {
        RawMatchClosure_36::<Char>::call(this, ops, ops_2, ops_3)
    }
}

impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
        tuple<i16, i32, u32>,
        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_38<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
        ops_2: integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
        ops_3: integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
    ) -> tuple<i16, i32, u32> {
        RawMatchClosure_38::<Char>::call(this, ops, ops_2, ops_3)
    }
}

impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
        tuple<i16, i32, u32>,
        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_40<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
        ops_2: integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
        ops_3: integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
    ) -> tuple<i16, i32, u32> {
        RawMatchClosure_40::<Char>::call(this, ops, ops_2, ops_3)
    }
}

impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
        tuple<u32, u32, u32>,
        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_42<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
        ops_2: integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
        ops_3: integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
    ) -> tuple<u32, u32, u32> {
        RawMatchClosure_42::<Char>::call(this, ops, ops_2, ops_3)
    }
}

impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
        tuple<u16, u32, u32>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_43<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
    ) -> tuple<u16, u32, u32> {
        RawMatchClosure_43::<Char>::call(this, ops, ops_2, ops_3)
    }
}

impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
        tuple<u32, u32, u32>,
        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_44<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
        ops_2: integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
        ops_3: integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
    ) -> tuple<u32, u32, u32> {
        RawMatchClosure_44::<Char>::call(this, ops, ops_2, ops_3)
    }
}

impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
        tuple<u16, u32, u32>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_45<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
    ) -> tuple<u16, u32, u32> {
        RawMatchClosure_45::<Char>::call(this, ops, ops_2, ops_3)
    }
}

impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
        tuple<u16, u16, u32>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_46<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
    ) -> tuple<u16, u16, u32> {
        RawMatchClosure_46::<Char>::call(this, ops, ops_2, ops_3)
    }
}

impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
        tuple<u16, u16, u32>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_47<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
    ) -> tuple<u16, u16, u32> {
        RawMatchClosure_47::<Char>::call(this, ops, ops_2, ops_3)
    }
}

impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
        tuple<u16, i32, u32>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_48<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
        ops_2: integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
        ops_3: integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
    ) -> tuple<u16, i32, u32> {
        RawMatchClosure_48::<Char>::call(this, ops, ops_2, ops_3)
    }
}

impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
        tuple<u16, i32, u32>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_49<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
        ops_2: integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
        ops_3: integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
    ) -> tuple<u16, i32, u32> {
        RawMatchClosure_49::<Char>::call(this, ops, ops_2, ops_3)
    }
}
