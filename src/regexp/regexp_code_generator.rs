// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-code-generator.cc, src/regexp/regexp-code-generator.h

use std::marker::PhantomData;
use crate::imports::cout;
use crate::lib::ostream::print_str;
use crate::lib::tuple::{
    TupleBytecodeOperandNamesOperand, TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable, TupleBytecodeOperandNamesOperandCpOffset,
    TupleBytecodeOperandNamesOperandCpOffsetTable, TupleBytecodeOperandNamesOperandIntegralConstant,
    TupleBytecodeOperandNamesOperand_2, TupleI16I32U16_2, TupleI16I32U8, TupleI16U32Label, TupleI16U8, TupleI32,
    TupleImplBytecodeOperandNamesOperand, TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable, TupleImplBytecodeOperandNamesOperandCpOffset,
    TupleImplBytecodeOperandNamesOperandCpOffsetTable, TupleImplBytecodeOperandNamesOperand_2,
    TupleImplUsizeBytecodeOperandNamesOperand, TupleU32, apply_2, apply_6, apply_7,
    apply_get_argument_values_as_tuple_closure, apply_get_argument_values_as_tuple_closure_2,
    apply_move_bytecode_operand_names_operand, apply_move_bytecode_operand_names_operand_2,
    apply_move_bytecode_operand_names_operand_3, make_tuple_with_12_args, make_tuple_with_2_args,
    make_tuple_with_3_args, make_tuple_with_4_args, make_tuple_with_6_args, make_tuple_with_7_args,
    make_tuple_with_arg, tuple, tuple_1, tuple_4, tuple_7,
};
use crate::lib::type_traits::{CallWithOps_2, integral_constant};
use crate::src::base::flags::Flags;
use crate::src::base::iterator::New;
use crate::src::base::logging::{check_lt, unreachable};
use crate::src::codegen::label::Label;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationAlignment, AllocationType, BITS_PER_BYTE};
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::copies::lib::tuple::{
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantIntegralConstant,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual, TupleI16, TupleI16Label,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantUsize,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual, TupleLabelU8,
    TupleStandardCharacterSetLabel, TupleU16, TupleU16I16, TupleU16I32, TupleU16Label, TupleU16StackCheckFlag,
    TupleU16U16, apply_bytecode_operand_names_operand, apply_bytecode_operand_names_operand_2,
    apply_bytecode_operand_names_operand_3, apply_bytecode_operand_names_operand_4, make_tuple_label_ptr,
    make_tuple_u16, make_tuple_u8_i16, make_tuple_u8_label,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::objects::casting::checked_cast_heap_object_direct_handle;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_primitive_array::{ByteArray, TrustedByteArray};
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
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::NewWithScopesClosure;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator {
    pub isolate: Ptr<Isolate>,
    pub zone: Zone,
    pub masm: Ptr<RegExpMacroAssembler>,
    pub bytecode: DirectHandle<TrustedByteArray>,
    pub iter: BytecodeIterator,
    /// Zone allocated Array of Labels for each offset. Access is only valid for
    /// offsets that are jump targets (indicated by jump_targets).
    pub labels: Ptr<Label>,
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
    pub unsafe fn destroy(&self) {
        self.iter.destroy();
        self.zone.destroy();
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
    pub unsafe fn from_error(err: Error) -> Self { Self { error: err, code: DirectHandle::new() } }
}

impl rt::Destroy for CodeGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeGenerator) { CodeGenerator::destroy(&*this) }
}

impl CodeGenerator {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        masm: Ptr<RegExpMacroAssembler>,
        bytecode: DirectHandle<TrustedByteArray>,
    ) {
        self.m().isolate = isolate;
        self.zone.construct(self.isolate.allocator(), c"CodeGenerator".p());
        self.m().masm = masm;
        self.m().bytecode = bytecode;
        self.iter.construct(self.bytecode);
        self.m().labels =
            self.zone.allocate_array::<Label>(*Ptr::to(&mut self.bytecode.ulength()).value_move() as usize);
        self.jump_targets
            .construct_with_length(*Ptr::to(&mut self.bytecode.ulength()).value_move() as i32, self.zone.p());
        self.indirect_jump_targets
            .construct_with_length(*Ptr::to(&mut self.bytecode.ulength()).value_move() as i32, self.zone.p());
        self.m().has_unsupported_bytecode = false;
    }

    pub unsafe fn assemble(
        &self,
        re_data: DirectHandle<RegExpData>,
        flags: Flags<i32, i32, i32>,
    ) -> CodeGeneratorResult {
        self.pre_visit_bytecodes();
        self.iter.reset();
        self.visit_bytecodes();
        if self.has_unsupported_bytecode {
            return CodeGeneratorResult::unsupported_bytecode();
        }
        let code = checked_cast_heap_object_direct_handle(self.masm.get_code(re_data, flags));
        CodeGeneratorResult::new(code)
    }
}

pub trait GetWithBytecode<T, const OP: i32, const N: i32>: Sized {
    unsafe fn get(bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: Ptr<Zone>) -> T;
}

pub trait GetWithBytecode_2<const OP: i32>: Sized {
    unsafe fn get(ret: Ptr<ZoneVector<u8>>, bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: Ptr<Zone>);
}

