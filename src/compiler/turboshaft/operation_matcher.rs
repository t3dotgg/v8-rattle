// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/operation-matcher.h

use std::marker::PhantomData;
use crate::lib::math::isnan_f64;
use crate::lib::optional::optional_2;
use crate::lib::tuple::tuple_2;
use crate::lib::variant::{
    UnionTriviallyAvailable, UnionTriviallyAvailable_3, VariantOpIndex, VariantOpIndexU32, __traits, __traits_3,
    __union_0, get_mut, variant_3,
};
use crate::src::base::small_vector;
use crate::src::base::macros::bit_cast;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::compiler::turboshaft::{index, utils};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    Any, AnyOrNone, Float, OpIndex, Untagged, V, VTraitsFloat32, VTraitsWord32, VTraitsWord64, Word, Word32, Word64,
    WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ChangeOpAssumption, ChangeOpKind, ComparisonOp, ComparisonOpKind, ConstantOp, ConstantOpKind,
    ConstantOpStorage, FloatBinopOp, FloatBinopOpKind, FloatUnaryOp, FloatUnaryOpKind, Input, OPERATION_T_OPCODE,
    Operation, OperationT, PhiOp, ShiftOp, ShiftOpKind, WordBinopOp, WordBinopOpKind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, RegisterRepresentation, WordRepresentation, eq, ne,
};
use crate::src::compiler::turboshaft::utils::any_of;
use crate::src::copies::base::bits::is_power_of_two_isize;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::heap_object::HeapObject;
use crate::src::utils::boxed_float::{Float32, Float64};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatch<T, U = f32> {
    pub v: variant_3<
        __traits<ValueMatchWildcard<T>, OpIndex, Ptr<OpIndex>, U>,
        __union_0<UnionTriviallyAvailable<2, Ptr<OpIndex>, U, 3, 4>, OpIndex, ValueMatchWildcard<T>>,
    >,
    pub _of: PhantomData<(T, U)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatchWildcard<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy, U: Copy> ValueMatch<T, U> {
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn new(index: Ptr<V<T>>) -> Self {
        Self { v: variant_3::from_2::<_, Ptr<Ptr<V<T>>>>(index), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn bind(&self, matched: OpIndex, matcher: Ptr<OperationMatcher>) {
        // DCHECK(matches(matched, matcher));
        if self.v.index() == 2 {
            *(*get_mut::<2, _, Ptr<OpIndex>, ()>(self.v.p())).m() = matched;
        }
    }
}

impl ValueMatch<Word32, u32> {
    #[inline]
    pub unsafe fn from_u32(constant: u32) -> Self {
        Self { v: VariantOpIndexU32::from_u32(constant), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn matches(&self, matched: OpIndex, matcher: Ptr<OperationMatcher>) -> bool {
        match self.v.index() {
            0 => return true,
            1 => return (*get_mut::<1, _, OpIndex, ()>(self.v.p())).eq(matched),
            2 => return true,
            3 => {
                let c = matcher.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::from_op_index(matched));
                if c.is_null() {
                    return false;
                }
                if ne(c.rep.base, VTraitsWord32::REP.base.base) {
                    return false;
                }
                // TODO: Need to fix this for handles and such...
                return c.storage.integral
                    == ConstantOpStorage::new(*get_mut::<3, _, u32, ()>(self.v.p()) as usize).integral;
            }
            _ => {}
        }
        // unreachable
        false
    }
}

impl<T: Copy, U: Copy> New<T> for ValueMatch<T, U> {
    #[inline(always)]
    unsafe fn new(index: Ptr<V<T>>) -> Self { ValueMatch::<T, U>::new(index) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatchWord {
    pub v: VariantOpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatchWildcardWord {
    pub _empty: u8,
}

impl ValueMatchWord {
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn new(index: Ptr<V<Word>>) -> Self { Self { v: VariantOpIndex::from_2::<_, Ptr<Ptr<V<Word>>>>(index) } }

    #[inline]
    pub unsafe fn matches(&self, matched: OpIndex, matcher: Ptr<OperationMatcher>) -> bool {
        if self.v.index() == 1 {
            return (*get_mut::<1, _, OpIndex, ()>(self.v.p())).eq(matched);
        }
        true
    }

    #[inline]
    pub unsafe fn bind(&self, matched: OpIndex, matcher: Ptr<OperationMatcher>) {
        // DCHECK(matches(matched, matcher));
        if self.v.index() == 2 {
            *(*get_mut::<2, _, Ptr<OpIndex>, ()>(self.v.p())).m() = matched;
        }
    }
}

rt::forward!(ValueMatchWord as New<Word>: new(index: Ptr<V<Word>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionMatch<T> {
    pub v: variant_3<
        __traits_3<OptionMatchWildcard<T>, T, Ptr<T>>,
        __union_0<UnionTriviallyAvailable_3<2, Ptr<T>, 3>, T, OptionMatchWildcard<T>>,
    >,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionMatchWildcard<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> OptionMatch<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            v: variant_3::from_0::<_, OptionMatchWildcard<T>>(OptionMatchWildcard::<T> { _empty: 0, _of: PhantomData }),
        }
    }

    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn from_value(value: T) -> Self { Self { v: variant_3::new::<_, Ptr<T>>(value) } }

    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn from_ptr(value: Ptr<T>) -> Self { Self { v: variant_3::from_2::<_, Ptr<Ptr<T>>>(value) } }

    #[inline]
    pub unsafe fn bind(&self, matched: Ptr<T>) {
        // DCHECK(matches(matched));
        if self.v.index() == 2 {
            *(*get_mut::<2, _, Ptr<T>, ()>(self.v.p())).m() = *matched;
        }
    }
}

impl OptionMatch<ChangeOpAssumption> {
    #[inline]
    pub unsafe fn matches(&self, matched: Ptr<ChangeOpAssumption>) -> bool {
        if self.v.index() == 1 {
            return *get_mut::<1, _, ChangeOpAssumption, ()>(self.v.p()) == *matched;
        }
        true
    }
}

impl OptionMatch<ChangeOpKind> {
    #[inline]
    pub unsafe fn matches(&self, matched: Ptr<ChangeOpKind>) -> bool {
        if self.v.index() == 1 {
            return *get_mut::<1, _, ChangeOpKind, ()>(self.v.p()) == *matched;
        }
        true
    }
}

impl OptionMatch<RegisterRepresentation> {
    #[inline]
    pub unsafe fn matches(&self, matched: Ptr<RegisterRepresentation>) -> bool {
        if self.v.index() == 1 {
            return eq(get_mut::<1, _, RegisterRepresentation, ()>(self.v.p()).base, matched.base);
        }
        true
    }
}

impl OptionMatch<WordBinopOpKind> {
    #[inline]
    pub unsafe fn matches(&self, matched: Ptr<WordBinopOpKind>) -> bool {
        if self.v.index() == 1 {
            return *get_mut::<1, _, WordBinopOpKind, ()>(self.v.p()) == *matched;
        }
        true
    }
}

impl OptionMatch<WordRepresentation> {
    #[inline]
    pub unsafe fn matches(&self, matched: Ptr<WordRepresentation>) -> bool {
        if self.v.index() == 1 {
            return eq(get_mut::<1, _, WordRepresentation, ()>(self.v.p()).base.base, matched.base.base);
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationMatcher {
    pub graph: Ptr<Graph>,
}

impl OperationMatcher {
    #[inline]
    pub unsafe fn new(graph: Ptr<Graph>) -> Self { Self { graph } }

    #[inline]
    pub unsafe fn is<const N: u8>(self, op_idx: V<AnyOrNone>) -> bool { self.graph.get(op_idx.base).is::<N>() }

    #[inline]
    pub unsafe fn is_op_mask_t<const N: usize, const M: usize>(self, op_idx: V<AnyOrNone>) -> bool {
        self.graph.get(op_idx.base).is_op_mask_t::<N, M>()
    }

    #[inline]
    pub unsafe fn try_cast<Op: Copy, const N: u8>(self, op_idx: V<AnyOrNone>) -> Ptr<Op> {
        self.graph.get(op_idx.base).try_cast::<Op, N>()
    }

    #[inline]
    pub unsafe fn try_cast_op_mask_t<T: Copy, const N: usize, const M: usize>(self, op_idx: V<AnyOrNone>) -> Ptr<T> {
        self.graph.get(op_idx.base).try_cast_op_mask_t::<T, N, M>()
    }

    #[inline]
    pub unsafe fn cast<T: Copy>(self, op_idx: V<AnyOrNone>) -> Ptr<T> { (*self.graph.get(op_idx.base)).cast::<T>() }

    #[inline]
    pub unsafe fn match_change<T: Copy, U: Copy>(
        &self,
        matched: V<Any>,
        input: ValueMatch<T, U>,
        kind: OptionMatch<ChangeOpKind>,
        assumption: OptionMatch<ChangeOpAssumption>,
        from: OptionMatch<RegisterRepresentation>,
        to: OptionMatch<RegisterRepresentation>,
    ) -> bool
    where
        ValueMatch<T, U>: Matches,
    {
        let op =
            self.try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if <ValueMatch<T, U> as Matches>::matches(&input, op.input::<Untagged>().base, self.p())
            && kind.matches(op.kind.p())
            && assumption.matches(op.assumption.p())
            && from.matches(op.from.p())
            && to.matches(op.to.p())
        {
            input.bind(op.input::<Untagged>().base, self.p());
            kind.bind(op.kind.p());
            assumption.bind(op.assumption.p());
            from.bind(op.from.p());
            to.bind(op.to.p());
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_word_binop<const N: usize, T: Copy>(
        &self,
        matched: V<Any>,
        left: ValueMatch<WordWithBits<N>, T>,
        right: ValueMatch<WordWithBits<N>, T>,
        kind: OptionMatch<WordBinopOpKind>,
        rep: OptionMatch<WordRepresentation>,
    ) -> bool
    where
        ValueMatch<WordWithBits<N>, T>: Matches,
    {
        let op = self
            .try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if <ValueMatch<WordWithBits<N>, T> as Matches>::matches(&left, op.left().base, self.p())
            && <ValueMatch<WordWithBits<N>, T> as Matches>::matches(&right, op.right().base, self.p())
            && kind.matches(op.kind.p())
            && rep.matches(op.rep.p())
        {
            left.bind(op.left().base, self.p());
            right.bind(op.right().base, self.p());
            kind.bind(op.kind.p());
            rep.bind(op.rep.p());
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_word_add<T: Copy, U: Copy>(
        &self,
        matched: V<Any>,
        left: Ptr<V<T>>,
        right: Ptr<V<T>>,
        rep: WordRepresentation,
    ) -> bool
    where
        Self: MatchWordBinop<U, T>,
        U: New<T>,
    {
        <Self as MatchWordBinop<U, T>>::match_word_binop(
            self,
            matched,
            <U as New<T>>::new(left),
            <U as New<T>>::new(right),
            OptionMatch::from_value(WordBinopOpKind::Add),
            OptionMatch::from_value(rep),
        )
    }

    #[inline]
    pub unsafe fn match_word_sub<T: Copy, U: Copy>(
        &self,
        matched: V<Any>,
        left: Ptr<V<T>>,
        right: Ptr<V<T>>,
        rep: WordRepresentation,
    ) -> bool
    where
        Self: MatchWordBinop<U, T>,
        U: New<T>,
    {
        <Self as MatchWordBinop<U, T>>::match_word_binop(
            self,
            matched,
            <U as New<T>>::new(left),
            <U as New<T>>::new(right),
            OptionMatch::from_value(WordBinopOpKind::Sub),
            OptionMatch::from_value(rep),
        )
    }

    #[inline]
    pub unsafe fn match_bitwise_and<T: Copy, U: Copy>(
        &self,
        matched: V<Any>,
        left: Ptr<V<T>>,
        right: Ptr<V<T>>,
        rep: WordRepresentation,
    ) -> bool
    where
        Self: MatchWordBinop<U, T>,
        U: New<T>,
    {
        <Self as MatchWordBinop<U, T>>::match_word_binop(
            self,
            matched,
            <U as New<T>>::new(left),
            <U as New<T>>::new(right),
            OptionMatch::from_value(WordBinopOpKind::BitwiseAnd),
            OptionMatch::from_value(rep),
        )
    }

    #[inline]
    pub unsafe fn match_bitwise_and_with_constant<const N: usize, T: Copy>(
        &self,
        matched: V<Any>,
        value: Ptr<V<WordWithBits<N>>>,
        constant: Ptr<usize>,
        rep: WordRepresentation,
    ) -> bool
    where
        ValueMatch<WordWithBits<N>, T>: Matches,
        V<Any>: small_vector::New<V<WordWithBits<N>>, WordWithBits<N>>,
    {
        let mut left = V::<WordWithBits<N>>::new();
        let mut right = V::<WordWithBits<N>>::new();
        if !self.match_bitwise_and::<_, ValueMatch<WordWithBits<N>, T>>(matched, left.p(), right.p(), rep) {
            return false;
        }
        if self.match_integral_word_constant_usize(
            <V<Any> as small_vector::New<V<WordWithBits<N>>, WordWithBits<N>>>::new(right),
            rep,
            constant,
            Ptr::null(),
        ) {
            *value.m() = left;
            return true;
        } else if self.match_integral_word_constant_usize(
            <V<Any> as small_vector::New<V<WordWithBits<N>>, WordWithBits<N>>>::new(left),
            rep,
            constant,
            Ptr::null(),
        ) {
            *value.m() = right;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_constant_right_shift<T: Copy>(
        self,
        matched: V<Any>,
        input: Ptr<V<T>>,
        rep: WordRepresentation,
        amount: Ptr<i32>,
    ) -> bool
    where
        OperationT<ShiftOp>: Input<T>,
    {
        // DCHECK(IsValidTypeFor<T>(rep));
        let op = self.try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && ShiftOp::is_right_shift(op.kind)
            && eq(op.rep.base.base, rep.base.base)
            && self.match_integral_word32_constant(V::from_v_word32_word_with_bits(op.right()), rhs_constant.p())
            && rhs_constant < rep.bit_width() as u32
        {
            *input.m() = op.left::<T>();
            *amount.m() = rhs_constant as i32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_constant_shift_right_arithmetic_shift_out_zeros<T: Copy>(
        self,
        matched: V<Any>,
        input: Ptr<V<T>>,
        rep: WordRepresentation,
        amount: Ptr<u16>,
    ) -> bool
    where
        OperationT<ShiftOp>: Input<T>,
    {
        // DCHECK(IsValidTypeFor<T>(rep));
        let op = self.try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && matches!(op.kind, ShiftOpKind::ShiftRightArithmeticShiftOutZeros)
            && eq(op.rep.base.base, rep.base.base)
            && self.match_integral_word32_constant(V::from_v_word32_word_with_bits(op.right()), rhs_constant.p())
            && (rhs_constant as usize) < rep.bit_width() as usize
        {
            *input.m() = op.left::<T>();
            *amount.m() = rhs_constant as u16;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn get(self, op_idx: V<AnyOrNone>) -> Ptr<Operation> { self.graph.get(op_idx.base) }

    #[inline]
    pub unsafe fn match_zero(self, matched: V<Any>) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        match op.kind {
            ConstantOpKind::Word32 | ConstantOpKind::Word64 => op.integral() == 0,
            ConstantOpKind::Float32 => op.float32().get_scalar() == 0.0,
            ConstantOpKind::Float64 => op.float64().get_scalar() == 0.0,
            ConstantOpKind::Smi => op.smi().value() == 0,
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn match_integral_zero(self, matched: V<Any>) -> bool {
        let mut constant: isize = 0;
        self.match_signed_integral_constant(matched, constant.p()) && constant == 0
    }

    #[inline]
    pub unsafe fn match_smi_zero(self, matched: V<Any>) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if !matches!(op.kind, ConstantOpKind::Smi) {
            return false;
        }
        op.smi().value() == 0
    }

    #[inline]
    pub unsafe fn match_float32_constant(self, matched: V<Any>, constant: Ptr<f32>) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if !matches!(op.kind, ConstantOpKind::Float32) {
            return false;
        }
        *constant.m() = op.storage.float32().get_scalar();
        true
    }

    #[inline]
    pub unsafe fn match_float32_constant_float32(self, matched: V<Any>, constant: Ptr<Float32>) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if !matches!(op.kind, ConstantOpKind::Float32) {
            return false;
        }
        *constant.m() = *op.storage.float32();
        true
    }

    #[inline]
    pub unsafe fn match_float64_constant(self, matched: V<Any>, constant: Ptr<f64>) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if !matches!(op.kind, ConstantOpKind::Float64) {
            return false;
        }
        *constant.m() = op.storage.float64().get_scalar();
        true
    }

    #[inline]
    pub unsafe fn match_float64_constant_float64(self, matched: V<Any>, constant: Ptr<Float64>) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if !matches!(op.kind, ConstantOpKind::Float64) {
            return false;
        }
        *constant.m() = *op.storage.float64();
        true
    }

    #[inline]
    pub unsafe fn match_float(self, matched: V<Any>, value: Ptr<f64>) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if matches!(op.kind, ConstantOpKind::Float64) {
            *value.m() = op.storage.float64().get_scalar();
            return true;
        } else if matches!(op.kind, ConstantOpKind::Float32) {
            *value.m() = op.storage.float32().get_scalar() as f64;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_float_f64(self, matched: V<Any>, value: f64) -> bool {
        let mut k = 0.0f64;
        if !self.match_float(matched, k.p()) {
            return false;
        }
        bit_cast::<usize, _>(value.p()) == bit_cast::<usize, _>(k.p()) || (isnan_f64(k) && isnan_f64(value))
    }

    #[inline]
    pub unsafe fn match_heap_constant(self, matched: V<Any>, tagged: Ptr<Handle_2<HeapObject>>) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if !utils::eq(
            op.kind,
            any_of::<tuple_2<Ptr<ConstantOpKind>, Ptr<ConstantOpKind>>>::new(
                Ptr::to(&mut ConstantOpKind::HeapObject),
                Ptr::to(&mut ConstantOpKind::CompressedHeapObject),
            ),
        ) {
            return false;
        }
        if !tagged.is_null() {
            *tagged.m() = op.handle();
        }
        true
    }

    #[inline]
    pub unsafe fn match_integral_word_constant_usize(
        self,
        matched: V<Any>,
        rep: WordRepresentation,
        unsigned_constant: Ptr<usize>,
        signed_constant: Ptr<isize>,
    ) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        match op.kind {
            ConstantOpKind::Word32
            | ConstantOpKind::Word64
            | ConstantOpKind::RelocatableWasmCall
            | ConstantOpKind::RelocatableWasmStubCall => {
                if rep.value() == WordRepresentation::word32().to_word_representation_enum() {
                    if !unsigned_constant.is_null() {
                        *unsigned_constant.m() = op.integral() as u32 as usize;
                    }
                    if !signed_constant.is_null() {
                        *signed_constant.m() = op.signed_integral() as i32 as isize;
                    }
                    return true;
                } else if rep.value() == WordRepresentation::word64().to_word_representation_enum() {
                    if !unsigned_constant.is_null() {
                        *unsigned_constant.m() = op.integral();
                    }
                    if !signed_constant.is_null() {
                        *signed_constant.m() = op.signed_integral();
                    }
                    return true;
                }
                false
            }
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn match_integral_word_constant(
        self,
        matched: V<Any>,
        rep: WordRepresentation,
        signed_constant: Ptr<isize>,
    ) -> bool {
        self.match_integral_word_constant_usize(matched, rep, Ptr::null(), signed_constant)
    }

    #[inline]
    pub unsafe fn match_integral_word32_constant(self, matched: V<Any>, constant: Ptr<u32>) -> bool {
        let mut value: usize = 0;
        if self.match_integral_word_constant_usize(matched, WordRepresentation::word32(), value.p(), Ptr::null()) {
            *constant.m() = value as u32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_integral_word64_constant(self, matched: V<Any>, constant: Ptr<usize>) -> bool {
        self.match_integral_word_constant_usize(matched, WordRepresentation::word64(), constant, Ptr::null())
    }

    #[inline]
    pub unsafe fn match_integral_word32_constant_u32(self, matched: V<Any>, constant: u32) -> bool {
        let mut value: usize = 0;
        if self.match_integral_word_constant_usize(matched, WordRepresentation::word32(), value.p(), Ptr::null()) {
            return value as u32 == constant;
        }
        false
    }

    #[inline]
    pub unsafe fn match_integral_word64_constant_isize(self, matched: V<Any>, constant: Ptr<isize>) -> bool {
        self.match_integral_word_constant(matched, WordRepresentation::word64(), constant)
    }

    #[inline]
    pub unsafe fn match_integral_word32_constant_i32(self, matched: V<Any>, constant: Ptr<i32>) -> bool {
        let mut value: isize = 0;
        if self.match_integral_word_constant(matched, WordRepresentation::word32(), value.p()) {
            *constant.m() = value as i32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_signed_integral_constant(self, matched: V<Any>, constant: Ptr<isize>) -> bool {
        let c = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        if !c.is_null() {
            if matches!(c.kind, ConstantOpKind::Word32 | ConstantOpKind::Word64) {
                *constant.m() = c.signed_integral();
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn match_unsigned_integral_constant(self, matched: V<Any>, constant: Ptr<usize>) -> bool {
        let c = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        if !c.is_null() {
            if matches!(c.kind, ConstantOpKind::Word32 | ConstantOpKind::Word64) {
                *constant.m() = c.integral();
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn match_external_constant(self, matched: V<Any>, reference: Ptr<ExternalReference>) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if !matches!(op.kind, ConstantOpKind::External) {
            return false;
        }
        *reference.m() = *op.storage.external();
        true
    }

    #[inline]
    pub unsafe fn match_wasm_stub_call_constant(self, matched: V<Any>, stub_id: Ptr<usize>) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if !matches!(op.kind, ConstantOpKind::RelocatableWasmStubCall) {
            return false;
        }
        *stub_id.m() = op.integral();
        true
    }

    #[inline]
    pub unsafe fn match_truncate_word64_to_word32(&self, matched: V<Any>, input: ValueMatch<Word64, usize>) -> bool {
        self.match_change(
            matched,
            input,
            OptionMatch::from_value(ChangeOpKind::Truncate),
            OptionMatch::new(),
            OptionMatch::from_value(RegisterRepresentation::word64()),
            OptionMatch::from_value(RegisterRepresentation::word32()),
        )
    }

    #[inline]
    pub unsafe fn match_word_binop_word(
        &self,
        matched: V<Any>,
        left: ValueMatchWord,
        right: ValueMatchWord,
        kind: OptionMatch<WordBinopOpKind>,
        rep: OptionMatch<WordRepresentation>,
    ) -> bool {
        let op = self
            .try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if left.matches(op.left().base, self.p())
            && right.matches(op.right().base, self.p())
            && kind.matches(op.kind.p())
            && rep.matches(op.rep.p())
        {
            left.bind(op.left().base, self.p());
            right.bind(op.right().base, self.p());
            kind.bind(op.kind.p());
            rep.bind(op.rep.p());
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_word_mul(
        &self,
        matched: V<Any>,
        left: Ptr<V<Word>>,
        right: Ptr<V<Word>>,
        rep: WordRepresentation,
    ) -> bool {
        self.match_word_binop_word(
            matched,
            ValueMatchWord::new(left),
            ValueMatchWord::new(right),
            OptionMatch::from_value(WordBinopOpKind::Mul),
            OptionMatch::from_value(rep),
        )
    }

    #[inline]
    pub unsafe fn match_bitwise_xor(
        &self,
        matched: V<Any>,
        left: Ptr<V<Word>>,
        right: Ptr<V<Word>>,
        rep: WordRepresentation,
    ) -> bool {
        self.match_word_binop_word(
            matched,
            ValueMatchWord::new(left),
            ValueMatchWord::new(right),
            OptionMatch::from_value(WordBinopOpKind::BitwiseXor),
            OptionMatch::from_value(rep),
        )
    }

    #[inline]
    pub unsafe fn match_equal(self, matched: V<Any>, left: Ptr<V<Word32>>, right: Ptr<V<Word32>>) -> bool {
        let op = self.try_cast::<ComparisonOp, { OperationT::<ComparisonOp>::OPCODE as u8 }>(
            V::<AnyOrNone>::from_v_any(matched),
        );
        if op.is_null() || !matches!(op.kind, ComparisonOpKind::Equal) || ne(op.rep.base, V::<Word32>::REP.base.base) {
            return false;
        }
        *left.m() = V::cast(op.left::<Any>());
        *right.m() = V::cast(op.right::<Any>());
        true
    }

    #[inline]
    pub unsafe fn match_float_unary(
        self,
        matched: V<Any>,
        input: Ptr<V<Float>>,
        kind: FloatUnaryOpKind,
        rep: FloatRepresentation,
    ) -> bool {
        let op = self.try_cast::<FloatUnaryOp, { OperationT::<FloatUnaryOp>::OPCODE as u8 }>(
            V::<AnyOrNone>::from_v_any(matched),
        );
        if op.is_null() || op.kind != kind || ne(op.rep.base.base, rep.base.base) {
            return false;
        }
        *input.m() = op.input();
        true
    }

    #[inline]
    pub unsafe fn match_float_round_down(
        self,
        matched: V<Any>,
        input: Ptr<V<Float>>,
        rep: FloatRepresentation,
    ) -> bool {
        self.match_float_unary(matched, input, FloatUnaryOpKind::RoundDown, rep)
    }

    #[inline]
    pub unsafe fn match_float_binary(
        self,
        matched: V<Any>,
        left: Ptr<V<Float>>,
        right: Ptr<V<Float>>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> bool {
        let op = self.try_cast::<FloatBinopOp, { OperationT::<FloatBinopOp>::OPCODE as u8 }>(
            V::<AnyOrNone>::from_v_any(matched),
        );
        if op.is_null() || op.kind != kind || ne(op.rep.base.base, rep.base.base) {
            return false;
        }
        *left.m() = op.left();
        *right.m() = op.right();
        true
    }

    #[inline]
    pub unsafe fn match_float_sub(
        self,
        matched: V<Any>,
        left: Ptr<V<Float>>,
        right: Ptr<V<Float>>,
        rep: FloatRepresentation,
    ) -> bool {
        self.match_float_binary(matched, left, right, FloatBinopOpKind::Sub, rep)
    }

    #[inline]
    pub unsafe fn match_constant_shift(
        self,
        matched: V<Any>,
        input: Ptr<V<Word>>,
        kind: Ptr<ShiftOpKind>,
        rep: Ptr<WordRepresentation>,
        amount: Ptr<i32>,
    ) -> bool {
        let op = self.try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && self.match_integral_word32_constant(V::from_v_word32_word_with_bits(op.right()), rhs_constant.p())
            && (rhs_constant as usize) < op.rep.bit_width() as usize
        {
            *input.m() = op.left::<Word>();
            *kind.m() = op.kind;
            *rep.m() = op.rep;
            *amount.m() = rhs_constant as i32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_constant_shift_shift_op_kind(
        self,
        matched: V<Any>,
        input: Ptr<V<Word>>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
        amount: Ptr<i32>,
    ) -> bool {
        // DCHECK(IsValidTypeFor<T>(rep));
        let op = self.try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && op.kind == kind
            && (eq(op.rep.base.base, rep.base.base)
                || (ShiftOp::allows_word64_to_word32_truncation(kind)
                    && eq(rep.base.base, WordRepresentation::word32().base.base)
                    && eq(op.rep.base.base, WordRepresentation::word64().base.base)))
            && self.match_integral_word32_constant(V::from_v_word32_word_with_bits(op.right()), rhs_constant.p())
            && (rhs_constant as usize) < rep.bit_width() as usize
        {
            *input.m() = op.left::<Word>();
            *amount.m() = rhs_constant as i32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_constant_left_shift(
        self,
        matched: V<Any>,
        input: Ptr<V<Word>>,
        rep: WordRepresentation,
        amount: Ptr<i32>,
    ) -> bool {
        // DCHECK(IsValidTypeFor<T>(rep));
        let op = self.try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && matches!(op.kind, ShiftOpKind::ShiftLeft)
            && eq(op.rep.base.base, rep.base.base)
            && self.match_integral_word32_constant(V::from_v_word32_word_with_bits(op.right()), rhs_constant.p())
            && rhs_constant < rep.bit_width() as u32
        {
            *input.m() = op.left::<Word>();
            *amount.m() = rhs_constant as i32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_phi(self, matched: V<Any>, input_count: optional_2<i32>) -> bool {
        let phi = self.try_cast::<PhiOp, { OperationT::<PhiOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(matched));
        if !phi.is_null() {
            return !input_count.has_value() || phi.input_count as i32 == *input_count.deref_mut();
        }
        false
    }

    #[inline]
    pub unsafe fn match_power_of_two_word_constant(
        self,
        matched: V<Any>,
        ret_cst: Ptr<isize>,
        rep: WordRepresentation,
    ) -> bool {
        let mut loc_cst: isize = 0;
        if self.match_integral_word_constant(matched, rep, loc_cst.p()) {
            if is_power_of_two_isize(loc_cst) {
                *ret_cst.m() = loc_cst;
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn match_power_of_two_word32_constant(self, matched: V<Any>, divisor: Ptr<i32>) -> bool {
        let mut cst: isize = 0;
        if self.match_power_of_two_word_constant(matched, cst.p(), WordRepresentation::word32()) {
            rt::dcheck!(cst <= i32::MAX as isize);
            *divisor.m() = cst as i32;
            return true;
        }
        false
    }
}

pub trait Matches: Sized {
    unsafe fn matches(&self, matched: OpIndex, matcher: Ptr<OperationMatcher>) -> bool;
}

rt::forward!(OperationMatcher as MatchWordBinop<ValueMatchWord, Word>: match_word_binop(&self, matched: V<Any>, left: ValueMatchWord, right: ValueMatchWord, kind: OptionMatch<WordBinopOpKind>, rep: OptionMatch<WordRepresentation>) -> bool = Self::match_word_binop_word);

impl<const N: usize, T: Copy> MatchWordBinop<ValueMatch<WordWithBits<N>, T>, WordWithBits<N>> for OperationMatcher
where
    ValueMatch<WordWithBits<N>, T>: Matches,
{
    #[inline(always)]
    unsafe fn match_word_binop(
        &self,
        matched: V<Any>,
        left: ValueMatch<WordWithBits<N>, T>,
        right: ValueMatch<WordWithBits<N>, T>,
        kind: OptionMatch<WordBinopOpKind>,
        rep: OptionMatch<WordRepresentation>,
    ) -> bool {
        OperationMatcher::match_word_binop::<N, T>(self, matched, left, right, kind, rep)
    }
}

pub trait New<T>: Sized {
    unsafe fn new(index: Ptr<V<T>>) -> Self;
}

pub trait MatchWordBinop<T, T_2>: Sized {
    unsafe fn match_word_binop(
        &self,
        matched: V<Any>,
        left: T,
        right: T,
        kind: OptionMatch<WordBinopOpKind>,
        rep: OptionMatch<WordRepresentation>,
    ) -> bool;
}

impl ValueMatch<index::Float32> {
    #[inline]
    pub unsafe fn matches(&self, matched: OpIndex, matcher: Ptr<OperationMatcher>) -> bool {
        match self.v.index() {
            0 => return true,
            1 => return (*get_mut::<1, _, OpIndex, ()>(self.v.p())).eq(matched),
            2 => return true,
            3 => {
                let c = matcher.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::from_op_index(matched));
                if c.is_null() {
                    return false;
                }
                if ne(c.rep.base, VTraitsFloat32::REP.base.base) {
                    return false;
                }
                // TODO: Need to fix this for handles and such...
                return c.storage.integral
                    == ConstantOpStorage::new(rt::f32_to_usize(*get_mut::<3, _, f32, ()>(self.v.p()))).integral;
            }
            _ => {}
        }
        // unreachable
        false
    }
}

impl ValueMatch<Word64, usize> {
    #[inline]
    pub unsafe fn matches(&self, matched: OpIndex, matcher: Ptr<OperationMatcher>) -> bool {
        match self.v.index() {
            0 => return true,
            1 => return (*get_mut::<1, _, OpIndex, ()>(self.v.p())).eq(matched),
            2 => return true,
            3 => {
                let c = matcher.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::from_op_index(matched));
                if c.is_null() {
                    return false;
                }
                if ne(c.rep.base, VTraitsWord64::REP.base.base) {
                    return false;
                }
                // TODO: Need to fix this for handles and such...
                return c.storage.integral == ConstantOpStorage::new(*get_mut::<3, _, usize, ()>(self.v.p())).integral;
            }
            _ => {}
        }
        // unreachable
        false
    }
}

rt::forward!(ValueMatch<index::Float32> as Matches: matches(&self, matched: OpIndex, matcher: Ptr<OperationMatcher>) -> bool = Self::matches);
rt::forward!(ValueMatch<Word32, u32> as Matches: matches(&self, matched: OpIndex, matcher: Ptr<OperationMatcher>) -> bool = Self::matches);
rt::forward!(ValueMatch<Word64, usize> as Matches: matches(&self, matched: OpIndex, matcher: Ptr<OperationMatcher>) -> bool = Self::matches);
