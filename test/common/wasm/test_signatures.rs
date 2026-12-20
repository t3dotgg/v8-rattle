// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/test-signatures.h

use crate::src::codegen::signature::{
    FixedSizeSignature_ValueType, FixedSizeSignature_ValueType_1, FixedSizeSignature_ValueType_1_3, FunctionSig,
    SignatureBuilder_FunctionSig_ValueType,
};
use crate::src::wasm::value_type::{
    IndependentHeapType, IndependentValueType, ValueType, kWasmExternRef, kWasmF32, kWasmF64, kWasmFuncRef, kWasmI32,
    kWasmI64, kWasmS128, kWasmVoid,
};
use crate::src::zone::zone::Zone;
use crate::test_::shared::copies::src::codegen::signature::{
    FixedSizeSignature_ValueType_0_1, FixedSizeSignature_ValueType_0_2, FixedSizeSignature_ValueType_1_1,
    FixedSizeSignature_ValueType_1_2,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::codegen::signature::{
    FixedSizeSignature_ValueType_2, FixedSizeSignature_ValueType_3,
};

// A helper class with many useful signatures in order to simplify tests.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSignatures {
    pub _empty: u8,
}

impl TestSignatures {
    // Empty signature.
    #[inline]
    pub unsafe fn v_v() -> *mut FunctionSig { TestSignatures_v_v_kSig.p() as *mut FunctionSig }
}

pub static TestSignatures_v_v_kSig: rt::Global<FixedSizeSignature_ValueType> = rt::Global::zeroed();

pub static TestSignatures_v_i_kSig: rt::Global<FixedSizeSignature_ValueType_0_1> = rt::Global::zeroed();

