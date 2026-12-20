// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-code-generator.cc, src/regexp/regexp-code-generator.h

use crate::experimental::redline::mutators::explore;
use crate::imports::cout;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::tuple::{
    TupleBytecodeOperandNamesOperand, TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperand,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperandIntegralConstant,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantTable,
    TupleBytecodeOperandNamesOperandTable, TupleBytecodeOperandNamesOperandTable_2, TupleBytecodeOperandNamesOperand_2,
    TupleI16I32U16_2, TupleI16I32U8, TupleI16I32U8_2, TupleI16U32Label, TupleI16U8, TupleImpl0, TupleImpl1_2,
    TupleImplBytecodeOperandNamesOperand0, TupleImplBytecodeOperandNamesOperand0Table,
    TupleImplBytecodeOperandNamesOperand1Character, TupleImplBytecodeOperandNamesOperand1Table,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperand,
    TupleImplBytecodeOperandNamesOperandIntegerSequence, TupleImplBytecodeOperandNamesOperandTable,
    TupleImplIntegerSequenceBytecodeOperandNamesOperand, TupleImplUsize, TupleU16U16Label, TupleU8ZoneVector, apply,
    apply_5, apply_6, apply_get_argument_values_as_tuple_closure, apply_move_bytecode_operand_names_operand,
    apply_move_bytecode_operand_names_operand_2, apply_move_bytecode_operand_names_operand_3, apply_move_tuple_tuple,
    make_tuple, make_tuple_10, make_tuple_12, make_tuple_14, make_tuple_3, make_tuple_5, make_tuple_7, make_tuple_8,
    tuple, tuple_10, tuple_2, tuple_3, tuple_7, tuple_9,
};
use crate::lib::type_traits::{Invoke, integral_constant};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::container_utils;
use crate::src::base::flags::FlagsPropertyHandlerFlags;
use crate::src::base::logging::{check_lt_2, unreachable};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::label::Label;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{AllocationAlignment, AllocationType, BITS_PER_BYTE};
use crate::src::compiler::turboshaft::assembler;
use crate::src::copies::lib::ostream::endl;
use crate::src::copies::lib::tuple::{
    TupleBytecodeOperandNamesOperandCharacter, TupleImplBytecodeOperandNamesOperand3,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandBytecodeOperandNamesOperand,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegerSequence,
    apply_get_argument_values_as_tuple_closure_2, apply_get_argument_values_as_tuple_closure_3,
    apply_get_argument_values_as_tuple_closure_4, make_tuple_u16, make_tuple_u8_i16, make_tuple_u8_label,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::checked_cast_heap_object_direct_handle;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase, TrustedByteArray};
use crate::src::objects::js_regexp::RegExpData;
use crate::src::regexp::regexp_ast::StandardCharacterSet;
use crate::src::regexp::regexp_bytecode_iterator::BytecodeIterator;
use crate::src::regexp::regexp_bytecodes::{
    Bytecode, BytecodeOperandNamesOperandAdvanceCpAndGoto, BytecodeOperandNamesOperandAdvanceCurrentPosition,
    BytecodeOperandNamesOperandAdvanceRegister, BytecodeOperandNamesOperandAndCheck4Chars,
    BytecodeOperandNamesOperandAndCheckNot4Chars, BytecodeOperandNamesOperandBacktrack,
    BytecodeOperandNamesOperandCheck4Chars, BytecodeOperandNamesOperandCheckAtStart,
    BytecodeOperandNamesOperandCheckBitInTable, BytecodeOperandNamesOperandCheckCharacter,
    BytecodeOperandNamesOperandCheckCharacterAfterAnd, BytecodeOperandNamesOperandCheckCharacterGT,
    BytecodeOperandNamesOperandCheckCharacterInRange, BytecodeOperandNamesOperandCheckCharacterLT,
    BytecodeOperandNamesOperandCheckCharacterNotInRange, BytecodeOperandNamesOperandCheckFixedLengthLoop,
    BytecodeOperandNamesOperandCheckNot4Chars, BytecodeOperandNamesOperandCheckNotAtStart,
    BytecodeOperandNamesOperandCheckNotBackRef, BytecodeOperandNamesOperandCheckNotBackRefBackward,
    BytecodeOperandNamesOperandCheckNotBackRefNoCase, BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward,
    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode,
    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward, BytecodeOperandNamesOperandCheckNotCharacter,
    BytecodeOperandNamesOperandCheckNotCharacterAfterAnd, BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd,
    BytecodeOperandNamesOperandCheckPosition, BytecodeOperandNamesOperandCheckSpecialClassRanges,
    BytecodeOperandNamesOperandClearRegisters, BytecodeOperandNamesOperandGoTo,
    BytecodeOperandNamesOperandIfRegisterEqPos, BytecodeOperandNamesOperandIfRegisterGE,
    BytecodeOperandNamesOperandIfRegisterLT, BytecodeOperandNamesOperandLoad2CurrentChars,
    BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked, BytecodeOperandNamesOperandLoad4CurrentChars,
    BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked, BytecodeOperandNamesOperandLoadCurrentCharacter,
    BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked, BytecodeOperandNamesOperandPopRegister,
    BytecodeOperandNamesOperandPushBacktrack, BytecodeOperandNamesOperandPushRegister,
    BytecodeOperandNamesOperandReadCurrentPositionFromRegister,
    BytecodeOperandNamesOperandReadStackPointerFromRegister, BytecodeOperandNamesOperandSetCurrentPositionFromEnd,
    BytecodeOperandNamesOperandSetRegister, BytecodeOperandNamesOperandSkipUntilBitInTable,
    BytecodeOperandNamesOperandSkipUntilChar, BytecodeOperandNamesOperandSkipUntilCharAnd,
    BytecodeOperandNamesOperandSkipUntilCharOrChar, BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
    BytecodeOperandNamesOperandSkipUntilOneOfMasked, BytecodeOperandNamesOperandSkipUntilOneOfMasked3,
    BytecodeOperandNamesOperandWriteCurrentPositionToRegister, BytecodeOperandNamesOperandWriteStackPointerToRegister,
    BytecodeOperandType, BytecodeOperandsAdvanceCpAndGoto, BytecodeOperandsAdvanceCurrentPosition,
    BytecodeOperandsAdvanceRegister, BytecodeOperandsAndCheck4Chars, BytecodeOperandsAndCheckNot4Chars,
    BytecodeOperandsBacktrack, BytecodeOperandsBase, BytecodeOperandsBaseChar, BytecodeOperandsBaseCheckBitInTable,
    BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd, BytecodeOperandsBaseJumpTarget,
    BytecodeOperandsBaseSkipUntilOneOfMasked, BytecodeOperandsBaseSkipUntilOneOfMasked3, BytecodeOperandsBase_2,
    BytecodeOperandsBase_3, BytecodeOperandsCheck4Chars, BytecodeOperandsCheckAtStart, BytecodeOperandsCheckBitInTable,
    BytecodeOperandsCheckCharacter, BytecodeOperandsCheckCharacterAfterAnd, BytecodeOperandsCheckCharacterGT,
    BytecodeOperandsCheckCharacterInRange, BytecodeOperandsCheckCharacterLT, BytecodeOperandsCheckCharacterNotInRange,
    BytecodeOperandsCheckFixedLengthLoop, BytecodeOperandsCheckNot4Chars, BytecodeOperandsCheckNotAtStart,
    BytecodeOperandsCheckNotBackRef, BytecodeOperandsCheckNotBackRefBackward, BytecodeOperandsCheckNotBackRefNoCase,
    BytecodeOperandsCheckNotBackRefNoCaseBackward, BytecodeOperandsCheckNotBackRefNoCaseUnicode,
    BytecodeOperandsCheckNotBackRefNoCaseUnicodeBackward, BytecodeOperandsCheckNotCharacter,
    BytecodeOperandsCheckNotCharacterAfterAnd, BytecodeOperandsCheckNotCharacterAfterMinusAnd,
    BytecodeOperandsCheckPosition, BytecodeOperandsCheckSpecialClassRanges, BytecodeOperandsClearRegisters,
    BytecodeOperandsGoTo, BytecodeOperandsIfRegisterEqPos, BytecodeOperandsIfRegisterGE, BytecodeOperandsIfRegisterLT,
    BytecodeOperandsLoad2CurrentChars, BytecodeOperandsLoad2CurrentCharsUnchecked, BytecodeOperandsLoad4CurrentChars,
    BytecodeOperandsLoad4CurrentCharsUnchecked, BytecodeOperandsLoadCurrentCharacter,
    BytecodeOperandsLoadCurrentCharacterUnchecked, BytecodeOperandsPopRegister, BytecodeOperandsPushBacktrack,
    BytecodeOperandsPushRegister, BytecodeOperandsReadCurrentPositionFromRegister,
    BytecodeOperandsReadStackPointerFromRegister, BytecodeOperandsSetCurrentPositionFromEnd,
    BytecodeOperandsSetRegister, BytecodeOperandsSkipUntilBitInTable, BytecodeOperandsSkipUntilChar,
    BytecodeOperandsSkipUntilCharAnd, BytecodeOperandsSkipUntilCharOrChar, BytecodeOperandsSkipUntilGtOrNotBitInTable,
    BytecodeOperandsSkipUntilOneOfMasked, BytecodeOperandsSkipUntilOneOfMasked3,
    BytecodeOperandsWriteCurrentPositionToRegister, BytecodeOperandsWriteStackPointerToRegister, Bytecodes,
    ForEachOperandOfType, Get, Get_2, Get_3,
};
use crate::src::regexp::regexp_error::Error;
use crate::src::regexp::regexp_macro_assembler::{
    RegExpMacroAssembler, RegExpMacroAssemblerVtable, SkipUntilOneOfMasked3Args, StackCheckFlag,
};
use crate::src::utils::bit_vector::BitVector;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator {
    pub isolate: *mut Isolate,
    pub zone: Zone,
    pub masm: *mut RegExpMacroAssembler,
    pub bytecode: DirectHandle<TrustedByteArray>,
    pub iter: BytecodeIterator,
    /// Zone allocated Array of Labels for each offset. Access is only valid for
    /// offsets that are jump targets (indicated by jump_targets).
    pub labels: *mut Label,
    /// BitVector indicating if a specific offset is a valid jump target.
    /// Labels are allocated for all offsets that are jump targets.
    pub jump_targets: BitVector,
    /// BitVector indicating if a specific offset is an indirect jump target.
    /// Indirect Jump Targets are all targets of `push_backtrack`.
    /// This is required for CFI.
    pub indirect_jump_targets: BitVector,
    pub has_unsupported_bytecode: bool,
}

impl CodeGenerator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeIterator::destroy(&raw mut (*this).iter);
        Zone::destroy(&raw mut (*this).zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorResult {
    pub error: Error,
    pub code: DirectHandle<Code>,
}

impl CodeGeneratorResult {
    #[inline]
    pub unsafe fn new(code: DirectHandle<Code>) -> Self { Self { error: Error::None, code } }

    #[inline]
    pub unsafe fn unsupported_bytecode() -> Self { Self::from_error(Error::UnsupportedBytecode) }

    #[inline]
    pub unsafe fn succeeded(self) -> bool { matches!(self.error, Error::None) }

    #[inline]
    pub unsafe fn code(self) -> DirectHandle<Code> { self.code }

    #[inline]
    pub unsafe fn from_error(err: Error) -> Self { Self { error: err, code: DirectHandle::<Code>::new() } }
}

impl rt::Destroy for CodeGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeGenerator) { CodeGenerator::destroy(this) }
}