impl CodeGenerator {
    /// Returns the value for |operand_id| of the current bytecode in the format
    /// expected by the macro assembler.
    /// E.g. converts an uint32_t bytecode offset to a Label*.
    pub unsafe fn get_argument_value<const OPERAND: i32, T: Copy, U: Copy, const N: i32>(&self) -> T
    where
        U: GetWithBytecode<T, OPERAND, N>,
    {
        let value =
            <U as GetWithBytecode<T, OPERAND, N>>::get(self.bytecode, self.iter.current_offset() as i32, self.zone.p());
        // If the operand is a jump_target, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn get_argument_value_2<const OPERAND: i32, T: Copy, const N: i32>(&self) -> Ptr<Label>
    where
        T: GetWithBytecode<u32, OPERAND, N>,
    {
        let value = <T as GetWithBytecode<u32, OPERAND, N>>::get(
            self.bytecode,
            self.iter.current_offset() as i32,
            self.zone.p(),
        );
        // If the operand is a jump_target, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        self.get_label(value)
    }

    pub unsafe fn get_argument_value_table<const OPERAND: i32, T: Copy>(&self, ret: Ptr<ZoneVector<u8>>)
    where
        T: GetWithBytecode_2<OPERAND>,
    {
        rt::local!(ZoneVector<u8>, mut value = <T as GetWithBytecode_2<OPERAND>>::get(self.bytecode, self.iter.current_offset() as i32, self.zone.p()));
        // If the operand is a jump_target, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        ret.construct_move(value.p());
    }

    /// Returns all the argument values of the current bytecode as a tuple.
    pub unsafe fn get_argument_values_as_tuple<
        Operands: Copy,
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
        &self,
    ) -> T
    where
        T: New<V, Ptr<Label>, V, Ptr<Label>>,
    {
        let filtered_ops =
            TupleBytecodeOperandNamesOperandIntegralConstant::<integral_constant<U>, integral_constant<U>> {
                __base: TupleImplBytecodeOperandNamesOperand::<integral_constant<U>, integral_constant<U>> {
                    _empty: 0,
                    _of: PhantomData,
                },
                _of: PhantomData,
            };
        apply_2::<
            GetArgumentValuesAsTupleClosure<Operands>,
            Ptr<TupleBytecodeOperandNamesOperandIntegralConstant<integral_constant<U>, integral_constant<U>>>,
            Ptr<GetArgumentValuesAsTupleClosure<Operands>>,
            _,
            _,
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
            Ptr::to(&mut GetArgumentValuesAsTupleClosure::<Operands> { this_: self.p(), _of: PhantomData }),
            filtered_ops.p(),
        )
    }

    pub unsafe fn get_argument_values_as_tuple_2<
        Operands: Copy,
        T: Copy,
        U: Copy,
        const N: u8,
        const M: u8,
        const K: i32,
    >(
        &self,
    ) -> T
    where
        GetArgumentValuesAsTupleClosure<Operands>: CallWithOps_2<U, T, integral_constant<U>, N, M, K>,
    {
        let filtered_ops = TupleBytecodeOperandNamesOperand_2::<integral_constant<U>> {
            __base: TupleImplUsizeBytecodeOperandNamesOperand::<integral_constant<U>> { _empty: 0, _of: PhantomData },
            _of: PhantomData,
        };
        apply_7::<_, Ptr<GetArgumentValuesAsTupleClosure<Operands>>, _, _, _, _, N, M, K>(
            Ptr::to(&mut GetArgumentValuesAsTupleClosure::<Operands> { this_: self.p(), _of: PhantomData }),
            filtered_ops.p(),
        )
    }

    pub unsafe fn get_argument_values_as_tuple_4<
        Operands: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        const N: u8,
        const M: u8,
        const K: i32,
        const L: i32,
    >(
        &self,
    ) -> T
    where
        T: New<u16, V, u16, V>,
    {
        let filtered_ops =
            TupleBytecodeOperandNamesOperandIntegralConstant::<integral_constant<U>, integral_constant<U>> {
                __base: TupleImplBytecodeOperandNamesOperand::<integral_constant<U>, integral_constant<U>> {
                    _empty: 0,
                    _of: PhantomData,
                },
                _of: PhantomData,
            };
        apply_get_argument_values_as_tuple_closure_2::<_, _, _, V, N, M, K, L>(
            Ptr::to(&mut GetArgumentValuesAsTupleClosure::<Operands> { this_: self.p(), _of: PhantomData }),
            filtered_ops.p(),
        )
    }

    pub unsafe fn get_argument_values_as_tuple_3<
        Operands: Copy,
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
        &self,
    ) -> tuple<T, U, Ptr<Label>> {
        let filtered_ops =
            TupleBytecodeOperandNamesOperand::<integral_constant<V>, integral_constant<V>, integral_constant<V>> {
                __base: TupleImplBytecodeOperandNamesOperand_2::<
                    integral_constant<V>,
                    integral_constant<V>,
                    integral_constant<V>,
                > {
                    _empty: 0,
                    _of: PhantomData,
                },
                _of: PhantomData,
            };
        apply_get_argument_values_as_tuple_closure::<_, _, _, _, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5>(
            Ptr::to(&mut GetArgumentValuesAsTupleClosure::<Operands> { this_: self.p(), _of: PhantomData }),
            filtered_ops.p(),
        )
    }

    pub unsafe fn get_argument_values_as_tuple_5<
        Operands: Copy,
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
        &self,
    ) -> tuple_7<i16, i16, u16, T, i32, Ptr<Label>, Ptr<Label>> {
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
                _of: PhantomData,
            },
            _of: PhantomData,
        };
        apply_move_bytecode_operand_names_operand::<_, _, _, _, _, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5>(
            Ptr::to(&mut GetArgumentValuesAsTupleClosure::<Operands> { this_: self.p(), _of: PhantomData }),
            filtered_ops.p(),
        )
    }

    pub unsafe fn get_argument_values_as_tuple_6(&self, ret: Ptr<TupleLabelU8>) {
        let filtered_ops = TupleBytecodeOperandNamesOperandIntegralConstant::<
            integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
            integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        > {
            __base: TupleImplBytecodeOperandNamesOperand::<
                integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
            > {
                _empty: 0,
                _of: PhantomData,
            },
            _of: PhantomData,
        };
        apply_bytecode_operand_names_operand(
            ret,
            Ptr::to(&mut GetArgumentValuesAsTupleClosure::<BytecodeOperandsCheckBitInTable> {
                this_: self.p(),
                _of: PhantomData,
            }),
            filtered_ops.p(),
        );
    }

    pub unsafe fn get_argument_values_as_tuple_7(&self) -> tuple_4<u16, u16, u16, Ptr<Label>> {
        let filtered_ops = TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual {
            __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual { _empty: 0 },
        };
        apply_6::<_, _, Ptr<GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckNotCharacterAfterMinusAnd>>, _, _, _, _>(
            Ptr::to(&mut GetArgumentValuesAsTupleClosure::<BytecodeOperandsCheckNotCharacterAfterMinusAnd> {
                this_: self.p(),
                _of: PhantomData,
            }),
            filtered_ops.p(),
        )
    }

    pub unsafe fn get_argument_values_as_tuple_8(&self, ret: Ptr<TupleI16I32U8>) {
        let filtered_ops = TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable {
            __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable {
                _empty: 0,
                _of: PhantomData,
            },
            _of: PhantomData,
        };
        apply_bytecode_operand_names_operand_2(
            ret,
            Ptr::to(&mut GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilBitInTable> {
                this_: self.p(),
                _of: PhantomData,
            }),
            filtered_ops.p(),
        );
    }

    pub unsafe fn get_argument_values_as_tuple_9(&self) -> TupleI16I32U16_2 {
        let filtered_ops = TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter {
            __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter {
                _empty: 0,
                _of: PhantomData,
            },
            _of: PhantomData,
        };
        apply_move_bytecode_operand_names_operand_2(
            Ptr::to(&mut GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilChar> {
                this_: self.p(),
                _of: PhantomData,
            }),
            filtered_ops.p(),
        )
    }

    pub unsafe fn get_argument_values_as_tuple_10(&self, ret: Ptr<TupleI16U8>) {
        let filtered_ops = TupleBytecodeOperandNamesOperandCpOffsetTable {
            __base: TupleImplBytecodeOperandNamesOperandCpOffsetTable { _empty: 0, _of: PhantomData },
            _of: PhantomData,
        };
        apply_bytecode_operand_names_operand_3(
            ret,
            Ptr::to(&mut GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilGtOrNotBitInTable> {
                this_: self.p(),
                _of: PhantomData,
            }),
            filtered_ops.p(),
        );
    }

    pub unsafe fn get_argument_values_as_tuple_11(&self, ret: Ptr<TupleI32<i16, ZoneVector<u8>, Ptr<Label>>>) {
        let filtered_ops = TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantIntegralConstant { __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand { _empty: 0 } };
        apply_bytecode_operand_names_operand_4(
            ret,
            Ptr::to(&mut GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilOneOfMasked3> {
                this_: self.p(),
                _of: PhantomData,
            }),
            filtered_ops.p(),
        );
    }

    pub unsafe fn get_argument_values_as_tuple_12(&self) -> TupleI16U32Label {
        let filtered_ops = TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant {
            __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantUsize { _empty: 0 },
        };
        apply_move_bytecode_operand_names_operand_3(
            Ptr::to(&mut GetArgumentValuesAsTupleClosure::<BytecodeOperandsSkipUntilOneOfMasked> {
                this_: self.p(),
                _of: PhantomData,
            }),
            filtered_ops.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetArgumentValuesAsTupleClosure<Operands> {
    pub this_: Ptr<CodeGenerator>,
    pub _of: PhantomData<Operands>,
}

impl<Operands: Copy> GetArgumentValuesAsTupleClosure<Operands> {
    #[inline]
    pub unsafe fn call_with_2_ops<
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
        &self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
    ) -> U
    where
        U: New<V, Ptr<Label>, V, Ptr<Label>>,
    {
        make_tuple_with_2_args::<V, Ptr<Label>, _, _, _>(self.this_.get_argument_value::<K, V, BytecodeOperandsBase<N, M, { BytecodeOperandType::JumpTarget as u8 }>, L>(), self.this_.get_argument_value_2::<N2, BytecodeOperandsBase<N, M, { BytecodeOperandType::JumpTarget as u8 }>, N2_2>())
    }

    #[inline]
    pub unsafe fn call_with_ops<T: Copy, U: Copy, V: Copy, const N: u8, const M: u8, const K: i32>(
        &self,
        ops: integral_constant<T>,
    ) -> U
    where
        U: NewWithScopesClosure<V, V>,
    {
        make_tuple_with_arg::<V, _, _>(self.this_.get_argument_value::<K, V, BytecodeOperandsBase1<N, M>, 2>())
    }

    #[inline]
    pub unsafe fn call_with_2_ops_bytecode_operand_names_operand<
        T: Copy,
        U: Copy,
        V: Copy,
        const N: u8,
        const M: u8,
        const K: i32,
        const L: i32,
    >(
        &self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
    ) -> U
    where
        U: New<u16, V, u16, V>,
    {
        make_tuple_with_2_args::<u16, V, _, _, _>(
            self.this_
                .get_argument_value::<K, u16, BytecodeOperandsBase<N, { BytecodeOperandType::Register as u8 }, M>, 2>(),
            self.this_
                .get_argument_value::<L, V, BytecodeOperandsBase<N, { BytecodeOperandType::Register as u8 }, M>, 4>(),
        )
    }

    #[inline]
    pub unsafe fn call_with_3_ops<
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
        &self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
    ) -> tuple<U, V, Ptr<Label>> {
        make_tuple_with_3_args(
            self.this_.get_argument_value::<L, U, BytecodeOperandsBaseJumpTarget<N, M, K>, N2>(),
            self.this_.get_argument_value::<N2_2, V, BytecodeOperandsBaseJumpTarget<N, M, K>, N2_3>(),
            self.this_.get_argument_value_2::<N2_4, BytecodeOperandsBaseJumpTarget<N, M, K>, N2_5>(),
        )
    }

    #[inline]
    pub unsafe fn call_with_ops_2<T: Copy, const N: u8, const M: i32>(
        &self,
        ops: integral_constant<T>,
    ) -> tuple_1<Ptr<Label>> {
        make_tuple_with_arg::<Ptr<Label>, _, _>(
            self.this_
                .get_argument_value_2::<M, BytecodeOperandsBase1<N, { BytecodeOperandType::JumpTarget as u8 }>, 4>(),
        )
    }

    #[inline]
    pub unsafe fn call_with_7_ops<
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
        &self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
        ops_4: integral_constant<T>,
        ops_5: integral_constant<T>,
        ops_6: integral_constant<T>,
        ops_7: integral_constant<T>,
    ) -> tuple_7<i16, i16, u16, U, i32, Ptr<Label>, Ptr<Label>> {
        make_tuple_with_7_args(
            self.this_.get_argument_value::<K, i16, BytecodeOperandsBaseChar<N, M>, 2>(),
            self.this_.get_argument_value::<L, i16, BytecodeOperandsBaseChar<N, M>, 4>(),
            self.this_.get_argument_value::<N2, u16, BytecodeOperandsBaseChar<N, M>, 6>(),
            self.this_.get_argument_value::<N2_2, U, BytecodeOperandsBaseChar<N, M>, 8>(),
            self.this_.get_argument_value::<N2_3, i32, BytecodeOperandsBaseChar<N, M>, 12>(),
            self.this_.get_argument_value_2::<N2_4, BytecodeOperandsBaseChar<N, M>, 16>(),
            self.this_.get_argument_value_2::<N2_5, BytecodeOperandsBaseChar<N, M>, 20>(),
        )
    }
}

impl GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckBitInTable> {
    #[inline]
    pub unsafe fn call_with_2_ops_bytecode_operands(
        &self,
        ret: Ptr<TupleLabelU8>,
        ops: integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
    ) {
        let mut t = rt::room!(ZoneVector<u8>);
        make_tuple_label_ptr(ret, self.this_.get_argument_value_2::<{ BytecodeOperandNamesOperandCheckBitInTable::OnBitSet as i32 }, BytecodeOperandsBase<{ Bytecode::CheckBitInTable as u8 }, { BytecodeOperandType::JumpTarget as u8 }, { BytecodeOperandType::BitTable as u8 }>, 4>(), {
            self.this_.get_argument_value_table::<{ BytecodeOperandNamesOperandCheckBitInTable::Table as i32 }, BytecodeOperandsBase<{ Bytecode::CheckBitInTable as u8 }, { BytecodeOperandType::JumpTarget as u8 }, { BytecodeOperandType::BitTable as u8 }>>(t.p());
            t.p()
        });
    }
}

impl GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckNotCharacterAfterMinusAnd> {
    #[inline]
    pub unsafe fn call_with_4_ops(
        &self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_4: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    ) -> tuple_4<u16, u16, u16, Ptr<Label>> {
        make_tuple_with_4_args(self.this_.get_argument_value::<{ BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::Character as i32 }, u16, BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd, 2>(), self.this_.get_argument_value::<{ BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::Minus as i32 }, u16, BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd, 4>(), self.this_.get_argument_value::<{ BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::Mask as i32 }, u16, BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd, 6>(), self.this_.get_argument_value_2::<{ BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::OnNotEqual as i32 }, BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd, 8>())
    }
}

