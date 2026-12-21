// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/test-signatures.h

use crate::src::codegen::signature::{FixedSizeSignature, FixedSizeSignature0, FunctionSig, SignatureBuilder};
use crate::src::wasm::value_type::{
    IndependentValueType, ValueType, WASM_EXTERN_REF, WASM_F32, WASM_F64, WASM_FUNC_REF, WASM_I32, WASM_I64, WASM_S128,
    WASM_VOID,
};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

/// A helper class with many useful signatures in order to simplify tests.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSignatures {
    pub _empty: u8,
}

impl TestSignatures {
    /// Empty signature.
    #[inline]
    pub unsafe fn v_v() -> Ptr<FunctionSig> { V_V_SIG.p().cast() }
}

pub static V_V_SIG: rt::Global<FixedSizeSignature0<ValueType>> = rt::Global::zeroed();

impl TestSignatures {
    /// Signatures with no return value.
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn v_i() -> Ptr<FunctionSig> {
        // Signatures with no return value.
        if V_I_SIG_GUARD.begin() {
            Self::make_sig_no_return(V_I_SIG.p(), WASM_I32);
            V_I_SIG_GUARD.end();
        }
        V_I_SIG.p().cast()
    }
}

#[cfg(feature = "tests")]
pub static V_I_SIG: rt::Global<FixedSizeSignature<ValueType, 0, 1, 1>> = rt::Global::zeroed();

pub static V_I_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn v_ii() -> Ptr<FunctionSig> {
        if V_II_SIG_GUARD.begin() {
            Self::make_sig_no_return_independent_value_type(V_II_SIG.p(), WASM_I32, WASM_I32);
            V_II_SIG_GUARD.end();
        }
        V_II_SIG.p().cast()
    }
}

#[cfg(feature = "tests")]
pub static V_II_SIG: rt::Global<FixedSizeSignature<ValueType, 0, 2, 2>> = rt::Global::zeroed();

pub static V_II_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn v_a() -> Ptr<FunctionSig> {
        if V_A_SIG_GUARD.begin() {
            Self::make_sig_no_return(V_A_SIG.p(), WASM_EXTERN_REF);
            V_A_SIG_GUARD.end();
        }
        V_A_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static V_A_SIG: rt::Global<FixedSizeSignature<ValueType, 0, 1, 1>> = rt::Global::zeroed();

pub static V_A_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn v_c() -> Ptr<FunctionSig> {
        if V_C_SIG_GUARD.begin() {
            Self::make_sig_no_return(V_C_SIG.p(), WASM_FUNC_REF);
            V_C_SIG_GUARD.end();
        }
        V_C_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static V_C_SIG: rt::Global<FixedSizeSignature<ValueType, 0, 1, 1>> = rt::Global::zeroed();

pub static V_C_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn v_d() -> Ptr<FunctionSig> {
        if V_D_SIG_GUARD.begin() {
            Self::make_sig_no_return(V_D_SIG.p(), WASM_F64);
            V_D_SIG_GUARD.end();
        }
        V_D_SIG.p().cast()
    }
}

#[cfg(feature = "tests")]
pub static V_D_SIG: rt::Global<FixedSizeSignature<ValueType, 0, 1, 1>> = rt::Global::zeroed();

pub static V_D_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    /// Returning one i32 value.
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn i_v() -> Ptr<FunctionSig> {
        // Returning one i32 value.
        if I_V_SIG_GUARD.begin() {
            Self::make_sig1_return_2(I_V_SIG.p(), WASM_I32.to_value_type());
            I_V_SIG_GUARD.end();
        }
        I_V_SIG.p().cast()
    }
}

pub static I_V_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 0, 1>> = rt::Global::zeroed();

pub static I_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn i_i() -> Ptr<FunctionSig> {
        if I_I_SIG_GUARD.begin() {
            Self::make_sig1_return(I_I_SIG.p(), WASM_I32.to_value_type(), WASM_I32);
            I_I_SIG_GUARD.end();
        }
        I_I_SIG.p().cast()
    }
}

#[cfg(feature = "tests")]
pub static I_I_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static I_I_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn i_ii() -> Ptr<FunctionSig> {
        if I_II_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(I_II_SIG.p(), WASM_I32.to_value_type(), WASM_I32, WASM_I32);
            I_II_SIG_GUARD.end();
        }
        I_II_SIG.p().cast()
    }
}

