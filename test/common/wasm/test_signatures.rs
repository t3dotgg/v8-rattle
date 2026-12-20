// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/test-signatures.h

use crate::src::codegen::signature::{FixedSizeSignature, FixedSizeSignature0, FunctionSig, SignatureBuilder};
use crate::src::wasm::value_type::{
    IndependentHeapType, IndependentValueType, ValueType, WASM_EXTERN_REF, WASM_F32, WASM_F64, WASM_FUNC_REF, WASM_I32,
    WASM_I64, WASM_S128, WASM_VOID,
};
use crate::src::zone::zone::Zone;

/// A helper class with many useful signatures in order to simplify tests.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSignatures {
    pub _empty: u8,
}

impl TestSignatures {
    /// Empty signature.
    #[inline]
    pub unsafe fn v_v() -> *mut FunctionSig { V_V_SIG.p() as *mut FunctionSig }
}

pub static V_V_SIG: rt::Global<FixedSizeSignature0<ValueType>> = rt::Global::zeroed();

impl TestSignatures {
    /// Signatures with no return value.
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn v_i() -> *mut FunctionSig {
        // Signatures with no return value.
        if V_I_SIG_GUARD.begin() {
            Self::make_sig_no_return::<IndependentValueType>(V_I_SIG.p(), WASM_I32);
            V_I_SIG_GUARD.end();
        }
        V_I_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "tests")]
pub static V_I_SIG: rt::Global<FixedSizeSignature<ValueType, 0, 1, 1>> = rt::Global::zeroed();

pub static V_I_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn v_ii() -> *mut FunctionSig {
        if V_II_SIG_GUARD.begin() {
            Self::make_sig_no_return_independent_value_type(V_II_SIG.p(), WASM_I32, WASM_I32);
            V_II_SIG_GUARD.end();
        }
        V_II_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "tests")]
pub static V_II_SIG: rt::Global<FixedSizeSignature<ValueType, 0, 2, 2>> = rt::Global::zeroed();

pub static V_II_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn v_a() -> *mut FunctionSig {
        if V_A_SIG_GUARD.begin() {
            Self::make_sig_no_return::<IndependentHeapType>(V_A_SIG.p(), WASM_EXTERN_REF);
            V_A_SIG_GUARD.end();
        }
        V_A_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static V_A_SIG: rt::Global<FixedSizeSignature<ValueType, 0, 1, 1>> = rt::Global::zeroed();

pub static V_A_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn v_c() -> *mut FunctionSig {
        if V_C_SIG_GUARD.begin() {
            Self::make_sig_no_return::<IndependentHeapType>(V_C_SIG.p(), WASM_FUNC_REF);
            V_C_SIG_GUARD.end();
        }
        V_C_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static V_C_SIG: rt::Global<FixedSizeSignature<ValueType, 0, 1, 1>> = rt::Global::zeroed();

pub static V_C_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn v_d() -> *mut FunctionSig {
        if V_D_SIG_GUARD.begin() {
            Self::make_sig_no_return::<IndependentValueType>(V_D_SIG.p(), WASM_F64);
            V_D_SIG_GUARD.end();
        }
        V_D_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "tests")]
pub static V_D_SIG: rt::Global<FixedSizeSignature<ValueType, 0, 1, 1>> = rt::Global::zeroed();

pub static V_D_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    /// Returning one i32 value.
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn i_v() -> *mut FunctionSig {
        // Returning one i32 value.
        if I_V_SIG_GUARD.begin() {
            Self::make_sig1_return_2(I_V_SIG.p(), WASM_I32.to_value_type());
            I_V_SIG_GUARD.end();
        }
        I_V_SIG.p() as *mut FunctionSig
    }
}

pub static I_V_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 0, 1>> = rt::Global::zeroed();

pub static I_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn i_i() -> *mut FunctionSig {
        if I_I_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentValueType>(I_I_SIG.p(), WASM_I32.to_value_type(), WASM_I32);
            I_I_SIG_GUARD.end();
        }
        I_I_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "tests")]
pub static I_I_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static I_I_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn i_ii() -> *mut FunctionSig {
        if I_II_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(I_II_SIG.p(), WASM_I32.to_value_type(), WASM_I32, WASM_I32);
            I_II_SIG_GUARD.end();
        }
        I_II_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "tests")]
