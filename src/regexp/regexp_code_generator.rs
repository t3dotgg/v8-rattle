// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-code-generator.cc, src/regexp/regexp-code-generator.h

use crate::imports::cout;
use crate::lib::algorithm::CallWithOps;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::tuple::{
    TupleBytecodeOperandNamesOperand, TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable, TupleBytecodeOperandNamesOperandCpOffset,
    TupleBytecodeOperandNamesOperandCpOffsetTable, TupleBytecodeOperandNamesOperandIntegralConstant,
    TupleBytecodeOperandNamesOperand_2, TupleI16I32U16_2, TupleI16I32U8, TupleI16U32Label, TupleI16U8, TupleI32_2,
    TupleImplBytecodeOperandNamesOperand, TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable, TupleImplBytecodeOperandNamesOperandCpOffset,
    TupleImplBytecodeOperandNamesOperandCpOffsetTable, TupleImplBytecodeOperandNamesOperand_2,
    TupleImplUsizeBytecodeOperandNamesOperand, apply, apply_4, apply_5, apply_get_argument_values_as_tuple_closure,
    apply_get_argument_values_as_tuple_closure_2, apply_move_11, apply_move_bytecode_operand_names_operand,
    apply_move_bytecode_operand_names_operand_2, apply_move_bytecode_operand_names_operand_3, make_tuple,
    make_tuple_10, make_tuple_13, make_tuple_2, make_tuple_5, make_tuple_8, make_tuple_9, tuple, tuple_1_2, tuple_4,
    tuple_7,
};
use crate::lib::type_traits::{
    CallWith12Ops_2, CallWith2Ops, CallWith3Args, CallWith4Ops, CallWith6Ops_2, CallWith7Ops, CallWithArgsAndArgs,
    integral_constant,
};
use crate::src::base::flags::Flags;
use crate::src::base::iterator::New;
use crate::src::base::logging::{check_lt_2, unreachable};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::codegen::label::Label;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationAlignment, AllocationType, BITS_PER_BYTE};
use crate::src::copies::lib::ostream::endl;
use crate::src::copies::lib::tuple::{
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantIntegralConstant,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual, TupleI16, TupleI16Label,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantUsize,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual, TupleLabelU8,
    TupleStandardCharacterSetLabel, TupleU16, TupleU16I16, TupleU16I32, TupleU16Label, TupleU16StackCheckFlag,
    TupleU16U16, TupleU32Label, apply_get_argument_values_as_tuple_closure_3,
    apply_get_argument_values_as_tuple_closure_4, make_tuple_label_ptr, make_tuple_u16, make_tuple_u8_i16,
    make_tuple_u8_label,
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
    BytecodeOperandsBacktrack, BytecodeOperandsBase, BytecodeOperandsBase1, BytecodeOperandsBaseBitTable,
    BytecodeOperandsBaseChar, BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd, BytecodeOperandsBaseJumpTarget,
    BytecodeOperandsBaseUint32, BytecodeOperandsBase_2, BytecodeOperandsCheck4Chars, BytecodeOperandsCheckAtStart,
    BytecodeOperandsCheckBitInTable, BytecodeOperandsCheckCharacter, BytecodeOperandsCheckCharacterAfterAnd,
    BytecodeOperandsCheckCharacterGT, BytecodeOperandsCheckCharacterInRange, BytecodeOperandsCheckCharacterLT,
    BytecodeOperandsCheckCharacterNotInRange, BytecodeOperandsCheckFixedLengthLoop, BytecodeOperandsCheckNot4Chars,
    BytecodeOperandsCheckNotAtStart, BytecodeOperandsCheckNotBackRef, BytecodeOperandsCheckNotBackRefBackward,
    BytecodeOperandsCheckNotBackRefNoCase, BytecodeOperandsCheckNotBackRefNoCaseBackward,
    BytecodeOperandsCheckNotBackRefNoCaseUnicode, BytecodeOperandsCheckNotBackRefNoCaseUnicodeBackward,
    BytecodeOperandsCheckNotCharacter, BytecodeOperandsCheckNotCharacterAfterAnd,
    BytecodeOperandsCheckNotCharacterAfterMinusAnd, BytecodeOperandsCheckPosition,
    BytecodeOperandsCheckSpecialClassRanges, BytecodeOperandsClearRegisters, BytecodeOperandsGoTo,
    BytecodeOperandsIfRegisterEqPos, BytecodeOperandsIfRegisterGE, BytecodeOperandsIfRegisterLT,
    BytecodeOperandsLoad2CurrentChars, BytecodeOperandsLoad2CurrentCharsUnchecked, BytecodeOperandsLoad4CurrentChars,
    BytecodeOperandsLoad4CurrentCharsUnchecked, BytecodeOperandsLoadCurrentCharacter,
    BytecodeOperandsLoadCurrentCharacterUnchecked, BytecodeOperandsPopRegister, BytecodeOperandsPushBacktrack,
    BytecodeOperandsPushRegister, BytecodeOperandsReadCurrentPositionFromRegister,
    BytecodeOperandsReadStackPointerFromRegister, BytecodeOperandsSetCurrentPositionFromEnd,
    BytecodeOperandsSetRegister, BytecodeOperandsSkipUntilBitInTable, BytecodeOperandsSkipUntilChar,
    BytecodeOperandsSkipUntilCharAnd, BytecodeOperandsSkipUntilCharOrChar, BytecodeOperandsSkipUntilGtOrNotBitInTable,
    BytecodeOperandsSkipUntilOneOfMasked, BytecodeOperandsSkipUntilOneOfMasked3,
    BytecodeOperandsWriteCurrentPositionToRegister, BytecodeOperandsWriteStackPointerToRegister, Bytecodes,
};
use crate::src::regexp::regexp_error::Error;
use crate::src::regexp::regexp_macro_assembler::{RegExpMacroAssembler, SkipUntilOneOfMasked3Args, StackCheckFlag};
use crate::src::utils::bit_vector::BitVector;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::NewWithU;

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
            *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
                (*this).bytecode.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
            )) as usize,
        );
        BitVector::construct_with_length(
            &raw mut (*this).jump_targets,
            *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
                (*this).bytecode.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
            )) as i32,
            &raw mut (*this).zone,
        );
        BitVector::construct_with_length(
            &raw mut (*this).indirect_jump_targets,
            *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
                (*this).bytecode.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
            )) as i32,
            &raw mut (*this).zone,
        );
        (*this).has_unsupported_bytecode = false;
    }

    pub unsafe fn assemble(
        this: *mut Self,
        re_data: DirectHandle<RegExpData>,
        flags: Flags<i32, i32, i32>,
    ) -> CodeGeneratorResult {
        Self::pre_visit_bytecodes(this);
        BytecodeIterator::reset(&raw mut (*this).iter);
        Self::visit_bytecodes(this);
        if (*this).has_unsupported_bytecode {
            return CodeGeneratorResult::unsupported_bytecode();
        }
        let code = checked_cast_heap_object_direct_handle(RegExpMacroAssembler::get_code((*this).masm, re_data, flags));
        CodeGeneratorResult::new(code)
    }
}

pub trait GetWithBytecode<T, const OP: i32, const N: i32>: Sized {
    unsafe fn get(bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) -> T;
}

pub trait GetWithBytecode_2<const OP: i32>: Sized {
    unsafe fn get(ret: *mut ZoneVector<u8>, bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone);
}

