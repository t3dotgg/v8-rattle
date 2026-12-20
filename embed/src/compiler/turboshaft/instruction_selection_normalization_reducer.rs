// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/instruction-selection-normalization-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/instruction_selection_normalization_reducer.rs, or alone.

use super::*;

impl
    InstructionSelectionNormalizationReducer<
        EmitProjectionReducer<
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_word_binop(
        this: *mut Self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        // Putting constant on the right side.
        if WordBinopOp::is_commutative_with_kind(kind) {
            if !Self::is_simple_constant::<
                AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >(this, V::<Any>::from_v::<Word>(right))
                && Self::is_simple_constant::<
                    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                >(this, V::<Any>::from_v::<Word>(left))
            {
                swap_mut::<V<Word>>(&raw mut left, &raw mut right);
            } else if !Self::is_complex_constant::<
                AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >(this, V::<Any>::from_v::<Word>(right))
                && Self::is_complex_constant::<
                    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                >(this, V::<Any>::from_v::<Word>(left))
            {
                swap_mut::<V<Word>>(&raw mut left, &raw mut right);
            }
        }
        if eq::<WordBinopOpKind>(
            kind,
            any_of::<tuple_2_2<*const WordBinopOpKind, *const WordBinopOpKind>>::new(
                &WordBinopOpKind::Add,
                &WordBinopOpKind::Sub,
            ),
        ) && (*AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::matcher(
            (Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this)
                as *const u8)
                .add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        ))
        .match_integral_zero(V::<Any>::from_v::<Word>(right))
        {
            return left;
        }
        // Transforming multiplications by power of two constants into shifts
        if matches!(kind, WordBinopOpKind::Mul) {
            let mut cst: isize = 0;
            if (*AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::matcher((Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this) as *const u8).add(size_of::<AssemblerData>()) as *const AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer)).match_power_of_two_word_constant(V::<Any>::from_v::<Word>(right), &raw mut cst, rep) && cst < rep.base.base.bit_width() as isize {
                return AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::shift_left_2(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this)), left, ConstOrV::<Word32, u32>::new(which_power_of_two_isize(cst) as u32), rep);
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::reduce_word_binop::<
            V<Word>,
            EmitProjectionReducer<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
            left,
            right,
            kind,
            rep,
        ))
    }
}

impl
    InstructionSelectionNormalizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_word_binop(
        this: *mut Self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        // Putting constant on the right side.
        if WordBinopOp::is_commutative_with_kind(kind) {
            if !Self::is_simple_constant::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                this,
                V::<Any>::from_v::<Word>(right),
            ) && Self::is_simple_constant::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                this,
                V::<Any>::from_v::<Word>(left),
            ) {
                swap_mut::<V<Word>>(&raw mut left, &raw mut right);
            } else if !Self::is_complex_constant::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                this,
                V::<Any>::from_v::<Word>(right),
            ) && Self::is_complex_constant::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                this,
                V::<Any>::from_v::<Word>(left),
            ) {
                swap_mut::<V<Word>>(&raw mut left, &raw mut right);
            }
        }
        if eq::<WordBinopOpKind>(
            kind,
            any_of::<tuple_2_2<*const WordBinopOpKind, *const WordBinopOpKind>>::new(
                &WordBinopOpKind::Add,
                &WordBinopOpKind::Sub,
            ),
        ) && (*AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::matcher(
            (Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this) as *const u8)
                .add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer,
        ))
        .match_integral_zero(V::<Any>::from_v::<Word>(right))
        {
            return left;
        }
        // Transforming multiplications by power of two constants into shifts
        if matches!(kind, WordBinopOpKind::Mul) {
            let mut cst: isize = 0;
            if (*AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::matcher(
                (Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this) as *const u8)
                    .add(size_of::<AssemblerData>())
                    as *const AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer,
            ))
            .match_power_of_two_word_constant(V::<Any>::from_v::<Word>(right), &raw mut cst, rep)
                && cst < rep.base.base.bit_width() as isize
            {
                return AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::shift_left_2(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                    >(this)),
                    left,
                    ConstOrV::<Word32, u32>::new(which_power_of_two_isize(cst) as u32),
                    rep,
                );
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >::reduce_word_binop::<
            V<Word>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
            left,
            right,
            kind,
            rep,
        ))
    }
}

impl
    InstructionSelectionNormalizationReducer<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_word_binop(
        this: *mut Self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        // Putting constant on the right side.
        if WordBinopOp::is_commutative_with_kind(kind) {
            if !Self::is_simple_constant::<AssemblerMaglevAssertTypesReducer>(this, V::<Any>::from_v::<Word>(right))
                && Self::is_simple_constant::<AssemblerMaglevAssertTypesReducer>(this, V::<Any>::from_v::<Word>(left))
            {
                swap_mut::<V<Word>>(&raw mut left, &raw mut right);
            } else if !Self::is_complex_constant::<AssemblerMaglevAssertTypesReducer>(
                this,
                V::<Any>::from_v::<Word>(right),
            ) && Self::is_complex_constant::<AssemblerMaglevAssertTypesReducer>(
                this,
                V::<Any>::from_v::<Word>(left),
            ) {
                swap_mut::<V<Word>>(&raw mut left, &raw mut right);
            }
        }
        if eq::<WordBinopOpKind>(
            kind,
            any_of::<tuple_2_2<*const WordBinopOpKind, *const WordBinopOpKind>>::new(
                &WordBinopOpKind::Add,
                &WordBinopOpKind::Sub,
            ),
        ) && (*AssemblerOpInterfaceMaglevAssertTypesReducer::matcher(
            (Self::asm::<AssemblerMaglevAssertTypesReducer>(this) as *const u8).add(size_of::<AssemblerData>())
                as *const AssemblerOpInterfaceMaglevAssertTypesReducer,
        ))
        .match_integral_zero(V::<Any>::from_v::<Word>(right))
        {
            return left;
        }
        // Transforming multiplications by power of two constants into shifts
        if matches!(kind, WordBinopOpKind::Mul) {
            let mut cst: isize = 0;
            if (*AssemblerOpInterfaceMaglevAssertTypesReducer::matcher(
                (Self::asm::<AssemblerMaglevAssertTypesReducer>(this) as *const u8).add(size_of::<AssemblerData>())
                    as *const AssemblerOpInterfaceMaglevAssertTypesReducer,
            ))
            .match_power_of_two_word_constant(V::<Any>::from_v::<Word>(right), &raw mut cst, rep)
                && cst < rep.base.base.bit_width() as isize
            {
                return AssemblerOpInterfaceMaglevAssertTypesReducer::shift_left_2(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                    left,
                    ConstOrV::<Word32, u32>::new(which_power_of_two_isize(cst) as u32),
                    rep,
                );
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_word_binop::<V<Word>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>, AssemblerMaglevAssertTypesReducer>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, left, right, kind, rep))
    }
}

rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>> as ReduceWordBinop<(), (), (), (), (), (), ()>: reduce_word_binop(this: *mut Self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = InstructionSelectionNormalizationReducer::<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>::reduce_word_binop);