#[cfg(feature = "tests")]
pub static I_II_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 2, 3>> = rt::Global::zeroed();

pub static I_II_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn i_iii() -> Ptr<FunctionSig> {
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
        I_III_SIG.p().cast()
    }
}

pub static I_III_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 3, 4>> = rt::Global::zeroed();

pub static I_III_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_f() -> Ptr<FunctionSig> {
        if I_F_SIG_GUARD.begin() {
            Self::make_sig1_return(I_F_SIG.p(), WASM_I32.to_value_type(), WASM_F32);
            I_F_SIG_GUARD.end();
        }
        I_F_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static I_F_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static I_F_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_ff() -> Ptr<FunctionSig> {
        if I_FF_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(I_FF_SIG.p(), WASM_I32.to_value_type(), WASM_F32, WASM_F32);
            I_FF_SIG_GUARD.end();
        }
        I_FF_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static I_FF_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 2, 3>> = rt::Global::zeroed();

pub static I_FF_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_d() -> Ptr<FunctionSig> {
        if I_D_SIG_GUARD.begin() {
            Self::make_sig1_return(I_D_SIG.p(), WASM_I32.to_value_type(), WASM_F64);
            I_D_SIG_GUARD.end();
        }
        I_D_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static I_D_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static I_D_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_dd() -> Ptr<FunctionSig> {
        if I_DD_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(I_DD_SIG.p(), WASM_I32.to_value_type(), WASM_F64, WASM_F64);
            I_DD_SIG_GUARD.end();
        }
        I_DD_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static I_DD_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 2, 3>> = rt::Global::zeroed();

pub static I_DD_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_ll() -> Ptr<FunctionSig> {
        if I_LL_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(I_LL_SIG.p(), WASM_I32.to_value_type(), WASM_I64, WASM_I64);
            I_LL_SIG_GUARD.end();
        }
        I_LL_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static I_LL_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 2, 3>> = rt::Global::zeroed();

pub static I_LL_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_a() -> Ptr<FunctionSig> {
        if I_A_SIG_GUARD.begin() {
            Self::make_sig1_return(I_A_SIG.p(), WASM_I32.to_value_type(), WASM_EXTERN_REF);
            I_A_SIG_GUARD.end();
        }
        I_A_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static I_A_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static I_A_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_c() -> Ptr<FunctionSig> {
        if I_C_SIG_GUARD.begin() {
            Self::make_sig1_return(I_C_SIG.p(), WASM_I32.to_value_type(), WASM_FUNC_REF);
            I_C_SIG_GUARD.end();
        }
        I_C_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static I_C_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static I_C_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_s() -> Ptr<FunctionSig> {
        if I_S_SIG_GUARD.begin() {
            Self::make_sig1_return(I_S_SIG.p(), WASM_I32.to_value_type(), WASM_S128);
            I_S_SIG_GUARD.end();
        }
        I_S_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static I_S_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static I_S_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_di() -> Ptr<FunctionSig> {
        if I_DI_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(I_DI_SIG.p(), WASM_I32.to_value_type(), WASM_F64, WASM_I32);
            I_DI_SIG_GUARD.end();
        }
        I_DI_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static I_DI_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 2, 3>> = rt::Global::zeroed();

pub static I_DI_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    /// Returning one i64 value.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn l_v() -> Ptr<FunctionSig> {
        // Returning one i64 value.
        if L_V_SIG_GUARD.begin() {
            Self::make_sig1_return_2(L_V_SIG.p(), WASM_I64.to_value_type());
            L_V_SIG_GUARD.end();
        }
        L_V_SIG.p().cast()
    }
}

pub static L_V_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 0, 1>> = rt::Global::zeroed();

pub static L_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn l_a() -> Ptr<FunctionSig> {
        if L_A_SIG_GUARD.begin() {
            Self::make_sig1_return(L_A_SIG.p(), WASM_I64.to_value_type(), WASM_EXTERN_REF);
            L_A_SIG_GUARD.end();
        }
        L_A_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static L_A_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static L_A_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn l_c() -> Ptr<FunctionSig> {
        if L_C_SIG_GUARD.begin() {
            Self::make_sig1_return(L_C_SIG.p(), WASM_I64.to_value_type(), WASM_FUNC_REF);
            L_C_SIG_GUARD.end();
        }
        L_C_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static L_C_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static L_C_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn l_l() -> Ptr<FunctionSig> {
        if L_L_SIG_GUARD.begin() {
            Self::make_sig1_return(L_L_SIG.p(), WASM_I64.to_value_type(), WASM_I64);
            L_L_SIG_GUARD.end();
        }
        L_L_SIG.p().cast()
    }
}

#[cfg(feature = "tests")]
pub static L_L_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static L_L_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn l_ll() -> Ptr<FunctionSig> {
        if L_LL_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(L_LL_SIG.p(), WASM_I64.to_value_type(), WASM_I64, WASM_I64);
            L_LL_SIG_GUARD.end();
        }
        L_LL_SIG.p().cast()
    }
}

#[cfg(feature = "tests")]
pub static L_LL_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 2, 3>> = rt::Global::zeroed();

pub static L_LL_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    /// Returning one f32 value.
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn f_f() -> Ptr<FunctionSig> {
        // Returning one f32 value.
        if F_F_SIG_GUARD.begin() {
            Self::make_sig1_return(F_F_SIG.p(), WASM_F32.to_value_type(), WASM_F32);
            F_F_SIG_GUARD.end();
        }
        F_F_SIG.p().cast()
    }
}

#[cfg(feature = "tests")]
pub static F_F_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static F_F_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn f_ff() -> Ptr<FunctionSig> {
        if F_FF_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(F_FF_SIG.p(), WASM_F32.to_value_type(), WASM_F32, WASM_F32);
            F_FF_SIG_GUARD.end();
        }
        F_FF_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static F_FF_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 2, 3>> = rt::Global::zeroed();

pub static F_FF_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn f_v() -> Ptr<FunctionSig> {
        if F_V_SIG_GUARD.begin() {
            Self::make_sig1_return_2(F_V_SIG.p(), WASM_F32.to_value_type());
            F_V_SIG_GUARD.end();
        }
        F_V_SIG.p().cast()
    }
}