impl CodeGenerator {
    /// Returns the value for |operand_id| of the current bytecode in the format
    /// expected by the macro assembler.
    /// E.g. converts an uint32_t bytecode offset to a Label*.
    pub unsafe fn get_argument_value<T: Copy, U: Copy, const OPERAND: i32, const N: i32>(this: *mut Self) -> T
    where
        U: GetWithBytecode<T, OPERAND, N>,
    {
        let value = <U as GetWithBytecode<T, OPERAND, N>>::get(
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
        T: GetWithBytecode<u32, OPERAND, N>,
    {
        let value = <T as GetWithBytecode<u32, OPERAND, N>>::get(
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
        T: GetWithBytecode_2<OPERAND>,
    {
        let mut value = rt::room!(ZoneVector<u8>);
        <T as GetWithBytecode_2<OPERAND>>::get(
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
        Operands: Copy,
        V: Copy,
        const N: u8,
        const M: u8,
        const K: i32,
        const L: i32,
        const N2: i32,
        const N2_2: i32,
    >(
        this: *mut Self,
    ) -> T
    where
        T: New<V, *mut Label, V, *mut Label>,
    {
        let filtered_ops =
            TupleBytecodeOperandNamesOperandIntegralConstant::<integral_constant<U>, integral_constant<U>> {
                __base: TupleImplBytecodeOperandNamesOperand::<integral_constant<U>, integral_constant<U>> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                _of: std::marker::PhantomData,
            };
        apply::<
            *mut GetArgumentValuesAsTupleClosure<Operands>,
            *const TupleBytecodeOperandNamesOperandIntegralConstant<integral_constant<U>, integral_constant<U>>,
            T,
            GetArgumentValuesAsTupleClosure<Operands>,
            *const TupleBytecodeOperandNamesOperandIntegralConstant<integral_constant<U>, integral_constant<U>>,
            integral_constant<U>,
            integral_constant<U>,
            V,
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

    pub unsafe fn get_argument_values_as_tuple_3<
        T: Copy,
        U: Copy,
        Operands: Copy,
        V: Copy,
        const N: u8,
        const M: u8,
        const K: i32,
    >(
        this: *mut Self,
    ) -> T
    where
        T: NewWithU<V, V>,
    {
        let filtered_ops = TupleBytecodeOperandNamesOperand_2::<integral_constant<U>> {
            __base: TupleImplUsizeBytecodeOperandNamesOperand::<integral_constant<U>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        };
        apply_move_11::<
            GetArgumentValuesAsTupleClosure<Operands>,
            TupleBytecodeOperandNamesOperand_2<integral_constant<U>>,
            T,
            integral_constant<U>,
            V,
            N,
            M,
            K,
        >(
            &mut GetArgumentValuesAsTupleClosure::<Operands> { this_: this, _of: std::marker::PhantomData },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn get_argument_values_as_tuple_4<
        T: Copy,
        U: Copy,
        Operands: Copy,
        V: Copy,
        const N: u8,
        const M: u8,
        const K: i32,
        const L: i32,
    >(
        this: *mut Self,
    ) -> T
    where
        T: New<u16, V, u16, V>,
    {
        let filtered_ops =
            TupleBytecodeOperandNamesOperandIntegralConstant::<integral_constant<U>, integral_constant<U>> {
                __base: TupleImplBytecodeOperandNamesOperand::<integral_constant<U>, integral_constant<U>> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                _of: std::marker::PhantomData,
            };
        apply_get_argument_values_as_tuple_closure::<Operands, U, T, V, N, M, K, L>(
            &mut GetArgumentValuesAsTupleClosure::<Operands> { this_: this, _of: std::marker::PhantomData },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn get_argument_values_as_tuple_2<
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
    ) -> tuple<T, U, *mut Label> {
        let filtered_ops =
            TupleBytecodeOperandNamesOperand::<integral_constant<V>, integral_constant<V>, integral_constant<V>> {
                __base: TupleImplBytecodeOperandNamesOperand_2::<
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
            *const TupleBytecodeOperandNamesOperand<integral_constant<V>, integral_constant<V>, integral_constant<V>>,
            tuple<T, U, *mut Label>,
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
    ) -> tuple_1_2<*mut Label> {
        let filtered_ops = TupleBytecodeOperandNamesOperand_2::<integral_constant<T>> {
            __base: TupleImplUsizeBytecodeOperandNamesOperand::<integral_constant<T>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        };
        apply_get_argument_values_as_tuple_closure_2::<Operands, T, N, M>(
            &mut GetArgumentValuesAsTupleClosure::<Operands> { this_: this, _of: std::marker::PhantomData },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn get_argument_values_as_tuple_6<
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
    ) -> tuple_7<i16, i16, u16, T, i32, *mut Label, *mut Label> {
        let filtered_ops = TupleBytecodeOperandNamesOperandCpOffset::<
            integral_constant<U>,
            integral_constant<U>,
            integral_constant<U>,
            integral_constant<U>,
            integral_constant<U>,
            integral_constant<U>,
            integral_constant<U>,
        > {
            __base: TupleImplBytecodeOperandNamesOperandCpOffset::<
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
        apply_move_bytecode_operand_names_operand::<
            GetArgumentValuesAsTupleClosure<Operands>,
            *const TupleBytecodeOperandNamesOperandCpOffset<
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
            >,
            T,
            *mut Label,
            *const TupleBytecodeOperandNamesOperandCpOffset<
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
                integral_constant<U>,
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

    pub unsafe fn get_argument_values_as_tuple_7(ret: *mut TupleLabelU8, this: *mut Self) {
        let filtered_ops = TupleBytecodeOperandNamesOperandIntegralConstant::<
            integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
            integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        > {
            __base: TupleImplBytecodeOperandNamesOperand::<
                integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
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

    pub unsafe fn get_argument_values_as_tuple_8(this: *mut Self) -> tuple_4<u16, u16, u16, *mut Label> {
        let filtered_ops = TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual {
            __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual { _empty: 0 },
        };
        apply_4::<
            *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckNotCharacterAfterMinusAnd>,
            *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual,
            tuple_4<u16, u16, u16, *mut Label>,
            GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckNotCharacterAfterMinusAnd>,
            *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual,
            integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
            integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
            integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
            integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
            integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
            0,
            0,
        >(
            &mut GetArgumentValuesAsTupleClosure::<BytecodeOperandsCheckNotCharacterAfterMinusAnd> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn get_argument_values_as_tuple_9(ret: *mut TupleI16I32U8, this: *mut Self) {
        let filtered_ops = TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable {
            __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        };
        crate::src::copies::lib::tuple::apply_get_argument_values_as_tuple_closure_2(
            ret,
            &mut GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilBitInTable> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        );
    }

    pub unsafe fn get_argument_values_as_tuple_10(this: *mut Self) -> TupleI16I32U16_2 {
        let filtered_ops = TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter {
            __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        };
        apply_move_bytecode_operand_names_operand_2::<
            GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilChar>,
            *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter,
            u16,
            *mut Label,
            *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter,
        >(
            &mut GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilChar> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn get_argument_values_as_tuple_11(ret: *mut TupleI16U8, this: *mut Self) {
        let filtered_ops = TupleBytecodeOperandNamesOperandCpOffsetTable {
            __base: TupleImplBytecodeOperandNamesOperandCpOffsetTable { _empty: 0, _of: std::marker::PhantomData },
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

    pub unsafe fn get_argument_values_as_tuple_12(
        ret: *mut TupleI32_2<i16, ZoneVector<u8>, *mut Label>,
        this: *mut Self,
    ) {
        let filtered_ops = TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantIntegralConstant { __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand { _empty: 0 } };
        apply_get_argument_values_as_tuple_closure_4(
            ret,
            &mut GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilOneOfMasked3> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        );
    }

    pub unsafe fn get_argument_values_as_tuple_13(this: *mut Self) -> TupleI16U32Label {
        let filtered_ops = TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant {
            __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantUsize { _empty: 0 },
        };
        apply_move_bytecode_operand_names_operand_3::<
            GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked>,
            *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant,
            *mut Label,
            *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant,
        >(
            &mut GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilOneOfMasked> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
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
        V: Copy,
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
    ) -> U
    where
        U: New<V, *mut Label, V, *mut Label>,
    {
        make_tuple_2::<V, *mut Label, U, V, *mut Label>(
            CodeGenerator::get_argument_value::<
                V,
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
    pub unsafe fn call_2<T: Copy, U: Copy, V: Copy, const N: u8, const M: u8, const K: i32>(
        this: *const Self,
        ops: integral_constant<T>,
    ) -> U
    where
        U: NewWithU<V, V>,
    {
        make_tuple_13::<V, U, V>(CodeGenerator::get_argument_value::<V, BytecodeOperandsBase1<N, M>, K, 2>(
            (*this).this_,
        ))
    }

    #[inline]
    pub unsafe fn call_bytecode_operand_names_operand<
        T: Copy,
        U: Copy,
        V: Copy,
        const N: u8,
        const M: u8,
        const K: i32,
        const L: i32,
    >(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
    ) -> U
    where
        U: New<u16, V, u16, V>,
    {
        make_tuple_2::<u16, V, U, u16, V>(
            CodeGenerator::get_argument_value::<
                u16,
                BytecodeOperandsBase<N, { BytecodeOperandType::Register as u8 }, M>,
                K,
                2,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                V,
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
    ) -> tuple<U, V, *mut Label> {
        make_tuple::<U, V, *mut Label>(
            CodeGenerator::get_argument_value::<U, BytecodeOperandsBaseJumpTarget<N, M, K>, L, N2>((*this).this_),
            CodeGenerator::get_argument_value::<V, BytecodeOperandsBaseJumpTarget<N, M, K>, N2_2, N2_3>((*this).this_),
            CodeGenerator::get_argument_value_2::<BytecodeOperandsBaseJumpTarget<N, M, K>, N2_4, N2_5>((*this).this_),
        )
    }

    #[inline]
    pub unsafe fn call_3<T: Copy, const N: u8, const M: i32>(
        this: *const Self,
        ops: integral_constant<T>,
    ) -> tuple_1_2<*mut Label> {
        make_tuple_13::<*mut Label, tuple_1_2<*mut Label>, *mut Label>(CodeGenerator::get_argument_value_2::<
            BytecodeOperandsBase1<N, { BytecodeOperandType::JumpTarget as u8 }>,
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
    ) -> tuple_7<i16, i16, u16, U, i32, *mut Label, *mut Label> {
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
        ret: *mut TupleLabelU8,
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
    ) {
        {
            let mut t = rt::room!(ZoneVector<u8>);
            make_tuple_label_ptr(
                ret,
                CodeGenerator::get_argument_value_2::<
                    BytecodeOperandsBase<
                        { Bytecode::CheckBitInTable as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandCheckBitInTable::OnBitSet as i32 },
                    4,
                >((*this).this_),
                {
                    CodeGenerator::get_argument_value_table::<
                        BytecodeOperandsBase<
                            { Bytecode::CheckBitInTable as u8 },
                            { BytecodeOperandType::JumpTarget as u8 },
                            { BytecodeOperandType::BitTable as u8 },
                        >,
                        { BytecodeOperandNamesOperandCheckBitInTable::Table as i32 },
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
    ) -> tuple_4<u16, u16, u16, *mut Label> {
        make_tuple_10::<*mut Label>(
            CodeGenerator::get_argument_value::<
                u16,
                BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd,
                { BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::Character as i32 },
                2,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                u16,
                BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd,
                { BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::Minus as i32 },
                4,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                u16,
                BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd,
                { BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::Mask as i32 },
                6,
            >((*this).this_),
            CodeGenerator::get_argument_value_2::<
                BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd,
                { BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::OnNotEqual as i32 },
                8,
            >((*this).this_),
        )
    }
}

impl GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilBitInTable> {
    #[inline]
    pub unsafe fn call_skip_until_bit_in_table(
        ret: *mut TupleI16I32U8,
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
                    BytecodeOperandsBase_2<
                        { Bytecode::SkipUntilBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::CpOffset as i32 },
                    2,
                >((*this).this_),
                CodeGenerator::get_argument_value::<
                    i16,
                    BytecodeOperandsBase_2<
                        { Bytecode::SkipUntilBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::AdvanceBy as i32 },
                    4,
                >((*this).this_),
                {
                    CodeGenerator::get_argument_value_table::<
                        BytecodeOperandsBase_2<
                            { Bytecode::SkipUntilBitInTable as u8 },
                            { BytecodeOperandType::BitTable as u8 },
                        >,
                        { BytecodeOperandNamesOperandSkipUntilBitInTable::Table as i32 },
                    >(&raw mut t, (*this).this_);
                    &raw mut t
                },
                &mut CodeGenerator::get_argument_value::<
                    i32,
                    BytecodeOperandsBase_2<
                        { Bytecode::SkipUntilBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::BoundsCheckOffset as i32 },
                    24,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value_2::<
                    BytecodeOperandsBase_2<
                        { Bytecode::SkipUntilBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::OnMatch as i32 },
                    28,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value_2::<
                    BytecodeOperandsBase_2<
                        { Bytecode::SkipUntilBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::OnNoMatch as i32 },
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
                BytecodeOperandsBase_2<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>,
                { BytecodeOperandNamesOperandSkipUntilChar::CpOffset as i32 },
                2,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                i16,
                BytecodeOperandsBase_2<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>,
                { BytecodeOperandNamesOperandSkipUntilChar::AdvanceBy as i32 },
                4,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                u16,
                BytecodeOperandsBase_2<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>,
                { BytecodeOperandNamesOperandSkipUntilChar::Character as i32 },
                6,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                i32,
                BytecodeOperandsBase_2<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>,
                { BytecodeOperandNamesOperandSkipUntilChar::BoundsCheckOffset as i32 },
                8,
            >((*this).this_),
            CodeGenerator::get_argument_value_2::<
                BytecodeOperandsBase_2<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>,
                { BytecodeOperandNamesOperandSkipUntilChar::OnMatch as i32 },
                12,
            >((*this).this_),
            CodeGenerator::get_argument_value_2::<
                BytecodeOperandsBase_2<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>,
                { BytecodeOperandNamesOperandSkipUntilChar::OnNoMatch as i32 },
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
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::CpOffset as i32 },
                    2,
                >((*this).this_),
                CodeGenerator::get_argument_value::<
                    i16,
                    BytecodeOperandsBaseChar<
                        { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::AdvanceBy as i32 },
                    4,
                >((*this).this_),
                CodeGenerator::get_argument_value::<
                    u16,
                    BytecodeOperandsBaseChar<
                        { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::Character as i32 },
                    6,
                >((*this).this_),
                {
                    CodeGenerator::get_argument_value_table::<
                        BytecodeOperandsBaseChar<
                            { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                            { BytecodeOperandType::BitTable as u8 },
                        >,
                        { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::Table as i32 },
                    >(&raw mut t, (*this).this_);
                    &raw mut t
                },
                &mut CodeGenerator::get_argument_value::<
                    i32,
                    BytecodeOperandsBaseChar<
                        { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::BoundsCheckOffset as i32 },
                    24,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value_2::<
                    BytecodeOperandsBaseChar<
                        { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::OnMatch as i32 },
                    28,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value_2::<
                    BytecodeOperandsBaseChar<
                        { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::OnNoMatch as i32 },
                    32,
                >((*this).this_),
            );
        }
    }
}

impl GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked3> {
    #[inline]
    pub unsafe fn call_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand(
        ret: *mut TupleI32_2<i16, ZoneVector<u8>, *mut Label>,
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
                    BytecodeOperandsBaseBitTable,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc0CpOffset as i32 },
                    2,
                >((*this).this_),
                CodeGenerator::get_argument_value::<
                    i16,
                    BytecodeOperandsBaseBitTable,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc0AdvanceBy as i32 },
                    4,
                >((*this).this_),
                {
                    CodeGenerator::get_argument_value_table::<
                        BytecodeOperandsBaseBitTable,
                        { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc0Table as i32 },
                    >(&raw mut t, (*this).this_);
                    &raw mut t
                },
                &mut CodeGenerator::get_argument_value::<
                    i32,
                    BytecodeOperandsBaseBitTable,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc1BoundsCheckOffset as i32 },
                    24,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value_2::<
                    BytecodeOperandsBaseBitTable,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc1OnFailure as i32 },
                    28,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    i16,
                    BytecodeOperandsBaseBitTable,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc1CpOffset as i32 },
                    32,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    u32,
                    BytecodeOperandsBaseBitTable,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc2Characters as i32 },
                    36,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    u32,
                    BytecodeOperandsBaseBitTable,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc2Mask as i32 },
                    40,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    i16,
                    BytecodeOperandsBaseBitTable,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc3By as i32 },
                    44,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    i32,
                    BytecodeOperandsBaseBitTable,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc4BoundsCheckOffset as i32 },
                    48,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    i16,
                    BytecodeOperandsBaseBitTable,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc4CpOffset as i32 },
                    52,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    u32,
                    BytecodeOperandsBaseBitTable,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc5Characters as i32 },
                    56,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    u32,
                    BytecodeOperandsBaseBitTable,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc5Mask as i32 },
                    60,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value_2::<
                    BytecodeOperandsBaseBitTable,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc5OnEqual as i32 },
                    64,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    u32,
                    BytecodeOperandsBaseBitTable,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc6Characters as i32 },
                    68,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    u32,
                    BytecodeOperandsBaseBitTable,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc6Mask as i32 },
                    72,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value_2::<
                    BytecodeOperandsBaseBitTable,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc6OnEqual as i32 },
                    76,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    u32,
                    BytecodeOperandsBaseBitTable,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc7Characters as i32 },
                    80,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value::<
                    u32,
                    BytecodeOperandsBaseBitTable,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc7Mask as i32 },
                    84,
                >((*this).this_),
                &mut CodeGenerator::get_argument_value_2::<
                    BytecodeOperandsBaseBitTable,
                    { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::FallthroughJumpTarget as i32 },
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
        make_tuple_9::<i16, *mut Label>(
            CodeGenerator::get_argument_value::<
                i16,
                BytecodeOperandsBaseUint32,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::CpOffset as i32 },
                2,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                i16,
                BytecodeOperandsBaseUint32,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::AdvanceBy as i32 },
                4,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                u32,
                BytecodeOperandsBaseUint32,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::BothChars as i32 },
                8,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                u32,
                BytecodeOperandsBaseUint32,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::BothMask as i32 },
                12,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                i32,
                BytecodeOperandsBaseUint32,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::MaxOffset as i32 },
                16,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                u32,
                BytecodeOperandsBaseUint32,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::Chars1 as i32 },
                20,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                u32,
                BytecodeOperandsBaseUint32,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::Mask1 as i32 },
                24,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                u32,
                BytecodeOperandsBaseUint32,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::Chars2 as i32 },
                28,
            >((*this).this_),
            CodeGenerator::get_argument_value::<
                u32,
                BytecodeOperandsBaseUint32,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::Mask2 as i32 },
                32,
            >((*this).this_),
            CodeGenerator::get_argument_value_2::<
                BytecodeOperandsBaseUint32,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::OnMatch1 as i32 },
                36,
            >((*this).this_),
            CodeGenerator::get_argument_value_2::<
                BytecodeOperandsBaseUint32,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::OnMatch2 as i32 },
                40,
            >((*this).this_),
            CodeGenerator::get_argument_value_2::<
                BytecodeOperandsBaseUint32,
                { BytecodeOperandNamesOperandSkipUntilOneOfMasked::OnFailure as i32 },
                44,
            >((*this).this_),
        )
    }
}