impl GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilBitInTable> {
    #[inline]
    pub unsafe fn call_with_6_ops(
        &self,
        ret: Ptr<TupleI16I32U8>,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    ) {
        let mut t = rt::room!(ZoneVector<u8>);
        make_tuple_u8_label(ret, self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilBitInTable::CpOffset as i32 }, i16, BytecodeOperandsBase_2<{ Bytecode::SkipUntilBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>, 2>(), self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilBitInTable::AdvanceBy as i32 }, i16, BytecodeOperandsBase_2<{ Bytecode::SkipUntilBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>, 4>(), {
            self.this_.get_argument_value_table::<{ BytecodeOperandNamesOperandSkipUntilBitInTable::Table as i32 }, BytecodeOperandsBase_2<{ Bytecode::SkipUntilBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>>(t.p());
            t.p()
        }, Ptr::to(&mut self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilBitInTable::BoundsCheckOffset as i32 }, i32, BytecodeOperandsBase_2<{ Bytecode::SkipUntilBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>, 24>()), Ptr::to(&mut self.this_.get_argument_value_2::<{ BytecodeOperandNamesOperandSkipUntilBitInTable::OnMatch as i32 }, BytecodeOperandsBase_2<{ Bytecode::SkipUntilBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>, 28>()), Ptr::to(&mut self.this_.get_argument_value_2::<{ BytecodeOperandNamesOperandSkipUntilBitInTable::OnNoMatch as i32 }, BytecodeOperandsBase_2<{ Bytecode::SkipUntilBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>, 32>()));
    }
}

impl GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilChar> {
    #[inline]
    pub unsafe fn call_with_6_ops(
        &self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
    ) -> TupleI16I32U16_2 {
        make_tuple_with_6_args(self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilChar::CpOffset as i32 }, i16, BytecodeOperandsBase_2<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>, 2>(), self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilChar::AdvanceBy as i32 }, i16, BytecodeOperandsBase_2<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>, 4>(), self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilChar::Character as i32 }, u16, BytecodeOperandsBase_2<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>, 6>(), self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilChar::BoundsCheckOffset as i32 }, i32, BytecodeOperandsBase_2<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>, 8>(), self.this_.get_argument_value_2::<{ BytecodeOperandNamesOperandSkipUntilChar::OnMatch as i32 }, BytecodeOperandsBase_2<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>, 12>(), self.this_.get_argument_value_2::<{ BytecodeOperandNamesOperandSkipUntilChar::OnNoMatch as i32 }, BytecodeOperandsBase_2<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>, 16>())
    }
}

impl GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilGtOrNotBitInTable> {
    #[inline]
    pub unsafe fn call_with_7_ops_bytecode_operands(
        &self,
        ret: Ptr<TupleI16U8>,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    ) {
        let mut t = rt::room!(ZoneVector<u8>);
        make_tuple_u16(ret, self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::CpOffset as i32 }, i16, BytecodeOperandsBaseChar<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>, 2>(), self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::AdvanceBy as i32 }, i16, BytecodeOperandsBaseChar<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>, 4>(), self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::Character as i32 }, u16, BytecodeOperandsBaseChar<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>, 6>(), {
            self.this_.get_argument_value_table::<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::Table as i32 }, BytecodeOperandsBaseChar<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>>(t.p());
            t.p()
        }, Ptr::to(&mut self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::BoundsCheckOffset as i32 }, i32, BytecodeOperandsBaseChar<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>, 24>()), Ptr::to(&mut self.this_.get_argument_value_2::<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::OnMatch as i32 }, BytecodeOperandsBaseChar<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>, 28>()), Ptr::to(&mut self.this_.get_argument_value_2::<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::OnNoMatch as i32 }, BytecodeOperandsBaseChar<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>, 32>()));
    }
}

impl GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked3> {
    #[inline]
    pub unsafe fn call_with_20_ops(
        &self,
        ret: Ptr<TupleI32<i16, ZoneVector<u8>, Ptr<Label>>>,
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
        let mut t = rt::room!(ZoneVector<u8>);
        make_tuple_u8_i16(ret, self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc0CpOffset as i32 }, i16, BytecodeOperandsBaseBitTable, 2>(), self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc0AdvanceBy as i32 }, i16, BytecodeOperandsBaseBitTable, 4>(), {
            self.this_.get_argument_value_table::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc0Table as i32 }, BytecodeOperandsBaseBitTable>(t.p());
            t.p()
        }, Ptr::to(&mut self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc1BoundsCheckOffset as i32 }, i32, BytecodeOperandsBaseBitTable, 24>()), Ptr::to(&mut self.this_.get_argument_value_2::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc1OnFailure as i32 }, BytecodeOperandsBaseBitTable, 28>()), Ptr::to(&mut self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc1CpOffset as i32 }, i16, BytecodeOperandsBaseBitTable, 32>()), Ptr::to(&mut self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc2Characters as i32 }, u32, BytecodeOperandsBaseBitTable, 36>()), Ptr::to(&mut self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc2Mask as i32 }, u32, BytecodeOperandsBaseBitTable, 40>()), Ptr::to(&mut self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc3By as i32 }, i16, BytecodeOperandsBaseBitTable, 44>()), Ptr::to(&mut self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc4BoundsCheckOffset as i32 }, i32, BytecodeOperandsBaseBitTable, 48>()), Ptr::to(&mut self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc4CpOffset as i32 }, i16, BytecodeOperandsBaseBitTable, 52>()), Ptr::to(&mut self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc5Characters as i32 }, u32, BytecodeOperandsBaseBitTable, 56>()), Ptr::to(&mut self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc5Mask as i32 }, u32, BytecodeOperandsBaseBitTable, 60>()), Ptr::to(&mut self.this_.get_argument_value_2::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc5OnEqual as i32 }, BytecodeOperandsBaseBitTable, 64>()), Ptr::to(&mut self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc6Characters as i32 }, u32, BytecodeOperandsBaseBitTable, 68>()), Ptr::to(&mut self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc6Mask as i32 }, u32, BytecodeOperandsBaseBitTable, 72>()), Ptr::to(&mut self.this_.get_argument_value_2::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc6OnEqual as i32 }, BytecodeOperandsBaseBitTable, 76>()), Ptr::to(&mut self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc7Characters as i32 }, u32, BytecodeOperandsBaseBitTable, 80>()), Ptr::to(&mut self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc7Mask as i32 }, u32, BytecodeOperandsBaseBitTable, 84>()), Ptr::to(&mut self.this_.get_argument_value_2::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::FallthroughJumpTarget as i32 }, BytecodeOperandsBaseBitTable, 88>()));
    }
}

impl GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked> {
    #[inline]
    pub unsafe fn call_with_12_ops(
        &self,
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
        make_tuple_with_12_args(self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked::CpOffset as i32 }, i16, BytecodeOperandsBaseUint32, 2>(), self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked::AdvanceBy as i32 }, i16, BytecodeOperandsBaseUint32, 4>(), self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked::BothChars as i32 }, u32, BytecodeOperandsBaseUint32, 8>(), self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked::BothMask as i32 }, u32, BytecodeOperandsBaseUint32, 12>(), self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked::MaxOffset as i32 }, i32, BytecodeOperandsBaseUint32, 16>(), self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked::Chars1 as i32 }, u32, BytecodeOperandsBaseUint32, 20>(), self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked::Mask1 as i32 }, u32, BytecodeOperandsBaseUint32, 24>(), self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked::Chars2 as i32 }, u32, BytecodeOperandsBaseUint32, 28>(), self.this_.get_argument_value::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked::Mask2 as i32 }, u32, BytecodeOperandsBaseUint32, 32>(), self.this_.get_argument_value_2::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked::OnMatch1 as i32 }, BytecodeOperandsBaseUint32, 36>(), self.this_.get_argument_value_2::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked::OnMatch2 as i32 }, BytecodeOperandsBaseUint32, 40>(), self.this_.get_argument_value_2::<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked::OnFailure as i32 }, BytecodeOperandsBaseUint32, 44>())
    }
}

impl<T: Copy, U: Copy, const N: u8, const M: u8, const K: i32> CallWithOps_2<T, TupleI16, integral_constant<T>, N, M, K>
    for GetArgumentValuesAsTupleClosure<U>
{
    #[inline(always)]
    unsafe fn call(&self, ops: integral_constant<T>) -> TupleI16 {
        GetArgumentValuesAsTupleClosure::<U>::call_with_ops::<T, TupleI16, i16, N, M, K>(self, ops)
    }
}

impl<T: Copy, U: Copy, const N: u8, const M: i32> CallWithOps_2<T, TupleU16, integral_constant<T>, N, 0, M>
    for GetArgumentValuesAsTupleClosure<U>
{
    #[inline(always)]
    unsafe fn call(&self, ops: integral_constant<T>) -> TupleU16 {
        GetArgumentValuesAsTupleClosure::<U>::call_with_ops::<
            T,
            TupleU16,
            u16,
            N,
            { BytecodeOperandType::Register as u8 },
            M,
        >(self, ops)
    }
}

impl<T: Copy, Operands: Copy, const N: u8, const M: i32>
    CallWithOps_2<T, tuple_1<Ptr<Label>>, integral_constant<T>, N, 0, M> for GetArgumentValuesAsTupleClosure<Operands>
{
    #[inline(always)]
    unsafe fn call(&self, ops: integral_constant<T>) -> tuple_1<Ptr<Label>> {
        GetArgumentValuesAsTupleClosure::<Operands>::call_with_ops_2::<T, N, M>(self, ops)
    }
}

impl CodeGenerator {
    pub unsafe fn visit(&self) { self.masm.push_current_position(); }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::PushCurrentPosition as u8 }>: visit(&self) = Self::visit);

impl CodeGenerator {
    pub unsafe fn visit_push_backtrack(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_2::<BytecodeOperandsPushBacktrack, tuple_1<Ptr<Label>>, BytecodeOperandNamesOperandPushBacktrack, { Bytecode::PushBacktrack as u8 }, _, { BytecodeOperandNamesOperandPushBacktrack::Label as i32 }>();
        let label = argument_tuple.parts().0;
        self.masm.push_backtrack(label);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::PushBacktrack as u8 }>: visit(&self) = Self::visit_push_backtrack);

impl CodeGenerator {
    pub unsafe fn visit_write_current_position_to_register(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_4::<BytecodeOperandsWriteCurrentPositionToRegister, TupleU16I16, BytecodeOperandNamesOperandWriteCurrentPositionToRegister, i16, { Bytecode::WriteCurrentPositionToRegister as u8 }, { BytecodeOperandType::Offset as u8 }, { BytecodeOperandNamesOperandWriteCurrentPositionToRegister::RegisterIndex as i32 }, { BytecodeOperandNamesOperandWriteCurrentPositionToRegister::CpOffset as i32 }>();
        let (register_index, cp_offset) = argument_tuple.parts();
        self.masm.write_current_position_to_register(register_index as i32, cp_offset as i32);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::WriteCurrentPositionToRegister as u8 }>: visit(&self) = Self::visit_write_current_position_to_register);

impl CodeGenerator {
    pub unsafe fn visit_read_current_position_from_register(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_2::<BytecodeOperandsReadCurrentPositionFromRegister, TupleU16, BytecodeOperandNamesOperandReadCurrentPositionFromRegister, { Bytecode::ReadCurrentPositionFromRegister as u8 }, _, { BytecodeOperandNamesOperandReadCurrentPositionFromRegister::RegisterIndex as i32 }>();
        let register_index = argument_tuple.parts().0;
        self.masm.read_current_position_from_register(register_index as i32);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::ReadCurrentPositionFromRegister as u8 }>: visit(&self) = Self::visit_read_current_position_from_register);