pub static TestSignatures_v_i_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn v_i() -> *mut FunctionSig {
        if TestSignatures_v_i_kSig_guard.begin() {
            Self::MakeSigNoReturn_IndependentValueType(TestSignatures_v_i_kSig.p(), kWasmI32);
            TestSignatures_v_i_kSig_guard.end();
        }
        TestSignatures_v_i_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_v_ii_kSig: rt::Global<FixedSizeSignature_ValueType_0_2> = rt::Global::zeroed();

pub static TestSignatures_v_ii_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn v_ii() -> *mut FunctionSig {
        if TestSignatures_v_ii_kSig_guard.begin() {
            Self::MakeSigNoReturn_58f1(TestSignatures_v_ii_kSig.p(), kWasmI32, kWasmI32);
            TestSignatures_v_ii_kSig_guard.end();
        }
        TestSignatures_v_ii_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_v_a_kSig: rt::Global<FixedSizeSignature_ValueType_0_1> = rt::Global::zeroed();

pub static TestSignatures_v_a_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn v_a() -> *mut FunctionSig {
        if TestSignatures_v_a_kSig_guard.begin() {
            Self::MakeSigNoReturn_IndependentHeapType(TestSignatures_v_a_kSig.p(), kWasmExternRef);
            TestSignatures_v_a_kSig_guard.end();
        }
        TestSignatures_v_a_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_v_c_kSig: rt::Global<FixedSizeSignature_ValueType_0_1> = rt::Global::zeroed();

pub static TestSignatures_v_c_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn v_c() -> *mut FunctionSig {
        if TestSignatures_v_c_kSig_guard.begin() {
            Self::MakeSigNoReturn_IndependentHeapType(TestSignatures_v_c_kSig.p(), kWasmFuncRef);
            TestSignatures_v_c_kSig_guard.end();
        }
        TestSignatures_v_c_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_v_d_kSig: rt::Global<FixedSizeSignature_ValueType_0_1> = rt::Global::zeroed();

pub static TestSignatures_v_d_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn v_d() -> *mut FunctionSig {
        if TestSignatures_v_d_kSig_guard.begin() {
            Self::MakeSigNoReturn_IndependentValueType(TestSignatures_v_d_kSig.p(), kWasmF64);
            TestSignatures_v_d_kSig_guard.end();
        }
        TestSignatures_v_d_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_i_v_kSig: rt::Global<FixedSizeSignature_ValueType_1> = rt::Global::zeroed();

pub static TestSignatures_i_v_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn i_v() -> *mut FunctionSig {
        if TestSignatures_i_v_kSig_guard.begin() {
            Self::MakeSig1Return(TestSignatures_i_v_kSig.p(), kWasmI32.to_ValueType());
            TestSignatures_i_v_kSig_guard.end();
        }
        TestSignatures_i_v_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_i_i_kSig: rt::Global<FixedSizeSignature_ValueType_1_1> = rt::Global::zeroed();

pub static TestSignatures_i_i_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn i_i() -> *mut FunctionSig {
        if TestSignatures_i_i_kSig_guard.begin() {
            Self::MakeSig1Return_IndependentValueType(TestSignatures_i_i_kSig.p(), kWasmI32.to_ValueType(), kWasmI32);
            TestSignatures_i_i_kSig_guard.end();
        }
        TestSignatures_i_i_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_i_ii_kSig: rt::Global<FixedSizeSignature_ValueType_1_2> = rt::Global::zeroed();

pub static TestSignatures_i_ii_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn i_ii() -> *mut FunctionSig {
        if TestSignatures_i_ii_kSig_guard.begin() {
            Self::MakeSig1Return_6893(TestSignatures_i_ii_kSig.p(), kWasmI32.to_ValueType(), kWasmI32, kWasmI32);
            TestSignatures_i_ii_kSig_guard.end();
        }
        TestSignatures_i_ii_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_i_iii_kSig: rt::Global<FixedSizeSignature_ValueType_1_3> = rt::Global::zeroed();

pub static TestSignatures_i_iii_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn i_iii() -> *mut FunctionSig {
        if TestSignatures_i_iii_kSig_guard.begin() {
            Self::MakeSig1Return_d226(
                TestSignatures_i_iii_kSig.p(),
                kWasmI32.to_ValueType(),
                kWasmI32,
                kWasmI32,
                kWasmI32,
            );
            TestSignatures_i_iii_kSig_guard.end();
        }
        TestSignatures_i_iii_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_i_f_kSig: rt::Global<FixedSizeSignature_ValueType_1_1> = rt::Global::zeroed();

pub static TestSignatures_i_f_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn i_f() -> *mut FunctionSig {
        if TestSignatures_i_f_kSig_guard.begin() {
            Self::MakeSig1Return_IndependentValueType(TestSignatures_i_f_kSig.p(), kWasmI32.to_ValueType(), kWasmF32);
            TestSignatures_i_f_kSig_guard.end();
        }
        TestSignatures_i_f_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_i_ff_kSig: rt::Global<FixedSizeSignature_ValueType_1_2> = rt::Global::zeroed();

pub static TestSignatures_i_ff_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn i_ff() -> *mut FunctionSig {
        if TestSignatures_i_ff_kSig_guard.begin() {
            Self::MakeSig1Return_6893(TestSignatures_i_ff_kSig.p(), kWasmI32.to_ValueType(), kWasmF32, kWasmF32);
            TestSignatures_i_ff_kSig_guard.end();
        }
        TestSignatures_i_ff_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_i_d_kSig: rt::Global<FixedSizeSignature_ValueType_1_1> = rt::Global::zeroed();

pub static TestSignatures_i_d_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn i_d() -> *mut FunctionSig {
        if TestSignatures_i_d_kSig_guard.begin() {
            Self::MakeSig1Return_IndependentValueType(TestSignatures_i_d_kSig.p(), kWasmI32.to_ValueType(), kWasmF64);
            TestSignatures_i_d_kSig_guard.end();
        }
        TestSignatures_i_d_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_i_dd_kSig: rt::Global<FixedSizeSignature_ValueType_1_2> = rt::Global::zeroed();

pub static TestSignatures_i_dd_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn i_dd() -> *mut FunctionSig {
        if TestSignatures_i_dd_kSig_guard.begin() {
            Self::MakeSig1Return_6893(TestSignatures_i_dd_kSig.p(), kWasmI32.to_ValueType(), kWasmF64, kWasmF64);
            TestSignatures_i_dd_kSig_guard.end();
        }
        TestSignatures_i_dd_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_i_ll_kSig: rt::Global<FixedSizeSignature_ValueType_1_2> = rt::Global::zeroed();

pub static TestSignatures_i_ll_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn i_ll() -> *mut FunctionSig {
        if TestSignatures_i_ll_kSig_guard.begin() {
            Self::MakeSig1Return_6893(TestSignatures_i_ll_kSig.p(), kWasmI32.to_ValueType(), kWasmI64, kWasmI64);
            TestSignatures_i_ll_kSig_guard.end();
        }
        TestSignatures_i_ll_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_i_a_kSig: rt::Global<FixedSizeSignature_ValueType_1_1> = rt::Global::zeroed();

pub static TestSignatures_i_a_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn i_a() -> *mut FunctionSig {
        if TestSignatures_i_a_kSig_guard.begin() {
            Self::MakeSig1Return_IndependentHeapType(
                TestSignatures_i_a_kSig.p(),
                kWasmI32.to_ValueType(),
                kWasmExternRef,
            );
            TestSignatures_i_a_kSig_guard.end();
        }
        TestSignatures_i_a_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_i_c_kSig: rt::Global<FixedSizeSignature_ValueType_1_1> = rt::Global::zeroed();

pub static TestSignatures_i_c_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn i_c() -> *mut FunctionSig {
        if TestSignatures_i_c_kSig_guard.begin() {
            Self::MakeSig1Return_IndependentHeapType(
                TestSignatures_i_c_kSig.p(),
                kWasmI32.to_ValueType(),
                kWasmFuncRef,
            );
            TestSignatures_i_c_kSig_guard.end();
        }
        TestSignatures_i_c_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_i_s_kSig: rt::Global<FixedSizeSignature_ValueType_1_1> = rt::Global::zeroed();

pub static TestSignatures_i_s_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn i_s() -> *mut FunctionSig {
        if TestSignatures_i_s_kSig_guard.begin() {
            Self::MakeSig1Return_IndependentValueType(TestSignatures_i_s_kSig.p(), kWasmI32.to_ValueType(), kWasmS128);
            TestSignatures_i_s_kSig_guard.end();
        }
        TestSignatures_i_s_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_i_di_kSig: rt::Global<FixedSizeSignature_ValueType_1_2> = rt::Global::zeroed();

pub static TestSignatures_i_di_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn i_di() -> *mut FunctionSig {
        if TestSignatures_i_di_kSig_guard.begin() {
            Self::MakeSig1Return_6893(TestSignatures_i_di_kSig.p(), kWasmI32.to_ValueType(), kWasmF64, kWasmI32);
            TestSignatures_i_di_kSig_guard.end();
        }
        TestSignatures_i_di_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_l_v_kSig: rt::Global<FixedSizeSignature_ValueType_1> = rt::Global::zeroed();

pub static TestSignatures_l_v_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn l_v() -> *mut FunctionSig {
        if TestSignatures_l_v_kSig_guard.begin() {
            Self::MakeSig1Return(TestSignatures_l_v_kSig.p(), kWasmI64.to_ValueType());
            TestSignatures_l_v_kSig_guard.end();
        }
        TestSignatures_l_v_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_l_a_kSig: rt::Global<FixedSizeSignature_ValueType_1_1> = rt::Global::zeroed();

pub static TestSignatures_l_a_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn l_a() -> *mut FunctionSig {
        if TestSignatures_l_a_kSig_guard.begin() {
            Self::MakeSig1Return_IndependentHeapType(
                TestSignatures_l_a_kSig.p(),
                kWasmI64.to_ValueType(),
                kWasmExternRef,
            );
            TestSignatures_l_a_kSig_guard.end();
        }
        TestSignatures_l_a_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_l_c_kSig: rt::Global<FixedSizeSignature_ValueType_1_1> = rt::Global::zeroed();

pub static TestSignatures_l_c_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn l_c() -> *mut FunctionSig {
        if TestSignatures_l_c_kSig_guard.begin() {
            Self::MakeSig1Return_IndependentHeapType(
                TestSignatures_l_c_kSig.p(),
                kWasmI64.to_ValueType(),
                kWasmFuncRef,
            );
            TestSignatures_l_c_kSig_guard.end();
        }
        TestSignatures_l_c_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_l_l_kSig: rt::Global<FixedSizeSignature_ValueType_1_1> = rt::Global::zeroed();

pub static TestSignatures_l_l_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn l_l() -> *mut FunctionSig {
        if TestSignatures_l_l_kSig_guard.begin() {
            Self::MakeSig1Return_IndependentValueType(TestSignatures_l_l_kSig.p(), kWasmI64.to_ValueType(), kWasmI64);
            TestSignatures_l_l_kSig_guard.end();
        }
        TestSignatures_l_l_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_l_ll_kSig: rt::Global<FixedSizeSignature_ValueType_1_2> = rt::Global::zeroed();

pub static TestSignatures_l_ll_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn l_ll() -> *mut FunctionSig {
        if TestSignatures_l_ll_kSig_guard.begin() {
            Self::MakeSig1Return_6893(TestSignatures_l_ll_kSig.p(), kWasmI64.to_ValueType(), kWasmI64, kWasmI64);
            TestSignatures_l_ll_kSig_guard.end();
        }
        TestSignatures_l_ll_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_f_f_kSig: rt::Global<FixedSizeSignature_ValueType_1_1> = rt::Global::zeroed();

pub static TestSignatures_f_f_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn f_f() -> *mut FunctionSig {
        if TestSignatures_f_f_kSig_guard.begin() {
            Self::MakeSig1Return_IndependentValueType(TestSignatures_f_f_kSig.p(), kWasmF32.to_ValueType(), kWasmF32);
            TestSignatures_f_f_kSig_guard.end();
        }
        TestSignatures_f_f_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_f_ff_kSig: rt::Global<FixedSizeSignature_ValueType_1_2> = rt::Global::zeroed();

pub static TestSignatures_f_ff_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn f_ff() -> *mut FunctionSig {
        if TestSignatures_f_ff_kSig_guard.begin() {
            Self::MakeSig1Return_6893(TestSignatures_f_ff_kSig.p(), kWasmF32.to_ValueType(), kWasmF32, kWasmF32);
            TestSignatures_f_ff_kSig_guard.end();
        }
        TestSignatures_f_ff_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_f_v_kSig: rt::Global<FixedSizeSignature_ValueType_1> = rt::Global::zeroed();

pub static TestSignatures_f_v_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn f_v() -> *mut FunctionSig {
        if TestSignatures_f_v_kSig_guard.begin() {
            Self::MakeSig1Return(TestSignatures_f_v_kSig.p(), kWasmF32.to_ValueType());
            TestSignatures_f_v_kSig_guard.end();
        }
        TestSignatures_f_v_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_d_d_kSig: rt::Global<FixedSizeSignature_ValueType_1_1> = rt::Global::zeroed();

pub static TestSignatures_d_d_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn d_d() -> *mut FunctionSig {
        if TestSignatures_d_d_kSig_guard.begin() {
            Self::MakeSig1Return_IndependentValueType(TestSignatures_d_d_kSig.p(), kWasmF64.to_ValueType(), kWasmF64);
            TestSignatures_d_d_kSig_guard.end();
        }
        TestSignatures_d_d_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_d_dd_kSig: rt::Global<FixedSizeSignature_ValueType_1_2> = rt::Global::zeroed();

pub static TestSignatures_d_dd_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn d_dd() -> *mut FunctionSig {
        if TestSignatures_d_dd_kSig_guard.begin() {
            Self::MakeSig1Return_6893(TestSignatures_d_dd_kSig.p(), kWasmF64.to_ValueType(), kWasmF64, kWasmF64);
            TestSignatures_d_dd_kSig_guard.end();
        }
        TestSignatures_d_dd_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_d_i_kSig: rt::Global<FixedSizeSignature_ValueType_1_1> = rt::Global::zeroed();

pub static TestSignatures_d_i_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn d_i() -> *mut FunctionSig {
        if TestSignatures_d_i_kSig_guard.begin() {
            Self::MakeSig1Return_IndependentValueType(TestSignatures_d_i_kSig.p(), kWasmF64.to_ValueType(), kWasmI32);
            TestSignatures_d_i_kSig_guard.end();
        }
        TestSignatures_d_i_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_d_ii_kSig: rt::Global<FixedSizeSignature_ValueType_1_2> = rt::Global::zeroed();

pub static TestSignatures_d_ii_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn d_ii() -> *mut FunctionSig {
        if TestSignatures_d_ii_kSig_guard.begin() {
            Self::MakeSig1Return_6893(TestSignatures_d_ii_kSig.p(), kWasmF64.to_ValueType(), kWasmI32, kWasmI32);
            TestSignatures_d_ii_kSig_guard.end();
        }
        TestSignatures_d_ii_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_d_v_kSig: rt::Global<FixedSizeSignature_ValueType_1> = rt::Global::zeroed();

pub static TestSignatures_d_v_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn d_v() -> *mut FunctionSig {
        if TestSignatures_d_v_kSig_guard.begin() {
            Self::MakeSig1Return(TestSignatures_d_v_kSig.p(), kWasmF64.to_ValueType());
            TestSignatures_d_v_kSig_guard.end();
        }
        TestSignatures_d_v_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_c_v_kSig: rt::Global<FixedSizeSignature_ValueType_1> = rt::Global::zeroed();

pub static TestSignatures_c_v_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn c_v() -> *mut FunctionSig {
        if TestSignatures_c_v_kSig_guard.begin() {
            Self::MakeSig1Return(TestSignatures_c_v_kSig.p(), kWasmFuncRef.base.to_ValueType());
            TestSignatures_c_v_kSig_guard.end();
        }
        TestSignatures_c_v_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_a_a_kSig: rt::Global<FixedSizeSignature_ValueType_1_1> = rt::Global::zeroed();

pub static TestSignatures_a_a_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn a_a() -> *mut FunctionSig {
        if TestSignatures_a_a_kSig_guard.begin() {
            Self::MakeSig1Return_IndependentHeapType(
                TestSignatures_a_a_kSig.p(),
                kWasmExternRef.base.to_ValueType(),
                kWasmExternRef,
            );
            TestSignatures_a_a_kSig_guard.end();
        }
        TestSignatures_a_a_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_c_c_kSig: rt::Global<FixedSizeSignature_ValueType_1_1> = rt::Global::zeroed();

pub static TestSignatures_c_c_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn c_c() -> *mut FunctionSig {
        if TestSignatures_c_c_kSig_guard.begin() {
            Self::MakeSig1Return_IndependentHeapType(
                TestSignatures_c_c_kSig.p(),
                kWasmFuncRef.base.to_ValueType(),
                kWasmFuncRef,
            );
            TestSignatures_c_c_kSig_guard.end();
        }
        TestSignatures_c_c_kSig.p() as *mut FunctionSig
    }
}

pub static TestSignatures_s_i_kSig: rt::Global<FixedSizeSignature_ValueType_1_1> = rt::Global::zeroed();

pub static TestSignatures_s_i_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn s_i() -> *mut FunctionSig {
        if TestSignatures_s_i_kSig_guard.begin() {
            Self::MakeSig1Return_IndependentValueType(TestSignatures_s_i_kSig.p(), kWasmS128.to_ValueType(), kWasmI32);
            TestSignatures_s_i_kSig_guard.end();
        }
        TestSignatures_s_i_kSig.p() as *mut FunctionSig
    }

    // Multi-return.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn ii_v() -> *mut FunctionSig {
        if TestSignatures_ii_v_kSig_guard.begin() {
            FixedSizeSignature_ValueType::Returns_efae(TestSignatures_ii_v_kSig.p(), kWasmI32, kWasmI32);
            TestSignatures_ii_v_kSig_guard.end();
        }
        TestSignatures_ii_v_kSig.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static TestSignatures_ii_v_kSig: rt::Global<FixedSizeSignature_ValueType_2> = rt::Global::zeroed();

pub static TestSignatures_ii_v_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn iii_v() -> *mut FunctionSig {
        if TestSignatures_iii_v_kSig_guard.begin() {
            FixedSizeSignature_ValueType::Returns_290c(TestSignatures_iii_v_kSig.p(), kWasmI32, kWasmI32, kWasmI32);
            TestSignatures_iii_v_kSig_guard.end();
        }
        TestSignatures_iii_v_kSig.p() as *mut FunctionSig
    }
}

#[cfg(feature = "unittests")]
pub static TestSignatures_iii_v_kSig: rt::Global<FixedSizeSignature_ValueType_3> = rt::Global::zeroed();

pub static TestSignatures_iii_v_kSig_guard: rt::StaticGuard = rt::StaticGuard::new();

impl TestSignatures {
    #[inline]
    pub unsafe fn many(zone: *mut Zone, ret_: ValueType, param: ValueType, count: i32) -> *mut FunctionSig {
        let mut builder = SignatureBuilder_FunctionSig_ValueType::new_Zone(
            zone,
            if kWasmVoid.base.op_eq(ret_) { 0i32 } else { 1i32 } as usize,
            count as usize,
        );
        if !kWasmVoid.base.op_eq(ret_) {
            SignatureBuilder_FunctionSig_ValueType::AddReturn(&raw mut builder, ret_);
        }
        for _ in 0..count {
            SignatureBuilder_FunctionSig_ValueType::AddParam(&raw mut builder, param);
        }
        SignatureBuilder_FunctionSig_ValueType::Get(&raw const builder)
    }

    #[inline]
    pub unsafe fn MakeSigNoReturn_58f1(
        ret: *mut FixedSizeSignature_ValueType_0_2,
        param_types: IndependentValueType,
        param_types_2: IndependentValueType,
    ) {
        FixedSizeSignature_ValueType::Params_0757(ret, param_types, param_types_2);
    }

    #[inline]
    pub unsafe fn MakeSigNoReturn_IndependentValueType(
        ret: *mut FixedSizeSignature_ValueType_0_1,
        param_types: IndependentValueType,
    ) {
        FixedSizeSignature_ValueType::Params_IndependentValueType(ret, param_types);
    }

    #[inline]
    pub unsafe fn MakeSig1Return(ret: *mut FixedSizeSignature_ValueType_1, return_type: ValueType) {
        {
            let mut t_1 = rt::room!(FixedSizeSignature_ValueType_1);
            FixedSizeSignature_ValueType::Returns_ValueType(&raw mut t_1, return_type);
            FixedSizeSignature_ValueType_1::Params(ret, &raw mut t_1);
        }
    }

    #[inline]
    pub unsafe fn MakeSig1Return_IndependentHeapType(
        ret: *mut FixedSizeSignature_ValueType_1_1,
        return_type: ValueType,
        param_types: IndependentHeapType,
    ) {
        {
            let mut t_1 = rt::room!(FixedSizeSignature_ValueType_1);
            FixedSizeSignature_ValueType::Returns_ValueType(&raw mut t_1, return_type);
            FixedSizeSignature_ValueType_1::Params_IndependentHeapType(ret, &raw mut t_1, param_types);
        }
    }

    #[inline]
    pub unsafe fn MakeSig1Return_d226(
        ret: *mut FixedSizeSignature_ValueType_1_3,
        return_type: ValueType,
        param_types: IndependentValueType,
        param_types_3: IndependentValueType,
        param_types_4: IndependentValueType,
    ) {
        {
            let mut t_1 = rt::room!(FixedSizeSignature_ValueType_1);
            FixedSizeSignature_ValueType::Returns_ValueType(&raw mut t_1, return_type);
            FixedSizeSignature_ValueType_1::Params_3008(ret, &raw mut t_1, param_types, param_types_3, param_types_4);
        }
    }

    #[inline]
    pub unsafe fn MakeSig1Return_6893(
        ret: *mut FixedSizeSignature_ValueType_1_2,
        return_type: ValueType,
        param_types: IndependentValueType,
        param_types_3: IndependentValueType,
    ) {
        {
            let mut t_1 = rt::room!(FixedSizeSignature_ValueType_1);
            FixedSizeSignature_ValueType::Returns_ValueType(&raw mut t_1, return_type);
            FixedSizeSignature_ValueType_1::Params_d865(ret, &raw mut t_1, param_types, param_types_3);
        }
    }

    #[inline]
    pub unsafe fn MakeSig1Return_IndependentValueType(
        ret: *mut FixedSizeSignature_ValueType_1_1,
        return_type: ValueType,
        param_types: IndependentValueType,
    ) {
        {
            let mut t_1 = rt::room!(FixedSizeSignature_ValueType_1);
            FixedSizeSignature_ValueType::Returns_ValueType(&raw mut t_1, return_type);
            FixedSizeSignature_ValueType_1::Params_IndependentValueType(ret, &raw mut t_1, param_types);
        }
    }
}
