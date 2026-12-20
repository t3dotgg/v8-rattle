// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-simd-utils.cc, test/unittests/wasm/wasm-simd-utils.h

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::lib::math;
use crate::lib::array::array;
use crate::lib::functional::{__policy_storage, function, function_3};
use crate::lib::initializer_list::initializer_list;
use crate::lib::math::{abs, abs_f64, fabs, isnan_f64};
use crate::lib::memory::UniquePtrWasmRevecVerifier;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::{
    CmpEqImpl, check, check_eq, check_eq_2, check_eq_3, check_eq_4, cmp_eq_impl, cmp_eq_impl_2, cmp_eq_impl_i8,
    v8_fatal,
};
use crate::src::base::macros::bit_cast;
use crate::src::base::numerics::safe_conversions::{
    Do, SATURATE_FAST_OP_IS_SUPPORTED_2, SaturateFastOp, SaturatedCastImpl, saturated_cast,
};
use crate::src::base::numerics::safe_conversions_impl::Check;
use crate::src::builtins::builtins_array_gen::Call;
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::SIMD128_SIZE;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::turboshaft::graph::{Graph, OperationIterator};
use crate::src::compiler::turboshaft::operations::{
    Opcode, Operation, OperationT, Simd256BinopOp, Simd256BinopOpKind, Simd256SplatOp, Simd256SplatOpKind,
    Simd256TernaryOp, Simd256TernaryOpKind, Simd256UnaryOp, Simd256UnaryOpKind,
};
use crate::src::compiler::turboshaft::wasm_revec_phase::WasmRevecVerifier;
use crate::src::copies::base::logging::{cmp_eq_impl_isize_isize, cmp_le_impl_f32, cmp_le_impl_f64};
use crate::src::copies::lib::math::{signbit, signbit_f64};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::value_type::{WASM_I32, WASM_S128};
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::{
    EXPR_F16X8_SPLAT, EXPR_F32X4_SPLAT, EXPR_F64X2_REPLACE_LANE, EXPR_F64X2_SPLAT, EXPR_GLOBAL_SET,
    EXPR_I16X8_EXTRACT_LANE_S, EXPR_I16X8_SPLAT, EXPR_I32X4_SPLAT, EXPR_I32_CONST, EXPR_I64X2_SPLAT,
    EXPR_I8X16_EXTRACT_LANE_S, EXPR_I8X16_SPLAT, EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_S128_LOAD_MEM,
    EXPR_S128_STORE_MEM, SIMD_PREFIX, WasmOpcode, WasmOpcodes,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::src::base::logging::{cmp_eq_impl_f32, cmp_eq_impl_f64};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::value_helper::{GetVector, ValueHelper};
use crate::test_::common::wasm::wasm_macro_gen::{
    extract_prefixed_opcode_bytes, lane, lane_2, lane_3, load_store_opcode_of,
};
use crate::test_::common::wasm::wasm_run_utils::{
    AddMemoryElems, CommonWasmRunner, CommonWasmRunnerF32I32_2, CommonWasmRunnerF64I32_2, CommonWasmRunnerI16I16,
    CommonWasmRunnerI32I32, CommonWasmRunnerI32I32I32_2, CommonWasmRunnerI8I8, CommonWasmRunnerIsizeI32,
    CommonWasmRunnerU16U16, CommonWasmRunnerU8U8, TestExecutionTier, TestingModuleBuilder, WasmRunnerBase, is_same_nan,
    is_same_nan_f32, is_same_nan_f64, test_execution_tier,
};
use crate::test_::shared::copies::src::base::logging::cmp_ge_impl;
use crate::test_::unittests::copies::lib::memory::make_unique_wasm_revec_verifier;
use crate::test_::unittests::copies::src::base::logging::{
    cmp_eq_impl_i16, cmp_eq_impl_i32_i16, cmp_eq_impl_i8_i8, cmp_eq_impl_isize_f64, cmp_ge_impl_f32,
};
use crate::test_::unittests::wasm::wasm_runner::{
    WasmExecutionTestBase, WasmRunner, WasmRunnerF32I32_2, WasmRunnerF64I32_2, WasmRunnerI16I16, WasmRunnerI32I32,
    WasmRunnerI32I32I32_2, WasmRunnerI8I8, WasmRunnerIsizeI32, WasmRunnerU16U16, WasmRunnerU8U8,
};
use crate::third_party::fp16::src::include::fp16::fp16::{fp16_ieee_from_fp32_value, fp16_ieee_to_fp32_value};

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExpectedResult {
    Fail,
    Pass,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TSSimd256VerifyScope {
    pub check_pass: bool,
    pub expected: ExpectedResult,
    pub isolate: *mut Isolate,
    pub verifier: UniquePtrWasmRevecVerifier,
}

impl TSSimd256VerifyScope {
    #[inline]
    pub unsafe fn verify_have_any_simd256_op(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            match (*op).opcode {
                Opcode::Simd256Constant => return true,
                Opcode::Simd256Extract128Lane => return true,
                Opcode::Simd256LoadTransform => return true,
                Opcode::Simd256Unary => return true,
                Opcode::Simd256Binop => return true,
                Opcode::Simd256Shift => return true,
                Opcode::Simd256Ternary => return true,
                Opcode::Simd256Splat => return true,
                Opcode::SimdPack128To256 => return true,
                Opcode::Simd256Shufd => return true,
                Opcode::Simd256Shufps => return true,
                Opcode::Simd256Unpack => return true,
                _ => {}
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_opcode_simd256_binop(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            if matches!((*op).opcode, Opcode::Simd256Binop) {
                return true;
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_opcode_simd256_constant(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            if matches!((*op).opcode, Opcode::Simd256Constant) {
                return true;
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_opcode_simd256_extract128_lane(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            if matches!((*op).opcode, Opcode::Simd256Extract128Lane) {
                return true;
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_opcode_simd256_shift(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            if matches!((*op).opcode, Opcode::Simd256Shift) {
                return true;
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_opcode_simd256_shufd(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            if matches!((*op).opcode, Opcode::Simd256Shufd) {
                return true;
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_opcode_simd256_shufps(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            if matches!((*op).opcode, Opcode::Simd256Shufps) {
                return true;
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_opcode_simd256_unary(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            if matches!((*op).opcode, Opcode::Simd256Unary) {
                return true;
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_opcode_simd256_unpack(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            if matches!((*op).opcode, Opcode::Simd256Unpack) {
                return true;
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_opcode_simd_pack128_to256(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            if matches!((*op).opcode, Opcode::SimdPack128To256) {
                return true;
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_op_with_kind_f32x8_add(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            let t_op = Operation::try_cast::<Simd256BinopOp, { OperationT::<Simd256BinopOp>::OPCODE as u8 }>(op);
            if !t_op.is_null() {
                if matches!((*t_op).kind, Simd256BinopOpKind::F32x8Add) {
                    return true;
                }
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_op_with_kind_i32x8_add(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            let t_op = Operation::try_cast::<Simd256BinopOp, { OperationT::<Simd256BinopOp>::OPCODE as u8 }>(op);
            if !t_op.is_null() {
                if matches!((*t_op).kind, Simd256BinopOpKind::I32x8Add) {
                    return true;
                }
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_op_with_kind_f16x16(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            let t_op = Operation::try_cast::<Simd256SplatOp, { OperationT::<Simd256SplatOp>::OPCODE as u8 }>(op);
            if !t_op.is_null() {
                if matches!((*t_op).kind, Simd256SplatOpKind::F16x16) {
                    return true;
                }
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_op_with_kind_f32x8(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            let t_op = Operation::try_cast::<Simd256SplatOp, { OperationT::<Simd256SplatOp>::OPCODE as u8 }>(op);
            if !t_op.is_null() {
                if matches!((*t_op).kind, Simd256SplatOpKind::F32x8) {
                    return true;
                }
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_op_with_kind_f64x4(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            let t_op = Operation::try_cast::<Simd256SplatOp, { OperationT::<Simd256SplatOp>::OPCODE as u8 }>(op);
            if !t_op.is_null() {
                if matches!((*t_op).kind, Simd256SplatOpKind::F64x4) {
                    return true;
                }
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_op_with_kind_i16x16(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            let t_op = Operation::try_cast::<Simd256SplatOp, { OperationT::<Simd256SplatOp>::OPCODE as u8 }>(op);
            if !t_op.is_null() {
                if matches!((*t_op).kind, Simd256SplatOpKind::I16x16) {
                    return true;
                }
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_op_with_kind_i32x8(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            let t_op = Operation::try_cast::<Simd256SplatOp, { OperationT::<Simd256SplatOp>::OPCODE as u8 }>(op);
            if !t_op.is_null() {
                if matches!((*t_op).kind, Simd256SplatOpKind::I32x8) {
                    return true;
                }
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_op_with_kind_i64x4(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            let t_op = Operation::try_cast::<Simd256SplatOp, { OperationT::<Simd256SplatOp>::OPCODE as u8 }>(op);
            if !t_op.is_null() {
                if matches!((*t_op).kind, Simd256SplatOpKind::I64x4) {
                    return true;
                }
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_op_with_kind_i8x32(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            let t_op = Operation::try_cast::<Simd256SplatOp, { OperationT::<Simd256SplatOp>::OPCODE as u8 }>(op);
            if !t_op.is_null() {
                if matches!((*t_op).kind, Simd256SplatOpKind::I8x32) {
                    return true;
                }
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_op_with_kind_s256_select(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            let t_op = Operation::try_cast::<Simd256TernaryOp, { OperationT::<Simd256TernaryOp>::OPCODE as u8 }>(op);
            if !t_op.is_null() {
                if matches!((*t_op).kind, Simd256TernaryOpKind::S256Select) {
                    return true;
                }
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_op_with_kind_f32x8_s_convert_i32x8(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            let t_op = Operation::try_cast::<Simd256UnaryOp, { OperationT::<Simd256UnaryOp>::OPCODE as u8 }>(op);
            if !t_op.is_null() {
                if matches!((*t_op).kind, Simd256UnaryOpKind::F32x8SConvertI32x8) {
                    return true;
                }
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn verify_have_op_with_kind_f32x8_u_convert_i32x8(graph: *const Graph) -> bool {
        let range = Graph::all_operations_const(graph);
        let mut begin = iterator_range::<OperationIterator<*const Graph>>::begin_2(&raw const range);
        let end = iterator_range::<OperationIterator<*const Graph>>::end_2(&raw const range);
        while begin.ne(end) {
            let op = OperationIterator::<*const Graph>::deref(&raw mut begin);
            let t_op = Operation::try_cast::<Simd256UnaryOp, { OperationT::<Simd256UnaryOp>::OPCODE as u8 }>(op);
            if !t_op.is_null() {
                if matches!((*t_op).kind, Simd256UnaryOpKind::F32x8UConvertI32x8) {
                    return true;
                }
            }
            OperationIterator::<*const Graph>::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        raw_handler: *mut function_3<*const Graph>,
        expected: ExpectedResult,
    ) {
        (*this).check_pass = false;
        (*this).expected = expected;
        (*this).isolate = std::ptr::null_mut::<Isolate>();
        (*this).verifier = UniquePtrWasmRevecVerifier::new();
        rt::object!(
            function<*const __policy_storage, *const Graph>,
            handler = function::<*const __policy_storage, *const Graph>::construct_2::<
                *mut TSSimd256VerifyScopeClosure,
                TSSimd256VerifyScopeClosure,
            >(
                &mut rt::scoped(TSSimd256VerifyScopeClosure {
                    raw_handler: <function_3<*const Graph>>::new_copy(raw_handler),
                    this_: this
                })
                .0
            )
        );
        UniquePtrWasmRevecVerifier::assign_move_unique_ptr_move(
            &raw mut (*this).verifier,
            &mut rt::scoped(make_unique_wasm_revec_verifier(handler)).0,
        );
        (*this).isolate = WasmExecutionTestBase::init_isolate_once();
        Isolate::set_wasm_revec_verifier_for_test((*this).isolate, (*this).verifier.get());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TSSimd256VerifyScopeClosure {
    pub raw_handler: function_3<*const Graph>,
    pub this_: *mut TSSimd256VerifyScope,
}

impl TSSimd256VerifyScopeClosure {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        Self { raw_handler: <function_3<*const Graph>>::new_copy(&raw const (*p1).raw_handler), this_: (*p1).this_ }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { raw_handler: <function_3<*const Graph>>::new_move(&raw mut (*p1).raw_handler), this_: (*p1).this_ }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, graph: *const Graph) {
        (*(*this).this_).check_pass = <function_3<*const Graph>>::call(&raw const (*this).raw_handler, graph);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <function_3<*const Graph>>::destroy(&raw mut (*this).raw_handler); }
}

impl rt::Destroy for TSSimd256VerifyScopeClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut TSSimd256VerifyScopeClosure) { TSSimd256VerifyScopeClosure::destroy(this) }
}

impl TSSimd256VerifyScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Isolate::set_wasm_revec_verifier_for_test((*this).isolate, std::ptr::null_mut::<WasmRevecVerifier>());
        check_eq_4!(
            matches!((*this).expected, ExpectedResult::Pass),
            (*this).check_pass,
            c"expected_ == ExpectedResult::kPass == check_pass_"
        );
        UniquePtrWasmRevecVerifier::destroy_2::<()>(&raw mut (*this).verifier);
    }
}

impl rt::Destroy for TSSimd256VerifyScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TSSimd256VerifyScope) { TSSimd256VerifyScope::destroy(this) }
}

impl New<*const TSSimd256VerifyScopeClosure, false, (), (), (), false> for TSSimd256VerifyScopeClosure {
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { TSSimd256VerifyScopeClosure::new_copy(p1) }
}

impl Call<*const Graph, ()> for TSSimd256VerifyScopeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, graph: *const Graph) { TSSimd256VerifyScopeClosure::call(this, graph) }
}

impl Destroy<(), (), (), 0, 0, 0> for TSSimd256VerifyScopeClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TSSimd256VerifyScopeClosure::destroy(this) }
}

/// Generic expected value functions.
pub unsafe fn negate_f64(a: f64) -> f64 { -a }

pub unsafe fn negate_f32(a: f32) -> f32 { -a }

pub unsafe fn minimum_f64(a: f64, b: f64) -> f64 { rt::min(a, b) }

pub unsafe fn minimum_f32(a: f32, b: f32) -> f32 { rt::min(a, b) }

pub unsafe fn minimum_i32(a: i32, b: i32) -> i32 { a.min(b) }

pub unsafe fn minimum_i16(a: i16, b: i16) -> i16 { a.min(b) }

pub unsafe fn minimum_i8(a: i8, b: i8) -> i8 { a.min(b) }

pub unsafe fn maximum_f64(a: f64, b: f64) -> f64 { rt::max(a, b) }

pub unsafe fn maximum_f32(a: f32, b: f32) -> f32 { rt::max(a, b) }

pub unsafe fn maximum_i32(a: i32, b: i32) -> i32 { a.max(b) }

pub unsafe fn maximum_i16(a: i16, b: i16) -> i16 { a.max(b) }

pub unsafe fn maximum_i8(a: i8, b: i8) -> i8 { a.max(b) }

/// Test some values not included in the float inputs from value_helper. These
/// tests are useful for opcodes that are synthesized during code gen, like Min
/// and Max on ia32 and x64.
pub static NAN_TEST_ARRAY: rt::Const<[u32; 11]> = rt::Const::new([
    0x7FC00000, 0xFFC00000, 0x7FFFFFFF, 0xFFFFFFFF, 0x7F876543, 0xFF876543, 0x7FA00000, 0x7F800000, 0xFF800000,
    0x3F800000, 0xBF800000,
]);

/// Test some values not included in the double inputs from value_helper. These
/// tests are useful for opcodes that are synthesized during code gen, like Min
/// and Max on ia32 and x64.
pub static DOUBLE_NAN_TEST_ARRAY: rt::Const<[usize; 12]> = rt::Const::new([
    0x7FF8000000000001,
    0xFFF8000000000001,
    0x7FF8000000000011,
    0xFFF8000000000011,
    0x7FF0000000000001,
    0xFFF0000000000001,
    0x7FF0000000000011,
    0xFFF0000000000011,
    0x7FF0000000000000,
    0xFFF0000000000000,
    0x3FF0000000000000,
    0xBFF0000000000000,
]);

/// Returns true if the platform can represent the result.
pub unsafe fn platform_can_represent<T: Copy>(x: T) -> bool { true }

pub unsafe fn run_i8x16_un_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i8) -> i8>,
) {
    rt::object!(r = WasmRunner::<i32, i32>::construct(execution_tier));
    // Global to hold output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test value, perform unop, and write the result.
    let value: u8 = 0;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 16] as *const u8,
            __size: 16,
        },
    );
    let range = ValueHelper::int8_vector();
    for x in rt::values(range.begin(), range.end()) {
        CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, x as i32);
        let expected: i8 = rt::known(expected_op)(x);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g,
        ));
        for i in 0..16i32 {
            let _cmp = cmp_eq_impl_i8_i8(expected, lane!(&mut Simd128::to_i8x16(&raw const actual), i as usize));
            rt::check!(_cmp, v8_fatal, c"expected == actual.to_i8x16()[i]");
        }
    }
}

pub unsafe fn run_i8x16_bin_op_test_i8(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i8, i8) -> i8>,
) {
    rt::object!(r = WasmRunnerI8I8::construct(execution_tier));
    // Global to hold output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test values, perform binop, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp2,
                EXPR_LOCAL_GET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 25] as *const u8,
            __size: 25,
        },
    );
    let range = ValueHelper::get_vector();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::get_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            CommonWasmRunnerI8I8::call(r as *mut CommonWasmRunnerI8I8, x, y);
            let expected: i8 = rt::known(expected_op)(x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..16i32 {
                let _cmp = cmp_eq_impl_i8_i8(expected, lane!(&mut Simd128::to_i8x16(&raw const actual), i as usize));
                rt::check!(_cmp, v8_fatal, c"expected == static_cast<T>(actual.to_i8x16()[i])");
            }
        }
    }
}

pub unsafe fn run_i8x16_bin_op_test_u8(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(u8, u8) -> u8>,
) {
    rt::object!(r = WasmRunnerU8U8::construct(execution_tier));
    // Global to hold output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test values, perform binop, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp2,
                EXPR_LOCAL_GET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 25] as *const u8,
            __size: 25,
        },
    );
    let range = ValueHelper::get_vector_u8();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::get_vector_u8();
        for y in rt::values(range_2.begin(), range_2.end()) {
            CommonWasmRunnerU8U8::call(r as *mut CommonWasmRunnerU8U8, x, y);
            let expected: u8 = rt::known(expected_op)(x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..16i32 {
                let _cmp = cmp_eq_impl_2(
                    expected,
                    *array::<i8, 16>::index(&mut Simd128::to_i8x16(&raw const actual), i as usize) as u8,
                );
                rt::check!(_cmp, v8_fatal, c"expected == static_cast<T>(actual.to_i8x16()[i])");
            }
        }
    }
}

pub unsafe fn run_i8x16_shift_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i8, i32) -> i8>,
) {
    // Intentionally shift by 8, should be no-op.
    let mut shift: i32 = 1;
    while shift <= 8 {
        {
            rt::object!(r = WasmRunner::<i32, i32>::construct(execution_tier));
            let memory = TestingModuleBuilder::add_memory_elems::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                1,
                AddressType::I32,
            );
            let g_imm = TestingModuleBuilder::add_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                WASM_S128.to_value_type(),
            );
            let g_mem = TestingModuleBuilder::add_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                WASM_S128.to_value_type(),
            );
            let value: u8 = 0;
            let simd = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
            // Shift using an immediate, and shift using a value loaded from memory.
            WasmRunnerBase::build(
                r as *mut WasmRunnerBase,
                initializer_list::<u8> {
                    __begin: &[
                        EXPR_LOCAL_GET as u8,
                        value,
                        SIMD_PREFIX as u8,
                        (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        EXPR_LOCAL_SET as u8,
                        simd,
                        EXPR_LOCAL_GET as u8,
                        simd,
                        EXPR_I32_CONST as u8,
                        ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((shift >> 28) & ((1 << 7) - 1)) as u8,
                        SIMD_PREFIX as u8,
                        (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        EXPR_GLOBAL_SET as u8,
                        0u8,
                        EXPR_LOCAL_GET as u8,
                        simd,
                        EXPR_I32_CONST as u8,
                        0 & (1u8 << 7).wrapping_sub(1),
                        load_store_opcode_of(MachineType::Int32(), false) as u8,
                        0u8,
                        0u8,
                        SIMD_PREFIX as u8,
                        (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        EXPR_GLOBAL_SET as u8,
                        1u8,
                        EXPR_I32_CONST as u8,
                        1 & (1u8 << 7).wrapping_sub(1),
                    ] as *const [u8; 34] as *const u8,
                    __size: 34,
                },
            );
            TestingModuleBuilder::write_memory::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                shift,
            );
            let range = ValueHelper::int8_vector();
            for x in rt::values(range.begin(), range.end()) {
                CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, x as i32);
                let expected: i8 = rt::known(expected_op)(x, shift);
                let actual_imm = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    g_imm,
                ));
                let actual_mem = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    g_mem,
                ));
                for i in 0..16i32 {
                    let _cmp =
                        cmp_eq_impl_i8_i8(expected, lane!(&mut Simd128::to_i8x16(&raw const actual_imm), i as usize));
                    rt::check!(_cmp, v8_fatal, c"expected == actual_imm.to_i8x16()[i]");
                    let _cmp =
                        cmp_eq_impl_i8_i8(expected, lane!(&mut Simd128::to_i8x16(&raw const actual_mem), i as usize));
                    rt::check!(_cmp, v8_fatal, c"expected == actual_mem.to_i8x16()[i]");
                }
            }
        }
        shift += 1;
    }
}

pub unsafe fn run_i8x16_mixed_relational_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i8, i8) -> i8>,
) {
    rt::object!(r = WasmRunnerI32I32::construct(execution_tier));
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp3 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I8X16_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp2,
                EXPR_LOCAL_GET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp3,
                EXPR_LOCAL_GET as u8,
                temp3,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I8X16_EXTRACT_LANE_S) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I8X16_EXTRACT_LANE_S) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
            ] as *const [u8; 29] as *const u8,
            __size: 29,
        },
    );
    let _cmp = cmp_eq_impl_i8(
        rt::known(expected_op)(-1, -1),
        CommonWasmRunnerI32I32::call(r as *mut CommonWasmRunnerI32I32, 0xff, 0x7fff),
    );
    rt::check!(_cmp, v8_fatal, c"expected_op(0xff, static_cast<uint8_t>(0x7fff)) == r.Call(0xff, 0x7fff)");
    let _cmp = cmp_eq_impl_i8(
        rt::known(expected_op)(-2, -1),
        CommonWasmRunnerI32I32::call(r as *mut CommonWasmRunnerI32I32, 0xfe, 0x7fff),
    );
    rt::check!(_cmp, v8_fatal, c"expected_op(0xfe, static_cast<uint8_t>(0x7fff)) == r.Call(0xfe, 0x7fff)");
    let _cmp = cmp_eq_impl_i8(
        rt::known(expected_op)(-1, -2),
        CommonWasmRunnerI32I32::call(r as *mut CommonWasmRunnerI32I32, 0xff, 0x7ffe),
    );
    rt::check!(_cmp, v8_fatal, c"expected_op(0xff, static_cast<uint8_t>(0x7ffe)) == r.Call(0xff, 0x7ffe)");
}

pub unsafe fn run_i16x8_un_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i16) -> i16>,
) {
    rt::object!(r = WasmRunner::<i32, i32>::construct(execution_tier));
    // Global to hold output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test value, perform unop, and write the result.
    let value: u8 = 0;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 16] as *const u8,
            __size: 16,
        },
    );
    let range = ValueHelper::int16_vector();
    for x in rt::values(range.begin(), range.end()) {
        CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, x as i32);
        let expected: i16 = rt::known(expected_op)(x);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g,
        ));
        for i in 0..8i32 {
            let _cmp = cmp_eq_impl_i16(expected, lane_3!(&mut Simd128::to_i16x8(&raw const actual), i as usize));
            rt::check!(_cmp, v8_fatal, c"expected == actual.to_i16x8()[i]");
        }
    }
}