impl CodeGenerator {
    pub unsafe fn visit_write_stack_pointer_to_register(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_2::<BytecodeOperandsWriteStackPointerToRegister, TupleU16, BytecodeOperandNamesOperandWriteStackPointerToRegister, { Bytecode::WriteStackPointerToRegister as u8 }, _, { BytecodeOperandNamesOperandWriteStackPointerToRegister::RegisterIndex as i32 }>();
        let register_index = argument_tuple.parts().0;
        self.masm.write_stack_pointer_to_register(register_index as i32);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::WriteStackPointerToRegister as u8 }>: visit(&self) = Self::visit_write_stack_pointer_to_register);

impl CodeGenerator {
    pub unsafe fn visit_read_stack_pointer_from_register(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_2::<BytecodeOperandsReadStackPointerFromRegister, TupleU16, BytecodeOperandNamesOperandReadStackPointerFromRegister, { Bytecode::ReadStackPointerFromRegister as u8 }, _, { BytecodeOperandNamesOperandReadStackPointerFromRegister::RegisterIndex as i32 }>();
        let register_index = argument_tuple.parts().0;
        self.masm.read_stack_pointer_from_register(register_index as i32);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::ReadStackPointerFromRegister as u8 }>: visit(&self) = Self::visit_read_stack_pointer_from_register);

impl CodeGenerator {
    pub unsafe fn visit_set_register(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_4::<BytecodeOperandsSetRegister, TupleU16I32, BytecodeOperandNamesOperandSetRegister, i32, { Bytecode::SetRegister as u8 }, { BytecodeOperandType::Int32 as u8 }, { BytecodeOperandNamesOperandSetRegister::RegisterIndex as i32 }, { BytecodeOperandNamesOperandSetRegister::Value as i32 }>();
        let (register_index, value) = argument_tuple.parts();
        self.masm.set_register(register_index as i32, value);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::SetRegister as u8 }>: visit(&self) = Self::visit_set_register);

impl CodeGenerator {
    pub unsafe fn visit_clear_registers(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_4::<BytecodeOperandsClearRegisters, TupleU16U16, BytecodeOperandNamesOperandClearRegisters, u16, { Bytecode::ClearRegisters as u8 }, { BytecodeOperandType::Register as u8 }, { BytecodeOperandNamesOperandClearRegisters::FromRegister as i32 }, { BytecodeOperandNamesOperandClearRegisters::ToRegister as i32 }>();
        let (from_register, to_register) = argument_tuple.parts();
        self.masm.clear_registers(from_register as i32, to_register as i32);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::ClearRegisters as u8 }>: visit(&self) = Self::visit_clear_registers);

impl CodeGenerator {
    pub unsafe fn visit_advance_register(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_4::<BytecodeOperandsAdvanceRegister, TupleU16I16, BytecodeOperandNamesOperandAdvanceRegister, i16, { Bytecode::AdvanceRegister as u8 }, { BytecodeOperandType::Offset as u8 }, { BytecodeOperandNamesOperandAdvanceRegister::RegisterIndex as i32 }, { BytecodeOperandNamesOperandAdvanceRegister::By as i32 }>();
        let (register_index, by) = argument_tuple.parts();
        self.masm.advance_register(register_index as i32, by as i32);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::AdvanceRegister as u8 }>: visit(&self) = Self::visit_advance_register);

impl CodeGenerator {
    pub unsafe fn visit_pop_current_position(&self) { self.masm.pop_current_position(); }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::PopCurrentPosition as u8 }>: visit(&self) = Self::visit_pop_current_position);

impl CodeGenerator {
    pub unsafe fn visit_push_register(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_4::<BytecodeOperandsPushRegister, TupleU16StackCheckFlag, BytecodeOperandNamesOperandPushRegister, StackCheckFlag, { Bytecode::PushRegister as u8 }, { BytecodeOperandType::StackCheckFlag as u8 }, { BytecodeOperandNamesOperandPushRegister::RegisterIndex as i32 }, { BytecodeOperandNamesOperandPushRegister::StackCheck as i32 }>();
        let (register_index, stack_check) = argument_tuple.parts();
        self.masm.push_register(register_index as i32, stack_check);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::PushRegister as u8 }>: visit(&self) = Self::visit_push_register);

impl CodeGenerator {
    pub unsafe fn visit_pop_register(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_2::<BytecodeOperandsPopRegister, TupleU16, BytecodeOperandNamesOperandPopRegister, { Bytecode::PopRegister as u8 }, _, { BytecodeOperandNamesOperandPopRegister::RegisterIndex as i32 }>();
        let register_index = argument_tuple.parts().0;
        self.masm.pop_register(register_index as i32);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::PopRegister as u8 }>: visit(&self) = Self::visit_pop_register);

impl CodeGenerator {
    pub unsafe fn visit_fail(&self) { self.masm.fail(); }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::Fail as u8 }>: visit(&self) = Self::visit_fail);

impl CodeGenerator {
    pub unsafe fn visit_succeed(&self) { self.masm.succeed(); }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::Succeed as u8 }>: visit(&self) = Self::visit_succeed);

impl CodeGenerator {
    pub unsafe fn visit_advance_current_position(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_2::<BytecodeOperandsAdvanceCurrentPosition, TupleI16, BytecodeOperandNamesOperandAdvanceCurrentPosition, { Bytecode::AdvanceCurrentPosition as u8 }, { BytecodeOperandType::Offset as u8 }, { BytecodeOperandNamesOperandAdvanceCurrentPosition::By as i32 }>();
        let by = argument_tuple.parts().0;
        self.masm.advance_current_position(by as i32);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::AdvanceCurrentPosition as u8 }>: visit(&self) = Self::visit_advance_current_position);

impl CodeGenerator {
    pub unsafe fn visit_go_to(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_2::<BytecodeOperandsGoTo, tuple_1<Ptr<Label>>, BytecodeOperandNamesOperandGoTo, { Bytecode::GoTo as u8 }, _, { BytecodeOperandNamesOperandGoTo::Label as i32 }>();
        let label = argument_tuple.parts().0;
        self.masm.go_to(label);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::GoTo as u8 }>: visit(&self) = Self::visit_go_to);

impl CodeGenerator {
    pub unsafe fn visit_load_current_character(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_3::<BytecodeOperandsLoadCurrentCharacter, i16, i32, BytecodeOperandNamesOperandLoadCurrentCharacter, { Bytecode::LoadCurrentCharacter as u8 }, { BytecodeOperandType::Offset as u8 }, { BytecodeOperandType::BoundsCheckOffset as u8 }, { BytecodeOperandNamesOperandLoadCurrentCharacter::CpOffset as i32 }, 2, { BytecodeOperandNamesOperandLoadCurrentCharacter::BoundsCheckOffset as i32 }, 4, { BytecodeOperandNamesOperandLoadCurrentCharacter::OnFailure as i32 }, 8>();
        let (cp_offset, bounds_check_offset, on_failure) = argument_tuple.parts();
        self.masm.load_current_character(cp_offset as i32, on_failure, true, 1, bounds_check_offset);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::LoadCurrentCharacter as u8 }>: visit(&self) = Self::visit_load_current_character);

impl CodeGenerator {
    pub unsafe fn visit_check_position(&self) {
        let argument_tuple = self.get_argument_values_as_tuple::<BytecodeOperandsCheckPosition, TupleI16Label, BytecodeOperandNamesOperandCheckPosition, i16, { Bytecode::CheckPosition as u8 }, { BytecodeOperandType::Offset as u8 }, { BytecodeOperandNamesOperandCheckPosition::CpOffset as i32 }, 2, { BytecodeOperandNamesOperandCheckPosition::OnFailure as i32 }, 4>();
        let (cp_offset, on_failure) = argument_tuple.parts();
        self.masm.check_position(cp_offset as i32, on_failure);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckPosition as u8 }>: visit(&self) = Self::visit_check_position);

impl CodeGenerator {
    pub unsafe fn visit_check_special_class_ranges(&self) {
        let argument_tuple = self.get_argument_values_as_tuple::<BytecodeOperandsCheckSpecialClassRanges, TupleStandardCharacterSetLabel, BytecodeOperandNamesOperandCheckSpecialClassRanges, StandardCharacterSet, { Bytecode::CheckSpecialClassRanges as u8 }, { BytecodeOperandType::StandardCharacterSet as u8 }, { BytecodeOperandNamesOperandCheckSpecialClassRanges::CharacterSet as i32 }, 1, { BytecodeOperandNamesOperandCheckSpecialClassRanges::OnNoMatch as i32 }, 4>();
        let (character_set, on_no_match) = argument_tuple.parts();
        self.masm.check_special_class_ranges(character_set, on_no_match);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckSpecialClassRanges as u8 }>: visit(&self) = Self::visit_check_special_class_ranges);