pub static I_II_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 2, 3>> = rt::Global::zeroed();

pub static I_II_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn i_iii() -> *mut FunctionSig {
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
        I_III_SIG.p() as *mut FunctionSig
    }
}

pub static I_III_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 3, 4>> = rt::Global::zeroed();

pub static I_III_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_f() -> *mut FunctionSig {
        if I_F_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentValueType>(I_F_SIG.p(), WASM_I32.to_value_type(), WASM_F32);
            I_F_SIG_GUARD.end();
        }
        I_F_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static I_F_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static I_F_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_ff() -> *mut FunctionSig {
        if I_FF_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(I_FF_SIG.p(), WASM_I32.to_value_type(), WASM_F32, WASM_F32);
            I_FF_SIG_GUARD.end();
        }
        I_FF_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static I_FF_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 2, 3>> = rt::Global::zeroed();

pub static I_FF_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_d() -> *mut FunctionSig {
        if I_D_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentValueType>(I_D_SIG.p(), WASM_I32.to_value_type(), WASM_F64);
            I_D_SIG_GUARD.end();
        }
        I_D_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static I_D_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static I_D_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_dd() -> *mut FunctionSig {
        if I_DD_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(I_DD_SIG.p(), WASM_I32.to_value_type(), WASM_F64, WASM_F64);
            I_DD_SIG_GUARD.end();
        }
        I_DD_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static I_DD_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 2, 3>> = rt::Global::zeroed();

pub static I_DD_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_ll() -> *mut FunctionSig {
        if I_LL_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(I_LL_SIG.p(), WASM_I32.to_value_type(), WASM_I64, WASM_I64);
            I_LL_SIG_GUARD.end();
        }
        I_LL_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static I_LL_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 2, 3>> = rt::Global::zeroed();

pub static I_LL_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_a() -> *mut FunctionSig {
        if I_A_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentHeapType>(I_A_SIG.p(), WASM_I32.to_value_type(), WASM_EXTERN_REF);
            I_A_SIG_GUARD.end();
        }
        I_A_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static I_A_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static I_A_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_c() -> *mut FunctionSig {
        if I_C_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentHeapType>(I_C_SIG.p(), WASM_I32.to_value_type(), WASM_FUNC_REF);
            I_C_SIG_GUARD.end();
        }
        I_C_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static I_C_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static I_C_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_s() -> *mut FunctionSig {
        if I_S_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentValueType>(I_S_SIG.p(), WASM_I32.to_value_type(), WASM_S128);
            I_S_SIG_GUARD.end();
        }
        I_S_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static I_S_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static I_S_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn i_di() -> *mut FunctionSig {
        if I_DI_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(I_DI_SIG.p(), WASM_I32.to_value_type(), WASM_F64, WASM_I32);
            I_DI_SIG_GUARD.end();
        }
        I_DI_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static I_DI_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 2, 3>> = rt::Global::zeroed();

pub static I_DI_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    /// Returning one i64 value.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn l_v() -> *mut FunctionSig {
        // Returning one i64 value.
        if L_V_SIG_GUARD.begin() {
            Self::make_sig1_return_2(L_V_SIG.p(), WASM_I64.to_value_type());
            L_V_SIG_GUARD.end();
        }
        L_V_SIG.p() as *mut FunctionSig
    }
}

pub static L_V_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 0, 1>> = rt::Global::zeroed();

pub static L_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn l_a() -> *mut FunctionSig {
        if L_A_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentHeapType>(L_A_SIG.p(), WASM_I64.to_value_type(), WASM_EXTERN_REF);
            L_A_SIG_GUARD.end();
        }
        L_A_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static L_A_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static L_A_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn l_c() -> *mut FunctionSig {
        if L_C_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentHeapType>(L_C_SIG.p(), WASM_I64.to_value_type(), WASM_FUNC_REF);
            L_C_SIG_GUARD.end();
        }
        L_C_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static L_C_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static L_C_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn l_l() -> *mut FunctionSig {
        if L_L_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentValueType>(L_L_SIG.p(), WASM_I64.to_value_type(), WASM_I64);
            L_L_SIG_GUARD.end();
        }
        L_L_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "tests")]
