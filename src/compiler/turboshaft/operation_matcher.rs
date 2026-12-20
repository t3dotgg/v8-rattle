// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/operation-matcher.h

use crate::lib::__math::traits::isnan_f64;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::variant::{
    __Cr_get_1_Wildcard_Kind_Kind_ptr_variant_Wildcard_Kind_Kind_ptr_ref_1362_3fc70,
    __Cr_get_1_Wildcard_Kind_Kind_ptr_variant_Wildcard_Kind_Kind_ptr_ref_1362_bb2a2,
    __Cr_get_2_Wildcard_Kind_Kind_ptr_variant_Wildcard_Kind_Kind_ptr_ref_1362_d1eca,
    __Cr_get_2_Wildcard_Kind_Kind_ptr_variant_Wildcard_Kind_Kind_ptr_ref_1362_f42df,
    __Cr_variant_Wildcard_Kind_Kind_ptr_86831, __Cr_variant_Wildcard_Kind_Kind_ptr_8adcd, get_1_Wildcard_6617,
    get_1_Wildcard_95a0, get_1_Wildcard_OpIndex_OpIndex_ptr, get_1_Wildcard_ab03, get_1_Wildcard_b804,
    get_1_Wildcard_c3ab, get_1_Wildcard_fd5c, get_2_Wildcard_3095, get_2_Wildcard_4083, get_2_Wildcard_80fd,
    get_2_Wildcard_8232, get_2_Wildcard_OpIndex_OpIndex_ptr, get_2_Wildcard_a219, get_2_Wildcard_d127,
    get_3_Wildcard_2683, get_3_Wildcard_483b, get_3_Wildcard_a7f3, variant_Wildcard_2477, variant_Wildcard_4ba4,
    variant_Wildcard_OpIndex_OpIndex_ptr, variant_Wildcard_OpIndex_OpIndex_ptr_f32,
    variant_Wildcard_OpIndex_OpIndex_ptr_u32, variant_Wildcard_OpIndex_cb55, variant_Wildcard_de64,
};
use crate::src::base::macros::bit_cast_usize_f64;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    OpIndex, V_Any, V_AnyOrNone, V_Float, V_Float32, V_Word, V_Word32, V_Word64, v_traits_Float32, v_traits_Word32,
    v_traits_Word64,
};
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AtomicRMWOp, BitcastWord32PairToFloat64Op, BranchOp, CallOp, ChangeOp, ChangeOp_Assumption,
    ChangeOp_Kind, ComparisonOp, ConstantOp, ConstantOp_Storage, ConvertUntaggedToJSPrimitiveOp, DeoptimizeIfOp,
    FloatBinopOp, FloatBinopOp_Kind, FloatUnaryOp, FloatUnaryOp_Kind, FrameStateOp, LoadOp, MakeTupleOp,
    MemoryBarrierOp, Operation, OsrValueOp, OverflowCheckedBinopOp, OverflowCheckedUnaryOp, ParameterOp, PhiOp,
    ProjectionOp, RetainOp, SelectOp, SetStackPointerOp, ShiftOp, ShiftOp_Kind, Simd128BinopOp, Simd128ConstantOp,
    Simd128ExtractLaneOp, Simd128LoadTransformOp, Simd128ReplaceLaneOp, Simd128ShiftOp, Simd128SplatOp,
    Simd128TernaryOp, Simd128TestOp, Simd128UnaryOp, Simd256BinopOp, Simd256ConstantOp, Simd256Extract128LaneOp,
    Simd256SplatOp, Simd256TernaryOp, Simd256UnaryOp, StackPointerGreaterThanOp, StackSlotOp, StaticAssertOp, SwitchOp,
    TaggedBitcastOp, TailCallOp, TrapIfOp, TryChangeOp, WasmTrapOp, Word64AddSub128BinopOp, WordBinopDeoptOnOverflowOp,
    WordBinopOp, WordBinopOp_Kind, WordUnaryOp, change_op_kind, comparison_op_kind, constant_op_kind,
    float_binop_op_kind, float_unary_op_kind, shift_op_kind, word_binop_op_kind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, RegisterRepresentation, WordRepresentation, op_eq_MaybeRegisterRepresentation,
    op_ne_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::utils::{
    turboshaft_any_of_Kind_Kind_b47f9, turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_1b674,
};
use crate::src::copies::base::bits::IsPowerOfTwo_isize;
use crate::src::handles::handles::Handle_HeapObject;
use crate::src::utils::boxed_float::{Float32, Float64};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatch_Float32_1 {
    pub v_: variant_Wildcard_OpIndex_OpIndex_ptr_f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatch_Word32_1 {
    pub v_: variant_Wildcard_OpIndex_OpIndex_ptr_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatch_Word64_1 {
    pub v_: variant_Wildcard_OpIndex_cb55,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatch_Float32_1_Wildcard {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatch_Word32_1_Wildcard {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatch_Word64_1_Wildcard {
    pub _empty: u8,
}

impl ValueMatch_Float32_1 {
    #[inline]
    pub unsafe fn new(index: *mut V_Float32) -> Self {
        Self { v_: variant_Wildcard_OpIndex_OpIndex_ptr_f32::new_2ca9(index) }
    }
}

impl ValueMatch_Word32_1 {
    #[inline]
    pub unsafe fn new_V_Word32_ptr(index: *mut V_Word32) -> Self {
        Self { v_: variant_Wildcard_OpIndex_OpIndex_ptr_u32::new_V_Word32_ptr_ref_fdba(index) }
    }
}

impl ValueMatch_Word64_1 {
    #[inline]
    pub unsafe fn new(index: *mut V_Word64) -> Self {
        Self { v_: variant_Wildcard_OpIndex_cb55::new_V_Word64_ptr_ref_f016(index) }
    }
}

impl ValueMatch_Word32_1 {
    #[inline]
    pub unsafe fn new(constant: u32) -> Self {
        Self { v_: variant_Wildcard_OpIndex_OpIndex_ptr_u32::new_u32_ref_0_0_0_u32_3_0(constant) }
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
    #[inline]
    pub unsafe fn new(index: *mut V_Word) -> Self {
        Self { v_: variant_Wildcard_OpIndex_OpIndex_ptr::new_V_Word_ptr_ref_0_a3da(index) }
    }

    #[inline]
    pub unsafe fn matches(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) -> bool {
        if (*this).v_.index() == 1 {
            return (*get_1_Wildcard_OpIndex_OpIndex_ptr(&raw mut (*this).v_)).op_eq(matched);
        }
        true
    }

    #[inline]
    pub unsafe fn bind(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) {
        if (*this).v_.index() == 2 {
            **get_2_Wildcard_OpIndex_OpIndex_ptr(&raw mut (*this).v_) = matched;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionMatch_Assumption {
    pub v_: variant_Wildcard_4ba4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_OptionMatch_Kind_60f0b {
    pub v_: __Cr_variant_Wildcard_Kind_Kind_ptr_8adcd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionMatch_RegisterRepresentation {
    pub v_: variant_Wildcard_2477,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_OptionMatch_Kind_e2e4c {
    pub v_: __Cr_variant_Wildcard_Kind_Kind_ptr_86831,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionMatch_WordRepresentation {
    pub v_: variant_Wildcard_de64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionMatch_Assumption_Wildcard {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_OptionMatch_Kind_Wildcard_456e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionMatch_RegisterRepresentation_Wildcard {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_OptionMatch_Kind_Wildcard_b3c1e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionMatch_WordRepresentation_Wildcard {
    pub _empty: u8,
}

impl OptionMatch_Assumption {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            v_: variant_Wildcard_4ba4::new_Wildcard_0_0_0_Wildcard_0_0(OptionMatch_Assumption_Wildcard { _empty: 0 }),
        }
    }
}

impl detail_OptionMatch_Kind_e2e4c {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            v_: __Cr_variant_Wildcard_Kind_Kind_ptr_86831::new_Wildcard_0_0_0_Wildcard_0_0(
                detail_OptionMatch_Kind_Wildcard_b3c1e { _empty: 0 },
            ),
        }
    }
}

impl OptionMatch_WordRepresentation {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            v_: variant_Wildcard_de64::new_Wildcard_0_0_0_Wildcard_0_0(OptionMatch_WordRepresentation_Wildcard {
                _empty: 0,
            }),
        }
    }
}

impl detail_OptionMatch_Kind_60f0b {
    #[inline]
    pub unsafe fn new(value: ChangeOp_Kind) -> Self {
        Self { v_: __Cr_variant_Wildcard_Kind_Kind_ptr_8adcd::new_Kind_ref_0_0_0_Kind_1_0(value) }
    }
}

impl OptionMatch_RegisterRepresentation {
    #[inline]
    pub unsafe fn new(value: RegisterRepresentation) -> Self { Self { v_: variant_Wildcard_2477::new_494f(value) } }
}

impl detail_OptionMatch_Kind_e2e4c {
    #[inline]
    pub unsafe fn new_Kind_ref(value: WordBinopOp_Kind) -> Self {
        Self { v_: __Cr_variant_Wildcard_Kind_Kind_ptr_86831::new_Kind_ref_0_0_0_Kind_1_0(value) }
    }
}

impl OptionMatch_WordRepresentation {
    #[inline]
    pub unsafe fn new_WordRepresentation_ref(value: WordRepresentation) -> Self {
        Self { v_: variant_Wildcard_de64::new_f4a8(value) }
    }
}

impl detail_OptionMatch_Kind_e2e4c {
    #[inline]
    pub unsafe fn new_Kind_ptr(value: *mut WordBinopOp_Kind) -> Self {
        Self { v_: __Cr_variant_Wildcard_Kind_Kind_ptr_86831::new_Kind_ptr_ref_0_0_0_Kind_ptr_2_0(value) }
    }
}

impl OptionMatch_WordRepresentation {
    #[inline]
    pub unsafe fn new_WordRepresentation_ptr(value: *mut WordRepresentation) -> Self {
        Self { v_: variant_Wildcard_de64::new_206d(value) }
    }
}

impl OptionMatch_Assumption {
    #[inline]
    pub unsafe fn matches(this: *mut Self, matched: *const ChangeOp_Assumption) -> bool {
        if (*this).v_.index() == 1 {
            return *get_1_Wildcard_b804(&raw mut (*this).v_) == *matched;
        }
        true
    }
}

impl detail_OptionMatch_Kind_60f0b {
    #[inline]
    pub unsafe fn matches(this: *mut Self, matched: *const ChangeOp_Kind) -> bool {
        if (*this).v_.index() == 1 {
            return *__Cr_get_1_Wildcard_Kind_Kind_ptr_variant_Wildcard_Kind_Kind_ptr_ref_1362_bb2a2(
                &raw mut (*this).v_,
            ) == *matched;
        }
        true
    }
}

impl OptionMatch_RegisterRepresentation {
    #[inline]
    pub unsafe fn matches(this: *mut Self, matched: *const RegisterRepresentation) -> bool {
        if (*this).v_.index() == 1 {
            return op_eq_MaybeRegisterRepresentation(
                (*get_1_Wildcard_fd5c(&raw mut (*this).v_)).base,
                (*matched).base,
            );
        }
        true
    }
}

impl detail_OptionMatch_Kind_e2e4c {
    #[inline]
    pub unsafe fn matches(this: *mut Self, matched: *const WordBinopOp_Kind) -> bool {
        if (*this).v_.index() == 1 {
            return *__Cr_get_1_Wildcard_Kind_Kind_ptr_variant_Wildcard_Kind_Kind_ptr_ref_1362_3fc70(
                &raw mut (*this).v_,
            ) == *matched;
        }
        true
    }
}

impl OptionMatch_WordRepresentation {
    #[inline]
    pub unsafe fn matches(this: *mut Self, matched: *const WordRepresentation) -> bool {
        if (*this).v_.index() == 1 {
            return op_eq_MaybeRegisterRepresentation(
                (*get_1_Wildcard_95a0(&raw mut (*this).v_)).base.base,
                (*matched).base.base,
            );
        }
        true
    }
}

impl OptionMatch_Assumption {
    #[inline]
    pub unsafe fn bind(this: *mut Self, matched: *const ChangeOp_Assumption) {
        if (*this).v_.index() == 2 {
            **get_2_Wildcard_3095(&raw mut (*this).v_) = *matched;
        }
    }
}

impl detail_OptionMatch_Kind_60f0b {
    #[inline]
    pub unsafe fn bind(this: *mut Self, matched: *const ChangeOp_Kind) {
        if (*this).v_.index() == 2 {
            **__Cr_get_2_Wildcard_Kind_Kind_ptr_variant_Wildcard_Kind_Kind_ptr_ref_1362_f42df(&raw mut (*this).v_) =
                *matched;
        }
    }
}

impl OptionMatch_RegisterRepresentation {
    #[inline]
    pub unsafe fn bind(this: *mut Self, matched: *const RegisterRepresentation) {
        if (*this).v_.index() == 2 {
            **get_2_Wildcard_a219(&raw mut (*this).v_) = *matched;
        }
    }
}

impl detail_OptionMatch_Kind_e2e4c {
    #[inline]
    pub unsafe fn bind(this: *mut Self, matched: *const WordBinopOp_Kind) {
        if (*this).v_.index() == 2 {
            **__Cr_get_2_Wildcard_Kind_Kind_ptr_variant_Wildcard_Kind_Kind_ptr_ref_1362_d1eca(&raw mut (*this).v_) =
                *matched;
        }
    }
}

impl OptionMatch_WordRepresentation {
    #[inline]
    pub unsafe fn bind(this: *mut Self, matched: *const WordRepresentation) {
        if (*this).v_.index() == 2 {
            **get_2_Wildcard_80fd(&raw mut (*this).v_) = *matched;
        }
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
    pub unsafe fn Is_AllocateOp(self, op_idx: V_AnyOrNone) -> bool {
        Operation::Is_AllocateOp(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Is_ComparisonOp(self, op_idx: V_AnyOrNone) -> bool {
        Operation::Is_ComparisonOp(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Is_ConstantOp(self, op_idx: V_AnyOrNone) -> bool {
        Operation::Is_ConstantOp(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Is_6bc1(self, op_idx: V_AnyOrNone) -> bool {
        Operation::Is_f3d6(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Is_eac0(self, op_idx: V_AnyOrNone) -> bool {
        Operation::Is_e94a(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Is_dc5a(self, op_idx: V_AnyOrNone) -> bool {
        Operation::Is_0020(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Is_95fd(self, op_idx: V_AnyOrNone) -> bool {
        Operation::Is_f293(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Is_b388(self, op_idx: V_AnyOrNone) -> bool {
        Operation::Is_9284(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Is_c22b(self, op_idx: V_AnyOrNone) -> bool {
        Operation::Is_7ecd(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Is_PhiOp(self, op_idx: V_AnyOrNone) -> bool {
        Operation::Is_PhiOp(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_ChangeOp(self, op_idx: V_AnyOrNone) -> *const ChangeOp {
        Operation::TryCast_ChangeOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_ComparisonOp(self, op_idx: V_AnyOrNone) -> *const ComparisonOp {
        Operation::TryCast_ComparisonOp(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_ConstantOp(self, op_idx: V_AnyOrNone) -> *const ConstantOp {
        Operation::TryCast_ConstantOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_ConvertUntaggedToJSPrimitiveOp(
        self,
        op_idx: V_AnyOrNone,
    ) -> *const ConvertUntaggedToJSPrimitiveOp {
        Operation::TryCast_ConvertUntaggedToJSPrimitiveOp(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_FloatBinopOp(self, op_idx: V_AnyOrNone) -> *const FloatBinopOp {
        Operation::TryCast_FloatBinopOp(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_FloatUnaryOp(self, op_idx: V_AnyOrNone) -> *const FloatUnaryOp {
        Operation::TryCast_FloatUnaryOp(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_LoadOp(self, op_idx: V_AnyOrNone) -> *const LoadOp {
        Operation::TryCast_LoadOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_MakeTupleOp(self, op_idx: V_AnyOrNone) -> *const MakeTupleOp {
        Operation::TryCast_MakeTupleOp(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_41a5(self, op_idx: V_AnyOrNone) -> *const ComparisonOp {
        Operation::TryCast_8dd2(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_6ad0(self, op_idx: V_AnyOrNone) -> *const FloatUnaryOp {
        Operation::TryCast_f834(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_a759(self, op_idx: V_AnyOrNone) -> *const PhiOp {
        Operation::TryCast_50b9(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_3d3e(self, op_idx: V_AnyOrNone) -> *const Simd128UnaryOp {
        Operation::TryCast_da28(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_0592(self, op_idx: V_AnyOrNone) -> *const TaggedBitcastOp {
        Operation::TryCast_388a(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_9d79(self, op_idx: V_AnyOrNone) -> *const WordBinopDeoptOnOverflowOp {
        Operation::TryCast_5acf(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_OverflowCheckedBinopOp(self, op_idx: V_AnyOrNone) -> *const OverflowCheckedBinopOp {
        Operation::TryCast_OverflowCheckedBinopOp(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_OverflowCheckedUnaryOp(self, op_idx: V_AnyOrNone) -> *const OverflowCheckedUnaryOp {
        Operation::TryCast_OverflowCheckedUnaryOp(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_PhiOp(self, op_idx: V_AnyOrNone) -> *const PhiOp {
        Operation::TryCast_PhiOp(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_ProjectionOp(self, op_idx: V_AnyOrNone) -> *const ProjectionOp {
        Operation::TryCast_ProjectionOp(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_SelectOp(self, op_idx: V_AnyOrNone) -> *const SelectOp {
        Operation::TryCast_SelectOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_ShiftOp(self, op_idx: V_AnyOrNone) -> *const ShiftOp {
        Operation::TryCast_ShiftOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_TaggedBitcastOp(self, op_idx: V_AnyOrNone) -> *const TaggedBitcastOp {
        Operation::TryCast_TaggedBitcastOp(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_Word64AddSub128BinopOp(self, op_idx: V_AnyOrNone) -> *const Word64AddSub128BinopOp {
        Operation::TryCast_Word64AddSub128BinopOp(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn TryCast_WordBinopOp(self, op_idx: V_AnyOrNone) -> *const WordBinopOp {
        Operation::TryCast_WordBinopOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_AbortCSADcheckOp(self, op_idx: V_AnyOrNone) -> *const AbortCSADcheckOp {
        Operation::Cast_AbortCSADcheckOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_AtomicRMWOp(self, op_idx: V_AnyOrNone) -> *const AtomicRMWOp {
        Operation::Cast_AtomicRMWOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_BitcastWord32PairToFloat64Op(self, op_idx: V_AnyOrNone) -> *const BitcastWord32PairToFloat64Op {
        Operation::Cast_BitcastWord32PairToFloat64Op_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_BranchOp(self, op_idx: V_AnyOrNone) -> *const BranchOp {
        Operation::Cast_BranchOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_CallOp(self, op_idx: V_AnyOrNone) -> *const CallOp {
        Operation::Cast_CallOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_ChangeOp(self, op_idx: V_AnyOrNone) -> *const ChangeOp {
        Operation::Cast_ChangeOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_ComparisonOp(self, op_idx: V_AnyOrNone) -> *const ComparisonOp {
        Operation::Cast_ComparisonOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_ConstantOp(self, op_idx: V_AnyOrNone) -> *const ConstantOp {
        Operation::Cast_ConstantOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_DeoptimizeIfOp(self, op_idx: V_AnyOrNone) -> *const DeoptimizeIfOp {
        Operation::Cast_DeoptimizeIfOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_FloatBinopOp(self, op_idx: V_AnyOrNone) -> *const FloatBinopOp {
        Operation::Cast_FloatBinopOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_FloatUnaryOp(self, op_idx: V_AnyOrNone) -> *const FloatUnaryOp {
        Operation::Cast_FloatUnaryOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_FrameStateOp(self, op_idx: V_AnyOrNone) -> *const FrameStateOp {
        Operation::Cast_FrameStateOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_MemoryBarrierOp(self, op_idx: V_AnyOrNone) -> *const MemoryBarrierOp {
        Operation::Cast_MemoryBarrierOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_95e2(self, op_idx: V_AnyOrNone) -> *const Simd128UnaryOp {
        Operation::Cast_b38e(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_OsrValueOp(self, op_idx: V_AnyOrNone) -> *const OsrValueOp {
        Operation::Cast_OsrValueOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_ParameterOp(self, op_idx: V_AnyOrNone) -> *const ParameterOp {
        Operation::Cast_ParameterOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_PhiOp(self, op_idx: V_AnyOrNone) -> *const PhiOp {
        Operation::Cast_PhiOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_ProjectionOp(self, op_idx: V_AnyOrNone) -> *const ProjectionOp {
        Operation::Cast_ProjectionOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_RetainOp(self, op_idx: V_AnyOrNone) -> *const RetainOp {
        Operation::Cast_RetainOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_SelectOp(self, op_idx: V_AnyOrNone) -> *const SelectOp {
        Operation::Cast_SelectOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_SetStackPointerOp(self, op_idx: V_AnyOrNone) -> *const SetStackPointerOp {
        Operation::Cast_SetStackPointerOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_ShiftOp(self, op_idx: V_AnyOrNone) -> *const ShiftOp {
        Operation::Cast_ShiftOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_Simd128BinopOp(self, op_idx: V_AnyOrNone) -> *const Simd128BinopOp {
        Operation::Cast_Simd128BinopOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_Simd128ConstantOp(self, op_idx: V_AnyOrNone) -> *const Simd128ConstantOp {
        Operation::Cast_Simd128ConstantOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_Simd128ExtractLaneOp(self, op_idx: V_AnyOrNone) -> *const Simd128ExtractLaneOp {
        Operation::Cast_Simd128ExtractLaneOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_Simd128LoadTransformOp(self, op_idx: V_AnyOrNone) -> *const Simd128LoadTransformOp {
        Operation::Cast_Simd128LoadTransformOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_Simd128ReplaceLaneOp(self, op_idx: V_AnyOrNone) -> *const Simd128ReplaceLaneOp {
        Operation::Cast_Simd128ReplaceLaneOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_Simd128ShiftOp(self, op_idx: V_AnyOrNone) -> *const Simd128ShiftOp {
        Operation::Cast_Simd128ShiftOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_Simd128SplatOp(self, op_idx: V_AnyOrNone) -> *const Simd128SplatOp {
        Operation::Cast_Simd128SplatOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_Simd128TernaryOp(self, op_idx: V_AnyOrNone) -> *const Simd128TernaryOp {
        Operation::Cast_Simd128TernaryOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_Simd128TestOp(self, op_idx: V_AnyOrNone) -> *const Simd128TestOp {
        Operation::Cast_Simd128TestOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_Simd128UnaryOp(self, op_idx: V_AnyOrNone) -> *const Simd128UnaryOp {
        Operation::Cast_Simd128UnaryOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_Simd256BinopOp(self, op_idx: V_AnyOrNone) -> *const Simd256BinopOp {
        Operation::Cast_Simd256BinopOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_Simd256ConstantOp(self, op_idx: V_AnyOrNone) -> *const Simd256ConstantOp {
        Operation::Cast_Simd256ConstantOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_Simd256Extract128LaneOp(self, op_idx: V_AnyOrNone) -> *const Simd256Extract128LaneOp {
        Operation::Cast_Simd256Extract128LaneOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_Simd256SplatOp(self, op_idx: V_AnyOrNone) -> *const Simd256SplatOp {
        Operation::Cast_Simd256SplatOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_Simd256TernaryOp(self, op_idx: V_AnyOrNone) -> *const Simd256TernaryOp {
        Operation::Cast_Simd256TernaryOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_Simd256UnaryOp(self, op_idx: V_AnyOrNone) -> *const Simd256UnaryOp {
        Operation::Cast_Simd256UnaryOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_StackPointerGreaterThanOp(self, op_idx: V_AnyOrNone) -> *const StackPointerGreaterThanOp {
        Operation::Cast_StackPointerGreaterThanOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_StackSlotOp(self, op_idx: V_AnyOrNone) -> *const StackSlotOp {
        Operation::Cast_StackSlotOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_StaticAssertOp(self, op_idx: V_AnyOrNone) -> *const StaticAssertOp {
        Operation::Cast_StaticAssertOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_SwitchOp(self, op_idx: V_AnyOrNone) -> *const SwitchOp {
        Operation::Cast_SwitchOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_TailCallOp(self, op_idx: V_AnyOrNone) -> *const TailCallOp {
        Operation::Cast_TailCallOp(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_TrapIfOp(self, op_idx: V_AnyOrNone) -> *const TrapIfOp {
        Operation::Cast_TrapIfOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_TryChangeOp(self, op_idx: V_AnyOrNone) -> *const TryChangeOp {
        Operation::Cast_TryChangeOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_WasmTrapOp(self, op_idx: V_AnyOrNone) -> *const WasmTrapOp {
        Operation::Cast_WasmTrapOp(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_WordBinopOp(self, op_idx: V_AnyOrNone) -> *const WordBinopOp {
        Operation::Cast_WordBinopOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Cast_WordUnaryOp(self, op_idx: V_AnyOrNone) -> *const WordUnaryOp {
        Operation::Cast_WordUnaryOp_const(Graph::Get_const(self.graph_, op_idx.base))
    }

    #[inline]
    pub unsafe fn Get(self, op_idx: V_AnyOrNone) -> *const Operation { Graph::Get_const(self.graph_, op_idx.base) }

    #[inline]
    pub unsafe fn MatchZero(self, matched: V_Any) -> bool {
        let op: *const ConstantOp = self.TryCast_ConstantOp(V_AnyOrNone::new_Any(matched));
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
    pub unsafe fn MatchIntegralZero(self, matched: V_Any) -> bool {
        let mut constant: isize = 0;
        self.MatchSignedIntegralConstant(matched, &raw mut constant) && constant == 0
    }

    #[inline]
    pub unsafe fn MatchSmiZero(self, matched: V_Any) -> bool {
        let op: *const ConstantOp = self.TryCast_ConstantOp(V_AnyOrNone::new_Any(matched));
        if op.is_null() {
            return false;
        }
        if (*op).kind != constant_op_kind::kSmi {
            return false;
        }
        ConstantOp::smi(op).value() == 0
    }

    #[inline]
    pub unsafe fn MatchFloat32Constant(self, matched: V_Any, constant: *mut f32) -> bool {
        let op: *const ConstantOp = self.TryCast_ConstantOp(V_AnyOrNone::new_Any(matched));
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
    pub unsafe fn MatchFloat32Constant_Float32_ptr(self, matched: V_Any, constant: *mut Float32) -> bool {
        let op: *const ConstantOp = self.TryCast_ConstantOp(V_AnyOrNone::new_Any(matched));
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
    pub unsafe fn MatchFloat64Constant(self, matched: V_Any, constant: *mut f64) -> bool {
        let op: *const ConstantOp = self.TryCast_ConstantOp(V_AnyOrNone::new_Any(matched));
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
    pub unsafe fn MatchFloat64Constant_Float64_ptr(self, matched: V_Any, constant: *mut Float64) -> bool {
        let op: *const ConstantOp = self.TryCast_ConstantOp(V_AnyOrNone::new_Any(matched));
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
    pub unsafe fn MatchFloat_f64_ptr(self, matched: V_Any, value: *mut f64) -> bool {
        let op: *const ConstantOp = self.TryCast_ConstantOp(V_AnyOrNone::new_Any(matched));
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
    pub unsafe fn MatchFloat(self, matched: V_Any, value: f64) -> bool {
        let mut k = 0.0f64;
        if !self.MatchFloat_f64_ptr(matched, &raw mut k) {
            return false;
        }
        bit_cast_usize_f64(&raw const value) == bit_cast_usize_f64(&raw const k) || (isnan_f64(k) && isnan_f64(value))
    }

    #[inline]
    pub unsafe fn MatchHeapConstant(self, matched: V_Any, tagged: *mut Handle_HeapObject) -> bool {
        let op: *const ConstantOp = self.TryCast_ConstantOp(V_AnyOrNone::new_Any(matched));
        if op.is_null() {
            return false;
        }
        if !turboshaft_op_eq_Kind_Kind_Kind_Kind_ref_any_of_Kind_Kind_40_1b674(
            (*op).kind,
            turboshaft_any_of_Kind_Kind_b47f9::new(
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
        matched: V_Any,
        rep: WordRepresentation,
        unsigned_constant: *mut usize,
        signed_constant: *mut isize,
    ) -> bool {
        let op: *const ConstantOp = self.TryCast_ConstantOp(V_AnyOrNone::new_Any(matched));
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
        matched: V_Any,
        rep: WordRepresentation,
        signed_constant: *mut isize,
    ) -> bool {
        self.MatchIntegralWordConstant_usize_ptr(matched, rep, std::ptr::null_mut::<usize>(), signed_constant)
    }

    #[inline]
    pub unsafe fn MatchIntegralWord32Constant_u32_ptr(self, matched: V_Any, constant: *mut u32) -> bool {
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
    pub unsafe fn MatchIntegralWord64Constant_usize_ptr(self, matched: V_Any, constant: *mut usize) -> bool {
        self.MatchIntegralWordConstant_usize_ptr(
            matched,
            WordRepresentation::Word64(),
            constant,
            std::ptr::null_mut::<isize>(),
        )
    }

    #[inline]
    pub unsafe fn MatchIntegralWord32Constant(self, matched: V_Any, constant: u32) -> bool {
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
    pub unsafe fn MatchIntegralWord64Constant(self, matched: V_Any, constant: *mut isize) -> bool {
        self.MatchIntegralWordConstant(matched, WordRepresentation::Word64(), constant)
    }

    #[inline]
    pub unsafe fn MatchIntegralWord32Constant_i32_ptr(self, matched: V_Any, constant: *mut i32) -> bool {
        let mut value: isize = 0;
        if self.MatchIntegralWordConstant(matched, WordRepresentation::Word32(), &raw mut value) {
            *constant = value as i32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchSignedIntegralConstant(self, matched: V_Any, constant: *mut isize) -> bool {
        let c: *const ConstantOp = self.TryCast_ConstantOp(V_AnyOrNone::new_Any(matched));
        if !c.is_null() {
            if (*c).kind == constant_op_kind::kWord32 || (*c).kind == constant_op_kind::kWord64 {
                *constant = ConstantOp::signed_integral(c);
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn MatchUnsignedIntegralConstant(self, matched: V_Any, constant: *mut usize) -> bool {
        let c: *const ConstantOp = self.TryCast_ConstantOp(V_AnyOrNone::new_Any(matched));
        if !c.is_null() {
            if (*c).kind == constant_op_kind::kWord32 || (*c).kind == constant_op_kind::kWord64 {
                *constant = ConstantOp::integral(c);
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn MatchExternalConstant(self, matched: V_Any, reference: *mut ExternalReference) -> bool {
        let op: *const ConstantOp = self.TryCast_ConstantOp(V_AnyOrNone::new_Any(matched));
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
    pub unsafe fn MatchWasmStubCallConstant(self, matched: V_Any, stub_id: *mut usize) -> bool {
        let op: *const ConstantOp = self.TryCast_ConstantOp(V_AnyOrNone::new_Any(matched));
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
        matched: V_Any,
        mut input: ValueMatch_Float32_1,
        mut kind: detail_OptionMatch_Kind_60f0b,
        mut assumption: OptionMatch_Assumption,
        mut from: OptionMatch_RegisterRepresentation,
        mut to: OptionMatch_RegisterRepresentation,
    ) -> bool {
        let op: *const ChangeOp = (*this).TryCast_ChangeOp(V_AnyOrNone::new_Any(matched));
        if op.is_null() {
            return false;
        }
        if ValueMatch_Float32_1::matches(&raw mut input, ChangeOp::input_Untagged(op).base, this)
            && detail_OptionMatch_Kind_60f0b::matches(&raw mut kind, &raw const (*op).kind)
            && OptionMatch_Assumption::matches(&raw mut assumption, &raw const (*op).assumption)
            && OptionMatch_RegisterRepresentation::matches(&raw mut from, &raw const (*op).from)
            && OptionMatch_RegisterRepresentation::matches(&raw mut to, &raw const (*op).to)
        {
            ValueMatch_Float32_1::bind(&raw mut input, ChangeOp::input_Untagged(op).base, this);
            detail_OptionMatch_Kind_60f0b::bind(&raw mut kind, &raw const (*op).kind);
            OptionMatch_Assumption::bind(&raw mut assumption, &raw const (*op).assumption);
            OptionMatch_RegisterRepresentation::bind(&raw mut from, &raw const (*op).from);
            OptionMatch_RegisterRepresentation::bind(&raw mut to, &raw const (*op).to);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchChange_Word64(
        this: *const Self,
        matched: V_Any,
        mut input: ValueMatch_Word64_1,
        mut kind: detail_OptionMatch_Kind_60f0b,
        mut assumption: OptionMatch_Assumption,
        mut from: OptionMatch_RegisterRepresentation,
        mut to: OptionMatch_RegisterRepresentation,
    ) -> bool {
        let op: *const ChangeOp = (*this).TryCast_ChangeOp(V_AnyOrNone::new_Any(matched));
        if op.is_null() {
            return false;
        }
        if ValueMatch_Word64_1::matches(&raw mut input, ChangeOp::input_Untagged(op).base, this)
            && detail_OptionMatch_Kind_60f0b::matches(&raw mut kind, &raw const (*op).kind)
            && OptionMatch_Assumption::matches(&raw mut assumption, &raw const (*op).assumption)
            && OptionMatch_RegisterRepresentation::matches(&raw mut from, &raw const (*op).from)
            && OptionMatch_RegisterRepresentation::matches(&raw mut to, &raw const (*op).to)
        {
            ValueMatch_Word64_1::bind(&raw mut input, ChangeOp::input_Untagged(op).base, this);
            detail_OptionMatch_Kind_60f0b::bind(&raw mut kind, &raw const (*op).kind);
            OptionMatch_Assumption::bind(&raw mut assumption, &raw const (*op).assumption);
            OptionMatch_RegisterRepresentation::bind(&raw mut from, &raw const (*op).from);
            OptionMatch_RegisterRepresentation::bind(&raw mut to, &raw const (*op).to);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchTruncateWord64ToWord32(this: *const Self, matched: V_Any, input: ValueMatch_Word64_1) -> bool {
        Self::MatchChange_Word64(
            this,
            matched,
            input,
            detail_OptionMatch_Kind_60f0b::new(change_op_kind::kTruncate),
            OptionMatch_Assumption::new(),
            OptionMatch_RegisterRepresentation::new(RegisterRepresentation::Word64()),
            OptionMatch_RegisterRepresentation::new(RegisterRepresentation::Word32()),
        )
    }

    #[inline]
    pub unsafe fn MatchWordBinop_Word(
        this: *const Self,
        matched: V_Any,
        mut left: ValueMatch_Word_0,
        mut right: ValueMatch_Word_0,
        mut kind: detail_OptionMatch_Kind_e2e4c,
        mut rep: OptionMatch_WordRepresentation,
    ) -> bool {
        let op: *const WordBinopOp = (*this).TryCast_WordBinopOp(V_AnyOrNone::new_Any(matched));
        if op.is_null() {
            return false;
        }
        if ValueMatch_Word_0::matches(&raw mut left, WordBinopOp::left_Word(op).base, this)
            && ValueMatch_Word_0::matches(&raw mut right, WordBinopOp::right_Word(op).base, this)
            && detail_OptionMatch_Kind_e2e4c::matches(&raw mut kind, &raw const (*op).kind)
            && OptionMatch_WordRepresentation::matches(&raw mut rep, &raw const (*op).rep)
        {
            ValueMatch_Word_0::bind(&raw mut left, WordBinopOp::left_Word(op).base, this);
            ValueMatch_Word_0::bind(&raw mut right, WordBinopOp::right_Word(op).base, this);
            detail_OptionMatch_Kind_e2e4c::bind(&raw mut kind, &raw const (*op).kind);
            OptionMatch_WordRepresentation::bind(&raw mut rep, &raw const (*op).rep);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchWordBinop_Word32(
        this: *const Self,
        matched: V_Any,
        mut left: ValueMatch_Word32_1,
        mut right: ValueMatch_Word32_1,
        mut kind: detail_OptionMatch_Kind_e2e4c,
        mut rep: OptionMatch_WordRepresentation,
    ) -> bool {
        let op: *const WordBinopOp = (*this).TryCast_WordBinopOp(V_AnyOrNone::new_Any(matched));
        if op.is_null() {
            return false;
        }
        if ValueMatch_Word32_1::matches(&raw mut left, WordBinopOp::left_Word(op).base, this)
            && ValueMatch_Word32_1::matches(&raw mut right, WordBinopOp::right_Word(op).base, this)
            && detail_OptionMatch_Kind_e2e4c::matches(&raw mut kind, &raw const (*op).kind)
            && OptionMatch_WordRepresentation::matches(&raw mut rep, &raw const (*op).rep)
        {
            ValueMatch_Word32_1::bind(&raw mut left, WordBinopOp::left_Word(op).base, this);
            ValueMatch_Word32_1::bind(&raw mut right, WordBinopOp::right_Word(op).base, this);
            detail_OptionMatch_Kind_e2e4c::bind(&raw mut kind, &raw const (*op).kind);
            OptionMatch_WordRepresentation::bind(&raw mut rep, &raw const (*op).rep);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchWordBinop_Word64(
        this: *const Self,
        matched: V_Any,
        mut left: ValueMatch_Word64_1,
        mut right: ValueMatch_Word64_1,
        mut kind: detail_OptionMatch_Kind_e2e4c,
        mut rep: OptionMatch_WordRepresentation,
    ) -> bool {
        let op: *const WordBinopOp = (*this).TryCast_WordBinopOp(V_AnyOrNone::new_Any(matched));
        if op.is_null() {
            return false;
        }
        if ValueMatch_Word64_1::matches(&raw mut left, WordBinopOp::left_Word(op).base, this)
            && ValueMatch_Word64_1::matches(&raw mut right, WordBinopOp::right_Word(op).base, this)
            && detail_OptionMatch_Kind_e2e4c::matches(&raw mut kind, &raw const (*op).kind)
            && OptionMatch_WordRepresentation::matches(&raw mut rep, &raw const (*op).rep)
        {
            ValueMatch_Word64_1::bind(&raw mut left, WordBinopOp::left_Word(op).base, this);
            ValueMatch_Word64_1::bind(&raw mut right, WordBinopOp::right_Word(op).base, this);
            detail_OptionMatch_Kind_e2e4c::bind(&raw mut kind, &raw const (*op).kind);
            OptionMatch_WordRepresentation::bind(&raw mut rep, &raw const (*op).rep);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchWordAdd_Word(
        this: *const Self,
        matched: V_Any,
        left: *mut V_Word,
        right: *mut V_Word,
        rep: WordRepresentation,
    ) -> bool {
        Self::MatchWordBinop_Word(
            this,
            matched,
            ValueMatch_Word_0::new(left),
            ValueMatch_Word_0::new(right),
            detail_OptionMatch_Kind_e2e4c::new_Kind_ref(word_binop_op_kind::kAdd),
            OptionMatch_WordRepresentation::new_WordRepresentation_ref(rep),
        )
    }

    #[inline]
    pub unsafe fn MatchWordAdd_Word64(
        this: *const Self,
        matched: V_Any,
        left: *mut V_Word64,
        right: *mut V_Word64,
        rep: WordRepresentation,
    ) -> bool {
        Self::MatchWordBinop_Word64(
            this,
            matched,
            ValueMatch_Word64_1::new(left),
            ValueMatch_Word64_1::new(right),
            detail_OptionMatch_Kind_e2e4c::new_Kind_ref(word_binop_op_kind::kAdd),
            OptionMatch_WordRepresentation::new_WordRepresentation_ref(rep),
        )
    }

    #[inline]
    pub unsafe fn MatchWordSub_Word(
        this: *const Self,
        matched: V_Any,
        left: *mut V_Word,
        right: *mut V_Word,
        rep: WordRepresentation,
    ) -> bool {
        Self::MatchWordBinop_Word(
            this,
            matched,
            ValueMatch_Word_0::new(left),
            ValueMatch_Word_0::new(right),
            detail_OptionMatch_Kind_e2e4c::new_Kind_ref(word_binop_op_kind::kSub),
            OptionMatch_WordRepresentation::new_WordRepresentation_ref(rep),
        )
    }

    #[inline]
    pub unsafe fn MatchWordSub_Word32(
        this: *const Self,
        matched: V_Any,
        left: *mut V_Word32,
        right: *mut V_Word32,
        rep: WordRepresentation,
    ) -> bool {
        Self::MatchWordBinop_Word32(
            this,
            matched,
            ValueMatch_Word32_1::new_V_Word32_ptr(left),
            ValueMatch_Word32_1::new_V_Word32_ptr(right),
            detail_OptionMatch_Kind_e2e4c::new_Kind_ref(word_binop_op_kind::kSub),
            OptionMatch_WordRepresentation::new_WordRepresentation_ref(rep),
        )
    }

    #[inline]
    pub unsafe fn MatchWordMul_Word(
        this: *const Self,
        matched: V_Any,
        left: *mut V_Word,
        right: *mut V_Word,
        rep: WordRepresentation,
    ) -> bool {
        Self::MatchWordBinop_Word(
            this,
            matched,
            ValueMatch_Word_0::new(left),
            ValueMatch_Word_0::new(right),
            detail_OptionMatch_Kind_e2e4c::new_Kind_ref(word_binop_op_kind::kMul),
            OptionMatch_WordRepresentation::new_WordRepresentation_ref(rep),
        )
    }

    #[inline]
    pub unsafe fn MatchBitwiseAnd_Word(
        this: *const Self,
        matched: V_Any,
        left: *mut V_Word,
        right: *mut V_Word,
        rep: WordRepresentation,
    ) -> bool {
        Self::MatchWordBinop_Word(
            this,
            matched,
            ValueMatch_Word_0::new(left),
            ValueMatch_Word_0::new(right),
            detail_OptionMatch_Kind_e2e4c::new_Kind_ref(word_binop_op_kind::kBitwiseAnd),
            OptionMatch_WordRepresentation::new_WordRepresentation_ref(rep),
        )
    }

    #[inline]
    pub unsafe fn MatchBitwiseAnd_Word32(
        this: *const Self,
        matched: V_Any,
        left: *mut V_Word32,
        right: *mut V_Word32,
        rep: WordRepresentation,
    ) -> bool {
        Self::MatchWordBinop_Word32(
            this,
            matched,
            ValueMatch_Word32_1::new_V_Word32_ptr(left),
            ValueMatch_Word32_1::new_V_Word32_ptr(right),
            detail_OptionMatch_Kind_e2e4c::new_Kind_ref(word_binop_op_kind::kBitwiseAnd),
            OptionMatch_WordRepresentation::new_WordRepresentation_ref(rep),
        )
    }

    #[inline]
    pub unsafe fn MatchBitwiseAnd_Word64(
        this: *const Self,
        matched: V_Any,
        left: *mut V_Word64,
        right: *mut V_Word64,
        rep: WordRepresentation,
    ) -> bool {
        Self::MatchWordBinop_Word64(
            this,
            matched,
            ValueMatch_Word64_1::new(left),
            ValueMatch_Word64_1::new(right),
            detail_OptionMatch_Kind_e2e4c::new_Kind_ref(word_binop_op_kind::kBitwiseAnd),
            OptionMatch_WordRepresentation::new_WordRepresentation_ref(rep),
        )
    }

    #[inline]
    pub unsafe fn MatchBitwiseXor_Word(
        this: *const Self,
        matched: V_Any,
        left: *mut V_Word,
        right: *mut V_Word,
        rep: WordRepresentation,
    ) -> bool {
        Self::MatchWordBinop_Word(
            this,
            matched,
            ValueMatch_Word_0::new(left),
            ValueMatch_Word_0::new(right),
            detail_OptionMatch_Kind_e2e4c::new_Kind_ref(word_binop_op_kind::kBitwiseXor),
            OptionMatch_WordRepresentation::new_WordRepresentation_ref(rep),
        )
    }

    #[inline]
    pub unsafe fn MatchBitwiseAndWithConstant_Word32(
        this: *const Self,
        matched: V_Any,
        value: *mut V_Word32,
        constant: *mut usize,
        rep: WordRepresentation,
    ) -> bool {
        let mut left = V_Word32::new();
        let mut right = V_Word32::new();
        if !Self::MatchBitwiseAnd_Word32(this, matched, &raw mut left, &raw mut right, rep) {
            return false;
        }
        if (*this).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word32(right),
            rep,
            constant,
            std::ptr::null_mut::<isize>(),
        ) {
            *value = left;
            return true;
        } else if (*this).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word32(left),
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
        matched: V_Any,
        value: *mut V_Word64,
        constant: *mut usize,
        rep: WordRepresentation,
    ) -> bool {
        let mut left = V_Word64::new();
        let mut right = V_Word64::new();
        if !Self::MatchBitwiseAnd_Word64(this, matched, &raw mut left, &raw mut right, rep) {
            return false;
        }
        if (*this).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word64(right),
            rep,
            constant,
            std::ptr::null_mut::<isize>(),
        ) {
            *value = left;
            return true;
        } else if (*this).MatchIntegralWordConstant_usize_ptr(
            V_Any::new_Word64(left),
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
    pub unsafe fn MatchEqual_Word32(self, matched: V_Any, left: *mut V_Word32, right: *mut V_Word32) -> bool {
        let op: *const ComparisonOp = self.TryCast_ComparisonOp(V_AnyOrNone::new_Any(matched));
        if op.is_null()
            || (*op).kind != comparison_op_kind::kEqual
            || op_ne_MaybeRegisterRepresentation((*op).rep.base, V_Word32::rep.base.base)
        {
            return false;
        }
        *left = V_Word32::Cast_Any(ComparisonOp::left_Any(op));
        *right = V_Word32::Cast_Any(ComparisonOp::right_Any(op));
        true
    }

    #[inline]
    pub unsafe fn MatchFloatUnary(
        self,
        matched: V_Any,
        input: *mut V_Float,
        kind: FloatUnaryOp_Kind,
        rep: FloatRepresentation,
    ) -> bool {
        let op: *const FloatUnaryOp = self.TryCast_FloatUnaryOp(V_AnyOrNone::new_Any(matched));
        if op.is_null() || (*op).kind != kind || op_ne_MaybeRegisterRepresentation((*op).rep.base.base, rep.base.base) {
            return false;
        }
        *input = FloatUnaryOp::input(op);
        true
    }

    #[inline]
    pub unsafe fn MatchFloatRoundDown(self, matched: V_Any, input: *mut V_Float, rep: FloatRepresentation) -> bool {
        self.MatchFloatUnary(matched, input, float_unary_op_kind::kRoundDown, rep)
    }

    #[inline]
    pub unsafe fn MatchFloatBinary(
        self,
        matched: V_Any,
        left: *mut V_Float,
        right: *mut V_Float,
        kind: FloatBinopOp_Kind,
        rep: FloatRepresentation,
    ) -> bool {
        let op: *const FloatBinopOp = self.TryCast_FloatBinopOp(V_AnyOrNone::new_Any(matched));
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
        matched: V_Any,
        left: *mut V_Float,
        right: *mut V_Float,
        rep: FloatRepresentation,
    ) -> bool {
        self.MatchFloatBinary(matched, left, right, float_binop_op_kind::kSub, rep)
    }

    #[inline]
    pub unsafe fn MatchConstantShift_Word_Kind_ptr(
        self,
        matched: V_Any,
        input: *mut V_Word,
        kind: *mut ShiftOp_Kind,
        rep: *mut WordRepresentation,
        amount: *mut i32,
    ) -> bool {
        let op: *const ShiftOp = self.TryCast_ShiftOp(V_AnyOrNone::new_Any(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && self.MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word32(ShiftOp::right(op)), &raw mut rhs_constant)
            && (rhs_constant as usize) < (*op).rep.base.base.bit_width() as usize
        {
            *input = ShiftOp::left_Word(op);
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
        matched: V_Any,
        input: *mut V_Word,
        kind: ShiftOp_Kind,
        rep: WordRepresentation,
        amount: *mut i32,
    ) -> bool {
        let op: *const ShiftOp = self.TryCast_ShiftOp(V_AnyOrNone::new_Any(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && (*op).kind == kind
            && (op_eq_MaybeRegisterRepresentation((*op).rep.base.base, rep.base.base)
                || (ShiftOp::AllowsWord64ToWord32Truncation(kind)
                    && op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base)
                    && op_eq_MaybeRegisterRepresentation((*op).rep.base.base, WordRepresentation::Word64().base.base)))
            && self.MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word32(ShiftOp::right(op)), &raw mut rhs_constant)
            && (rhs_constant as usize) < rep.base.base.bit_width() as usize
        {
            *input = ShiftOp::left_Word(op);
            *amount = rhs_constant as i32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchConstantRightShift_Word(
        self,
        matched: V_Any,
        input: *mut V_Word,
        rep: WordRepresentation,
        amount: *mut i32,
    ) -> bool {
        let op: *const ShiftOp = self.TryCast_ShiftOp(V_AnyOrNone::new_Any(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && ShiftOp::IsRightShift((*op).kind)
            && op_eq_MaybeRegisterRepresentation((*op).rep.base.base, rep.base.base)
            && self.MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word32(ShiftOp::right(op)), &raw mut rhs_constant)
            && rhs_constant < rep.base.base.bit_width() as u32
        {
            *input = ShiftOp::left_Word(op);
            *amount = rhs_constant as i32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchConstantRightShift_Word32(
        self,
        matched: V_Any,
        input: *mut V_Word32,
        rep: WordRepresentation,
        amount: *mut i32,
    ) -> bool {
        let op: *const ShiftOp = self.TryCast_ShiftOp(V_AnyOrNone::new_Any(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && ShiftOp::IsRightShift((*op).kind)
            && op_eq_MaybeRegisterRepresentation((*op).rep.base.base, rep.base.base)
            && self.MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word32(ShiftOp::right(op)), &raw mut rhs_constant)
            && rhs_constant < rep.base.base.bit_width() as u32
        {
            *input = ShiftOp::left_Word32(op);
            *amount = rhs_constant as i32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchConstantRightShift_Word64(
        self,
        matched: V_Any,
        input: *mut V_Word64,
        rep: WordRepresentation,
        amount: *mut i32,
    ) -> bool {
        let op: *const ShiftOp = self.TryCast_ShiftOp(V_AnyOrNone::new_Any(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && ShiftOp::IsRightShift((*op).kind)
            && op_eq_MaybeRegisterRepresentation((*op).rep.base.base, rep.base.base)
            && self.MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word32(ShiftOp::right(op)), &raw mut rhs_constant)
            && rhs_constant < rep.base.base.bit_width() as u32
        {
            *input = ShiftOp::left_Word64(op);
            *amount = rhs_constant as i32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchConstantLeftShift_Word(
        self,
        matched: V_Any,
        input: *mut V_Word,
        rep: WordRepresentation,
        amount: *mut i32,
    ) -> bool {
        let op: *const ShiftOp = self.TryCast_ShiftOp(V_AnyOrNone::new_Any(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && (*op).kind == shift_op_kind::kShiftLeft
            && op_eq_MaybeRegisterRepresentation((*op).rep.base.base, rep.base.base)
            && self.MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word32(ShiftOp::right(op)), &raw mut rhs_constant)
            && rhs_constant < rep.base.base.bit_width() as u32
        {
            *input = ShiftOp::left_Word(op);
            *amount = rhs_constant as i32;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchConstantShiftRightArithmeticShiftOutZeros_Word(
        self,
        matched: V_Any,
        input: *mut V_Word,
        rep: WordRepresentation,
        amount: *mut u16,
    ) -> bool {
        let op: *const ShiftOp = self.TryCast_ShiftOp(V_AnyOrNone::new_Any(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && (*op).kind == shift_op_kind::kShiftRightArithmeticShiftOutZeros
            && op_eq_MaybeRegisterRepresentation((*op).rep.base.base, rep.base.base)
            && self.MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word32(ShiftOp::right(op)), &raw mut rhs_constant)
            && (rhs_constant as usize) < rep.base.base.bit_width() as usize
        {
            *input = ShiftOp::left_Word(op);
            *amount = rhs_constant as u16;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchConstantShiftRightArithmeticShiftOutZeros_Word32(
        self,
        matched: V_Any,
        input: *mut V_Word32,
        rep: WordRepresentation,
        amount: *mut u16,
    ) -> bool {
        let op: *const ShiftOp = self.TryCast_ShiftOp(V_AnyOrNone::new_Any(matched));
        let mut rhs_constant: u32 = 0;
        if !op.is_null()
            && (*op).kind == shift_op_kind::kShiftRightArithmeticShiftOutZeros
            && op_eq_MaybeRegisterRepresentation((*op).rep.base.base, rep.base.base)
            && self.MatchIntegralWord32Constant_u32_ptr(V_Any::new_Word32(ShiftOp::right(op)), &raw mut rhs_constant)
            && (rhs_constant as usize) < rep.base.base.bit_width() as usize
        {
            *input = ShiftOp::left_Word32(op);
            *amount = rhs_constant as u16;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn MatchPhi(self, matched: V_Any, mut input_count: optional_i32) -> bool {
        let phi: *const PhiOp = self.TryCast_PhiOp(V_AnyOrNone::new_Any(matched));
        if !phi.is_null() {
            return !input_count.base.base.base.base.base.__Cr_has_value_const_aec2f()
                || (*phi).base.base.input_count as i32 == *optional_i32::__Cr_op_deref_ddeea(&raw mut input_count);
        }
        false
    }

    #[inline]
    pub unsafe fn MatchPowerOfTwoWordConstant(
        self,
        matched: V_Any,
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
    pub unsafe fn MatchPowerOfTwoWord32Constant(self, matched: V_Any, divisor: *mut i32) -> bool {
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
    pub unsafe fn matches(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) -> bool {
        match (*this).v_.index() {
            0 => return true,
            1 => return (*get_1_Wildcard_c3ab(&raw mut (*this).v_)).op_eq(matched),
            2 => return true,
            3 => {
                let c: *const ConstantOp = (*matcher).TryCast_ConstantOp(V_AnyOrNone::new_OpIndex(matched));
                if c.is_null() {
                    return false;
                }
                if op_ne_MaybeRegisterRepresentation((*c).rep.base, v_traits_Float32::rep.base.base) {
                    return false;
                }
                // TODO: Need to fix this for handles and such...
                return (*c).storage.integral
                    == ConstantOp_Storage::new(rt::f32_to_usize(*get_3_Wildcard_483b(&raw mut (*this).v_))).integral;
            }
            _ => {}
        }
        // unreachable
        false
    }
}

impl ValueMatch_Word32_1 {
    #[inline]
    pub unsafe fn matches(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) -> bool {
        match (*this).v_.index() {
            0 => return true,
            1 => return (*get_1_Wildcard_ab03(&raw mut (*this).v_)).op_eq(matched),
            2 => return true,
            3 => {
                let c: *const ConstantOp = (*matcher).TryCast_ConstantOp(V_AnyOrNone::new_OpIndex(matched));
                if c.is_null() {
                    return false;
                }
                if op_ne_MaybeRegisterRepresentation((*c).rep.base, v_traits_Word32::rep.base.base) {
                    return false;
                }
                // TODO: Need to fix this for handles and such...
                return (*c).storage.integral
                    == ConstantOp_Storage::new(*get_3_Wildcard_2683(&raw mut (*this).v_) as usize).integral;
            }
            _ => {}
        }
        // unreachable
        false
    }
}

impl ValueMatch_Word64_1 {
    #[inline]
    pub unsafe fn matches(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) -> bool {
        match (*this).v_.index() {
            0 => return true,
            1 => return (*get_1_Wildcard_6617(&raw mut (*this).v_)).op_eq(matched),
            2 => return true,
            3 => {
                let c: *const ConstantOp = (*matcher).TryCast_ConstantOp(V_AnyOrNone::new_OpIndex(matched));
                if c.is_null() {
                    return false;
                }
                if op_ne_MaybeRegisterRepresentation((*c).rep.base, v_traits_Word64::rep.base.base) {
                    return false;
                }
                // TODO: Need to fix this for handles and such...
                return (*c).storage.integral
                    == ConstantOp_Storage::new(*get_3_Wildcard_a7f3(&raw mut (*this).v_)).integral;
            }
            _ => {}
        }
        // unreachable
        false
    }
}

impl ValueMatch_Float32_1 {
    #[inline]
    pub unsafe fn bind(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) {
        if (*this).v_.index() == 2 {
            **get_2_Wildcard_d127(&raw mut (*this).v_) = matched;
        }
    }
}

impl ValueMatch_Word32_1 {
    #[inline]
    pub unsafe fn bind(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) {
        if (*this).v_.index() == 2 {
            **get_2_Wildcard_8232(&raw mut (*this).v_) = matched;
        }
    }
}

impl ValueMatch_Word64_1 {
    #[inline]
    pub unsafe fn bind(this: *mut Self, matched: OpIndex, matcher: *const OperationMatcher) {
        if (*this).v_.index() == 2 {
            **get_2_Wildcard_4083(&raw mut (*this).v_) = matched;
        }
    }
}