impl CodeGenerator {
    pub unsafe fn visit_check_character(&self) {
        let argument_tuple = self.get_argument_values_as_tuple::<BytecodeOperandsCheckCharacter, TupleU16Label, BytecodeOperandNamesOperandCheckCharacter, u16, { Bytecode::CheckCharacter as u8 }, { BytecodeOperandType::Char as u8 }, { BytecodeOperandNamesOperandCheckCharacter::Character as i32 }, 2, { BytecodeOperandNamesOperandCheckCharacter::OnEqual as i32 }, 4>();
        let (character, on_equal) = argument_tuple.parts();
        self.masm.check_character(character as u32, on_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckCharacter as u8 }>: visit(&self) = Self::visit_check_character);

impl CodeGenerator {
    pub unsafe fn visit_check_not_character(&self) {
        let argument_tuple = self.get_argument_values_as_tuple::<BytecodeOperandsCheckNotCharacter, TupleU16Label, BytecodeOperandNamesOperandCheckNotCharacter, u16, { Bytecode::CheckNotCharacter as u8 }, { BytecodeOperandType::Char as u8 }, { BytecodeOperandNamesOperandCheckNotCharacter::Character as i32 }, 2, { BytecodeOperandNamesOperandCheckNotCharacter::OnNotEqual as i32 }, 4>();
        let (character, on_not_equal) = argument_tuple.parts();
        self.masm.check_not_character(character as u32, on_not_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNotCharacter as u8 }>: visit(&self) = Self::visit_check_not_character);

impl CodeGenerator {
    pub unsafe fn visit_check_character_after_and(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_3::<BytecodeOperandsCheckCharacterAfterAnd, u16, u32, BytecodeOperandNamesOperandCheckCharacterAfterAnd, { Bytecode::CheckCharacterAfterAnd as u8 }, { BytecodeOperandType::Char as u8 }, { BytecodeOperandType::Uint32 as u8 }, { BytecodeOperandNamesOperandCheckCharacterAfterAnd::Character as i32 }, 2, { BytecodeOperandNamesOperandCheckCharacterAfterAnd::Mask as i32 }, 4, { BytecodeOperandNamesOperandCheckCharacterAfterAnd::OnEqual as i32 }, 8>();
        let (character, mask, on_equal) = argument_tuple.parts();
        self.masm.check_character_after_and(character as u32, mask, on_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckCharacterAfterAnd as u8 }>: visit(&self) = Self::visit_check_character_after_and);

impl CodeGenerator {
    pub unsafe fn visit_check_not_character_after_and(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_3::<BytecodeOperandsCheckNotCharacterAfterAnd, u16, u32, BytecodeOperandNamesOperandCheckNotCharacterAfterAnd, { Bytecode::CheckNotCharacterAfterAnd as u8 }, { BytecodeOperandType::Char as u8 }, { BytecodeOperandType::Uint32 as u8 }, { BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::Character as i32 }, 2, { BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::Mask as i32 }, 4, { BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::OnNotEqual as i32 }, 8>();
        let (character, mask, on_not_equal) = argument_tuple.parts();
        self.masm.check_not_character_after_and(character as u32, mask, on_not_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNotCharacterAfterAnd as u8 }>: visit(&self) = Self::visit_check_not_character_after_and);

impl CodeGenerator {
    pub unsafe fn visit_check_not_character_after_minus_and(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_7();
        let (character, minus, mask, on_not_equal) = argument_tuple.parts();
        self.masm.check_not_character_after_minus_and(character, minus, mask, on_not_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>: visit(&self) = Self::visit_check_not_character_after_minus_and);

impl CodeGenerator {
    pub unsafe fn visit_check_character_in_range(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_3::<BytecodeOperandsCheckCharacterInRange, u16, u16, BytecodeOperandNamesOperandCheckCharacterInRange, { Bytecode::CheckCharacterInRange as u8 }, { BytecodeOperandType::Char as u8 }, { BytecodeOperandType::Char as u8 }, { BytecodeOperandNamesOperandCheckCharacterInRange::From as i32 }, 2, { BytecodeOperandNamesOperandCheckCharacterInRange::To as i32 }, 4, { BytecodeOperandNamesOperandCheckCharacterInRange::OnInRange as i32 }, 8>();
        let (from, to, on_in_range) = argument_tuple.parts();
        self.masm.check_character_in_range(from, to, on_in_range);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckCharacterInRange as u8 }>: visit(&self) = Self::visit_check_character_in_range);

impl CodeGenerator {
    pub unsafe fn visit_check_character_not_in_range(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_3::<BytecodeOperandsCheckCharacterNotInRange, u16, u16, BytecodeOperandNamesOperandCheckCharacterNotInRange, { Bytecode::CheckCharacterNotInRange as u8 }, { BytecodeOperandType::Char as u8 }, { BytecodeOperandType::Char as u8 }, { BytecodeOperandNamesOperandCheckCharacterNotInRange::From as i32 }, 2, { BytecodeOperandNamesOperandCheckCharacterNotInRange::To as i32 }, 4, { BytecodeOperandNamesOperandCheckCharacterNotInRange::OnNotInRange as i32 }, 8>();
        let (from, to, on_not_in_range) = argument_tuple.parts();
        self.masm.check_character_not_in_range(from, to, on_not_in_range);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckCharacterNotInRange as u8 }>: visit(&self) = Self::visit_check_character_not_in_range);

impl CodeGenerator {
    pub unsafe fn visit_check_character_lt(&self) {
        let argument_tuple = self.get_argument_values_as_tuple::<BytecodeOperandsCheckCharacterLT, TupleU16Label, BytecodeOperandNamesOperandCheckCharacterLT, u16, { Bytecode::CheckCharacterLT as u8 }, { BytecodeOperandType::Char as u8 }, { BytecodeOperandNamesOperandCheckCharacterLT::Limit as i32 }, 2, { BytecodeOperandNamesOperandCheckCharacterLT::OnLess as i32 }, 4>();
        let (limit, on_less) = argument_tuple.parts();
        self.masm.check_character_lt(limit, on_less);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckCharacterLT as u8 }>: visit(&self) = Self::visit_check_character_lt);

impl CodeGenerator {
    pub unsafe fn visit_check_character_gt(&self) {
        let argument_tuple = self.get_argument_values_as_tuple::<BytecodeOperandsCheckCharacterGT, TupleU16Label, BytecodeOperandNamesOperandCheckCharacterGT, u16, { Bytecode::CheckCharacterGT as u8 }, { BytecodeOperandType::Char as u8 }, { BytecodeOperandNamesOperandCheckCharacterGT::Limit as i32 }, 2, { BytecodeOperandNamesOperandCheckCharacterGT::OnGreater as i32 }, 4>();
        let (limit, on_greater) = argument_tuple.parts();
        self.masm.check_character_gt(limit, on_greater);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckCharacterGT as u8 }>: visit(&self) = Self::visit_check_character_gt);

impl CodeGenerator {
    pub unsafe fn visit_if_register_lt(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_3::<BytecodeOperandsIfRegisterLT, u16, i32, BytecodeOperandNamesOperandIfRegisterLT, { Bytecode::IfRegisterLT as u8 }, { BytecodeOperandType::Register as u8 }, { BytecodeOperandType::Int32 as u8 }, { BytecodeOperandNamesOperandIfRegisterLT::RegisterIndex as i32 }, 2, { BytecodeOperandNamesOperandIfRegisterLT::Comparand as i32 }, 4, { BytecodeOperandNamesOperandIfRegisterLT::OnLessThan as i32 }, 8>();
        let (register_index, comparand, on_less_than) = argument_tuple.parts();
        self.masm.if_register_lt(register_index as i32, comparand, on_less_than);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::IfRegisterLT as u8 }>: visit(&self) = Self::visit_if_register_lt);

impl CodeGenerator {
    pub unsafe fn visit_if_register_ge(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_3::<BytecodeOperandsIfRegisterGE, u16, i32, BytecodeOperandNamesOperandIfRegisterGE, { Bytecode::IfRegisterGE as u8 }, { BytecodeOperandType::Register as u8 }, { BytecodeOperandType::Int32 as u8 }, { BytecodeOperandNamesOperandIfRegisterGE::RegisterIndex as i32 }, 2, { BytecodeOperandNamesOperandIfRegisterGE::Comparand as i32 }, 4, { BytecodeOperandNamesOperandIfRegisterGE::OnGreaterOrEqual as i32 }, 8>();
        let (register_index, comparand, on_greater_or_equal) = argument_tuple.parts();
        self.masm.if_register_ge(register_index as i32, comparand, on_greater_or_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::IfRegisterGE as u8 }>: visit(&self) = Self::visit_if_register_ge);

impl CodeGenerator {
    pub unsafe fn visit_if_register_eq_pos(&self) {
        let argument_tuple = self.get_argument_values_as_tuple::<BytecodeOperandsIfRegisterEqPos, TupleU16Label, BytecodeOperandNamesOperandIfRegisterEqPos, u16, { Bytecode::IfRegisterEqPos as u8 }, { BytecodeOperandType::Register as u8 }, { BytecodeOperandNamesOperandIfRegisterEqPos::RegisterIndex as i32 }, 2, { BytecodeOperandNamesOperandIfRegisterEqPos::OnEq as i32 }, 4>();
        let (register_index, on_eq) = argument_tuple.parts();
        self.masm.if_register_eq_pos(register_index as i32, on_eq);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::IfRegisterEqPos as u8 }>: visit(&self) = Self::visit_if_register_eq_pos);

impl CodeGenerator {
    pub unsafe fn visit_check_at_start(&self) {
        let argument_tuple = self.get_argument_values_as_tuple::<BytecodeOperandsCheckAtStart, TupleI16Label, BytecodeOperandNamesOperandCheckAtStart, i16, { Bytecode::CheckAtStart as u8 }, { BytecodeOperandType::Offset as u8 }, { BytecodeOperandNamesOperandCheckAtStart::CpOffset as i32 }, 2, { BytecodeOperandNamesOperandCheckAtStart::OnAtStart as i32 }, 4>();
        let (cp_offset, on_at_start) = argument_tuple.parts();
        self.masm.check_at_start(cp_offset as i32, on_at_start);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckAtStart as u8 }>: visit(&self) = Self::visit_check_at_start);

impl CodeGenerator {
    pub unsafe fn visit_check_not_at_start(&self) {
        let argument_tuple = self.get_argument_values_as_tuple::<BytecodeOperandsCheckNotAtStart, TupleI16Label, BytecodeOperandNamesOperandCheckNotAtStart, i16, { Bytecode::CheckNotAtStart as u8 }, { BytecodeOperandType::Offset as u8 }, { BytecodeOperandNamesOperandCheckNotAtStart::CpOffset as i32 }, 2, { BytecodeOperandNamesOperandCheckNotAtStart::OnNotAtStart as i32 }, 4>();
        let (cp_offset, on_not_at_start) = argument_tuple.parts();
        self.masm.check_not_at_start(cp_offset as i32, on_not_at_start);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNotAtStart as u8 }>: visit(&self) = Self::visit_check_not_at_start);

impl CodeGenerator {
    pub unsafe fn visit_check_fixed_length_loop(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_2::<BytecodeOperandsCheckFixedLengthLoop, tuple_1<Ptr<Label>>, BytecodeOperandNamesOperandCheckFixedLengthLoop, { Bytecode::CheckFixedLengthLoop as u8 }, _, { BytecodeOperandNamesOperandCheckFixedLengthLoop::OnTosEqualsCurrentPosition as i32 }>();
        let on_tos_equals_current_position = argument_tuple.parts().0;
        self.masm.check_fixed_length_loop(on_tos_equals_current_position);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckFixedLengthLoop as u8 }>: visit(&self) = Self::visit_check_fixed_length_loop);

impl CodeGenerator {
    pub unsafe fn visit_set_current_position_from_end(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_2::<BytecodeOperandsSetCurrentPositionFromEnd, TupleI16, BytecodeOperandNamesOperandSetCurrentPositionFromEnd, { Bytecode::SetCurrentPositionFromEnd as u8 }, { BytecodeOperandType::Offset as u8 }, { BytecodeOperandNamesOperandSetCurrentPositionFromEnd::By as i32 }>();
        let by = argument_tuple.parts().0;
        self.masm.set_current_position_from_end(by as i32);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::SetCurrentPositionFromEnd as u8 }>: visit(&self) = Self::visit_set_current_position_from_end);

impl CodeGenerator {
    pub unsafe fn visit_backtrack(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_2::<BytecodeOperandsBacktrack, TupleI16, BytecodeOperandNamesOperandBacktrack, { Bytecode::Backtrack as u8 }, { BytecodeOperandType::Int16 as u8 }, { BytecodeOperandNamesOperandBacktrack::ReturnCode as i32 }>();
        argument_tuple.parts();
        // Intentionally ignored. Only used in the interpreter.
        self.masm.backtrack();
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::Backtrack as u8 }>: visit(&self) = Self::visit_backtrack);

/// Convert the 16-byte (128 bit) |table_data| to a 128-byte ByteArray. Every bit
/// in |table_data| is translated to its own byte (set to 0 or 1) in the
/// ByteArray. Optionally also populates a nibble_table used for SIMD variants
/// (see BoyerMooreLookahead::get_skip_table).
pub unsafe fn create_bit_table_byte_array(
    isolate: Ptr<Isolate>,
    table_data: Ptr<ZoneVector<u8>>,
    nibble_table: Handle_2<ByteArray>,
) -> Handle_2<ByteArray> {
    let table = isolate.factory().new_byte_array(
        RegExpMacroAssembler::TABLE_SIZE as u32,
        AllocationType::Young,
        AllocationAlignment::TaggedAligned,
    );
    let fill_nibble_table = !nibble_table.base.is_null();
    if fill_nibble_table {
        let nibble_table_len = *Ptr::to(&mut nibble_table.length()).value_move();
        rt::dcheck!(nibble_table_len == (RegExpMacroAssembler::TABLE_SIZE / BITS_PER_BYTE) as u32);
        rt::memset(nibble_table.begin().cast::<rt::c_void>(), 0i32, nibble_table_len as usize);
    }
    for i in 0..RegExpMacroAssembler::TABLE_SIZE / BITS_PER_BYTE {
        let byte = *table_data.index(i as usize);
        for j in 0..BITS_PER_BYTE {
            let bit_set = (byte as i32 & (1 << j)) != 0;
            // bit_index is the ASCII char code that we want to check against.
            let bit_index = i * BITS_PER_BYTE + j;
            table.set(bit_index, bit_set as u8);
            if fill_nibble_table && bit_set {
                let lo_nibble = bit_index & 0x0f;
                let hi_nibble = (bit_index >> 4) & 7;
                let mut row = nibble_table.get(lo_nibble) as i32;
                row |= 1 << hi_nibble;
                nibble_table.set(lo_nibble, row as u8);
            }
        }
    }
    table
}

impl CodeGenerator {
    pub unsafe fn visit_check_bit_in_table(&self) {
        rt::local!(TupleLabelU8, mut argument_tuple = self.get_argument_values_as_tuple_6());
        rt::local!(parts = TupleLabelU8::construct_copy(argument_tuple.p()));
        let on_bit_set = parts.__base.__value.p();
        let table_data = parts.__base.base___tuple_leaf_.__value.p();
        let table: Handle_2<ByteArray> = {
            rt::local!(t, ZoneVector<u8>);
            create_bit_table_byte_array(
                self.isolate,
                {
                    t.construct_copy(table_data);
                    t
                },
                Handle_2::null(),
            )
        };
        self.masm.check_bit_in_table(table, *on_bit_set);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckBitInTable as u8 }>: visit(&self) = Self::visit_check_bit_in_table);

impl CodeGenerator {
    pub unsafe fn visit_load_current_character_unchecked(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_2::<BytecodeOperandsLoadCurrentCharacterUnchecked, TupleI16, BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked, { Bytecode::LoadCurrentCharacterUnchecked as u8 }, { BytecodeOperandType::Offset as u8 }, { BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked::CpOffset as i32 }>();
        let cp_offset = argument_tuple.parts().0;
        self.masm.load_current_character_impl(cp_offset as i32, Ptr::null(), false, VISIT_CHARS, VISIT_CHARS);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::LoadCurrentCharacterUnchecked as u8 }>: visit(&self) = Self::visit_load_current_character_unchecked);

pub const VISIT_CHARS: i32 = 1;

impl CodeGenerator {
    pub unsafe fn visit_load2_current_chars(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_3::<BytecodeOperandsLoad2CurrentChars, i16, i32, BytecodeOperandNamesOperandLoad2CurrentChars, { Bytecode::Load2CurrentChars as u8 }, { BytecodeOperandType::Offset as u8 }, { BytecodeOperandType::BoundsCheckOffset as u8 }, { BytecodeOperandNamesOperandLoad2CurrentChars::CpOffset as i32 }, 2, { BytecodeOperandNamesOperandLoad2CurrentChars::BoundsCheckOffset as i32 }, 4, { BytecodeOperandNamesOperandLoad2CurrentChars::OnFailure as i32 }, 8>();
        let (cp_offset, bounds_check_offset, on_failure) = argument_tuple.parts();
        self.masm.load_current_character_impl(
            cp_offset as i32,
            on_failure,
            true,
            CODE_GENERATOR_VISIT_CHARS,
            bounds_check_offset,
        );
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::Load2CurrentChars as u8 }>: visit(&self) = Self::visit_load2_current_chars);

pub const CODE_GENERATOR_VISIT_CHARS: i32 = 2;

impl CodeGenerator {
    pub unsafe fn visit_load2_current_chars_unchecked(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_2::<BytecodeOperandsLoad2CurrentCharsUnchecked, TupleI16, BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked, { Bytecode::Load2CurrentCharsUnchecked as u8 }, { BytecodeOperandType::Offset as u8 }, { BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked::CpOffset as i32 }>();
        let cp_offset = argument_tuple.parts().0;
        self.masm.load_current_character_impl(
            cp_offset as i32,
            Ptr::null(),
            false,
            CODE_GENERATOR_VISIT_CHARS_2,
            CODE_GENERATOR_VISIT_CHARS_2,
        );
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::Load2CurrentCharsUnchecked as u8 }>: visit(&self) = Self::visit_load2_current_chars_unchecked);

pub const CODE_GENERATOR_VISIT_CHARS_2: i32 = 2;

impl CodeGenerator {
    pub unsafe fn visit_load4_current_chars(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_3::<BytecodeOperandsLoad4CurrentChars, i16, i32, BytecodeOperandNamesOperandLoad4CurrentChars, { Bytecode::Load4CurrentChars as u8 }, { BytecodeOperandType::Offset as u8 }, { BytecodeOperandType::BoundsCheckOffset as u8 }, { BytecodeOperandNamesOperandLoad4CurrentChars::CpOffset as i32 }, 2, { BytecodeOperandNamesOperandLoad4CurrentChars::BoundsCheckOffset as i32 }, 4, { BytecodeOperandNamesOperandLoad4CurrentChars::OnFailure as i32 }, 8>();
        let (cp_offset, bounds_check_offset, on_failure) = argument_tuple.parts();
        self.masm.load_current_character_impl(
            cp_offset as i32,
            on_failure,
            true,
            CODE_GENERATOR_VISIT_CHARS_3,
            bounds_check_offset,
        );
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::Load4CurrentChars as u8 }>: visit(&self) = Self::visit_load4_current_chars);

pub const CODE_GENERATOR_VISIT_CHARS_3: i32 = 4;

impl CodeGenerator {
    pub unsafe fn visit_load4_current_chars_unchecked(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_2::<BytecodeOperandsLoad4CurrentCharsUnchecked, TupleI16, BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked, { Bytecode::Load4CurrentCharsUnchecked as u8 }, { BytecodeOperandType::Offset as u8 }, { BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked::CpOffset as i32 }>();
        let cp_offset = argument_tuple.parts().0;
        self.masm.load_current_character_impl(
            cp_offset as i32,
            Ptr::null(),
            false,
            CODE_GENERATOR_VISIT_CHARS_4,
            CODE_GENERATOR_VISIT_CHARS_4,
        );
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::Load4CurrentCharsUnchecked as u8 }>: visit(&self) = Self::visit_load4_current_chars_unchecked);

pub const CODE_GENERATOR_VISIT_CHARS_4: i32 = 4;

impl CodeGenerator {
    pub unsafe fn visit_check4_chars(&self) {
        let argument_tuple = self.get_argument_values_as_tuple::<BytecodeOperandsCheck4Chars, TupleU32<Ptr<Label>>, BytecodeOperandNamesOperandCheck4Chars, u32, { Bytecode::Check4Chars as u8 }, { BytecodeOperandType::Uint32 as u8 }, { BytecodeOperandNamesOperandCheck4Chars::Characters as i32 }, 4, { BytecodeOperandNamesOperandCheck4Chars::OnEqual as i32 }, 8>();
        let (characters, on_equal) = argument_tuple.parts();
        self.masm.check_character(characters, on_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::Check4Chars as u8 }>: visit(&self) = Self::visit_check4_chars);

impl CodeGenerator {
    pub unsafe fn visit_check_not4_chars(&self) {
        let argument_tuple = self.get_argument_values_as_tuple::<BytecodeOperandsCheckNot4Chars, TupleU32<Ptr<Label>>, BytecodeOperandNamesOperandCheckNot4Chars, u32, { Bytecode::CheckNot4Chars as u8 }, { BytecodeOperandType::Uint32 as u8 }, { BytecodeOperandNamesOperandCheckNot4Chars::Characters as i32 }, 4, { BytecodeOperandNamesOperandCheckNot4Chars::OnNotEqual as i32 }, 8>();
        let (characters, on_not_equal) = argument_tuple.parts();
        self.masm.check_not_character(characters, on_not_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNot4Chars as u8 }>: visit(&self) = Self::visit_check_not4_chars);

impl CodeGenerator {
    pub unsafe fn visit_and_check4_chars(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_3::<BytecodeOperandsAndCheck4Chars, u32, u32, BytecodeOperandNamesOperandAndCheck4Chars, { Bytecode::AndCheck4Chars as u8 }, { BytecodeOperandType::Uint32 as u8 }, { BytecodeOperandType::Uint32 as u8 }, { BytecodeOperandNamesOperandAndCheck4Chars::Characters as i32 }, 4, { BytecodeOperandNamesOperandAndCheck4Chars::Mask as i32 }, 8, { BytecodeOperandNamesOperandAndCheck4Chars::OnEqual as i32 }, 12>();
        let (characters, mask, on_equal) = argument_tuple.parts();
        self.masm.check_character_after_and(characters, mask, on_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::AndCheck4Chars as u8 }>: visit(&self) = Self::visit_and_check4_chars);

impl CodeGenerator {
    pub unsafe fn visit_and_check_not4_chars(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_3::<BytecodeOperandsAndCheckNot4Chars, u32, u32, BytecodeOperandNamesOperandAndCheckNot4Chars, { Bytecode::AndCheckNot4Chars as u8 }, { BytecodeOperandType::Uint32 as u8 }, { BytecodeOperandType::Uint32 as u8 }, { BytecodeOperandNamesOperandAndCheckNot4Chars::Characters as i32 }, 4, { BytecodeOperandNamesOperandAndCheckNot4Chars::Mask as i32 }, 8, { BytecodeOperandNamesOperandAndCheckNot4Chars::OnNotEqual as i32 }, 12>();
        let (characters, mask, on_not_equal) = argument_tuple.parts();
        self.masm.check_not_character_after_and(characters, mask, on_not_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::AndCheckNot4Chars as u8 }>: visit(&self) = Self::visit_and_check_not4_chars);

impl CodeGenerator {
    pub unsafe fn visit_advance_cp_and_goto(&self) {
        let argument_tuple = self.get_argument_values_as_tuple::<BytecodeOperandsAdvanceCpAndGoto, TupleI16Label, BytecodeOperandNamesOperandAdvanceCpAndGoto, i16, { Bytecode::AdvanceCpAndGoto as u8 }, { BytecodeOperandType::Offset as u8 }, { BytecodeOperandNamesOperandAdvanceCpAndGoto::By as i32 }, 2, { BytecodeOperandNamesOperandAdvanceCpAndGoto::OnGoto as i32 }, 4>();
        let (by, on_goto) = argument_tuple.parts();
        self.masm.advance_current_position(by as i32);
        self.masm.go_to(on_goto);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::AdvanceCpAndGoto as u8 }>: visit(&self) = Self::visit_advance_cp_and_goto);

impl CodeGenerator {
    pub unsafe fn visit_check_not_back_ref(&self) {
        let argument_tuple = self.get_argument_values_as_tuple::<BytecodeOperandsCheckNotBackRef, TupleU16Label, BytecodeOperandNamesOperandCheckNotBackRef, u16, { Bytecode::CheckNotBackRef as u8 }, { BytecodeOperandType::Register as u8 }, { BytecodeOperandNamesOperandCheckNotBackRef::StartReg as i32 }, 2, { BytecodeOperandNamesOperandCheckNotBackRef::OnNotEqual as i32 }, 4>();
        let (start_reg, on_not_equal) = argument_tuple.parts();
        self.masm.check_not_back_reference(start_reg as i32, false, on_not_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNotBackRef as u8 }>: visit(&self) = Self::visit_check_not_back_ref);

impl CodeGenerator {
    pub unsafe fn visit_check_not_back_ref_no_case(&self) {
        let argument_tuple = self.get_argument_values_as_tuple::<BytecodeOperandsCheckNotBackRefNoCase, TupleU16Label, BytecodeOperandNamesOperandCheckNotBackRefNoCase, u16, { Bytecode::CheckNotBackRefNoCase as u8 }, { BytecodeOperandType::Register as u8 }, { BytecodeOperandNamesOperandCheckNotBackRefNoCase::StartReg as i32 }, 2, { BytecodeOperandNamesOperandCheckNotBackRefNoCase::OnNotEqual as i32 }, 4>();
        let (start_reg, on_not_equal) = argument_tuple.parts();
        self.masm.check_not_back_reference_ignore_case(start_reg as i32, false, false, on_not_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNotBackRefNoCase as u8 }>: visit(&self) = Self::visit_check_not_back_ref_no_case);

impl CodeGenerator {
    pub unsafe fn visit_check_not_back_ref_no_case_unicode(&self) {
        let argument_tuple = self.get_argument_values_as_tuple::<BytecodeOperandsCheckNotBackRefNoCaseUnicode, TupleU16Label, BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode, u16, { Bytecode::CheckNotBackRefNoCaseUnicode as u8 }, { BytecodeOperandType::Register as u8 }, { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode::StartReg as i32 }, 2, { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode::OnNotEqual as i32 }, 4>();
        let (start_reg, on_not_equal) = argument_tuple.parts();
        self.masm.check_not_back_reference_ignore_case(start_reg as i32, false, true, on_not_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNotBackRefNoCaseUnicode as u8 }>: visit(&self) = Self::visit_check_not_back_ref_no_case_unicode);

impl CodeGenerator {
    pub unsafe fn visit_check_not_back_ref_backward(&self) {
        let argument_tuple = self.get_argument_values_as_tuple::<BytecodeOperandsCheckNotBackRefBackward, TupleU16Label, BytecodeOperandNamesOperandCheckNotBackRefBackward, u16, { Bytecode::CheckNotBackRefBackward as u8 }, { BytecodeOperandType::Register as u8 }, { BytecodeOperandNamesOperandCheckNotBackRefBackward::StartReg as i32 }, 2, { BytecodeOperandNamesOperandCheckNotBackRefBackward::OnNotEqual as i32 }, 4>();
        let (start_reg, on_not_equal) = argument_tuple.parts();
        self.masm.check_not_back_reference(start_reg as i32, true, on_not_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNotBackRefBackward as u8 }>: visit(&self) = Self::visit_check_not_back_ref_backward);

impl CodeGenerator {
    pub unsafe fn visit_check_not_back_ref_no_case_backward(&self) {
        let argument_tuple = self.get_argument_values_as_tuple::<BytecodeOperandsCheckNotBackRefNoCaseBackward, TupleU16Label, BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward, u16, { Bytecode::CheckNotBackRefNoCaseBackward as u8 }, { BytecodeOperandType::Register as u8 }, { BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward::StartReg as i32 }, 2, { BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward::OnNotEqual as i32 }, 4>();
        let (start_reg, on_not_equal) = argument_tuple.parts();
        self.masm.check_not_back_reference_ignore_case(start_reg as i32, true, false, on_not_equal);
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNotBackRefNoCaseBackward as u8 }>: visit(&self) = Self::visit_check_not_back_ref_no_case_backward);

impl CodeGenerator {
    pub unsafe fn visit_check_not_back_ref_no_case_unicode_backward(&self) {
        let argument_tuple = self.get_argument_values_as_tuple::<BytecodeOperandsCheckNotBackRefNoCaseUnicodeBackward, TupleU16Label, BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward, u16, { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 }, { BytecodeOperandType::Register as u8 }, { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward::StartReg as i32 }, 2, { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward::OnNotEqual as i32 }, 4>();
        let (start_reg, on_not_equal) = argument_tuple.parts();
        self.masm.check_not_back_reference_ignore_case(start_reg as i32, true, true, on_not_equal);
        // Bytecodes generated by peephole optimization.
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 }>: visit(&self) = Self::visit_check_not_back_ref_no_case_unicode_backward);

impl CodeGenerator {
    // Bytecodes generated by peephole optimization.

    pub unsafe fn visit_skip_until_bit_in_table(&self) {
        // Bytecodes generated by peephole optimization.

        rt::local!(TupleI16I32U8, mut argument_tuple = self.get_argument_values_as_tuple_8());
        rt::local!(parts = TupleI16I32U8::construct_copy(argument_tuple.p()));
        let cp_offset = parts.__base.__value.p();
        let advance_by = parts.__base.base___tuple_leaf_.__value.p();
        let table_data = parts.__base.base___tuple_leaf__.__value.p();
        let bounds_check_offset = parts.__base.base___tuple_leaf___.__value.p();
        let on_match = parts.__base.base___tuple_leaf____.__value.p();
        let on_no_match = parts.__base.base___tuple_leaf_____.__value.p();
        // Nibble table is optionally constructed if we use SIMD.
        let mut nibble_table = Handle_2::<ByteArray>::new();
        if self.masm.dyn_skip_until_bit_in_table_use_simd(*advance_by as i32) {
            const { assert!(RegExpMacroAssembler::TABLE_SIZE == 128) };
            nibble_table = self.isolate.factory().new_byte_array(
                (RegExpMacroAssembler::TABLE_SIZE / BITS_PER_BYTE) as u32,
                AllocationType::Old,
                AllocationAlignment::TaggedAligned,
            );
        }
        let table: Handle_2<ByteArray> = {
            rt::local!(t, ZoneVector<u8>);
            create_bit_table_byte_array(
                self.isolate,
                {
                    t.construct_copy(table_data);
                    t
                },
                nibble_table,
            )
        };
        self.masm.skip_until_bit_in_table(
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

rt::forward!(CodeGenerator as Visit<{ Bytecode::SkipUntilBitInTable as u8 }>: visit(&self) = Self::visit_skip_until_bit_in_table);

impl CodeGenerator {
    pub unsafe fn visit_skip_until_char_and(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_5::<BytecodeOperandsSkipUntilCharAnd, u32, BytecodeOperandNamesOperandSkipUntilCharAnd, { Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }, { BytecodeOperandNamesOperandSkipUntilCharAnd::CpOffset as i32 }, { BytecodeOperandNamesOperandSkipUntilCharAnd::AdvanceBy as i32 }, { BytecodeOperandNamesOperandSkipUntilCharAnd::Character as i32 }, { BytecodeOperandNamesOperandSkipUntilCharAnd::Mask as i32 }, { BytecodeOperandNamesOperandSkipUntilCharAnd::BoundsCheckOffset as i32 }, { BytecodeOperandNamesOperandSkipUntilCharAnd::OnMatch as i32 }, { BytecodeOperandNamesOperandSkipUntilCharAnd::OnNoMatch as i32 }>();
        let (cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match) =
            argument_tuple.parts();
        self.masm.dyn_skip_until_char_and(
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

rt::forward!(CodeGenerator as Visit<{ Bytecode::SkipUntilCharAnd as u8 }>: visit(&self) = Self::visit_skip_until_char_and);

impl CodeGenerator {
    pub unsafe fn visit_skip_until_char(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_9();
        let (cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match) = argument_tuple.parts();
        self.masm.dyn_skip_until_char(
            cp_offset as i32,
            advance_by as i32,
            character as u32,
            bounds_check_offset,
            on_match,
            on_no_match,
        );
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::SkipUntilChar as u8 }>: visit(&self) = Self::visit_skip_until_char);

impl CodeGenerator {
    pub unsafe fn visit_skip_until_char_or_char(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_5::<BytecodeOperandsSkipUntilCharOrChar, u16, BytecodeOperandNamesOperandSkipUntilCharOrChar, { Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }, { BytecodeOperandNamesOperandSkipUntilCharOrChar::CpOffset as i32 }, { BytecodeOperandNamesOperandSkipUntilCharOrChar::AdvanceBy as i32 }, { BytecodeOperandNamesOperandSkipUntilCharOrChar::Char1 as i32 }, { BytecodeOperandNamesOperandSkipUntilCharOrChar::Char2 as i32 }, { BytecodeOperandNamesOperandSkipUntilCharOrChar::BoundsCheckOffset as i32 }, { BytecodeOperandNamesOperandSkipUntilCharOrChar::OnMatch as i32 }, { BytecodeOperandNamesOperandSkipUntilCharOrChar::OnNoMatch as i32 }>();
        let (cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match) = argument_tuple.parts();
        self.masm.dyn_skip_until_char_or_char(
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

rt::forward!(CodeGenerator as Visit<{ Bytecode::SkipUntilCharOrChar as u8 }>: visit(&self) = Self::visit_skip_until_char_or_char);

impl CodeGenerator {
    pub unsafe fn visit_skip_until_gt_or_not_bit_in_table(&self) {
        rt::local!(TupleI16U8, mut argument_tuple = self.get_argument_values_as_tuple_10());
        rt::local!(parts = TupleI16U8::construct_copy(argument_tuple.p()));
        let cp_offset = parts.__base.__value.p();
        let advance_by = parts.__base.base___tuple_leaf_.__value.p();
        let character = parts.__base.base___tuple_leaf__.__value.p();
        let table_data = parts.__base.base___tuple_leaf___.__value.p();
        let bounds_check_offset = parts.__base.base___tuple_leaf____.__value.p();
        let on_match = parts.__base.base___tuple_leaf_____.__value.p();
        let on_no_match = parts.__base.base___tuple_leaf______.__value.p();
        let table: Handle_2<ByteArray> = {
            rt::local!(t, ZoneVector<u8>);
            create_bit_table_byte_array(
                self.isolate,
                {
                    t.construct_copy(table_data);
                    t
                },
                Handle_2::null(),
            )
        };
        self.masm.dyn_skip_until_gt_or_not_bit_in_table(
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

rt::forward!(CodeGenerator as Visit<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>: visit(&self) = Self::visit_skip_until_gt_or_not_bit_in_table);

impl CodeGenerator {
    pub unsafe fn visit_skip_until_one_of_masked(&self) {
        let argument_tuple = self.get_argument_values_as_tuple_12();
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
        self.masm.dyn_skip_until_one_of_masked(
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

rt::forward!(CodeGenerator as Visit<{ Bytecode::SkipUntilOneOfMasked as u8 }>: visit(&self) = Self::visit_skip_until_one_of_masked);

impl CodeGenerator {
    pub unsafe fn visit_skip_until_one_of_masked3(&self) {
        rt::local!(TupleI32<i16, ZoneVector<u8>, Ptr<Label>>, mut argument_tuple = self.get_argument_values_as_tuple_11());
        rt::local!(parts = TupleI32::<i16, ZoneVector<u8>, Ptr<Label>>::construct_copy(argument_tuple.p()));
        let bc0_cp_offset = parts.__base.__value.p();
        let bc0_advance_by = parts.__base.base___tuple_leaf_.__value.p();
        let bc0_table = parts.__base.base___tuple_leaf__.__value.p();
        let bc1_bounds_check_offset = parts.__base.base___tuple_leaf___.__value.p();
        let bc1_on_failure = parts.__base.base___tuple_leaf____.__value.p();
        let bc1_cp_offset = parts.__base.base___tuple_leaf_____.__value.p();
        let bc2_characters = parts.__base.base___tuple_leaf______.__value.p();
        let bc2_mask = parts.__base.base___tuple_leaf_______.__value.p();
        let bc3_by = parts.__base.base___tuple_leaf________.__value.p();
        let bc4_bounds_check_offset = parts.__base.base___tuple_leaf_________.__value.p();
        let bc4_cp_offset = parts.__base.base___tuple_leaf__________.__value.p();
        let bc5_characters = parts.__base.base___tuple_leaf___________.__value.p();
        let bc5_mask = parts.__base.base___tuple_leaf____________.__value.p();
        let bc5_on_equal = parts.__base.base___tuple_leaf_____________.__value.p();
        let bc6_characters = parts.__base.base___tuple_leaf______________.__value.p();
        let bc6_mask = parts.__base.base___tuple_leaf_______________.__value.p();
        let bc6_on_equal = parts.__base.base___tuple_leaf________________.__value.p();
        let bc7_characters = parts.__base.base___tuple_leaf_________________.__value.p();
        let bc7_mask = parts.__base.base___tuple_leaf__________________.__value.p();
        let fallthrough_jump_target = parts.__base.base___tuple_leaf___________________.__value.p();
        let mut args = SkipUntilOneOfMasked3Args {
            bc0_cp_offset: *bc0_cp_offset as i32,
            bc0_advance_by: *bc0_advance_by as i32,
            bc0_table: Handle_2::new(),
            bc0_nibble_table: Handle_2::new(),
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
        let mut nibble_table = Handle_2::<ByteArray>::new();
        if self.masm.dyn_skip_until_one_of_masked3_use_simd(args.p())
            || self.masm.dyn_skip_until_bit_in_table_use_simd(*bc0_advance_by as i32)
        {
            const { assert!(RegExpMacroAssembler::TABLE_SIZE == 128) };
            nibble_table = self.isolate.factory().new_byte_array(
                (RegExpMacroAssembler::TABLE_SIZE / BITS_PER_BYTE) as u32,
                AllocationType::Old,
                AllocationAlignment::TaggedAligned,
            );
        }
        let table: Handle_2<ByteArray> = {
            rt::local!(t, ZoneVector<u8>);
            create_bit_table_byte_array(
                self.isolate,
                {
                    t.construct_copy(bc0_table);
                    t
                },
                nibble_table,
            )
        };
        args.bc0_table = table;
        args.bc0_nibble_table = nibble_table;
        self.masm.dyn_skip_until_one_of_masked3(args.p());
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>: visit(&self) = Self::visit_skip_until_one_of_masked3);

impl CodeGenerator {
    pub unsafe fn visit_break(&self) {
        // TODO(437003349): Remove fallback. All bytecodes need to be implemented
        // from now on.
        if FlagValues::TRACE_REGEXP_ASSEMBLER.to_value() {
            print_str(
                print_str(cout.p(), c"RegExp Code Generator: Unsupported Bytecode ".p()),
                Bytecodes::name(Bytecode::Break),
            )
            .shl(Some(endl_plain));
        }
        self.m().has_unsupported_bytecode = true;
        unreachable!()
    }
}

rt::forward!(CodeGenerator as Visit<{ Bytecode::Break as u8 }>: visit(&self) = Self::visit_break);

impl CodeGenerator {
    /// Visit all bytecodes before any code is emmited.
    /// Allocates labels for all jump targets to support forward jumps.
    pub unsafe fn pre_visit_bytecodes(&self) {
        let mut no_gc = DisallowGarbageCollection::new();
        self.iter.for_each_bytecode(Ptr::to(&mut CodeGeneratorPreVisitBytecodesClosure_2 {
            this_: self.p(),
            no_gc: no_gc.p(),
        }));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorPreVisitBytecodesClosure_2 {
    pub this_: Ptr<CodeGenerator>,
    pub no_gc: Ptr<DisallowGarbageCollection>,
}

impl CodeGeneratorPreVisitBytecodesClosure_2 {
    #[inline]
    pub unsafe fn call<const BC: u8, T: Copy, U: Copy, const N: i32, const M: i32, const K: i32, const L: i32>(&self)
    where
        T: ForEachOperandOfType<BC, Ptr<CodeGeneratorPreVisitBytecodesClosure<BC>>, U, N, M, K, L>,
    {
        let mut ensure_label = CodeGeneratorPreVisitBytecodesClosure::<BC> { this_: self.this_, no_gc: self.no_gc };
        <T as ForEachOperandOfType<BC, Ptr<CodeGeneratorPreVisitBytecodesClosure<BC>>, U, N, M, K, L>>::for_each_operand_of_type(ensure_label.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGeneratorPreVisitBytecodesClosure<const BC: u8> {
    pub this_: Ptr<CodeGenerator>,
    pub no_gc: Ptr<DisallowGarbageCollection>,
}

impl<const BC: u8> CodeGeneratorPreVisitBytecodesClosure<BC> {
    #[inline]
    pub unsafe fn call<const OPERAND: i32, T: Copy, const N: i32>(&self)
    where
        T: Get<u32, OPERAND, N>,
    {
        let pc = self.this_.iter.current_address();
        let offset = <T as Get<u32, OPERAND, N>>::get(pc, *self.no_gc);
        check_lt!(
            offset,
            *Ptr::to(&mut self.this_.bytecode.ulength()).value_move(),
            c"offset < bytecode_->ulength().value()"
        );
        if !self.this_.jump_targets.contains(offset as i32) {
            self.this_.jump_targets.add(offset as i32);
            let label = self.this_.labels.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::PushBacktrack as u8 }> {
    #[inline]
    pub unsafe fn call_label(&self) {
        let pc = self.this_.iter.current_address();
        let offset = BytecodeOperandsBase1::<
            { Bytecode::PushBacktrack as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(pc, *self.no_gc);
        check_lt!(
            offset,
            *Ptr::to(&mut self.this_.bytecode.ulength()).value_move(),
            c"offset < bytecode_->ulength().value()"
        );
        if !self.this_.jump_targets.contains(offset as i32) {
            self.this_.jump_targets.add(offset as i32);
            // DCHECK(!indirect_jump_targets.Contains(offset));
            self.this_.indirect_jump_targets.add(offset as i32);
            let label = self.this_.labels.offset(offset as isize);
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
    unsafe fn get(pc: Ptr<u8>, no_gc: DisallowGarbageCollection) -> T;
}

impl CodeGenerator {
    pub unsafe fn visit_bytecodes(&self) {
        while !self.iter.done() && !self.has_unsupported_bytecode {
            if self.jump_targets.contains(self.iter.current_offset() as i32) {
                if self.indirect_jump_targets.contains(self.iter.current_offset() as i32) {
                    self.masm.dyn_bind_jump_target(self.labels.offset(self.iter.current_offset() as isize));
                } else {
                    self.masm.bind(self.labels.offset(self.iter.current_offset() as isize));
                }
            }
            Bytecodes::dispatch_on_bytecode_visit_bytecodes_closure(
                self.iter.current_bytecode(),
                Ptr::to(&mut VisitBytecodesClosure { this_: self.p() }),
            );
            self.iter.advance();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitBytecodesClosure {
    pub this_: Ptr<CodeGenerator>,
}

impl VisitBytecodesClosure {
    #[inline]
    pub unsafe fn call<const BC: u8>(&self)
    where
        CodeGenerator: Visit<BC>,
    {
        <CodeGenerator as Visit<BC>>::visit(&self.this_);
    }
}

pub trait Visit<const BC: u8>: Sized {
    unsafe fn visit(&self);
}

impl CodeGenerator {
    // DCHECK(jump_targets.Contains(offset));
    pub unsafe fn get_label(&self, offset: u32) -> Ptr<Label> { self.labels.offset(offset as isize) }

    pub unsafe fn native_masm(&self) -> Ptr<MacroAssembler> {
        let masm = self.masm.masm();
        rt::dcheck!(!masm.is_null());
        masm
    }
}
