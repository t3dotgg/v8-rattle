// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/test-signatures.h

use crate::src::codegen::signature::{
    FixedSizeSignature0, FixedSizeSignature0ValueType1, FixedSizeSignature3ValueType, Signature,
    SignatureBuilderFunctionSig,
};
use crate::src::wasm::value_type::{
    IndependentHeapType, IndependentValueType, ValueType, WASM_EXTERN_REF, WASM_F32, WASM_F64, WASM_FUNC_REF, WASM_I32,
    WASM_I64, WASM_S128, WASM_VOID,
};
use crate::src::zone::zone::Zone;
#[cfg(feature = "tests")]
use crate::src::codegen::signature::{
    FixedSizeSignature1ValueType0, FixedSizeSignature1ValueType1, FixedSizeSignature2ValueType0,
    FixedSizeSignature2ValueType1, Params, Params_2,
};
#[cfg(feature = "unittests")]
use crate::src::codegen::signature::{FixedSizeSignature0ValueType2, FixedSizeSignature0ValueType3};

/// A helper class with many useful signatures in order to simplify tests.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSignatures {
    pub _empty: u8,
}

impl TestSignatures {
    /// Empty signature.
    #[inline]
    pub unsafe fn v_v() -> *mut Signature<ValueType> { V_V_SIG.p() as *mut Signature<ValueType> }
}

pub static V_V_SIG: rt::Global<FixedSizeSignature0<ValueType>> = rt::Global::zeroed();

impl TestSignatures {
    /// Signatures with no return value.
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn v_i() -> *mut Signature<ValueType> {
        // Signatures with no return value.
        if V_I_SIG_GUARD.begin() {
            Self::make_sig_no_return::<IndependentValueType>(V_I_SIG.p(), WASM_I32);
            V_I_SIG_GUARD.end();
        }
        V_I_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "tests")]
pub static V_I_SIG: rt::Global<FixedSizeSignature1ValueType0> = rt::Global::zeroed();

pub static V_I_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn v_ii() -> *mut Signature<ValueType> {
        if V_II_SIG_GUARD.begin() {
            Self::make_sig_no_return_independent_value_type(V_II_SIG.p(), WASM_I32, WASM_I32);
            V_II_SIG_GUARD.end();
        }
        V_II_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "tests")]
pub static V_II_SIG: rt::Global<FixedSizeSignature2ValueType0> = rt::Global::zeroed();

pub static V_II_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn v_a() -> *mut Signature<ValueType> {
        if V_A_SIG_GUARD.begin() {
            Self::make_sig_no_return::<IndependentHeapType>(V_A_SIG.p(), WASM_EXTERN_REF);
            V_A_SIG_GUARD.end();
        }
        V_A_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static V_A_SIG: rt::Global<FixedSizeSignature1ValueType0> = rt::Global::zeroed();

pub static V_A_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn v_c() -> *mut Signature<ValueType> {
        if V_C_SIG_GUARD.begin() {
            Self::make_sig_no_return::<IndependentHeapType>(V_C_SIG.p(), WASM_FUNC_REF);
            V_C_SIG_GUARD.end();
        }
        V_C_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static V_C_SIG: rt::Global<FixedSizeSignature1ValueType0> = rt::Global::zeroed();

pub static V_C_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn v_d() -> *mut Signature<ValueType> {
        if V_D_SIG_GUARD.begin() {
            Self::make_sig_no_return::<IndependentValueType>(V_D_SIG.p(), WASM_F64);
            V_D_SIG_GUARD.end();
        }
        V_D_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "tests")]
pub static V_D_SIG: rt::Global<FixedSizeSignature1ValueType0> = rt::Global::zeroed();

pub static V_D_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    /// Returning one i32 value.
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn i_v() -> *mut Signature<ValueType> {
        // Returning one i32 value.
        if I_V_SIG_GUARD.begin() {
            Self::make_sig1_return_2(I_V_SIG.p(), WASM_I32.to_value_type());
            I_V_SIG_GUARD.end();
        }
        I_V_SIG.p() as *mut Signature<ValueType>
    }
}

pub static I_V_SIG: rt::Global<FixedSizeSignature0ValueType1> = rt::Global::zeroed();

pub static I_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn i_i() -> *mut Signature<ValueType> {
        if I_I_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentValueType>(I_I_SIG.p(), WASM_I32.to_value_type(), WASM_I32);
            I_I_SIG_GUARD.end();
        }
        I_I_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "tests")]
pub static I_I_SIG: rt::Global<FixedSizeSignature1ValueType1> = rt::Global::zeroed();

pub static I_I_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn i_ii() -> *mut Signature<ValueType> {
        if I_II_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(I_II_SIG.p(), WASM_I32.to_value_type(), WASM_I32, WASM_I32);
            I_II_SIG_GUARD.end();
        }
        I_II_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "tests")]