impl<
    T: Copy,
    U: Copy,
    Operands: Copy,
    V: Copy,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
>
    CallWithOps<
        integral_constant<T>,
        integral_constant<T>,
        U,
        integral_constant<T>,
        integral_constant<T>,
        V,
        N,
        M,
        K,
        L,
        N2,
        N2_2,
        (),
    > for GetArgumentValuesAsTupleClosure<Operands>
where
    U: New<V, *mut Label, V, *mut Label>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, ops: integral_constant<T>, ops_2: integral_constant<T>) -> U {
        GetArgumentValuesAsTupleClosure::<Operands>::call::<T, U, V, N, M, K, L, N2, N2_2>(this, ops, ops_2)
    }
}

impl<T: Copy, U: Copy, Operands: Copy, V: Copy, const N: u8, const M: u8, const K: i32>
    CallWithArgsAndArgs<integral_constant<T>, U, integral_constant<T>, V, N, M, K>
    for GetArgumentValuesAsTupleClosure<Operands>
where
    U: NewWithU<V, V>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, ops: integral_constant<T>) -> U {
        GetArgumentValuesAsTupleClosure::<Operands>::call_2::<T, U, V, N, M, K>(this, ops)
    }
}

#[cfg(not(feature = "libv8.so"))]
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
        (),
        (),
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