impl CodeGenerator {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        masm: *mut RegExpMacroAssembler,
        bytecode: DirectHandle<TrustedByteArray>,
    ) {
        (*this).isolate = isolate;
        Zone::construct(&raw mut (*this).zone, Isolate::allocator((*this).isolate), c"CodeGenerator".as_ptr());
        (*this).masm = masm;
        (*this).bytecode = bytecode;
        BytecodeIterator::construct(&raw mut (*this).iter, (*this).bytecode);
        (*this).labels = Zone::allocate_array::<Label>(
            &raw mut (*this).zone,
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::ulength(
                (*this).bytecode.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
            )) as usize,
        );
        BitVector::construct_with_length(
            &raw mut (*this).jump_targets,
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::ulength(
                (*this).bytecode.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
            )) as i32,
            &raw mut (*this).zone,
        );
        BitVector::construct_with_length(
            &raw mut (*this).indirect_jump_targets,
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::ulength(
                (*this).bytecode.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
            )) as i32,
            &raw mut (*this).zone,
        );
        (*this).has_unsupported_bytecode = false;
    }

    pub unsafe fn assemble(
        this: *mut Self,
        re_data: DirectHandle<RegExpData>,
        flags: FlagsPropertyHandlerFlags,
    ) -> CodeGeneratorResult {
        Self::pre_visit_bytecodes(this);
        BytecodeIterator::reset(&raw mut (*this).iter);
        Self::visit_bytecodes(this);
        if (*this).has_unsupported_bytecode {
            return CodeGeneratorResult::unsupported_bytecode();
        }
        let code =
            checked_cast_heap_object_direct_handle(((**((*this).masm as *const *const RegExpMacroAssemblerVtable))
                .get_code)(
                (*this).masm, rt::same_bytes(re_data), rt::same_bytes(flags)
            ));
        CodeGeneratorResult::new(code)
    }

    /// Returns the value for |operand_id| of the current bytecode in the format
    /// expected by the macro assembler.
    /// E.g. converts an uint32_t bytecode offset to a Label*.
    pub unsafe fn get_argument_value<T: Copy, U: Copy, const OPERAND: i32, const N: i32>(this: *mut Self) -> T
    where
        U: Get<T, OPERAND, N>,
    {
        let value = <U as Get<T, OPERAND, N>>::get(
            (*this).bytecode,
            BytecodeIterator::current_offset(&raw const (*this).iter) as i32,
            &raw mut (*this).zone,
        );
        // If the operand is a jump_target, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn get_argument_value_2<T: Copy, const OPERAND: i32, const N: i32>(this: *mut Self) -> *mut Label
    where
        T: Get<u32, OPERAND, N>,
    {
        let value = <T as Get<u32, OPERAND, N>>::get(
            (*this).bytecode,
            BytecodeIterator::current_offset(&raw const (*this).iter) as i32,
            &raw mut (*this).zone,
        );
        // If the operand is a jump_target, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::get_label(this, value)
    }

    pub unsafe fn get_argument_value_table<T: Copy, const OPERAND: i32>(ret: *mut ZoneVector<u8>, this: *mut Self)
    where
        T: Get_3<OPERAND>,
    {
        let mut value = rt::room!(ZoneVector<u8>);
        <T as Get_3<OPERAND>>::get(
            &raw mut value,
            (*this).bytecode,
            BytecodeIterator::current_offset(&raw const (*this).iter) as i32,
            &raw mut (*this).zone,
        );
        // If the operand is a jump_target, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        ZoneVector::<u8>::construct_move(ret, &raw mut value);
    }

    /// Returns all the argument values of the current bytecode as a tuple.
    pub unsafe fn get_argument_values_as_tuple<
        T: Copy,
        U: Copy,
        V: Copy,
        Operands: Copy,
        const N: u8,
        const M: u8,
        const K: i32,
        const L: i32,
        const N2: i32,
        const N2_2: i32,
    >(
        this: *mut Self,
    ) -> tuple_2<T, U>
    where
        *mut GetArgumentValuesAsTupleClosure<Operands>: Invoke<
                integral_constant<V>,
                integral_constant<V>,
                tuple_2<T, U>,
                GetArgumentValuesAsTupleClosure<Operands>,
                *const integral_constant<V>,
                *const integral_constant<V>,
                N,
                M,
                K,
                L,
                N2,
                N2_2,
            >,
    {
        let filtered_ops = TupleBytecodeOperandNamesOperand::<integral_constant<V>, integral_constant<V>> {
            __base: TupleImplBytecodeOperandNamesOperandIntegerSequence::<integral_constant<V>, integral_constant<V>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        };
        apply::<
            *mut GetArgumentValuesAsTupleClosure<Operands>,
            *const TupleBytecodeOperandNamesOperand<integral_constant<V>, integral_constant<V>>,
            tuple_2<T, U>,
            GetArgumentValuesAsTupleClosure<Operands>,
            *const TupleBytecodeOperandNamesOperand<integral_constant<V>, integral_constant<V>>,
            integral_constant<V>,
            integral_constant<V>,
            N,
            M,
            K,
            L,
            N2,
            N2_2,
        >(
            &mut GetArgumentValuesAsTupleClosure::<Operands> { this_: this, _of: std::marker::PhantomData },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn get_argument_values_as_tuple_2<
        T: Copy,
        U: Copy,
        Operands: Copy,
        const N: u8,
        const M: u8,
        const K: i32,
    >(
        this: *mut Self,
    ) -> tuple<T> {
        let filtered_ops = TupleBytecodeOperandNamesOperand_2::<integral_constant<U>> {
            __base: TupleImplIntegerSequenceBytecodeOperandNamesOperand::<integral_constant<U>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        };
        apply_move_tuple_tuple::<
            GetArgumentValuesAsTupleClosure<Operands>,
            TupleBytecodeOperandNamesOperand_2<integral_constant<U>>,
            T,
            integral_constant<U>,
            N,
            M,
            K,
        >(
            &mut GetArgumentValuesAsTupleClosure::<Operands> { this_: this, _of: std::marker::PhantomData },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn get_argument_values_as_tuple_3<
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
    >(
        this: *mut Self,
    ) -> tuple_3<T, U, *mut Label> {
        let filtered_ops = TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperand::<
            integral_constant<V>,
            integral_constant<V>,
            integral_constant<V>,
        > {
            __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperand::<
                integral_constant<V>,
                integral_constant<V>,
                integral_constant<V>,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        };
        apply_5::<
            *mut GetArgumentValuesAsTupleClosure<Operands>,
            *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperand<
                integral_constant<V>,
                integral_constant<V>,
                integral_constant<V>,
            >,
            tuple_3<T, U, *mut Label>,
            GetArgumentValuesAsTupleClosure<Operands>,
            (),
            (),
            N,
            M,
            K,
            L,
            N2,
            N2_2,
            N2_3,
            N2_4,
            N2_5,
        >(
            &mut GetArgumentValuesAsTupleClosure::<Operands> { this_: this, _of: std::marker::PhantomData },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn get_argument_values_as_tuple_5<T: Copy, Operands: Copy, const N: u8, const M: i32>(
        this: *mut Self,
    ) -> tuple<*mut Label> {
        let filtered_ops = TupleBytecodeOperandNamesOperand_2::<integral_constant<T>> {
            __base: TupleImplIntegerSequenceBytecodeOperandNamesOperand::<integral_constant<T>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        };
        apply_get_argument_values_as_tuple_closure::<Operands, T, N, M>(
            &mut GetArgumentValuesAsTupleClosure::<Operands> { this_: this, _of: std::marker::PhantomData },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn get_argument_values_as_tuple_9<
        T: Copy,
        U: Copy,
        Operands: Copy,
        const N: u8,
        const M: u8,
        const K: i32,
        const L: i32,
        const N2: i32,
        const N2_2: i32,
        const N2_3: i32,
        const N2_4: i32,
        const N2_5: i32,
    >(
        this: *mut Self,
    ) -> tuple_10<
        i16,
        i16,
        u16,
        T,
        i32,
        *mut Label,
        *mut Label,
        TupleImpl0<i16, i16, u16, T, i32, *mut Label, *mut Label>,
    > {
        let filtered_ops = tuple_10::<
            integral_constant<U>,
            integral_constant<U>,
            integral_constant<U>,
            integral_constant<U>,
            integral_constant<U>,
            integral_constant<U>,
            integral_constant<U>,
            TupleImplBytecodeOperandNamesOperand0<
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
            >,
        > {
            __base: TupleImplBytecodeOperandNamesOperand0::<
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        };
        apply_move_bytecode_operand_names_operand_2::<
            GetArgumentValuesAsTupleClosure<Operands>,
            *const tuple_10<
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                TupleImplBytecodeOperandNamesOperand0<
                    integral_constant<U>,
                    integral_constant<U>,
                    integral_constant<U>,
                    integral_constant<U>,
                    integral_constant<U>,
                    integral_constant<U>,
                    integral_constant<U>,
                >,
            >,
            T,
            *mut Label,
            *const tuple_10<
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                TupleImplBytecodeOperandNamesOperand0<
                    integral_constant<U>,
                    integral_constant<U>,
                    integral_constant<U>,
                    integral_constant<U>,
                    integral_constant<U>,
                    integral_constant<U>,
                    integral_constant<U>,
                >,
            >,
            N,
            M,
            K,
            L,
            N2,
            N2_2,
            N2_3,
            N2_4,
            N2_5,
        >(
            &mut GetArgumentValuesAsTupleClosure::<Operands> { this_: this, _of: std::marker::PhantomData },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn get_argument_values_as_tuple_4(ret: *mut TupleU8ZoneVector, this: *mut Self) {
        let filtered_ops = TupleBytecodeOperandNamesOperandTable {
            __base: TupleImplBytecodeOperandNamesOperandTable { _empty: 0, _of: std::marker::PhantomData },
            _of: std::marker::PhantomData,
        };
        crate::src::copies::lib::tuple::apply_get_argument_values_as_tuple_closure(
            ret,
            &mut GetArgumentValuesAsTupleClosure::<BytecodeOperandsCheckBitInTable> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        );
    }

    pub unsafe fn get_argument_values_as_tuple_6(this: *mut Self) -> TupleU16U16Label {
        let filtered_ops =
            TupleBytecodeOperandNamesOperandCharacter { __base: TupleImplBytecodeOperandNamesOperand3 { _empty: 0 } };
        apply_6::<
            *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckNotCharacterAfterMinusAnd>,
            *const TupleBytecodeOperandNamesOperandCharacter,
            TupleU16U16Label,
            GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckNotCharacterAfterMinusAnd>,
            *const TupleBytecodeOperandNamesOperandCharacter,
            integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
            integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
            integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
            integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
            integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        >(
            &mut GetArgumentValuesAsTupleClosure::<BytecodeOperandsCheckNotCharacterAfterMinusAnd> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn get_argument_values_as_tuple_7(ret: *mut TupleI16I32U8_2, this: *mut Self) {
        let filtered_ops = TupleBytecodeOperandNamesOperandTable_2 {
            __base: TupleImplBytecodeOperandNamesOperand1Table { _empty: 0, _of: std::marker::PhantomData },
            _of: std::marker::PhantomData,
        };
        apply_get_argument_values_as_tuple_closure_2(
            ret,
            &mut GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilBitInTable> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        );
    }

    pub unsafe fn get_argument_values_as_tuple_8(this: *mut Self) -> TupleI16I32U16_2 {
        let filtered_ops = crate::lib::tuple::TupleBytecodeOperandNamesOperandCharacter {
            __base: TupleImplBytecodeOperandNamesOperand1Character { _empty: 0, _of: std::marker::PhantomData },
            _of: std::marker::PhantomData,
        };
        apply_move_bytecode_operand_names_operand::<
            GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilChar>,
            *const crate::lib::tuple::TupleBytecodeOperandNamesOperandCharacter,
            u16,
            *mut Label,
            *const crate::lib::tuple::TupleBytecodeOperandNamesOperandCharacter,
        >(
            &mut GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilChar> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn get_argument_values_as_tuple_10(ret: *mut TupleI16U8, this: *mut Self) {
        let filtered_ops = TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantTable {
            __base: TupleImplBytecodeOperandNamesOperand0Table { _empty: 0, _of: std::marker::PhantomData },
            _of: std::marker::PhantomData,
        };
        apply_get_argument_values_as_tuple_closure_3(
            ret,
            &mut GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilGtOrNotBitInTable> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        );
    }

    pub unsafe fn get_argument_values_as_tuple_11(ret: *mut TupleI16I32U8, this: *mut Self) {
        let filtered_ops = TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperandIntegralConstant { __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandBytecodeOperandNamesOperand { _empty: 0 }, _of: std::marker::PhantomData };
        apply_get_argument_values_as_tuple_closure_4(
            ret,
            &mut GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilOneOfMasked3> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        );
    }

    pub unsafe fn get_argument_values_as_tuple_12(this: *mut Self) -> TupleI16U32Label {
        let filtered_ops =
            TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand {
                __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegerSequence { _empty: 0 },
                _of: std::marker::PhantomData,
            };
        apply_move_bytecode_operand_names_operand_3::<GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked>, *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand, *mut Label, *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand>(&mut GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilOneOfMasked> { this_: this, _of: std::marker::PhantomData }, &raw const filtered_ops)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetArgumentValuesAsTupleClosure<Operands> {
    pub this_: *mut CodeGenerator,
    pub _of: std::marker::PhantomData<Operands>,
}

impl<Operands: Copy> GetArgumentValuesAsTupleClosure<Operands> {
    #[inline]
    pub unsafe fn call<
        T: Copy,
        U: Copy,
        const N: u8,
        const M: u8,
        const K: i32,
        const L: i32,
        const N2: i32,
        const N2_2: i32,
    >(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
    ) -> tuple_2<U, *mut Label> {
        make_tuple::<U, *mut Label, tuple_2<U, *mut Label>, U, *mut Label>(
            CodeGenerator::get_argument_value::<
                U,
                BytecodeOperandsBase<N, M, { BytecodeOperandType::JumpTarget as u8 }>,
                K,
                L,
            >((*this).this_),
            CodeGenerator::get_argument_value_2::<
                BytecodeOperandsBase<N, M, { BytecodeOperandType::JumpTarget as u8 }>,
                N2,
                N2_2,
            >((*this).this_),
        )
    }

    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, const N: u8, const M: u8, const K: i32>(
        this: *const Self,
        ops: integral_constant<T>,
    ) -> tuple<U> {
        make_tuple_14::<U>(CodeGenerator::get_argument_value::<U, BytecodeOperandsBase_2<N, M>, K, 2>((*this).this_))
    }

    #[inline]
    pub unsafe fn call_bytecode_operand_names_operand<
        T: Copy,
        U: Copy,
        const N: u8,
        const M: u8,
        const K: i32,
        const L: i32,
    >(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
    ) -> tuple_2<u16, U> {
        make_tuple::<u16, U, tuple_2<u16, U>, u16, U>(
            CodeGenerator::get_argument_value::<
                u16,
                BytecodeOperandsBase<N, { BytecodeOperandType::Register as u8 }, M>,
                K,
                2,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                U,
                BytecodeOperandsBase<N, { BytecodeOperandType::Register as u8 }, M>,
                L,
                4,
            >((*this).this_),
        )
    }

    #[inline]
    pub unsafe fn call_bytecode_operand_names_operand_bytecode_operand_names_operand<
        T: Copy,
        U: Copy,
        V: Copy,
        const N: u8,
        const M: u8,
        const K: u8,
        const L: i32,
        const N2: i32,
        const N2_2: i32,
        const N2_3: i32,
        const N2_4: i32,
        const N2_5: i32,
    >(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
    ) -> tuple_3<U, V, *mut Label> {
        make_tuple_12::<U, V, *mut Label>(
            CodeGenerator::get_argument_value::<U, BytecodeOperandsBaseJumpTarget<N, M, K>, L, N2>((*this).this_),
            CodeGenerator::get_argument_value::<V, BytecodeOperandsBaseJumpTarget<N, M, K>, N2_2, N2_3>((*this).this_),
            CodeGenerator::get_argument_value_2::<BytecodeOperandsBaseJumpTarget<N, M, K>, N2_4, N2_5>((*this).this_),
        )
    }

    #[inline]
    pub unsafe fn call_3<T: Copy, const N: u8, const M: i32>(
        this: *const Self,
        ops: integral_constant<T>,
    ) -> tuple<*mut Label> {
        make_tuple_14::<*mut Label>(CodeGenerator::get_argument_value_2::<
            BytecodeOperandsBase_2<N, { BytecodeOperandType::JumpTarget as u8 }>,
            M,
            4,
        >((*this).this_))
    }

    #[inline]
    pub unsafe fn call_bytecode_operand_names_operand_bytecode_operand_names_operand_2<
        T: Copy,
        U: Copy,
        const N: u8,
        const M: u8,
        const K: i32,
        const L: i32,
        const N2: i32,
        const N2_2: i32,
        const N2_3: i32,
        const N2_4: i32,
        const N2_5: i32,
    >(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
        ops_4: integral_constant<T>,
        ops_5: integral_constant<T>,
        ops_6: integral_constant<T>,
        ops_7: integral_constant<T>,
    ) -> tuple_10<
        i16,
        i16,
        u16,
        U,
        i32,
        *mut Label,
        *mut Label,
        TupleImpl0<i16, i16, u16, U, i32, *mut Label, *mut Label>,
    > {
        make_tuple_8::<i16, u16, U, *mut Label>(
            CodeGenerator::get_argument_value::<i16, BytecodeOperandsBaseChar<N, M>, K, 2>((*this).this_),
            CodeGenerator::get_argument_value::<i16, BytecodeOperandsBaseChar<N, M>, L, 4>((*this).this_),
            CodeGenerator::get_argument_value::<u16, BytecodeOperandsBaseChar<N, M>, N2, 6>((*this).this_),
            CodeGenerator::get_argument_value::<U, BytecodeOperandsBaseChar<N, M>, N2_2, 8>((*this).this_),
            CodeGenerator::get_argument_value::<i32, BytecodeOperandsBaseChar<N, M>, N2_3, 12>((*this).this_),
            CodeGenerator::get_argument_value_2::<BytecodeOperandsBaseChar<N, M>, N2_4, 16>((*this).this_),
            CodeGenerator::get_argument_value_2::<BytecodeOperandsBaseChar<N, M>, N2_5, 20>((*this).this_),
        )
    }
}

impl GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckBitInTable> {
    #[inline]
    pub unsafe fn call_bytecode_operands(
        ret: *mut TupleU8ZoneVector,
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
    ) {
        {
            let mut t = rt::room!(ZoneVector<u8>);
            make_tuple_3::<*mut Label, ZoneVector<u8>, Label, ZoneVector<u8>>(
                ret,
                CodeGenerator::get_argument_value_2::<
                    BytecodeOperandsBaseCheckBitInTable,
                    { BytecodeOperandNamesOperandCheckBitInTable::on_bit_set as i32 },
                    4,
                >((*this).this_),
                {
                    CodeGenerator::get_argument_value_table::<
                        BytecodeOperandsBaseCheckBitInTable,
                        { BytecodeOperandNamesOperandCheckBitInTable::table as i32 },
                    >(&raw mut t, (*this).this_);
                    &raw mut t
                },
            );
        }
    }
}

impl GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckNotCharacterAfterMinusAnd> {
    #[inline]
    pub unsafe fn call_bytecode_operand_names_operand_2(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_4: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    ) -> TupleU16U16Label {
        make_tuple_10::<*mut Label>(
            CodeGenerator::get_argument_value::<
                u16,
                BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd,
                { BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::character as i32 },
                2,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                u16,
                BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd,
                { BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::minus as i32 },
                4,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                u16,
                BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd,
                { BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::mask as i32 },
                6,
            >((*this).this_),
            CodeGenerator::get_argument_value_2::<
                BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd,
                { BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::on_not_equal as i32 },
                8,
            >((*this).this_),
        )
    }
}

impl GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilBitInTable> {
    #[inline]
    pub unsafe fn call_skip_until_bit_in_table(
        ret: *mut TupleI16I32U8_2,
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    ) {
        {
            let mut t = rt::room!(ZoneVector<u8>);
            make_tuple_u8_label(
                ret,
                CodeGenerator::get_argument_value::<
                    i16,
                    BytecodeOperandsBase_3<
                        { Bytecode::SkipUntilBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::cp_offset as i32 },
                    2,
                >((*this).this_),
                CodeGenerator::get_argument_value::<
                    i16,
                    BytecodeOperandsBase_3<
                        { Bytecode::SkipUntilBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::advance_by as i32 },
                    4,
                >((*this).this_),
                {
                    CodeGenerator::get_argument_value_table::<
                        BytecodeOperandsBase_3<
                            { Bytecode::SkipUntilBitInTable as u8 },
                            { BytecodeOperandType::BitTable as u8 },
                        >,
                        { BytecodeOperandNamesOperandSkipUntilBitInTable::table as i32 },
                    >(&raw mut t, (*this).this_);
                    &raw mut t
                },
                &mut CodeGenerator::get_argument_value::<
                    i32,
                    BytecodeOperandsBase_3<
                        { Bytecode::SkipUntilBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::bounds_check_offset as i32 },
                    24,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value_2::<
                    BytecodeOperandsBase_3<
                        { Bytecode::SkipUntilBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::on_match as i32 },
                    28,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value_2::<
                    BytecodeOperandsBase_3<
                        { Bytecode::SkipUntilBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::on_no_match as i32 },
                    32,
                >((*this).this_),
            );
        }
    }
}

impl GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilChar> {
    #[inline]
    pub unsafe fn call_skip_until_char(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
    ) -> TupleI16I32U16_2 {
        make_tuple_5::<i16, u16, *mut Label>(
            CodeGenerator::get_argument_value::<
                i16,
                BytecodeOperandsBase_3<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>,
                { BytecodeOperandNamesOperandSkipUntilChar::cp_offset as i32 },
                2,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                i16,
                BytecodeOperandsBase_3<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>,
                { BytecodeOperandNamesOperandSkipUntilChar::advance_by as i32 },
                4,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                u16,
                BytecodeOperandsBase_3<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>,
                { BytecodeOperandNamesOperandSkipUntilChar::character as i32 },
                6,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                i32,
                BytecodeOperandsBase_3<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>,
                { BytecodeOperandNamesOperandSkipUntilChar::bounds_check_offset as i32 },
                8,
            >((*this).this_),
            CodeGenerator::get_argument_value_2::<
                BytecodeOperandsBase_3<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>,
                { BytecodeOperandNamesOperandSkipUntilChar::on_match as i32 },
                12,
            >((*this).this_),
            CodeGenerator::get_argument_value_2::<
                BytecodeOperandsBase_3<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>,
                { BytecodeOperandNamesOperandSkipUntilChar::on_no_match as i32 },
                16,
            >((*this).this_),
        )
    }
}

impl GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilGtOrNotBitInTable> {
    #[inline]
    pub unsafe fn call_bytecode_operands(
        ret: *mut TupleI16U8,
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    ) {
        {
            let mut t = rt::room!(ZoneVector<u8>);
            make_tuple_u16(
                ret,
                CodeGenerator::get_argument_value::<
                    i16,
                    BytecodeOperandsBaseChar<
                        { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::cp_offset as i32 },
                    2,
                >((*this).this_),
                CodeGenerator::get_argument_value::<
                    i16,
                    BytecodeOperandsBaseChar<
                        { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::advance_by as i32 },
                    4,
                >((*this).this_),
                CodeGenerator::get_argument_value::<
                    u16,
                    BytecodeOperandsBaseChar<
                        { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::character as i32 },
                    6,
                >((*this).this_),
                {
                    CodeGenerator::get_argument_value_table::<
                        BytecodeOperandsBaseChar<
                            { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                            { BytecodeOperandType::BitTable as u8 },
                        >,
                        { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::table as i32 },
                    >(&raw mut t, (*this).this_);
                    &raw mut t
                },
                &mut CodeGenerator::get_argument_value::<
                    i32,
                    BytecodeOperandsBaseChar<
                        { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::bounds_check_offset as i32 },
                    24,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value_2::<
                    BytecodeOperandsBaseChar<
                        { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::on_match as i32 },
                    28,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value_2::<
                    BytecodeOperandsBaseChar<
                        { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::on_no_match as i32 },
                    32,
                >((*this).this_),
            );
        }
    }
}

impl GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked3> {
    #[inline]
    pub unsafe fn call_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand(
        ret: *mut TupleI16I32U8,
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_13: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_14: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_15: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_16: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_17: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_18: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_19: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_20: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    ) {
        {
            let mut t = rt::room!(ZoneVector<u8>);
            make_tuple_u8_i16(
                ret,
                CodeGenerator::get_argument_value::<
                    i16,
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc0_cp_offset as i32 },
                    2,
                >((*this).this_),
                CodeGenerator::get_argument_value::<
                    i16,
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc0_advance_by as i32 },
                    4,
                >((*this).this_),
                {
                    CodeGenerator::get_argument_value_table::<
                        BytecodeOperandsBaseSkipUntilOneOfMasked3,
                        { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc0_table as i32 },
                    >(&raw mut t, (*this).this_);
                    &raw mut t
                },
                &mut CodeGenerator::get_argument_value::<
                    i32,
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc1_bounds_check_offset as i32 },
                    24,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value_2::<
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc1_on_failure as i32 },
                    28,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    i16,
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc1_cp_offset as i32 },
                    32,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    u32,
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc2_characters as i32 },
                    36,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    u32,
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc2_mask as i32 },
                    40,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    i16,
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc3_by as i32 },
                    44,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    i32,
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc4_bounds_check_offset as i32 },
                    48,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    i16,
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc4_cp_offset as i32 },
                    52,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    u32,
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc5_characters as i32 },
                    56,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    u32,
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc5_mask as i32 },
                    60,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value_2::<
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc5_on_equal as i32 },
                    64,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    u32,
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc6_characters as i32 },
                    68,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    u32,
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc6_mask as i32 },
                    72,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value_2::<
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc6_on_equal as i32 },
                    76,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    u32,
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc7_characters as i32 },
                    80,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    u32,
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc7_mask as i32 },
                    84,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value_2::<
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::fallthrough_jump_target as i32 },
                    88,
                >((*this).this_),
            );
        }
    }
}

