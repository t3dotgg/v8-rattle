// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/c-signature.h

use std::marker::PhantomData;
use crate::lib::array::{array, array_0};
use crate::lib::utility::__empty;
use crate::src::base::logging::{check_eq_6, check_ne_3};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::MachineSignature;
use crate::src::zone::zone::Zone;
use crate::test_::common::c_signature::{
    CSignature, machine_type_for_c_f32, machine_type_for_c_f64, machine_type_for_c_i16, machine_type_for_c_i32,
    machine_type_for_c_i32_i32, machine_type_for_c_i8, machine_type_for_c_isize, machine_type_for_c_u16,
    machine_type_for_c_u32, machine_type_for_c_u8, machine_type_for_c_usize, machine_type_for_c_void,
};
use rt::{Place as _, Ptr, Text as _};

impl CSignature {
    #[inline]
    pub unsafe fn verify_params_machine_signature(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_f64_f64(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 20> {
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
        for p in 0..params.size_2() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_f64_isize(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 20> {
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
        for p in 0..params.size_2() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_f64_machine_signature(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 10> {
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
        for p in 0..params.size_2() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_f64_machine_signature_2(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 10> {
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
        for p in 0..params.size_2() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_f64(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
            ],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_f64_2(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_f64(), machine_type_for_c_f64(), machine_type_for_c_f64()],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_f64_3(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 2> { __elems: [machine_type_for_c_f64(), machine_type_for_c_f64()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_i32(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 2> { __elems: [machine_type_for_c_f64(), machine_type_for_c_i32_i32()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_isize(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 20> {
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
        for p in 0..params.size_2() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_u32(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 2> { __elems: [machine_type_for_c_f64(), machine_type_for_c_u32()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f64_machine_signature(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 1> { __elems: [machine_type_for_c_f64()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f32_f32(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_f32(),
                machine_type_for_c_f32(),
                machine_type_for_c_f32(),
                machine_type_for_c_f32(),
            ],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f32_machine_signature(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 2> { __elems: [machine_type_for_c_f32(), machine_type_for_c_f32()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_f32(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 1> { __elems: [machine_type_for_c_f32()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_i32_ptr(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 2> { __elems: [machine_type_for_c_i32(), machine_type_for_c_i32()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_i32_i32_i32(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32()],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_i32_u32_i32(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32(), machine_type_for_c_u32()],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_i32_machine_signature(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 2> { __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_i32_i32()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_i32_i32_u32(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_u32(), machine_type_for_c_i32_i32()],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_i32_u32_u32(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_i32_i32(), machine_type_for_c_u32(), machine_type_for_c_u32()],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_i32(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 1> { __elems: [machine_type_for_c_i32_i32()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_isize_isize(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 20> {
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
        for p in 0..params.size_2() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_isize_isize_2(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 11> {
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
        for p in 0..params.size_2() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_isize(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_isize(), machine_type_for_c_f64(), machine_type_for_c_isize()],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_machine_signature_i32(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 2> { __elems: [machine_type_for_c_isize(), machine_type_for_c_i32_i32()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_f32(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_isize(), machine_type_for_c_isize(), machine_type_for_c_f32()],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_i32(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_isize(), machine_type_for_c_isize(), machine_type_for_c_i32_i32()],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_isize_machine_signature(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 10> {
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
        for p in 0..params.size_2() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_isize_f64(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 20> {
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
        for p in 0..params.size_2() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_isize_isize_3(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 20> {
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
        for p in 0..params.size_2() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_isize_machine_signature_2(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 10> {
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
        for p in 0..params.size_2() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_isize_2(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
                machine_type_for_c_isize(),
            ],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_isize_3(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_isize(), machine_type_for_c_isize(), machine_type_for_c_isize()],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize_machine_signature_isize(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 2> { __elems: [machine_type_for_c_isize(), machine_type_for_c_isize()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_isize(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 1> { __elems: [machine_type_for_c_isize()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_i16(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 1> { __elems: [machine_type_for_c_i16()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_i8(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 1> { __elems: [machine_type_for_c_i8()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u8(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 1> { __elems: [machine_type_for_c_u8()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u32_u32_i32(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_u32(), machine_type_for_c_i32_i32(), machine_type_for_c_u32()],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u32_f64(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_u32(),
                machine_type_for_c_u32(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
            ],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u32_f32_f64(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_u32(),
                machine_type_for_c_u32(),
                machine_type_for_c_f32(),
                machine_type_for_c_f64(),
            ],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u32_f32_f32(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_u32(),
                machine_type_for_c_u32(),
                machine_type_for_c_f32(),
                machine_type_for_c_f32(),
            ],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u32_i32(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_u32(),
                machine_type_for_c_u32(),
                machine_type_for_c_i32_i32(),
                machine_type_for_c_i32_i32(),
            ],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u32_u32_u32(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_u32(),
                machine_type_for_c_u32(),
                machine_type_for_c_u32(),
                machine_type_for_c_u32(),
            ],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u32_u32_u32_2(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_u32(), machine_type_for_c_u32(), machine_type_for_c_u32()],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u32_usize(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_u32(),
                machine_type_for_c_u32(),
                machine_type_for_c_usize(),
                machine_type_for_c_usize(),
            ],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u32_machine_signature(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 2> { __elems: [machine_type_for_c_u32(), machine_type_for_c_u32()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u32(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 1> { __elems: [machine_type_for_c_u32()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_usize_f64(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_usize(),
                machine_type_for_c_usize(),
                machine_type_for_c_f64(),
                machine_type_for_c_f64(),
            ],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_usize_f32(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_usize(),
                machine_type_for_c_usize(),
                machine_type_for_c_f32(),
                machine_type_for_c_f32(),
            ],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_usize_i32(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_usize(),
                machine_type_for_c_usize(),
                machine_type_for_c_i32_i32(),
                machine_type_for_c_i32_i32(),
            ],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_usize_usize(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_usize(),
                machine_type_for_c_usize(),
                machine_type_for_c_usize(),
                machine_type_for_c_usize(),
            ],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_usize(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 1> { __elems: [machine_type_for_c_usize()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_u16(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 1> { __elems: [machine_type_for_c_u16()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_void_i32(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_void(), machine_type_for_c_void(), machine_type_for_c_i32_i32()],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_void_void_void(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 5> {
            __elems: [
                machine_type_for_c_void(),
                machine_type_for_c_void(),
                machine_type_for_c_void(),
                machine_type_for_c_void(),
                machine_type_for_c_void(),
            ],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_void_void_machine_signature(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 4> {
            __elems: [
                machine_type_for_c_void(),
                machine_type_for_c_void(),
                machine_type_for_c_void(),
                machine_type_for_c_void(),
            ],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_void_void(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 3> {
            __elems: [machine_type_for_c_void(), machine_type_for_c_void(), machine_type_for_c_void()],
        };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_void_machine_signature(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 2> { __elems: [machine_type_for_c_void(), machine_type_for_c_void()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn verify_params_void(sig: Ptr<MachineSignature>) {
        // Verifies the C signature against the machine types.
        let params = array::<MachineType, 1> { __elems: [machine_type_for_c_void()] };
        for p in 0..params.size() {
            check_eq_6!(sig.get_param(p), *params.index_mut(p), c"sig->GetParam(p) == params[p]");
        }
    }

    #[inline]
    pub unsafe fn make(zone: Ptr<Zone>, ret_: MachineType) -> Ptr<Self> {
        let param_count: usize = 0;
        let param_arr = array_0::<MachineType, 2> { __elems: [__empty { _empty: 0 }; 2], _of: PhantomData };
        let buffer_size = param_count + if ret_.eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = zone.allocate_array::<MachineType>(buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.ne(MachineType::None_()) {
            *buffer.add(pos).m() = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(param_arr.begin_mut().__i, param_arr.end_mut().__i) {
            // Check that there are no MachineType::None()'s in the parameters.
            check_ne_3!(MachineType::None_(), p, c"MachineType::None() != p");
            *buffer.add(pos).m() = p;
            pos = pos.wrapping_add(1);
        }
        // DCHECK_EQ(buffer_size, pos);
        zone.make(Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn make_with_20_params(
        zone: Ptr<Zone>,
        ret_: MachineType,
        params: MachineType,
        params_2: MachineType,
        params_3: MachineType,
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
    ) -> Ptr<Self> {
        let param_count: usize = 20;
        let param_arr = array::<MachineType, 20> {
            __elems: [
                params, params_2, params_3, params_4, params_5, params_6, params_7, params_8, params_9, params_10,
                params_11, params_12, params_13, params_14, params_15, params_16, params_17, params_18, params_19,
                params_20,
            ],
        };
        let buffer_size = param_count + if ret_.eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = zone.allocate_array::<MachineType>(buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.ne(MachineType::None_()) {
            *buffer.add(pos).m() = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(param_arr.begin_mut().__i, param_arr.end_mut().__i) {
            // Check that there are no MachineType::None()'s in the parameters.
            check_ne_3!(MachineType::None_(), p, c"MachineType::None() != p");
            *buffer.add(pos).m() = p;
            pos = pos.wrapping_add(1);
        }
        // DCHECK_EQ(buffer_size, pos);
        zone.make(Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn make_with_11_params(
        zone: Ptr<Zone>,
        ret_: MachineType,
        params: MachineType,
        params_2: MachineType,
        params_3: MachineType,
        params_4: MachineType,
        params_5: MachineType,
        params_6: MachineType,
        params_7: MachineType,
        params_8: MachineType,
        params_9: MachineType,
        params_10: MachineType,
        params_11: MachineType,
    ) -> Ptr<Self> {
        let param_count: usize = 11;
        let param_arr = array::<MachineType, 11> {
            __elems: [
                params, params_2, params_3, params_4, params_5, params_6, params_7, params_8, params_9, params_10,
                params_11,
            ],
        };
        let buffer_size = param_count + if ret_.eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = zone.allocate_array::<MachineType>(buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.ne(MachineType::None_()) {
            *buffer.add(pos).m() = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(param_arr.begin_mut().__i, param_arr.end_mut().__i) {
            // Check that there are no MachineType::None()'s in the parameters.
            check_ne_3!(MachineType::None_(), p, c"MachineType::None() != p");
            *buffer.add(pos).m() = p;
            pos = pos.wrapping_add(1);
        }
        // DCHECK_EQ(buffer_size, pos);
        zone.make(Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn make_with_10_params(
        zone: Ptr<Zone>,
        ret_: MachineType,
        params: MachineType,
        params_2: MachineType,
        params_3: MachineType,
        params_4: MachineType,
        params_5: MachineType,
        params_6: MachineType,
        params_7: MachineType,
        params_8: MachineType,
        params_9: MachineType,
        params_10: MachineType,
    ) -> Ptr<Self> {
        let param_count: usize = 10;
        let param_arr = array::<MachineType, 10> {
            __elems: [
                params, params_2, params_3, params_4, params_5, params_6, params_7, params_8, params_9, params_10,
            ],
        };
        let buffer_size = param_count + if ret_.eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = zone.allocate_array::<MachineType>(buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.ne(MachineType::None_()) {
            *buffer.add(pos).m() = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(param_arr.begin_mut().__i, param_arr.end_mut().__i) {
            // Check that there are no MachineType::None()'s in the parameters.
            check_ne_3!(MachineType::None_(), p, c"MachineType::None() != p");
            *buffer.add(pos).m() = p;
            pos = pos.wrapping_add(1);
        }
        // DCHECK_EQ(buffer_size, pos);
        zone.make(Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn make_with_9_params(
        zone: Ptr<Zone>,
        ret_: MachineType,
        params: MachineType,
        params_2: MachineType,
        params_3: MachineType,
        params_4: MachineType,
        params_5: MachineType,
        params_6: MachineType,
        params_7: MachineType,
        params_8: MachineType,
        params_9: MachineType,
    ) -> Ptr<Self> {
        let param_count: usize = 9;
        let param_arr = array::<MachineType, 9> {
            __elems: [params, params_2, params_3, params_4, params_5, params_6, params_7, params_8, params_9],
        };
        let buffer_size = param_count + if ret_.eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = zone.allocate_array::<MachineType>(buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.ne(MachineType::None_()) {
            *buffer.add(pos).m() = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(param_arr.begin_mut().__i, param_arr.end_mut().__i) {
            // Check that there are no MachineType::None()'s in the parameters.
            check_ne_3!(MachineType::None_(), p, c"MachineType::None() != p");
            *buffer.add(pos).m() = p;
            pos = pos.wrapping_add(1);
        }
        // DCHECK_EQ(buffer_size, pos);
        zone.make(Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn make_with_8_params(
        zone: Ptr<Zone>,
        ret_: MachineType,
        params: MachineType,
        params_2: MachineType,
        params_3: MachineType,
        params_4: MachineType,
        params_5: MachineType,
        params_6: MachineType,
        params_7: MachineType,
        params_8: MachineType,
    ) -> Ptr<Self> {
        let param_count: usize = 8;
        let param_arr = array::<MachineType, 8> {
            __elems: [params, params_2, params_3, params_4, params_5, params_6, params_7, params_8],
        };
        let buffer_size = param_count + if ret_.eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = zone.allocate_array::<MachineType>(buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.ne(MachineType::None_()) {
            *buffer.add(pos).m() = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(param_arr.begin_mut().__i, param_arr.end_mut().__i) {
            // Check that there are no MachineType::None()'s in the parameters.
            check_ne_3!(MachineType::None_(), p, c"MachineType::None() != p");
            *buffer.add(pos).m() = p;
            pos = pos.wrapping_add(1);
        }
        // DCHECK_EQ(buffer_size, pos);
        zone.make(Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn make_with_5_params(
        zone: Ptr<Zone>,
        ret_: MachineType,
        params: MachineType,
        params_2: MachineType,
        params_3: MachineType,
        params_4: MachineType,
        params_5: MachineType,
    ) -> Ptr<Self> {
        let param_count: usize = 5;
        let param_arr = array::<MachineType, 5> { __elems: [params, params_2, params_3, params_4, params_5] };
        let buffer_size = param_count + if ret_.eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = zone.allocate_array::<MachineType>(buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.ne(MachineType::None_()) {
            *buffer.add(pos).m() = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(param_arr.begin_mut().__i, param_arr.end_mut().__i) {
            // Check that there are no MachineType::None()'s in the parameters.
            check_ne_3!(MachineType::None_(), p, c"MachineType::None() != p");
            *buffer.add(pos).m() = p;
            pos = pos.wrapping_add(1);
        }
        // DCHECK_EQ(buffer_size, pos);
        zone.make(Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn make_with_4_params(
        zone: Ptr<Zone>,
        ret_: MachineType,
        params: MachineType,
        params_2: MachineType,
        params_3: MachineType,
        params_4: MachineType,
    ) -> Ptr<Self> {
        let param_count: usize = 4;
        let param_arr = array::<MachineType, 4> { __elems: [params, params_2, params_3, params_4] };
        let buffer_size = param_count + if ret_.eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = zone.allocate_array::<MachineType>(buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.ne(MachineType::None_()) {
            *buffer.add(pos).m() = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(param_arr.begin_mut().__i, param_arr.end_mut().__i) {
            // Check that there are no MachineType::None()'s in the parameters.
            check_ne_3!(MachineType::None_(), p, c"MachineType::None() != p");
            *buffer.add(pos).m() = p;
            pos = pos.wrapping_add(1);
        }
        // DCHECK_EQ(buffer_size, pos);
        zone.make(Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn make_with_3_params(
        zone: Ptr<Zone>,
        ret_: MachineType,
        params: MachineType,
        params_2: MachineType,
        params_3: MachineType,
    ) -> Ptr<Self> {
        let param_count: usize = 3;
        let param_arr = array::<MachineType, 3> { __elems: [params, params_2, params_3] };
        let buffer_size = param_count + if ret_.eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = zone.allocate_array::<MachineType>(buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.ne(MachineType::None_()) {
            *buffer.add(pos).m() = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(param_arr.begin_mut().__i, param_arr.end_mut().__i) {
            // Check that there are no MachineType::None()'s in the parameters.
            check_ne_3!(MachineType::None_(), p, c"MachineType::None() != p");
            *buffer.add(pos).m() = p;
            pos = pos.wrapping_add(1);
        }
        // DCHECK_EQ(buffer_size, pos);
        zone.make(Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn make_with_2_params(
        zone: Ptr<Zone>,
        ret_: MachineType,
        params: MachineType,
        params_2: MachineType,
    ) -> Ptr<Self> {
        let param_count: usize = 2;
        let param_arr = array::<MachineType, 2> { __elems: [params, params_2] };
        let buffer_size = param_count + if ret_.eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = zone.allocate_array::<MachineType>(buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.ne(MachineType::None_()) {
            *buffer.add(pos).m() = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(param_arr.begin_mut().__i, param_arr.end_mut().__i) {
            // Check that there are no MachineType::None()'s in the parameters.
            check_ne_3!(MachineType::None_(), p, c"MachineType::None() != p");
            *buffer.add(pos).m() = p;
            pos = pos.wrapping_add(1);
        }
        // DCHECK_EQ(buffer_size, pos);
        zone.make(Self::new(return_count, param_count, buffer))
    }

    #[inline]
    pub unsafe fn make_with_param(zone: Ptr<Zone>, ret_: MachineType, params: MachineType) -> Ptr<Self> {
        let param_count: usize = 1;
        let param_arr = array::<MachineType, 1> { __elems: [params] };
        let buffer_size = param_count + if ret_.eq(MachineType::None_()) { 0i32 } else { 1i32 } as usize;
        let buffer = zone.allocate_array::<MachineType>(buffer_size);
        let mut pos: usize = 0;
        let mut return_count: usize = 0;
        if ret_.ne(MachineType::None_()) {
            *buffer.add(pos).m() = ret_;
            pos = pos.wrapping_add(1);
            return_count = return_count.wrapping_add(1);
        }
        for p in rt::values(param_arr.begin_mut().__i, param_arr.end_mut().__i) {
            // Check that there are no MachineType::None()'s in the parameters.
            check_ne_3!(MachineType::None_(), p, c"MachineType::None() != p");
            *buffer.add(pos).m() = p;
            pos = pos.wrapping_add(1);
        }
        // DCHECK_EQ(buffer_size, pos);
        zone.make(Self::new(return_count, param_count, buffer))
    }
}

/// Helper classes for instantiating Signature objects to be callable from C.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CSignatureOf {
    pub base: CSignature,
    pub storage: [MachineType; 1],
}

rt::derives!(CSignatureOf, base: CSignature);

impl CSignatureOf {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<CSignature>().m() =
            CSignature::new(Self::RETURN_COUNT, Self::PARAM_COUNT, self.storage.p().cast());
        rt::construct_array(self.storage.p().cast::<MachineType>(), rt::len(self.storage.p()), |e_1| {
            *e_1.m() = MachineType::new()
        });
        if Self::RETURN_COUNT == 1 {
            self.m().storage[0] = machine_type_for_c_i32_i32();
        }
        if Self::PARAM_COUNT > 0 {
            rt::memcpy_inline(
                self.storage.p().cast::<MachineType>().add(Self::RETURN_COUNT).cast::<rt::c_void>(),
                PARAM_TYPES.p().data().cast::<rt::c_void>(),
                size_of::<MachineType>() * Self::PARAM_COUNT,
            );
        }
    }

    pub const RETURN_COUNT: usize = 1;

    pub const PARAM_COUNT: usize = 0;
}

pub static PARAM_TYPES: rt::Const<array_0<MachineType, 2>> = rt::Const::new(rt::zeroed());