rt::forward!(GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckBitInTable> as CallWith2Ops<TupleLabelU8, integral_constant<BytecodeOperandNamesOperandCheckBitInTable>, integral_constant<BytecodeOperandNamesOperandCheckBitInTable>, integral_constant<BytecodeOperandNamesOperandCheckBitInTable>, integral_constant<BytecodeOperandNamesOperandCheckBitInTable>>: call(ret: *mut TupleLabelU8, this: *const Self, ops: integral_constant<BytecodeOperandNamesOperandCheckBitInTable>, ops_2: integral_constant<BytecodeOperandNamesOperandCheckBitInTable>) = GetArgumentValuesAsTupleClosure::<BytecodeOperandsCheckBitInTable>::call_bytecode_operands);
rt::forward!(GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckNotCharacterAfterMinusAnd> as CallWith4Ops<integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>, integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>, integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>, tuple_4<u16, u16, u16, *mut Label>, integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>, integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>, integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>>: call(this: *const Self, ops: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>, ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>, ops_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>, ops_4: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>) -> tuple_4<u16, u16, u16, *mut Label> = GetArgumentValuesAsTupleClosure::<BytecodeOperandsCheckNotCharacterAfterMinusAnd>::call_bytecode_operand_names_operand_2);
rt::forward!(GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilChar> as CallWith6Ops_2<BytecodeOperandNamesOperandSkipUntilChar, u16, *mut Label, integral_constant<BytecodeOperandNamesOperandSkipUntilChar>>: call(this: *const Self, ops: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>, ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>, ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>, ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>, ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>, ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>) -> TupleI16I32U16_2 = GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilChar>::call_skip_until_char);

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
> CallWith7Ops<T, U, *mut Label, integral_constant<T>, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5>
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
    ) -> tuple_7<i16, i16, u16, U, i32, *mut Label, *mut Label> {
        GetArgumentValuesAsTupleClosure::<Operands>::call_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<T, U, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5>(this, ops, ops_2, ops_3, ops_4, ops_5, ops_6, ops_7)
    }
}

rt::forward!(GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked> as CallWith12Ops_2<*mut Label>: call(this: *const Self, ops: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>) -> TupleI16U32Label = GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilOneOfMasked>::call_bytecode_operand_names_operand_bytecode_operands);

impl CodeGenerator {
    pub unsafe fn visit(this: *mut Self) { RegExpMacroAssembler::push_current_position((*this).masm); }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::PushCurrentPosition as u8 }>: visit(this: *mut Self) = Self::visit);

impl CodeGenerator {
    pub unsafe fn visit_push_backtrack(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_5::<
            BytecodeOperandNamesOperandPushBacktrack,
            BytecodeOperandsPushBacktrack,
            { Bytecode::PushBacktrack as u8 },
            { BytecodeOperandNamesOperandPushBacktrack::Label as i32 },
        >(this);
        let label = argument_tuple.parts().0;
        RegExpMacroAssembler::push_backtrack((*this).masm, label);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::PushBacktrack as u8 }>: visit(this: *mut Self) = Self::visit_push_backtrack);

impl CodeGenerator {
    pub unsafe fn visit_write_current_position_to_register(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_4::<
            TupleU16I16,
            BytecodeOperandNamesOperandWriteCurrentPositionToRegister,
            BytecodeOperandsWriteCurrentPositionToRegister,
            i16,
            { Bytecode::WriteCurrentPositionToRegister as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandNamesOperandWriteCurrentPositionToRegister::RegisterIndex as i32 },
            { BytecodeOperandNamesOperandWriteCurrentPositionToRegister::CpOffset as i32 },
        >(this);
        let (register_index, cp_offset) = argument_tuple.parts();
        RegExpMacroAssembler::write_current_position_to_register((*this).masm, register_index as i32, cp_offset as i32);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::WriteCurrentPositionToRegister as u8 }>: visit(this: *mut Self) = Self::visit_write_current_position_to_register);

impl CodeGenerator {
    pub unsafe fn visit_read_current_position_from_register(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            TupleU16,
            BytecodeOperandNamesOperandReadCurrentPositionFromRegister,
            BytecodeOperandsReadCurrentPositionFromRegister,
            u16,
            { Bytecode::ReadCurrentPositionFromRegister as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandReadCurrentPositionFromRegister::RegisterIndex as i32 },
        >(this);
        let register_index = argument_tuple.parts().0;
        RegExpMacroAssembler::read_current_position_from_register((*this).masm, register_index as i32);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::ReadCurrentPositionFromRegister as u8 }>: visit(this: *mut Self) = Self::visit_read_current_position_from_register);

impl CodeGenerator {
    pub unsafe fn visit_write_stack_pointer_to_register(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            TupleU16,
            BytecodeOperandNamesOperandWriteStackPointerToRegister,
            BytecodeOperandsWriteStackPointerToRegister,
            u16,
            { Bytecode::WriteStackPointerToRegister as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandWriteStackPointerToRegister::RegisterIndex as i32 },
        >(this);
        let register_index = argument_tuple.parts().0;
        RegExpMacroAssembler::write_stack_pointer_to_register((*this).masm, register_index as i32);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::WriteStackPointerToRegister as u8 }>: visit(this: *mut Self) = Self::visit_write_stack_pointer_to_register);

impl CodeGenerator {
    pub unsafe fn visit_read_stack_pointer_from_register(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            TupleU16,
            BytecodeOperandNamesOperandReadStackPointerFromRegister,
            BytecodeOperandsReadStackPointerFromRegister,
            u16,
            { Bytecode::ReadStackPointerFromRegister as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandReadStackPointerFromRegister::RegisterIndex as i32 },
        >(this);
        let register_index = argument_tuple.parts().0;
        RegExpMacroAssembler::read_stack_pointer_from_register((*this).masm, register_index as i32);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::ReadStackPointerFromRegister as u8 }>: visit(this: *mut Self) = Self::visit_read_stack_pointer_from_register);

impl CodeGenerator {
    pub unsafe fn visit_set_register(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_4::<
            TupleU16I32,
            BytecodeOperandNamesOperandSetRegister,
            BytecodeOperandsSetRegister,
            i32,
            { Bytecode::SetRegister as u8 },
            { BytecodeOperandType::Int32 as u8 },
            { BytecodeOperandNamesOperandSetRegister::RegisterIndex as i32 },
            { BytecodeOperandNamesOperandSetRegister::Value as i32 },
        >(this);
        let (register_index, value) = argument_tuple.parts();
        RegExpMacroAssembler::set_register((*this).masm, register_index as i32, value);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::SetRegister as u8 }>: visit(this: *mut Self) = Self::visit_set_register);

impl CodeGenerator {
    pub unsafe fn visit_clear_registers(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_4::<
            TupleU16U16,
            BytecodeOperandNamesOperandClearRegisters,
            BytecodeOperandsClearRegisters,
            u16,
            { Bytecode::ClearRegisters as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandClearRegisters::FromRegister as i32 },
            { BytecodeOperandNamesOperandClearRegisters::ToRegister as i32 },
        >(this);
        let (from_register, to_register) = argument_tuple.parts();
        RegExpMacroAssembler::clear_registers((*this).masm, from_register as i32, to_register as i32);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::ClearRegisters as u8 }>: visit(this: *mut Self) = Self::visit_clear_registers);

impl CodeGenerator {
    pub unsafe fn visit_advance_register(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_4::<
            TupleU16I16,
            BytecodeOperandNamesOperandAdvanceRegister,
            BytecodeOperandsAdvanceRegister,
            i16,
            { Bytecode::AdvanceRegister as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandNamesOperandAdvanceRegister::RegisterIndex as i32 },
            { BytecodeOperandNamesOperandAdvanceRegister::By as i32 },
        >(this);
        let (register_index, by) = argument_tuple.parts();
        RegExpMacroAssembler::advance_register((*this).masm, register_index as i32, by as i32);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::AdvanceRegister as u8 }>: visit(this: *mut Self) = Self::visit_advance_register);

impl CodeGenerator {
    pub unsafe fn visit_pop_current_position(this: *mut Self) {
        RegExpMacroAssembler::pop_current_position((*this).masm);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::PopCurrentPosition as u8 }>: visit(this: *mut Self) = Self::visit_pop_current_position);

impl CodeGenerator {
    pub unsafe fn visit_push_register(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_4::<
            TupleU16StackCheckFlag,
            BytecodeOperandNamesOperandPushRegister,
            BytecodeOperandsPushRegister,
            StackCheckFlag,
            { Bytecode::PushRegister as u8 },
            { BytecodeOperandType::StackCheckFlag as u8 },
            { BytecodeOperandNamesOperandPushRegister::RegisterIndex as i32 },
            { BytecodeOperandNamesOperandPushRegister::StackCheck as i32 },
        >(this);
        let (register_index, stack_check) = argument_tuple.parts();
        RegExpMacroAssembler::push_register((*this).masm, register_index as i32, stack_check);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::PushRegister as u8 }>: visit(this: *mut Self) = Self::visit_push_register);

impl CodeGenerator {
    pub unsafe fn visit_pop_register(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            TupleU16,
            BytecodeOperandNamesOperandPopRegister,
            BytecodeOperandsPopRegister,
            u16,
            { Bytecode::PopRegister as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandPopRegister::RegisterIndex as i32 },
        >(this);
        let register_index = argument_tuple.parts().0;
        RegExpMacroAssembler::pop_register((*this).masm, register_index as i32);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::PopRegister as u8 }>: visit(this: *mut Self) = Self::visit_pop_register);

impl CodeGenerator {
    pub unsafe fn visit_fail(this: *mut Self) { RegExpMacroAssembler::fail((*this).masm); }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::Fail as u8 }>: visit(this: *mut Self) = Self::visit_fail);

impl CodeGenerator {
    pub unsafe fn visit_succeed(this: *mut Self) { RegExpMacroAssembler::succeed((*this).masm); }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::Succeed as u8 }>: visit(this: *mut Self) = Self::visit_succeed);

impl CodeGenerator {
    pub unsafe fn visit_advance_current_position(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            TupleI16,
            BytecodeOperandNamesOperandAdvanceCurrentPosition,
            BytecodeOperandsAdvanceCurrentPosition,
            i16,
            { Bytecode::AdvanceCurrentPosition as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandNamesOperandAdvanceCurrentPosition::By as i32 },
        >(this);
        let by = argument_tuple.parts().0;
        RegExpMacroAssembler::advance_current_position((*this).masm, by as i32);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::AdvanceCurrentPosition as u8 }>: visit(this: *mut Self) = Self::visit_advance_current_position);