impl GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked> {
    #[inline]
    pub unsafe fn call_bytecode_operand_names_operand_bytecode_operands(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    ) -> TupleI16U32Label {
        make_tuple_7::<i16, *mut Label>(
            CodeGenerator::get_argument_value::<
                i16,
                BytecodeOperandsBaseSkipUntilOneOfMasked,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::cp_offset as i32 },
                2,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                i16,
                BytecodeOperandsBaseSkipUntilOneOfMasked,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::advance_by as i32 },
                4,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                u32,
                BytecodeOperandsBaseSkipUntilOneOfMasked,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::both_chars as i32 },
                8,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                u32,
                BytecodeOperandsBaseSkipUntilOneOfMasked,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::both_mask as i32 },
                12,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                i32,
                BytecodeOperandsBaseSkipUntilOneOfMasked,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::max_offset as i32 },
                16,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                u32,
                BytecodeOperandsBaseSkipUntilOneOfMasked,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::chars1 as i32 },
                20,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                u32,
                BytecodeOperandsBaseSkipUntilOneOfMasked,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::mask1 as i32 },
                24,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                u32,
                BytecodeOperandsBaseSkipUntilOneOfMasked,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::chars2 as i32 },
                28,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                u32,
                BytecodeOperandsBaseSkipUntilOneOfMasked,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::mask2 as i32 },
                32,
            >((*this).this_),
            CodeGenerator::get_argument_value_2::<
                BytecodeOperandsBaseSkipUntilOneOfMasked,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::on_match1 as i32 },
                36,
            >((*this).this_),
            CodeGenerator::get_argument_value_2::<
                BytecodeOperandsBaseSkipUntilOneOfMasked,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::on_match2 as i32 },
                40,
            >((*this).this_),
            CodeGenerator::get_argument_value_2::<
                BytecodeOperandsBaseSkipUntilOneOfMasked,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::on_failure as i32 },
                44,
            >((*this).this_),
        )
    }
}

