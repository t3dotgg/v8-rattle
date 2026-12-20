// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/instruction-selection-normalization-reducer.h

use crate::lib::tuple::tuple_2_2;
use crate::lib::utility::swap_mut;
use crate::src::base::template_meta_programming::list::{List1GraphVisitor, List1WasmJSLoweringReducer};
use crate::src::compiler::turboshaft::uniform_reducer_adapter;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, AssemblerMaglevAssertTypesReducer,
    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer,
    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    AssemblerOpInterfaceMaglevAssertTypesReducer, EmitProjectionReducer, GraphEmitter, ReduceComparison,
    ReduceWordBinop, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy};
use crate::src::compiler::turboshaft::copying_phase::ReduceSimd128Binop;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::Get;
use crate::src::compiler::turboshaft::index::{Any, ConstOrV, Float, Simd128, Untagged, V, Word, Word32};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ComparisonOp, ComparisonOpKind, OPERATION_T_OPCODE, Opcode, Operation, Simd128BinopOpKind,
    TaggedBitcastOp, TryChangeOp, WordBinopOp, WordBinopOpKind,
};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, WordRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceComparisonWithLeft, ReduceSimd128BinopWithLeft, UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::utils::{any_of, eq, should_skip_optimization_step};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::copies::base::bits::which_power_of_two_isize;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
    AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
};

// InstructionSelectionNormalizationReducer performs some normalization of the
// graph in order to simplify Instruction Selection. It should run only once,
// right before Instruction Selection. The normalizations currently performed
// are:
//
//  * Making sure that Constants are on the right-hand side of commutative
//    binary operations.
//
//  * Replacing multiplications by small powers of 2 with shifts.
//
//  * Folding additions and subtractions of 0.
//
//  * Splitting widening SIMD loads into 64-bit zero-extending loads and
//    low-half extensions on ARM64.
//
//  * Decomposing SIMD dot products of widening extensions into ExtMul
//    operations and pairwise adds.
//
//  * Combining SIMD multiply + pairwise add patterns into ARM64 dot products.
//
//  * Canonicalizing SIMD multiplications of matching widening extensions into
//    ExtMul operations.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelectionNormalizationReducer<Next> {
    pub base: Next,
}

impl<T: Copy> InstructionSelectionNormalizationReducer<EmitProjectionReducer<T>> {
    #[inline]
    pub unsafe fn construct<U: Copy>(this: *mut Self)
    where
        T: Construct<U, (), (), (), (), (), (), (), (), ()>,
    {
        EmitProjectionReducer::<T>::construct::<U, ()>(this as *mut EmitProjectionReducer<T>);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy,
    {
        EmitProjectionReducer::<T>::destroy(this as *mut EmitProjectionReducer<T>);
    }

    #[inline]
    pub unsafe fn asm<U: Copy>(this: *mut Self) -> *mut U {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut U
    }

    /// Return true if {index} is a literal ConsantOp.
    #[inline]
    pub unsafe fn is_simple_constant<U: Copy>(this: *mut Self, index: V<Any>) -> bool
    where
        U: Get,
    {
        Operation::is::<{ OPERATION_T_OPCODE as u8 }>(<U as Get>::get(Self::asm::<U>(this), index.base))
    }

    /// Return true if {index} is a ConstantOp or a (chain of) Change/Cast/Bitcast
    /// of a ConstantOp. Such an operation is succeptible to be recognized as a
    /// constant by the instruction selector, and as such should rather be on the
    /// right-hande side of commutative binops.
    #[inline]
    pub unsafe fn is_complex_constant<U: Copy>(this: *mut Self, index: V<Any>) -> bool
    where
        U: Get,
    {
        let op = <U as Get>::get(Self::asm::<U>(this), index.base);
        match (*op).opcode {
            Opcode::Constant => true,
            Opcode::Change => Self::is_complex_constant::<U>(
                this,
                V::<Any>::from_v::<Untagged>(ChangeOp::input::<Untagged>(Operation::cast::<ChangeOp>(op))),
            ),
            Opcode::TaggedBitcast => Self::is_complex_constant::<U>(
                this,
                V::<Any>::from_op_index(TaggedBitcastOp::input(Operation::cast::<TaggedBitcastOp>(op))),
            ),
            Opcode::TryChange => Self::is_complex_constant::<U>(
                this,
                V::<Any>::from_v::<Float>(TryChangeOp::input(Operation::cast::<TryChangeOp>(op))),
            ),
            _ => false,
        }
    }
}

impl<T: Copy, U: Copy> Construct<U, (), (), (), (), (), (), (), (), ()>
    for InstructionSelectionNormalizationReducer<EmitProjectionReducer<T>>
where
    T: Construct<U, (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) {
        InstructionSelectionNormalizationReducer::<EmitProjectionReducer<T>>::construct::<U>(this)
    }
}