pub static I_II_SIG: rt::Global<FixedSizeSignature2ValueType1> = rt::Global::zeroed();

pub static I_II_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn i_iii() -> *mut Signature<ValueType> {
        if I_III_SIG_GUARD.begin() {
            Self::make_sig1_return_independent_value_type(
                I_III_SIG.p(),
                WASM_I32.to_value_type(),
                WASM_I32,
                WASM_I32,
                WASM_I32,
            );
            I_III_SIG_GUARD.end();
        }
        I_III_SIG.p() as *mut Signature<ValueType>
    }
}

pub static I_III_SIG: rt::Global<FixedSizeSignature3ValueType> = rt::Global::zeroed();

pub static I_III_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_f() -> *mut Signature<ValueType> {
        if I_F_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentValueType>(I_F_SIG.p(), WASM_I32.to_value_type(), WASM_F32);
            I_F_SIG_GUARD.end();
        }
        I_F_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static I_F_SIG: rt::Global<FixedSizeSignature1ValueType1> = rt::Global::zeroed();

pub static I_F_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_ff() -> *mut Signature<ValueType> {
        if I_FF_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(I_FF_SIG.p(), WASM_I32.to_value_type(), WASM_F32, WASM_F32);
            I_FF_SIG_GUARD.end();
        }
        I_FF_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static I_FF_SIG: rt::Global<FixedSizeSignature2ValueType1> = rt::Global::zeroed();

pub static I_FF_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_d() -> *mut Signature<ValueType> {
        if I_D_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentValueType>(I_D_SIG.p(), WASM_I32.to_value_type(), WASM_F64);
            I_D_SIG_GUARD.end();
        }
        I_D_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static I_D_SIG: rt::Global<FixedSizeSignature1ValueType1> = rt::Global::zeroed();

pub static I_D_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_dd() -> *mut Signature<ValueType> {
        if I_DD_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(I_DD_SIG.p(), WASM_I32.to_value_type(), WASM_F64, WASM_F64);
            I_DD_SIG_GUARD.end();
        }
        I_DD_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static I_DD_SIG: rt::Global<FixedSizeSignature2ValueType1> = rt::Global::zeroed();

pub static I_DD_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_ll() -> *mut Signature<ValueType> {
        if I_LL_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(I_LL_SIG.p(), WASM_I32.to_value_type(), WASM_I64, WASM_I64);
            I_LL_SIG_GUARD.end();
        }
        I_LL_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static I_LL_SIG: rt::Global<FixedSizeSignature2ValueType1> = rt::Global::zeroed();

pub static I_LL_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_a() -> *mut Signature<ValueType> {
        if I_A_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentHeapType>(I_A_SIG.p(), WASM_I32.to_value_type(), WASM_EXTERN_REF);
            I_A_SIG_GUARD.end();
        }
        I_A_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static I_A_SIG: rt::Global<FixedSizeSignature1ValueType1> = rt::Global::zeroed();

pub static I_A_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_c() -> *mut Signature<ValueType> {
        if I_C_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentHeapType>(I_C_SIG.p(), WASM_I32.to_value_type(), WASM_FUNC_REF);
            I_C_SIG_GUARD.end();
        }
        I_C_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static I_C_SIG: rt::Global<FixedSizeSignature1ValueType1> = rt::Global::zeroed();

pub static I_C_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_s() -> *mut Signature<ValueType> {
        if I_S_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentValueType>(I_S_SIG.p(), WASM_I32.to_value_type(), WASM_S128);
            I_S_SIG_GUARD.end();
        }
        I_S_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static I_S_SIG: rt::Global<FixedSizeSignature1ValueType1> = rt::Global::zeroed();

pub static I_S_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_di() -> *mut Signature<ValueType> {
        if I_DI_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(I_DI_SIG.p(), WASM_I32.to_value_type(), WASM_F64, WASM_I32);
            I_DI_SIG_GUARD.end();
        }
        I_DI_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static I_DI_SIG: rt::Global<FixedSizeSignature2ValueType1> = rt::Global::zeroed();

pub static I_DI_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    /// Returning one i64 value.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn l_v() -> *mut Signature<ValueType> {
        // Returning one i64 value.
        if L_V_SIG_GUARD.begin() {
            Self::make_sig1_return_2(L_V_SIG.p(), WASM_I64.to_value_type());
            L_V_SIG_GUARD.end();
        }
        L_V_SIG.p() as *mut Signature<ValueType>
    }
}

pub static L_V_SIG: rt::Global<FixedSizeSignature0ValueType1> = rt::Global::zeroed();

pub static L_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn l_a() -> *mut Signature<ValueType> {
        if L_A_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentHeapType>(L_A_SIG.p(), WASM_I64.to_value_type(), WASM_EXTERN_REF);
            L_A_SIG_GUARD.end();
        }
        L_A_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static L_A_SIG: rt::Global<FixedSizeSignature1ValueType1> = rt::Global::zeroed();

