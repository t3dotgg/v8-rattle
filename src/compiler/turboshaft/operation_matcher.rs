// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/operation-matcher.h

use crate::lib::__math::traits::isnan_f64;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::tuple::__Cr___tuple_impl_babb9;
use crate::lib::variant::{
    __Cr_get_T_1362_67a97, __Cr_get_T_1362_781e7, __Cr_get_T_1362_7a9d7, __Cr_get_T_1362_ec1bf, __Cr_get_T_1362_ef615,
    __Cr_variant_8a68b, __Cr_variant_f03ad, __variant_detail___base_0c6d9, __variant_detail___base_30e35,
    __variant_detail___copy_assignment_acfc9, __variant_detail___traits_205bf, __variant_detail___traits_3951b,
    __variant_detail___union_7b3af, __variant_detail___union_a5a5b, __variant_detail___union_ee079,
    variant_Wildcard_OpIndex_OpIndex_ptr, variant_Wildcard_OpIndex_OpIndex_ptr_u32,
};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    Any, Float, FloatWithBits, OpIndex, UntaggedUnion, V, V_AnyOrNone, Word, WordWithBits, v_traits_Float32,
    v_traits_Word32, v_traits_Word64,
};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ComparisonOp, ConstantOp, ConstantOp_Storage, FloatBinopOp, FloatBinopOp_Kind, FloatUnaryOp,
    FloatUnaryOp_Kind, Operation, OperationT, PhiOp, ShiftOp, ShiftOp_Kind, WordBinopOp, change_op_kind,
    comparison_op_kind, constant_op_kind, float_binop_op_kind, float_unary_op_kind, opcode_, shift_op_kind,
    word_binop_op_kind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, RegisterRepresentation, WordRepresentation, op_eq_MaybeRegisterRepresentation,
    op_ne_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::utils::{op_eq, turboshaft_any_of_2aecf};
use crate::src::copies::base::bits::IsPowerOfTwo_isize;
use crate::src::handles::handles::Handle;
use crate::src::objects::heap_object::HeapObject;
use crate::src::utils::boxed_float::{Float32, Float64};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatch<T, U> {
    pub v_: __Cr_variant_f03ad<
        ValueMatch_Wildcard<T>,
        OpIndex,
        *mut OpIndex,
        U,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
            __variant_detail___base_0c6d9<
                0,
                ValueMatch_Wildcard<T>,
                OpIndex,
                *mut OpIndex,
                U,
                __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
            >,
        >,
    >,
    pub _of: std::marker::PhantomData<(T, U)>,
}

pub type ValueMatch_Float32_1 = ValueMatch<FloatWithBits<32>, f32>;

pub type ValueMatch_Word32_1 = ValueMatch<WordWithBits<32>, u32>;