pub static L_L_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static L_L_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn l_ll() -> *mut FunctionSig {
        if L_LL_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(L_LL_SIG.p(), WASM_I64.to_value_type(), WASM_I64, WASM_I64);
            L_LL_SIG_GUARD.end();
        }
        L_LL_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "tests")]
pub static L_LL_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 2, 3>> = rt::Global::zeroed();

pub static L_LL_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    /// Returning one f32 value.
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn f_f() -> *mut FunctionSig {
        // Returning one f32 value.
        if F_F_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentValueType>(F_F_SIG.p(), WASM_F32.to_value_type(), WASM_F32);
            F_F_SIG_GUARD.end();
        }
        F_F_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "tests")]
pub static F_F_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static F_F_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn f_ff() -> *mut FunctionSig {
        if F_FF_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(F_FF_SIG.p(), WASM_F32.to_value_type(), WASM_F32, WASM_F32);
            F_FF_SIG_GUARD.end();
        }
        F_FF_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static F_FF_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 2, 3>> = rt::Global::zeroed();

pub static F_FF_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn f_v() -> *mut FunctionSig {
        if F_V_SIG_GUARD.begin() {
            Self::make_sig1_return_2(F_V_SIG.p(), WASM_F32.to_value_type());
            F_V_SIG_GUARD.end();
        }
        F_V_SIG.p() as *mut FunctionSig
    }
}

pub static F_V_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 0, 1>> = rt::Global::zeroed();

pub static F_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    /// Returning one f64 value.
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn d_d() -> *mut FunctionSig {
        // Returning one f64 value.
        if D_D_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentValueType>(D_D_SIG.p(), WASM_F64.to_value_type(), WASM_F64);
            D_D_SIG_GUARD.end();
        }
        D_D_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "tests")]
pub static D_D_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static D_D_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn d_dd() -> *mut FunctionSig {
        if D_DD_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(D_DD_SIG.p(), WASM_F64.to_value_type(), WASM_F64, WASM_F64);
            D_DD_SIG_GUARD.end();
        }
        D_DD_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static D_DD_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 2, 3>> = rt::Global::zeroed();

pub static D_DD_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn d_i() -> *mut FunctionSig {
        if D_I_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentValueType>(D_I_SIG.p(), WASM_F64.to_value_type(), WASM_I32);
            D_I_SIG_GUARD.end();
        }
        D_I_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static D_I_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static D_I_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn d_ii() -> *mut FunctionSig {
        if D_II_SIG_GUARD.begin() {
            Self::make_sig1_return_value_type(D_II_SIG.p(), WASM_F64.to_value_type(), WASM_I32, WASM_I32);
            D_II_SIG_GUARD.end();
        }
        D_II_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static D_II_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 2, 3>> = rt::Global::zeroed();

pub static D_II_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn d_v() -> *mut FunctionSig {
        if D_V_SIG_GUARD.begin() {
            Self::make_sig1_return_2(D_V_SIG.p(), WASM_F64.to_value_type());
            D_V_SIG_GUARD.end();
        }
        D_V_SIG.p() as *mut FunctionSig
    }
}

pub static D_V_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 0, 1>> = rt::Global::zeroed();

pub static D_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn c_v() -> *mut FunctionSig {
        if C_V_SIG_GUARD.begin() {
            Self::make_sig1_return_2(C_V_SIG.p(), WASM_FUNC_REF.base.to_value_type());
            C_V_SIG_GUARD.end();
        }
        C_V_SIG.p() as *mut FunctionSig
    }
}

pub static C_V_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 0, 1>> = rt::Global::zeroed();

pub static C_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn a_a() -> *mut FunctionSig {
        if A_A_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentHeapType>(
                A_A_SIG.p(),
                WASM_EXTERN_REF.base.to_value_type(),
                WASM_EXTERN_REF,
            );
            A_A_SIG_GUARD.end();
        }
        A_A_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "tests")]