impl CodeGenerator {
    pub unsafe fn visit_go_to(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_5::<
            BytecodeOperandNamesOperandGoTo,
            BytecodeOperandsGoTo,
            { Bytecode::GoTo as u8 },
            { BytecodeOperandNamesOperandGoTo::Label as i32 },
        >(this);
        let label = argument_tuple.parts().0;
        RegExpMacroAssembler::go_to((*this).masm, label);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::GoTo as u8 }>: visit(this: *mut Self) = Self::visit_go_to);

impl CodeGenerator {
    pub unsafe fn visit_load_current_character(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            i16,
            i32,
            BytecodeOperandNamesOperandLoadCurrentCharacter,
            BytecodeOperandsLoadCurrentCharacter,
            { Bytecode::LoadCurrentCharacter as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::BoundsCheckOffset as u8 },
            { BytecodeOperandNamesOperandLoadCurrentCharacter::CpOffset as i32 },
            2,
            { BytecodeOperandNamesOperandLoadCurrentCharacter::BoundsCheckOffset as i32 },
            4,
            { BytecodeOperandNamesOperandLoadCurrentCharacter::OnFailure as i32 },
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

rt::forward!(CodeGenerator as Visit<{ Bytecode::LoadCurrentCharacter as u8 }>: visit(this: *mut Self) = Self::visit_load_current_character);

impl CodeGenerator {
    pub unsafe fn visit_check_position(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            TupleI16Label,
            BytecodeOperandNamesOperandCheckPosition,
            BytecodeOperandsCheckPosition,
            i16,
            { Bytecode::CheckPosition as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandNamesOperandCheckPosition::CpOffset as i32 },
            2,
            { BytecodeOperandNamesOperandCheckPosition::OnFailure as i32 },
            4,
        >(this);
        let (cp_offset, on_failure) = argument_tuple.parts();
        RegExpMacroAssembler::check_position((*this).masm, cp_offset as i32, on_failure);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckPosition as u8 }>: visit(this: *mut Self) = Self::visit_check_position);

impl CodeGenerator {
    pub unsafe fn visit_check_special_class_ranges(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            TupleStandardCharacterSetLabel,
            BytecodeOperandNamesOperandCheckSpecialClassRanges,
            BytecodeOperandsCheckSpecialClassRanges,
            StandardCharacterSet,
            { Bytecode::CheckSpecialClassRanges as u8 },
            { BytecodeOperandType::StandardCharacterSet as u8 },
            { BytecodeOperandNamesOperandCheckSpecialClassRanges::CharacterSet as i32 },
            1,
            { BytecodeOperandNamesOperandCheckSpecialClassRanges::OnNoMatch as i32 },
            4,
        >(this);
        let (character_set, on_no_match) = argument_tuple.parts();
        RegExpMacroAssembler::check_special_class_ranges((*this).masm, character_set, on_no_match);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckSpecialClassRanges as u8 }>: visit(this: *mut Self) = Self::visit_check_special_class_ranges);

impl CodeGenerator {
    pub unsafe fn visit_check_character(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            TupleU16Label,
            BytecodeOperandNamesOperandCheckCharacter,
            BytecodeOperandsCheckCharacter,
            u16,
            { Bytecode::CheckCharacter as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandNamesOperandCheckCharacter::Character as i32 },
            2,
            { BytecodeOperandNamesOperandCheckCharacter::OnEqual as i32 },
            4,
        >(this);
        let (character, on_equal) = argument_tuple.parts();
        RegExpMacroAssembler::check_character((*this).masm, character as u32, on_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckCharacter as u8 }>: visit(this: *mut Self) = Self::visit_check_character);

impl CodeGenerator {
    pub unsafe fn visit_check_not_character(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            TupleU16Label,
            BytecodeOperandNamesOperandCheckNotCharacter,
            BytecodeOperandsCheckNotCharacter,
            u16,
            { Bytecode::CheckNotCharacter as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandNamesOperandCheckNotCharacter::Character as i32 },
            2,
            { BytecodeOperandNamesOperandCheckNotCharacter::OnNotEqual as i32 },
            4,
        >(this);
        let (character, on_not_equal) = argument_tuple.parts();
        RegExpMacroAssembler::check_not_character((*this).masm, character as u32, on_not_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNotCharacter as u8 }>: visit(this: *mut Self) = Self::visit_check_not_character);

impl CodeGenerator {
    pub unsafe fn visit_check_character_after_and(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            u16,
            u32,
            BytecodeOperandNamesOperandCheckCharacterAfterAnd,
            BytecodeOperandsCheckCharacterAfterAnd,
            { Bytecode::CheckCharacterAfterAnd as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandNamesOperandCheckCharacterAfterAnd::Character as i32 },
            2,
            { BytecodeOperandNamesOperandCheckCharacterAfterAnd::Mask as i32 },
            4,
            { BytecodeOperandNamesOperandCheckCharacterAfterAnd::OnEqual as i32 },
            8,
        >(this);
        let (character, mask, on_equal) = argument_tuple.parts();
        RegExpMacroAssembler::check_character_after_and((*this).masm, character as u32, mask, on_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckCharacterAfterAnd as u8 }>: visit(this: *mut Self) = Self::visit_check_character_after_and);

impl CodeGenerator {
    pub unsafe fn visit_check_not_character_after_and(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            u16,
            u32,
            BytecodeOperandNamesOperandCheckNotCharacterAfterAnd,
            BytecodeOperandsCheckNotCharacterAfterAnd,
            { Bytecode::CheckNotCharacterAfterAnd as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::Character as i32 },
            2,
            { BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::Mask as i32 },
            4,
            { BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::OnNotEqual as i32 },
            8,
        >(this);
        let (character, mask, on_not_equal) = argument_tuple.parts();
        RegExpMacroAssembler::check_not_character_after_and((*this).masm, character as u32, mask, on_not_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNotCharacterAfterAnd as u8 }>: visit(this: *mut Self) = Self::visit_check_not_character_after_and);

impl CodeGenerator {
    pub unsafe fn visit_check_not_character_after_minus_and(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_8(this);
        let (character, minus, mask, on_not_equal) = argument_tuple.parts();
        RegExpMacroAssembler::check_not_character_after_minus_and((*this).masm, character, minus, mask, on_not_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>: visit(this: *mut Self) = Self::visit_check_not_character_after_minus_and);

impl CodeGenerator {
    pub unsafe fn visit_check_character_in_range(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            u16,
            u16,
            BytecodeOperandNamesOperandCheckCharacterInRange,
            BytecodeOperandsCheckCharacterInRange,
            { Bytecode::CheckCharacterInRange as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandNamesOperandCheckCharacterInRange::From as i32 },
            2,
            { BytecodeOperandNamesOperandCheckCharacterInRange::To as i32 },
            4,
            { BytecodeOperandNamesOperandCheckCharacterInRange::OnInRange as i32 },
            8,
        >(this);
        let (from, to, on_in_range) = argument_tuple.parts();
        RegExpMacroAssembler::check_character_in_range((*this).masm, from, to, on_in_range);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckCharacterInRange as u8 }>: visit(this: *mut Self) = Self::visit_check_character_in_range);

impl CodeGenerator {
    pub unsafe fn visit_check_character_not_in_range(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            u16,
            u16,
            BytecodeOperandNamesOperandCheckCharacterNotInRange,
            BytecodeOperandsCheckCharacterNotInRange,
            { Bytecode::CheckCharacterNotInRange as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandNamesOperandCheckCharacterNotInRange::From as i32 },
            2,
            { BytecodeOperandNamesOperandCheckCharacterNotInRange::To as i32 },
            4,
            { BytecodeOperandNamesOperandCheckCharacterNotInRange::OnNotInRange as i32 },
            8,
        >(this);
        let (from, to, on_not_in_range) = argument_tuple.parts();
        RegExpMacroAssembler::check_character_not_in_range((*this).masm, from, to, on_not_in_range);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckCharacterNotInRange as u8 }>: visit(this: *mut Self) = Self::visit_check_character_not_in_range);

impl CodeGenerator {
    pub unsafe fn visit_check_character_lt(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            TupleU16Label,
            BytecodeOperandNamesOperandCheckCharacterLT,
            BytecodeOperandsCheckCharacterLT,
            u16,
            { Bytecode::CheckCharacterLT as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandNamesOperandCheckCharacterLT::Limit as i32 },
            2,
            { BytecodeOperandNamesOperandCheckCharacterLT::OnLess as i32 },
            4,
        >(this);
        let (limit, on_less) = argument_tuple.parts();
        RegExpMacroAssembler::check_character_lt((*this).masm, limit, on_less);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckCharacterLT as u8 }>: visit(this: *mut Self) = Self::visit_check_character_lt);

impl CodeGenerator {
    pub unsafe fn visit_check_character_gt(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            TupleU16Label,
            BytecodeOperandNamesOperandCheckCharacterGT,
            BytecodeOperandsCheckCharacterGT,
            u16,
            { Bytecode::CheckCharacterGT as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandNamesOperandCheckCharacterGT::Limit as i32 },
            2,
            { BytecodeOperandNamesOperandCheckCharacterGT::OnGreater as i32 },
            4,
        >(this);
        let (limit, on_greater) = argument_tuple.parts();
        RegExpMacroAssembler::check_character_gt((*this).masm, limit, on_greater);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckCharacterGT as u8 }>: visit(this: *mut Self) = Self::visit_check_character_gt);

impl CodeGenerator {
    pub unsafe fn visit_if_register_lt(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            u16,
            i32,
            BytecodeOperandNamesOperandIfRegisterLT,
            BytecodeOperandsIfRegisterLT,
            { Bytecode::IfRegisterLT as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::Int32 as u8 },
            { BytecodeOperandNamesOperandIfRegisterLT::RegisterIndex as i32 },
            2,
            { BytecodeOperandNamesOperandIfRegisterLT::Comparand as i32 },
            4,
            { BytecodeOperandNamesOperandIfRegisterLT::OnLessThan as i32 },
            8,
        >(this);
        let (register_index, comparand, on_less_than) = argument_tuple.parts();
        RegExpMacroAssembler::if_register_lt((*this).masm, register_index as i32, comparand, on_less_than);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::IfRegisterLT as u8 }>: visit(this: *mut Self) = Self::visit_if_register_lt);

impl CodeGenerator {
    pub unsafe fn visit_if_register_ge(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            u16,
            i32,
            BytecodeOperandNamesOperandIfRegisterGE,
            BytecodeOperandsIfRegisterGE,
            { Bytecode::IfRegisterGE as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::Int32 as u8 },
            { BytecodeOperandNamesOperandIfRegisterGE::RegisterIndex as i32 },
            2,
            { BytecodeOperandNamesOperandIfRegisterGE::Comparand as i32 },
            4,
            { BytecodeOperandNamesOperandIfRegisterGE::OnGreaterOrEqual as i32 },
            8,
        >(this);
        let (register_index, comparand, on_greater_or_equal) = argument_tuple.parts();
        RegExpMacroAssembler::if_register_ge((*this).masm, register_index as i32, comparand, on_greater_or_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::IfRegisterGE as u8 }>: visit(this: *mut Self) = Self::visit_if_register_ge);

impl CodeGenerator {
    pub unsafe fn visit_if_register_eq_pos(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            TupleU16Label,
            BytecodeOperandNamesOperandIfRegisterEqPos,
            BytecodeOperandsIfRegisterEqPos,
            u16,
            { Bytecode::IfRegisterEqPos as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandIfRegisterEqPos::RegisterIndex as i32 },
            2,
            { BytecodeOperandNamesOperandIfRegisterEqPos::OnEq as i32 },
            4,
        >(this);
        let (register_index, on_eq) = argument_tuple.parts();
        RegExpMacroAssembler::if_register_eq_pos((*this).masm, register_index as i32, on_eq);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::IfRegisterEqPos as u8 }>: visit(this: *mut Self) = Self::visit_if_register_eq_pos);

impl CodeGenerator {
    pub unsafe fn visit_check_at_start(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            TupleI16Label,
            BytecodeOperandNamesOperandCheckAtStart,
            BytecodeOperandsCheckAtStart,
            i16,
            { Bytecode::CheckAtStart as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandNamesOperandCheckAtStart::CpOffset as i32 },
            2,
            { BytecodeOperandNamesOperandCheckAtStart::OnAtStart as i32 },
            4,
        >(this);
        let (cp_offset, on_at_start) = argument_tuple.parts();
        RegExpMacroAssembler::check_at_start((*this).masm, cp_offset as i32, on_at_start);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckAtStart as u8 }>: visit(this: *mut Self) = Self::visit_check_at_start);

impl CodeGenerator {
    pub unsafe fn visit_check_not_at_start(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            TupleI16Label,
            BytecodeOperandNamesOperandCheckNotAtStart,
            BytecodeOperandsCheckNotAtStart,
            i16,
            { Bytecode::CheckNotAtStart as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandNamesOperandCheckNotAtStart::CpOffset as i32 },
            2,
            { BytecodeOperandNamesOperandCheckNotAtStart::OnNotAtStart as i32 },
            4,
        >(this);
        let (cp_offset, on_not_at_start) = argument_tuple.parts();
        RegExpMacroAssembler::check_not_at_start((*this).masm, cp_offset as i32, on_not_at_start);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNotAtStart as u8 }>: visit(this: *mut Self) = Self::visit_check_not_at_start);

impl CodeGenerator {
    pub unsafe fn visit_check_fixed_length_loop(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_5::<
            BytecodeOperandNamesOperandCheckFixedLengthLoop,
            BytecodeOperandsCheckFixedLengthLoop,
            { Bytecode::CheckFixedLengthLoop as u8 },
            { BytecodeOperandNamesOperandCheckFixedLengthLoop::OnTosEqualsCurrentPosition as i32 },
        >(this);
        let on_tos_equals_current_position = argument_tuple.parts().0;
        RegExpMacroAssembler::check_fixed_length_loop((*this).masm, on_tos_equals_current_position);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckFixedLengthLoop as u8 }>: visit(this: *mut Self) = Self::visit_check_fixed_length_loop);

impl CodeGenerator {
    pub unsafe fn visit_set_current_position_from_end(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            TupleI16,
            BytecodeOperandNamesOperandSetCurrentPositionFromEnd,
            BytecodeOperandsSetCurrentPositionFromEnd,
            i16,
            { Bytecode::SetCurrentPositionFromEnd as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandNamesOperandSetCurrentPositionFromEnd::By as i32 },
        >(this);
        let by = argument_tuple.parts().0;
        RegExpMacroAssembler::set_current_position_from_end((*this).masm, by as i32);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::SetCurrentPositionFromEnd as u8 }>: visit(this: *mut Self) = Self::visit_set_current_position_from_end);

impl CodeGenerator {
    pub unsafe fn visit_backtrack(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            TupleI16,
            BytecodeOperandNamesOperandBacktrack,
            BytecodeOperandsBacktrack,
            i16,
            { Bytecode::Backtrack as u8 },
            { BytecodeOperandType::Int16 as u8 },
            { BytecodeOperandNamesOperandBacktrack::ReturnCode as i32 },
        >(this);
        argument_tuple.parts();
        // Intentionally ignored. Only used in the interpreter.
        RegExpMacroAssembler::backtrack((*this).masm);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::Backtrack as u8 }>: visit(this: *mut Self) = Self::visit_backtrack);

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
        let nibble_table_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::length(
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
        let byte = *ZoneVector::<u8>::index(table_data, i as usize);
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
        let mut argument_tuple = rt::room!(TupleLabelU8);
        Self::get_argument_values_as_tuple_7(&raw mut argument_tuple, this);
        rt::local!(parts = TupleLabelU8::construct_copy(&raw const argument_tuple));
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
        RegExpMacroAssembler::check_bit_in_table((*this).masm, table, *on_bit_set);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckBitInTable as u8 }>: visit(this: *mut Self) = Self::visit_check_bit_in_table);

impl CodeGenerator {
    pub unsafe fn visit_load_current_character_unchecked(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            TupleI16,
            BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked,
            BytecodeOperandsLoadCurrentCharacterUnchecked,
            i16,
            { Bytecode::LoadCurrentCharacterUnchecked as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked::CpOffset as i32 },
        >(this);
        let cp_offset = argument_tuple.parts().0;
        RegExpMacroAssembler::load_current_character_impl(
            (*this).masm,
            cp_offset as i32,
            std::ptr::null_mut::<Label>(),
            false,
            VISIT_CHARS,
            VISIT_CHARS,
        );
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::LoadCurrentCharacterUnchecked as u8 }>: visit(this: *mut Self) = Self::visit_load_current_character_unchecked);

pub const VISIT_CHARS: i32 = 1;

impl CodeGenerator {
    pub unsafe fn visit_load2_current_chars(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            i16,
            i32,
            BytecodeOperandNamesOperandLoad2CurrentChars,
            BytecodeOperandsLoad2CurrentChars,
            { Bytecode::Load2CurrentChars as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::BoundsCheckOffset as u8 },
            { BytecodeOperandNamesOperandLoad2CurrentChars::CpOffset as i32 },
            2,
            { BytecodeOperandNamesOperandLoad2CurrentChars::BoundsCheckOffset as i32 },
            4,
            { BytecodeOperandNamesOperandLoad2CurrentChars::OnFailure as i32 },
            8,
        >(this);
        let (cp_offset, bounds_check_offset, on_failure) = argument_tuple.parts();
        RegExpMacroAssembler::load_current_character_impl(
            (*this).masm,
            cp_offset as i32,
            on_failure,
            true,
            CODE_GENERATOR_VISIT_CHARS,
            bounds_check_offset,
        );
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::Load2CurrentChars as u8 }>: visit(this: *mut Self) = Self::visit_load2_current_chars);

pub const CODE_GENERATOR_VISIT_CHARS: i32 = 2;

impl CodeGenerator {
    pub unsafe fn visit_load2_current_chars_unchecked(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            TupleI16,
            BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked,
            BytecodeOperandsLoad2CurrentCharsUnchecked,
            i16,
            { Bytecode::Load2CurrentCharsUnchecked as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked::CpOffset as i32 },
        >(this);
        let cp_offset = argument_tuple.parts().0;
        RegExpMacroAssembler::load_current_character_impl(
            (*this).masm,
            cp_offset as i32,
            std::ptr::null_mut::<Label>(),
            false,
            CODE_GENERATOR_VISIT_CHARS_2,
            CODE_GENERATOR_VISIT_CHARS_2,
        );
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::Load2CurrentCharsUnchecked as u8 }>: visit(this: *mut Self) = Self::visit_load2_current_chars_unchecked);

pub const CODE_GENERATOR_VISIT_CHARS_2: i32 = 2;

impl CodeGenerator {
    pub unsafe fn visit_load4_current_chars(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            i16,
            i32,
            BytecodeOperandNamesOperandLoad4CurrentChars,
            BytecodeOperandsLoad4CurrentChars,
            { Bytecode::Load4CurrentChars as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::BoundsCheckOffset as u8 },
            { BytecodeOperandNamesOperandLoad4CurrentChars::CpOffset as i32 },
            2,
            { BytecodeOperandNamesOperandLoad4CurrentChars::BoundsCheckOffset as i32 },
            4,
            { BytecodeOperandNamesOperandLoad4CurrentChars::OnFailure as i32 },
            8,
        >(this);
        let (cp_offset, bounds_check_offset, on_failure) = argument_tuple.parts();
        RegExpMacroAssembler::load_current_character_impl(
            (*this).masm,
            cp_offset as i32,
            on_failure,
            true,
            CODE_GENERATOR_VISIT_CHARS_3,
            bounds_check_offset,
        );
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::Load4CurrentChars as u8 }>: visit(this: *mut Self) = Self::visit_load4_current_chars);

pub const CODE_GENERATOR_VISIT_CHARS_3: i32 = 4;

impl CodeGenerator {
    pub unsafe fn visit_load4_current_chars_unchecked(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_3::<
            TupleI16,
            BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked,
            BytecodeOperandsLoad4CurrentCharsUnchecked,
            i16,
            { Bytecode::Load4CurrentCharsUnchecked as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked::CpOffset as i32 },
        >(this);
        let cp_offset = argument_tuple.parts().0;
        RegExpMacroAssembler::load_current_character_impl(
            (*this).masm,
            cp_offset as i32,
            std::ptr::null_mut::<Label>(),
            false,
            CODE_GENERATOR_VISIT_CHARS_4,
            CODE_GENERATOR_VISIT_CHARS_4,
        );
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::Load4CurrentCharsUnchecked as u8 }>: visit(this: *mut Self) = Self::visit_load4_current_chars_unchecked);

pub const CODE_GENERATOR_VISIT_CHARS_4: i32 = 4;

impl CodeGenerator {
    pub unsafe fn visit_check4_chars(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            TupleU32Label,
            BytecodeOperandNamesOperandCheck4Chars,
            BytecodeOperandsCheck4Chars,
            u32,
            { Bytecode::Check4Chars as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandNamesOperandCheck4Chars::Characters as i32 },
            4,
            { BytecodeOperandNamesOperandCheck4Chars::OnEqual as i32 },
            8,
        >(this);
        let (characters, on_equal) = argument_tuple.parts();
        RegExpMacroAssembler::check_character((*this).masm, characters, on_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::Check4Chars as u8 }>: visit(this: *mut Self) = Self::visit_check4_chars);

impl CodeGenerator {
    pub unsafe fn visit_check_not4_chars(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            TupleU32Label,
            BytecodeOperandNamesOperandCheckNot4Chars,
            BytecodeOperandsCheckNot4Chars,
            u32,
            { Bytecode::CheckNot4Chars as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandNamesOperandCheckNot4Chars::Characters as i32 },
            4,
            { BytecodeOperandNamesOperandCheckNot4Chars::OnNotEqual as i32 },
            8,
        >(this);
        let (characters, on_not_equal) = argument_tuple.parts();
        RegExpMacroAssembler::check_not_character((*this).masm, characters, on_not_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNot4Chars as u8 }>: visit(this: *mut Self) = Self::visit_check_not4_chars);

impl CodeGenerator {
    pub unsafe fn visit_and_check4_chars(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            u32,
            u32,
            BytecodeOperandNamesOperandAndCheck4Chars,
            BytecodeOperandsAndCheck4Chars,
            { Bytecode::AndCheck4Chars as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandNamesOperandAndCheck4Chars::Characters as i32 },
            4,
            { BytecodeOperandNamesOperandAndCheck4Chars::Mask as i32 },
            8,
            { BytecodeOperandNamesOperandAndCheck4Chars::OnEqual as i32 },
            12,
        >(this);
        let (characters, mask, on_equal) = argument_tuple.parts();
        RegExpMacroAssembler::check_character_after_and((*this).masm, characters, mask, on_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::AndCheck4Chars as u8 }>: visit(this: *mut Self) = Self::visit_and_check4_chars);

impl CodeGenerator {
    pub unsafe fn visit_and_check_not4_chars(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_2::<
            u32,
            u32,
            BytecodeOperandNamesOperandAndCheckNot4Chars,
            BytecodeOperandsAndCheckNot4Chars,
            { Bytecode::AndCheckNot4Chars as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandNamesOperandAndCheckNot4Chars::Characters as i32 },
            4,
            { BytecodeOperandNamesOperandAndCheckNot4Chars::Mask as i32 },
            8,
            { BytecodeOperandNamesOperandAndCheckNot4Chars::OnNotEqual as i32 },
            12,
        >(this);
        let (characters, mask, on_not_equal) = argument_tuple.parts();
        RegExpMacroAssembler::check_not_character_after_and((*this).masm, characters, mask, on_not_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::AndCheckNot4Chars as u8 }>: visit(this: *mut Self) = Self::visit_and_check_not4_chars);

impl CodeGenerator {
    pub unsafe fn visit_advance_cp_and_goto(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            TupleI16Label,
            BytecodeOperandNamesOperandAdvanceCpAndGoto,
            BytecodeOperandsAdvanceCpAndGoto,
            i16,
            { Bytecode::AdvanceCpAndGoto as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandNamesOperandAdvanceCpAndGoto::By as i32 },
            2,
            { BytecodeOperandNamesOperandAdvanceCpAndGoto::OnGoto as i32 },
            4,
        >(this);
        let (by, on_goto) = argument_tuple.parts();
        RegExpMacroAssembler::advance_current_position((*this).masm, by as i32);
        RegExpMacroAssembler::go_to((*this).masm, on_goto);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::AdvanceCpAndGoto as u8 }>: visit(this: *mut Self) = Self::visit_advance_cp_and_goto);

impl CodeGenerator {
    pub unsafe fn visit_check_not_back_ref(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            TupleU16Label,
            BytecodeOperandNamesOperandCheckNotBackRef,
            BytecodeOperandsCheckNotBackRef,
            u16,
            { Bytecode::CheckNotBackRef as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandCheckNotBackRef::StartReg as i32 },
            2,
            { BytecodeOperandNamesOperandCheckNotBackRef::OnNotEqual as i32 },
            4,
        >(this);
        let (start_reg, on_not_equal) = argument_tuple.parts();
        RegExpMacroAssembler::check_not_back_reference((*this).masm, start_reg as i32, false, on_not_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNotBackRef as u8 }>: visit(this: *mut Self) = Self::visit_check_not_back_ref);

impl CodeGenerator {
    pub unsafe fn visit_check_not_back_ref_no_case(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            TupleU16Label,
            BytecodeOperandNamesOperandCheckNotBackRefNoCase,
            BytecodeOperandsCheckNotBackRefNoCase,
            u16,
            { Bytecode::CheckNotBackRefNoCase as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandCheckNotBackRefNoCase::StartReg as i32 },
            2,
            { BytecodeOperandNamesOperandCheckNotBackRefNoCase::OnNotEqual as i32 },
            4,
        >(this);
        let (start_reg, on_not_equal) = argument_tuple.parts();
        RegExpMacroAssembler::check_not_back_reference_ignore_case(
            (*this).masm,
            start_reg as i32,
            false,
            false,
            on_not_equal,
        );
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNotBackRefNoCase as u8 }>: visit(this: *mut Self) = Self::visit_check_not_back_ref_no_case);

impl CodeGenerator {
    pub unsafe fn visit_check_not_back_ref_no_case_unicode(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            TupleU16Label,
            BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode,
            BytecodeOperandsCheckNotBackRefNoCaseUnicode,
            u16,
            { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode::StartReg as i32 },
            2,
            { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode::OnNotEqual as i32 },
            4,
        >(this);
        let (start_reg, on_not_equal) = argument_tuple.parts();
        RegExpMacroAssembler::check_not_back_reference_ignore_case(
            (*this).masm,
            start_reg as i32,
            false,
            true,
            on_not_equal,
        );
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNotBackRefNoCaseUnicode as u8 }>: visit(this: *mut Self) = Self::visit_check_not_back_ref_no_case_unicode);

impl CodeGenerator {
    pub unsafe fn visit_check_not_back_ref_backward(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            TupleU16Label,
            BytecodeOperandNamesOperandCheckNotBackRefBackward,
            BytecodeOperandsCheckNotBackRefBackward,
            u16,
            { Bytecode::CheckNotBackRefBackward as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandCheckNotBackRefBackward::StartReg as i32 },
            2,
            { BytecodeOperandNamesOperandCheckNotBackRefBackward::OnNotEqual as i32 },
            4,
        >(this);
        let (start_reg, on_not_equal) = argument_tuple.parts();
        RegExpMacroAssembler::check_not_back_reference((*this).masm, start_reg as i32, true, on_not_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNotBackRefBackward as u8 }>: visit(this: *mut Self) = Self::visit_check_not_back_ref_backward);

impl CodeGenerator {
    pub unsafe fn visit_check_not_back_ref_no_case_backward(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            TupleU16Label,
            BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward,
            BytecodeOperandsCheckNotBackRefNoCaseBackward,
            u16,
            { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward::StartReg as i32 },
            2,
            { BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward::OnNotEqual as i32 },
            4,
        >(this);
        let (start_reg, on_not_equal) = argument_tuple.parts();
        RegExpMacroAssembler::check_not_back_reference_ignore_case(
            (*this).masm,
            start_reg as i32,
            true,
            false,
            on_not_equal,
        );
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNotBackRefNoCaseBackward as u8 }>: visit(this: *mut Self) = Self::visit_check_not_back_ref_no_case_backward);

impl CodeGenerator {
    pub unsafe fn visit_check_not_back_ref_no_case_unicode_backward(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple::<
            TupleU16Label,
            BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward,
            BytecodeOperandsCheckNotBackRefNoCaseUnicodeBackward,
            u16,
            { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward::StartReg as i32 },
            2,
            { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward::OnNotEqual as i32 },
            4,
        >(this);
        let (start_reg, on_not_equal) = argument_tuple.parts();
        RegExpMacroAssembler::check_not_back_reference_ignore_case(
            (*this).masm,
            start_reg as i32,
            true,
            true,
            on_not_equal,
        );
        // Bytecodes generated by peephole optimization.
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 }>: visit(this: *mut Self) = Self::visit_check_not_back_ref_no_case_unicode_backward);

impl CodeGenerator {
    // Bytecodes generated by peephole optimization.

    pub unsafe fn visit_skip_until_bit_in_table(this: *mut Self) {
        // Bytecodes generated by peephole optimization.

        let mut argument_tuple = rt::room!(TupleI16I32U8);
        Self::get_argument_values_as_tuple_9(&raw mut argument_tuple, this);
        rt::local!(parts = TupleI16I32U8::construct_copy(&raw const argument_tuple));
        let cp_offset = &raw mut (*parts).__base.base___tuple_leaf.__value;
        let advance_by = &raw mut (*parts).__base.base___tuple_leaf_.__value;
        let table_data = &raw mut (*parts).__base.base___tuple_leaf__.__value;
        let bounds_check_offset = &raw mut (*parts).__base.base___tuple_leaf___.__value;
        let on_match = &raw mut (*parts).__base.base___tuple_leaf____.__value;
        let on_no_match = &raw mut (*parts).__base.base___tuple_leaf_____.__value;
        // Nibble table is optionally constructed if we use SIMD.
        let mut nibble_table = Handle::<ByteArray>::new();
        if RegExpMacroAssembler::dyn_skip_until_bit_in_table_use_simd((*this).masm, *advance_by as i32) {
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
        RegExpMacroAssembler::skip_until_bit_in_table(
            (*this).masm,
            *cp_offset as i32,
            table,
            nibble_table,
            *advance_by as i32,
            *bounds_check_offset,
            *on_match,
            *on_no_match,
        );
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::SkipUntilBitInTable as u8 }>: visit(this: *mut Self) = Self::visit_skip_until_bit_in_table);

impl CodeGenerator {
    pub unsafe fn visit_skip_until_char_and(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_6::<
            u32,
            BytecodeOperandNamesOperandSkipUntilCharAnd,
            BytecodeOperandsSkipUntilCharAnd,
            { Bytecode::SkipUntilCharAnd as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandNamesOperandSkipUntilCharAnd::CpOffset as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharAnd::AdvanceBy as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharAnd::Character as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharAnd::Mask as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharAnd::BoundsCheckOffset as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharAnd::OnMatch as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharAnd::OnNoMatch as i32 },
        >(this);
        let (cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match) =
            argument_tuple.parts();
        RegExpMacroAssembler::dyn_skip_until_char_and(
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

rt::forward!(CodeGenerator as Visit<{ Bytecode::SkipUntilCharAnd as u8 }>: visit(this: *mut Self) = Self::visit_skip_until_char_and);

impl CodeGenerator {
    pub unsafe fn visit_skip_until_char(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_10(this);
        let (cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match) = argument_tuple.parts();
        RegExpMacroAssembler::dyn_skip_until_char(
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

rt::forward!(CodeGenerator as Visit<{ Bytecode::SkipUntilChar as u8 }>: visit(this: *mut Self) = Self::visit_skip_until_char);

impl CodeGenerator {
    pub unsafe fn visit_skip_until_char_or_char(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_6::<
            u16,
            BytecodeOperandNamesOperandSkipUntilCharOrChar,
            BytecodeOperandsSkipUntilCharOrChar,
            { Bytecode::SkipUntilCharOrChar as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandNamesOperandSkipUntilCharOrChar::CpOffset as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharOrChar::AdvanceBy as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharOrChar::Char1 as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharOrChar::Char2 as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharOrChar::BoundsCheckOffset as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharOrChar::OnMatch as i32 },
            { BytecodeOperandNamesOperandSkipUntilCharOrChar::OnNoMatch as i32 },
        >(this);
        let (cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match) = argument_tuple.parts();
        RegExpMacroAssembler::dyn_skip_until_char_or_char(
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

rt::forward!(CodeGenerator as Visit<{ Bytecode::SkipUntilCharOrChar as u8 }>: visit(this: *mut Self) = Self::visit_skip_until_char_or_char);

impl CodeGenerator {
    pub unsafe fn visit_skip_until_gt_or_not_bit_in_table(this: *mut Self) {
        let mut argument_tuple = rt::room!(TupleI16U8);
        Self::get_argument_values_as_tuple_11(&raw mut argument_tuple, this);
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
        RegExpMacroAssembler::dyn_skip_until_gt_or_not_bit_in_table(
            (*this).masm,
            *cp_offset as i32,
            *advance_by as i32,
            *character as u32,
            table,
            *bounds_check_offset,
            *on_match,
            *on_no_match,
        );
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>: visit(this: *mut Self) = Self::visit_skip_until_gt_or_not_bit_in_table);

impl CodeGenerator {
    pub unsafe fn visit_skip_until_one_of_masked(this: *mut Self) {
        let argument_tuple = Self::get_argument_values_as_tuple_13(this);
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
        RegExpMacroAssembler::dyn_skip_until_one_of_masked(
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

rt::forward!(CodeGenerator as Visit<{ Bytecode::SkipUntilOneOfMasked as u8 }>: visit(this: *mut Self) = Self::visit_skip_until_one_of_masked);

impl CodeGenerator {
    pub unsafe fn visit_skip_until_one_of_masked3(this: *mut Self) {
        let mut argument_tuple = rt::room!(TupleI32_2<i16, ZoneVector<u8>, *mut Label>);
        Self::get_argument_values_as_tuple_12(&raw mut argument_tuple, this);
        rt::local!(parts = TupleI32_2::<i16, ZoneVector<u8>, *mut Label>::construct_copy(&raw const argument_tuple));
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
        if RegExpMacroAssembler::dyn_skip_until_one_of_masked3_use_simd((*this).masm, &raw const args)
            || RegExpMacroAssembler::dyn_skip_until_bit_in_table_use_simd((*this).masm, *bc0_advance_by as i32)
        {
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
        RegExpMacroAssembler::dyn_skip_until_one_of_masked3((*this).masm, &raw const args);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>: visit(this: *mut Self) = Self::visit_skip_until_one_of_masked3);

impl CodeGenerator {
    pub unsafe fn visit_break(this: *mut Self) {
        // TODO(437003349): Remove fallback. All bytecodes need to be implemented
        // from now on.
        if FlagValues::TRACE_REGEXP_ASSEMBLER.to_bool() {
            ostream::shl(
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

rt::forward!(CodeGenerator as Visit<{ Bytecode::Break as u8 }>: visit(this: *mut Self) = Self::visit_break);

impl CodeGenerator {
    /// Visit all bytecodes before any code is emmited.
    /// Allocates labels for all jump targets to support forward jumps.
    pub unsafe fn pre_visit_bytecodes(this: *mut Self) {
        let mut no_gc = DisallowGarbageCollection::new();
        BytecodeIterator::for_each_bytecode(
            &raw mut (*this).iter,
            &mut CodeGeneratorPreVisitBytecodesClosure { this_: this, no_gc: &raw mut no_gc },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorPreVisitBytecodesClosure {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl CodeGeneratorPreVisitBytecodesClosure {
    #[inline]
    pub unsafe fn call<const BC: u8, T: Copy, U: Copy, const N: i32, const M: i32, const K: i32, const L: i32>(
        this: *const Self,
    ) where
        T: ForEachOperandOfType<BC, *mut CodeGeneratorPreVisitBytecodesClosure_2<BC>, U, N, M, K, L>,
    {
        let mut ensure_label =
            CodeGeneratorPreVisitBytecodesClosure_2::<BC> { this_: (*this).this_, no_gc: (*this).no_gc };
        <T as ForEachOperandOfType<BC, *mut CodeGeneratorPreVisitBytecodesClosure_2<BC>, U, N, M, K, L>>::for_each_operand_of_type(&raw mut ensure_label);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorPreVisitBytecodesClosure_2<const BC: u8> {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl<const BC: u8> CodeGeneratorPreVisitBytecodesClosure_2<BC> {
    #[inline]
    pub unsafe fn call<T: Copy, const OPERAND: i32, const N: i32>(this: *const Self)
    where
        T: Get<u32, OPERAND, N>,
    {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter) as *const u8;
        let offset = <T as Get<u32, OPERAND, N>>::get(pc, *(*this).no_gc);
        check_lt_2!(
            offset,
            *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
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

impl CodeGeneratorPreVisitBytecodesClosure_2<{ Bytecode::PushBacktrack as u8 }> {
    #[inline]
    pub unsafe fn call_label(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter) as *const u8;
        let offset = BytecodeOperandsBase1::<
            { Bytecode::PushBacktrack as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(pc, *(*this).no_gc);
        check_lt_2!(
            offset,
            *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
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

pub trait ForEachOperandOfType<const BC: u8, Func, T, const N: i32, const M: i32, const K: i32, const L: i32>:
    Sized
{
    unsafe fn for_each_operand_of_type(f: Func);
}

pub trait Get<T, const OP: i32, const N: i32>: Sized {
    unsafe fn get(pc: *const u8, no_gc: DisallowGarbageCollection) -> T;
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
                    RegExpMacroAssembler::dyn_bind_jump_target(
                        (*this).masm,
                        (*this).labels.offset(BytecodeIterator::current_offset(&raw const (*this).iter) as isize),
                    );
                } else {
                    RegExpMacroAssembler::bind(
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

pub trait Visit<const BC: u8>: Sized {
    unsafe fn visit(this: *mut CodeGenerator);
}

impl CodeGenerator {
    pub unsafe fn get_label(this: *const Self, offset: u32) -> *mut Label { (*this).labels.offset(offset as isize) }

    pub unsafe fn native_masm(this: *mut Self) -> *mut MacroAssembler {
        let masm = RegExpMacroAssembler::masm((*this).masm);
        masm
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/regexp/regexp_code_generator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
