// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/operation-matcher.h

use crate::include::v8_local_handle;
use crate::lib::math::isnan_f64;
use crate::lib::optional::optional;
use crate::lib::variant::{
    CopyAssignmentTriviallyAvailable, UnionTriviallyAvailable_2, UnionTriviallyAvailable_3, VariantOpIndex,
    VariantOpIndexU32, __base, __traits_2, get_op_index, get_ptr, variant, variant_3,
};
use crate::src::base::macros::bit_cast;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::compiler::turboshaft::utils;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    Any, FloatWithBits, OpIndex, UntaggedUnion, UntaggedUnionFloat32, UntaggedUnionWord32, V, VAnyOrNone,
    VTraitsFloat32, VTraitsWord32, VTraitsWord64, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ChangeOpAssumption, ChangeOpKind, ComparisonOp, ComparisonOpKind, ConstantOp, ConstantOpKind,
    ConstantOpStorage, FloatBinopOp, FloatBinopOpKind, FloatUnaryOp, FloatUnaryOpKind, OPERATION_T_OPCODE, Operation,
    OperationT, PhiOp, ShiftOp, ShiftOpKind, WordBinopOp, WordBinopOpKind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, RegisterRepresentation, WordRepresentation, eq, ne,
};
use crate::src::compiler::turboshaft::utils::any_of;
use crate::src::copies::base::bits::is_power_of_two_isize;
use crate::src::handles::handles::Handle;
use crate::src::objects::heap_object::HeapObject;
use crate::src::utils::boxed_float::{Float32, Float64};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatch<T, U = f32> {
    pub v: variant_3<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>,
    pub _of: std::marker::PhantomData<(T, U)>,
}

pub type ValueMatchWord32 = ValueMatch<WordWithBits<32>, u32>;