pub unsafe fn run_i16x8_bin_op_test_i16(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i16, i16) -> i16>,
) {
    rt::object!(r = WasmRunnerI16I16::construct(execution_tier));
    // Global to hold output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test values, perform binop, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp2,
                EXPR_LOCAL_GET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 25] as *const u8,
            __size: 25,
        },
    );
    let range = ValueHelper::get_vector_i16();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::get_vector_i16();
        for y in rt::values(range_2.begin(), range_2.end()) {
            CommonWasmRunnerI16I16::call(r as *mut CommonWasmRunnerI16I16, x, y);
            let expected: i16 = rt::known(expected_op)(x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..8i32 {
                let _cmp = cmp_eq_impl_i16(expected, lane_3!(&mut Simd128::to_i16x8(&raw const actual), i as usize));
                rt::check!(_cmp, v8_fatal, c"expected == static_cast<T>(actual.to_i16x8()[i])");
            }
        }
    }
}

pub unsafe fn run_i16x8_bin_op_test_u16(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(u16, u16) -> u16>,
) {
    rt::object!(r = WasmRunnerU16U16::construct(execution_tier));
    // Global to hold output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test values, perform binop, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp2,
                EXPR_LOCAL_GET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 25] as *const u8,
            __size: 25,
        },
    );
    let range = ValueHelper::get_vector_u16();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::get_vector_u16();
        for y in rt::values(range_2.begin(), range_2.end()) {
            CommonWasmRunnerU16U16::call(r as *mut CommonWasmRunnerU16U16, x, y);
            let expected: u16 = rt::known(expected_op)(x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..8i32 {
                let _cmp = cmp_eq_impl(
                    expected,
                    *array::<i16, 8>::index(&mut Simd128::to_i16x8(&raw const actual), i as usize) as u16,
                );
                rt::check!(_cmp, v8_fatal, c"expected == static_cast<T>(actual.to_i16x8()[i])");
            }
        }
    }
}

pub unsafe fn run_i16x8_shift_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i16, i32) -> i16>,
) {
    // Intentionally shift by 16, should be no-op.
    let mut shift: i32 = 1;
    while shift <= 16 {
        {
            rt::object!(r = WasmRunner::<i32, i32>::construct(execution_tier));
            let memory = TestingModuleBuilder::add_memory_elems::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                1,
                AddressType::I32,
            );
            let g_imm = TestingModuleBuilder::add_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                WASM_S128.to_value_type(),
            );
            let g_mem = TestingModuleBuilder::add_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                WASM_S128.to_value_type(),
            );
            let value: u8 = 0;
            let simd = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
            // Shift using an immediate, and shift using a value loaded from memory.
            WasmRunnerBase::build(
                r as *mut WasmRunnerBase,
                initializer_list::<u8> {
                    __begin: &[
                        EXPR_LOCAL_GET as u8,
                        value,
                        SIMD_PREFIX as u8,
                        (extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        ((extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        EXPR_LOCAL_SET as u8,
                        simd,
                        EXPR_LOCAL_GET as u8,
                        simd,
                        EXPR_I32_CONST as u8,
                        ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((shift >> 28) & ((1 << 7) - 1)) as u8,
                        SIMD_PREFIX as u8,
                        (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        EXPR_GLOBAL_SET as u8,
                        0u8,
                        EXPR_LOCAL_GET as u8,
                        simd,
                        EXPR_I32_CONST as u8,
                        0 & (1u8 << 7).wrapping_sub(1),
                        load_store_opcode_of(MachineType::Int32(), false) as u8,
                        0u8,
                        0u8,
                        SIMD_PREFIX as u8,
                        (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        EXPR_GLOBAL_SET as u8,
                        1u8,
                        EXPR_I32_CONST as u8,
                        1 & (1u8 << 7).wrapping_sub(1),
                    ] as *const [u8; 34] as *const u8,
                    __size: 34,
                },
            );
            TestingModuleBuilder::write_memory::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                shift,
            );
            let range = ValueHelper::int16_vector();
            for x in rt::values(range.begin(), range.end()) {
                CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, x as i32);
                let expected: i16 = rt::known(expected_op)(x, shift);
                let actual_imm = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    g_imm,
                ));
                let actual_mem = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    g_mem,
                ));
                for i in 0..8i32 {
                    let _cmp =
                        cmp_eq_impl_i16(expected, lane_3!(&mut Simd128::to_i16x8(&raw const actual_imm), i as usize));
                    rt::check!(_cmp, v8_fatal, c"expected == actual_imm.to_i16x8()[i]");
                    let _cmp =
                        cmp_eq_impl_i16(expected, lane_3!(&mut Simd128::to_i16x8(&raw const actual_mem), i as usize));
                    rt::check!(_cmp, v8_fatal, c"expected == actual_mem.to_i16x8()[i]");
                }
            }
        }
        shift += 1;
    }
}