pub static L_A_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn l_c() -> *mut Signature<ValueType> {
        if L_C_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentHeapType>(L_C_SIG.p(), WASM_I64.to_value_type(), WASM_FUNC_REF);
            L_C_SIG_GUARD.end();
        }
        L_C_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static L_C_SIG: rt::Global<FixedSizeSignature1ValueType1> = rt::Global::zeroed();

pub static L_C_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn l_l() -> *mut Signature<ValueType> {
        if L_L_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentValueType>(L_L_SIG.p(), WASM_I64.to_value_type(), WASM_I64);
            L_L_SIG_GUARD.end();
        }
        L_L_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "tests")]
pub static L_L_SIG: rt::Global<FixedSizeSignature1ValueType1> = rt::Global::zeroed();

pub static L_L_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn l_ll() -> *mut Signature<ValueType> {
        if L_LL_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(L_LL_SIG.p(), WASM_I64.to_value_type(), WASM_I64, WASM_I64);
            L_LL_SIG_GUARD.end();
        }
        L_LL_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "tests")]
pub static L_LL_SIG: rt::Global<FixedSizeSignature2ValueType1> = rt::Global::zeroed();

pub static L_LL_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    /// Returning one f32 value.
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn f_f() -> *mut Signature<ValueType> {
        // Returning one f32 value.
        if F_F_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentValueType>(F_F_SIG.p(), WASM_F32.to_value_type(), WASM_F32);
            F_F_SIG_GUARD.end();
        }
        F_F_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "tests")]
pub static F_F_SIG: rt::Global<FixedSizeSignature1ValueType1> = rt::Global::zeroed();

pub static F_F_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn f_ff() -> *mut Signature<ValueType> {
        if F_FF_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(F_FF_SIG.p(), WASM_F32.to_value_type(), WASM_F32, WASM_F32);
            F_FF_SIG_GUARD.end();
        }
        F_FF_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static F_FF_SIG: rt::Global<FixedSizeSignature2ValueType1> = rt::Global::zeroed();

pub static F_FF_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn f_v() -> *mut Signature<ValueType> {
        if F_V_SIG_GUARD.begin() {
            Self::make_sig1_return_2(F_V_SIG.p(), WASM_F32.to_value_type());
            F_V_SIG_GUARD.end();
        }
        F_V_SIG.p() as *mut Signature<ValueType>
    }
}

pub static F_V_SIG: rt::Global<FixedSizeSignature0ValueType1> = rt::Global::zeroed();

pub static F_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    /// Returning one f64 value.
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn d_d() -> *mut Signature<ValueType> {
        // Returning one f64 value.
        if D_D_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentValueType>(D_D_SIG.p(), WASM_F64.to_value_type(), WASM_F64);
            D_D_SIG_GUARD.end();
        }
        D_D_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "tests")]
pub static D_D_SIG: rt::Global<FixedSizeSignature1ValueType1> = rt::Global::zeroed();

pub static D_D_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn d_dd() -> *mut Signature<ValueType> {
        if D_DD_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(D_DD_SIG.p(), WASM_F64.to_value_type(), WASM_F64, WASM_F64);
            D_DD_SIG_GUARD.end();
        }
        D_DD_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static D_DD_SIG: rt::Global<FixedSizeSignature2ValueType1> = rt::Global::zeroed();

pub static D_DD_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn d_i() -> *mut Signature<ValueType> {
        if D_I_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentValueType>(D_I_SIG.p(), WASM_F64.to_value_type(), WASM_I32);
            D_I_SIG_GUARD.end();
        }
        D_I_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static D_I_SIG: rt::Global<FixedSizeSignature1ValueType1> = rt::Global::zeroed();

pub static D_I_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn d_ii() -> *mut Signature<ValueType> {
        if D_II_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(D_II_SIG.p(), WASM_F64.to_value_type(), WASM_I32, WASM_I32);
            D_II_SIG_GUARD.end();
        }
        D_II_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static D_II_SIG: rt::Global<FixedSizeSignature2ValueType1> = rt::Global::zeroed();

pub static D_II_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn d_v() -> *mut Signature<ValueType> {
        if D_V_SIG_GUARD.begin() {
            Self::make_sig1_return_2(D_V_SIG.p(), WASM_F64.to_value_type());
            D_V_SIG_GUARD.end();
        }
        D_V_SIG.p() as *mut Signature<ValueType>
    }
}

pub static D_V_SIG: rt::Global<FixedSizeSignature0ValueType1> = rt::Global::zeroed();

pub static D_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn c_v() -> *mut Signature<ValueType> {
        if C_V_SIG_GUARD.begin() {
            Self::make_sig1_return_2(C_V_SIG.p(), WASM_FUNC_REF.base.to_value_type());
            C_V_SIG_GUARD.end();
        }
        C_V_SIG.p() as *mut Signature<ValueType>
    }
}

