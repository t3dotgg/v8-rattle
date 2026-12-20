// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/c-signature.h

use crate::lib::__utility::empty::__empty;
use crate::lib::array::{__Cr_array_8103f, __Cr_array_b7f31};
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::copies::base::logging::CmpEQImpl_MachineType_ref_MachineType_ref;
use crate::src::zone::zone::Zone;
use crate::test_::common::c_signature::{
    CSignature, MachineTypeForC_f32, MachineTypeForC_f64, MachineTypeForC_i16, MachineTypeForC_i32,
    MachineTypeForC_i32_ptr, MachineTypeForC_i8, MachineTypeForC_isize, MachineTypeForC_u16, MachineTypeForC_u32,
    MachineTypeForC_u8, MachineTypeForC_usize, MachineTypeForC_void_ptr,
};
use crate::test_::common::copies::src::base::logging::CmpNEImpl_MachineType_ref_MachineType_ref;

impl CSignature {
    #[inline]
    pub unsafe fn VerifyParams(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        for p in 0..params.size() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_8103f::<MachineType, 2>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_f64_f64_f64_f64_bc47(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 20> {
            __elems_: [
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
            ],
        };
        for p in 0..__Cr_array_b7f31::<MachineType, 20>::__Cr_size_const_4e757(&raw const params) {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 20>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_f64_f64_f64_f64_c49b(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 20> {
            __elems_: [
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
            ],
        };
        for p in 0..__Cr_array_b7f31::<MachineType, 20>::__Cr_size_const_4e757(&raw const params) {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 20>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_f64_f64_f64_f64_cdd2(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 10> {
            __elems_: [
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
            ],
        };
        for p in 0..__Cr_array_b7f31::<MachineType, 10>::__Cr_size_const_4e757(&raw const params) {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 10>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_f64_f64_f64_f64_ec06(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 10> {
            __elems_: [
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
            ],
        };
        for p in 0..__Cr_array_b7f31::<MachineType, 10>::__Cr_size_const_4e757(&raw const params) {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 10>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_f64_f64_f64_f64(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 4> {
            __elems_: [MachineTypeForC_f64(), MachineTypeForC_f64(), MachineTypeForC_f64(), MachineTypeForC_f64()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_f64_f64_f64(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_f64(), MachineTypeForC_f64(), MachineTypeForC_f64()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 3>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_f64_f64(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_f64(), MachineTypeForC_f64()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 2>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_f64_i32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_f64(), MachineTypeForC_i32()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 2>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_f64_isize_f64_260a(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 20> {
            __elems_: [
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
            ],
        };
        for p in 0..__Cr_array_b7f31::<MachineType, 20>::__Cr_size_const_4e757(&raw const params) {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 20>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_f64_u32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_f64(), MachineTypeForC_u32()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 2>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_f64(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_f64()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 1>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_f32_f32_f32_f32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 4> {
            __elems_: [MachineTypeForC_f32(), MachineTypeForC_f32(), MachineTypeForC_f32(), MachineTypeForC_f32()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_f32_f32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_f32(), MachineTypeForC_f32()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 2>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_f32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_f32()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 1>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_i32_ptr_i32_ptr(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_i32_ptr(), MachineTypeForC_i32_ptr()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 2>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_i32_i32_i32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_i32(), MachineTypeForC_i32(), MachineTypeForC_i32()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 3>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_i32_i32_u32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_i32(), MachineTypeForC_i32(), MachineTypeForC_u32()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 3>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_i32_i32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_i32(), MachineTypeForC_i32()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 2>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_i32_u32_i32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_i32(), MachineTypeForC_u32(), MachineTypeForC_i32()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 3>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_i32_u32_u32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_i32(), MachineTypeForC_u32(), MachineTypeForC_u32()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 3>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_i32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_i32()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 1>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_isize_f64_isize_4931(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 20> {
            __elems_: [
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
            ],
        };
        for p in 0..__Cr_array_b7f31::<MachineType, 20>::__Cr_size_const_4e757(&raw const params) {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 20>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_isize_f64_isize_d4f4(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 11> {
            __elems_: [
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_isize(),
            ],
        };
        for p in 0..__Cr_array_b7f31::<MachineType, 11>::__Cr_size_const_4e757(&raw const params) {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 11>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_isize_f64_isize(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_isize(), MachineTypeForC_f64(), MachineTypeForC_isize()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 3>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_isize_i32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_isize(), MachineTypeForC_i32()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 2>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_isize_isize_f32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_isize(), MachineTypeForC_isize(), MachineTypeForC_f32()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 3>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_isize_isize_i32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_isize(), MachineTypeForC_isize(), MachineTypeForC_i32()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 3>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_isize_isize_2e8d(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 10> {
            __elems_: [
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
            ],
        };
        for p in 0..__Cr_array_b7f31::<MachineType, 10>::__Cr_size_const_4e757(&raw const params) {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 10>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_isize_isize_715b(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 20> {
            __elems_: [
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
                MachineTypeForC_f64(),
            ],
        };
        for p in 0..__Cr_array_b7f31::<MachineType, 20>::__Cr_size_const_4e757(&raw const params) {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 20>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_isize_isize_d8f3(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 20> {
            __elems_: [
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
            ],
        };
        for p in 0..__Cr_array_b7f31::<MachineType, 20>::__Cr_size_const_4e757(&raw const params) {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 20>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_isize_isize_516c(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 10> {
            __elems_: [
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
            ],
        };
        for p in 0..__Cr_array_b7f31::<MachineType, 10>::__Cr_size_const_4e757(&raw const params) {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 10>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_isize_isize_isize_isize(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 4> {
            __elems_: [
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
            ],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_isize_isize_isize(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_isize(), MachineTypeForC_isize(), MachineTypeForC_isize()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 3>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_isize_isize(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_isize(), MachineTypeForC_isize()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 2>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_isize(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_isize()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 1>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_i16(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_i16()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 1>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_i8(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_i8()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 1>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_u8(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_u8()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 1>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_u32_i32_u32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_u32(), MachineTypeForC_i32(), MachineTypeForC_u32()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 3>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_u32_u32_f64_f64(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 4> {
            __elems_: [MachineTypeForC_u32(), MachineTypeForC_u32(), MachineTypeForC_f64(), MachineTypeForC_f64()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_u32_u32_f32_f64(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 4> {
            __elems_: [MachineTypeForC_u32(), MachineTypeForC_u32(), MachineTypeForC_f32(), MachineTypeForC_f64()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_u32_u32_f32_f32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 4> {
            __elems_: [MachineTypeForC_u32(), MachineTypeForC_u32(), MachineTypeForC_f32(), MachineTypeForC_f32()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_u32_u32_i32_i32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 4> {
            __elems_: [MachineTypeForC_u32(), MachineTypeForC_u32(), MachineTypeForC_i32(), MachineTypeForC_i32()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_u32_u32_u32_u32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 4> {
            __elems_: [MachineTypeForC_u32(), MachineTypeForC_u32(), MachineTypeForC_u32(), MachineTypeForC_u32()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_u32_u32_u32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_u32(), MachineTypeForC_u32(), MachineTypeForC_u32()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 3>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_u32_u32_usize_usize(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 4> {
            __elems_: [MachineTypeForC_u32(), MachineTypeForC_u32(), MachineTypeForC_usize(), MachineTypeForC_usize()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_u32_u32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_u32(), MachineTypeForC_u32()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 2>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_u32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_u32()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 1>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_usize_usize_f64_f64(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 4> {
            __elems_: [MachineTypeForC_usize(), MachineTypeForC_usize(), MachineTypeForC_f64(), MachineTypeForC_f64()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_usize_usize_f32_f32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 4> {
            __elems_: [MachineTypeForC_usize(), MachineTypeForC_usize(), MachineTypeForC_f32(), MachineTypeForC_f32()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_usize_usize_i32_i32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 4> {
            __elems_: [MachineTypeForC_usize(), MachineTypeForC_usize(), MachineTypeForC_i32(), MachineTypeForC_i32()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_usize_usize_usize_usize(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 4> {
            __elems_: [
                MachineTypeForC_usize(),
                MachineTypeForC_usize(),
                MachineTypeForC_usize(),
                MachineTypeForC_usize(),
            ],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_usize(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_usize()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 1>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_u16(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_u16()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 1>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_void_ptr_void_ptr_i32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_void_ptr(), MachineTypeForC_void_ptr(), MachineTypeForC_i32()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 3>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_void_ptr_6116(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 5> {
            __elems_: [
                MachineTypeForC_void_ptr(),
                MachineTypeForC_void_ptr(),
                MachineTypeForC_void_ptr(),
                MachineTypeForC_void_ptr(),
                MachineTypeForC_void_ptr(),
            ],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 5>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_void_ptr_abbe(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 4> {
            __elems_: [
                MachineTypeForC_void_ptr(),
                MachineTypeForC_void_ptr(),
                MachineTypeForC_void_ptr(),
                MachineTypeForC_void_ptr(),
            ],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 4>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_void_ptr_void_ptr_void_ptr(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_void_ptr(), MachineTypeForC_void_ptr(), MachineTypeForC_void_ptr()],
        };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 3>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_void_ptr_void_ptr(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_void_ptr(), MachineTypeForC_void_ptr()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 2>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn VerifyParams_void_ptr(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_void_ptr()] };
        for p in 0..params.__Cr_size_const_2ee19() {
            let _cmp = CmpEQImpl_MachineType_ref_MachineType_ref(
                Signature::<MachineType>::GetParam(sig, p),
                *__Cr_array_b7f31::<MachineType, 1>::op_index(&raw mut params, p),
            );
            rt::check!(_cmp, V8_Fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn New(zone: *mut Zone, ret_: MachineType) -> *mut Self {
        let param_count: usize = 0;
        let mut param_arr =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::internal_AllocateArray_usize_115_76b27::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            __Cr_array_8103f::<MachineType, 2>::begin(&raw mut param_arr).__i_,
            __Cr_array_8103f::<MachineType, 2>::end(&raw mut param_arr).__i_,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = CmpNEImpl_MachineType_ref_MachineType_ref(MachineType::None_(), p);
            rt::check!(_cmp, V8_Fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::internal_New_T_102_41a51::<Self>(zone, Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn New_MachineType_ce6c(
        zone: *mut Zone,
        ret_: MachineType,
        params: MachineType,
        params_4: MachineType,
        params_5: MachineType,
        params_6: MachineType,
        params_7: MachineType,
        params_8: MachineType,
        params_9: MachineType,
        params_10: MachineType,
        params_11: MachineType,
        params_12: MachineType,
        params_13: MachineType,
        params_14: MachineType,
        params_15: MachineType,
        params_16: MachineType,
        params_17: MachineType,
        params_18: MachineType,
        params_19: MachineType,
        params_20: MachineType,
        params_21: MachineType,
        params_22: MachineType,
    ) -> *mut Self {
        let param_count: usize = 20;
        let mut param_arr = __Cr_array_b7f31::<MachineType, 20> {
            __elems_: [
                params, params_4, params_5, params_6, params_7, params_8, params_9, params_10, params_11, params_12,
                params_13, params_14, params_15, params_16, params_17, params_18, params_19, params_20, params_21,
                params_22,
            ],
        };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::internal_AllocateArray_usize_115_76b27::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            __Cr_array_b7f31::<MachineType, 20>::begin(&raw mut param_arr).__i_,
            __Cr_array_b7f31::<MachineType, 20>::end(&raw mut param_arr).__i_,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = CmpNEImpl_MachineType_ref_MachineType_ref(MachineType::None_(), p);
            rt::check!(_cmp, V8_Fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::internal_New_T_102_41a51::<Self>(zone, Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn New_MachineType_1165(
        zone: *mut Zone,
        ret_: MachineType,
        params: MachineType,
        params_4: MachineType,
        params_5: MachineType,
        params_6: MachineType,
        params_7: MachineType,
        params_8: MachineType,
        params_9: MachineType,
        params_10: MachineType,
        params_11: MachineType,
        params_12: MachineType,
        params_13: MachineType,
    ) -> *mut Self {
        let param_count: usize = 11;
        let mut param_arr = __Cr_array_b7f31::<MachineType, 11> {
            __elems_: [
                params, params_4, params_5, params_6, params_7, params_8, params_9, params_10, params_11, params_12,
                params_13,
            ],
        };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::internal_AllocateArray_usize_115_76b27::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            __Cr_array_b7f31::<MachineType, 11>::begin(&raw mut param_arr).__i_,
            __Cr_array_b7f31::<MachineType, 11>::end(&raw mut param_arr).__i_,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = CmpNEImpl_MachineType_ref_MachineType_ref(MachineType::None_(), p);
            rt::check!(_cmp, V8_Fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::internal_New_T_102_41a51::<Self>(zone, Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn New_MachineType_0ce6(
        zone: *mut Zone,
        ret_: MachineType,
        params: MachineType,
        params_4: MachineType,
        params_5: MachineType,
        params_6: MachineType,
        params_7: MachineType,
        params_8: MachineType,
        params_9: MachineType,
        params_10: MachineType,
        params_11: MachineType,
        params_12: MachineType,
    ) -> *mut Self {
        let param_count: usize = 10;
        let mut param_arr = __Cr_array_b7f31::<MachineType, 10> {
            __elems_: [
                params, params_4, params_5, params_6, params_7, params_8, params_9, params_10, params_11, params_12,
            ],
        };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::internal_AllocateArray_usize_115_76b27::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            __Cr_array_b7f31::<MachineType, 10>::begin(&raw mut param_arr).__i_,
            __Cr_array_b7f31::<MachineType, 10>::end(&raw mut param_arr).__i_,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = CmpNEImpl_MachineType_ref_MachineType_ref(MachineType::None_(), p);
            rt::check!(_cmp, V8_Fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::internal_New_T_102_41a51::<Self>(zone, Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn New_MachineType_c7dc(
        zone: *mut Zone,
        ret_: MachineType,
        params: MachineType,
        params_4: MachineType,
        params_5: MachineType,
        params_6: MachineType,
        params_7: MachineType,
        params_8: MachineType,
        params_9: MachineType,
        params_10: MachineType,
        params_11: MachineType,
    ) -> *mut Self {
        let param_count: usize = 9;
        let mut param_arr = __Cr_array_b7f31::<MachineType, 9> {
            __elems_: [params, params_4, params_5, params_6, params_7, params_8, params_9, params_10, params_11],
        };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::internal_AllocateArray_usize_115_76b27::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            __Cr_array_b7f31::<MachineType, 9>::begin(&raw mut param_arr).__i_,
            __Cr_array_b7f31::<MachineType, 9>::end(&raw mut param_arr).__i_,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = CmpNEImpl_MachineType_ref_MachineType_ref(MachineType::None_(), p);
            rt::check!(_cmp, V8_Fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::internal_New_T_102_41a51::<Self>(zone, Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn New_MachineType_5d18(
        zone: *mut Zone,
        ret_: MachineType,
        params: MachineType,
        params_4: MachineType,
        params_5: MachineType,
        params_6: MachineType,
        params_7: MachineType,
        params_8: MachineType,
        params_9: MachineType,
        params_10: MachineType,
    ) -> *mut Self {
        let param_count: usize = 8;
        let mut param_arr = __Cr_array_b7f31::<MachineType, 8> {
            __elems_: [params, params_4, params_5, params_6, params_7, params_8, params_9, params_10],
        };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::internal_AllocateArray_usize_115_76b27::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            __Cr_array_b7f31::<MachineType, 8>::begin(&raw mut param_arr).__i_,
            __Cr_array_b7f31::<MachineType, 8>::end(&raw mut param_arr).__i_,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = CmpNEImpl_MachineType_ref_MachineType_ref(MachineType::None_(), p);
            rt::check!(_cmp, V8_Fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::internal_New_T_102_41a51::<Self>(zone, Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn New_MachineType_d3fb(
        zone: *mut Zone,
        ret_: MachineType,
        params: MachineType,
        params_4: MachineType,
        params_5: MachineType,
        params_6: MachineType,
        params_7: MachineType,
    ) -> *mut Self {
        let param_count: usize = 5;
        let mut param_arr =
            __Cr_array_b7f31::<MachineType, 5> { __elems_: [params, params_4, params_5, params_6, params_7] };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::internal_AllocateArray_usize_115_76b27::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            __Cr_array_b7f31::<MachineType, 5>::begin(&raw mut param_arr).__i_,
            __Cr_array_b7f31::<MachineType, 5>::end(&raw mut param_arr).__i_,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = CmpNEImpl_MachineType_ref_MachineType_ref(MachineType::None_(), p);
            rt::check!(_cmp, V8_Fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::internal_New_T_102_41a51::<Self>(zone, Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn New_MachineType_0b6e(
        zone: *mut Zone,
        ret_: MachineType,
        params: MachineType,
        params_4: MachineType,
        params_5: MachineType,
        params_6: MachineType,
    ) -> *mut Self {
        let param_count: usize = 4;
        let mut param_arr = __Cr_array_b7f31::<MachineType, 4> { __elems_: [params, params_4, params_5, params_6] };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::internal_AllocateArray_usize_115_76b27::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            __Cr_array_b7f31::<MachineType, 4>::begin(&raw mut param_arr).__i_,
            __Cr_array_b7f31::<MachineType, 4>::end(&raw mut param_arr).__i_,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = CmpNEImpl_MachineType_ref_MachineType_ref(MachineType::None_(), p);
            rt::check!(_cmp, V8_Fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::internal_New_T_102_41a51::<Self>(zone, Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn New_MachineType_26aa(
        zone: *mut Zone,
        ret_: MachineType,
        params: MachineType,
        params_4: MachineType,
        params_5: MachineType,
    ) -> *mut Self {
        let param_count: usize = 3;
        let mut param_arr = __Cr_array_b7f31::<MachineType, 3> { __elems_: [params, params_4, params_5] };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::internal_AllocateArray_usize_115_76b27::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            __Cr_array_b7f31::<MachineType, 3>::begin(&raw mut param_arr).__i_,
            __Cr_array_b7f31::<MachineType, 3>::end(&raw mut param_arr).__i_,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = CmpNEImpl_MachineType_ref_MachineType_ref(MachineType::None_(), p);
            rt::check!(_cmp, V8_Fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::internal_New_T_102_41a51::<Self>(zone, Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn New_MachineType_MachineType(
        zone: *mut Zone,
        ret_: MachineType,
        params: MachineType,
        params_4: MachineType,
    ) -> *mut Self {
        let param_count: usize = 2;
        let mut param_arr = __Cr_array_b7f31::<MachineType, 2> { __elems_: [params, params_4] };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::internal_AllocateArray_usize_115_76b27::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            __Cr_array_b7f31::<MachineType, 2>::begin(&raw mut param_arr).__i_,
            __Cr_array_b7f31::<MachineType, 2>::end(&raw mut param_arr).__i_,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = CmpNEImpl_MachineType_ref_MachineType_ref(MachineType::None_(), p);
            rt::check!(_cmp, V8_Fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::internal_New_T_102_41a51::<Self>(zone, Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn New_MachineType(zone: *mut Zone, ret_: MachineType, params: MachineType) -> *mut Self {
        let param_count: usize = 1;
        let mut param_arr = __Cr_array_b7f31::<MachineType, 1> { __elems_: [params] };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::internal_AllocateArray_usize_115_76b27::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            __Cr_array_b7f31::<MachineType, 1>::begin(&raw mut param_arr).__i_,
            __Cr_array_b7f31::<MachineType, 1>::end(&raw mut param_arr).__i_,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = CmpNEImpl_MachineType_ref_MachineType_ref(MachineType::None_(), p);
            rt::check!(_cmp, V8_Fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::internal_New_T_102_41a51::<Self>(zone, Self::new(return_count, param_count, buffer))
    }
}

/// Helper classes for instantiating Signature objects to be callable from C.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CSignatureOf_i32 {
    pub base: CSignature,
    pub storage_: [MachineType; 1],
}

impl CSignatureOf_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut CSignature) =
            CSignature::new(Self::kReturnCount, Self::kParamCount, &raw mut (*this).storage_ as *mut MachineType);
        rt::construct_array(
            &raw mut (*this).storage_ as *mut MachineType,
            rt::len(&raw const (*this).storage_),
            |e_1| *e_1 = MachineType::new(),
        );
        if Self::kReturnCount == 1 {
            (*this).storage_[0] = MachineTypeForC_i32();
        }
        if Self::kParamCount > 0 {
            rt::memcpy_inline(
                (&raw mut (*this).storage_ as *mut MachineType).add(Self::kReturnCount) as *mut rt::c_void,
                (*CSignatureOf_i32_ctor_param_types.p()).data_const() as *const rt::c_void,
                size_of::<MachineType>() * Self::kParamCount,
            );
        }
    }

    pub const kReturnCount: usize = 1;

    pub const kParamCount: usize = 0;
}

pub static CSignatureOf_i32_ctor_param_types: rt::Const<__Cr_array_8103f<MachineType, 2>> =
    rt::Const::new(rt::zeroed());