pub unsafe fn run_i16x8_mixed_relational_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i16, i16) -> i16>,
) {
    rt::object!(r = WasmRunnerI32I32::construct(execution_tier));
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp3 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp2,
                EXPR_LOCAL_GET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp3,
                EXPR_LOCAL_GET as u8,
                temp3,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I16X8_EXTRACT_LANE_S) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I16X8_EXTRACT_LANE_S) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                0u8,
            ] as *const [u8; 29] as *const u8,
            __size: 29,
        },
    );
    let _cmp = cmp_eq_impl_i32_i16(
        rt::known(expected_op)(-1, -1),
        CommonWasmRunnerI32I32::call(r as *mut CommonWasmRunnerI32I32, 0xffff, 0x7fffffff),
    );
    rt::check!(_cmp, v8_fatal, c"expected_op(0xffff, static_cast<uint16_t>(0x7fffffff)) == r.Call(0xffff, 0x7fffffff)");
    let _cmp = cmp_eq_impl_i32_i16(
        rt::known(expected_op)(-257, -1),
        CommonWasmRunnerI32I32::call(r as *mut CommonWasmRunnerI32I32, 0xfeff, 0x7fffffff),
    );
    rt::check!(_cmp, v8_fatal, c"expected_op(0xfeff, static_cast<uint16_t>(0x7fffffff)) == r.Call(0xfeff, 0x7fffffff)");
    let _cmp = cmp_eq_impl_i32_i16(
        rt::known(expected_op)(-1, -257),
        CommonWasmRunnerI32I32::call(r as *mut CommonWasmRunnerI32I32, 0xffff, 0x7ffffeff),
    );
    rt::check!(_cmp, v8_fatal, c"expected_op(0xffff, static_cast<uint16_t>(0x7ffffeff)) == r.Call(0xffff, 0x7ffffeff)");
}

pub unsafe fn run_i32x4_un_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i32) -> i32>,
) {
    rt::object!(r = WasmRunner::<i32, i32>::construct(execution_tier));
    // Global to hold output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test value, perform unop, and write the result.
    let value: u8 = 0;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 16] as *const u8,
            __size: 16,
        },
    );
    let range = ValueHelper::int32_vector();
    for x in rt::values(range.begin(), range.end()) {
        CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, x);
        let expected: i32 = rt::known(expected_op)(x);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g,
        ));
        for i in 0..4i32 {
            check_eq!(
                expected,
                lane_2!(&mut Simd128::to_i32x4(&raw const actual), i as usize),
                c"expected == actual.to_i32x4()[i]"
            );
        }
    }
}

pub unsafe fn run_i32x4_bin_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i32, i32) -> i32>,
) {
    rt::object!(r = WasmRunnerI32I32::construct(execution_tier));
    // Global to hold output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test values, perform binop, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp2,
                EXPR_LOCAL_GET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 25] as *const u8,
            __size: 25,
        },
    );
    let range = ValueHelper::int32_vector();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int32_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            CommonWasmRunnerI32I32::call(r as *mut CommonWasmRunnerI32I32, x, y);
            let expected: i32 = rt::known(expected_op)(x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..4i32 {
                check_eq!(
                    expected,
                    lane_2!(&mut Simd128::to_i32x4(&raw const actual), i as usize),
                    c"expected == actual.to_i32x4()[i]"
                );
            }
        }
    }
}

pub unsafe fn run_i32x4_shift_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(i32, i32) -> i32>,
) {
    // Intentionally shift by 32, should be no-op.
    let mut shift: i32 = 1;
    while shift <= 32 {
        {
            rt::object!(r = WasmRunner::<i32, i32>::construct(execution_tier));
            let memory = TestingModuleBuilder::add_memory_elems::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                1,
                AddressType::I32,
            );
            let g_imm = TestingModuleBuilder::add_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                WASM_S128.to_value_type(),
            );
            let g_mem = TestingModuleBuilder::add_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                WASM_S128.to_value_type(),
            );
            let value: u8 = 0;
            let simd = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
            // Shift using an immediate, and shift using a value loaded from memory.
            WasmRunnerBase::build(
                r as *mut WasmRunnerBase,
                initializer_list::<u8> {
                    __begin: &[
                        EXPR_LOCAL_GET as u8,
                        value,
                        SIMD_PREFIX as u8,
                        (extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        ((extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        EXPR_LOCAL_SET as u8,
                        simd,
                        EXPR_LOCAL_GET as u8,
                        simd,
                        EXPR_I32_CONST as u8,
                        ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((shift >> 28) & ((1 << 7) - 1)) as u8,
                        SIMD_PREFIX as u8,
                        (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        EXPR_GLOBAL_SET as u8,
                        0u8,
                        EXPR_LOCAL_GET as u8,
                        simd,
                        EXPR_I32_CONST as u8,
                        0 & (1u8 << 7).wrapping_sub(1),
                        load_store_opcode_of(MachineType::Int32(), false) as u8,
                        0u8,
                        0u8,
                        SIMD_PREFIX as u8,
                        (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        EXPR_GLOBAL_SET as u8,
                        1u8,
                        EXPR_I32_CONST as u8,
                        1 & (1u8 << 7).wrapping_sub(1),
                    ] as *const [u8; 34] as *const u8,
                    __size: 34,
                },
            );
            TestingModuleBuilder::write_memory::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                shift,
            );
            let range = ValueHelper::int32_vector();
            for x in rt::values(range.begin(), range.end()) {
                CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, x);
                let expected: i32 = rt::known(expected_op)(x, shift);
                let actual_imm = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    g_imm,
                ));
                let actual_mem = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    g_mem,
                ));
                for i in 0..4i32 {
                    check_eq!(
                        expected,
                        lane_2!(&mut Simd128::to_i32x4(&raw const actual_imm), i as usize),
                        c"expected == actual_imm.to_i32x4()[i]"
                    );
                    check_eq!(
                        expected,
                        lane_2!(&mut Simd128::to_i32x4(&raw const actual_mem), i as usize),
                        c"expected == actual_mem.to_i32x4()[i]"
                    );
                }
            }
        }
        shift += 1;
    }
}

pub unsafe fn run_i64x2_un_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(isize) -> isize>,
) {
    rt::object!(r = WasmRunner::<i32, isize>::construct(execution_tier));
    // Global to hold output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test value, perform unop, and write the result.
    let value: u8 = 0;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 16] as *const u8,
            __size: 16,
        },
    );
    let range = ValueHelper::int64_vector();
    for x in rt::values(range.begin(), range.end()) {
        CommonWasmRunner::<i32, isize>::call(r as *mut CommonWasmRunner<i32, isize>, x);
        let expected: isize = rt::known(expected_op)(x);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g,
        ));
        for i in 0..2i32 {
            let _cmp = cmp_eq_impl_isize_isize(
                expected,
                *array::<isize, 2>::index(&mut Simd128::to_i64x2(&raw const actual), i as usize),
            );
            rt::check!(_cmp, v8_fatal, c"expected == actual.to_i64x2()[i]");
        }
    }
}

pub unsafe fn run_i64x2_bin_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(isize, isize) -> isize>,
) {
    rt::object!(r = WasmRunnerIsizeI32::construct(execution_tier));
    // Global to hold output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test values, perform binop, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_I64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_I64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp2,
                EXPR_LOCAL_GET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 25] as *const u8,
            __size: 25,
        },
    );
    let range = ValueHelper::int64_vector();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            CommonWasmRunnerIsizeI32::call(r as *mut CommonWasmRunnerIsizeI32, x, y);
            let expected: isize = rt::known(expected_op)(x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..2i32 {
                let _cmp = cmp_eq_impl_isize_isize(
                    expected,
                    *array::<isize, 2>::index(&mut Simd128::to_i64x2(&raw const actual), i as usize),
                );
                rt::check!(_cmp, v8_fatal, c"expected == actual.to_i64x2()[i]");
            }
        }
    }
}

pub unsafe fn run_i64x2_shift_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(isize, i32) -> isize>,
) {
    // Intentionally shift by 64, should be no-op.
    let mut shift: i32 = 1;
    while shift <= 64 {
        {
            rt::object!(r = WasmRunner::<i32, isize>::construct(execution_tier));
            let memory = TestingModuleBuilder::add_memory_elems::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                1,
                AddressType::I32,
            );
            let g_imm = TestingModuleBuilder::add_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                WASM_S128.to_value_type(),
            );
            let g_mem = TestingModuleBuilder::add_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                WASM_S128.to_value_type(),
            );
            let value: u8 = 0;
            let simd = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
            // Shift using an immediate, and shift using a value loaded from memory.
            WasmRunnerBase::build(
                r as *mut WasmRunnerBase,
                initializer_list::<u8> {
                    __begin: &[
                        EXPR_LOCAL_GET as u8,
                        value,
                        SIMD_PREFIX as u8,
                        (extract_prefixed_opcode_bytes(EXPR_I64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        ((extract_prefixed_opcode_bytes(EXPR_I64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        EXPR_LOCAL_SET as u8,
                        simd,
                        EXPR_LOCAL_GET as u8,
                        simd,
                        EXPR_I32_CONST as u8,
                        ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((shift >> 28) & ((1 << 7) - 1)) as u8,
                        SIMD_PREFIX as u8,
                        (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        EXPR_GLOBAL_SET as u8,
                        0u8,
                        EXPR_LOCAL_GET as u8,
                        simd,
                        EXPR_I32_CONST as u8,
                        0 & (1u8 << 7).wrapping_sub(1),
                        load_store_opcode_of(MachineType::Int32(), false) as u8,
                        0u8,
                        0u8,
                        SIMD_PREFIX as u8,
                        (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                        EXPR_GLOBAL_SET as u8,
                        1u8,
                        EXPR_I32_CONST as u8,
                        1 & (1u8 << 7).wrapping_sub(1),
                    ] as *const [u8; 34] as *const u8,
                    __size: 34,
                },
            );
            TestingModuleBuilder::write_memory::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                shift,
            );
            let range = ValueHelper::int64_vector();
            for x in rt::values(range.begin(), range.end()) {
                CommonWasmRunner::<i32, isize>::call(r as *mut CommonWasmRunner<i32, isize>, x);
                let expected: isize = rt::known(expected_op)(x, shift);
                let actual_imm = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    g_imm,
                ));
                let actual_mem = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    g_mem,
                ));
                for i in 0..2i32 {
                    let _cmp = cmp_eq_impl_isize_isize(
                        expected,
                        *array::<isize, 2>::index(&mut Simd128::to_i64x2(&raw const actual_imm), i as usize),
                    );
                    rt::check!(_cmp, v8_fatal, c"expected == actual_imm.to_i64x2()[i]");
                    let _cmp = cmp_eq_impl_isize_isize(
                        expected,
                        *array::<isize, 2>::index(&mut Simd128::to_i64x2(&raw const actual_mem), i as usize),
                    );
                    rt::check!(_cmp, v8_fatal, c"expected == actual_mem.to_i64x2()[i]");
                }
            }
        }
        shift += 1;
    }
}

pub unsafe fn is_canonical(actual: u16) -> bool {
    // Canonical NaN has quiet bit and no payload.
    isnan(actual) && (actual & 0xFE00) == actual
}

pub unsafe fn isnan(f: u16) -> bool { (f & 0x7C00) == 0x7C00 && (f & 0x03FF) != 0 }

pub unsafe fn check_float16_lane_result(x: f32, y: f32, expected: u16, actual: u16, exact: bool) {
    check_float16_lane_result_f32(x, y, y, expected, actual, exact);
}

pub unsafe fn check_float16_lane_result_f32(x: f32, y: f32, z: f32, expected: u16, actual: u16, exact: bool) {
    if isnan(expected) {
        check!(isnan(actual), c"isnan(actual)");
        if math::isnan(x) && is_same_nan(fp16_ieee_from_fp32_value(x), actual) {
            return;
        }
        if math::isnan(y) && is_same_nan(fp16_ieee_from_fp32_value(y), actual) {
            return;
        }
        if math::isnan(z) && is_same_nan(fp16_ieee_from_fp32_value(z), actual) {
            return;
        }
        if is_same_nan(expected, actual) {
            return;
        }
        if is_canonical(actual) {
            return;
        }
        // This is expected to assert; it's useful for debugging.
        let _cmp = cmp_eq_impl(expected, actual);
        rt::check!(_cmp, v8_fatal, c"expected == actual");
    } else {
        if exact {
            let _cmp = cmp_eq_impl(expected, actual);
            rt::check!(_cmp, v8_fatal, c"expected == actual");
            return;
        }
        // Otherwise, perform an approximate equality test. First check for
        // equality to handle +/-Infinity where approximate equality doesn't work.
        if expected == actual {
            return;
        }
        // 1% error allows all platforms to pass easily.
        let approximation_error: f32 = 0.01;
        let f32_expected = fp16_ieee_to_fp32_value(expected);
        let f32_actual = fp16_ieee_to_fp32_value(actual);
        let abs_error = abs(f32_expected) * approximation_error;
        let min = f32_expected - abs_error;
        let max = f32_expected + abs_error;
        let _cmp = cmp_le_impl_f32(min, f32_actual);
        rt::check!(_cmp, v8_fatal, c"min <= f32_actual");
        let _cmp = cmp_ge_impl_f32(max, f32_actual);
        rt::check!(_cmp, v8_fatal, c"max >= f32_actual");
    }
}

pub unsafe fn run_f16x8_un_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(u16) -> u16>,
    exact: bool,
) {
    rt::object!(r = WasmRunner::<i32, f32>::construct(execution_tier));
    // Global to hold output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test value, perform unop, and write the result.
    let value: u8 = 0;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 16] as *const u8,
            __size: 16,
        },
    );
    let range = ValueHelper::float32_vector();
    for x in rt::values(range.begin(), range.end()) {
        if !platform_can_represent::<f32>(x) {
            continue;
        }
        // Extreme values have larger errors so skip them for approximation tests.
        if !exact && is_extreme(x) {
            continue;
        }
        let expected: u16 = rt::known(expected_op)(fp16_ieee_from_fp32_value(x));
        if !platform_can_represent::<u16>(expected) {
            continue;
        }
        CommonWasmRunner::<i32, f32>::call(r as *mut CommonWasmRunner<i32, f32>, x);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g,
        ));
        for i in 0..8i32 {
            let actual_lane = *array::<i16, 8>::index(&mut Simd128::to_i16x8(&raw const actual), i as usize) as u16;
            check_float16_lane_result(x, x, expected, actual_lane, exact);
        }
    }
}