pub trait Call<T, U, V, inner_auto0, inner_auto1>: Sized {
    unsafe fn call(ret: *mut T, this: *const Self, inner: U, inner_2: V);
}

pub trait Call_2<T, U, V, W, ops_auto0, ops_auto1, ops_auto3>: Sized {
    unsafe fn call(this: *const Self, ops: T, ops_2: U, ops_3: U, ops_4: V) -> W;
}

pub trait Call_4<T, U, V, ops_auto0>: Sized {
    unsafe fn call(
        this: *const Self,
        ops: ops_auto0,
        ops_2: ops_auto0,
        ops_3: ops_auto0,
        ops_4: ops_auto0,
        ops_5: ops_auto0,
        ops_6: ops_auto0,
    ) -> tuple_9<i16, i16, U, i32, V, V, TupleImpl1_2<i16, i16, U, i32, V, V>>;
}

pub trait Call_3<
    T,
    U,
    V,
    ops_auto0,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
    const N2_5: i32,
>: Sized
{
    unsafe fn call(
        this: *const Self,
        ops: ops_auto0,
        ops_2: ops_auto0,
        ops_3: ops_auto0,
        ops_4: ops_auto0,
        ops_5: ops_auto0,
        ops_6: ops_auto0,
        ops_7: ops_auto0,
    ) -> tuple_10<i16, i16, u16, U, i32, V, V, TupleImpl0<i16, i16, u16, U, i32, V, V>>;
}

pub trait Call_5<T>: Sized {
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    ) -> tuple_7<i16, i16, u32, u32, i32, u32, u32, u32, u32, T, T, T, TupleImplUsize<i16, u32, u32, i32, u32, T, T, T>>;
}

impl<
    T: Copy,
    U: Copy,
    Operands: Copy,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
>
    explore::Call<
        integral_constant<T>,
        integral_constant<T>,
        tuple_2<U, *mut Label>,
        integral_constant<T>,
        integral_constant<T>,
        N,
        M,
        K,
        L,
        N2,
        N2_2,
    > for GetArgumentValuesAsTupleClosure<Operands>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
    ) -> tuple_2<U, *mut Label> {
        GetArgumentValuesAsTupleClosure::<Operands>::call::<T, U, N, M, K, L, N2, N2_2>(this, ops, ops_2)
    }
}

impl<T: Copy, U: Copy, Operands: Copy, const N: u8, const M: u8, const K: i32>
    container_utils::Call<integral_constant<T>, tuple<U>, integral_constant<T>, N, M, K>
    for GetArgumentValuesAsTupleClosure<Operands>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, ops: integral_constant<T>) -> tuple<U> {
        GetArgumentValuesAsTupleClosure::<Operands>::call_2::<T, U, N, M, K>(this, ops)
    }
}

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
    assembler::Call<
        integral_constant<T>,
        integral_constant<T>,
        integral_constant<T>,
        tuple_3<U, V, *mut Label>,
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
    > for GetArgumentValuesAsTupleClosure<Operands>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
    ) -> tuple_3<U, V, *mut Label> {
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

impl
    Call<
        TupleU8ZoneVector,
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
    > for GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckBitInTable>
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut TupleU8ZoneVector,
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
    ) {
        GetArgumentValuesAsTupleClosure::<BytecodeOperandsCheckBitInTable>::call_bytecode_operands(
            ret, this, ops, ops_2,
        )
    }
}

impl
    Call_2<
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        TupleU16U16Label,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    > for GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckNotCharacterAfterMinusAnd>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_4: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    ) -> TupleU16U16Label {
        GetArgumentValuesAsTupleClosure::<BytecodeOperandsCheckNotCharacterAfterMinusAnd>::call_bytecode_operand_names_operand_2(this, ops, ops_2, ops_3, ops_4)
    }
}

impl
    Call_4<
        BytecodeOperandNamesOperandSkipUntilChar,
        u16,
        *mut Label,
        integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
    > for GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilChar>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
    ) -> TupleI16I32U16_2 {
        GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilChar>::call_skip_until_char(
            this, ops, ops_2, ops_3, ops_4, ops_5, ops_6,
        )
    }
}

impl<
    T: Copy,
    U: Copy,
    Operands: Copy,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
    const N2_5: i32,
> Call_3<T, U, *mut Label, integral_constant<T>, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5>
    for GetArgumentValuesAsTupleClosure<Operands>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
        ops_4: integral_constant<T>,
        ops_5: integral_constant<T>,
        ops_6: integral_constant<T>,
        ops_7: integral_constant<T>,
    ) -> tuple_10<
        i16,
        i16,
        u16,
        U,
        i32,
        *mut Label,
        *mut Label,
        TupleImpl0<i16, i16, u16, U, i32, *mut Label, *mut Label>,
    > {
        GetArgumentValuesAsTupleClosure::<Operands>::call_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<T, U, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5>(this, ops, ops_2, ops_3, ops_4, ops_5, ops_6, ops_7)
    }
}

impl Call_5<*mut Label> for GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    ) -> TupleI16U32Label {
        GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilOneOfMasked>::call_bytecode_operand_names_operand_bytecode_operands(this, ops, ops_2, ops_3, ops_4, ops_5, ops_6, ops_7, ops_8, ops_9, ops_10, ops_11, ops_12)
    }
}

pub trait Visit<const BC: u8>: Sized {
    unsafe fn visit(this: *mut CodeGenerator);
}

impl CodeGenerator {
    pub unsafe fn visit(this: *mut Self) {
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).push_current_position)((*this).masm);
    }
}

impl Visit<{ Bytecode::PushCurrentPosition as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_push_backtrack(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_5::<
            BytecodeOperandNamesOperandPushBacktrack,
            BytecodeOperandsPushBacktrack,
            { Bytecode::PushBacktrack as u8 },
            { BytecodeOperandNamesOperandPushBacktrack::label as i32 },
        >(this);
        let label = argument_tuple.parts().0;
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).push_backtrack)((*this).masm, label);
    }
}

impl Visit<{ Bytecode::PushBacktrack as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_push_backtrack(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_write_current_position_to_register(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            u16,
            i16,
            BytecodeOperandNamesOperandWriteCurrentPositionToRegister,
            BytecodeOperandsWriteCurrentPositionToRegister,
            { Bytecode::WriteCurrentPositionToRegister as u8 },
            0,
            { BytecodeOperandNamesOperandWriteCurrentPositionToRegister::register_index as i32 },
            { BytecodeOperandNamesOperandWriteCurrentPositionToRegister::cp_offset as i32 },
            0,
            0,
        >(this);
        let (register_index, cp_offset) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).write_current_position_to_register)(
            (*this).masm,
            register_index as i32,
            cp_offset as i32,
        );
    }
}

impl Visit<{ Bytecode::WriteCurrentPositionToRegister as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_write_current_position_to_register(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_read_current_position_from_register(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            u16,
            BytecodeOperandNamesOperandReadCurrentPositionFromRegister,
            BytecodeOperandsReadCurrentPositionFromRegister,
            { Bytecode::ReadCurrentPositionFromRegister as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandReadCurrentPositionFromRegister::register_index as i32 },
        >(this);
        let register_index = argument_tuple.parts().0;
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).read_current_position_from_register)(
            (*this).masm,
            register_index as i32,
        );
    }
}

impl Visit<{ Bytecode::ReadCurrentPositionFromRegister as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_read_current_position_from_register(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_write_stack_pointer_to_register(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            u16,
            BytecodeOperandNamesOperandWriteStackPointerToRegister,
            BytecodeOperandsWriteStackPointerToRegister,
            { Bytecode::WriteStackPointerToRegister as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandWriteStackPointerToRegister::register_index as i32 },
        >(this);
        let register_index = argument_tuple.parts().0;
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).write_stack_pointer_to_register)(
            (*this).masm,
            register_index as i32,
        );
    }
}

impl Visit<{ Bytecode::WriteStackPointerToRegister as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_write_stack_pointer_to_register(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_read_stack_pointer_from_register(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            u16,
            BytecodeOperandNamesOperandReadStackPointerFromRegister,
            BytecodeOperandsReadStackPointerFromRegister,
            { Bytecode::ReadStackPointerFromRegister as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandReadStackPointerFromRegister::register_index as i32 },
        >(this);
        let register_index = argument_tuple.parts().0;
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).read_stack_pointer_from_register)(
            (*this).masm,
            register_index as i32,
        );
    }
}

impl Visit<{ Bytecode::ReadStackPointerFromRegister as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_read_stack_pointer_from_register(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_set_register(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            u16,
            i32,
            BytecodeOperandNamesOperandSetRegister,
            BytecodeOperandsSetRegister,
            0,
            0,
            0,
            0,
            0,
            0,
        >(this);
        let (register_index, value) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).set_register)(
            (*this).masm,
            register_index as i32,
            value,
        );
    }
}