pub type ValueMatch_Word64_1 = ValueMatch<WordWithBits<64>, usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatch_Wildcard<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy, U: Copy> ValueMatch<T, U> {
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn new(index: *mut V<T>) -> Self {
        Self {
            v_: __Cr_variant_f03ad::<
                ValueMatch_Wildcard<T>,
                OpIndex,
                *mut OpIndex,
                U,
                __variant_detail___copy_assignment_acfc9<
                    __variant_detail___traits_3951b<ValueMatch_Wildcard<T>, OpIndex, *mut OpIndex, U>,
                    __variant_detail___base_0c6d9<
                        0,
                        ValueMatch_Wildcard<T>,
                        OpIndex,
                        *mut OpIndex,
                        U,
                        __variant_detail___union_a5a5b<ValueMatch_Wildcard<T>, U>,
                    >,
                >,
            >::new(index),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn bind(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) {
        if (*this).v_.__Cr_index_const_9b027() == 2 {
            **__Cr_get_T_1362_ec1bf::<T, U>(&raw mut (*this).v_) = matched;
        }
    }
}

impl ValueMatch_Word32_1 {
    #[inline]
    pub unsafe fn new_u32(constant: u32) -> Self {
        Self {
            v_: variant_Wildcard_OpIndex_OpIndex_ptr_u32::new_u32_ref_0_0_0_u32_3_0(constant),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn detail_matches_OpIndex_OperationMatcher_ptr_fb5ee(
        this: *mut Self,
        matched: OpIndex,
        matcher: *const OperationMatcher,
    ) -> bool {
        match (*this).v_.__Cr_index_const_9b027() {
            0 => return true,
            1 => return (*__Cr_get_T_1362_7a9d7::<WordWithBits<32>, u32>(&raw mut (*this).v_)).op_eq(matched),
            2 => return true,
            3 => {
                let c = (*matcher).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(
                    V_AnyOrNone::new_OpIndex(matched),
                );
                if c.is_null() {
                    return false;
                }
                if op_ne_MaybeRegisterRepresentation((*c).rep.base, v_traits_Word32::rep.base.base) {
                    return false;
                }
                // TODO: Need to fix this for handles and such...
                return (*c).storage.integral
                    == ConstantOp_Storage::new(
                        *__Cr_get_T_1362_781e7::<WordWithBits<32>, u32>(&raw mut (*this).v_) as usize
                    )
                    .integral;
            }
            _ => {}
        }
        // unreachable
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatch_Word_0 {
    pub v_: variant_Wildcard_OpIndex_OpIndex_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatch_Word_0_Wildcard {
    pub _empty: u8,
}

impl ValueMatch_Word_0 {
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn new(index: *mut V<Word>) -> Self {
        Self { v_: variant_Wildcard_OpIndex_OpIndex_ptr::new_V_Word_ptr_ref_0_a3da(index) }
    }

    #[inline]
    pub unsafe fn matches(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) -> bool {
        if (*this).v_.__Cr_index_const_3a0eb() == 1 {
            return (*__Cr_get_T_1362_ef615::<ValueMatch_Word_0_Wildcard, OpIndex>(&raw mut (*this).v_)).op_eq(matched);
        }
        true
    }

    #[inline]
    pub unsafe fn bind(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) {
        if (*this).v_.__Cr_index_const_3a0eb() == 2 {
            **__Cr_get_T_1362_67a97::<ValueMatch_Word_0_Wildcard, OpIndex>(&raw mut (*this).v_) = matched;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionMatch<T> {
    pub v_: __Cr_variant_8a68b<
        OptionMatch_Wildcard<T>,
        T,
        *mut T,
        __variant_detail___copy_assignment_acfc9<
            __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
            __variant_detail___base_30e35<
                0,
                OptionMatch_Wildcard<T>,
                T,
                *mut T,
                __variant_detail___union_7b3af<
                    0,
                    OptionMatch_Wildcard<T>,
                    T,
                    *mut T,
                    __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
                >,
            >,
        >,
    >,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionMatch_Wildcard<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> OptionMatch<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            v_: __Cr_variant_8a68b::<
                OptionMatch_Wildcard<T>,
                T,
                *mut T,
                __variant_detail___copy_assignment_acfc9<
                    __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
                    __variant_detail___base_30e35<
                        0,
                        OptionMatch_Wildcard<T>,
                        T,
                        *mut T,
                        __variant_detail___union_7b3af<
                            0,
                            OptionMatch_Wildcard<T>,
                            T,
                            *mut T,
                            __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
                        >,
                    >,
                >,
            >::new_Wildcard_ref(OptionMatch_Wildcard::<T> { _empty: 0, _of: std::marker::PhantomData }),
        }
    }

    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn detail_new_T_ce95b(value: T) -> Self {
        Self {
            v_: __Cr_variant_8a68b::<
                OptionMatch_Wildcard<T>,
                T,
                *mut T,
                __variant_detail___copy_assignment_acfc9<
                    __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
                    __variant_detail___base_30e35<
                        0,
                        OptionMatch_Wildcard<T>,
                        T,
                        *mut T,
                        __variant_detail___union_7b3af<
                            0,
                            OptionMatch_Wildcard<T>,
                            T,
                            *mut T,
                            __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
                        >,
                    >,
                >,
            >::__Cr_new_T_1199_764e1(value),
        }
    }

    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn detail_new_T_a1719(value: *mut T) -> Self {
        Self {
            v_: __Cr_variant_8a68b::<
                OptionMatch_Wildcard<T>,
                T,
                *mut T,
                __variant_detail___copy_assignment_acfc9<
                    __variant_detail___traits_205bf<OptionMatch_Wildcard<T>, T, *mut T>,
                    __variant_detail___base_30e35<
                        0,
                        OptionMatch_Wildcard<T>,
                        T,
                        *mut T,
                        __variant_detail___union_7b3af<
                            0,
                            OptionMatch_Wildcard<T>,
                            T,
                            *mut T,
                            __variant_detail___union_ee079<1, T, *mut T, 2, 3>,
                        >,
                    >,
                >,
            >::__Cr_new_T_1199_244f3(value),
        }
    }

    #[inline]
    pub unsafe fn bind(this: *mut Self, matched: *const T) {
        if (*this).v_.__Cr_index_const_3a0eb() == 2 {
            **__Cr_get_T_1362_67a97::<OptionMatch_Wildcard<T>, T>(&raw mut (*this).v_) = *matched;
        }
    }
}

impl OptionMatch<u8> {
    #[inline]
    pub unsafe fn matches(this: *mut Self, matched: *const u8) -> bool {
        if (*this).v_.__Cr_index_const_3a0eb() == 1 {
            return *__Cr_get_T_1362_ef615::<OptionMatch_Wildcard<u8>, u8>(&raw mut (*this).v_) == *matched;
        }
        true
    }
}

impl OptionMatch<RegisterRepresentation> {
    #[inline]
    pub unsafe fn matches_RegisterRepresentation_ref(this: *mut Self, matched: *const RegisterRepresentation) -> bool {
        if (*this).v_.__Cr_index_const_3a0eb() == 1 {
            return op_eq_MaybeRegisterRepresentation(
                (*__Cr_get_T_1362_ef615::<OptionMatch_Wildcard<RegisterRepresentation>, RegisterRepresentation>(
                    &raw mut (*this).v_,
                ))
                .base,
                (*matched).base,
            );
        }
        true
    }
}

impl OptionMatch<WordRepresentation> {
    #[inline]
    pub unsafe fn matches_WordRepresentation_ref(this: *mut Self, matched: *const WordRepresentation) -> bool {
        if (*this).v_.__Cr_index_const_3a0eb() == 1 {
            return op_eq_MaybeRegisterRepresentation(
                (*__Cr_get_T_1362_ef615::<OptionMatch_Wildcard<WordRepresentation>, WordRepresentation>(
                    &raw mut (*this).v_,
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
    pub graph_: *const Graph,
}

impl OperationMatcher {
    #[inline]
    pub unsafe fn new(graph: *const Graph) -> Self { Self { graph_: graph } }

    #[inline]
    pub unsafe fn turboshaft_Is_V_AnyOrNone_const_95_d77a3<const N: u8>(self, op_idx: V_AnyOrNone) -> bool {
        Operation::turboshaft_Is_const_1005_d8ecd::<N>(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn turboshaft_Is_V_AnyOrNone_const_95_834cb<const N: usize, const M: usize>(
        self,
        op_idx: V_AnyOrNone,
    ) -> bool {
        Operation::turboshaft_Is_const_1005_782df::<N, M>(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn turboshaft_TryCast_V_AnyOrNone_const_100_a00ff<Op: Copy, const N: u8>(
        self,
        op_idx: V_AnyOrNone,
    ) -> *const Op {
        Operation::turboshaft_TryCast_const_1024_c504d::<Op, N>(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn turboshaft_TryCast_V_AnyOrNone_const_100_d4c35<T: Copy, const N: usize, const M: usize>(
        self,
        op_idx: V_AnyOrNone,
    ) -> *const T {
        Operation::turboshaft_TryCast_const_1024_ea395::<T, N, M>(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast<T: Copy>(self, op_idx: V_AnyOrNone) -> *const T {
        Operation::Cast_const::<T>(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn MatchConstantRightShift<T: Copy>(
        self,
        matched: V<Any>,
        input: *mut V<T>,
        rep: WordRepresentation,
        amount: *mut i32,
    ) -> bool {
        let op = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ShiftOp, { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 }>(V_AnyOrNone::new_T::<Any>(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && ShiftOp::IsRightShift((*op).kind)
            && op_eq_MaybeRegisterRepresentation((*op).rep.base.base, rep.base.base)
            && self.MatchIntegralWord32Constant_u32_ptr(
                V::<Any>::new_T::<WordWithBits<32>>(ShiftOp::right(op)),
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
    pub unsafe fn MatchConstantShiftRightArithmeticShiftOutZeros<T: Copy>(
        self,
        matched: V<Any>,
        input: *mut V<T>,
        rep: WordRepresentation,
        amount: *mut u16,
    ) -> bool {
        let op = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ShiftOp, { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 }>(V_AnyOrNone::new_T::<Any>(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && (*op).kind == shift_op_kind::kShiftRightArithmeticShiftOutZeros
            && op_eq_MaybeRegisterRepresentation((*op).rep.base.base, rep.base.base)
            && self.MatchIntegralWord32Constant_u32_ptr(
                V::<Any>::new_T::<WordWithBits<32>>(ShiftOp::right(op)),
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
    pub unsafe fn Get(self, op_idx: V_AnyOrNone) -> *const Operation { Graph::Get_const(self.graph_, op_idx.base) }

    #[inline]
    pub unsafe fn MatchZero(self, matched: V<Any>) -> bool {
        let op = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(V_AnyOrNone::new_T::<
            Any,
        >(matched));
        if op.is_null() {
            return false;
        }
        match (*op).kind {
            constant_op_kind::kWord32 | constant_op_kind::kWord64 => ConstantOp::integral(op) == 0,
            constant_op_kind::kFloat32 => Float32::get_scalar(&ConstantOp::float32(op)) == 0.0,
            constant_op_kind::kFloat64 => Float64::get_scalar(&ConstantOp::float64(op)) == 0.0,
            constant_op_kind::kSmi => ConstantOp::smi(op).value() == 0,
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn MatchIntegralZero(self, matched: V<Any>) -> bool {
        let mut constant: isize = 0;
        self.MatchSignedIntegralConstant(matched, &raw mut constant) && constant == 0
    }

    #[inline]
    pub unsafe fn MatchSmiZero(self, matched: V<Any>) -> bool {
        let op = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(V_AnyOrNone::new_T::<
            Any,
        >(matched));
        if op.is_null() {
            return false;
        }
        if (*op).kind != constant_op_kind::kSmi {
            return false;
        }
        ConstantOp::smi(op).value() == 0
    }

    #[inline]
    pub unsafe fn MatchFloat32Constant(self, matched: V<Any>, constant: *mut f32) -> bool {
        let op = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(V_AnyOrNone::new_T::<
            Any,
        >(matched));
        if op.is_null() {
            return false;
        }
        if (*op).kind != constant_op_kind::kFloat32 {
            return false;
        }
        *constant = Float32::get_scalar((*op).storage.float32());
        true
    }

    #[inline]
    pub unsafe fn MatchFloat32Constant_Float32_ptr(self, matched: V<Any>, constant: *mut Float32) -> bool {
        let op = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(V_AnyOrNone::new_T::<
            Any,
        >(matched));
        if op.is_null() {
            return false;
        }
        if (*op).kind != constant_op_kind::kFloat32 {
            return false;
        }
        *constant = *(*op).storage.float32();
        true
    }

    #[inline]
    pub unsafe fn MatchFloat64Constant(self, matched: V<Any>, constant: *mut f64) -> bool {
        let op = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(V_AnyOrNone::new_T::<
            Any,
        >(matched));
        if op.is_null() {
            return false;
        }
        if (*op).kind != constant_op_kind::kFloat64 {
            return false;
        }
        *constant = Float64::get_scalar((*op).storage.float64());
        true
    }

    #[inline]
    pub unsafe fn MatchFloat64Constant_Float64_ptr(self, matched: V<Any>, constant: *mut Float64) -> bool {
        let op = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(V_AnyOrNone::new_T::<
            Any,
        >(matched));
        if op.is_null() {
            return false;
        }
        if (*op).kind != constant_op_kind::kFloat64 {
            return false;
        }
        *constant = *(*op).storage.float64();
        true
    }

    #[inline]
    pub unsafe fn MatchFloat_f64_ptr(self, matched: V<Any>, value: *mut f64) -> bool {
        let op = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(V_AnyOrNone::new_T::<
            Any,
        >(matched));
        if op.is_null() {
            return false;
        }
        if (*op).kind == constant_op_kind::kFloat64 {
            *value = Float64::get_scalar((*op).storage.float64());
            return true;
        } else if (*op).kind == constant_op_kind::kFloat32 {
            *value = Float32::get_scalar((*op).storage.float32()) as f64;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchFloat(self, matched: V<Any>, value: f64) -> bool {
        let mut k = 0.0f64;
        if !self.MatchFloat_f64_ptr(matched, &raw mut k) {
            return false;
        }
        base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const value)
            == base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const k)
            || (isnan_f64(k) && isnan_f64(value))
    }

    #[inline]
    pub unsafe fn MatchHeapConstant(self, matched: V<Any>, tagged: *mut Handle<HeapObject>) -> bool {
        let op = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(V_AnyOrNone::new_T::<
            Any,
        >(matched));
        if op.is_null() {
            return false;
        }
        if !op_eq(
            (*op).kind,
            turboshaft_any_of_2aecf::<u8, __Cr___tuple_impl_babb9>::new_Kind_ref(
                &constant_op_kind::kHeapObject,
                &constant_op_kind::kCompressedHeapObject,
            ),
        ) {
            return false;
        }
        if !tagged.is_null() {
            *tagged = ConstantOp::handle(op);
        }
        true
    }

    #[inline]
    pub unsafe fn MatchIntegralWordConstant_usize_ptr(
        self,
        matched: V<Any>,
        rep: WordRepresentation,
        unsigned_constant: *mut usize,
        signed_constant: *mut isize,
    ) -> bool {
        let op = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(V_AnyOrNone::new_T::<
            Any,
        >(matched));
        if op.is_null() {
            return false;
        }
        match (*op).kind {
            constant_op_kind::kWord32
            | constant_op_kind::kWord64
            | constant_op_kind::kRelocatableWasmCall
            | constant_op_kind::kRelocatableWasmStubCall => {
                if rep.value() == WordRepresentation::Word32().to_Enum() {
                    if !unsigned_constant.is_null() {
                        *unsigned_constant = ConstantOp::integral(op) as u32 as usize;
                    }
                    if !signed_constant.is_null() {
                        *signed_constant = ConstantOp::signed_integral(op) as i32 as isize;
                    }
                    return true;
                } else if rep.value() == WordRepresentation::Word64().to_Enum() {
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
    pub unsafe fn MatchIntegralWordConstant(
        self,
        matched: V<Any>,
        rep: WordRepresentation,
        signed_constant: *mut isize,
    ) -> bool {
        self.MatchIntegralWordConstant_usize_ptr(matched, rep, std::ptr::null_mut::<usize>(), signed_constant)
    }

    #[inline]
    pub unsafe fn MatchIntegralWord32Constant_u32_ptr(self, matched: V<Any>, constant: *mut u32) -> bool {
        let mut value: usize = 0;
        if self.MatchIntegralWordConstant_usize_ptr(
            matched,
            WordRepresentation::Word32(),
            &raw mut value,
            std::ptr::null_mut::<isize>(),
        ) {
            *constant = value as u32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchIntegralWord64Constant_usize_ptr(self, matched: V<Any>, constant: *mut usize) -> bool {
        self.MatchIntegralWordConstant_usize_ptr(
            matched,
            WordRepresentation::Word64(),
            constant,
            std::ptr::null_mut::<isize>(),
        )
    }

    #[inline]
    pub unsafe fn MatchIntegralWord32Constant(self, matched: V<Any>, constant: u32) -> bool {
        let mut value: usize = 0;
        if self.MatchIntegralWordConstant_usize_ptr(
            matched,
            WordRepresentation::Word32(),
            &raw mut value,
            std::ptr::null_mut::<isize>(),
        ) {
            return value as u32 == constant;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchIntegralWord64Constant(self, matched: V<Any>, constant: *mut isize) -> bool {
        self.MatchIntegralWordConstant(matched, WordRepresentation::Word64(), constant)
    }

    #[inline]
    pub unsafe fn MatchIntegralWord32Constant_i32_ptr(self, matched: V<Any>, constant: *mut i32) -> bool {
        let mut value: isize = 0;
        if self.MatchIntegralWordConstant(matched, WordRepresentation::Word32(), &raw mut value) {
            *constant = value as i32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchSignedIntegralConstant(self, matched: V<Any>, constant: *mut isize) -> bool {
        let c = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(
            V_AnyOrNone::new_T::<Any>(matched),
        );
        if !c.is_null() {
            if (*c).kind == constant_op_kind::kWord32 || (*c).kind == constant_op_kind::kWord64 {
                *constant = ConstantOp::signed_integral(c);
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn MatchUnsignedIntegralConstant(self, matched: V<Any>, constant: *mut usize) -> bool {
        let c = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(
            V_AnyOrNone::new_T::<Any>(matched),
        );
        if !c.is_null() {
            if (*c).kind == constant_op_kind::kWord32 || (*c).kind == constant_op_kind::kWord64 {
                *constant = ConstantOp::integral(c);
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn MatchExternalConstant(self, matched: V<Any>, reference: *mut ExternalReference) -> bool {
        let op = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(V_AnyOrNone::new_T::<
            Any,
        >(matched));
        if op.is_null() {
            return false;
        }
        if (*op).kind != constant_op_kind::kExternal {
            return false;
        }
        *reference = *(*op).storage.external();
        true
    }

    #[inline]
    pub unsafe fn MatchWasmStubCallConstant(self, matched: V<Any>, stub_id: *mut usize) -> bool {
        let op = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(V_AnyOrNone::new_T::<
            Any,
        >(matched));
        if op.is_null() {
            return false;
        }
        if (*op).kind != constant_op_kind::kRelocatableWasmStubCall {
            return false;
        }
        *stub_id = ConstantOp::integral(op);
        true
    }

    #[inline]
    pub unsafe fn MatchChange_Float32(
        this: *const Self,
        matched: V<Any>,
        mut input: ValueMatch_Float32_1,
        mut kind: OptionMatch<u8>,
        mut assumption: OptionMatch<u8>,
        mut from: OptionMatch<RegisterRepresentation>,
        mut to: OptionMatch<RegisterRepresentation>,
    ) -> bool {
        let op = (*this).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ChangeOp, { OperationT::<ChangeOp>::turboshaft_opcode_5ad2a }>(V_AnyOrNone::new_T::<Any>(matched));
        if op.is_null() {
            return false;
        }
        if ValueMatch_Float32_1::detail_matches_OpIndex_OperationMatcher_ptr_0ef45(
            &raw mut input,
            ChangeOp::input::<UntaggedUnion<Word, Float>>(op).base,
            this,
        ) && OptionMatch::<u8>::matches(&raw mut kind, &raw const (*op).kind)
            && OptionMatch::<u8>::matches(&raw mut assumption, &raw const (*op).assumption)
            && OptionMatch::<RegisterRepresentation>::matches_RegisterRepresentation_ref(
                &raw mut from,
                &raw const (*op).from,
            )
            && OptionMatch::<RegisterRepresentation>::matches_RegisterRepresentation_ref(
                &raw mut to,
                &raw const (*op).to,
            )
        {
            ValueMatch_Float32_1::bind(&raw mut input, ChangeOp::input::<UntaggedUnion<Word, Float>>(op).base, this);
            OptionMatch::<u8>::bind(&raw mut kind, &raw const (*op).kind);
            OptionMatch::<u8>::bind(&raw mut assumption, &raw const (*op).assumption);
            OptionMatch::<RegisterRepresentation>::bind(&raw mut from, &raw const (*op).from);
            OptionMatch::<RegisterRepresentation>::bind(&raw mut to, &raw const (*op).to);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchChange_Word64(
        this: *const Self,
        matched: V<Any>,
        mut input: ValueMatch_Word64_1,
        mut kind: OptionMatch<u8>,
        mut assumption: OptionMatch<u8>,
        mut from: OptionMatch<RegisterRepresentation>,
        mut to: OptionMatch<RegisterRepresentation>,
    ) -> bool {
        let op = (*this).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ChangeOp, { OperationT::<ChangeOp>::turboshaft_opcode_5ad2a }>(V_AnyOrNone::new_T::<Any>(matched));
        if op.is_null() {
            return false;
        }
        if ValueMatch_Word64_1::detail_matches_OpIndex_OperationMatcher_ptr_90790(
            &raw mut input,
            ChangeOp::input::<UntaggedUnion<Word, Float>>(op).base,
            this,
        ) && OptionMatch::<u8>::matches(&raw mut kind, &raw const (*op).kind)
            && OptionMatch::<u8>::matches(&raw mut assumption, &raw const (*op).assumption)
            && OptionMatch::<RegisterRepresentation>::matches_RegisterRepresentation_ref(
                &raw mut from,
                &raw const (*op).from,
            )
            && OptionMatch::<RegisterRepresentation>::matches_RegisterRepresentation_ref(
                &raw mut to,
                &raw const (*op).to,
            )
        {
            ValueMatch_Word64_1::bind(&raw mut input, ChangeOp::input::<UntaggedUnion<Word, Float>>(op).base, this);
            OptionMatch::<u8>::bind(&raw mut kind, &raw const (*op).kind);
            OptionMatch::<u8>::bind(&raw mut assumption, &raw const (*op).assumption);
            OptionMatch::<RegisterRepresentation>::bind(&raw mut from, &raw const (*op).from);
            OptionMatch::<RegisterRepresentation>::bind(&raw mut to, &raw const (*op).to);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchTruncateWord64ToWord32(this: *const Self, matched: V<Any>, input: ValueMatch_Word64_1) -> bool {
        Self::MatchChange_Word64(
            this,
            matched,
            input,
            OptionMatch::<u8>::detail_new_T_ce95b(change_op_kind::kTruncate),
            OptionMatch::<u8>::new(),
            OptionMatch::<RegisterRepresentation>::detail_new_T_ce95b(RegisterRepresentation::Word64()),
            OptionMatch::<RegisterRepresentation>::detail_new_T_ce95b(RegisterRepresentation::Word32()),
        )
    }

    #[inline]
    pub unsafe fn MatchWordBinop_Word(
        this: *const Self,
        matched: V<Any>,
        mut left: ValueMatch_Word_0,
        mut right: ValueMatch_Word_0,
        mut kind: OptionMatch<u8>,
        mut rep: OptionMatch<WordRepresentation>,
    ) -> bool {
        let op = (*this).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<WordBinopOp, { OperationT::<WordBinopOp>::turboshaft_opcode_1c39e }>(V_AnyOrNone::new_T::<Any>(matched));
        if op.is_null() {
            return false;
        }
        if ValueMatch_Word_0::matches(&raw mut left, WordBinopOp::left_Word(op).base, this)
            && ValueMatch_Word_0::matches(&raw mut right, WordBinopOp::right_Word(op).base, this)
            && OptionMatch::<u8>::matches(&raw mut kind, &raw const (*op).kind)
            && OptionMatch::<WordRepresentation>::matches_WordRepresentation_ref(&raw mut rep, &raw const (*op).rep)
        {
            ValueMatch_Word_0::bind(&raw mut left, WordBinopOp::left_Word(op).base, this);
            ValueMatch_Word_0::bind(&raw mut right, WordBinopOp::right_Word(op).base, this);
            OptionMatch::<u8>::bind(&raw mut kind, &raw const (*op).kind);
            OptionMatch::<WordRepresentation>::bind(&raw mut rep, &raw const (*op).rep);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchWordBinop_Word32(
        this: *const Self,
        matched: V<Any>,
        mut left: ValueMatch_Word32_1,
        mut right: ValueMatch_Word32_1,
        mut kind: OptionMatch<u8>,
        mut rep: OptionMatch<WordRepresentation>,
    ) -> bool {
        let op = (*this).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<WordBinopOp, { OperationT::<WordBinopOp>::turboshaft_opcode_1c39e }>(V_AnyOrNone::new_T::<Any>(matched));
        if op.is_null() {
            return false;
        }
        if ValueMatch_Word32_1::detail_matches_OpIndex_OperationMatcher_ptr_fb5ee(
            &raw mut left,
            WordBinopOp::left_Word(op).base,
            this,
        ) && ValueMatch_Word32_1::detail_matches_OpIndex_OperationMatcher_ptr_fb5ee(
            &raw mut right,
            WordBinopOp::right_Word(op).base,
            this,
        ) && OptionMatch::<u8>::matches(&raw mut kind, &raw const (*op).kind)
            && OptionMatch::<WordRepresentation>::matches_WordRepresentation_ref(&raw mut rep, &raw const (*op).rep)
        {
            ValueMatch_Word32_1::bind(&raw mut left, WordBinopOp::left_Word(op).base, this);
            ValueMatch_Word32_1::bind(&raw mut right, WordBinopOp::right_Word(op).base, this);
            OptionMatch::<u8>::bind(&raw mut kind, &raw const (*op).kind);
            OptionMatch::<WordRepresentation>::bind(&raw mut rep, &raw const (*op).rep);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchWordBinop_Word64(
        this: *const Self,
        matched: V<Any>,
        mut left: ValueMatch_Word64_1,
        mut right: ValueMatch_Word64_1,
        mut kind: OptionMatch<u8>,
        mut rep: OptionMatch<WordRepresentation>,
    ) -> bool {
        let op = (*this).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<WordBinopOp, { OperationT::<WordBinopOp>::turboshaft_opcode_1c39e }>(V_AnyOrNone::new_T::<Any>(matched));
        if op.is_null() {
            return false;
        }
        if ValueMatch_Word64_1::detail_matches_OpIndex_OperationMatcher_ptr_90790(
            &raw mut left,
            WordBinopOp::left_Word(op).base,
            this,
        ) && ValueMatch_Word64_1::detail_matches_OpIndex_OperationMatcher_ptr_90790(
            &raw mut right,
            WordBinopOp::right_Word(op).base,
            this,
        ) && OptionMatch::<u8>::matches(&raw mut kind, &raw const (*op).kind)
            && OptionMatch::<WordRepresentation>::matches_WordRepresentation_ref(&raw mut rep, &raw const (*op).rep)
        {
            ValueMatch_Word64_1::bind(&raw mut left, WordBinopOp::left_Word(op).base, this);
            ValueMatch_Word64_1::bind(&raw mut right, WordBinopOp::right_Word(op).base, this);
            OptionMatch::<u8>::bind(&raw mut kind, &raw const (*op).kind);
            OptionMatch::<WordRepresentation>::bind(&raw mut rep, &raw const (*op).rep);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchWordAdd_Word(
        this: *const Self,
        matched: V<Any>,
        left: *mut V<Word>,
        right: *mut V<Word>,
        rep: WordRepresentation,
    ) -> bool {
        Self::MatchWordBinop_Word(
            this,
            matched,
            ValueMatch_Word_0::new(left),
            ValueMatch_Word_0::new(right),
            OptionMatch::<u8>::detail_new_T_ce95b(word_binop_op_kind::kAdd),
            OptionMatch::<WordRepresentation>::detail_new_T_ce95b(rep),
        )
    }

    #[inline]
    pub unsafe fn MatchWordAdd_Word64(
        this: *const Self,
        matched: V<Any>,
        left: *mut V<WordWithBits<64>>,
        right: *mut V<WordWithBits<64>>,
        rep: WordRepresentation,
    ) -> bool {
        Self::MatchWordBinop_Word64(
            this,
            matched,
            ValueMatch_Word64_1::new(left),
            ValueMatch_Word64_1::new(right),
            OptionMatch::<u8>::detail_new_T_ce95b(word_binop_op_kind::kAdd),
            OptionMatch::<WordRepresentation>::detail_new_T_ce95b(rep),
        )
    }

    #[inline]
    pub unsafe fn MatchWordSub_Word(
        this: *const Self,
        matched: V<Any>,
        left: *mut V<Word>,
        right: *mut V<Word>,
        rep: WordRepresentation,
    ) -> bool {
        Self::MatchWordBinop_Word(
            this,
            matched,
            ValueMatch_Word_0::new(left),
            ValueMatch_Word_0::new(right),
            OptionMatch::<u8>::detail_new_T_ce95b(word_binop_op_kind::kSub),
            OptionMatch::<WordRepresentation>::detail_new_T_ce95b(rep),
        )
    }

    #[inline]
    pub unsafe fn MatchWordSub_Word32(
        this: *const Self,
        matched: V<Any>,
        left: *mut V<WordWithBits<32>>,
        right: *mut V<WordWithBits<32>>,
        rep: WordRepresentation,
    ) -> bool {
        Self::MatchWordBinop_Word32(
            this,
            matched,
            ValueMatch_Word32_1::new(left),
            ValueMatch_Word32_1::new(right),
            OptionMatch::<u8>::detail_new_T_ce95b(word_binop_op_kind::kSub),
            OptionMatch::<WordRepresentation>::detail_new_T_ce95b(rep),
        )
    }

    #[inline]
    pub unsafe fn MatchWordMul_Word(
        this: *const Self,
        matched: V<Any>,
        left: *mut V<Word>,
        right: *mut V<Word>,
        rep: WordRepresentation,
    ) -> bool {
        Self::MatchWordBinop_Word(
            this,
            matched,
            ValueMatch_Word_0::new(left),
            ValueMatch_Word_0::new(right),
            OptionMatch::<u8>::detail_new_T_ce95b(word_binop_op_kind::kMul),
            OptionMatch::<WordRepresentation>::detail_new_T_ce95b(rep),
        )
    }

    #[inline]
    pub unsafe fn MatchBitwiseAnd_Word(
        this: *const Self,
        matched: V<Any>,
        left: *mut V<Word>,
        right: *mut V<Word>,
        rep: WordRepresentation,
    ) -> bool {
        Self::MatchWordBinop_Word(
            this,
            matched,
            ValueMatch_Word_0::new(left),
            ValueMatch_Word_0::new(right),
            OptionMatch::<u8>::detail_new_T_ce95b(word_binop_op_kind::kBitwiseAnd),
            OptionMatch::<WordRepresentation>::detail_new_T_ce95b(rep),
        )
    }

    #[inline]
    pub unsafe fn MatchBitwiseAnd_Word32(
        this: *const Self,
        matched: V<Any>,
        left: *mut V<WordWithBits<32>>,
        right: *mut V<WordWithBits<32>>,
        rep: WordRepresentation,
    ) -> bool {
        Self::MatchWordBinop_Word32(
            this,
            matched,
            ValueMatch_Word32_1::new(left),
            ValueMatch_Word32_1::new(right),
            OptionMatch::<u8>::detail_new_T_ce95b(word_binop_op_kind::kBitwiseAnd),
            OptionMatch::<WordRepresentation>::detail_new_T_ce95b(rep),
        )
    }

    #[inline]
    pub unsafe fn MatchBitwiseAnd_Word64(
        this: *const Self,
        matched: V<Any>,
        left: *mut V<WordWithBits<64>>,
        right: *mut V<WordWithBits<64>>,
        rep: WordRepresentation,
    ) -> bool {
        Self::MatchWordBinop_Word64(
            this,
            matched,
            ValueMatch_Word64_1::new(left),
            ValueMatch_Word64_1::new(right),
            OptionMatch::<u8>::detail_new_T_ce95b(word_binop_op_kind::kBitwiseAnd),
            OptionMatch::<WordRepresentation>::detail_new_T_ce95b(rep),
        )
    }

    #[inline]
    pub unsafe fn MatchBitwiseXor_Word(
        this: *const Self,
        matched: V<Any>,
        left: *mut V<Word>,
        right: *mut V<Word>,
        rep: WordRepresentation,
    ) -> bool {
        Self::MatchWordBinop_Word(
            this,
            matched,
            ValueMatch_Word_0::new(left),
            ValueMatch_Word_0::new(right),
            OptionMatch::<u8>::detail_new_T_ce95b(word_binop_op_kind::kBitwiseXor),
            OptionMatch::<WordRepresentation>::detail_new_T_ce95b(rep),
        )
    }

    #[inline]
    pub unsafe fn MatchBitwiseAndWithConstant_Word32(
        this: *const Self,
        matched: V<Any>,
        value: *mut V<WordWithBits<32>>,
        constant: *mut usize,
        rep: WordRepresentation,
    ) -> bool {
        let mut left = V::<WordWithBits<32>>::new();
        let mut right = V::<WordWithBits<32>>::new();
        if !Self::MatchBitwiseAnd_Word32(this, matched, &raw mut left, &raw mut right, rep) {
            return false;
        }
        if (*this).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<WordWithBits<32>>(right),
            rep,
            constant,
            std::ptr::null_mut::<isize>(),
        ) {
            *value = left;
            return true;
        } else if (*this).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<WordWithBits<32>>(left),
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
    pub unsafe fn MatchBitwiseAndWithConstant_Word64(
        this: *const Self,
        matched: V<Any>,
        value: *mut V<WordWithBits<64>>,
        constant: *mut usize,
        rep: WordRepresentation,
    ) -> bool {
        let mut left = V::<WordWithBits<64>>::new();
        let mut right = V::<WordWithBits<64>>::new();
        if !Self::MatchBitwiseAnd_Word64(this, matched, &raw mut left, &raw mut right, rep) {
            return false;
        }
        if (*this).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<WordWithBits<64>>(right),
            rep,
            constant,
            std::ptr::null_mut::<isize>(),
        ) {
            *value = left;
            return true;
        } else if (*this).MatchIntegralWordConstant_usize_ptr(
            V::<Any>::new_T::<WordWithBits<64>>(left),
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
    pub unsafe fn MatchEqual_Word32(
        self,
        matched: V<Any>,
        left: *mut V<WordWithBits<32>>,
        right: *mut V<WordWithBits<32>>,
    ) -> bool {
        let op = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ComparisonOp, { OperationT::<ComparisonOp>::turboshaft_opcode_3c93f }>(V_AnyOrNone::new_T::<Any>(matched));
        if op.is_null()
            || (*op).kind != comparison_op_kind::kEqual
            || op_ne_MaybeRegisterRepresentation((*op).rep.base, V::<WordWithBits<32>>::turboshaft_rep_cb902.base.base)
        {
            return false;
        }
        *left = V::<WordWithBits<32>>::Cast_T::<Any>(ComparisonOp::left::<Any>(op));
        *right = V::<WordWithBits<32>>::Cast_T::<Any>(ComparisonOp::right::<Any>(op));
        true
    }

    #[inline]
    pub unsafe fn MatchFloatUnary(
        self,
        matched: V<Any>,
        input: *mut V<Float>,
        kind: FloatUnaryOp_Kind,
        rep: FloatRepresentation,
    ) -> bool {
        let op = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<FloatUnaryOp, { OperationT::<FloatUnaryOp>::turboshaft_opcode_fd8f8 }>(V_AnyOrNone::new_T::<Any>(matched));
        if op.is_null() || (*op).kind != kind || op_ne_MaybeRegisterRepresentation((*op).rep.base.base, rep.base.base) {
            return false;
        }
        *input = FloatUnaryOp::input(op);
        true
    }

    #[inline]
    pub unsafe fn MatchFloatRoundDown(self, matched: V<Any>, input: *mut V<Float>, rep: FloatRepresentation) -> bool {
        self.MatchFloatUnary(matched, input, float_unary_op_kind::kRoundDown, rep)
    }

    #[inline]
    pub unsafe fn MatchFloatBinary(
        self,
        matched: V<Any>,
        left: *mut V<Float>,
        right: *mut V<Float>,
        kind: FloatBinopOp_Kind,
        rep: FloatRepresentation,
    ) -> bool {
        let op = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<FloatBinopOp, { OperationT::<FloatBinopOp>::turboshaft_opcode_573f2 }>(V_AnyOrNone::new_T::<Any>(matched));
        if op.is_null() || (*op).kind != kind || op_ne_MaybeRegisterRepresentation((*op).rep.base.base, rep.base.base) {
            return false;
        }
        *left = FloatBinopOp::left(op);
        *right = FloatBinopOp::right(op);
        true
    }

    #[inline]
    pub unsafe fn MatchFloatSub(
        self,
        matched: V<Any>,
        left: *mut V<Float>,
        right: *mut V<Float>,
        rep: FloatRepresentation,
    ) -> bool {
        self.MatchFloatBinary(matched, left, right, float_binop_op_kind::kSub, rep)
    }

    #[inline]
    pub unsafe fn MatchConstantShift_Word_Kind_ptr(
        self,
        matched: V<Any>,
        input: *mut V<Word>,
        kind: *mut ShiftOp_Kind,
        rep: *mut WordRepresentation,
        amount: *mut i32,
    ) -> bool {
        let op = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ShiftOp, { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 }>(V_AnyOrNone::new_T::<Any>(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && self.MatchIntegralWord32Constant_u32_ptr(
                V::<Any>::new_T::<WordWithBits<32>>(ShiftOp::right(op)),
                &raw mut rhs_constant,
            )
            && (rhs_constant as usize) < (*op).rep.base.base.bit_width() as usize
        {
            *input = ShiftOp::left::<Word>(op);
            *kind = (*op).kind;
            *rep = (*op).rep;
            *amount = rhs_constant as i32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchConstantShift_Word(
        self,
        matched: V<Any>,
        input: *mut V<Word>,
        kind: ShiftOp_Kind,
        rep: WordRepresentation,
        amount: *mut i32,
    ) -> bool {
        let op = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ShiftOp, { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 }>(V_AnyOrNone::new_T::<Any>(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && (*op).kind == kind
            && (op_eq_MaybeRegisterRepresentation((*op).rep.base.base, rep.base.base)
                || (ShiftOp::AllowsWord64ToWord32Truncation(kind)
                    && op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base)
                    && op_eq_MaybeRegisterRepresentation((*op).rep.base.base, WordRepresentation::Word64().base.base)))
            && self.MatchIntegralWord32Constant_u32_ptr(
                V::<Any>::new_T::<WordWithBits<32>>(ShiftOp::right(op)),
                &raw mut rhs_constant,
            )
            && (rhs_constant as usize) < rep.base.base.bit_width() as usize
        {
            *input = ShiftOp::left::<Word>(op);
            *amount = rhs_constant as i32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchConstantLeftShift_Word(
        self,
        matched: V<Any>,
        input: *mut V<Word>,
        rep: WordRepresentation,
        amount: *mut i32,
    ) -> bool {
        let op = self.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ShiftOp, { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 }>(V_AnyOrNone::new_T::<Any>(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && (*op).kind == shift_op_kind::kShiftLeft
            && op_eq_MaybeRegisterRepresentation((*op).rep.base.base, rep.base.base)
            && self.MatchIntegralWord32Constant_u32_ptr(
                V::<Any>::new_T::<WordWithBits<32>>(ShiftOp::right(op)),
                &raw mut rhs_constant,
            )
            && rhs_constant < rep.base.base.bit_width() as u32
        {
            *input = ShiftOp::left::<Word>(op);
            *amount = rhs_constant as i32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchPhi(self, matched: V<Any>, mut input_count: __Cr_optional_15d95<i32>) -> bool {
        let phi = self
            .turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<PhiOp, { OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(
                V_AnyOrNone::new_T::<Any>(matched),
            );
        if !phi.is_null() {
            return !input_count.base.base.base.base.base.__Cr_has_value_const_bef97()
                || (*phi).base.base.input_count as i32
                    == *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut input_count);
        }
        false
    }

    #[inline]
    pub unsafe fn MatchPowerOfTwoWordConstant(
        self,
        matched: V<Any>,
        ret_cst: *mut isize,
        rep: WordRepresentation,
    ) -> bool {
        let mut loc_cst: isize = 0;
        if self.MatchIntegralWordConstant(matched, rep, &raw mut loc_cst) {
            if IsPowerOfTwo_isize(loc_cst) {
                *ret_cst = loc_cst;
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn MatchPowerOfTwoWord32Constant(self, matched: V<Any>, divisor: *mut i32) -> bool {
        let mut cst: isize = 0;
        if self.MatchPowerOfTwoWordConstant(matched, &raw mut cst, WordRepresentation::Word32()) {
            *divisor = cst as i32;
            return true;
        }
        false
    }
}

impl ValueMatch_Float32_1 {
    #[inline]
    pub unsafe fn detail_matches_OpIndex_OperationMatcher_ptr_0ef45(
        this: *mut Self,
        matched: OpIndex,
        matcher: *const OperationMatcher,
    ) -> bool {
        match (*this).v_.__Cr_index_const_9b027() {
            0 => return true,
            1 => return (*__Cr_get_T_1362_7a9d7::<FloatWithBits<32>, f32>(&raw mut (*this).v_)).op_eq(matched),
            2 => return true,
            3 => {
                let c = (*matcher).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(
                    V_AnyOrNone::new_OpIndex(matched),
                );
                if c.is_null() {
                    return false;
                }
                if op_ne_MaybeRegisterRepresentation((*c).rep.base, v_traits_Float32::rep.base.base) {
                    return false;
                }
                // TODO: Need to fix this for handles and such...
                return (*c).storage.integral
                    == ConstantOp_Storage::new(rt::f32_to_usize(*__Cr_get_T_1362_781e7::<FloatWithBits<32>, f32>(
                        &raw mut (*this).v_,
                    )))
                    .integral;
            }
            _ => {}
        }
        // unreachable
        false
    }
}

impl ValueMatch_Word64_1 {
    #[inline]
    pub unsafe fn detail_matches_OpIndex_OperationMatcher_ptr_90790(
        this: *mut Self,
        matched: OpIndex,
        matcher: *const OperationMatcher,
    ) -> bool {
        match (*this).v_.__Cr_index_const_9b027() {
            0 => return true,
            1 => return (*__Cr_get_T_1362_7a9d7::<WordWithBits<64>, usize>(&raw mut (*this).v_)).op_eq(matched),
            2 => return true,
            3 => {
                let c = (*matcher).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(
                    V_AnyOrNone::new_OpIndex(matched),
                );
                if c.is_null() {
                    return false;
                }
                if op_ne_MaybeRegisterRepresentation((*c).rep.base, v_traits_Word64::rep.base.base) {
                    return false;
                }
                // TODO: Need to fix this for handles and such...
                return (*c).storage.integral
                    == ConstantOp_Storage::new(*__Cr_get_T_1362_781e7::<WordWithBits<64>, usize>(&raw mut (*this).v_))
                        .integral;
            }
            _ => {}
        }
        // unreachable
        false
    }
}