pub unsafe fn run_f16x8_bin_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(u16, u16) -> u16>,
) {
    rt::object!(r = WasmRunnerF32I32_2::construct(execution_tier));
    // Global to hold output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test values, perform binop, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp2,
                EXPR_LOCAL_GET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 25] as *const u8,
            __size: 25,
        },
    );
    let range = ValueHelper::float32_vector();
    for x in rt::values(range.begin(), range.end()) {
        if !platform_can_represent::<f32>(x) {
            continue;
        }
        let range_2 = ValueHelper::float32_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            if !platform_can_represent::<f32>(y) {
                continue;
            }
            let expected: u16 = rt::known(expected_op)(fp16_ieee_from_fp32_value(x), fp16_ieee_from_fp32_value(y));
            if !platform_can_represent::<u16>(expected) {
                continue;
            }
            CommonWasmRunnerF32I32_2::call(r as *mut CommonWasmRunnerF32I32_2, x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..8i32 {
                let actual_lane = *array::<i16, 8>::index(&mut Simd128::to_i16x8(&raw const actual), i as usize) as u16;
                // exact
                check_float16_lane_result(x, y, expected, actual_lane, true);
            }
        }
    }
}

pub unsafe fn run_f16x8_compare_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(u16, u16) -> i16>,
) {
    rt::object!(r = WasmRunnerF32I32_2::construct(execution_tier));
    // Set up global to hold mask output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test values, perform compare op, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F16X8_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp2,
                EXPR_LOCAL_GET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 25] as *const u8,
            __size: 25,
        },
    );
    let range = ValueHelper::float32_vector();
    for x in rt::values(range.begin(), range.end()) {
        if !platform_can_represent::<f32>(x) {
            continue;
        }
        let range_2 = ValueHelper::float32_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            if !platform_can_represent::<f32>(y) {
                continue;
            }
            let diff = x - y; // Model comparison as subtraction.
            if !platform_can_represent::<f32>(diff) {
                continue;
            }
            CommonWasmRunnerF32I32_2::call(r as *mut CommonWasmRunnerF32I32_2, x, y);
            let expected: i16 = rt::known(expected_op)(fp16_ieee_from_fp32_value(x), fp16_ieee_from_fp32_value(y));
            let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..8i32 {
                let _cmp = cmp_eq_impl_i16(expected, lane_3!(&mut Simd128::to_i16x8(&raw const actual), i as usize));
                rt::check!(_cmp, v8_fatal, c"expected == actual.to_i16x8()[i]");
            }
        }
    }
}

/// Returns true for very small and very large numbers. We skip these test
/// values for the approximation instructions, which don't work at the extremes.
pub unsafe fn is_extreme(x: f32) -> bool {
    let abs_x = fabs(x);
    let small_float_threshold: f32 = 1.0e-32;
    let large_float_threshold: f32 = 1.0e32;
    // 0 or -0 are fine.
    abs_x != 0.0 && (abs_x < small_float_threshold || abs_x > large_float_threshold)
}

pub unsafe fn is_canonical_f32(actual: f32) -> bool {
    let actual_bits = bit_cast::<f32, u32>(&raw const actual);
    // Canonical NaN has quiet bit and no payload.
    (actual_bits & 0xFFC00000) == actual_bits
}

pub unsafe fn check_float_result(x: f32, y: f32, expected: f32, actual: f32, exact: bool) {
    if math::isnan(expected) {
        check!(math::isnan(actual), c"std::isnan(actual)");
        if math::isnan(x) && is_same_nan_f32(x, actual) {
            return;
        }
        if math::isnan(y) && is_same_nan_f32(y, actual) {
            return;
        }
        if is_same_nan_f32(expected, actual) {
            return;
        }
        if is_canonical_f32(actual) {
            return;
        }
        // This is expected to assert; it's useful for debugging.
        check_eq_2!(
            bit_cast::<f32, u32>(&raw const expected),
            bit_cast::<f32, u32>(&raw const actual),
            c"base::bit_cast<uint32_t>(expected) == base::bit_cast<uint32_t>(actual)"
        );
    } else {
        if exact {
            let _cmp = cmp_eq_impl_f32(expected, actual);
            rt::check!(_cmp, v8_fatal, c"expected == actual");
            // The sign of 0's must match.
            check_eq_4!(signbit(expected), signbit(actual), c"std::signbit(expected) == std::signbit(actual)");
            return;
        }
        // Otherwise, perform an approximate equality test. First check for
        // equality to handle +/-Infinity where approximate equality doesn't work.
        if expected == actual {
            return;
        }
        // 1% error allows all platforms to pass easily.
        let approximation_error: f32 = 0.01;
        let abs_error = abs(expected) * approximation_error;
        let min = expected - abs_error;
        let max = expected + abs_error;
        let _cmp = cmp_le_impl_f32(min, actual);
        rt::check!(_cmp, v8_fatal, c"min <= actual");
        let _cmp = cmp_ge_impl_f32(max, actual);
        rt::check!(_cmp, v8_fatal, c"max >= actual");
    }
}

pub unsafe fn run_f32x4_un_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(f32) -> f32>,
    exact: bool,
) {
    rt::object!(r = WasmRunner::<i32, f32>::construct(execution_tier));
    // Global to hold output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test value, perform unop, and write the result.
    let value: u8 = 0;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 16] as *const u8,
            __size: 16,
        },
    );
    let range = ValueHelper::float32_vector();
    for x in rt::values(range.begin(), range.end()) {
        if !platform_can_represent::<f32>(x) {
            continue;
        }
        // Extreme values have larger errors so skip them for approximation tests.
        if !exact && is_extreme(x) {
            continue;
        }
        let expected: f32 = rt::known(expected_op)(x);
        if !platform_can_represent::<f32>(expected) {
            continue;
        }
        CommonWasmRunner::<i32, f32>::call(r as *mut CommonWasmRunner<i32, f32>, x);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g,
        ));
        for i in 0..4i32 {
            let actual_lane = *array::<f32, 4>::index(&mut Simd128::to_f32x4(&raw const actual), i as usize);
            check_float_result(x, x, expected, actual_lane, exact);
        }
    }
    let mut f: usize = 0;
    while f < rt::len(NAN_TEST_ARRAY.p()) {
        'next: {
            let x = bit_cast::<u32, f32>((NAN_TEST_ARRAY.p() as *const u32).add(f));
            if !platform_can_represent::<f32>(x) {
                break 'next;
            }
            // Extreme values have larger errors so skip them for approximation tests.
            if !exact && is_extreme(x) {
                break 'next;
            }
            let expected: f32 = rt::known(expected_op)(x);
            if !platform_can_represent::<f32>(expected) {
                break 'next;
            }
            CommonWasmRunner::<i32, f32>::call(r as *mut CommonWasmRunner<i32, f32>, x);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..4i32 {
                let actual_lane = *array::<f32, 4>::index(&mut Simd128::to_f32x4(&raw const actual), i as usize);
                check_float_result(x, x, expected, actual_lane, exact);
            }
        }
        f += 1;
    }
}

/// Relaxed-simd operations are deterministic only for some range of values.
/// Exclude those from being tested. Currently this is only used for f32x4, f64x2
/// relaxed min and max.
pub unsafe fn should_skip_testing_constants_f64(opcode: WasmOpcode, lhs: f64, rhs: f64) -> bool {
    let has_nan = isnan_f64(lhs) || isnan_f64(rhs);
    let zeroes_of_opposite_signs = lhs == 0.0 && rhs == 0.0 && signbit_f64(lhs) != signbit_f64(rhs);
    WasmOpcodes::is_relaxed_simd_opcode(opcode) && (has_nan || zeroes_of_opposite_signs)
}

pub unsafe fn should_skip_testing_constants_f32(opcode: WasmOpcode, lhs: f32, rhs: f32) -> bool {
    let has_nan = math::isnan(lhs) || math::isnan(rhs);
    let zeroes_of_opposite_signs = lhs == 0.0 && rhs == 0.0 && signbit(lhs) != signbit(rhs);
    WasmOpcodes::is_relaxed_simd_opcode(opcode) && (has_nan || zeroes_of_opposite_signs)
}

pub unsafe fn run_f32x4_bin_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(f32, f32) -> f32>,
) {
    rt::object!(r = WasmRunnerF32I32_2::construct(execution_tier));
    // Global to hold output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test values, perform binop, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp2,
                EXPR_LOCAL_GET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 25] as *const u8,
            __size: 25,
        },
    );
    let range = ValueHelper::float32_vector();
    for x in rt::values(range.begin(), range.end()) {
        if !platform_can_represent::<f32>(x) {
            continue;
        }
        let range_2 = ValueHelper::float32_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            if !platform_can_represent::<f32>(y) {
                continue;
            }
            if should_skip_testing_constants_f32(opcode, x, y) {
                continue;
            }
            let expected: f32 = rt::known(expected_op)(x, y);
            if !platform_can_represent::<f32>(expected) {
                continue;
            }
            CommonWasmRunnerF32I32_2::call(r as *mut CommonWasmRunnerF32I32_2, x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..4i32 {
                let actual_lane = *array::<f32, 4>::index(&mut Simd128::to_f32x4(&raw const actual), i as usize);
                // exact
                check_float_result(x, y, expected, actual_lane, true);
            }
        }
    }
    let mut f: usize = 0;
    while f < rt::len(NAN_TEST_ARRAY.p()) {
        'next: {
            let x = bit_cast::<u32, f32>((NAN_TEST_ARRAY.p() as *const u32).add(f));
            if !platform_can_represent::<f32>(x) {
                break 'next;
            }
            let mut j: usize = 0;
            while j < rt::len(NAN_TEST_ARRAY.p()) {
                'next2: {
                    let y = bit_cast::<u32, f32>((NAN_TEST_ARRAY.p() as *const u32).add(j));
                    if !platform_can_represent::<f32>(y) {
                        break 'next2;
                    }
                    if should_skip_testing_constants_f32(opcode, x, y) {
                        break 'next2;
                    }
                    let expected: f32 = rt::known(expected_op)(x, y);
                    if !platform_can_represent::<f32>(expected) {
                        break 'next2;
                    }
                    CommonWasmRunnerF32I32_2::call(r as *mut CommonWasmRunnerF32I32_2, x, y);
                    let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                        g,
                    ));
                    for i in 0..4i32 {
                        let actual_lane =
                            *array::<f32, 4>::index(&mut Simd128::to_f32x4(&raw const actual), i as usize);
                        // exact
                        check_float_result(x, y, expected, actual_lane, true);
                    }
                }
                j += 1;
            }
        }
        f += 1;
    }
}

pub unsafe fn run_f32x4_compare_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(f32, f32) -> i32>,
) {
    rt::object!(r = WasmRunnerF32I32_2::construct(execution_tier));
    // Set up global to hold mask output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test values, perform compare op, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp2,
                EXPR_LOCAL_GET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 25] as *const u8,
            __size: 25,
        },
    );
    let range = ValueHelper::float32_vector();
    for x in rt::values(range.begin(), range.end()) {
        if !platform_can_represent::<f32>(x) {
            continue;
        }
        let range_2 = ValueHelper::float32_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            if !platform_can_represent::<f32>(y) {
                continue;
            }
            let diff = x - y; // Model comparison as subtraction.
            if !platform_can_represent::<f32>(diff) {
                continue;
            }
            CommonWasmRunnerF32I32_2::call(r as *mut CommonWasmRunnerF32I32_2, x, y);
            let expected: i32 = rt::known(expected_op)(x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..4i32 {
                check_eq!(
                    expected,
                    lane_2!(&mut Simd128::to_i32x4(&raw const actual), i as usize),
                    c"expected == actual.to_i32x4()[i]"
                );
            }
        }
    }
}

pub unsafe fn is_extreme_f64(x: f64) -> bool {
    let abs_x: f64 = rt::math::fabs(x);
    let small_float_threshold: f64 = 1.0e-298;
    let large_float_threshold: f64 = 1.0e298;
    // 0 or -0 are fine.
    abs_x != 0.0f32 as f64 && (abs_x < small_float_threshold || abs_x > large_float_threshold)
}

pub unsafe fn is_canonical_f64(actual: f64) -> bool {
    let actual_bits = bit_cast::<f64, usize>(&raw const actual);
    // Canonical NaN has quiet bit and no payload.
    (actual_bits & 0xFFF8000000000000) == actual_bits
}

pub unsafe fn check_double_result(x: f64, y: f64, expected: f64, actual: f64, exact: bool) {
    if isnan_f64(expected) {
        check!(isnan_f64(actual), c"std::isnan(actual)");
        if isnan_f64(x) && is_same_nan_f64(x, actual) {
            return;
        }
        if isnan_f64(y) && is_same_nan_f64(y, actual) {
            return;
        }
        if is_same_nan_f64(expected, actual) {
            return;
        }
        if is_canonical_f64(actual) {
            return;
        }
        // This is expected to assert; it's useful for debugging.
        check_eq_3!(
            bit_cast::<f64, usize>(&raw const expected),
            bit_cast::<f64, usize>(&raw const actual),
            c"base::bit_cast<uint64_t>(expected) == base::bit_cast<uint64_t>(actual)"
        );
    } else {
        if exact {
            let _cmp = cmp_eq_impl_f64(expected, actual);
            rt::check!(_cmp, v8_fatal, c"expected == actual");
            // The sign of 0's must match.
            check_eq_4!(signbit_f64(expected), signbit_f64(actual), c"std::signbit(expected) == std::signbit(actual)");
            return;
        }
        // Otherwise, perform an approximate equality test. First check for
        // equality to handle +/-Infinity where approximate equality doesn't work.
        if expected == actual {
            return;
        }
        // 1% error allows all platforms to pass easily.
        let approximation_error: f64 = 0.009999999776482582;
        let abs_error = abs_f64(expected) * approximation_error;
        let min = expected - abs_error;
        let max = expected + abs_error;
        let _cmp = cmp_le_impl_f64(min, actual);
        rt::check!(_cmp, v8_fatal, c"min <= actual");
        let _cmp = cmp_ge_impl(max, actual);
        rt::check!(_cmp, v8_fatal, c"max >= actual");
    }
}