pub type ValueMatchWord64 = ValueMatch<WordWithBits<64>, usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatchWildcard<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy, U: Copy> ValueMatch<T, U> {
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn new(index: *mut V<T>) -> Self {
        Self {
            v: <variant_3<ValueMatchWildcard<T>, OpIndex, *mut OpIndex, U>>::new(index),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn bind(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) {
        if (*this).v.index_2() == 2 {
            **get_op_index::<T, U, *mut OpIndex, 2>(&raw mut (*this).v) = matched;
        }
    }
}

impl ValueMatchWord32 {
    #[inline]
    pub unsafe fn from_u32(constant: u32) -> Self {
        Self { v: VariantOpIndexU32::from_u32(constant), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn matches(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) -> bool {
        match (*this).v.index_2() {
            0 => return true,
            1 => return (*get_op_index::<WordWithBits<32>, u32, OpIndex, 1>(&raw mut (*this).v)).eq(matched),
            2 => return true,
            3 => {
                let c =
                    (*matcher).try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_op_index(matched));
                if c.is_null() {
                    return false;
                }
                if ne((*c).rep.base, VTraitsWord32::REP.base.base) {
                    return false;
                }
                // TODO: Need to fix this for handles and such...
                return (*c).storage.integral
                    == ConstantOpStorage::new(
                        *get_op_index::<WordWithBits<32>, u32, u32, 3>(&raw mut (*this).v) as usize
                    )
                    .integral;
            }
            _ => {}
        }
        // unreachable
        false
    }
}

pub trait New<T>: Sized {
    unsafe fn new(index: *mut V<T>) -> Self;
}

impl<T: Copy, U: Copy> New<T> for ValueMatch<T, U> {
    #[inline(always)]
    unsafe fn new(index: *mut V<T>) -> Self { ValueMatch::<T, U>::new(index) }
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
    pub unsafe fn new(index: *mut V<UntaggedUnionWord32>) -> Self { Self { v: VariantOpIndex::from_arg_word(index) } }

    #[inline]
    pub unsafe fn matches(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) -> bool {
        if (*this).v.index() == 1 {
            return (*get_ptr::<ValueMatchWildcardWord, OpIndex, OpIndex, 1>(&raw mut (*this).v)).eq(matched);
        }
        true
    }

    #[inline]
    pub unsafe fn bind(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) {
        if (*this).v.index() == 2 {
            **get_ptr::<ValueMatchWildcardWord, OpIndex, *mut OpIndex, 2>(&raw mut (*this).v) = matched;
        }
    }
}

impl New<UntaggedUnionWord32> for ValueMatchWord {
    #[inline(always)]
    unsafe fn new(index: *mut V<UntaggedUnionWord32>) -> Self { ValueMatchWord::new(index) }
}

pub trait Matches: Sized {
    unsafe fn matches(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) -> bool;
}

impl Matches for ValueMatchWord {
    #[inline(always)]
    unsafe fn matches(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) -> bool {
        ValueMatchWord::matches(this, matched, matcher)
    }
}

pub trait Bind: Sized {
    unsafe fn bind(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher);
}

impl Bind for ValueMatchWord {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) {
        ValueMatchWord::bind(this, matched, matcher)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionMatch<T> {
    pub v: variant<
        OptionMatchWildcard<T>,
        T,
        *mut T,
        CopyAssignmentTriviallyAvailable<
            __traits_2<OptionMatchWildcard<T>, T, *mut T>,
            __base<
                0,
                OptionMatchWildcard<T>,
                T,
                *mut T,
                UnionTriviallyAvailable_3<
                    0,
                    OptionMatchWildcard<T>,
                    T,
                    *mut T,
                    UnionTriviallyAvailable_2<1, T, *mut T, 2, 3>,
                >,
            >,
        >,
    >,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionMatchWildcard<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> OptionMatch<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            v: variant::<
                OptionMatchWildcard<T>,
                T,
                *mut T,
                CopyAssignmentTriviallyAvailable<
                    __traits_2<OptionMatchWildcard<T>, T, *mut T>,
                    __base<
                        0,
                        OptionMatchWildcard<T>,
                        T,
                        *mut T,
                        UnionTriviallyAvailable_3<
                            0,
                            OptionMatchWildcard<T>,
                            T,
                            *mut T,
                            UnionTriviallyAvailable_2<1, T, *mut T, 2, 3>,
                        >,
                    >,
                >,
            >::from_arg::<OptionMatchWildcard<T>>(OptionMatchWildcard::<T> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        }
    }

    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn from_value(value: T) -> Self {
        Self {
            v: variant::<
                OptionMatchWildcard<T>,
                T,
                *mut T,
                CopyAssignmentTriviallyAvailable<
                    __traits_2<OptionMatchWildcard<T>, T, *mut T>,
                    __base<
                        0,
                        OptionMatchWildcard<T>,
                        T,
                        *mut T,
                        UnionTriviallyAvailable_3<
                            0,
                            OptionMatchWildcard<T>,
                            T,
                            *mut T,
                            UnionTriviallyAvailable_2<1, T, *mut T, 2, 3>,
                        >,
                    >,
                >,
            >::from_arg_1::<T, *const T>(value),
        }
    }

    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn from_ptr(value: *mut T) -> Self {
        Self {
            v: variant::<
                OptionMatchWildcard<T>,
                T,
                *mut T,
                CopyAssignmentTriviallyAvailable<
                    __traits_2<OptionMatchWildcard<T>, T, *mut T>,
                    __base<
                        0,
                        OptionMatchWildcard<T>,
                        T,
                        *mut T,
                        UnionTriviallyAvailable_3<
                            0,
                            OptionMatchWildcard<T>,
                            T,
                            *mut T,
                            UnionTriviallyAvailable_2<1, T, *mut T, 2, 3>,
                        >,
                    >,
                >,
            >::from_arg_ptr_ref(value),
        }
    }

    #[inline]
    pub unsafe fn bind(this: *mut Self, matched: *const T) {
        if (*this).v.index() == 2 {
            **get_ptr::<OptionMatchWildcard<T>, T, *mut T, 2>(&raw mut (*this).v) = *matched;
        }
    }
}

impl OptionMatch<ChangeOpAssumption> {
    #[inline]
    pub unsafe fn matches(this: *mut Self, matched: *const ChangeOpAssumption) -> bool {
        if (*this).v.index() == 1 {
            return *get_ptr::<OptionMatchWildcard<ChangeOpAssumption>, ChangeOpAssumption, ChangeOpAssumption, 1>(
                &raw mut (*this).v,
            ) == *matched;
        }
        true
    }
}

impl OptionMatch<ChangeOpKind> {
    #[inline]
    pub unsafe fn matches(this: *mut Self, matched: *const ChangeOpKind) -> bool {
        if (*this).v.index() == 1 {
            return *get_ptr::<OptionMatchWildcard<ChangeOpKind>, ChangeOpKind, ChangeOpKind, 1>(&raw mut (*this).v)
                == *matched;
        }
        true
    }
}

impl OptionMatch<RegisterRepresentation> {
    #[inline]
    pub unsafe fn matches(this: *mut Self, matched: *const RegisterRepresentation) -> bool {
        if (*this).v.index() == 1 {
            return eq(
                (*get_ptr::<
                    OptionMatchWildcard<RegisterRepresentation>,
                    RegisterRepresentation,
                    RegisterRepresentation,
                    1,
                >(&raw mut (*this).v))
                .base,
                (*matched).base,
            );
        }
        true
    }
}

impl OptionMatch<WordBinopOpKind> {
    #[inline]
    pub unsafe fn matches(this: *mut Self, matched: *const WordBinopOpKind) -> bool {
        if (*this).v.index() == 1 {
            return *get_ptr::<OptionMatchWildcard<WordBinopOpKind>, WordBinopOpKind, WordBinopOpKind, 1>(
                &raw mut (*this).v,
            ) == *matched;
        }
        true
    }
}

impl OptionMatch<WordRepresentation> {
    #[inline]
    pub unsafe fn matches(this: *mut Self, matched: *const WordRepresentation) -> bool {
        if (*this).v.index() == 1 {
            return eq(
                (*get_ptr::<OptionMatchWildcard<WordRepresentation>, WordRepresentation, WordRepresentation, 1>(
                    &raw mut (*this).v,
                ))
                .base
                .base,
                (*matched).base.base,
            );
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationMatcher {
    pub graph: *const Graph,
}

impl OperationMatcher {
    #[inline]
    pub unsafe fn new(graph: *const Graph) -> Self { Self { graph } }

    #[inline]
    pub unsafe fn is<const N: u8>(self, op_idx: VAnyOrNone) -> bool {
        Operation::is::<N>(Graph::get(self.graph, op_idx.base))
    }

    #[inline]
    pub unsafe fn is_op_mask_t<const N: usize, const M: usize>(self, op_idx: VAnyOrNone) -> bool {
        Operation::is_op_mask_t::<N, M>(Graph::get(self.graph, op_idx.base))
    }

    #[inline]
    pub unsafe fn try_cast<Op: Copy, const N: u8>(self, op_idx: VAnyOrNone) -> *const Op {
        Operation::try_cast::<Op, N>(Graph::get(self.graph, op_idx.base))
    }

    #[inline]
    pub unsafe fn try_cast_op_mask_t<T: Copy, const N: usize, const M: usize>(self, op_idx: VAnyOrNone) -> *const T {
        Operation::try_cast_op_mask_t::<T, N, M>(Graph::get(self.graph, op_idx.base))
    }

    #[inline]
    pub unsafe fn cast<T: Copy>(self, op_idx: VAnyOrNone) -> *const T {
        Operation::cast_const::<T>(Graph::get(self.graph, op_idx.base))
    }

    #[inline]
    pub unsafe fn match_change<T: Copy, U: Copy>(
        this: *const Self,
        matched: V<Any>,
        mut input: ValueMatch<T, U>,
        mut kind: OptionMatch<ChangeOpKind>,
        mut assumption: OptionMatch<ChangeOpAssumption>,
        mut from: OptionMatch<RegisterRepresentation>,
        mut to: OptionMatch<RegisterRepresentation>,
    ) -> bool
    where
        ValueMatch<T, U>: Matches,
    {
        let op =
            (*this).try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if <ValueMatch<T, U> as Matches>::matches(
            &raw mut input,
            ChangeOp::input::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(op).base,
            this,
        ) && OptionMatch::<ChangeOpKind>::matches(&raw mut kind, &raw const (*op).kind)
            && OptionMatch::<ChangeOpAssumption>::matches(&raw mut assumption, &raw const (*op).assumption)
            && OptionMatch::<RegisterRepresentation>::matches(&raw mut from, &raw const (*op).from)
            && OptionMatch::<RegisterRepresentation>::matches(&raw mut to, &raw const (*op).to)
        {
            ValueMatch::<T, U>::bind(
                &raw mut input,
                ChangeOp::input::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(op).base,
                this,
            );
            OptionMatch::<ChangeOpKind>::bind(&raw mut kind, &raw const (*op).kind);
            OptionMatch::<ChangeOpAssumption>::bind(&raw mut assumption, &raw const (*op).assumption);
            OptionMatch::<RegisterRepresentation>::bind(&raw mut from, &raw const (*op).from);
            OptionMatch::<RegisterRepresentation>::bind(&raw mut to, &raw const (*op).to);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_word_binop<T: Copy>(
        this: *const Self,
        matched: V<Any>,
        mut left: T,
        mut right: T,
        mut kind: OptionMatch<WordBinopOpKind>,
        mut rep: OptionMatch<WordRepresentation>,
    ) -> bool
    where
        T: Matches + Bind,
    {
        let op = (*this)
            .try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if <T as Matches>::matches(&raw mut left, WordBinopOp::left(op).base, this)
            && <T as Matches>::matches(&raw mut right, WordBinopOp::right(op).base, this)
            && OptionMatch::<WordBinopOpKind>::matches(&raw mut kind, &raw const (*op).kind)
            && OptionMatch::<WordRepresentation>::matches(&raw mut rep, &raw const (*op).rep)
        {
            <T as Bind>::bind(&raw mut left, WordBinopOp::left(op).base, this);
            <T as Bind>::bind(&raw mut right, WordBinopOp::right(op).base, this);
            OptionMatch::<WordBinopOpKind>::bind(&raw mut kind, &raw const (*op).kind);
            OptionMatch::<WordRepresentation>::bind(&raw mut rep, &raw const (*op).rep);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_word_add<T: Copy, U: Copy>(
        this: *const Self,
        matched: V<Any>,
        left: *mut V<T>,
        right: *mut V<T>,
        rep: WordRepresentation,
    ) -> bool
    where
        U: Matches + Bind + New<T>,
    {
        Self::match_word_binop::<U>(
            this,
            matched,
            <U as New<T>>::new(left),
            <U as New<T>>::new(right),
            OptionMatch::<WordBinopOpKind>::from_value(WordBinopOpKind::Add),
            OptionMatch::<WordRepresentation>::from_value(rep),
        )
    }

    #[inline]
    pub unsafe fn match_word_sub<T: Copy, U: Copy>(
        this: *const Self,
        matched: V<Any>,
        left: *mut V<T>,
        right: *mut V<T>,
        rep: WordRepresentation,
    ) -> bool
    where
        U: Matches + Bind + New<T>,
    {
        Self::match_word_binop::<U>(
            this,
            matched,
            <U as New<T>>::new(left),
            <U as New<T>>::new(right),
            OptionMatch::<WordBinopOpKind>::from_value(WordBinopOpKind::Sub),
            OptionMatch::<WordRepresentation>::from_value(rep),
        )
    }

    #[inline]
    pub unsafe fn match_bitwise_and<T: Copy, U: Copy>(
        this: *const Self,
        matched: V<Any>,
        left: *mut V<T>,
        right: *mut V<T>,
        rep: WordRepresentation,
    ) -> bool
    where
        U: Matches + Bind + New<T>,
    {
        Self::match_word_binop::<U>(
            this,
            matched,
            <U as New<T>>::new(left),
            <U as New<T>>::new(right),
            OptionMatch::<WordBinopOpKind>::from_value(WordBinopOpKind::BitwiseAnd),
            OptionMatch::<WordRepresentation>::from_value(rep),
        )
    }

    #[inline]
    pub unsafe fn match_bitwise_and_with_constant<const N: usize, T: Copy>(
        this: *const Self,
        matched: V<Any>,
        value: *mut V<WordWithBits<N>>,
        constant: *mut usize,
        rep: WordRepresentation,
    ) -> bool
    where
        ValueMatch<WordWithBits<N>, T>: Matches,
        V<Any>: v8_local_handle::New<V<WordWithBits<N>>, WordWithBits<N>>,
    {
        let mut left = V::<WordWithBits<N>>::new();
        let mut right = V::<WordWithBits<N>>::new();
        if !Self::match_bitwise_and::<WordWithBits<N>, ValueMatch<WordWithBits<N>, T>>(
            this,
            matched,
            &raw mut left,
            &raw mut right,
            rep,
        ) {
            return false;
        }
        if (*this).match_integral_word_constant_usize(
            <V<Any> as v8_local_handle::New<V<WordWithBits<N>>, WordWithBits<N>>>::new(right),
            rep,
            constant,
            std::ptr::null_mut::<isize>(),
        ) {
            *value = left;
            return true;
        } else if (*this).match_integral_word_constant_usize(
            <V<Any> as v8_local_handle::New<V<WordWithBits<N>>, WordWithBits<N>>>::new(left),
            rep,
            constant,
            std::ptr::null_mut::<isize>(),
        ) {
            *value = right;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_constant_right_shift<T: Copy>(
        self,
        matched: V<Any>,
        input: *mut V<T>,
        rep: WordRepresentation,
        amount: *mut i32,
    ) -> bool {
        let op = self.try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && ShiftOp::is_right_shift((*op).kind)
            && eq((*op).rep.base.base, rep.base.base)
            && self.match_integral_word32_constant(
                V::<Any>::from_v_word32_word_with_bits(ShiftOp::right(op)),
                &raw mut rhs_constant,
            )
            && rhs_constant < rep.base.base.bit_width() as u32
        {
            *input = ShiftOp::left::<T>(op);
            *amount = rhs_constant as i32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_constant_shift_right_arithmetic_shift_out_zeros<T: Copy>(
        self,
        matched: V<Any>,
        input: *mut V<T>,
        rep: WordRepresentation,
        amount: *mut u16,
    ) -> bool {
        let op = self.try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && matches!((*op).kind, ShiftOpKind::ShiftRightArithmeticShiftOutZeros)
            && eq((*op).rep.base.base, rep.base.base)
            && self.match_integral_word32_constant(
                V::<Any>::from_v_word32_word_with_bits(ShiftOp::right(op)),
                &raw mut rhs_constant,
            )
            && (rhs_constant as usize) < rep.base.base.bit_width() as usize
        {
            *input = ShiftOp::left::<T>(op);
            *amount = rhs_constant as u16;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn get(self, op_idx: VAnyOrNone) -> *const Operation { Graph::get(self.graph, op_idx.base) }

    #[inline]
    pub unsafe fn match_zero(self, matched: V<Any>) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        match (*op).kind {
            ConstantOpKind::Word32 | ConstantOpKind::Word64 => ConstantOp::integral(op) == 0,
            ConstantOpKind::Float32 => Float32::get_scalar(&ConstantOp::float32(op)) == 0.0,
            ConstantOpKind::Float64 => Float64::get_scalar(&ConstantOp::float64(op)) == 0.0,
            ConstantOpKind::Smi => ConstantOp::smi(op).value() == 0,
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn match_integral_zero(self, matched: V<Any>) -> bool {
        let mut constant: isize = 0;
        self.match_signed_integral_constant(matched, &raw mut constant) && constant == 0
    }

    #[inline]
    pub unsafe fn match_smi_zero(self, matched: V<Any>) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if !matches!((*op).kind, ConstantOpKind::Smi) {
            return false;
        }
        ConstantOp::smi(op).value() == 0
    }

    #[inline]
    pub unsafe fn match_float32_constant(self, matched: V<Any>, constant: *mut f32) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if !matches!((*op).kind, ConstantOpKind::Float32) {
            return false;
        }
        *constant = Float32::get_scalar((*op).storage.float32());
        true
    }

    #[inline]
    pub unsafe fn match_float32_constant_float32(self, matched: V<Any>, constant: *mut Float32) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if !matches!((*op).kind, ConstantOpKind::Float32) {
            return false;
        }
        *constant = *(*op).storage.float32();
        true
    }

    #[inline]
    pub unsafe fn match_float64_constant(self, matched: V<Any>, constant: *mut f64) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if !matches!((*op).kind, ConstantOpKind::Float64) {
            return false;
        }
        *constant = Float64::get_scalar((*op).storage.float64());
        true
    }

    #[inline]
    pub unsafe fn match_float64_constant_float64(self, matched: V<Any>, constant: *mut Float64) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if !matches!((*op).kind, ConstantOpKind::Float64) {
            return false;
        }
        *constant = *(*op).storage.float64();
        true
    }

    #[inline]
    pub unsafe fn match_float(self, matched: V<Any>, value: *mut f64) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if matches!((*op).kind, ConstantOpKind::Float64) {
            *value = Float64::get_scalar((*op).storage.float64());
            return true;
        } else if matches!((*op).kind, ConstantOpKind::Float32) {
            *value = Float32::get_scalar((*op).storage.float32()) as f64;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_float_f64(self, matched: V<Any>, value: f64) -> bool {
        let mut k = 0.0f64;
        if !self.match_float(matched, &raw mut k) {
            return false;
        }
        bit_cast::<f64, usize>(&raw const value) == bit_cast::<f64, usize>(&raw const k)
            || (isnan_f64(k) && isnan_f64(value))
    }

    #[inline]
    pub unsafe fn match_heap_constant(self, matched: V<Any>, tagged: *mut Handle<HeapObject>) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if !utils::eq::<ConstantOpKind>(
            (*op).kind,
            any_of::<ConstantOpKind>::new(&ConstantOpKind::HeapObject, &ConstantOpKind::CompressedHeapObject),
        ) {
            return false;
        }
        if !tagged.is_null() {
            *tagged = ConstantOp::handle(op);
        }
        true
    }

    #[inline]
    pub unsafe fn match_integral_word_constant_usize(
        self,
        matched: V<Any>,
        rep: WordRepresentation,
        unsigned_constant: *mut usize,
        signed_constant: *mut isize,
    ) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        match (*op).kind {
            ConstantOpKind::Word32
            | ConstantOpKind::Word64
            | ConstantOpKind::RelocatableWasmCall
            | ConstantOpKind::RelocatableWasmStubCall => {
                if rep.value() == WordRepresentation::word32().to_word_representation_enum() {
                    if !unsigned_constant.is_null() {
                        *unsigned_constant = ConstantOp::integral(op) as u32 as usize;
                    }
                    if !signed_constant.is_null() {
                        *signed_constant = ConstantOp::signed_integral(op) as i32 as isize;
                    }
                    return true;
                } else if rep.value() == WordRepresentation::word64().to_word_representation_enum() {
                    if !unsigned_constant.is_null() {
                        *unsigned_constant = ConstantOp::integral(op);
                    }
                    if !signed_constant.is_null() {
                        *signed_constant = ConstantOp::signed_integral(op);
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
        signed_constant: *mut isize,
    ) -> bool {
        self.match_integral_word_constant_usize(matched, rep, std::ptr::null_mut::<usize>(), signed_constant)
    }

    #[inline]
    pub unsafe fn match_integral_word32_constant(self, matched: V<Any>, constant: *mut u32) -> bool {
        let mut value: usize = 0;
        if self.match_integral_word_constant_usize(
            matched,
            WordRepresentation::word32(),
            &raw mut value,
            std::ptr::null_mut::<isize>(),
        ) {
            *constant = value as u32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_integral_word64_constant(self, matched: V<Any>, constant: *mut usize) -> bool {
        self.match_integral_word_constant_usize(
            matched,
            WordRepresentation::word64(),
            constant,
            std::ptr::null_mut::<isize>(),
        )
    }

    #[inline]
    pub unsafe fn match_integral_word32_constant_u32(self, matched: V<Any>, constant: u32) -> bool {
        let mut value: usize = 0;
        if self.match_integral_word_constant_usize(
            matched,
            WordRepresentation::word32(),
            &raw mut value,
            std::ptr::null_mut::<isize>(),
        ) {
            return value as u32 == constant;
        }
        false
    }

    #[inline]
    pub unsafe fn match_integral_word64_constant_isize(self, matched: V<Any>, constant: *mut isize) -> bool {
        self.match_integral_word_constant(matched, WordRepresentation::word64(), constant)
    }

    #[inline]
    pub unsafe fn match_integral_word32_constant_i32(self, matched: V<Any>, constant: *mut i32) -> bool {
        let mut value: isize = 0;
        if self.match_integral_word_constant(matched, WordRepresentation::word32(), &raw mut value) {
            *constant = value as i32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_signed_integral_constant(self, matched: V<Any>, constant: *mut isize) -> bool {
        let c = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        if !c.is_null() {
            if matches!((*c).kind, ConstantOpKind::Word32 | ConstantOpKind::Word64) {
                *constant = ConstantOp::signed_integral(c);
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn match_unsigned_integral_constant(self, matched: V<Any>, constant: *mut usize) -> bool {
        let c = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        if !c.is_null() {
            if matches!((*c).kind, ConstantOpKind::Word32 | ConstantOpKind::Word64) {
                *constant = ConstantOp::integral(c);
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn match_external_constant(self, matched: V<Any>, reference: *mut ExternalReference) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if !matches!((*op).kind, ConstantOpKind::External) {
            return false;
        }
        *reference = *(*op).storage.external();
        true
    }

    #[inline]
    pub unsafe fn match_wasm_stub_call_constant(self, matched: V<Any>, stub_id: *mut usize) -> bool {
        let op = self.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        if op.is_null() {
            return false;
        }
        if !matches!((*op).kind, ConstantOpKind::RelocatableWasmStubCall) {
            return false;
        }
        *stub_id = ConstantOp::integral(op);
        true
    }

    #[inline]
    pub unsafe fn match_truncate_word64_to_word32(this: *const Self, matched: V<Any>, input: ValueMatchWord64) -> bool {
        Self::match_change::<WordWithBits<64>, usize>(
            this,
            matched,
            input,
            OptionMatch::<ChangeOpKind>::from_value(ChangeOpKind::Truncate),
            OptionMatch::<ChangeOpAssumption>::new(),
            OptionMatch::<RegisterRepresentation>::from_value(RegisterRepresentation::word64()),
            OptionMatch::<RegisterRepresentation>::from_value(RegisterRepresentation::word32()),
        )
    }

    #[inline]
    pub unsafe fn match_word_mul(
        this: *const Self,
        matched: V<Any>,
        left: *mut V<UntaggedUnionWord32>,
        right: *mut V<UntaggedUnionWord32>,
        rep: WordRepresentation,
    ) -> bool {
        Self::match_word_binop::<ValueMatchWord>(
            this,
            matched,
            ValueMatchWord::new(left),
            ValueMatchWord::new(right),
            OptionMatch::<WordBinopOpKind>::from_value(WordBinopOpKind::Mul),
            OptionMatch::<WordRepresentation>::from_value(rep),
        )
    }

    #[inline]
    pub unsafe fn match_bitwise_xor(
        this: *const Self,
        matched: V<Any>,
        left: *mut V<UntaggedUnionWord32>,
        right: *mut V<UntaggedUnionWord32>,
        rep: WordRepresentation,
    ) -> bool {
        Self::match_word_binop::<ValueMatchWord>(
            this,
            matched,
            ValueMatchWord::new(left),
            ValueMatchWord::new(right),
            OptionMatch::<WordBinopOpKind>::from_value(WordBinopOpKind::BitwiseXor),
            OptionMatch::<WordRepresentation>::from_value(rep),
        )
    }

    #[inline]
    pub unsafe fn match_equal(
        self,
        matched: V<Any>,
        left: *mut V<WordWithBits<32>>,
        right: *mut V<WordWithBits<32>>,
    ) -> bool {
        let op = self
            .try_cast::<ComparisonOp, { OperationT::<ComparisonOp>::OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        if op.is_null()
            || !matches!((*op).kind, ComparisonOpKind::Equal)
            || ne((*op).rep.base, V::<WordWithBits<32>>::REP.base.base)
        {
            return false;
        }
        *left = V::<WordWithBits<32>>::cast::<Any>(ComparisonOp::left::<Any>(op));
        *right = V::<WordWithBits<32>>::cast::<Any>(ComparisonOp::right::<Any>(op));
        true
    }

    #[inline]
    pub unsafe fn match_float_unary(
        self,
        matched: V<Any>,
        input: *mut V<UntaggedUnionFloat32>,
        kind: FloatUnaryOpKind,
        rep: FloatRepresentation,
    ) -> bool {
        let op = self
            .try_cast::<FloatUnaryOp, { OperationT::<FloatUnaryOp>::OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        if op.is_null() || (*op).kind != kind || ne((*op).rep.base.base, rep.base.base) {
            return false;
        }
        *input = FloatUnaryOp::input(op);
        true
    }

    #[inline]
    pub unsafe fn match_float_round_down(
        self,
        matched: V<Any>,
        input: *mut V<UntaggedUnionFloat32>,
        rep: FloatRepresentation,
    ) -> bool {
        self.match_float_unary(matched, input, FloatUnaryOpKind::RoundDown, rep)
    }

    #[inline]
    pub unsafe fn match_float_binary(
        self,
        matched: V<Any>,
        left: *mut V<UntaggedUnionFloat32>,
        right: *mut V<UntaggedUnionFloat32>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> bool {
        let op = self
            .try_cast::<FloatBinopOp, { OperationT::<FloatBinopOp>::OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        if op.is_null() || (*op).kind != kind || ne((*op).rep.base.base, rep.base.base) {
            return false;
        }
        *left = FloatBinopOp::left(op);
        *right = FloatBinopOp::right(op);
        true
    }

    #[inline]
    pub unsafe fn match_float_sub(
        self,
        matched: V<Any>,
        left: *mut V<UntaggedUnionFloat32>,
        right: *mut V<UntaggedUnionFloat32>,
        rep: FloatRepresentation,
    ) -> bool {
        self.match_float_binary(matched, left, right, FloatBinopOpKind::Sub, rep)
    }

    #[inline]
    pub unsafe fn match_constant_shift(
        self,
        matched: V<Any>,
        input: *mut V<UntaggedUnionWord32>,
        kind: *mut ShiftOpKind,
        rep: *mut WordRepresentation,
        amount: *mut i32,
    ) -> bool {
        let op = self.try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && self.match_integral_word32_constant(
                V::<Any>::from_v_word32_word_with_bits(ShiftOp::right(op)),
                &raw mut rhs_constant,
            )
            && (rhs_constant as usize) < (*op).rep.base.base.bit_width() as usize
        {
            *input = ShiftOp::left::<UntaggedUnionWord32>(op);
            *kind = (*op).kind;
            *rep = (*op).rep;
            *amount = rhs_constant as i32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_constant_shift_shift_op_kind(
        self,
        matched: V<Any>,
        input: *mut V<UntaggedUnionWord32>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
        amount: *mut i32,
    ) -> bool {
        let op = self.try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && (*op).kind == kind
            && (eq((*op).rep.base.base, rep.base.base)
                || (ShiftOp::allows_word64_to_word32_truncation(kind)
                    && eq(rep.base.base, WordRepresentation::word32().base.base)
                    && eq((*op).rep.base.base, WordRepresentation::word64().base.base)))
            && self.match_integral_word32_constant(
                V::<Any>::from_v_word32_word_with_bits(ShiftOp::right(op)),
                &raw mut rhs_constant,
            )
            && (rhs_constant as usize) < rep.base.base.bit_width() as usize
        {
            *input = ShiftOp::left::<UntaggedUnionWord32>(op);
            *amount = rhs_constant as i32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_constant_left_shift(
        self,
        matched: V<Any>,
        input: *mut V<UntaggedUnionWord32>,
        rep: WordRepresentation,
        amount: *mut i32,
    ) -> bool {
        let op = self.try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && matches!((*op).kind, ShiftOpKind::ShiftLeft)
            && eq((*op).rep.base.base, rep.base.base)
            && self.match_integral_word32_constant(
                V::<Any>::from_v_word32_word_with_bits(ShiftOp::right(op)),
                &raw mut rhs_constant,
            )
            && rhs_constant < rep.base.base.bit_width() as u32
        {
            *input = ShiftOp::left::<UntaggedUnionWord32>(op);
            *amount = rhs_constant as i32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_phi(self, matched: V<Any>, mut input_count: optional<i32>) -> bool {
        let phi = self.try_cast::<PhiOp, { OperationT::<PhiOp>::OPCODE as u8 }>(VAnyOrNone::from_v_any(matched));
        if !phi.is_null() {
            return !input_count.base.base.base.base.base.has_value()
                || (*phi).base.base.input_count as i32 == *optional::<i32>::deref_mut(&raw mut input_count);
        }
        false
    }

    #[inline]
    pub unsafe fn match_power_of_two_word_constant(
        self,
        matched: V<Any>,
        ret_cst: *mut isize,
        rep: WordRepresentation,
    ) -> bool {
        let mut loc_cst: isize = 0;
        if self.match_integral_word_constant(matched, rep, &raw mut loc_cst) {
            if is_power_of_two_isize(loc_cst) {
                *ret_cst = loc_cst;
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn match_power_of_two_word32_constant(self, matched: V<Any>, divisor: *mut i32) -> bool {
        let mut cst: isize = 0;
        if self.match_power_of_two_word_constant(matched, &raw mut cst, WordRepresentation::word32()) {
            *divisor = cst as i32;
            return true;
        }
        false
    }
}

impl ValueMatch<FloatWithBits<32>> {
    #[inline]
    pub unsafe fn matches(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) -> bool {
        match (*this).v.index_2() {
            0 => return true,
            1 => return (*get_op_index::<FloatWithBits<32>, f32, OpIndex, 1>(&raw mut (*this).v)).eq(matched),
            2 => return true,
            3 => {
                let c =
                    (*matcher).try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_op_index(matched));
                if c.is_null() {
                    return false;
                }
                if ne((*c).rep.base, VTraitsFloat32::REP.base.base) {
                    return false;
                }
                // TODO: Need to fix this for handles and such...
                return (*c).storage.integral
                    == ConstantOpStorage::new(rt::f32_to_usize(*get_op_index::<FloatWithBits<32>, f32, f32, 3>(
                        &raw mut (*this).v,
                    )))
                    .integral;
            }
            _ => {}
        }
        // unreachable
        false
    }
}

impl ValueMatchWord64 {
    #[inline]
    pub unsafe fn matches(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) -> bool {
        match (*this).v.index_2() {
            0 => return true,
            1 => return (*get_op_index::<WordWithBits<64>, usize, OpIndex, 1>(&raw mut (*this).v)).eq(matched),
            2 => return true,
            3 => {
                let c =
                    (*matcher).try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_op_index(matched));
                if c.is_null() {
                    return false;
                }
                if ne((*c).rep.base, VTraitsWord64::REP.base.base) {
                    return false;
                }
                // TODO: Need to fix this for handles and such...
                return (*c).storage.integral
                    == ConstantOpStorage::new(*get_op_index::<WordWithBits<64>, usize, usize, 3>(&raw mut (*this).v))
                        .integral;
            }
            _ => {}
        }
        // unreachable
        false
    }
}

impl Matches for ValueMatch<FloatWithBits<32>> {
    #[inline(always)]
    unsafe fn matches(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) -> bool {
        <ValueMatch<FloatWithBits<32>>>::matches(this, matched, matcher)
    }
}

impl Matches for ValueMatchWord32 {
    #[inline(always)]
    unsafe fn matches(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) -> bool {
        ValueMatchWord32::matches(this, matched, matcher)
    }
}

impl Matches for ValueMatchWord64 {
    #[inline(always)]
    unsafe fn matches(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) -> bool {
        ValueMatchWord64::matches(this, matched, matcher)
    }
}

impl<T: Copy, U: Copy> Bind for ValueMatch<T, U> {
    #[inline(always)]
    unsafe fn bind(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) {
        ValueMatch::<T, U>::bind(this, matched, matcher)
    }
}