impl Visit<{ Bytecode::SetRegister as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_set_register(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_clear_registers(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            u16,
            u16,
            BytecodeOperandNamesOperandClearRegisters,
            BytecodeOperandsClearRegisters,
            0,
            0,
            0,
            0,
            0,
            0,
        >(this);
        let (from_register, to_register) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).clear_registers)(
            (*this).masm,
            from_register as i32,
            to_register as i32,
        );
    }
}

impl Visit<{ Bytecode::ClearRegisters as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_clear_registers(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_advance_register(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            u16,
            i16,
            BytecodeOperandNamesOperandAdvanceRegister,
            BytecodeOperandsAdvanceRegister,
            { Bytecode::AdvanceRegister as u8 },
            0,
            { BytecodeOperandNamesOperandAdvanceRegister::register_index as i32 },
            { BytecodeOperandNamesOperandAdvanceRegister::by as i32 },
            0,
            0,
        >(this);
        let (register_index, by) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).advance_register)(
            (*this).masm,
            register_index as i32,
            by as i32,
        );
    }
}

impl Visit<{ Bytecode::AdvanceRegister as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_advance_register(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_pop_current_position(this: *mut Self) {
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).pop_current_position)((*this).masm);
    }
}

impl Visit<{ Bytecode::PopCurrentPosition as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_pop_current_position(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_push_register(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            u16,
            StackCheckFlag,
            BytecodeOperandNamesOperandPushRegister,
            BytecodeOperandsPushRegister,
            0,
            0,
            0,
            0,
            0,
            0,
        >(this);
        let (register_index, stack_check) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).push_register)(
            (*this).masm,
            register_index as i32,
            stack_check as u8,
        );
    }
}

impl Visit<{ Bytecode::PushRegister as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_push_register(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_pop_register(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            u16,
            BytecodeOperandNamesOperandPopRegister,
            BytecodeOperandsPopRegister,
            { Bytecode::PopRegister as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandPopRegister::register_index as i32 },
        >(this);
        let register_index = argument_tuple.parts().0;
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).pop_register)(
            (*this).masm,
            register_index as i32,
        );
    }
}

impl Visit<{ Bytecode::PopRegister as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_pop_register(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_fail(this: *mut Self) {
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).fail)((*this).masm);
    }
}

impl Visit<{ Bytecode::Fail as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_fail(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_succeed(this: *mut Self) {
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).succeed)((*this).masm);
    }
}

impl Visit<{ Bytecode::Succeed as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_succeed(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_advance_current_position(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            i16,
            BytecodeOperandNamesOperandAdvanceCurrentPosition,
            BytecodeOperandsAdvanceCurrentPosition,
            { Bytecode::AdvanceCurrentPosition as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandNamesOperandAdvanceCurrentPosition::by as i32 },
        >(this);
        let by = argument_tuple.parts().0;
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(
            (*this).masm,
            by as i32,
        );
    }
}

impl Visit<{ Bytecode::AdvanceCurrentPosition as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_advance_current_position(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_go_to(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_5::<
            BytecodeOperandNamesOperandGoTo,
            BytecodeOperandsGoTo,
            { Bytecode::GoTo as u8 },
            { BytecodeOperandNamesOperandGoTo::label as i32 },
        >(this);
        let label = argument_tuple.parts().0;
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).go_to)((*this).masm, label);
    }
}

impl Visit<{ Bytecode::GoTo as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_go_to(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_load_current_character(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            i16,
            i32,
            BytecodeOperandNamesOperandLoadCurrentCharacter,
            BytecodeOperandsLoadCurrentCharacter,
            { Bytecode::LoadCurrentCharacter as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::BoundsCheckOffset as u8 },
            { BytecodeOperandNamesOperandLoadCurrentCharacter::cp_offset as i32 },
            2,
            { BytecodeOperandNamesOperandLoadCurrentCharacter::bounds_check_offset as i32 },
            4,
            { BytecodeOperandNamesOperandLoadCurrentCharacter::on_failure as i32 },
            8,
        >(this);
        let (cp_offset, bounds_check_offset, on_failure) = argument_tuple.parts();
        RegExpMacroAssembler::load_current_character(
            (*this).masm,
            cp_offset as i32,
            on_failure,
            true,
            1,
            bounds_check_offset,
        );
    }
}

impl Visit<{ Bytecode::LoadCurrentCharacter as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_load_current_character(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_position(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            i16,
            *mut Label,
            BytecodeOperandNamesOperandCheckPosition,
            BytecodeOperandsCheckPosition,
            { Bytecode::CheckPosition as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandNamesOperandCheckPosition::cp_offset as i32 },
            2,
            { BytecodeOperandNamesOperandCheckPosition::on_failure as i32 },
            4,
        >(this);
        let (cp_offset, on_failure) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_position)(
            (*this).masm,
            cp_offset as i32,
            on_failure,
        );
    }
}

impl Visit<{ Bytecode::CheckPosition as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_position(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_special_class_ranges(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            StandardCharacterSet,
            *mut Label,
            BytecodeOperandNamesOperandCheckSpecialClassRanges,
            BytecodeOperandsCheckSpecialClassRanges,
            { Bytecode::CheckSpecialClassRanges as u8 },
            { BytecodeOperandType::StandardCharacterSet as u8 },
            { BytecodeOperandNamesOperandCheckSpecialClassRanges::character_set as i32 },
            1,
            { BytecodeOperandNamesOperandCheckSpecialClassRanges::on_no_match as i32 },
            4,
        >(this);
        let (character_set, on_no_match) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_special_class_ranges)(
            (*this).masm,
            character_set,
            on_no_match,
        );
    }
}

impl Visit<{ Bytecode::CheckSpecialClassRanges as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_special_class_ranges(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_character(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            u16,
            *mut Label,
            BytecodeOperandNamesOperandCheckCharacter,
            BytecodeOperandsCheckCharacter,
            { Bytecode::CheckCharacter as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandNamesOperandCheckCharacter::character as i32 },
            2,
            { BytecodeOperandNamesOperandCheckCharacter::on_equal as i32 },
            4,
        >(this);
        let (character, on_equal) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_character)(
            (*this).masm,
            character as u32,
            on_equal,
        );
    }
}

impl Visit<{ Bytecode::CheckCharacter as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_character(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_not_character(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            u16,
            *mut Label,
            BytecodeOperandNamesOperandCheckNotCharacter,
            BytecodeOperandsCheckNotCharacter,
            { Bytecode::CheckNotCharacter as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandNamesOperandCheckNotCharacter::character as i32 },
            2,
            { BytecodeOperandNamesOperandCheckNotCharacter::on_not_equal as i32 },
            4,
        >(this);
        let (character, on_not_equal) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_not_character)(
            (*this).masm,
            character as u32,
            on_not_equal,
        );
    }
}

impl Visit<{ Bytecode::CheckNotCharacter as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_not_character(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_character_after_and(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            u16,
            u32,
            BytecodeOperandNamesOperandCheckCharacterAfterAnd,
            BytecodeOperandsCheckCharacterAfterAnd,
            { Bytecode::CheckCharacterAfterAnd as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandNamesOperandCheckCharacterAfterAnd::character as i32 },
            2,
            { BytecodeOperandNamesOperandCheckCharacterAfterAnd::mask as i32 },
            4,
            { BytecodeOperandNamesOperandCheckCharacterAfterAnd::on_equal as i32 },
            8,
        >(this);
        let (character, mask, on_equal) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_character_after_and)(
            (*this).masm,
            character as u32,
            mask,
            on_equal,
        );
    }
}

impl Visit<{ Bytecode::CheckCharacterAfterAnd as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_character_after_and(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_not_character_after_and(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            u16,
            u32,
            BytecodeOperandNamesOperandCheckNotCharacterAfterAnd,
            BytecodeOperandsCheckNotCharacterAfterAnd,
            { Bytecode::CheckNotCharacterAfterAnd as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::character as i32 },
            2,
            { BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::mask as i32 },
            4,
            { BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::on_not_equal as i32 },
            8,
        >(this);
        let (character, mask, on_not_equal) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_not_character_after_and)(
            (*this).masm,
            character as u32,
            mask,
            on_not_equal,
        );
    }
}

impl Visit<{ Bytecode::CheckNotCharacterAfterAnd as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_not_character_after_and(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_not_character_after_minus_and(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_6(this);
        let (character, minus, mask, on_not_equal) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_not_character_after_minus_and)(
            (*this).masm,
            character,
            minus,
            mask,
            on_not_equal,
        );
    }
}

impl Visit<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_not_character_after_minus_and(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_character_in_range(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            u16,
            u16,
            BytecodeOperandNamesOperandCheckCharacterInRange,
            BytecodeOperandsCheckCharacterInRange,
            { Bytecode::CheckCharacterInRange as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandNamesOperandCheckCharacterInRange::from as i32 },
            2,
            { BytecodeOperandNamesOperandCheckCharacterInRange::to as i32 },
            4,
            { BytecodeOperandNamesOperandCheckCharacterInRange::on_in_range as i32 },
            8,
        >(this);
        let (from, to, on_in_range) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_character_in_range)(
            (*this).masm,
            from,
            to,
            on_in_range,
        );
    }
}

impl Visit<{ Bytecode::CheckCharacterInRange as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_character_in_range(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_character_not_in_range(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            u16,
            u16,
            BytecodeOperandNamesOperandCheckCharacterNotInRange,
            BytecodeOperandsCheckCharacterNotInRange,
            { Bytecode::CheckCharacterNotInRange as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandNamesOperandCheckCharacterNotInRange::from as i32 },
            2,
            { BytecodeOperandNamesOperandCheckCharacterNotInRange::to as i32 },
            4,
            { BytecodeOperandNamesOperandCheckCharacterNotInRange::on_not_in_range as i32 },
            8,
        >(this);
        let (from, to, on_not_in_range) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_character_not_in_range)(
            (*this).masm,
            from,
            to,
            on_not_in_range,
        );
    }
}

impl Visit<{ Bytecode::CheckCharacterNotInRange as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_character_not_in_range(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_character_lt(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            u16,
            *mut Label,
            BytecodeOperandNamesOperandCheckCharacterLT,
            BytecodeOperandsCheckCharacterLT,
            { Bytecode::CheckCharacterLT as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandNamesOperandCheckCharacterLT::limit as i32 },
            2,
            { BytecodeOperandNamesOperandCheckCharacterLT::on_less as i32 },
            4,
        >(this);
        let (limit, on_less) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_character_lt)(
            (*this).masm,
            limit,
            on_less,
        );
    }
}

impl Visit<{ Bytecode::CheckCharacterLT as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_character_lt(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_character_gt(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            u16,
            *mut Label,
            BytecodeOperandNamesOperandCheckCharacterGT,
            BytecodeOperandsCheckCharacterGT,
            { Bytecode::CheckCharacterGT as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandNamesOperandCheckCharacterGT::limit as i32 },
            2,
            { BytecodeOperandNamesOperandCheckCharacterGT::on_greater as i32 },
            4,
        >(this);
        let (limit, on_greater) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_character_gt)(
            (*this).masm,
            limit,
            on_greater,
        );
    }
}

impl Visit<{ Bytecode::CheckCharacterGT as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_character_gt(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_if_register_lt(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            u16,
            i32,
            BytecodeOperandNamesOperandIfRegisterLT,
            BytecodeOperandsIfRegisterLT,
            { Bytecode::IfRegisterLT as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::Int32 as u8 },
            { BytecodeOperandNamesOperandIfRegisterLT::register_index as i32 },
            2,
            { BytecodeOperandNamesOperandIfRegisterLT::comparand as i32 },
            4,
            { BytecodeOperandNamesOperandIfRegisterLT::on_less_than as i32 },
            8,
        >(this);
        let (register_index, comparand, on_less_than) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).if_register_lt)(
            (*this).masm,
            register_index as i32,
            comparand,
            on_less_than,
        );
    }
}