pub static F_V_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 0, 1>> = rt::Global::zeroed();

pub static F_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    /// Returning one f64 value.
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn d_d() -> Ptr<FunctionSig> {
        // Returning one f64 value.
        if D_D_SIG_GUARD.begin() {
            Self::make_sig1_return(D_D_SIG.p(), WASM_F64.to_value_type(), WASM_F64);
            D_D_SIG_GUARD.end();
        }
        D_D_SIG.p().cast()
    }
}

#[cfg(feature = "tests")]
pub static D_D_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static D_D_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn d_dd() -> Ptr<FunctionSig> {
        if D_DD_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(D_DD_SIG.p(), WASM_F64.to_value_type(), WASM_F64, WASM_F64);
            D_DD_SIG_GUARD.end();
        }
        D_DD_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static D_DD_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 2, 3>> = rt::Global::zeroed();

pub static D_DD_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn d_i() -> Ptr<FunctionSig> {
        if D_I_SIG_GUARD.begin() {
            Self::make_sig1_return(D_I_SIG.p(), WASM_F64.to_value_type(), WASM_I32);
            D_I_SIG_GUARD.end();
        }
        D_I_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static D_I_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static D_I_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn d_ii() -> Ptr<FunctionSig> {
        if D_II_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(D_II_SIG.p(), WASM_F64.to_value_type(), WASM_I32, WASM_I32);
            D_II_SIG_GUARD.end();
        }
        D_II_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static D_II_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 2, 3>> = rt::Global::zeroed();

pub static D_II_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn d_v() -> Ptr<FunctionSig> {
        if D_V_SIG_GUARD.begin() {
            Self::make_sig1_return_2(D_V_SIG.p(), WASM_F64.to_value_type());
            D_V_SIG_GUARD.end();
        }
        D_V_SIG.p().cast()
    }
}

pub static D_V_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 0, 1>> = rt::Global::zeroed();

pub static D_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn c_v() -> Ptr<FunctionSig> {
        if C_V_SIG_GUARD.begin() {
            Self::make_sig1_return_2(C_V_SIG.p(), WASM_FUNC_REF.to_value_type());
            C_V_SIG_GUARD.end();
        }
        C_V_SIG.p().cast()
    }
}

pub static C_V_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 0, 1>> = rt::Global::zeroed();

pub static C_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn a_a() -> Ptr<FunctionSig> {
        if A_A_SIG_GUARD.begin() {
            Self::make_sig1_return(A_A_SIG.p(), WASM_EXTERN_REF.to_value_type(), WASM_EXTERN_REF);
            A_A_SIG_GUARD.end();
        }
        A_A_SIG.p().cast()
    }
}

