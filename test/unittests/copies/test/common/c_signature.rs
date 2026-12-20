// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/c-signature.h

use crate::lib::array::{Array0, array};
use crate::lib::utility::__empty;
use crate::src::base::logging::v8_fatal;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::copies::base::logging::cmp_eq_impl_machine_type;
use crate::src::zone::zone::Zone;
use crate::test_::common::c_signature::{
    CSignature, machine_type_for_c_f32, machine_type_for_c_f64, machine_type_for_c_i16, machine_type_for_c_i32,
    machine_type_for_c_i32_i32, machine_type_for_c_i8, machine_type_for_c_isize, machine_type_for_c_u16,
    machine_type_for_c_u32, machine_type_for_c_u8, machine_type_for_c_usize, machine_type_for_c_void,
};
use crate::test_::common::copies::src::base::logging::cmp_ne_impl;

impl CSignature {
    #[inline]
    pub unsafe fn verify_params_machine_signature(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params =
            Array0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *Array0::<MachineType, 2>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_f64_f64(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 20> {
            __elems: [
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
            ],
        };
        for p in 0..array::<MachineType, 20>::size_2(&raw const params) {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 20>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_f64_isize(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 20> {
            __elems: [
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
            ],
        };
        for p in 0..array::<MachineType, 20>::size_2(&raw const params) {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 20>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_f64_machine_signature(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 10> {
            __elems: [
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
            ],
        };
        for p in 0..array::<MachineType, 10>::size_2(&raw const params) {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 10>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_f64_machine_signature_2(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 10> {
            __elems: [
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
            ],
        };
        for p in 0..array::<MachineType, 10>::size_2(&raw const params) {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 10>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_f64(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
            ],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 4>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_f64_2(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_f64(), machine_type_for_c_f64(), machine_type_for_c_f64()],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 3>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_f64_3(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 2> { __elems: [machine_type_for_c_f64(), machine_type_for_c_f64()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 2>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_i32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 2> { __elems: [machine_type_for_c_f64(), machine_type_for_c_i32_i32()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 2>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_isize(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 20> {
            __elems: [
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
            ],
        };
        for p in 0..array::<MachineType, 20>::size_2(&raw const params) {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 20>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_u32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 2> { __elems: [machine_type_for_c_f64(), machine_type_for_c_u32()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 2>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_machine_signature(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 1> { __elems: [machine_type_for_c_f64()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 1>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f32_f32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_f32(),
                machine_type_for_c_f32(),
                machine_type_for_c_f32(),
                machine_type_for_c_f32(),
            ],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 4>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f32_machine_signature(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 2> { __elems: [machine_type_for_c_f32(), machine_type_for_c_f32()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 2>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 1> { __elems: [machine_type_for_c_f32()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 1>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_i32_ptr(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 2> { __elems: [machine_type_for_c_i32(), machine_type_for_c_i32()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 2>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_i32_i32_i32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32()],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 3>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_i32_u32_i32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32(), machine_type_for_c_u32()],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 3>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_i32_machine_signature(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params =
            array::<MachineType, 2> { __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 2>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_i32_i32_u32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_u32(), machine_type_for_c_i32_i32()],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 3>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_i32_u32_u32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_u32(), machine_type_for_c_u32()],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 3>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_i32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 1> { __elems: [machine_type_for_c_i32_i32()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 1>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_isize_isize(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 20> {
            __elems: [
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
            ],
        };
        for p in 0..array::<MachineType, 20>::size_2(&raw const params) {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 20>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_isize_isize_2(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 11> {
            __elems: [
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_isize(),
            ],
        };
        for p in 0..array::<MachineType, 11>::size_2(&raw const params) {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 11>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_isize(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_isize(), machine_type_for_c_f64(), machine_type_for_c_isize()],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 3>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_machine_signature_i32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params =
            array::<MachineType, 2> { __elems: [machine_type_for_c_isize(), machine_type_for_c_i32_i32()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 2>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_f32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_isize(), machine_type_for_c_isize(), machine_type_for_c_f32()],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 3>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_i32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_isize(), machine_type_for_c_isize(), machine_type_for_c_i32_i32()],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 3>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_isize_machine_signature(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 10> {
            __elems: [
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
            ],
        };
        for p in 0..array::<MachineType, 10>::size_2(&raw const params) {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 10>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_isize_f64(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 20> {
            __elems: [
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
            ],
        };
        for p in 0..array::<MachineType, 20>::size_2(&raw const params) {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 20>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_isize_isize_3(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 20> {
            __elems: [
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
            ],
        };
        for p in 0..array::<MachineType, 20>::size_2(&raw const params) {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 20>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_isize_machine_signature_2(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 10> {
            __elems: [
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
            ],
        };
        for p in 0..array::<MachineType, 10>::size_2(&raw const params) {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 10>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_isize_2(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
            ],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 4>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_isize_3(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_isize(), machine_type_for_c_isize(), machine_type_for_c_isize()],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 3>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_machine_signature_isize(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 2> { __elems: [machine_type_for_c_isize(), machine_type_for_c_isize()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 2>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 1> { __elems: [machine_type_for_c_isize()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 1>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_i16(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 1> { __elems: [machine_type_for_c_i16()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 1>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_i8(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 1> { __elems: [machine_type_for_c_i8()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 1>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u8(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 1> { __elems: [machine_type_for_c_u8()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 1>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u32_u32_i32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_u32(), machine_type_for_c_i32_i32(), machine_type_for_c_u32()],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 3>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u32_f64(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_u32(),
                machine_type_for_c_u32(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
            ],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 4>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u32_f32_f64(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_u32(),
                machine_type_for_c_u32(),
                machine_type_for_c_f32(),
                machine_type_for_c_f64(),
            ],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 4>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u32_f32_f32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_u32(),
                machine_type_for_c_u32(),
                machine_type_for_c_f32(),
                machine_type_for_c_f32(),
            ],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 4>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u32_i32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_u32(),
                machine_type_for_c_u32(),
                machine_type_for_c_i32_i32(),
                machine_type_for_c_i32_i32(),
            ],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 4>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u32_u32_u32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_u32(),
                machine_type_for_c_u32(),
                machine_type_for_c_u32(),
                machine_type_for_c_u32(),
            ],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 4>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u32_u32_u32_2(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_u32(), machine_type_for_c_u32(), machine_type_for_c_u32()],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 3>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u32_usize(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_u32(),
                machine_type_for_c_u32(),
                machine_type_for_c_usize(),
                machine_type_for_c_usize(),
            ],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 4>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u32_machine_signature(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 2> { __elems: [machine_type_for_c_u32(), machine_type_for_c_u32()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 2>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 1> { __elems: [machine_type_for_c_u32()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 1>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_usize_f64(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_usize(),
                machine_type_for_c_usize(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
            ],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 4>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_usize_f32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_usize(),
                machine_type_for_c_usize(),
                machine_type_for_c_f32(),
                machine_type_for_c_f32(),
            ],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 4>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_usize_i32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_usize(),
                machine_type_for_c_usize(),
                machine_type_for_c_i32_i32(),
                machine_type_for_c_i32_i32(),
            ],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 4>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_usize_usize(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_usize(),
                machine_type_for_c_usize(),
                machine_type_for_c_usize(),
                machine_type_for_c_usize(),
            ],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 4>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_usize(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 1> { __elems: [machine_type_for_c_usize()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 1>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u16(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 1> { __elems: [machine_type_for_c_u16()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 1>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_void_i32(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_void(), machine_type_for_c_void(), machine_type_for_c_i32_i32()],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 3>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_void_void_void(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 5> {
            __elems: [
                machine_type_for_c_void(),
                machine_type_for_c_void(),
                machine_type_for_c_void(),
                machine_type_for_c_void(),
                machine_type_for_c_void(),
            ],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 5>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_void_void_machine_signature(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_void(),
                machine_type_for_c_void(),
                machine_type_for_c_void(),
                machine_type_for_c_void(),
            ],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 4>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_void_void(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_void(), machine_type_for_c_void(), machine_type_for_c_void()],
        };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 3>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_void_machine_signature(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 2> { __elems: [machine_type_for_c_void(), machine_type_for_c_void()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 2>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_void(sig: *mut Signature<MachineType>) {
        // Verifies the C signature against the machine types.
        let mut params = array::<MachineType, 1> { __elems: [machine_type_for_c_void()] };
        for p in 0..params.size() {
            let _cmp = cmp_eq_impl_machine_type(
                Signature::<MachineType>::get_param(sig, p),
                *array::<MachineType, 1>::index(&raw mut params, p),
            );
            rt::check!(_cmp, v8_fatal, c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn make(zone: *mut Zone, ret_: MachineType) -> *mut Self {
        let param_count: usize = 0;
        let mut param_arr =
            Array0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::allocate_array::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            Array0::<MachineType, 2>::begin(&raw mut param_arr).__i,
            Array0::<MachineType, 2>::end(&raw mut param_arr).__i,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = cmp_ne_impl(MachineType::None_(), p);
            rt::check!(_cmp, v8_fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::make::<Self>(zone, Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn make_machine_type_machine_type_machine_type(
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
        let mut param_arr = array::<MachineType, 20> {
            __elems: [
                params, params_4, params_5, params_6, params_7, params_8, params_9, params_10, params_11, params_12,
                params_13, params_14, params_15, params_16, params_17, params_18, params_19, params_20, params_21,
                params_22,
            ],
        };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::allocate_array::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            array::<MachineType, 20>::begin(&raw mut param_arr).__i,
            array::<MachineType, 20>::end(&raw mut param_arr).__i,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = cmp_ne_impl(MachineType::None_(), p);
            rt::check!(_cmp, v8_fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::make::<Self>(zone, Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn make_machine_type_machine_type_machine_type_2(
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
        let mut param_arr = array::<MachineType, 11> {
            __elems: [
                params, params_4, params_5, params_6, params_7, params_8, params_9, params_10, params_11, params_12,
                params_13,
            ],
        };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::allocate_array::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            array::<MachineType, 11>::begin(&raw mut param_arr).__i,
            array::<MachineType, 11>::end(&raw mut param_arr).__i,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = cmp_ne_impl(MachineType::None_(), p);
            rt::check!(_cmp, v8_fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::make::<Self>(zone, Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn make_machine_type_machine_type_machine_type_3(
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
        let mut param_arr = array::<MachineType, 10> {
            __elems: [
                params, params_4, params_5, params_6, params_7, params_8, params_9, params_10, params_11, params_12,
            ],
        };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::allocate_array::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            array::<MachineType, 10>::begin(&raw mut param_arr).__i,
            array::<MachineType, 10>::end(&raw mut param_arr).__i,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = cmp_ne_impl(MachineType::None_(), p);
            rt::check!(_cmp, v8_fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::make::<Self>(zone, Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn make_machine_type_machine_type_machine_type_4(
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
        let mut param_arr = array::<MachineType, 9> {
            __elems: [params, params_4, params_5, params_6, params_7, params_8, params_9, params_10, params_11],
        };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::allocate_array::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            array::<MachineType, 9>::begin(&raw mut param_arr).__i,
            array::<MachineType, 9>::end(&raw mut param_arr).__i,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = cmp_ne_impl(MachineType::None_(), p);
            rt::check!(_cmp, v8_fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::make::<Self>(zone, Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn make_machine_type_machine_type_zone(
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
        let mut param_arr = array::<MachineType, 8> {
            __elems: [params, params_4, params_5, params_6, params_7, params_8, params_9, params_10],
        };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::allocate_array::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            array::<MachineType, 8>::begin(&raw mut param_arr).__i,
            array::<MachineType, 8>::end(&raw mut param_arr).__i,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = cmp_ne_impl(MachineType::None_(), p);
            rt::check!(_cmp, v8_fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::make::<Self>(zone, Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn make_machine_type_machine_type_machine_type_5(
        zone: *mut Zone,
        ret_: MachineType,
        params: MachineType,
        params_4: MachineType,
        params_5: MachineType,
        params_6: MachineType,
        params_7: MachineType,
    ) -> *mut Self {
        let param_count: usize = 5;
        let mut param_arr = array::<MachineType, 5> { __elems: [params, params_4, params_5, params_6, params_7] };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::allocate_array::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            array::<MachineType, 5>::begin(&raw mut param_arr).__i,
            array::<MachineType, 5>::end(&raw mut param_arr).__i,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = cmp_ne_impl(MachineType::None_(), p);
            rt::check!(_cmp, v8_fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::make::<Self>(zone, Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn make_machine_type_zone(
        zone: *mut Zone,
        ret_: MachineType,
        params: MachineType,
        params_4: MachineType,
        params_5: MachineType,
        params_6: MachineType,
    ) -> *mut Self {
        let param_count: usize = 4;
        let mut param_arr = array::<MachineType, 4> { __elems: [params, params_4, params_5, params_6] };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::allocate_array::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            array::<MachineType, 4>::begin(&raw mut param_arr).__i,
            array::<MachineType, 4>::end(&raw mut param_arr).__i,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = cmp_ne_impl(MachineType::None_(), p);
            rt::check!(_cmp, v8_fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::make::<Self>(zone, Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn make_machine_type_machine_type(
        zone: *mut Zone,
        ret_: MachineType,
        params: MachineType,
        params_4: MachineType,
        params_5: MachineType,
    ) -> *mut Self {
        let param_count: usize = 3;
        let mut param_arr = array::<MachineType, 3> { __elems: [params, params_4, params_5] };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::allocate_array::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            array::<MachineType, 3>::begin(&raw mut param_arr).__i,
            array::<MachineType, 3>::end(&raw mut param_arr).__i,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = cmp_ne_impl(MachineType::None_(), p);
            rt::check!(_cmp, v8_fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::make::<Self>(zone, Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn make_zone(
        zone: *mut Zone,
        ret_: MachineType,
        params: MachineType,
        params_4: MachineType,
    ) -> *mut Self {
        let param_count: usize = 2;
        let mut param_arr = array::<MachineType, 2> { __elems: [params, params_4] };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::allocate_array::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            array::<MachineType, 2>::begin(&raw mut param_arr).__i,
            array::<MachineType, 2>::end(&raw mut param_arr).__i,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = cmp_ne_impl(MachineType::None_(), p);
            rt::check!(_cmp, v8_fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::make::<Self>(zone, Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn make_machine_type(zone: *mut Zone, ret_: MachineType, params: MachineType) -> *mut Self {
        let param_count: usize = 1;
        let mut param_arr = array::<MachineType, 1> { __elems: [params] };
        let buffer_size = param_count + if ret_.op_eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = Zone::allocate_array::<MachineType>(zone, buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.op_ne(MachineType::None_()) {
            *buffer.add(pos) = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(
            array::<MachineType, 1>::begin(&raw mut param_arr).__i,
            array::<MachineType, 1>::end(&raw mut param_arr).__i,
        ) {
            // Check that there are no MachineType::None()'s in the parameters.
            let _cmp = cmp_ne_impl(MachineType::None_(), p);
            rt::check!(_cmp, v8_fatal, c"MachineType::None() != p");
            *buffer.add(pos) = p;
            pos = pos.wrapping_add(1);
        }
        Zone::make::<Self>(zone, Self::new(return_count, param_count, buffer))
    }
}

/// Helper classes for instantiating Signature objects to be callable from C.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CSignatureOf {
    pub base: CSignature,
    pub storage: [MachineType; 1],
}

impl CSignatureOf {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut CSignature) =
            CSignature::new(Self::RETURN_COUNT, Self::PARAM_COUNT, &raw mut (*this).storage as *mut MachineType);
        rt::construct_array(&raw mut (*this).storage as *mut MachineType, rt::len(&raw const (*this).storage), |e_1| {
            *e_1 = MachineType::new()
        });
        if Self::RETURN_COUNT == 1 {
            (*this).storage[0] = machine_type_for_c_i32_i32();
        }
        if Self::PARAM_COUNT > 0 {
            rt::memcpy_inline(
                (&raw mut (*this).storage as *mut MachineType).add(Self::RETURN_COUNT) as *mut rt::c_void,
                (*PARAM_TYPES.p()).data_const() as *const rt::c_void,
                size_of::<MachineType>() * Self::PARAM_COUNT,
            );
        }
    }

    pub const RETURN_COUNT: usize = 1;

    pub const PARAM_COUNT: usize = 0;
}

pub static PARAM_TYPES: rt::Const<Array0<MachineType, 2>> = rt::Const::new(rt::zeroed());
