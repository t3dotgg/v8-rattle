// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-code-generator.cc, src/regexp/regexp-code-generator.h
// What libv8.so has in another form than src/regexp/regexp_code_generator.rs, or alone.

use super::*;

impl<
    T: Copy,
    U: Copy,
    V: Copy,
    Operands: Copy,
    const N: u8,
    const M: u8,
    const K: u8,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
    const N2_5: i32,
>
    CallWith3Args<
        integral_constant<T>,
        integral_constant<T>,
        integral_constant<T>,
        tuple<U, V, *mut Label>,
        integral_constant<T>,
        integral_constant<T>,
        integral_constant<T>,
        N,
        M,
        K,
        L,
        N2,
        N2_2,
        N2_3,
        N2_4,
        N2_5,
        (),
    > for GetArgumentValuesAsTupleClosure<Operands>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
    ) -> tuple<U, V, *mut Label> {
        GetArgumentValuesAsTupleClosure::<Operands>::call_bytecode_operand_names_operand_bytecode_operand_names_operand::<
            T,
            U,
            V,
            N,
            M,
            K,
            L,
            N2,
            N2_2,
            N2_3,
            N2_4,
            N2_5,
        >(this, ops, ops_2, ops_3)
    }
}