impl Visit<{ Bytecode::IfRegisterLT as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_if_register_lt(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_if_register_ge(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            u16,
            i32,
            BytecodeOperandNamesOperandIfRegisterGE,
            BytecodeOperandsIfRegisterGE,
            { Bytecode::IfRegisterGE as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::Int32 as u8 },
            { BytecodeOperandNamesOperandIfRegisterGE::register_index as i32 },
            2,
            { BytecodeOperandNamesOperandIfRegisterGE::comparand as i32 },
            4,
            { BytecodeOperandNamesOperandIfRegisterGE::on_greater_or_equal as i32 },
            8,
        >(this);
        let (register_index, comparand, on_greater_or_equal) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).if_register_ge)(
            (*this).masm,
            register_index as i32,
            comparand,
            on_greater_or_equal,
        );
    }
}

impl Visit<{ Bytecode::IfRegisterGE as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_if_register_ge(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_if_register_eq_pos(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            u16,
            *mut Label,
            BytecodeOperandNamesOperandIfRegisterEqPos,
            BytecodeOperandsIfRegisterEqPos,
            { Bytecode::IfRegisterEqPos as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandIfRegisterEqPos::register_index as i32 },
            2,
            { BytecodeOperandNamesOperandIfRegisterEqPos::on_eq as i32 },
            4,
        >(this);
        let (register_index, on_eq) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).if_register_eq_pos)(
            (*this).masm,
            register_index as i32,
            on_eq,
        );
    }
}

impl Visit<{ Bytecode::IfRegisterEqPos as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_if_register_eq_pos(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_at_start(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            i16,
            *mut Label,
            BytecodeOperandNamesOperandCheckAtStart,
            BytecodeOperandsCheckAtStart,
            { Bytecode::CheckAtStart as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandNamesOperandCheckAtStart::cp_offset as i32 },
            2,
            { BytecodeOperandNamesOperandCheckAtStart::on_at_start as i32 },
            4,
        >(this);
        let (cp_offset, on_at_start) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_at_start)(
            (*this).masm,
            cp_offset as i32,
            on_at_start,
        );
    }
}

impl Visit<{ Bytecode::CheckAtStart as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_at_start(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_not_at_start(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            i16,
            *mut Label,
            BytecodeOperandNamesOperandCheckNotAtStart,
            BytecodeOperandsCheckNotAtStart,
            { Bytecode::CheckNotAtStart as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandNamesOperandCheckNotAtStart::cp_offset as i32 },
            2,
            { BytecodeOperandNamesOperandCheckNotAtStart::on_not_at_start as i32 },
            4,
        >(this);
        let (cp_offset, on_not_at_start) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_not_at_start)(
            (*this).masm,
            cp_offset as i32,
            on_not_at_start,
        );
    }
}

impl Visit<{ Bytecode::CheckNotAtStart as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_not_at_start(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_fixed_length_loop(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_5::<
            BytecodeOperandNamesOperandCheckFixedLengthLoop,
            BytecodeOperandsCheckFixedLengthLoop,
            { Bytecode::CheckFixedLengthLoop as u8 },
            { BytecodeOperandNamesOperandCheckFixedLengthLoop::on_tos_equals_current_position as i32 },
        >(this);
        let on_tos_equals_current_position = argument_tuple.parts().0;
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_fixed_length_loop)(
            (*this).masm,
            on_tos_equals_current_position,
        );
    }
}

impl Visit<{ Bytecode::CheckFixedLengthLoop as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_fixed_length_loop(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_set_current_position_from_end(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            i16,
            BytecodeOperandNamesOperandSetCurrentPositionFromEnd,
            BytecodeOperandsSetCurrentPositionFromEnd,
            { Bytecode::SetCurrentPositionFromEnd as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandNamesOperandSetCurrentPositionFromEnd::by as i32 },
        >(this);
        let by = argument_tuple.parts().0;
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).set_current_position_from_end)(
            (*this).masm,
            by as i32,
        );
    }
}

impl Visit<{ Bytecode::SetCurrentPositionFromEnd as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_set_current_position_from_end(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_backtrack(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            i16,
            BytecodeOperandNamesOperandBacktrack,
            BytecodeOperandsBacktrack,
            { Bytecode::Backtrack as u8 },
            { BytecodeOperandType::Int16 as u8 },
            { BytecodeOperandNamesOperandBacktrack::return_code as i32 },
        >(this);
        argument_tuple.parts();
        // Intentionally ignored. Only used in the interpreter.
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).backtrack)((*this).masm);
    }
}

impl Visit<{ Bytecode::Backtrack as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_backtrack(this) }
}

/// Convert the 16-byte (128 bit) |table_data| to a 128-byte ByteArray. Every bit
/// in |table_data| is translated to its own byte (set to 0 or 1) in the
/// ByteArray. Optionally also populates a nibble_table used for SIMD variants
/// (see BoyerMooreLookahead::get_skip_table).
pub unsafe fn create_bit_table_byte_array(
    isolate: *mut Isolate,
    table_data: *mut ZoneVector<u8>,
    nibble_table: Handle<ByteArray>,
) -> Handle<ByteArray> {
    let table = FactoryBase::<Factory>::new_byte_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        RegExpMacroAssembler::TABLE_SIZE as u32,
        AllocationType::Young,
        AllocationAlignment::TaggedAligned,
    );
    let fill_nibble_table = !nibble_table.base.is_null();
    if fill_nibble_table {
        let nibble_table_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            nibble_table.arrow().arrow() as *const FixedArrayBase,
        ));
        rt::memset(
            <PrimitiveArrayBase<ByteArray, u8>>::begin(
                nibble_table.arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
            ) as *mut rt::c_void,
            0i32,
            nibble_table_len as usize,
        );
    }
    for i in 0..RegExpMacroAssembler::TABLE_SIZE / BITS_PER_BYTE {
        let byte = *ZoneVector::<u8>::index_const(table_data, i as usize);
        for j in 0..BITS_PER_BYTE {
            let bit_set = (byte as i32 & (1 << j)) != 0;
            // bit_index is the ASCII char code that we want to check against.
            let bit_index = i * BITS_PER_BYTE + j;
            <PrimitiveArrayBase<ByteArray, u8>>::set(
                table.arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
                bit_index,
                bit_set as u8,
            );
            if fill_nibble_table && bit_set {
                let lo_nibble = bit_index & 0x0f;
                let hi_nibble = (bit_index >> 4) & 7;
                let mut row = <PrimitiveArrayBase<ByteArray, u8>>::get(
                    nibble_table.arrow().arrow() as *const PrimitiveArrayBase<ByteArray, u8>,
                    lo_nibble,
                ) as i32;
                row |= 1 << hi_nibble;
                <PrimitiveArrayBase<ByteArray, u8>>::set(
                    nibble_table.arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
                    lo_nibble,
                    row as u8,
                );
            }
        }
    }
    table
}

impl CodeGenerator {
    pub unsafe fn visit_check_bit_in_table(this: *mut Self) {
        let mut argument_tuple = rt::room!(TupleU8ZoneVector);
        Self::get_argument_values_as_tuple_4(&raw mut argument_tuple, this);
        rt::local!(parts = TupleU8ZoneVector::construct_copy_tuple_2(&raw const argument_tuple));
        let on_bit_set = &raw mut (*parts).__base.base___tuple_leaf.__value;
        let table_data = &raw mut (*parts).__base.base___tuple_leaf_.__value;
        let table: Handle<ByteArray> = {
            rt::local!(t, ZoneVector<u8>);
            create_bit_table_byte_array(
                (*this).isolate,
                {
                    ZoneVector::<u8>::construct_copy(t, table_data);
                    t
                },
                Handle::<ByteArray>::null(),
            )
        };
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_bit_in_table)(
            (*this).masm,
            rt::same_bytes(table),
            *on_bit_set,
        );
    }
}

impl Visit<{ Bytecode::CheckBitInTable as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_bit_in_table(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_load_current_character_unchecked(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            i16,
            BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked,
            BytecodeOperandsLoadCurrentCharacterUnchecked,
            { Bytecode::LoadCurrentCharacterUnchecked as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked::cp_offset as i32 },
        >(this);
        let cp_offset = argument_tuple.parts().0;
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).load_current_character_impl)(
            (*this).masm,
            cp_offset as i32,
            std::ptr::null_mut::<Label>(),
            false,
            VISIT_CHARS,
            VISIT_CHARS,
        );
    }
}

impl Visit<{ Bytecode::LoadCurrentCharacterUnchecked as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_load_current_character_unchecked(this) }
}

pub const VISIT_CHARS: i32 = 1;

impl CodeGenerator {
    pub unsafe fn visit_load2_current_chars(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            i16,
            i32,
            BytecodeOperandNamesOperandLoad2CurrentChars,
            BytecodeOperandsLoad2CurrentChars,
            { Bytecode::Load2CurrentChars as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::BoundsCheckOffset as u8 },
            { BytecodeOperandNamesOperandLoad2CurrentChars::cp_offset as i32 },
            2,
            { BytecodeOperandNamesOperandLoad2CurrentChars::bounds_check_offset as i32 },
            4,
            { BytecodeOperandNamesOperandLoad2CurrentChars::on_failure as i32 },
            8,
        >(this);
        let (cp_offset, bounds_check_offset, on_failure) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).load_current_character_impl)(
            (*this).masm,
            cp_offset as i32,
            on_failure,
            true,
            CODE_GENERATOR_VISIT_CHARS,
            bounds_check_offset,
        );
    }
}

impl Visit<{ Bytecode::Load2CurrentChars as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_load2_current_chars(this) }
}

pub const CODE_GENERATOR_VISIT_CHARS: i32 = 2;

impl CodeGenerator {
    pub unsafe fn visit_load2_current_chars_unchecked(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            i16,
            BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked,
            BytecodeOperandsLoad2CurrentCharsUnchecked,
            { Bytecode::Load2CurrentCharsUnchecked as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked::cp_offset as i32 },
        >(this);
        let cp_offset = argument_tuple.parts().0;
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).load_current_character_impl)(
            (*this).masm,
            cp_offset as i32,
            std::ptr::null_mut::<Label>(),
            false,
            CODE_GENERATOR_VISIT_CHARS_2,
            CODE_GENERATOR_VISIT_CHARS_2,
        );
    }
}

impl Visit<{ Bytecode::Load2CurrentCharsUnchecked as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_load2_current_chars_unchecked(this) }
}

pub const CODE_GENERATOR_VISIT_CHARS_2: i32 = 2;

impl CodeGenerator {
    pub unsafe fn visit_load4_current_chars(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            i16,
            i32,
            BytecodeOperandNamesOperandLoad4CurrentChars,
            BytecodeOperandsLoad4CurrentChars,
            { Bytecode::Load4CurrentChars as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::BoundsCheckOffset as u8 },
            { BytecodeOperandNamesOperandLoad4CurrentChars::cp_offset as i32 },
            2,
            { BytecodeOperandNamesOperandLoad4CurrentChars::bounds_check_offset as i32 },
            4,
            { BytecodeOperandNamesOperandLoad4CurrentChars::on_failure as i32 },
            8,
        >(this);
        let (cp_offset, bounds_check_offset, on_failure) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).load_current_character_impl)(
            (*this).masm,
            cp_offset as i32,
            on_failure,
            true,
            CODE_GENERATOR_VISIT_CHARS_3,
            bounds_check_offset,
        );
    }
}

impl Visit<{ Bytecode::Load4CurrentChars as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_load4_current_chars(this) }
}

pub const CODE_GENERATOR_VISIT_CHARS_3: i32 = 4;

impl CodeGenerator {
    pub unsafe fn visit_load4_current_chars_unchecked(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            i16,
            BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked,
            BytecodeOperandsLoad4CurrentCharsUnchecked,
            { Bytecode::Load4CurrentCharsUnchecked as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked::cp_offset as i32 },
        >(this);
        let cp_offset = argument_tuple.parts().0;
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).load_current_character_impl)(
            (*this).masm,
            cp_offset as i32,
            std::ptr::null_mut::<Label>(),
            false,
            CODE_GENERATOR_VISIT_CHARS_4,
            CODE_GENERATOR_VISIT_CHARS_4,
        );
    }
}

impl Visit<{ Bytecode::Load4CurrentCharsUnchecked as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_load4_current_chars_unchecked(this) }
}

pub const CODE_GENERATOR_VISIT_CHARS_4: i32 = 4;