pub unsafe fn run_f64x2_un_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(f64) -> f64>,
    exact: bool,
) {
    rt::object!(r = WasmRunner::<i32, f64>::construct(execution_tier));
    // Global to hold output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test value, perform unop, and write the result.
    let value: u8 = 0;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 16] as *const u8,
            __size: 16,
        },
    );
    let range = ValueHelper::float64_vector();
    for x in rt::values(range.begin(), range.end()) {
        if !platform_can_represent::<f64>(x) {
            continue;
        }
        // Extreme values have larger errors so skip them for approximation tests.
        if !exact && is_extreme_f64(x) {
            continue;
        }
        let expected: f64 = rt::known(expected_op)(x);
        if !platform_can_represent::<f64>(expected) {
            continue;
        }
        CommonWasmRunner::<i32, f64>::call(r as *mut CommonWasmRunner<i32, f64>, x);
        let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            g,
        ));
        for i in 0..2i32 {
            let actual_lane = *array::<f64, 2>::index(&mut Simd128::to_f64x2(&raw const actual), i as usize);
            check_double_result(x, x, expected, actual_lane, exact);
        }
    }
    let mut d: usize = 0;
    while d < rt::len(DOUBLE_NAN_TEST_ARRAY.p()) {
        'next: {
            let x = bit_cast::<usize, f64>((DOUBLE_NAN_TEST_ARRAY.p() as *const usize).add(d));
            if !platform_can_represent::<f64>(x) {
                break 'next;
            }
            // Extreme values have larger errors so skip them for approximation tests.
            if !exact && is_extreme_f64(x) {
                break 'next;
            }
            let expected: f64 = rt::known(expected_op)(x);
            if !platform_can_represent::<f64>(expected) {
                break 'next;
            }
            CommonWasmRunner::<i32, f64>::call(r as *mut CommonWasmRunner<i32, f64>, x);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..2i32 {
                let actual_lane = *array::<f64, 2>::index(&mut Simd128::to_f64x2(&raw const actual), i as usize);
                check_double_result(x, x, expected, actual_lane, exact);
            }
        }
        d += 1;
    }
}

pub unsafe fn run_f64x2_bin_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(f64, f64) -> f64>,
) {
    rt::object!(r = WasmRunnerF64I32_2::construct(execution_tier));
    // Global to hold output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test value, perform binop, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp2,
                EXPR_LOCAL_GET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 25] as *const u8,
            __size: 25,
        },
    );
    let range = ValueHelper::float64_vector();
    for x in rt::values(range.begin(), range.end()) {
        if !platform_can_represent::<f64>(x) {
            continue;
        }
        let range_2 = ValueHelper::float64_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            if !platform_can_represent::<f64>(x) {
                continue;
            }
            if should_skip_testing_constants_f64(opcode, x, y) {
                continue;
            }
            let expected: f64 = rt::known(expected_op)(x, y);
            if !platform_can_represent::<f64>(expected) {
                continue;
            }
            CommonWasmRunnerF64I32_2::call(r as *mut CommonWasmRunnerF64I32_2, x, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            for i in 0..2i32 {
                let actual_lane = *array::<f64, 2>::index(&mut Simd128::to_f64x2(&raw const actual), i as usize);
                // exact
                check_double_result(x, y, expected, actual_lane, true);
            }
        }
    }
    let mut d: usize = 0;
    while d < rt::len(DOUBLE_NAN_TEST_ARRAY.p()) {
        'next: {
            let x = bit_cast::<usize, f64>((DOUBLE_NAN_TEST_ARRAY.p() as *const usize).add(d));
            if !platform_can_represent::<f64>(x) {
                break 'next;
            }
            let mut j: usize = 0;
            while j < rt::len(DOUBLE_NAN_TEST_ARRAY.p()) {
                'next2: {
                    let y = bit_cast::<usize, f64>((DOUBLE_NAN_TEST_ARRAY.p() as *const usize).add(j));
                    let expected: f64 = rt::known(expected_op)(x, y);
                    if !platform_can_represent::<f64>(expected) {
                        break 'next2;
                    }
                    if should_skip_testing_constants_f64(opcode, x, y) {
                        break 'next2;
                    }
                    CommonWasmRunnerF64I32_2::call(r as *mut CommonWasmRunnerF64I32_2, x, y);
                    let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                        g,
                    ));
                    for i in 0..2i32 {
                        let actual_lane =
                            *array::<f64, 2>::index(&mut Simd128::to_f64x2(&raw const actual), i as usize);
                        // exact
                        check_double_result(x, y, expected, actual_lane, true);
                    }
                }
                j += 1;
            }
        }
        d += 1;
    }
}

pub unsafe fn run_f64x2_compare_op_test(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(f64, f64) -> isize>,
) {
    rt::object!(r = WasmRunnerF64I32_2::construct(execution_tier));
    // Set up global to hold mask output.
    let g =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_S128.to_value_type());
    // Build fn to splat test values, perform compare op, and write the result.
    let value1: u8 = 0;
    let value2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    // Make the lanes of each temp compare differently:
    // temp1 = y, x and temp2 = y, y.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                value1,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F64X2_REPLACE_LANE) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F64X2_REPLACE_LANE) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                1u8,
                EXPR_LOCAL_SET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                value2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(EXPR_F64X2_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_SET as u8,
                temp2,
                EXPR_LOCAL_GET as u8,
                temp1,
                EXPR_LOCAL_GET as u8,
                temp2,
                SIMD_PREFIX as u8,
                (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                EXPR_GLOBAL_SET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 35] as *const u8,
            __size: 35,
        },
    );
    let range = ValueHelper::float64_vector();
    for x in rt::values(range.begin(), range.end()) {
        if !platform_can_represent::<f64>(x) {
            continue;
        }
        let range_2 = ValueHelper::float64_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            if !platform_can_represent::<f64>(y) {
                continue;
            }
            let diff = x - y; // Model comparison as subtraction.
            if !platform_can_represent::<f64>(diff) {
                continue;
            }
            CommonWasmRunnerF64I32_2::call(r as *mut CommonWasmRunnerF64I32_2, x, y);
            let expected0: isize = rt::known(expected_op)(x, y);
            let expected1: isize = rt::known(expected_op)(y, y);
            let actual = WasmValue::to_s128(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                g,
            ));
            let _cmp = cmp_eq_impl_isize_isize(
                expected0,
                *array::<isize, 2>::index(&mut Simd128::to_i64x2(&raw const actual), 0),
            );
            rt::check!(_cmp, v8_fatal, c"expected0 == actual.to_i64x2()[0]");
            let _cmp = cmp_eq_impl_isize_isize(
                expected1,
                *array::<isize, 2>::index(&mut Simd128::to_i64x2(&raw const actual), 1),
            );
            rt::check!(_cmp, v8_fatal, c"expected1 == actual.to_i64x2()[1]");
        }
    }
}

pub unsafe fn run_i8x32_bin_op_revec_test<T: Copy>(opcode: WasmOpcode, expected_op: Option<unsafe fn(T, T) -> T>)
where
    TestingModuleBuilder: AddMemoryElems<T>,
    ValueHelper: GetVector<T>,
    T: CmpEqImpl<T>,
{
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunnerI32I32I32_2::construct(test_execution_tier::TURBOFAN));
    let memory = <TestingModuleBuilder as AddMemoryElems<T>>::add_memory_elems(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        96,
        AddressType::I32,
    );
    // Build fn perform binary operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = *a bin_op *b;
    //   *(c+1) = *(a+1) bin_op *(b+1);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_binop),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp1,
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp2,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    EXPR_LOCAL_GET as u8,
                    temp1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    EXPR_LOCAL_GET as u8,
                    temp2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 58] as *const u8,
                __size: 58,
            },
        );
    }
    let range = <ValueHelper as GetVector<T>>::get_vector();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = <ValueHelper as GetVector<T>>::get_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            for i in 0..16i32 {
                TestingModuleBuilder::write_memory::<T>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::write_memory::<T>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + 16) as isize),
                    x,
                );
                TestingModuleBuilder::write_memory::<T>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + 32) as isize),
                    y,
                );
                TestingModuleBuilder::write_memory::<T>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + 48) as isize),
                    y,
                );
            }
            CommonWasmRunnerI32I32I32_2::call(r as *mut CommonWasmRunnerI32I32I32_2, 0, 32, 64);
            let expected: T = rt::known(expected_op)(x, y);
            for i in 0..16i32 {
                let _cmp = <T as CmpEqImpl<T>>::cmp_eq_impl(expected, *memory.offset((i + 64) as isize));
                rt::check!(_cmp, v8_fatal, c"expected == memory[i + 64]");
                let _cmp = <T as CmpEqImpl<T>>::cmp_eq_impl(expected, *memory.offset((i + 80) as isize));
                rt::check!(_cmp, v8_fatal, c"expected == memory[i + 80]");
            }
        }
    }
}

pub unsafe fn run_i16x16_un_op_revec_test(opcode: WasmOpcode, expected_op: Option<unsafe fn(i16) -> i16>) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunnerI32I32::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<i16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        32,
        AddressType::I32,
    );
    // Build fn to load an I16x16 vector with test value, perform unop, and write
    // the result to another array.
    let param1: u8 = 0;
    let param2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_unary),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp1,
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp2,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    EXPR_LOCAL_GET as u8,
                    temp1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    EXPR_LOCAL_GET as u8,
                    temp2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 44] as *const u8,
                __size: 44,
            },
        );
    }
    let range = ValueHelper::int16_vector();
    for x in rt::values(range.begin(), range.end()) {
        TestingModuleBuilder::write_memory::<i16>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(1), x);
        TestingModuleBuilder::write_memory::<i16>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(10), x);
        CommonWasmRunnerI32I32::call(r as *mut CommonWasmRunnerI32I32, 0, 32);
        let expected: i16 = rt::known(expected_op)(x);
        let _cmp = cmp_eq_impl_i16(expected, *memory.add(17));
        rt::check!(_cmp, v8_fatal, c"expected == memory[17]");
        let _cmp = cmp_eq_impl_i16(expected, *memory.add(26));
        rt::check!(_cmp, v8_fatal, c"expected == memory[26]");
    }
}

pub unsafe fn run_i16x16_bin_op_revec_test<T: Copy>(opcode: WasmOpcode, expected_op: Option<unsafe fn(T, T) -> T>)
where
    ValueHelper: GetVector<T>,
    T: CmpEqImpl<T>,
{
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunnerI32I32I32_2::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<T>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        48,
        AddressType::I32,
    );
    // Build fn perform binary operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = *a bin_op *b;
    //   *(c+1) = *(a+1) bin_op *(b+1);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_binop),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp1,
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp2,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    EXPR_LOCAL_GET as u8,
                    temp1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    EXPR_LOCAL_GET as u8,
                    temp2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 58] as *const u8,
                __size: 58,
            },
        );
    }
    let range = <ValueHelper as GetVector<T>>::get_vector();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = <ValueHelper as GetVector<T>>::get_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            for i in 0..8i32 {
                TestingModuleBuilder::write_memory::<T>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::write_memory::<T>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + 8) as isize),
                    x,
                );
                TestingModuleBuilder::write_memory::<T>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + 16) as isize),
                    y,
                );
                TestingModuleBuilder::write_memory::<T>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + 24) as isize),
                    y,
                );
            }
            CommonWasmRunnerI32I32I32_2::call(r as *mut CommonWasmRunnerI32I32I32_2, 0, 32, 64);
            let expected: T = rt::known(expected_op)(x, y);
            for i in 0..8i32 {
                let _cmp = <T as CmpEqImpl<T>>::cmp_eq_impl(expected, *memory.offset((i + 32) as isize));
                rt::check!(_cmp, v8_fatal, c"expected == memory[i + 32]");
                let _cmp = <T as CmpEqImpl<T>>::cmp_eq_impl(expected, *memory.offset((i + 40) as isize));
                rt::check!(_cmp, v8_fatal, c"expected == memory[i + 40]");
            }
        }
    }
}

pub unsafe fn run_i16x16_shift_op_revec_test(opcode: WasmOpcode, expected_op: Option<unsafe fn(i16, i32) -> i16>) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    let mut shift: i32 = 1;
    while shift <= 8 {
        {
            rt::object!(r = WasmRunnerI32I32::construct(test_execution_tier::TURBOFAN));
            let memory = TestingModuleBuilder::add_memory_elems::<i16>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                34,
                AddressType::I32,
            );
            // Build fn to load an I16x16 vector with test value, shift using an
            // immediate and a value loaded from memory. Write the result to another
            // array.
            let param1: u8 = 0;
            let param2: u8 = 1;
            let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_I32.to_value_type());
            let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
            let temp3 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
            let offset: u8 = 16;
            {
                rt::local!(ts_scope, TSSimd256VerifyScope);
                {
                    rt::temp!(t, function_3<*const Graph>);
                    TSSimd256VerifyScope::construct(
                        ts_scope,
                        WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                        {
                            <function_3<*const Graph>>::construct(
                                t.p(),
                                Some(TSSimd256VerifyScope::verify_have_opcode_simd256_shift),
                            );
                            t.live()
                        },
                        ExpectedResult::Pass,
                    );
                }
                let _ts_scope = rt::guard(ts_scope);
                WasmRunnerBase::build(
                    r as *mut WasmRunnerBase,
                    initializer_list::<u8> {
                        __begin: &[
                            EXPR_LOCAL_GET as u8,
                            param1,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1))
                                | 0x80,
                            ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            0u8,
                            EXPR_I32_CONST as u8,
                            ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((shift >> 28) & ((1 << 7) - 1)) as u8,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                            ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            EXPR_LOCAL_SET as u8,
                            temp2,
                            EXPR_LOCAL_GET as u8,
                            param1,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1))
                                | 0x80,
                            ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            offset,
                            EXPR_I32_CONST as u8,
                            ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((shift >> 28) & ((1 << 7) - 1)) as u8,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                            ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            EXPR_LOCAL_SET as u8,
                            temp3,
                            EXPR_I32_CONST as u8,
                            (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                            (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                            load_store_opcode_of(MachineType::Int32(), false) as u8,
                            0u8,
                            0u8,
                            EXPR_LOCAL_SET as u8,
                            temp1,
                            EXPR_LOCAL_GET as u8,
                            param2,
                            EXPR_LOCAL_GET as u8,
                            temp2,
                            EXPR_LOCAL_GET as u8,
                            temp1,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                            ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1))
                                | 0x80,
                            ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            0u8,
                            EXPR_LOCAL_GET as u8,
                            param2,
                            EXPR_LOCAL_GET as u8,
                            temp3,
                            EXPR_LOCAL_GET as u8,
                            temp1,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                            ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1))
                                | 0x80,
                            ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            offset,
                            EXPR_I32_CONST as u8,
                            1 & (1u8 << 7).wrapping_sub(1),
                        ] as *const [u8; 77] as *const u8,
                        __size: 77,
                    },
                );
            }
            TestingModuleBuilder::write_memory::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(32) as *mut i32,
                shift,
            );
            let range = ValueHelper::int16_vector();
            for x in rt::values(range.begin(), range.end()) {
                TestingModuleBuilder::write_memory::<i16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(1),
                    x,
                );
                TestingModuleBuilder::write_memory::<i16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(10),
                    x,
                );
                CommonWasmRunnerI32I32::call(r as *mut CommonWasmRunnerI32I32, 0, 32);
                // Shift twice
                let expected: i16 = rt::known(expected_op)(rt::known(expected_op)(x, shift), shift);
                let _cmp = cmp_eq_impl_i16(expected, *memory.add(17));
                rt::check!(_cmp, v8_fatal, c"expected == memory[17]");
                let _cmp = cmp_eq_impl_i16(expected, *memory.add(26));
                rt::check!(_cmp, v8_fatal, c"expected == memory[26]");
            }
        }
        shift += 1;
    }
}