#[cfg(feature = "tests")]
pub static A_A_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static A_A_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn c_c() -> Ptr<FunctionSig> {
        if C_C_SIG_GUARD.begin() {
            Self::make_sig1_return(C_C_SIG.p(), WASM_FUNC_REF.to_value_type(), WASM_FUNC_REF);
            C_C_SIG_GUARD.end();
        }
        C_C_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static C_C_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static C_C_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn s_i() -> Ptr<FunctionSig> {
        if S_I_SIG_GUARD.begin() {
            Self::make_sig1_return(S_I_SIG.p(), WASM_S128.to_value_type(), WASM_I32);
            S_I_SIG_GUARD.end();
        }
        S_I_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static S_I_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static S_I_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    /// Multi-return.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn ii_v() -> Ptr<FunctionSig> {
        if II_V_SIG_GUARD.begin() {
            FixedSizeSignature0::<ValueType>::returns_with_2_return_types(II_V_SIG.p(), WASM_I32, WASM_I32);
            II_V_SIG_GUARD.end();
        }
        II_V_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static II_V_SIG: rt::Global<FixedSizeSignature<ValueType, 2, 0, 2>> = rt::Global::zeroed();

pub static II_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn iii_v() -> Ptr<FunctionSig> {
        if III_V_SIG_GUARD.begin() {
            FixedSizeSignature0::<ValueType>::returns_with_3_return_types(III_V_SIG.p(), WASM_I32, WASM_I32, WASM_I32);
            III_V_SIG_GUARD.end();
        }
        III_V_SIG.p().cast()
    }
}

#[cfg(feature = "unittests")]
pub static III_V_SIG: rt::Global<FixedSizeSignature<ValueType, 3, 0, 3>> = rt::Global::zeroed();

pub static III_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn many(zone: Ptr<Zone>, ret_: ValueType, param: ValueType, count: i32) -> Ptr<FunctionSig> {
        let builder = SignatureBuilder::<FunctionSig, ValueType>::new(
            zone,
            if WASM_VOID.eq(ret_) { 0i32 } else { 1i32 } as usize,
            count as usize,
        );
        if !WASM_VOID.eq(ret_) {
            builder.add_return(ret_);
        }
        for _ in 0..count {
            builder.add_param(param);
        }
        builder.get()
    }

    #[inline]
    pub unsafe fn make_sig_no_return<ParamTypes0: Copy>(
        ret: Ptr<FixedSizeSignature<ValueType, 0, 1, 1>>,
        param_types: ParamTypes0,
    ) where
        FixedSizeSignature0<ValueType>: Params<ParamTypes0>,
    {
        <FixedSizeSignature0<ValueType> as Params<ParamTypes0>>::params(ret, param_types);
    }

    #[inline]
    pub unsafe fn make_sig1_return<ParamTypes0: Copy>(
        ret: Ptr<FixedSizeSignature<ValueType, 1, 1, 2>>,
        return_type: ValueType,
        param_types: ParamTypes0,
    ) where
        FixedSizeSignature<ValueType, 1, 0, 1>: Params_2<ParamTypes0>,
    {
        rt::local!(FixedSizeSignature<ValueType, 1, 0, 1>, mut t = FixedSizeSignature0::<ValueType>::returns(return_type));
        <FixedSizeSignature<ValueType, 1, 0, 1> as Params_2<ParamTypes0>>::params(&t, ret, param_types);
    }

    #[inline]
    pub unsafe fn make_sig1_return_independent_value_type(
        ret: Ptr<FixedSizeSignature<ValueType, 1, 3, 4>>,
        return_type: ValueType,
        param_types: IndependentValueType,
        param_types_2: IndependentValueType,
        param_types_3: IndependentValueType,
    ) {
        rt::local!(FixedSizeSignature<ValueType, 1, 0, 1>, mut t = FixedSizeSignature0::<ValueType>::returns(return_type));
        t.params_with_3_param_types(ret, param_types, param_types_2, param_types_3);
    }
}

pub trait Params<ParamTypes0>: Sized {
    unsafe fn params(ret: Ptr<FixedSizeSignature<ValueType, 0, 1, 1>>, param_types: ParamTypes0);
}

pub trait Params_2<ParamTypes0>: Sized {
    unsafe fn params(&self, ret: Ptr<FixedSizeSignature<ValueType, 1, 1, 2>>, param_types: ParamTypes0);
}