pub static A_A_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static A_A_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn c_c() -> *mut FunctionSig {
        if C_C_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentHeapType>(
                C_C_SIG.p(),
                WASM_FUNC_REF.base.to_value_type(),
                WASM_FUNC_REF,
            );
            C_C_SIG_GUARD.end();
        }
        C_C_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static C_C_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static C_C_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn s_i() -> *mut FunctionSig {
        if S_I_SIG_GUARD.begin() {
            Self::make_sig1_return::<IndependentValueType>(S_I_SIG.p(), WASM_S128.to_value_type(), WASM_I32);
            S_I_SIG_GUARD.end();
        }
        S_I_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static S_I_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 1, 2>> = rt::Global::zeroed();

pub static S_I_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    /// Multi-return.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn ii_v() -> *mut FunctionSig {
        if II_V_SIG_GUARD.begin() {
            FixedSizeSignature0::<ValueType>::returns_value_type(II_V_SIG.p(), WASM_I32, WASM_I32);
            II_V_SIG_GUARD.end();
        }
        II_V_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static II_V_SIG: rt::Global<FixedSizeSignature<ValueType, 2, 0, 2>> = rt::Global::zeroed();

pub static II_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn iii_v() -> *mut FunctionSig {
        if III_V_SIG_GUARD.begin() {
            FixedSizeSignature0::<ValueType>::returns_independent_value_type(
                III_V_SIG.p(),
                WASM_I32,
                WASM_I32,
                WASM_I32,
            );
            III_V_SIG_GUARD.end();
        }
        III_V_SIG.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static III_V_SIG: rt::Global<FixedSizeSignature<ValueType, 3, 0, 3>> = rt::Global::zeroed();

pub static III_V_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn many(zone: *mut Zone, ret_: ValueType, param: ValueType, count: i32) -> *mut FunctionSig {
        let mut builder = SignatureBuilder::<FunctionSig, ValueType>::new(
            zone,
            if WASM_VOID.base.eq(ret_) { 0i32 } else { 1i32 } as usize,
            count as usize,
        );
        if !WASM_VOID.base.eq(ret_) {
            SignatureBuilder::<FunctionSig, ValueType>::add_return(&raw mut builder, ret_);
        }
        for _ in 0..count {
            SignatureBuilder::<FunctionSig, ValueType>::add_param(&raw mut builder, param);
        }
        SignatureBuilder::<FunctionSig, ValueType>::get(&raw const builder)
    }

    #[inline]
    pub unsafe fn make_sig_no_return<ParamTypes0: Copy>(
        ret: *mut FixedSizeSignature<ValueType, 0, 1, 1>,
        param_types: ParamTypes0,
    ) where
        FixedSizeSignature0<ValueType>: Params<ParamTypes0>,
    {
        <FixedSizeSignature0<ValueType> as Params<ParamTypes0>>::params(ret, param_types);
    }

    #[inline]
    pub unsafe fn make_sig1_return<ParamTypes0: Copy>(
        ret: *mut FixedSizeSignature<ValueType, 1, 1, 2>,
        return_type: ValueType,
        param_types: ParamTypes0,
    ) where
        FixedSizeSignature<ValueType, 1, 0, 1>: Params_2<ParamTypes0>,
    {
        {
            let mut t = rt::room!(FixedSizeSignature<ValueType, 1, 0, 1>);
            FixedSizeSignature0::<ValueType>::returns(&raw mut t, return_type);
            <FixedSizeSignature<ValueType, 1, 0, 1> as Params_2<ParamTypes0>>::params(ret, &raw mut t, param_types);
        }
    }

    #[inline]
    pub unsafe fn make_sig1_return_independent_value_type(
        ret: *mut FixedSizeSignature<ValueType, 1, 3, 4>,
        return_type: ValueType,
        param_types: IndependentValueType,
        param_types_2: IndependentValueType,
        param_types_3: IndependentValueType,
    ) {
        {
            let mut t = rt::room!(FixedSizeSignature<ValueType, 1, 0, 1>);
            FixedSizeSignature0::<ValueType>::returns(&raw mut t, return_type);
            FixedSizeSignature::<ValueType, 1, 0, 1>::params_independent_value_type(
                ret,
                &raw mut t,
                param_types,
                param_types_2,
                param_types_3,
            );
        }
    }
}

pub trait Params<ParamTypes0>: Sized {
    unsafe fn params(ret: *mut FixedSizeSignature<ValueType, 0, 1, 1>, param_types: ParamTypes0);
}

pub trait Params_2<ParamTypes0>: Sized {
    unsafe fn params(
        ret: *mut FixedSizeSignature<ValueType, 1, 1, 2>,
        this: *const FixedSizeSignature<ValueType, 1, 0, 1>,
        param_types: ParamTypes0,
    );
}