impl CodeGenerator {
    pub unsafe fn visit_check4_chars(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            u32,
            *mut Label,
            BytecodeOperandNamesOperandCheck4Chars,
            BytecodeOperandsCheck4Chars,
            { Bytecode::Check4Chars as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandNamesOperandCheck4Chars::characters as i32 },
            4,
            { BytecodeOperandNamesOperandCheck4Chars::on_equal as i32 },
            8,
        >(this);
        let (characters, on_equal) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_character)(
            (*this).masm,
            characters,
            on_equal,
        );
    }
}

impl Visit<{ Bytecode::Check4Chars as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check4_chars(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_not4_chars(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            u32,
            *mut Label,
            BytecodeOperandNamesOperandCheckNot4Chars,
            BytecodeOperandsCheckNot4Chars,
            { Bytecode::CheckNot4Chars as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandNamesOperandCheckNot4Chars::characters as i32 },
            4,
            { BytecodeOperandNamesOperandCheckNot4Chars::on_not_equal as i32 },
            8,
        >(this);
        let (characters, on_not_equal) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_not_character)(
            (*this).masm,
            characters,
            on_not_equal,
        );
    }
}

impl Visit<{ Bytecode::CheckNot4Chars as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_not4_chars(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_and_check4_chars(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            u32,
            u32,
            BytecodeOperandNamesOperandAndCheck4Chars,
            BytecodeOperandsAndCheck4Chars,
            { Bytecode::AndCheck4Chars as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandNamesOperandAndCheck4Chars::characters as i32 },
            4,
            { BytecodeOperandNamesOperandAndCheck4Chars::mask as i32 },
            8,
            { BytecodeOperandNamesOperandAndCheck4Chars::on_equal as i32 },
            12,
        >(this);
        let (characters, mask, on_equal) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_character_after_and)(
            (*this).masm,
            characters,
            mask,
            on_equal,
        );
    }
}

impl Visit<{ Bytecode::AndCheck4Chars as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_and_check4_chars(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_and_check_not4_chars(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            u32,
            u32,
            BytecodeOperandNamesOperandAndCheckNot4Chars,
            BytecodeOperandsAndCheckNot4Chars,
            { Bytecode::AndCheckNot4Chars as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandNamesOperandAndCheckNot4Chars::characters as i32 },
            4,
            { BytecodeOperandNamesOperandAndCheckNot4Chars::mask as i32 },
            8,
            { BytecodeOperandNamesOperandAndCheckNot4Chars::on_not_equal as i32 },
            12,
        >(this);
        let (characters, mask, on_not_equal) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_not_character_after_and)(
            (*this).masm,
            characters,
            mask,
            on_not_equal,
        );
    }
}

impl Visit<{ Bytecode::AndCheckNot4Chars as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_and_check_not4_chars(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_advance_cp_and_goto(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            i16,
            *mut Label,
            BytecodeOperandNamesOperandAdvanceCpAndGoto,
            BytecodeOperandsAdvanceCpAndGoto,
            { Bytecode::AdvanceCpAndGoto as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandNamesOperandAdvanceCpAndGoto::by as i32 },
            2,
            { BytecodeOperandNamesOperandAdvanceCpAndGoto::on_goto as i32 },
            4,
        >(this);
        let (by, on_goto) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).advance_current_position)(
            (*this).masm,
            by as i32,
        );
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).go_to)((*this).masm, on_goto);
    }
}

impl Visit<{ Bytecode::AdvanceCpAndGoto as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_advance_cp_and_goto(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_not_back_ref(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            u16,
            *mut Label,
            BytecodeOperandNamesOperandCheckNotBackRef,
            BytecodeOperandsCheckNotBackRef,
            { Bytecode::CheckNotBackRef as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandCheckNotBackRef::start_reg as i32 },
            2,
            { BytecodeOperandNamesOperandCheckNotBackRef::on_not_equal as i32 },
            4,
        >(this);
        let (start_reg, on_not_equal) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_not_back_reference)(
            (*this).masm,
            start_reg as i32,
            false,
            on_not_equal,
        );
    }
}

impl Visit<{ Bytecode::CheckNotBackRef as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_not_back_ref(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_not_back_ref_no_case(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            u16,
            *mut Label,
            BytecodeOperandNamesOperandCheckNotBackRefNoCase,
            BytecodeOperandsCheckNotBackRefNoCase,
            { Bytecode::CheckNotBackRefNoCase as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandCheckNotBackRefNoCase::start_reg as i32 },
            2,
            { BytecodeOperandNamesOperandCheckNotBackRefNoCase::on_not_equal as i32 },
            4,
        >(this);
        let (start_reg, on_not_equal) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_not_back_reference_ignore_case)(
            (*this).masm,
            start_reg as i32,
            false,
            false,
            on_not_equal,
        );
    }
}

impl Visit<{ Bytecode::CheckNotBackRefNoCase as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_not_back_ref_no_case(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_not_back_ref_no_case_unicode(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            u16,
            *mut Label,
            BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode,
            BytecodeOperandsCheckNotBackRefNoCaseUnicode,
            { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode::start_reg as i32 },
            2,
            { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode::on_not_equal as i32 },
            4,
        >(this);
        let (start_reg, on_not_equal) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_not_back_reference_ignore_case)(
            (*this).masm,
            start_reg as i32,
            false,
            true,
            on_not_equal,
        );
    }
}

impl Visit<{ Bytecode::CheckNotBackRefNoCaseUnicode as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_not_back_ref_no_case_unicode(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_not_back_ref_backward(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            u16,
            *mut Label,
            BytecodeOperandNamesOperandCheckNotBackRefBackward,
            BytecodeOperandsCheckNotBackRefBackward,
            { Bytecode::CheckNotBackRefBackward as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandCheckNotBackRefBackward::start_reg as i32 },
            2,
            { BytecodeOperandNamesOperandCheckNotBackRefBackward::on_not_equal as i32 },
            4,
        >(this);
        let (start_reg, on_not_equal) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_not_back_reference)(
            (*this).masm,
            start_reg as i32,
            true,
            on_not_equal,
        );
    }
}

impl Visit<{ Bytecode::CheckNotBackRefBackward as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_not_back_ref_backward(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_not_back_ref_no_case_backward(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            u16,
            *mut Label,
            BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward,
            BytecodeOperandsCheckNotBackRefNoCaseBackward,
            { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward::start_reg as i32 },
            2,
            { BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward::on_not_equal as i32 },
            4,
        >(this);
        let (start_reg, on_not_equal) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_not_back_reference_ignore_case)(
            (*this).masm,
            start_reg as i32,
            true,
            false,
            on_not_equal,
        );
    }
}

impl Visit<{ Bytecode::CheckNotBackRefNoCaseBackward as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_not_back_ref_no_case_backward(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_check_not_back_ref_no_case_unicode_backward(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            u16,
            *mut Label,
            BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward,
            BytecodeOperandsCheckNotBackRefNoCaseUnicodeBackward,
            { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward::start_reg as i32 },
            2,
            { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward::on_not_equal as i32 },
            4,
        >(this);
        let (start_reg, on_not_equal) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).check_not_back_reference_ignore_case)(
            (*this).masm,
            start_reg as i32,
            true,
            true,
            on_not_equal,
        );
        // Bytecodes generated by peephole optimization.
    }
}

impl Visit<{ Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_check_not_back_ref_no_case_unicode_backward(this) }
}

impl CodeGenerator {
    // Bytecodes generated by peephole optimization.

    pub unsafe fn visit_skip_until_bit_in_table(this: *mut Self) {
        // Bytecodes generated by peephole optimization.

        let mut argument_tuple = rt::room!(TupleI16I32U8_2);
        Self::get_argument_values_as_tuple_7(&raw mut argument_tuple, this);
        rt::local!(parts = TupleI16I32U8_2::construct_copy(&raw const argument_tuple));
        let cp_offset = &raw mut (*parts).__base.base___tuple_leaf.__value;
        let advance_by = &raw mut (*parts).__base.base___tuple_leaf_.__value;
        let table_data = &raw mut (*parts).__base.base___tuple_leaf__.__value;
        let bounds_check_offset = &raw mut (*parts).__base.base___tuple_leaf___.__value;
        let on_match = &raw mut (*parts).__base.base___tuple_leaf____.__value;
        let on_no_match = &raw mut (*parts).__base.base___tuple_leaf_____.__value;
        // Nibble table is optionally constructed if we use SIMD.
        let mut nibble_table = Handle::<ByteArray>::new();
        if ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).skip_until_bit_in_table_use_simd)(
            (*this).masm,
            *advance_by as i32,
        ) {
            const { assert!(RegExpMacroAssembler::TABLE_SIZE == 128) };
            nibble_table = FactoryBase::<Factory>::new_byte_array(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                (RegExpMacroAssembler::TABLE_SIZE / BITS_PER_BYTE) as u32,
                AllocationType::Old,
                AllocationAlignment::TaggedAligned,
            );
        }
        let table: Handle<ByteArray> = {
            rt::local!(t, ZoneVector<u8>);
            create_bit_table_byte_array(
                (*this).isolate,
                {
                    ZoneVector::<u8>::construct_copy(t, table_data);
                    t
                },
                nibble_table,
            )
        };
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).skip_until_bit_in_table)(
            (*this).masm,
            *cp_offset as i32,
            rt::same_bytes(table),
            rt::same_bytes(nibble_table),
            *advance_by as i32,
            *bounds_check_offset,
            *on_match,
            *on_no_match,
        );
    }
}

impl Visit<{ Bytecode::SkipUntilBitInTable as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_skip_until_bit_in_table(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_skip_until_char_and(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_9::<
            u32,
            BytecodeOperandNamesOperandSkipUntilCharAnd,
            BytecodeOperandsSkipUntilCharAnd,
            { Bytecode::SkipUntilCharAnd as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandNamesOperandSkipUntilCharAnd::cp_offset as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharAnd::advance_by as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharAnd::character as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharAnd::mask as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharAnd::bounds_check_offset as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharAnd::on_match as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharAnd::on_no_match as i32 },
        >(this);
        let (cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match) =
            argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).skip_until_char_and)(
            (*this).masm,
            cp_offset as i32,
            advance_by as i32,
            character as u32,
            mask,
            bounds_check_offset,
            on_match,
            on_no_match,
        );
    }
}

impl Visit<{ Bytecode::SkipUntilCharAnd as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_skip_until_char_and(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_skip_until_char(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_8(this);
        let (cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).skip_until_char)(
            (*this).masm,
            cp_offset as i32,
            advance_by as i32,
            character as u32,
            bounds_check_offset,
            on_match,
            on_no_match,
        );
    }
}

impl Visit<{ Bytecode::SkipUntilChar as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_skip_until_char(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_skip_until_char_or_char(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_9::<
            u16,
            BytecodeOperandNamesOperandSkipUntilCharOrChar,
            BytecodeOperandsSkipUntilCharOrChar,
            { Bytecode::SkipUntilCharOrChar as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandNamesOperandSkipUntilCharOrChar::cp_offset as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharOrChar::advance_by as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharOrChar::char1 as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharOrChar::char2 as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharOrChar::bounds_check_offset as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharOrChar::on_match as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharOrChar::on_no_match as i32 },
        >(this);
        let (cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).skip_until_char_or_char)(
            (*this).masm,
            cp_offset as i32,
            advance_by as i32,
            char1 as u32,
            char2 as u32,
            bounds_check_offset,
            on_match,
            on_no_match,
        );
    }
}

impl Visit<{ Bytecode::SkipUntilCharOrChar as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_skip_until_char_or_char(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_skip_until_gt_or_not_bit_in_table(this: *mut Self) {
        let mut argument_tuple = rt::room!(TupleI16U8);
        Self::get_argument_values_as_tuple_10(&raw mut argument_tuple, this);
        rt::local!(parts = TupleI16U8::construct_copy(&raw const argument_tuple));
        let cp_offset = &raw mut (*parts).__base.base___tuple_leaf.__value;
        let advance_by = &raw mut (*parts).__base.base___tuple_leaf_.__value;
        let character = &raw mut (*parts).__base.base___tuple_leaf__.__value;
        let table_data = &raw mut (*parts).__base.base___tuple_leaf___.__value;
        let bounds_check_offset = &raw mut (*parts).__base.base___tuple_leaf____.__value;
        let on_match = &raw mut (*parts).__base.base___tuple_leaf_____.__value;
        let on_no_match = &raw mut (*parts).__base.base___tuple_leaf______.__value;
        let table: Handle<ByteArray> = {
            rt::local!(t, ZoneVector<u8>);
            create_bit_table_byte_array(
                (*this).isolate,
                {
                    ZoneVector::<u8>::construct_copy(t, table_data);
                    t
                },
                Handle::<ByteArray>::null(),
            )
        };
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).skip_until_gt_or_not_bit_in_table)(
            (*this).masm,
            *cp_offset as i32,
            *advance_by as i32,
            *character as u32,
            rt::same_bytes(table),
            *bounds_check_offset,
            *on_match,
            *on_no_match,
        );
    }
}