pub static C_V_SIG: rt::Global<FixedSizeSignature0ValueType1> = rt::Global::zeroed();

pub static C_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn a_a() -> *mut Signature<ValueType> {
        if A_A_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentHeapType>(
                A_A_SIG.p(),
                WASM_EXTERN_REF.base.to_value_type(),
                WASM_EXTERN_REF,
            );
            A_A_SIG_GUARD.end();
        }
        A_A_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "tests")]
pub static A_A_SIG: rt::Global<FixedSizeSignature1ValueType1> = rt::Global::zeroed();

pub static A_A_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn c_c() -> *mut Signature<ValueType> {
        if C_C_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentHeapType>(
                C_C_SIG.p(),
                WASM_FUNC_REF.base.to_value_type(),
                WASM_FUNC_REF,
            );
            C_C_SIG_GUARD.end();
        }
        C_C_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static C_C_SIG: rt::Global<FixedSizeSignature1ValueType1> = rt::Global::zeroed();

pub static C_C_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn s_i() -> *mut Signature<ValueType> {
        if S_I_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentValueType>(S_I_SIG.p(), WASM_S128.to_value_type(), WASM_I32);
            S_I_SIG_GUARD.end();
        }
        S_I_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static S_I_SIG: rt::Global<FixedSizeSignature1ValueType1> = rt::Global::zeroed();

pub static S_I_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    /// Multi-return.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn ii_v() -> *mut Signature<ValueType> {
        if II_V_SIG_GUARD.begin() {
            FixedSizeSignature0::<ValueType>::returns_value_type(II_V_SIG.p(), WASM_I32, WASM_I32);
            II_V_SIG_GUARD.end();
        }
        II_V_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static II_V_SIG: rt::Global<FixedSizeSignature0ValueType2> = rt::Global::zeroed();

pub static II_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn iii_v() -> *mut Signature<ValueType> {
        if III_V_SIG_GUARD.begin() {
            FixedSizeSignature0::<ValueType>::returns_independent_value_type(
                III_V_SIG.p(),
                WASM_I32,
                WASM_I32,
                WASM_I32,
            );
            III_V_SIG_GUARD.end();
        }
        III_V_SIG.p() as *mut Signature<ValueType>
    }
}

#[cfg(feature = "unittests")]
pub static III_V_SIG: rt::Global<FixedSizeSignature0ValueType3> = rt::Global::zeroed();

pub static III_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn many(zone: *mut Zone, ret_: ValueType, param: ValueType, count: i32) -> *mut Signature<ValueType> {
        let mut builder = SignatureBuilderFunctionSig::new(
            zone,
            if WASM_VOID.base.eq(ret_) { 0i32 } else { 1i32 } as usize,
            count as usize,
        );
        if !WASM_VOID.base.eq(ret_) {
            SignatureBuilderFunctionSig::add_return(&raw mut builder, ret_);
        }
        for _ in 0..count {
            SignatureBuilderFunctionSig::add_param(&raw mut builder, param);
        }
        SignatureBuilderFunctionSig::get(&raw const builder)
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn make_sig_no_return<ParamTypes0: Copy>(
        ret: *mut FixedSizeSignature1ValueType0,
        param_types: ParamTypes0,
    ) where
        FixedSizeSignature0<ValueType>: Params_2<ParamTypes0>,
    {
        <FixedSizeSignature0<ValueType> as Params_2<ParamTypes0>>::params(ret, param_types);
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn make_sig1_return<ParamTypes0: Copy>(
        ret: *mut FixedSizeSignature1ValueType1,
        return_type: ValueType,
        param_types: ParamTypes0,
    ) where
        FixedSizeSignature0ValueType1: Params<ParamTypes0>,
    {
        {
            let mut t = rt::room!(FixedSizeSignature0ValueType1);
            FixedSizeSignature0::<ValueType>::returns(&raw mut t, return_type);
            <FixedSizeSignature0ValueType1 as Params<ParamTypes0>>::params(ret, &raw mut t, param_types);
        }
    }

    #[inline]
    pub unsafe fn make_sig1_return_independent_value_type(
        ret: *mut FixedSizeSignature3ValueType,
        return_type: ValueType,
        param_types: IndependentValueType,
        param_types_3: IndependentValueType,
        param_types_4: IndependentValueType,
    ) {
        {
            let mut t = rt::room!(FixedSizeSignature0ValueType1);
            FixedSizeSignature0::<ValueType>::returns(&raw mut t, return_type);
            FixedSizeSignature0ValueType1::params_independent_value_type(
                ret,
                &raw mut t,
                param_types,
                param_types_3,
                param_types_4,
            );
        }
    }
}