pub unsafe fn run_i32x8_un_op_revec_test(opcode: WasmOpcode, expected_op: Option<unsafe fn(i32) -> i32>) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunnerI32I32::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<i32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        16,
        AddressType::I32,
    );
    // Build fn to load an I32x8 vector with test value, perform unop, and write
    // the result to another array.
    let param1: u8 = 0;
    let param2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_unary),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp1,
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp2,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    EXPR_LOCAL_GET as u8,
                    temp1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    EXPR_LOCAL_GET as u8,
                    temp2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 44] as *const u8,
                __size: 44,
            },
        );
    }
    let range = ValueHelper::int32_vector();
    for x in rt::values(range.begin(), range.end()) {
        TestingModuleBuilder::write_memory::<i32>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(1), x);
        TestingModuleBuilder::write_memory::<i32>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(6), x);
        CommonWasmRunnerI32I32::call(r as *mut CommonWasmRunnerI32I32, 0, 32);
        let expected: i32 = rt::known(expected_op)(x);
        check_eq!(expected, *memory.add(9), c"expected == memory[9]");
        check_eq!(expected, *memory.add(14), c"expected == memory[14]");
    }
}

pub unsafe fn run_i32x8_bin_op_revec_test<T: Copy>(opcode: WasmOpcode, expected_op: Option<unsafe fn(T, T) -> T>)
where
    ValueHelper: GetVector<T>,
    T: CmpEqImpl<T>,
{
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunnerI32I32I32_2::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<T>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        24,
        AddressType::I32,
    );
    // Build fn perform binary operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = *a bin_op *b;
    //   *(c+1) = *(a+1) bin_op *(b+1);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_binop),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp1,
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp2,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    EXPR_LOCAL_GET as u8,
                    temp1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    EXPR_LOCAL_GET as u8,
                    temp2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 58] as *const u8,
                __size: 58,
            },
        );
    }
    let range = <ValueHelper as GetVector<T>>::get_vector();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = <ValueHelper as GetVector<T>>::get_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            for i in 0..4i32 {
                TestingModuleBuilder::write_memory::<T>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::write_memory::<T>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + 4) as isize),
                    x,
                );
                TestingModuleBuilder::write_memory::<T>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + 8) as isize),
                    y,
                );
                TestingModuleBuilder::write_memory::<T>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + 12) as isize),
                    y,
                );
            }
            CommonWasmRunnerI32I32I32_2::call(r as *mut CommonWasmRunnerI32I32I32_2, 0, 32, 64);
            let expected: T = rt::known(expected_op)(x, y);
            for i in 0..4i32 {
                let _cmp = <T as CmpEqImpl<T>>::cmp_eq_impl(expected, *memory.offset((i + 16) as isize));
                rt::check!(_cmp, v8_fatal, c"expected == memory[i + 16]");
                let _cmp = <T as CmpEqImpl<T>>::cmp_eq_impl(expected, *memory.offset((i + 20) as isize));
                rt::check!(_cmp, v8_fatal, c"expected == memory[i + 20]");
            }
        }
    }
}

pub unsafe fn run_i32x8_shift_op_revec_test(opcode: WasmOpcode, expected_op: Option<unsafe fn(i32, i32) -> i32>) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    let mut shift: i32 = 1;
    while shift <= 16 {
        {
            rt::object!(r = WasmRunnerI32I32::construct(test_execution_tier::TURBOFAN));
            let memory = TestingModuleBuilder::add_memory_elems::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                17,
                AddressType::I32,
            );
            // Build fn to load an I32x8 vector with test value, shift using an
            // immediate and a value loaded from memory. Write the result to another
            // array.
            let param1: u8 = 0;
            let param2: u8 = 1;
            let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_I32.to_value_type());
            let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
            let temp3 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
            let offset: u8 = 16;
            {
                rt::local!(ts_scope, TSSimd256VerifyScope);
                {
                    rt::temp!(t, function_3<*const Graph>);
                    TSSimd256VerifyScope::construct(
                        ts_scope,
                        WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                        {
                            <function_3<*const Graph>>::construct(
                                t.p(),
                                Some(TSSimd256VerifyScope::verify_have_opcode_simd256_shift),
                            );
                            t.live()
                        },
                        ExpectedResult::Pass,
                    );
                }
                let _ts_scope = rt::guard(ts_scope);
                WasmRunnerBase::build(
                    r as *mut WasmRunnerBase,
                    initializer_list::<u8> {
                        __begin: &[
                            EXPR_LOCAL_GET as u8,
                            param1,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1))
                                | 0x80,
                            ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            0u8,
                            EXPR_I32_CONST as u8,
                            ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((shift >> 28) & ((1 << 7) - 1)) as u8,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                            ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            EXPR_LOCAL_SET as u8,
                            temp2,
                            EXPR_LOCAL_GET as u8,
                            param1,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1))
                                | 0x80,
                            ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            offset,
                            EXPR_I32_CONST as u8,
                            ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((shift >> 28) & ((1 << 7) - 1)) as u8,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                            ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            EXPR_LOCAL_SET as u8,
                            temp3,
                            EXPR_I32_CONST as u8,
                            (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                            (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                            load_store_opcode_of(MachineType::Int32(), false) as u8,
                            0u8,
                            0u8,
                            EXPR_LOCAL_SET as u8,
                            temp1,
                            EXPR_LOCAL_GET as u8,
                            param2,
                            EXPR_LOCAL_GET as u8,
                            temp2,
                            EXPR_LOCAL_GET as u8,
                            temp1,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                            ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1))
                                | 0x80,
                            ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            0u8,
                            EXPR_LOCAL_GET as u8,
                            param2,
                            EXPR_LOCAL_GET as u8,
                            temp3,
                            EXPR_LOCAL_GET as u8,
                            temp1,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                            ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1))
                                | 0x80,
                            ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            offset,
                            EXPR_I32_CONST as u8,
                            1 & (1u8 << 7).wrapping_sub(1),
                        ] as *const [u8; 77] as *const u8,
                        __size: 77,
                    },
                );
            }
            TestingModuleBuilder::write_memory::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(16),
                shift,
            );
            let range = ValueHelper::int32_vector();
            for x in rt::values(range.begin(), range.end()) {
                TestingModuleBuilder::write_memory::<i32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(1),
                    x,
                );
                TestingModuleBuilder::write_memory::<i32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(6),
                    x,
                );
                CommonWasmRunnerI32I32::call(r as *mut CommonWasmRunnerI32I32, 0, 32);
                // Shift twice
                let expected: i32 = rt::known(expected_op)(rt::known(expected_op)(x, shift), shift);
                check_eq!(expected, *memory.add(9), c"expected == memory[9]");
                check_eq!(expected, *memory.add(14), c"expected == memory[14]");
            }
        }
        shift += 1;
    }
}

pub unsafe fn run_i64x4_bin_op_revec_test(opcode: WasmOpcode, expected_op: Option<unsafe fn(isize, isize) -> isize>) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunnerI32I32I32_2::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        12,
        AddressType::I32,
    );
    // Build fn perform binary operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = *a bin_op *b;
    //   *(c+1) = *(a+1) bin_op *(b+1);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_binop),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp1,
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp2,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    EXPR_LOCAL_GET as u8,
                    temp1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    EXPR_LOCAL_GET as u8,
                    temp2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 58] as *const u8,
                __size: 58,
            },
        );
    }
    let range = ValueHelper::int64_vector();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            for i in 0..2i32 {
                TestingModuleBuilder::write_memory::<isize>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::write_memory::<isize>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + 2) as isize),
                    x,
                );
                TestingModuleBuilder::write_memory::<isize>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + 4) as isize),
                    y,
                );
                TestingModuleBuilder::write_memory::<isize>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + 6) as isize),
                    y,
                );
            }
            CommonWasmRunnerI32I32I32_2::call(r as *mut CommonWasmRunnerI32I32I32_2, 0, 32, 64);
            let expected: isize = rt::known(expected_op)(x, y);
            for i in 0..2i32 {
                let _cmp = cmp_eq_impl_isize_isize(expected, *memory.offset((i + 8) as isize));
                rt::check!(_cmp, v8_fatal, c"expected == memory[i + 8]");
                let _cmp = cmp_eq_impl_isize_isize(expected, *memory.offset((i + 10) as isize));
                rt::check!(_cmp, v8_fatal, c"expected == memory[i + 10]");
            }
        }
    }
}

pub unsafe fn run_i64x4_shift_op_revec_test(opcode: WasmOpcode, expected_op: Option<unsafe fn(isize, i32) -> isize>) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    let mut shift: i32 = 1;
    while shift <= 32 {
        {
            rt::object!(r = WasmRunnerI32I32::construct(test_execution_tier::TURBOFAN));
            let memory = TestingModuleBuilder::add_memory_elems::<isize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                9,
                AddressType::I32,
            );
            // Build fn to load an I64x4 vector with test value, shift using an
            // immediate and a value loaded from memory. Write the result to another
            // array.
            let param1: u8 = 0;
            let param2: u8 = 1;
            let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_I32.to_value_type());
            let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
            let temp3 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
            let offset: u8 = 16;
            {
                rt::local!(ts_scope, TSSimd256VerifyScope);
                {
                    rt::temp!(t, function_3<*const Graph>);
                    TSSimd256VerifyScope::construct(
                        ts_scope,
                        WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                        {
                            <function_3<*const Graph>>::construct(
                                t.p(),
                                Some(TSSimd256VerifyScope::verify_have_opcode_simd256_shift),
                            );
                            t.live()
                        },
                        ExpectedResult::Pass,
                    );
                }
                let _ts_scope = rt::guard(ts_scope);
                WasmRunnerBase::build(
                    r as *mut WasmRunnerBase,
                    initializer_list::<u8> {
                        __begin: &[
                            EXPR_LOCAL_GET as u8,
                            param1,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1))
                                | 0x80,
                            ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            0u8,
                            EXPR_I32_CONST as u8,
                            ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((shift >> 28) & ((1 << 7) - 1)) as u8,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                            ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            EXPR_LOCAL_SET as u8,
                            temp2,
                            EXPR_LOCAL_GET as u8,
                            param1,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1))
                                | 0x80,
                            ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            offset,
                            EXPR_I32_CONST as u8,
                            ((shift & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((shift >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((shift >> 28) & ((1 << 7) - 1)) as u8,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                            ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            EXPR_LOCAL_SET as u8,
                            temp3,
                            EXPR_I32_CONST as u8,
                            (64 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                            (((64i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((64i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                            (((64i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                            ((64i32 >> 28) & ((1 << 7) - 1)) as u8,
                            load_store_opcode_of(MachineType::Int32(), false) as u8,
                            0u8,
                            0u8,
                            EXPR_LOCAL_SET as u8,
                            temp1,
                            EXPR_LOCAL_GET as u8,
                            param2,
                            EXPR_LOCAL_GET as u8,
                            temp2,
                            EXPR_LOCAL_GET as u8,
                            temp1,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                            ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1))
                                | 0x80,
                            ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            0u8,
                            EXPR_LOCAL_GET as u8,
                            param2,
                            EXPR_LOCAL_GET as u8,
                            temp3,
                            EXPR_LOCAL_GET as u8,
                            temp1,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                            ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            SIMD_PREFIX as u8,
                            (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1))
                                | 0x80,
                            ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                            0u8,
                            offset,
                            EXPR_I32_CONST as u8,
                            1 & (1u8 << 7).wrapping_sub(1),
                        ] as *const [u8; 77] as *const u8,
                        __size: 77,
                    },
                );
            }
            TestingModuleBuilder::write_memory::<i32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(8) as *mut i32,
                shift,
            );
            let range = ValueHelper::int64_vector();
            for x in rt::values(range.begin(), range.end()) {
                TestingModuleBuilder::write_memory::<isize>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                    x,
                );
                TestingModuleBuilder::write_memory::<isize>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(3),
                    x,
                );
                CommonWasmRunnerI32I32::call(r as *mut CommonWasmRunnerI32I32, 0, 32);
                // Shift twice
                let expected: isize = rt::known(expected_op)(rt::known(expected_op)(x, shift), shift);
                let _cmp = cmp_eq_impl_isize_isize(expected, *memory.add(4));
                rt::check!(_cmp, v8_fatal, c"expected == memory[4]");
                let _cmp = cmp_eq_impl_isize_isize(expected, *memory.add(7));
                rt::check!(_cmp, v8_fatal, c"expected == memory[7]");
            }
        }
        shift += 1;
    }
}