impl Visit<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_skip_until_gt_or_not_bit_in_table(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_skip_until_one_of_masked(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_12(this);
        let (
            cp_offset,
            advance_by,
            both_chars,
            both_mask,
            max_offset,
            chars1,
            mask1,
            chars2,
            mask2,
            on_match1,
            on_match2,
            on_failure,
        ) = argument_tuple.parts();
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).skip_until_one_of_masked)(
            (*this).masm,
            cp_offset as i32,
            advance_by as i32,
            both_chars,
            both_mask,
            max_offset,
            chars1,
            mask1,
            chars2,
            mask2,
            on_match1,
            on_match2,
            on_failure,
        );
    }
}

impl Visit<{ Bytecode::SkipUntilOneOfMasked as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_skip_until_one_of_masked(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_skip_until_one_of_masked3(this: *mut Self) {
        let mut argument_tuple = rt::room!(TupleI16I32U8);
        Self::get_argument_values_as_tuple_11(&raw mut argument_tuple, this);
        rt::local!(parts = TupleI16I32U8::construct_copy(&raw const argument_tuple));
        let bc0_cp_offset = &raw mut (*parts).__base.base___tuple_leaf.__value;
        let bc0_advance_by = &raw mut (*parts).__base.base___tuple_leaf_.__value;
        let bc0_table = &raw mut (*parts).__base.base___tuple_leaf__.__value;
        let bc1_bounds_check_offset = &raw mut (*parts).__base.base___tuple_leaf___.__value;
        let bc1_on_failure = &raw mut (*parts).__base.base___tuple_leaf____.__value;
        let bc1_cp_offset = &raw mut (*parts).__base.base___tuple_leaf_____.__value;
        let bc2_characters = &raw mut (*parts).__base.base___tuple_leaf______.__value;
        let bc2_mask = &raw mut (*parts).__base.base___tuple_leaf_______.__value;
        let bc3_by = &raw mut (*parts).__base.base___tuple_leaf________.__value;
        let bc4_bounds_check_offset = &raw mut (*parts).__base.base___tuple_leaf_________.__value;
        let bc4_cp_offset = &raw mut (*parts).__base.base___tuple_leaf__________.__value;
        let bc5_characters = &raw mut (*parts).__base.base___tuple_leaf___________.__value;
        let bc5_mask = &raw mut (*parts).__base.base___tuple_leaf____________.__value;
        let bc5_on_equal = &raw mut (*parts).__base.base___tuple_leaf_____________.__value;
        let bc6_characters = &raw mut (*parts).__base.base___tuple_leaf______________.__value;
        let bc6_mask = &raw mut (*parts).__base.base___tuple_leaf_______________.__value;
        let bc6_on_equal = &raw mut (*parts).__base.base___tuple_leaf________________.__value;
        let bc7_characters = &raw mut (*parts).__base.base___tuple_leaf_________________.__value;
        let bc7_mask = &raw mut (*parts).__base.base___tuple_leaf__________________.__value;
        let fallthrough_jump_target = &raw mut (*parts).__base.base___tuple_leaf___________________.__value;
        let mut args = SkipUntilOneOfMasked3Args {
            bc0_cp_offset: *bc0_cp_offset as i32,
            bc0_advance_by: *bc0_advance_by as i32,
            bc0_table: Handle::<ByteArray>::new(),
            bc0_nibble_table: Handle::<ByteArray>::new(),
            bc1_bounds_check_offset: *bc1_bounds_check_offset,
            bc1_on_failure: *bc1_on_failure,
            bc1_cp_offset: *bc1_cp_offset as i32,
            bc2_characters: *bc2_characters,
            bc2_mask: *bc2_mask,
            bc3_by: *bc3_by as i32,
            bc4_bounds_check_offset: *bc4_bounds_check_offset,
            bc4_cp_offset: *bc4_cp_offset as i32,
            bc5_characters: *bc5_characters,
            bc5_mask: *bc5_mask,
            bc5_on_equal: *bc5_on_equal,
            bc6_characters: *bc6_characters,
            bc6_mask: *bc6_mask,
            bc6_on_equal: *bc6_on_equal,
            bc7_characters: *bc7_characters,
            bc7_mask: *bc7_mask,
            fallthrough_jump_target: *fallthrough_jump_target,
        };
        // The nibble table is optionally constructed if we use SIMD.
        // The fallback version without SIMD for this bytecode emits
        // skip_until_bit_in_table, which might need the nibble table as well.
        let mut nibble_table = Handle::<ByteArray>::new();
        if ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).skip_until_one_of_masked3_use_simd)(
            (*this).masm,
            &raw const args,
        ) || ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).skip_until_bit_in_table_use_simd)(
            (*this).masm,
            *bc0_advance_by as i32,
        ) {
            const { assert!(RegExpMacroAssembler::TABLE_SIZE == 128) };
            nibble_table = FactoryBase::<Factory>::new_byte_array(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                (RegExpMacroAssembler::TABLE_SIZE / BITS_PER_BYTE) as u32,
                AllocationType::Old,
                AllocationAlignment::TaggedAligned,
            );
        }
        let table: Handle<ByteArray> = {
            rt::local!(t, ZoneVector<u8>);
            create_bit_table_byte_array(
                (*this).isolate,
                {
                    ZoneVector::<u8>::construct_copy(t, bc0_table);
                    t
                },
                nibble_table,
            )
        };
        args.bc0_table = table;
        args.bc0_nibble_table = nibble_table;
        ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).skip_until_one_of_masked3)(
            (*this).masm,
            &raw const args,
        );
    }
}

impl Visit<{ Bytecode::SkipUntilOneOfMasked3 as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_skip_until_one_of_masked3(this) }
}

impl CodeGenerator {
    pub unsafe fn visit_break(this: *mut Self) {
        // TODO(437003349): Remove fallback. All bytecodes need to be implemented
        // from now on.
        if FlagValues::TRACE_REGEXP_ASSEMBLER.to_bool() {
            basic_ostream::shl(
                print_str(
                    print_str(cout.p(), c"RegExp Code Generator: Unsupported Bytecode ".as_ptr()),
                    Bytecodes::name(Bytecode::Break),
                ),
                Some(endl),
            );
        }
        (*this).has_unsupported_bytecode = true;
        unreachable!()
    }
}

impl Visit<{ Bytecode::Break as u8 }> for CodeGenerator {
    #[inline(always)]
    unsafe fn visit(this: *mut Self) { CodeGenerator::visit_break(this) }
}

impl CodeGenerator {
    /// Visit all bytecodes before any code is emmited.
    /// Allocates labels for all jump targets to support forward jumps.
    pub unsafe fn pre_visit_bytecodes(this: *mut Self) {
        let mut no_gc = PerThreadAssertScopeEmpty::<false>::new();
        BytecodeIterator::for_each_bytecode(
            &raw mut (*this).iter,
            &mut CodeGeneratorPreVisitBytecodesClosure_2 { this_: this, no_gc: &raw mut no_gc },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorPreVisitBytecodesClosure_2 {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut PerThreadAssertScopeEmpty<false>,
}

impl CodeGeneratorPreVisitBytecodesClosure_2 {
    #[inline]
    pub unsafe fn call<const BC: u8, T: Copy, U: Copy, const N: i32, const M: i32, const K: i32, const L: i32>(
        this: *const Self,
    ) where
        T: ForEachOperandOfType<BC, *mut CodeGeneratorPreVisitBytecodesClosure<BC>, U, N, M, K, L>,
    {
        let mut ensure_label =
            CodeGeneratorPreVisitBytecodesClosure::<BC> { this_: (*this).this_, no_gc: (*this).no_gc };
        <T as ForEachOperandOfType<BC, *mut CodeGeneratorPreVisitBytecodesClosure<BC>, U, N, M, K, L>>::for_each_operand_of_type(&raw mut ensure_label);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorPreVisitBytecodesClosure<const BC: u8> {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut PerThreadAssertScopeEmpty<false>,
}

impl<const BC: u8> CodeGeneratorPreVisitBytecodesClosure<BC> {
    #[inline]
    pub unsafe fn call<T: Copy, const OPERAND: i32, const N: i32>(this: *const Self)
    where
        T: Get_2<u32, OPERAND, N>,
    {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter) as *const u8;
        let offset = <T as Get_2<u32, OPERAND, N>>::get(pc, *(*this).no_gc);
        check_lt_2!(
            offset,
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::ulength(
                (*(*this).this_).bytecode.arrow().arrow().arrow() as *const TrustedFixedArrayBase
            )),
            c"offset < bytecode_->ulength().value()"
        );
        if !BitVector::contains(&raw const (*(*this).this_).jump_targets, offset as i32) {
            BitVector::add(&raw mut (*(*this).this_).jump_targets, offset as i32);
            let label = (*(*this).this_).labels.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::PushBacktrack as u8 }> {
    #[inline]
    pub unsafe fn call_label(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter) as *const u8;
        let offset = BytecodeOperandsBase_2::<
            { Bytecode::PushBacktrack as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(pc, *(*this).no_gc);
        check_lt_2!(
            offset,
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::ulength(
                (*(*this).this_).bytecode.arrow().arrow().arrow() as *const TrustedFixedArrayBase
            )),
            c"offset < bytecode_->ulength().value()"
        );
        if !BitVector::contains(&raw const (*(*this).this_).jump_targets, offset as i32) {
            BitVector::add(&raw mut (*(*this).this_).jump_targets, offset as i32);
            BitVector::add(&raw mut (*(*this).this_).indirect_jump_targets, offset as i32);
            let label = (*(*this).this_).labels.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator {
    pub unsafe fn visit_bytecodes(this: *mut Self) {
        while !BytecodeIterator::done(&raw const (*this).iter) && !(*this).has_unsupported_bytecode {
            if BitVector::contains(
                &raw const (*this).jump_targets,
                BytecodeIterator::current_offset(&raw const (*this).iter) as i32,
            ) {
                if BitVector::contains(
                    &raw const (*this).indirect_jump_targets,
                    BytecodeIterator::current_offset(&raw const (*this).iter) as i32,
                ) {
                    ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).bind_jump_target)(
                        (*this).masm,
                        (*this).labels.offset(BytecodeIterator::current_offset(&raw const (*this).iter) as isize),
                    );
                } else {
                    ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).bind)(
                        (*this).masm,
                        (*this).labels.offset(BytecodeIterator::current_offset(&raw const (*this).iter) as isize),
                    );
                }
            }
            Bytecodes::dispatch_on_bytecode_visit_bytecodes_closure(
                BytecodeIterator::current_bytecode(&raw const (*this).iter),
                &mut VisitBytecodesClosure { this_: this },
            );
            BytecodeIterator::advance(&raw mut (*this).iter);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitBytecodesClosure {
    pub this_: *mut CodeGenerator,
}

impl VisitBytecodesClosure {
    #[inline]
    pub unsafe fn call<const BC: u8>(this: *const Self)
    where
        CodeGenerator: Visit<BC>,
    {
        <CodeGenerator as Visit<BC>>::visit((*this).this_);
    }
}

impl CodeGenerator {
    pub unsafe fn get_label(this: *const Self, offset: u32) -> *mut Label { (*this).labels.offset(offset as isize) }

    pub unsafe fn native_masm(this: *mut Self) -> *mut MacroAssembler {
        let masm: *mut MacroAssembler =
            ((**((*this).masm as *const *const RegExpMacroAssemblerVtable)).masm)((*this).masm);
        masm
    }
}