impl<T: Copy> Destroy for InstructionSelectionNormalizationReducer<EmitProjectionReducer<T>>
where
    T: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        InstructionSelectionNormalizationReducer::<EmitProjectionReducer<T>>::destroy(this)
    }
}

impl
    InstructionSelectionNormalizationReducer<
        EmitProjectionReducer<
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >,
    >
{
    #[cfg(not(feature = "libv8.so"))]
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
                return AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::shift_left(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this)), left, ConstOrV::<Word32, u32>::new(which_power_of_two_isize(cst) as u32), rep);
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

    #[inline]
    pub unsafe fn reduce_comparison(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<Word32> {
        if ComparisonOp::is_commutative(kind) {
            if !Self::is_simple_constant::<
                AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >(this, right)
                && Self::is_simple_constant::<
                    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                >(this, left)
            {
                swap_mut::<V<Any>>(&raw mut left, &raw mut right);
            } else if !Self::is_complex_constant::<
                AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >(this, right)
                && Self::is_complex_constant::<
                    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                >(this, left)
            {
                swap_mut::<V<Any>>(&raw mut left, &raw mut right);
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::reduce_comparison::<
            V<Any>,
            RegisterRepresentation,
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

    #[inline]
    pub unsafe fn reduce_simd128_binop(
        this: *mut Self,
        left: V<Simd128>,
        right: V<Simd128>,
        kind: Simd128BinopOpKind,
    ) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::reduce_simd128_binop::<
            V<Simd128>,
            EmitProjectionReducer<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
            left,
            right,
            kind,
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
    #[cfg(not(feature = "libv8.so"))]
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
                return AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::shift_left(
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

    #[inline]
    pub unsafe fn reduce_comparison(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<Word32> {
        if ComparisonOp::is_commutative(kind) {
            if !Self::is_simple_constant::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this, right)
                && Self::is_simple_constant::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this, left)
            {
                swap_mut::<V<Any>>(&raw mut left, &raw mut right);
            } else if !Self::is_complex_constant::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                this, right,
            ) && Self::is_complex_constant::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(
                this, left,
            ) {
                swap_mut::<V<Any>>(&raw mut left, &raw mut right);
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >::reduce_comparison::<
            V<Any>,
            RegisterRepresentation,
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

    #[inline]
    pub unsafe fn reduce_simd128_binop(
        this: *mut Self,
        left: V<Simd128>,
        right: V<Simd128>,
        kind: Simd128BinopOpKind,
    ) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >::reduce_simd128_binop::<
            V<Simd128>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>,
                >,
            >,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>,
                >,
            >,
            (),
            (),
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
            left,
            right,
            kind,
        ))
    }
}

impl
    InstructionSelectionNormalizationReducer<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
    >
{
    #[cfg(not(feature = "libv8.so"))]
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
                return AssemblerOpInterfaceMaglevAssertTypesReducer::shift_left(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                    left,
                    ConstOrV::<Word32, u32>::new(which_power_of_two_isize(cst) as u32),
                    rep,
                );
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_word_binop::<V<Word>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>, AssemblerMaglevAssertTypesReducer>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_comparison(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<Word32> {
        if ComparisonOp::is_commutative(kind) {
            if !Self::is_simple_constant::<AssemblerMaglevAssertTypesReducer>(this, right)
                && Self::is_simple_constant::<AssemblerMaglevAssertTypesReducer>(this, left)
            {
                swap_mut::<V<Any>>(&raw mut left, &raw mut right);
            } else if !Self::is_complex_constant::<AssemblerMaglevAssertTypesReducer>(this, right)
                && Self::is_complex_constant::<AssemblerMaglevAssertTypesReducer>(this, left)
            {
                swap_mut::<V<Any>>(&raw mut left, &raw mut right);
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_comparison::<V<Any>, RegisterRepresentation, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>, AssemblerMaglevAssertTypesReducer>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_simd128_binop(
        this: *mut Self,
        left: V<Simd128>,
        right: V<Simd128>,
        kind: Simd128BinopOpKind,
    ) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_simd128_binop::<V<Simd128>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, AssemblerMaglevAssertTypesReducer, GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>>, AssemblerMaglevAssertTypesReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>>, (), (), (), ()>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, left, right, kind))
    }
}

#[cfg(feature = "unittests")]
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>> as ReduceWordBinop<(), (), (), (), (), ()>: reduce_word_binop(this: *mut Self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = InstructionSelectionNormalizationReducer::<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>>::reduce_word_binop);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>> as ReduceWordBinop<(), (), (), (), (), ()>: reduce_word_binop(this: *mut Self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = InstructionSelectionNormalizationReducer::<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>::reduce_word_binop);
#[cfg(feature = "unittests")]
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>> as ReduceWordBinop<(), (), (), (), (), ()>: reduce_word_binop(this: *mut Self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = InstructionSelectionNormalizationReducer::<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>>::reduce_word_binop);
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>>> as uniform_reducer_adapter::ReduceWordBinop: reduce_word_binop(this: *mut Self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = InstructionSelectionNormalizationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>>>::reduce_word_binop);
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>> as uniform_reducer_adapter::ReduceWordBinop: reduce_word_binop(this: *mut Self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = InstructionSelectionNormalizationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>>::reduce_word_binop);
#[cfg(feature = "unittests")]
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>> as ReduceComparison<(), ()>: reduce_comparison(this: *mut Self, left: V<Any>, right: V<Any>, kind: ComparisonOpKind, rep: RegisterRepresentation) -> V<Word32> = InstructionSelectionNormalizationReducer::<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>>::reduce_comparison);
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>> as ReduceComparison<(), ()>: reduce_comparison(this: *mut Self, left: V<Any>, right: V<Any>, kind: ComparisonOpKind, rep: RegisterRepresentation) -> V<Word32> = InstructionSelectionNormalizationReducer::<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>::reduce_comparison);
#[cfg(feature = "unittests")]
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>> as ReduceComparison<(), ()>: reduce_comparison(this: *mut Self, left: V<Any>, right: V<Any>, kind: ComparisonOpKind, rep: RegisterRepresentation) -> V<Word32> = InstructionSelectionNormalizationReducer::<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>>::reduce_comparison);
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>>> as ReduceComparisonWithLeft: reduce_comparison(this: *mut Self, left: V<Any>, right: V<Any>, kind: ComparisonOpKind, rep: RegisterRepresentation) -> V<Word32> = InstructionSelectionNormalizationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>>>::reduce_comparison);
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>> as ReduceComparisonWithLeft: reduce_comparison(this: *mut Self, left: V<Any>, right: V<Any>, kind: ComparisonOpKind, rep: RegisterRepresentation) -> V<Word32> = InstructionSelectionNormalizationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>>::reduce_comparison);
#[cfg(feature = "unittests")]
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>> as ReduceSimd128Binop: reduce_simd128_binop(this: *mut Self, left: V<Simd128>, right: V<Simd128>, kind: Simd128BinopOpKind) -> V<Simd128> = InstructionSelectionNormalizationReducer::<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>>::reduce_simd128_binop);
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>> as ReduceSimd128Binop: reduce_simd128_binop(this: *mut Self, left: V<Simd128>, right: V<Simd128>, kind: Simd128BinopOpKind) -> V<Simd128> = InstructionSelectionNormalizationReducer::<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>::reduce_simd128_binop);
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>>> as ReduceSimd128BinopWithLeft: reduce_simd128_binop(this: *mut Self, left: V<Simd128>, right: V<Simd128>, kind: Simd128BinopOpKind) -> V<Simd128> = InstructionSelectionNormalizationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>>>::reduce_simd128_binop);
rt::forward!(InstructionSelectionNormalizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>> as ReduceSimd128BinopWithLeft: reduce_simd128_binop(this: *mut Self, left: V<Simd128>, right: V<Simd128>, kind: Simd128BinopOpKind) -> V<Simd128> = InstructionSelectionNormalizationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>>::reduce_simd128_binop);

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/instruction_selection_normalization_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