pub unsafe fn run_f32x8_un_op_revec_test(opcode: WasmOpcode, expected_op: Option<unsafe fn(f32) -> f32>) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunnerI32I32::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<f32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        16,
        AddressType::I32,
    );
    // Build fn to load a F32x8 vector with test value, perform unop, and write
    // the result to another array.
    let param1: u8 = 0;
    let param2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_unary),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp1,
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp2,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    EXPR_LOCAL_GET as u8,
                    temp1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    EXPR_LOCAL_GET as u8,
                    temp2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 44] as *const u8,
                __size: 44,
            },
        );
    }
    let range = ValueHelper::float32_vector();
    for x in rt::values(range.begin(), range.end()) {
        if !platform_can_represent::<f32>(x) {
            continue;
        }
        let expected: f32 = rt::known(expected_op)(x);
        if !platform_can_represent::<f32>(expected) {
            continue;
        }
        TestingModuleBuilder::write_memory::<f32>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(1), x);
        TestingModuleBuilder::write_memory::<f32>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(6), x);
        CommonWasmRunnerI32I32::call(r as *mut CommonWasmRunnerI32I32, 0, 32);
        check_float_result(x, x, expected, *memory.add(9), true);
        check_float_result(x, x, expected, *memory.add(14), true);
    }
    let mut f: usize = 0;
    while f < rt::len(NAN_TEST_ARRAY.p()) {
        'next: {
            let x = bit_cast::<u32, f32>((NAN_TEST_ARRAY.p() as *const u32).add(f));
            if !platform_can_represent::<f32>(x) {
                break 'next;
            }
            let expected: f32 = rt::known(expected_op)(x);
            if !platform_can_represent::<f32>(expected) {
                break 'next;
            }
            TestingModuleBuilder::write_memory::<f32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(1),
                x,
            );
            TestingModuleBuilder::write_memory::<f32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(6),
                x,
            );
            CommonWasmRunnerI32I32::call(r as *mut CommonWasmRunnerI32I32, 0, 32);
            check_float_result(x, x, expected, *memory.add(9), true);
            check_float_result(x, x, expected, *memory.add(14), true);
        }
        f += 1;
    }
}

pub unsafe fn run_f32x8_bin_op_revec_test(opcode: WasmOpcode, expected_op: Option<unsafe fn(f32, f32) -> f32>) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunnerI32I32I32_2::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<f32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        24,
        AddressType::I32,
    );
    // Build fn perform binary operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = *a bin_op *b;
    //   *(c+1) = *(a+1) bin_op *(b+1);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_binop),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp1,
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp2,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    EXPR_LOCAL_GET as u8,
                    temp1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    EXPR_LOCAL_GET as u8,
                    temp2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 58] as *const u8,
                __size: 58,
            },
        );
    }
    let range = ValueHelper::float32_vector();
    for x in rt::values(range.begin(), range.end()) {
        if !platform_can_represent::<f32>(x) {
            continue;
        }
        let range_2 = ValueHelper::float32_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            if !platform_can_represent::<f32>(y) {
                continue;
            }
            if should_skip_testing_constants_f32(opcode, x, y) {
                continue;
            }
            let expected: f32 = rt::known(expected_op)(x, y);
            if !platform_can_represent::<f32>(expected) {
                continue;
            }
            for i in 0..4i32 {
                TestingModuleBuilder::write_memory::<f32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::write_memory::<f32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + 4) as isize),
                    x,
                );
                TestingModuleBuilder::write_memory::<f32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + 8) as isize),
                    y,
                );
                TestingModuleBuilder::write_memory::<f32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + 12) as isize),
                    y,
                );
            }
            CommonWasmRunnerI32I32I32_2::call(r as *mut CommonWasmRunnerI32I32I32_2, 0, 32, 64);
            for i in 0..4i32 {
                // exact
                check_float_result(x, y, expected, *memory.offset((i + 16) as isize), true);
                // exact
                check_float_result(x, y, expected, *memory.offset((i + 20) as isize), true);
            }
        }
    }
    let mut f: usize = 0;
    while f < rt::len(NAN_TEST_ARRAY.p()) {
        'next: {
            let x = bit_cast::<u32, f32>((NAN_TEST_ARRAY.p() as *const u32).add(f));
            if !platform_can_represent::<f32>(x) {
                break 'next;
            }
            let mut j: usize = 0;
            while j < rt::len(NAN_TEST_ARRAY.p()) {
                'next2: {
                    let y = bit_cast::<u32, f32>((NAN_TEST_ARRAY.p() as *const u32).add(j));
                    if !platform_can_represent::<f32>(y) {
                        break 'next2;
                    }
                    if should_skip_testing_constants_f32(opcode, x, y) {
                        break 'next2;
                    }
                    let expected: f32 = rt::known(expected_op)(x, y);
                    if !platform_can_represent::<f32>(expected) {
                        break 'next2;
                    }
                    for i in 0..4i32 {
                        TestingModuleBuilder::write_memory::<f32>(
                            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                            memory.offset(i as isize),
                            x,
                        );
                        TestingModuleBuilder::write_memory::<f32>(
                            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                            memory.offset((i + 4) as isize),
                            x,
                        );
                        TestingModuleBuilder::write_memory::<f32>(
                            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                            memory.offset((i + 8) as isize),
                            y,
                        );
                        TestingModuleBuilder::write_memory::<f32>(
                            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                            memory.offset((i + 12) as isize),
                            y,
                        );
                    }
                    CommonWasmRunnerI32I32I32_2::call(r as *mut CommonWasmRunnerI32I32I32_2, 0, 32, 64);
                    for i in 0..4i32 {
                        // exact
                        check_float_result(x, y, expected, *memory.offset((i + 16) as isize), true);
                        // exact
                        check_float_result(x, y, expected, *memory.offset((i + 20) as isize), true);
                    }
                }
                j += 1;
            }
        }
        f += 1;
    }
}

pub unsafe fn run_f32x8_compare_op_revec_test(opcode: WasmOpcode, expected_op: Option<unsafe fn(f32, f32) -> f32>) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunnerI32I32I32_2::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<f32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        24,
        AddressType::I32,
    );
    // Build fn perform compare operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = cmp(*a, *b);
    //   *(c+1) = cmp(*(a+1), *(b+1));
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_binop),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp1,
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp2,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    EXPR_LOCAL_GET as u8,
                    temp1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    EXPR_LOCAL_GET as u8,
                    temp2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 58] as *const u8,
                __size: 58,
            },
        );
    }
    let range = ValueHelper::float32_vector();
    for x in rt::values(range.begin(), range.end()) {
        if !platform_can_represent::<f32>(x) {
            continue;
        }
        let range_2 = ValueHelper::float32_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            if !platform_can_represent::<f32>(y) {
                continue;
            }
            let diff = x - y; // Model comparison as subtraction.
            if !platform_can_represent::<f32>(diff) {
                continue;
            }
            let expected: i32 = rt::f32_to_i32(rt::known(expected_op)(x, y));
            for i in 0..8i32 {
                TestingModuleBuilder::write_memory::<f32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::write_memory::<f32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + 8) as isize),
                    y,
                );
            }
            CommonWasmRunnerI32I32I32_2::call(r as *mut CommonWasmRunnerI32I32I32_2, 0, 32, 64);
            let output = memory.add(16) as *mut i32;
            for i in 0..8i32 {
                check_eq!(expected, *output.offset(i as isize), c"expected == output[i]");
            }
        }
    }
}

pub unsafe fn run_f64x4_un_op_revec_test(opcode: WasmOpcode, expected_op: Option<unsafe fn(f64) -> f64>) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunnerI32I32::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<f64>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        8,
        AddressType::I32,
    );
    // Build fn to load a F64x4 vector with test value, perform unop, and write
    // the result to another array.
    let param1: u8 = 0;
    let param2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_unary),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp1,
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp2,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    EXPR_LOCAL_GET as u8,
                    temp1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    EXPR_LOCAL_GET as u8,
                    temp2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 44] as *const u8,
                __size: 44,
            },
        );
    }
    let range = ValueHelper::float64_vector();
    for x in rt::values(range.begin(), range.end()) {
        if !platform_can_represent::<f64>(x) {
            continue;
        }
        let expected: f64 = rt::known(expected_op)(x);
        if !platform_can_represent::<f64>(expected) {
            continue;
        }
        TestingModuleBuilder::write_memory::<f64>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0), x);
        TestingModuleBuilder::write_memory::<f64>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(3), x);
        CommonWasmRunnerI32I32::call(r as *mut CommonWasmRunnerI32I32, 0, 32);
        check_double_result(x, x, expected, *memory.add(4), true);
        check_double_result(x, x, expected, *memory.add(7), true);
    }
    let mut d: usize = 0;
    while d < rt::len(DOUBLE_NAN_TEST_ARRAY.p()) {
        'next: {
            let x = bit_cast::<usize, f64>((DOUBLE_NAN_TEST_ARRAY.p() as *const usize).add(d));
            if !platform_can_represent::<f64>(x) {
                break 'next;
            }
            let expected: f64 = rt::known(expected_op)(x);
            if !platform_can_represent::<f64>(expected) {
                break 'next;
            }
            TestingModuleBuilder::write_memory::<f64>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                x,
            );
            TestingModuleBuilder::write_memory::<f64>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(3),
                x,
            );
            CommonWasmRunnerI32I32::call(r as *mut CommonWasmRunnerI32I32, 0, 32);
            check_double_result(x, x, expected, *memory.add(4), true);
            check_double_result(x, x, expected, *memory.add(7), true);
        }
        d += 1;
    }
}

pub unsafe fn run_f64x4_bin_op_revec_test(opcode: WasmOpcode, expected_op: Option<unsafe fn(f64, f64) -> f64>) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunnerI32I32I32_2::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<f64>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        12,
        AddressType::I32,
    );
    // Build fn perform binary operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = *a bin_op *b;
    //   *(c+1) = *(a+1) bin_op *(b+1);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_binop),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp1,
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp2,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    EXPR_LOCAL_GET as u8,
                    temp1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    EXPR_LOCAL_GET as u8,
                    temp2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 58] as *const u8,
                __size: 58,
            },
        );
    }
    let range = ValueHelper::float64_vector();
    for x in rt::values(range.begin(), range.end()) {
        if !platform_can_represent::<f64>(x) {
            continue;
        }
        let range_2 = ValueHelper::float64_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            if !platform_can_represent::<f64>(y) {
                continue;
            }
            if should_skip_testing_constants_f64(opcode, x, y) {
                continue;
            }
            let expected: f64 = rt::known(expected_op)(x, y);
            if !platform_can_represent::<f64>(expected) {
                continue;
            }
            for i in 0..2i32 {
                TestingModuleBuilder::write_memory::<f64>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::write_memory::<f64>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + 2) as isize),
                    x,
                );
                TestingModuleBuilder::write_memory::<f64>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + 4) as isize),
                    y,
                );
                TestingModuleBuilder::write_memory::<f64>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + 6) as isize),
                    y,
                );
            }
            CommonWasmRunnerI32I32I32_2::call(r as *mut CommonWasmRunnerI32I32I32_2, 0, 32, 64);
            for i in 0..2i32 {
                // exact
                check_double_result(x, y, expected, *memory.offset((i + 8) as isize), true);
                // exact
                check_double_result(x, y, expected, *memory.offset((i + 10) as isize), true);
            }
        }
    }
    let mut f: usize = 0;
    while f < rt::len(DOUBLE_NAN_TEST_ARRAY.p()) {
        'next: {
            let x = bit_cast::<usize, f64>((DOUBLE_NAN_TEST_ARRAY.p() as *const usize).add(f));
            if !platform_can_represent::<f64>(x) {
                break 'next;
            }
            let mut j: usize = 0;
            while j < rt::len(DOUBLE_NAN_TEST_ARRAY.p()) {
                'next2: {
                    let y = bit_cast::<usize, f64>((DOUBLE_NAN_TEST_ARRAY.p() as *const usize).add(j));
                    if !platform_can_represent::<f64>(y) {
                        break 'next2;
                    }
                    if should_skip_testing_constants_f64(opcode, x, y) {
                        break 'next2;
                    }
                    let expected: f64 = rt::known(expected_op)(x, y);
                    if !platform_can_represent::<f64>(expected) {
                        break 'next2;
                    }
                    for i in 0..2i32 {
                        TestingModuleBuilder::write_memory::<f64>(
                            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                            memory.offset(i as isize),
                            x,
                        );
                        TestingModuleBuilder::write_memory::<f64>(
                            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                            memory.offset((i + 2) as isize),
                            x,
                        );
                        TestingModuleBuilder::write_memory::<f64>(
                            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                            memory.offset((i + 4) as isize),
                            y,
                        );
                        TestingModuleBuilder::write_memory::<f64>(
                            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                            memory.offset((i + 6) as isize),
                            y,
                        );
                    }
                    CommonWasmRunnerI32I32I32_2::call(r as *mut CommonWasmRunnerI32I32I32_2, 0, 32, 64);
                    for i in 0..2i32 {
                        // exact
                        check_double_result(x, y, expected, *memory.offset((i + 8) as isize), true);
                        // exact
                        check_double_result(x, y, expected, *memory.offset((i + 10) as isize), true);
                    }
                }
                j += 1;
            }
        }
        f += 1;
    }
}

pub unsafe fn run_f64x4_compare_op_revec_test(opcode: WasmOpcode, expected_op: Option<unsafe fn(f64, f64) -> f64>) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunnerI32I32I32_2::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<f64>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        12,
        AddressType::I32,
    );
    // Build fn perform compare operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = cmp(*a, *b);
    //   *(c+1) = cmp(*(a+1), *(b+1));
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_binop),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp1,
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp2,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    EXPR_LOCAL_GET as u8,
                    temp1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    EXPR_LOCAL_GET as u8,
                    temp2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 58] as *const u8,
                __size: 58,
            },
        );
    }
    let range = ValueHelper::float64_vector();
    for x in rt::values(range.begin(), range.end()) {
        if !platform_can_represent::<f64>(x) {
            continue;
        }
        let range_2 = ValueHelper::float64_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            if !platform_can_represent::<f64>(y) {
                continue;
            }
            let diff = x - y; // Model comparison as subtraction.
            if !platform_can_represent::<f64>(diff) {
                continue;
            }
            for i in 0..4i32 {
                TestingModuleBuilder::write_memory::<f64>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::write_memory::<f64>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + 4) as isize),
                    y,
                );
            }
            CommonWasmRunnerI32I32I32_2::call(r as *mut CommonWasmRunnerI32I32I32_2, 0, 32, 64);
            let expected: f64 = rt::known(expected_op)(x, y);
            let output = memory.add(8) as *mut isize;
            for i in 0..4i32 {
                let _cmp = cmp_eq_impl_isize_f64(expected, *output.offset(i as isize));
                rt::check!(_cmp, v8_fatal, c"expected == output[i]");
            }
        }
    }
}

pub unsafe fn run_i8x32_un_op_revec_test(opcode: WasmOpcode, expected_op: Option<unsafe fn(i8) -> i8>) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunnerI32I32::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<i8>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        64,
        AddressType::I32,
    );
    // Build fn to load an I8x32 vector with test value, perform unop, and write
    // the result to another array.
    let param1: u8 = 0;
    let param2: u8 = 1;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_unary),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp1,
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp2,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    EXPR_LOCAL_GET as u8,
                    temp1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    EXPR_LOCAL_GET as u8,
                    temp2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 44] as *const u8,
                __size: 44,
            },
        );
    }
    let range = ValueHelper::int8_vector();
    for x in rt::values(range.begin(), range.end()) {
        TestingModuleBuilder::write_memory::<i8>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(1), x);
        TestingModuleBuilder::write_memory::<i8>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(18), x);
        CommonWasmRunnerI32I32::call(r as *mut CommonWasmRunnerI32I32, 0, 32);
        let expected: i8 = rt::known(expected_op)(x);
        let _cmp = cmp_eq_impl_i8_i8(expected, *memory.add(33));
        rt::check!(_cmp, v8_fatal, c"expected == memory[33]");
        let _cmp = cmp_eq_impl_i8_i8(expected, *memory.add(50));
        rt::check!(_cmp, v8_fatal, c"expected == memory[50]");
    }
}

pub unsafe fn run_i32x8_convert_f32x8_revec_test_i32(
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(f64, bool) -> i32>,
) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunner::<i32, f32>::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<i32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        8,
        AddressType::I32,
    );
    let param1: u8 = 0;
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_unary),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 32] as *const u8,
                __size: 32,
            },
        );
    }
    let is_unsigned = false;
    let range = ValueHelper::float32_vector();
    for x in rt::values(range.begin(), range.end()) {
        if !platform_can_represent::<f32>(x) {
            continue;
        }
        check_eq!(1, CommonWasmRunner::<i32, f32>::call(r as *mut CommonWasmRunner<i32, f32>, x), c"1 == r.Call(x)");
        let expected_value: i32 = rt::known(expected_op)(x as f64, is_unsigned);
        for i in 0..8i32 {
            check_eq!(expected_value, *memory.offset(i as isize), c"expected_value == memory[i]");
        }
    }
}

pub unsafe fn run_i32x8_convert_f32x8_revec_test_u32(
    opcode: WasmOpcode,
    expected_op: Option<unsafe fn(f64, bool) -> i32>,
) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunner::<i32, f32>::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        8,
        AddressType::I32,
    );
    let param1: u8 = 0;
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_unary),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_F32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 32] as *const u8,
                __size: 32,
            },
        );
    }
    let is_unsigned = true;
    let range = ValueHelper::float32_vector();
    for x in rt::values(range.begin(), range.end()) {
        if !platform_can_represent::<f32>(x) {
            continue;
        }
        check_eq!(1, CommonWasmRunner::<i32, f32>::call(r as *mut CommonWasmRunner<i32, f32>, x), c"1 == r.Call(x)");
        let expected_value = rt::known(expected_op)(x as f64, is_unsigned) as u32;
        for i in 0..8i32 {
            check_eq_2!(expected_value, *memory.offset(i as isize), c"expected_value == memory[i]");
        }
    }
}

pub unsafe fn run_f32x8_convert_i32x8_revec_test<const N: bool>(opcode: WasmOpcode) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunner::<i32, i32>::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<f32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        8,
        AddressType::I32,
    );
    let param1: u8 = 0;
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_unary),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_I32X4_SPLAT) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 32] as *const u8,
                __size: 32,
            },
        );
    }
    let is_unsigned = N;
    let range = ValueHelper::int32_vector();
    for x in rt::values(range.begin(), range.end()) {
        check_eq!(1, CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, x), c"1 == r.Call(x)");
        let expected_value: f32 = if is_unsigned { x as u32 as f32 } else { x as f32 };
        for i in 0..8i32 {
            let _cmp = cmp_eq_impl_f32(expected_value, *memory.offset(i as isize));
            rt::check!(_cmp, v8_fatal, c"expected_value == memory[i]");
        }
    }
}

pub unsafe fn run_int_extension_revec_test_i32(opcode_low: WasmOpcode, opcode_high: WasmOpcode, splat_op: WasmOpcode) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunner::<i32, i32>::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (64 / size_of::<isize>()) as u32,
        AddressType::I32,
    );
    let param1: u8 = 0;
    let temp = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_unary),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(splat_op) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(splat_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_low) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_high) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_high) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (3i32 * 16) as u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_low) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (2i32 * 16) as u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 57] as *const u8,
                __size: 57,
            },
        );
    }
    let range = ValueHelper::get_vector_i32();
    for x in rt::values(range.begin(), range.end()) {
        check_eq!(1, CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, x), c"1 == r.Call(x)");
        let expected_value = x as isize;
        for i in 0..(64 / size_of::<isize>()) as i32 {
            let _cmp = cmp_eq_impl_isize_isize(expected_value, *memory.offset(i as isize));
            rt::check!(_cmp, v8_fatal, c"expected_value == memory[i]");
        }
    }
}

pub unsafe fn run_int_extension_revec_test_i16(opcode_low: WasmOpcode, opcode_high: WasmOpcode, splat_op: WasmOpcode) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunner::<i32, i32>::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<i32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (64 / size_of::<i32>()) as u32,
        AddressType::I32,
    );
    let param1: u8 = 0;
    let temp = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_unary),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(splat_op) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(splat_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_low) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_high) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_high) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (3i32 * 16) as u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_low) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (2i32 * 16) as u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 57] as *const u8,
                __size: 57,
            },
        );
    }
    let range = ValueHelper::get_vector_i16();
    for x in rt::values(range.begin(), range.end()) {
        check_eq!(
            1,
            CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, x as i32),
            c"1 == r.Call(x)"
        );
        let expected_value = x as i32;
        for i in 0..(64 / size_of::<i32>()) as i32 {
            check_eq!(expected_value, *memory.offset(i as isize), c"expected_value == memory[i]");
        }
    }
}

pub unsafe fn run_int_extension_revec_test_i8(opcode_low: WasmOpcode, opcode_high: WasmOpcode, splat_op: WasmOpcode) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunner::<i32, i32>::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<i16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (64 / size_of::<i16>()) as u32,
        AddressType::I32,
    );
    let param1: u8 = 0;
    let temp = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_unary),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(splat_op) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(splat_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_low) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_high) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_high) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (3i32 * 16) as u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_low) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (2i32 * 16) as u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 57] as *const u8,
                __size: 57,
            },
        );
    }
    let range = ValueHelper::get_vector();
    for x in rt::values(range.begin(), range.end()) {
        check_eq!(
            1,
            CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, x as i32),
            c"1 == r.Call(x)"
        );
        let expected_value = x as i16;
        for i in 0..(64 / size_of::<i16>()) as i32 {
            let _cmp = cmp_eq_impl_i16(expected_value, *memory.offset(i as isize));
            rt::check!(_cmp, v8_fatal, c"expected_value == memory[i]");
        }
    }
}

pub unsafe fn run_int_extension_revec_test_u8(opcode_low: WasmOpcode, opcode_high: WasmOpcode, splat_op: WasmOpcode) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunner::<i32, i32>::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (64 / size_of::<u16>()) as u32,
        AddressType::I32,
    );
    let param1: u8 = 0;
    let temp = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_unary),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(splat_op) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(splat_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_low) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_high) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_high) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (3i32 * 16) as u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_low) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (2i32 * 16) as u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 57] as *const u8,
                __size: 57,
            },
        );
    }
    let range = ValueHelper::get_vector_u8();
    for x in rt::values(range.begin(), range.end()) {
        check_eq!(
            1,
            CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, x as i32),
            c"1 == r.Call(x)"
        );
        let expected_value = x as u16;
        for i in 0..(64 / size_of::<u16>()) as i32 {
            let _cmp = cmp_eq_impl(expected_value, *memory.offset(i as isize));
            rt::check!(_cmp, v8_fatal, c"expected_value == memory[i]");
        }
    }
}

pub unsafe fn run_int_extension_revec_test_u32(opcode_low: WasmOpcode, opcode_high: WasmOpcode, splat_op: WasmOpcode) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunner::<i32, i32>::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (64 / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    let param1: u8 = 0;
    let temp = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_unary),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(splat_op) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(splat_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_low) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_high) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_high) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (3i32 * 16) as u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_low) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (2i32 * 16) as u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 57] as *const u8,
                __size: 57,
            },
        );
    }
    let range = ValueHelper::get_vector_u32();
    for x in rt::values(range.begin(), range.end()) {
        check_eq!(
            1,
            CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, x as i32),
            c"1 == r.Call(x)"
        );
        let expected_value = x as usize;
        for i in 0..(64 / size_of::<usize>()) as i32 {
            check_eq_3!(expected_value, *memory.offset(i as isize), c"expected_value == memory[i]");
        }
    }
}

pub unsafe fn run_int_extension_revec_test_u16(opcode_low: WasmOpcode, opcode_high: WasmOpcode, splat_op: WasmOpcode) {
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunner::<i32, i32>::construct(test_execution_tier::TURBOFAN));
    let memory = TestingModuleBuilder::add_memory_elems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (64 / size_of::<u32>()) as u32,
        AddressType::I32,
    );
    let param1: u8 = 0;
    let temp = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_unary),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(splat_op) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(splat_op) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_low) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_high) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_high) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_high) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (3i32 * 16) as u8,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    temp,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode_low) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode_low) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    (2i32 * 16) as u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 57] as *const u8,
                __size: 57,
            },
        );
    }
    let range = ValueHelper::get_vector_u16();
    for x in rt::values(range.begin(), range.end()) {
        check_eq!(
            1,
            CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, x as i32),
            c"1 == r.Call(x)"
        );
        let expected_value = x as u32;
        for i in 0..(64 / size_of::<u32>()) as i32 {
            check_eq_2!(expected_value, *memory.offset(i as isize), c"expected_value == memory[i]");
        }
    }
}

pub unsafe fn run_int_to_int_narrowing_revec_test<S: Copy, T: Copy, U: Copy>(opcode: WasmOpcode)
where
    ValueHelper: GetVector<S>,
    SaturateFastOp<T, S>: Do<S, T>,
    S: SaturatedCastImpl<T>,
    U: Check<S>,
    T: CmpEqImpl<T>,
{
    rt::object!(scope_wasm_revectorize = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_revectorize, true));
    if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    rt::object!(r = WasmRunnerI32I32I32_2::construct(test_execution_tier::TURBOFAN));
    let count = ((6 * SIMD128_SIZE) as usize / size_of::<S>()) as u32;
    let memory = TestingModuleBuilder::add_memory_elems::<S>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        count,
        AddressType::I32,
    );
    // Build fn perform binary operation on two 256 bit vectors a and b,
    // store the result in c:
    //   simd128 *a,*b,*c;
    //   *c = *a bin_op *b;
    //   *(c+1) = *(a+1) bin_op *(b+1);
    let param1: u8 = 0;
    let param2: u8 = 1;
    let param3: u8 = 2;
    let temp1 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let temp2 = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_S128.to_value_type());
    let offset: u8 = 16;
    {
        rt::local!(ts_scope, TSSimd256VerifyScope);
        {
            rt::temp!(t, function_3<*const Graph>);
            TSSimd256VerifyScope::construct(
                ts_scope,
                WasmRunnerBase::zone(r as *mut WasmRunnerBase),
                {
                    <function_3<*const Graph>>::construct(
                        t.p(),
                        Some(TSSimd256VerifyScope::verify_have_opcode_simd256_binop),
                    );
                    t.live()
                },
                ExpectedResult::Pass,
            );
        }
        let _ts_scope = rt::guard(ts_scope);
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp1,
                    EXPR_LOCAL_GET as u8,
                    param1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_LOCAL_GET as u8,
                    param2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_LOAD_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(opcode) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(opcode) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_SET as u8,
                    temp2,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    EXPR_LOCAL_GET as u8,
                    temp1,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    param3,
                    EXPR_LOCAL_GET as u8,
                    temp2,
                    SIMD_PREFIX as u8,
                    (extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    ((extract_prefixed_opcode_bytes(EXPR_S128_STORE_MEM) as i32 >> 7) & ((1 << 7) - 1)) as u8,
                    0u8,
                    offset,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 58] as *const u8,
                __size: 58,
            },
        );
    }
    let lanes = (SIMD128_SIZE as usize / size_of::<S>()) as u32;
    let range = <ValueHelper as GetVector<S>>::get_vector();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = <ValueHelper as GetVector<S>>::get_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            for i in 0..lanes {
                TestingModuleBuilder::write_memory::<S>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset(i as isize),
                    x,
                );
                TestingModuleBuilder::write_memory::<S>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + lanes) as isize),
                    x,
                );
                TestingModuleBuilder::write_memory::<S>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + (SIMD128_SIZE as usize / size_of::<S>()) as u32 * 2) as isize),
                    y,
                );
                TestingModuleBuilder::write_memory::<S>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.offset((i + (SIMD128_SIZE as usize / size_of::<S>()) as u32 * 3) as isize),
                    y,
                );
            }
            CommonWasmRunnerI32I32I32_2::call(r as *mut CommonWasmRunnerI32I32I32_2, 0, 32, 64);
            let expected_x = saturated_cast::<S, T, { SATURATE_FAST_OP_IS_SUPPORTED_2 }, SaturateFastOp<T, S>, U>(x);
            let expected_y = saturated_cast::<S, T, { SATURATE_FAST_OP_IS_SUPPORTED_2 }, SaturateFastOp<T, S>, U>(y);
            let output = memory.offset(((SIMD128_SIZE as usize / size_of::<S>()) as u32 * 4) as isize) as *mut T;
            for i in 0..lanes {
                let _cmp = <T as CmpEqImpl<T>>::cmp_eq_impl(expected_x, *output.offset(i as isize));
                rt::check!(_cmp, v8_fatal, c"expected_x == output[i]");
                let _cmp = <T as CmpEqImpl<T>>::cmp_eq_impl(expected_y, *output.offset((i + lanes) as isize));
                rt::check!(_cmp, v8_fatal, c"expected_y == output[i + lanes]");
                let _cmp = <T as CmpEqImpl<T>>::cmp_eq_impl(
                    expected_x,
                    *output.offset((i + (SIMD128_SIZE as usize / size_of::<S>()) as u32 * 2) as isize),
                );
                rt::check!(_cmp, v8_fatal, c"expected_x == output[i + lanes * 2]");
                let _cmp = <T as CmpEqImpl<T>>::cmp_eq_impl(
                    expected_y,
                    *output.offset((i + (SIMD128_SIZE as usize / size_of::<S>()) as u32 * 3) as isize),
                );
                rt::check!(_cmp, v8_fatal, c"expected_y == output[i + lanes * 3]");
            }
        }
    }
}
