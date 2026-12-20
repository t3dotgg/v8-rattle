// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-fast-api-calls.h

use crate::include::v8_fast_api_calls::{
    CFunction, CFunctionBuilder, CFunctionBuilderWithFunction_0aad, CFunctionBuilderWithFunction_25ee,
    CFunctionBuilderWithFunction_37f1, CFunctionBuilderWithFunction_3983, CFunctionBuilderWithFunction_39d8,
    CFunctionBuilderWithFunction_39f7, CFunctionBuilderWithFunction_3f67, CFunctionBuilderWithFunction_3fc4,
    CFunctionBuilderWithFunction_4403, CFunctionBuilderWithFunction_4a4c, CFunctionBuilderWithFunction_4afe,
    CFunctionBuilderWithFunction_52fa, CFunctionBuilderWithFunction_5a8a, CFunctionBuilderWithFunction_5d84,
    CFunctionBuilderWithFunction_609b, CFunctionBuilderWithFunction_66de, CFunctionBuilderWithFunction_66ea,
    CFunctionBuilderWithFunction_752b, CFunctionBuilderWithFunction_76a3, CFunctionBuilderWithFunction_78be,
    CFunctionBuilderWithFunction_836c, CFunctionBuilderWithFunction_87c0, CFunctionBuilderWithFunction_a13a,
    CFunctionBuilderWithFunction_a741, CFunctionBuilderWithFunction_acc2, CFunctionBuilderWithFunction_acdc,
    CFunctionBuilderWithFunction_aeb8, CFunctionBuilderWithFunction_b08e, CFunctionBuilderWithFunction_cc32,
    CFunctionBuilderWithFunction_ccfb, CFunctionBuilderWithFunction_d2c8, CFunctionBuilderWithFunction_e1b9,
    CFunctionBuilderWithFunction_e6dc, CFunctionBuilderWithFunction_e7d2, CFunctionBuilderWithFunction_f892,
    CFunctionInfo, CFunctionInfoImpl_0_0200, CFunctionInfoImpl_0_029e, CFunctionInfoImpl_0_051f,
    CFunctionInfoImpl_0_06ee, CFunctionInfoImpl_0_070a, CFunctionInfoImpl_0_187a, CFunctionInfoImpl_0_25fe,
    CFunctionInfoImpl_0_34cd, CFunctionInfoImpl_0_3f4a, CFunctionInfoImpl_0_404b, CFunctionInfoImpl_0_4165,
    CFunctionInfoImpl_0_4702, CFunctionInfoImpl_0_5e88, CFunctionInfoImpl_0_6d84, CFunctionInfoImpl_0_7174,
    CFunctionInfoImpl_0_73a4, CFunctionInfoImpl_0_744d, CFunctionInfoImpl_0_7a18, CFunctionInfoImpl_0_7d8c,
    CFunctionInfoImpl_0_7ef5, CFunctionInfoImpl_0_85db, CFunctionInfoImpl_0_892d, CFunctionInfoImpl_0_a627,
    CFunctionInfoImpl_0_aa32, CFunctionInfoImpl_0_ba26, CFunctionInfoImpl_0_c171, CFunctionInfoImpl_0_c711,
    CFunctionInfoImpl_0_ca96, CFunctionInfoImpl_0_d522, CFunctionInfoImpl_0_d572, CFunctionInfoImpl_0_d730,
    CFunctionInfoImpl_0_d77c, CFunctionInfoImpl_0_e5ca, CFunctionInfoImpl_0_e5d4, CFunctionInfoImpl_0_fd5d,
    CFunctionInfoImpl_1_029f, CFunctionInfoImpl_1_088a, CFunctionInfoImpl_1_285f, CFunctionInfoImpl_1_2a7c,
    CFunctionInfoImpl_1_2d53, CFunctionInfoImpl_1_34d4, CFunctionInfoImpl_1_3d97, CFunctionInfoImpl_1_4128,
    CFunctionInfoImpl_1_52d2, CFunctionInfoImpl_1_598f, CFunctionInfoImpl_1_5adb, CFunctionInfoImpl_1_5eb1,
    CFunctionInfoImpl_1_6557, CFunctionInfoImpl_1_6799, CFunctionInfoImpl_1_7a0d, CFunctionInfoImpl_1_7cc7,
    CFunctionInfoImpl_1_7de5, CFunctionInfoImpl_1_827d, CFunctionInfoImpl_1_8cf7, CFunctionInfoImpl_1_9023,
    CFunctionInfoImpl_1_90e8, CFunctionInfoImpl_1_9b88, CFunctionInfoImpl_1_9dc2, CFunctionInfoImpl_1_a977,
    CFunctionInfoImpl_1_aa4e, CFunctionInfoImpl_1_aa68, CFunctionInfoImpl_1_aeb7, CFunctionInfoImpl_1_b0dc,
    CFunctionInfoImpl_1_b9a0, CFunctionInfoImpl_1_bed5, CFunctionInfoImpl_1_dad1, CFunctionInfoImpl_1_e098,
    CFunctionInfoImpl_1_e692, CFunctionInfoImpl_1_fd53, CFunctionInfoImpl_1_fe64, CFunctionInfo_Int64Representation,
    CFunction_ArgUnwrap, FastApiCallbackOptions, FastOneByteString, c_function_info_int64_representation,
    v8_CFunction_ArgUnwrap_fn_0be96, v8_CFunction_ArgUnwrap_fn_1a5cb, v8_CFunction_ArgUnwrap_fn_1c4e2,
    v8_CFunction_ArgUnwrap_fn_21239, v8_CFunction_ArgUnwrap_fn_25807, v8_CFunction_ArgUnwrap_fn_2729b,
    v8_CFunction_ArgUnwrap_fn_347f6, v8_CFunction_ArgUnwrap_fn_36c25, v8_CFunction_ArgUnwrap_fn_40c52,
    v8_CFunction_ArgUnwrap_fn_450b4, v8_CFunction_ArgUnwrap_fn_47d47, v8_CFunction_ArgUnwrap_fn_4a9d4,
    v8_CFunction_ArgUnwrap_fn_4eb09, v8_CFunction_ArgUnwrap_fn_7ab4f, v8_CFunction_ArgUnwrap_fn_7f827,
    v8_CFunction_ArgUnwrap_fn_9ca20, v8_CFunction_ArgUnwrap_fn_9efb0, v8_CFunction_ArgUnwrap_fn_b744b,
    v8_CFunction_ArgUnwrap_fn_b75df, v8_CFunction_ArgUnwrap_fn_c2036, v8_CFunction_ArgUnwrap_fn_db573,
    v8_CFunction_ArgUnwrap_fn_df0c5, v8_CFunction_ArgUnwrap_fn_eb5e9, v8_CFunction_ArgUnwrap_fn_ec9b0,
};
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_value::Value;

impl CFunction {
    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_855f3(
        func: Option<unsafe fn(usize, bool) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_df0c5::v8_Make_fn_Int64Representation_bd753(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_2997c(
        func: Option<unsafe fn(usize, bool, *mut FastApiCallbackOptions) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_c2036::v8_Make_fn_Int64Representation_190ab(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_aeb4c(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_9efb0::v8_Make_fn_Int64Representation_6f42a(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_a57d7(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_7f827::v8_Make_fn_Int64Representation_99764(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_a233e(
        func: Option<unsafe fn(usize, f64) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_ec9b0::v8_Make_fn_Int64Representation_6773a(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_d0a50(
        func: Option<unsafe fn(usize, f64, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_7ab4f::v8_Make_fn_Int64Representation_dcca7(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_22ade(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> f32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_450b4::v8_Make_fn_Int64Representation_b328f(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_5aafc(
        func: Option<unsafe fn(usize, f32) -> f32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_21239::v8_Make_fn_Int64Representation_85770(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_2ee16(
        func: Option<unsafe fn(usize, f32, *mut FastApiCallbackOptions) -> f32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_36c25::v8_Make_fn_Int64Representation_28d5a(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_d5619(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_2729b::v8_Make_fn_Int64Representation_fbb2f(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_1cf9d(
        func: Option<unsafe fn(usize, i32) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_b744b::v8_Make_fn_Int64Representation_b2b16(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_8c0cf(
        func: Option<unsafe fn(usize, i32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_0be96::v8_Make_fn_Int64Representation_b63aa(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_e3dcc(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> isize>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_1c4e2::v8_Make_fn_Int64Representation_55e62(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_ec7b7(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> u32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_9ca20::v8_Make_fn_Int64Representation_1e31d(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_06535(
        func: Option<unsafe fn(usize, u32) -> u32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_eb5e9::v8_Make_fn_Int64Representation_ae509(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_f6144(
        func: Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> u32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_4a9d4::v8_Make_fn_Int64Representation_4adcf(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_50763(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> usize>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_347f6::v8_Make_fn_Int64Representation_ed245(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_03dd3(
        func: Option<unsafe fn(usize, bool)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = CFunction_ArgUnwrap::<Option<unsafe fn(usize, bool)>>::v8_Make_fn_Int64Representation_f6293(
            func, int64_rep,
        );
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_a286f(
        func: Option<unsafe fn(usize, bool, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_1a5cb::v8_Make_fn_Int64Representation_797fb(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_025e1(
        func: Option<unsafe fn(usize, *const FastOneByteString)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = CFunction_ArgUnwrap::<Option<unsafe fn(usize, *const FastOneByteString)>>::v8_Make_fn_Int64Representation_06331(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_365e1(
        func: Option<unsafe fn(usize, f64)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result =
            CFunction_ArgUnwrap::<Option<unsafe fn(usize, f64)>>::v8_Make_fn_Int64Representation_9aaaf(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_e31c6(
        func: Option<unsafe fn(usize, f64, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_40c52::v8_Make_fn_Int64Representation_d7ba0(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_3b974(
        func: Option<unsafe fn(usize, f32)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result =
            CFunction_ArgUnwrap::<Option<unsafe fn(usize, f32)>>::v8_Make_fn_Int64Representation_75295(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_0853c(
        func: Option<unsafe fn(usize, f32, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_47d47::v8_Make_fn_Int64Representation_1c2cd(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_1686c(
        func: Option<unsafe fn(usize, i32)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result =
            CFunction_ArgUnwrap::<Option<unsafe fn(usize, i32)>>::v8_Make_fn_Int64Representation_6b16e(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_73911(
        func: Option<unsafe fn(usize, isize)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = CFunction_ArgUnwrap::<Option<unsafe fn(usize, isize)>>::v8_Make_fn_Int64Representation_e0e54(
            func, int64_rep,
        );
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_9cd59(
        func: Option<unsafe fn(usize, isize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_4eb09::v8_Make_fn_Int64Representation_96dff(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_2ba9a(
        func: Option<unsafe fn(usize, u32)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result =
            CFunction_ArgUnwrap::<Option<unsafe fn(usize, u32)>>::v8_Make_fn_Int64Representation_135ca(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_e18a9(
        func: Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_db573::v8_Make_fn_Int64Representation_2cf38(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_5ed3d(
        func: Option<unsafe fn(usize, usize)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = CFunction_ArgUnwrap::<Option<unsafe fn(usize, usize)>>::v8_Make_fn_Int64Representation_0eb36(
            func, int64_rep,
        );
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_35ce2(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_b75df::v8_Make_fn_Int64Representation_85b85(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_c6234(
        func: Option<unsafe fn(usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = CFunction_ArgUnwrap::<Option<unsafe fn(usize, *mut FastApiCallbackOptions)>>::v8_Make_fn_Int64Representation_9327e(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_e9cdf(
        func: Option<unsafe fn(usize, usize)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = CFunction_ArgUnwrap::<Option<unsafe fn(usize, usize)>>::v8_Make_fn_Int64Representation_6d58f(
            func, int64_rep,
        );
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_49aa9(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_b75df::v8_Make_fn_Int64Representation_c0afb(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_ebd08(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> *mut rt::c_void>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_25807::v8_Make_fn_Int64Representation_f9147(func, int64_rep);
        result
    }
}

impl CFunctionBuilderWithFunction_39d8 {
    #[inline]
    pub unsafe fn internal_Build_1_693_9a944(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_39d8_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_6557::internal_ctor_1fbe5(CFunctionBuilderWithFunction_39d8_Build_1_instance.p());
            CFunctionBuilderWithFunction_39d8_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_39d8_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_78e47(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_39d8_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_d77c::internal_ctor_1fbe5(CFunctionBuilderWithFunction_39d8_Build_0_instance.p());
            CFunctionBuilderWithFunction_39d8_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_39d8_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_ccfb {
    #[inline]
    pub unsafe fn internal_Build_1_693_bda35(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_ccfb_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_5adb::internal_ctor_9b135(CFunctionBuilderWithFunction_ccfb_Build_1_instance.p());
            CFunctionBuilderWithFunction_ccfb_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_ccfb_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_cae8b(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_ccfb_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_c711::internal_ctor_9b135(CFunctionBuilderWithFunction_ccfb_Build_0_instance.p());
            CFunctionBuilderWithFunction_ccfb_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_ccfb_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_e1b9 {
    #[inline]
    pub unsafe fn internal_Build_1_693_8968e(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_e1b9_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_2a7c::internal_ctor_f5661(CFunctionBuilderWithFunction_e1b9_Build_1_instance.p());
            CFunctionBuilderWithFunction_e1b9_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_e1b9_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_1b572(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_e1b9_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_ca96::internal_ctor_f5661(CFunctionBuilderWithFunction_e1b9_Build_0_instance.p());
            CFunctionBuilderWithFunction_e1b9_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_e1b9_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_a13a {
    #[inline]
    pub unsafe fn internal_Build_1_693_8a647(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_a13a_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_598f::internal_ctor_64e51(CFunctionBuilderWithFunction_a13a_Build_1_instance.p());
            CFunctionBuilderWithFunction_a13a_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_a13a_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_e8294(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_a13a_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_070a::internal_ctor_64e51(CFunctionBuilderWithFunction_a13a_Build_0_instance.p());
            CFunctionBuilderWithFunction_a13a_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_a13a_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_acc2 {
    #[inline]
    pub unsafe fn internal_Build_1_693_c8a22(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_acc2_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_9dc2::internal_ctor_b8bbd(CFunctionBuilderWithFunction_acc2_Build_1_instance.p());
            CFunctionBuilderWithFunction_acc2_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_acc2_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_fa528(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_acc2_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_187a::internal_ctor_b8bbd(CFunctionBuilderWithFunction_acc2_Build_0_instance.p());
            CFunctionBuilderWithFunction_acc2_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_acc2_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_836c {
    #[inline]
    pub unsafe fn internal_Build_1_693_5104e(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_836c_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_90e8::internal_ctor_d4f97(CFunctionBuilderWithFunction_836c_Build_1_instance.p());
            CFunctionBuilderWithFunction_836c_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_836c_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_8b28c(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_836c_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_7d8c::internal_ctor_d4f97(CFunctionBuilderWithFunction_836c_Build_0_instance.p());
            CFunctionBuilderWithFunction_836c_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_836c_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_78be {
    #[inline]
    pub unsafe fn internal_Build_1_693_09b4b(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_78be_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_9b88::internal_ctor_45c83(CFunctionBuilderWithFunction_78be_Build_1_instance.p());
            CFunctionBuilderWithFunction_78be_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_78be_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_35159(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_78be_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_7ef5::internal_ctor_45c83(CFunctionBuilderWithFunction_78be_Build_0_instance.p());
            CFunctionBuilderWithFunction_78be_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_78be_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_4a4c {
    #[inline]
    pub unsafe fn internal_Build_1_693_1a028(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_4a4c_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_9023::internal_ctor_85b3f(CFunctionBuilderWithFunction_4a4c_Build_1_instance.p());
            CFunctionBuilderWithFunction_4a4c_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_4a4c_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_cfd38(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_4a4c_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_34cd::internal_ctor_85b3f(CFunctionBuilderWithFunction_4a4c_Build_0_instance.p());
            CFunctionBuilderWithFunction_4a4c_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_4a4c_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_52fa {
    #[inline]
    pub unsafe fn internal_Build_1_693_c0af3(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_52fa_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_e692::internal_ctor_936a3(CFunctionBuilderWithFunction_52fa_Build_1_instance.p());
            CFunctionBuilderWithFunction_52fa_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_52fa_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_4007e(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_52fa_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_4165::internal_ctor_936a3(CFunctionBuilderWithFunction_52fa_Build_0_instance.p());
            CFunctionBuilderWithFunction_52fa_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_52fa_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_66de {
    #[inline]
    pub unsafe fn internal_Build_1_693_c97ec(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_66de_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_34d4::internal_ctor_954f9(CFunctionBuilderWithFunction_66de_Build_1_instance.p());
            CFunctionBuilderWithFunction_66de_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_66de_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_bd96a(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_66de_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_051f::internal_ctor_954f9(CFunctionBuilderWithFunction_66de_Build_0_instance.p());
            CFunctionBuilderWithFunction_66de_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_66de_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_b08e {
    #[inline]
    pub unsafe fn internal_Build_1_693_03c8e(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_b08e_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_fd53::internal_ctor_8c389(CFunctionBuilderWithFunction_b08e_Build_1_instance.p());
            CFunctionBuilderWithFunction_b08e_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_b08e_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_40f5e(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_b08e_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_e5ca::internal_ctor_8c389(CFunctionBuilderWithFunction_b08e_Build_0_instance.p());
            CFunctionBuilderWithFunction_b08e_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_b08e_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_39f7 {
    #[inline]
    pub unsafe fn internal_Build_1_693_c0f77(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_39f7_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_7cc7::internal_ctor_0f3e7(CFunctionBuilderWithFunction_39f7_Build_1_instance.p());
            CFunctionBuilderWithFunction_39f7_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_39f7_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_91f2e(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_39f7_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_aa32::internal_ctor_0f3e7(CFunctionBuilderWithFunction_39f7_Build_0_instance.p());
            CFunctionBuilderWithFunction_39f7_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_39f7_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_5a8a {
    #[inline]
    pub unsafe fn internal_Build_1_693_44304(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_5a8a_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_e098::internal_ctor_41f7d(CFunctionBuilderWithFunction_5a8a_Build_1_instance.p());
            CFunctionBuilderWithFunction_5a8a_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_5a8a_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_dc24b(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_5a8a_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_892d::internal_ctor_41f7d(CFunctionBuilderWithFunction_5a8a_Build_0_instance.p());
            CFunctionBuilderWithFunction_5a8a_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_5a8a_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_609b {
    #[inline]
    pub unsafe fn internal_Build_1_693_bc7e9(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_609b_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_dad1::internal_ctor_5c539(CFunctionBuilderWithFunction_609b_Build_1_instance.p());
            CFunctionBuilderWithFunction_609b_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_609b_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_b4b1b(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_609b_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_ba26::internal_ctor_5c539(CFunctionBuilderWithFunction_609b_Build_0_instance.p());
            CFunctionBuilderWithFunction_609b_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_609b_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_cc32 {
    #[inline]
    pub unsafe fn internal_Build_1_693_69ae7(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_cc32_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_fe64::internal_ctor_2cbaf(CFunctionBuilderWithFunction_cc32_Build_1_instance.p());
            CFunctionBuilderWithFunction_cc32_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_cc32_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_04334(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_cc32_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_06ee::internal_ctor_2cbaf(CFunctionBuilderWithFunction_cc32_Build_0_instance.p());
            CFunctionBuilderWithFunction_cc32_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_cc32_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_76a3 {
    #[inline]
    pub unsafe fn internal_Build_1_693_8305d(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_76a3_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_aeb7::internal_ctor_635b5(CFunctionBuilderWithFunction_76a3_Build_1_instance.p());
            CFunctionBuilderWithFunction_76a3_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_76a3_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_75727(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_76a3_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_25fe::internal_ctor_635b5(CFunctionBuilderWithFunction_76a3_Build_0_instance.p());
            CFunctionBuilderWithFunction_76a3_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_76a3_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_25ee {
    #[inline]
    pub unsafe fn internal_Build_1_693_d60e6(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_25ee_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_aa68::internal_ctor_bb263(CFunctionBuilderWithFunction_25ee_Build_1_instance.p());
            CFunctionBuilderWithFunction_25ee_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_25ee_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_aad2f(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_25ee_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_73a4::internal_ctor_bb263(CFunctionBuilderWithFunction_25ee_Build_0_instance.p());
            CFunctionBuilderWithFunction_25ee_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_25ee_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_66ea {
    #[inline]
    pub unsafe fn internal_Build_1_693_eea97(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_66ea_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_7de5::internal_ctor_9ddd5(CFunctionBuilderWithFunction_66ea_Build_1_instance.p());
            CFunctionBuilderWithFunction_66ea_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_66ea_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_73b50(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_66ea_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_c171::internal_ctor_9ddd5(CFunctionBuilderWithFunction_66ea_Build_0_instance.p());
            CFunctionBuilderWithFunction_66ea_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_66ea_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_4403 {
    #[inline]
    pub unsafe fn internal_Build_1_693_b06ab(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_4403_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_285f::internal_ctor_53ddf(CFunctionBuilderWithFunction_4403_Build_1_instance.p());
            CFunctionBuilderWithFunction_4403_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_4403_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_ac0ba(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_4403_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_7a18::internal_ctor_53ddf(CFunctionBuilderWithFunction_4403_Build_0_instance.p());
            CFunctionBuilderWithFunction_4403_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_4403_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_aeb8 {
    #[inline]
    pub unsafe fn internal_Build_1_693_bc9c4(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_aeb8_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_5eb1::internal_ctor_16703(CFunctionBuilderWithFunction_aeb8_Build_1_instance.p());
            CFunctionBuilderWithFunction_aeb8_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_aeb8_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_98966(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_aeb8_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_d572::internal_ctor_16703(CFunctionBuilderWithFunction_aeb8_Build_0_instance.p());
            CFunctionBuilderWithFunction_aeb8_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_aeb8_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_e7d2 {
    #[inline]
    pub unsafe fn internal_Build_1_693_cd83f(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_e7d2_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_8cf7::internal_ctor_98037(CFunctionBuilderWithFunction_e7d2_Build_1_instance.p());
            CFunctionBuilderWithFunction_e7d2_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_e7d2_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_ee5c7(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_e7d2_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_5e88::internal_ctor_98037(CFunctionBuilderWithFunction_e7d2_Build_0_instance.p());
            CFunctionBuilderWithFunction_e7d2_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_e7d2_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_d2c8 {
    #[inline]
    pub unsafe fn internal_Build_1_693_06dc4(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_d2c8_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_7a0d::internal_ctor_41e55(CFunctionBuilderWithFunction_d2c8_Build_1_instance.p());
            CFunctionBuilderWithFunction_d2c8_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_d2c8_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_ffaac(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_d2c8_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_029e::internal_ctor_41e55(CFunctionBuilderWithFunction_d2c8_Build_0_instance.p());
            CFunctionBuilderWithFunction_d2c8_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_d2c8_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_0aad {
    #[inline]
    pub unsafe fn internal_Build_1_693_1e606(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_0aad_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_6799::internal_ctor_eec4b(CFunctionBuilderWithFunction_0aad_Build_1_instance.p());
            CFunctionBuilderWithFunction_0aad_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_0aad_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_f7a83(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_0aad_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_85db::internal_ctor_eec4b(CFunctionBuilderWithFunction_0aad_Build_0_instance.p());
            CFunctionBuilderWithFunction_0aad_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_0aad_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_3f67 {
    #[inline]
    pub unsafe fn internal_Build_1_693_ff1f3(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_3f67_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_088a::internal_ctor_ae219(CFunctionBuilderWithFunction_3f67_Build_1_instance.p());
            CFunctionBuilderWithFunction_3f67_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_3f67_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_a0198(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_3f67_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_0200::internal_ctor_ae219(CFunctionBuilderWithFunction_3f67_Build_0_instance.p());
            CFunctionBuilderWithFunction_3f67_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_3f67_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_87c0 {
    #[inline]
    pub unsafe fn internal_Build_1_693_c3b63(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_87c0_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_aa4e::internal_ctor_93e8b(CFunctionBuilderWithFunction_87c0_Build_1_instance.p());
            CFunctionBuilderWithFunction_87c0_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_87c0_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_b6e9a(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_87c0_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_fd5d::internal_ctor_93e8b(CFunctionBuilderWithFunction_87c0_Build_0_instance.p());
            CFunctionBuilderWithFunction_87c0_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_87c0_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_37f1 {
    #[inline]
    pub unsafe fn internal_Build_1_693_a647b(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_37f1_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_2d53::internal_ctor_1dbe3(CFunctionBuilderWithFunction_37f1_Build_1_instance.p());
            CFunctionBuilderWithFunction_37f1_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_37f1_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_03af7(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_37f1_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_d522::internal_ctor_1dbe3(CFunctionBuilderWithFunction_37f1_Build_0_instance.p());
            CFunctionBuilderWithFunction_37f1_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_37f1_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_a741 {
    #[inline]
    pub unsafe fn internal_Build_1_693_7d8fa(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_a741_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_3d97::internal_ctor_e6115(CFunctionBuilderWithFunction_a741_Build_1_instance.p());
            CFunctionBuilderWithFunction_a741_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_a741_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_96d80(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_a741_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_6d84::internal_ctor_e6115(CFunctionBuilderWithFunction_a741_Build_0_instance.p());
            CFunctionBuilderWithFunction_a741_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_a741_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_e6dc {
    #[inline]
    pub unsafe fn internal_Build_1_693_558d0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_e6dc_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_827d::internal_ctor_35d21(CFunctionBuilderWithFunction_e6dc_Build_1_instance.p());
            CFunctionBuilderWithFunction_e6dc_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_e6dc_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_ea08c(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_e6dc_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_e5d4::internal_ctor_35d21(CFunctionBuilderWithFunction_e6dc_Build_0_instance.p());
            CFunctionBuilderWithFunction_e6dc_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_e6dc_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_acdc {
    #[inline]
    pub unsafe fn internal_Build_1_693_bba06(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_acdc_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_029f::internal_ctor_de705(CFunctionBuilderWithFunction_acdc_Build_1_instance.p());
            CFunctionBuilderWithFunction_acdc_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_acdc_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_33e83(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_acdc_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_404b::internal_ctor_de705(CFunctionBuilderWithFunction_acdc_Build_0_instance.p());
            CFunctionBuilderWithFunction_acdc_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_acdc_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_752b {
    #[inline]
    pub unsafe fn internal_Build_1_693_a4d9f(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_752b_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_a977::internal_ctor_d0dd3(CFunctionBuilderWithFunction_752b_Build_1_instance.p());
            CFunctionBuilderWithFunction_752b_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_752b_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_ca518(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_752b_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_a627::internal_ctor_d0dd3(CFunctionBuilderWithFunction_752b_Build_0_instance.p());
            CFunctionBuilderWithFunction_752b_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_752b_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_3fc4 {
    #[inline]
    pub unsafe fn internal_Build_1_693_5afea(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_3fc4_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_b9a0::internal_ctor_6202f(CFunctionBuilderWithFunction_3fc4_Build_1_instance.p());
            CFunctionBuilderWithFunction_3fc4_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_3fc4_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_0aec0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_3fc4_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_4702::internal_ctor_6202f(CFunctionBuilderWithFunction_3fc4_Build_0_instance.p());
            CFunctionBuilderWithFunction_3fc4_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_3fc4_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_3983 {
    #[inline]
    pub unsafe fn internal_Build_1_693_e8153(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_3983_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_b0dc::internal_ctor_ffcc1(CFunctionBuilderWithFunction_3983_Build_1_instance.p());
            CFunctionBuilderWithFunction_3983_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_3983_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_6a7cf(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_3983_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_744d::internal_ctor_ffcc1(CFunctionBuilderWithFunction_3983_Build_0_instance.p());
            CFunctionBuilderWithFunction_3983_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_3983_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_f892 {
    #[inline]
    pub unsafe fn internal_Build_1_693_d2663(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_f892_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_bed5::internal_ctor_f931f(CFunctionBuilderWithFunction_f892_Build_1_instance.p());
            CFunctionBuilderWithFunction_f892_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_f892_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_3b5d0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_f892_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_d730::internal_ctor_f931f(CFunctionBuilderWithFunction_f892_Build_0_instance.p());
            CFunctionBuilderWithFunction_f892_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_f892_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_5d84 {
    #[inline]
    pub unsafe fn internal_Build_1_693_61bc2(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_5d84_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_4128::internal_ctor_8be33(CFunctionBuilderWithFunction_5d84_Build_1_instance.p());
            CFunctionBuilderWithFunction_5d84_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_5d84_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_ea199(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_5d84_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_7174::internal_ctor_8be33(CFunctionBuilderWithFunction_5d84_Build_0_instance.p());
            CFunctionBuilderWithFunction_5d84_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_5d84_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_4afe {
    #[inline]
    pub unsafe fn internal_Build_1_693_08d9a(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_4afe_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_52d2::internal_ctor_a2d33(CFunctionBuilderWithFunction_4afe_Build_1_instance.p());
            CFunctionBuilderWithFunction_4afe_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_4afe_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_7ac62(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_4afe_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_3f4a::internal_ctor_a2d33(CFunctionBuilderWithFunction_4afe_Build_0_instance.p());
            CFunctionBuilderWithFunction_4afe_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_4afe_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

pub static CFunctionBuilderWithFunction_4afe_Build_1_instance: rt::Global<CFunctionInfoImpl_1_52d2> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_a741_Build_0_instance: rt::Global<CFunctionInfoImpl_0_6d84> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_3fc4_Build_0_instance: rt::Global<CFunctionInfoImpl_0_4702> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_609b_Build_0_instance: rt::Global<CFunctionInfoImpl_0_ba26> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_a13a_Build_0_instance: rt::Global<CFunctionInfoImpl_0_070a> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_3f67_Build_0_instance: rt::Global<CFunctionInfoImpl_0_0200> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_87c0_Build_1_instance: rt::Global<CFunctionInfoImpl_1_aa4e> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_25ee_Build_0_instance: rt::Global<CFunctionInfoImpl_0_73a4> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_66de_Build_1_instance: rt::Global<CFunctionInfoImpl_1_34d4> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_aeb8_Build_0_instance: rt::Global<CFunctionInfoImpl_0_d572> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_752b_Build_1_instance: rt::Global<CFunctionInfoImpl_1_a977> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_ccfb_Build_1_instance: rt::Global<CFunctionInfoImpl_1_5adb> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_37f1_Build_0_instance: rt::Global<CFunctionInfoImpl_0_d522> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_acc2_Build_0_instance: rt::Global<CFunctionInfoImpl_0_187a> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_0aad_Build_1_instance: rt::Global<CFunctionInfoImpl_1_6799> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_cc32_Build_1_instance: rt::Global<CFunctionInfoImpl_1_fe64> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_66de_Build_0_instance: rt::Global<CFunctionInfoImpl_0_051f> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_4afe_Build_0_instance: rt::Global<CFunctionInfoImpl_0_3f4a> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_aeb8_Build_1_instance: rt::Global<CFunctionInfoImpl_1_5eb1> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_76a3_Build_1_instance: rt::Global<CFunctionInfoImpl_1_aeb7> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_39d8_Build_0_instance: rt::Global<CFunctionInfoImpl_0_d77c> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_3fc4_Build_1_instance: rt::Global<CFunctionInfoImpl_1_b9a0> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_b08e_Build_0_instance: rt::Global<CFunctionInfoImpl_0_e5ca> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_76a3_Build_0_instance: rt::Global<CFunctionInfoImpl_0_25fe> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_5a8a_Build_0_instance: rt::Global<CFunctionInfoImpl_0_892d> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_3983_Build_1_instance: rt::Global<CFunctionInfoImpl_1_b0dc> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_b08e_Build_1_instance: rt::Global<CFunctionInfoImpl_1_fd53> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_836c_Build_1_instance: rt::Global<CFunctionInfoImpl_1_90e8> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_e1b9_Build_0_instance: rt::Global<CFunctionInfoImpl_0_ca96> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_e1b9_Build_1_instance: rt::Global<CFunctionInfoImpl_1_2a7c> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_87c0_Build_0_instance: rt::Global<CFunctionInfoImpl_0_fd5d> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_a13a_Build_1_instance: rt::Global<CFunctionInfoImpl_1_598f> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_e6dc_Build_0_instance: rt::Global<CFunctionInfoImpl_0_e5d4> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_4403_Build_0_instance: rt::Global<CFunctionInfoImpl_0_7a18> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_39f7_Build_1_instance: rt::Global<CFunctionInfoImpl_1_7cc7> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_3983_Build_0_instance: rt::Global<CFunctionInfoImpl_0_744d> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_0aad_Build_0_instance: rt::Global<CFunctionInfoImpl_0_85db> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_752b_Build_0_instance: rt::Global<CFunctionInfoImpl_0_a627> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_ccfb_Build_0_instance: rt::Global<CFunctionInfoImpl_0_c711> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_acdc_Build_1_instance: rt::Global<CFunctionInfoImpl_1_029f> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_e7d2_Build_1_instance: rt::Global<CFunctionInfoImpl_1_8cf7> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_cc32_Build_0_instance: rt::Global<CFunctionInfoImpl_0_06ee> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_78be_Build_0_instance: rt::Global<CFunctionInfoImpl_0_7ef5> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_acc2_Build_1_instance: rt::Global<CFunctionInfoImpl_1_9dc2> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_66ea_Build_1_instance: rt::Global<CFunctionInfoImpl_1_7de5> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_52fa_Build_1_instance: rt::Global<CFunctionInfoImpl_1_e692> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_5d84_Build_1_instance: rt::Global<CFunctionInfoImpl_1_4128> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_a741_Build_1_instance: rt::Global<CFunctionInfoImpl_1_3d97> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_4403_Build_1_instance: rt::Global<CFunctionInfoImpl_1_285f> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_4a4c_Build_1_instance: rt::Global<CFunctionInfoImpl_1_9023> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_e7d2_Build_0_instance: rt::Global<CFunctionInfoImpl_0_5e88> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_78be_Build_1_instance: rt::Global<CFunctionInfoImpl_1_9b88> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_37f1_Build_1_instance: rt::Global<CFunctionInfoImpl_1_2d53> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_d2c8_Build_0_instance: rt::Global<CFunctionInfoImpl_0_029e> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_39f7_Build_0_instance: rt::Global<CFunctionInfoImpl_0_aa32> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_5a8a_Build_1_instance: rt::Global<CFunctionInfoImpl_1_e098> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_39d8_Build_1_instance: rt::Global<CFunctionInfoImpl_1_6557> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_609b_Build_1_instance: rt::Global<CFunctionInfoImpl_1_dad1> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_52fa_Build_0_instance: rt::Global<CFunctionInfoImpl_0_4165> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_acdc_Build_0_instance: rt::Global<CFunctionInfoImpl_0_404b> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_836c_Build_0_instance: rt::Global<CFunctionInfoImpl_0_7d8c> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_3f67_Build_1_instance: rt::Global<CFunctionInfoImpl_1_088a> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_5d84_Build_0_instance: rt::Global<CFunctionInfoImpl_0_7174> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_25ee_Build_1_instance: rt::Global<CFunctionInfoImpl_1_aa68> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_e6dc_Build_1_instance: rt::Global<CFunctionInfoImpl_1_827d> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_d2c8_Build_1_instance: rt::Global<CFunctionInfoImpl_1_7a0d> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_f892_Build_0_instance: rt::Global<CFunctionInfoImpl_0_d730> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_4a4c_Build_0_instance: rt::Global<CFunctionInfoImpl_0_34cd> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_f892_Build_1_instance: rt::Global<CFunctionInfoImpl_1_bed5> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_66ea_Build_0_instance: rt::Global<CFunctionInfoImpl_0_c171> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_acc2_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_78be_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_acdc_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_52fa_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_4403_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_87c0_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_66ea_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_4403_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_39f7_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_e6dc_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_5d84_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_a741_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_e7d2_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_25ee_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_5d84_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_3983_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_3f67_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_ccfb_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_78be_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_aeb8_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_752b_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_836c_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_d2c8_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_66de_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_a13a_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_d2c8_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_37f1_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_aeb8_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_39d8_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_f892_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_3983_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_76a3_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_3fc4_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_b08e_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_52fa_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_4afe_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_5a8a_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_39f7_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_b08e_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_e1b9_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_87c0_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_37f1_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_3fc4_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_752b_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_609b_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_acc2_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_609b_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_acdc_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_ccfb_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_4a4c_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_25ee_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_0aad_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_e6dc_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_e7d2_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_4a4c_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_39d8_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_66de_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_3f67_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_0aad_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_f892_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_66ea_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_cc32_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_5a8a_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_e1b9_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_a13a_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_a741_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_836c_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_76a3_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_4afe_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_cc32_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

impl v8_CFunction_ArgUnwrap_fn_df0c5 {
    // static
    pub unsafe fn v8_Make_fn_Int64Representation_bd753(
        func: Option<unsafe fn(usize, bool) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_ccfb::internal_Build_0_693_cae8b(
                &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<unsafe fn(usize, bool) -> bool, bool, Object, bool>(
                    &mut CFunctionBuilder::new(),
                    func,
                ),
            );
        }
        CFunctionBuilderWithFunction_ccfb::internal_Build_1_693_bda35(
            &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<unsafe fn(usize, bool) -> bool, bool, Object, bool>(
                &mut CFunctionBuilder::new(),
                func,
            ),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_c2036 {
    pub unsafe fn v8_Make_fn_Int64Representation_190ab(
        func: Option<unsafe fn(usize, bool, *mut FastApiCallbackOptions) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_39d8::internal_Build_0_693_78e47(
                &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                    unsafe fn(usize, bool, *mut FastApiCallbackOptions) -> bool,
                    bool,
                    Object,
                    bool,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_39d8::internal_Build_1_693_9a944(
            &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                unsafe fn(usize, bool, *mut FastApiCallbackOptions) -> bool,
                bool,
                Object,
                bool,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_9efb0 {
    pub unsafe fn v8_Make_fn_Int64Representation_6f42a(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_e1b9::internal_Build_0_693_1b572(
                &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                    unsafe fn(usize, *const FastOneByteString) -> bool,
                    bool,
                    Object,
                    *const FastOneByteString,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_e1b9::internal_Build_1_693_8968e(
            &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                unsafe fn(usize, *const FastOneByteString) -> bool,
                bool,
                Object,
                *const FastOneByteString,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_7f827 {
    pub unsafe fn v8_Make_fn_Int64Representation_99764(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_a13a::internal_Build_0_693_e8294(
                &mut CFunctionBuilder::internal_Fn__fn_737_e1367::<f64>(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_a13a::internal_Build_1_693_8a647(
            &mut CFunctionBuilder::internal_Fn__fn_737_e1367::<f64>(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_ec9b0 {
    pub unsafe fn v8_Make_fn_Int64Representation_6773a(
        func: Option<unsafe fn(usize, f64) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_836c::internal_Build_0_693_8b28c(
                &mut CFunctionBuilder::internal_Fn__fn_737_fd319::<unsafe fn(usize, f64) -> f64, f64, f64, true>(
                    &mut CFunctionBuilder::new(),
                    func,
                ),
            );
        }
        CFunctionBuilderWithFunction_836c::internal_Build_1_693_5104e(
            &mut CFunctionBuilder::internal_Fn__fn_737_fd319::<unsafe fn(usize, f64) -> f64, f64, f64, true>(
                &mut CFunctionBuilder::new(),
                func,
            ),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_7ab4f {
    pub unsafe fn v8_Make_fn_Int64Representation_dcca7(
        func: Option<unsafe fn(usize, f64, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_acc2::internal_Build_0_693_fa528(
                &mut CFunctionBuilder::internal_Fn__fn_737_ab455::<
                    unsafe fn(usize, f64, *mut FastApiCallbackOptions) -> f64,
                    f64,
                    f64,
                    true,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_acc2::internal_Build_1_693_c8a22(
            &mut CFunctionBuilder::internal_Fn__fn_737_ab455::<
                unsafe fn(usize, f64, *mut FastApiCallbackOptions) -> f64,
                f64,
                f64,
                true,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_450b4 {
    pub unsafe fn v8_Make_fn_Int64Representation_b328f(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> f32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_78be::internal_Build_0_693_35159(
                &mut CFunctionBuilder::internal_Fn__fn_737_e1367::<f32>(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_78be::internal_Build_1_693_09b4b(
            &mut CFunctionBuilder::internal_Fn__fn_737_e1367::<f32>(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_21239 {
    pub unsafe fn v8_Make_fn_Int64Representation_85770(
        func: Option<unsafe fn(usize, f32) -> f32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_52fa::internal_Build_0_693_4007e(
                &mut CFunctionBuilder::internal_Fn__fn_737_fd319::<unsafe fn(usize, f32) -> f32, f32, f32, true>(
                    &mut CFunctionBuilder::new(),
                    func,
                ),
            );
        }
        CFunctionBuilderWithFunction_52fa::internal_Build_1_693_c0af3(
            &mut CFunctionBuilder::internal_Fn__fn_737_fd319::<unsafe fn(usize, f32) -> f32, f32, f32, true>(
                &mut CFunctionBuilder::new(),
                func,
            ),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_36c25 {
    pub unsafe fn v8_Make_fn_Int64Representation_28d5a(
        func: Option<unsafe fn(usize, f32, *mut FastApiCallbackOptions) -> f32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_4a4c::internal_Build_0_693_cfd38(
                &mut CFunctionBuilder::internal_Fn__fn_737_ab455::<
                    unsafe fn(usize, f32, *mut FastApiCallbackOptions) -> f32,
                    f32,
                    f32,
                    true,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_4a4c::internal_Build_1_693_1a028(
            &mut CFunctionBuilder::internal_Fn__fn_737_ab455::<
                unsafe fn(usize, f32, *mut FastApiCallbackOptions) -> f32,
                f32,
                f32,
                true,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_2729b {
    pub unsafe fn v8_Make_fn_Int64Representation_fbb2f(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_66de::internal_Build_0_693_bd96a(
                &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                    unsafe fn(usize, *const FastOneByteString) -> i32,
                    i32,
                    Object,
                    *const FastOneByteString,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_66de::internal_Build_1_693_c97ec(
            &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                unsafe fn(usize, *const FastOneByteString) -> i32,
                i32,
                Object,
                *const FastOneByteString,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_b744b {
    pub unsafe fn v8_Make_fn_Int64Representation_b2b16(
        func: Option<unsafe fn(usize, i32) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_39f7::internal_Build_0_693_91f2e(
                &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<unsafe fn(usize, i32) -> i32, i32, Object, i32>(
                    &mut CFunctionBuilder::new(),
                    func,
                ),
            );
        }
        CFunctionBuilderWithFunction_39f7::internal_Build_1_693_c0f77(
            &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<unsafe fn(usize, i32) -> i32, i32, Object, i32>(
                &mut CFunctionBuilder::new(),
                func,
            ),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_0be96 {
    pub unsafe fn v8_Make_fn_Int64Representation_b63aa(
        func: Option<unsafe fn(usize, i32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_b08e::internal_Build_0_693_40f5e(
                &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                    unsafe fn(usize, i32, *mut FastApiCallbackOptions) -> i32,
                    i32,
                    Object,
                    i32,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_b08e::internal_Build_1_693_03c8e(
            &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                unsafe fn(usize, i32, *mut FastApiCallbackOptions) -> i32,
                i32,
                Object,
                i32,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_1c4e2 {
    pub unsafe fn v8_Make_fn_Int64Representation_55e62(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> isize>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_5a8a::internal_Build_0_693_dc24b(
                &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                    unsafe fn(usize, *const FastOneByteString) -> isize,
                    isize,
                    Object,
                    *const FastOneByteString,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_5a8a::internal_Build_1_693_44304(
            &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                unsafe fn(usize, *const FastOneByteString) -> isize,
                isize,
                Object,
                *const FastOneByteString,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_9ca20 {
    pub unsafe fn v8_Make_fn_Int64Representation_1e31d(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> u32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_609b::internal_Build_0_693_b4b1b(
                &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                    unsafe fn(usize, *const FastOneByteString) -> u32,
                    u32,
                    Object,
                    *const FastOneByteString,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_609b::internal_Build_1_693_bc7e9(
            &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                unsafe fn(usize, *const FastOneByteString) -> u32,
                u32,
                Object,
                *const FastOneByteString,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_eb5e9 {
    pub unsafe fn v8_Make_fn_Int64Representation_ae509(
        func: Option<unsafe fn(usize, u32) -> u32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_76a3::internal_Build_0_693_75727(
                &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<unsafe fn(usize, u32) -> u32, u32, Object, u32>(
                    &mut CFunctionBuilder::new(),
                    func,
                ),
            );
        }
        CFunctionBuilderWithFunction_76a3::internal_Build_1_693_8305d(
            &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<unsafe fn(usize, u32) -> u32, u32, Object, u32>(
                &mut CFunctionBuilder::new(),
                func,
            ),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_4a9d4 {
    pub unsafe fn v8_Make_fn_Int64Representation_4adcf(
        func: Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> u32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_cc32::internal_Build_0_693_04334(
                &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                    unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> u32,
                    u32,
                    Object,
                    u32,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_cc32::internal_Build_1_693_69ae7(
            &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> u32,
                u32,
                Object,
                u32,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_347f6 {
    pub unsafe fn v8_Make_fn_Int64Representation_ed245(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> usize>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_25ee::internal_Build_0_693_aad2f(
                &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                    unsafe fn(usize, *const FastOneByteString) -> usize,
                    usize,
                    Object,
                    *const FastOneByteString,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_25ee::internal_Build_1_693_d60e6(
            &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                unsafe fn(usize, *const FastOneByteString) -> usize,
                usize,
                Object,
                *const FastOneByteString,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl CFunction_ArgUnwrap<Option<unsafe fn(usize, bool)>> {
    pub unsafe fn v8_Make_fn_Int64Representation_f6293(
        func: Option<unsafe fn(usize, bool)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_aeb8::internal_Build_0_693_98966(
                &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<unsafe fn(usize, bool), (), Object, bool>(
                    &mut CFunctionBuilder::new(),
                    func,
                ),
            );
        }
        CFunctionBuilderWithFunction_aeb8::internal_Build_1_693_bc9c4(
            &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<unsafe fn(usize, bool), (), Object, bool>(
                &mut CFunctionBuilder::new(),
                func,
            ),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_1a5cb {
    pub unsafe fn v8_Make_fn_Int64Representation_797fb(
        func: Option<unsafe fn(usize, bool, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_4403::internal_Build_0_693_ac0ba(
                &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                    unsafe fn(usize, bool, *mut FastApiCallbackOptions),
                    (),
                    Object,
                    bool,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_4403::internal_Build_1_693_b06ab(
            &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                unsafe fn(usize, bool, *mut FastApiCallbackOptions),
                (),
                Object,
                bool,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl CFunction_ArgUnwrap<Option<unsafe fn(usize, *const FastOneByteString)>> {
    pub unsafe fn v8_Make_fn_Int64Representation_06331(
        func: Option<unsafe fn(usize, *const FastOneByteString)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_e7d2::internal_Build_0_693_ee5c7(
                &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                    unsafe fn(usize, *const FastOneByteString),
                    (),
                    Object,
                    *const FastOneByteString,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_e7d2::internal_Build_1_693_cd83f(
            &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                unsafe fn(usize, *const FastOneByteString),
                (),
                Object,
                *const FastOneByteString,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl CFunction_ArgUnwrap<Option<unsafe fn(usize, f64)>> {
    pub unsafe fn v8_Make_fn_Int64Representation_9aaaf(
        func: Option<unsafe fn(usize, f64)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_0aad::internal_Build_0_693_f7a83(
                &mut CFunctionBuilder::internal_Fn__fn_737_fd319::<unsafe fn(usize, f64), (), f64, false>(
                    &mut CFunctionBuilder::new(),
                    func,
                ),
            );
        }
        CFunctionBuilderWithFunction_0aad::internal_Build_1_693_1e606(
            &mut CFunctionBuilder::internal_Fn__fn_737_fd319::<unsafe fn(usize, f64), (), f64, false>(
                &mut CFunctionBuilder::new(),
                func,
            ),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_40c52 {
    pub unsafe fn v8_Make_fn_Int64Representation_d7ba0(
        func: Option<unsafe fn(usize, f64, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_d2c8::internal_Build_0_693_ffaac(
                &mut CFunctionBuilder::internal_Fn__fn_737_ab455::<
                    unsafe fn(usize, f64, *mut FastApiCallbackOptions),
                    (),
                    f64,
                    false,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_d2c8::internal_Build_1_693_06dc4(
            &mut CFunctionBuilder::internal_Fn__fn_737_ab455::<
                unsafe fn(usize, f64, *mut FastApiCallbackOptions),
                (),
                f64,
                false,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl CFunction_ArgUnwrap<Option<unsafe fn(usize, f32)>> {
    pub unsafe fn v8_Make_fn_Int64Representation_75295(
        func: Option<unsafe fn(usize, f32)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_87c0::internal_Build_0_693_b6e9a(
                &mut CFunctionBuilder::internal_Fn__fn_737_fd319::<unsafe fn(usize, f32), (), f32, false>(
                    &mut CFunctionBuilder::new(),
                    func,
                ),
            );
        }
        CFunctionBuilderWithFunction_87c0::internal_Build_1_693_c3b63(
            &mut CFunctionBuilder::internal_Fn__fn_737_fd319::<unsafe fn(usize, f32), (), f32, false>(
                &mut CFunctionBuilder::new(),
                func,
            ),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_47d47 {
    pub unsafe fn v8_Make_fn_Int64Representation_1c2cd(
        func: Option<unsafe fn(usize, f32, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_3f67::internal_Build_0_693_a0198(
                &mut CFunctionBuilder::internal_Fn__fn_737_ab455::<
                    unsafe fn(usize, f32, *mut FastApiCallbackOptions),
                    (),
                    f32,
                    false,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_3f67::internal_Build_1_693_ff1f3(
            &mut CFunctionBuilder::internal_Fn__fn_737_ab455::<
                unsafe fn(usize, f32, *mut FastApiCallbackOptions),
                (),
                f32,
                false,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl CFunction_ArgUnwrap<Option<unsafe fn(usize, i32)>> {
    pub unsafe fn v8_Make_fn_Int64Representation_6b16e(
        func: Option<unsafe fn(usize, i32)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_37f1::internal_Build_0_693_03af7(
                &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<unsafe fn(usize, i32), (), Object, i32>(
                    &mut CFunctionBuilder::new(),
                    func,
                ),
            );
        }
        CFunctionBuilderWithFunction_37f1::internal_Build_1_693_a647b(
            &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<unsafe fn(usize, i32), (), Object, i32>(
                &mut CFunctionBuilder::new(),
                func,
            ),
        )
    }
}

impl CFunction_ArgUnwrap<Option<unsafe fn(usize, isize)>> {
    pub unsafe fn v8_Make_fn_Int64Representation_e0e54(
        func: Option<unsafe fn(usize, isize)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_e6dc::internal_Build_0_693_ea08c(
                &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<unsafe fn(usize, isize), (), Object, isize>(
                    &mut CFunctionBuilder::new(),
                    func,
                ),
            );
        }
        CFunctionBuilderWithFunction_e6dc::internal_Build_1_693_558d0(
            &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<unsafe fn(usize, isize), (), Object, isize>(
                &mut CFunctionBuilder::new(),
                func,
            ),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_4eb09 {
    pub unsafe fn v8_Make_fn_Int64Representation_96dff(
        func: Option<unsafe fn(usize, isize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_a741::internal_Build_0_693_96d80(
                &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                    unsafe fn(usize, isize, *mut FastApiCallbackOptions),
                    (),
                    Object,
                    isize,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_a741::internal_Build_1_693_7d8fa(
            &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                unsafe fn(usize, isize, *mut FastApiCallbackOptions),
                (),
                Object,
                isize,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl CFunction_ArgUnwrap<Option<unsafe fn(usize, u32)>> {
    pub unsafe fn v8_Make_fn_Int64Representation_135ca(
        func: Option<unsafe fn(usize, u32)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_752b::internal_Build_0_693_ca518(
                &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<unsafe fn(usize, u32), (), Object, u32>(
                    &mut CFunctionBuilder::new(),
                    func,
                ),
            );
        }
        CFunctionBuilderWithFunction_752b::internal_Build_1_693_a4d9f(
            &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<unsafe fn(usize, u32), (), Object, u32>(
                &mut CFunctionBuilder::new(),
                func,
            ),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_db573 {
    pub unsafe fn v8_Make_fn_Int64Representation_2cf38(
        func: Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_acdc::internal_Build_0_693_33e83(
                &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                    unsafe fn(usize, u32, *mut FastApiCallbackOptions),
                    (),
                    Object,
                    u32,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_acdc::internal_Build_1_693_bba06(
            &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                unsafe fn(usize, u32, *mut FastApiCallbackOptions),
                (),
                Object,
                u32,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl CFunction_ArgUnwrap<Option<unsafe fn(usize, usize)>> {
    pub unsafe fn v8_Make_fn_Int64Representation_0eb36(
        func: Option<unsafe fn(usize, usize)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_3983::internal_Build_0_693_6a7cf(
                &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<unsafe fn(usize, usize), (), Object, usize>(
                    &mut CFunctionBuilder::new(),
                    func,
                ),
            );
        }
        CFunctionBuilderWithFunction_3983::internal_Build_1_693_e8153(
            &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<unsafe fn(usize, usize), (), Object, usize>(
                &mut CFunctionBuilder::new(),
                func,
            ),
        )
    }

    pub unsafe fn v8_Make_fn_Int64Representation_6d58f(
        func: Option<unsafe fn(usize, usize)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_4afe::internal_Build_0_693_7ac62(
                &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<unsafe fn(usize, usize), (), Object, Local<Value>>(
                    &mut CFunctionBuilder::new(),
                    func,
                ),
            );
        }
        CFunctionBuilderWithFunction_4afe::internal_Build_1_693_08d9a(
            &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<unsafe fn(usize, usize), (), Object, Local<Value>>(
                &mut CFunctionBuilder::new(),
                func,
            ),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_b75df {
    pub unsafe fn v8_Make_fn_Int64Representation_85b85(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_3fc4::internal_Build_0_693_0aec0(
                &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                    unsafe fn(usize, usize, *mut FastApiCallbackOptions),
                    (),
                    Object,
                    usize,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_3fc4::internal_Build_1_693_5afea(
            &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                unsafe fn(usize, usize, *mut FastApiCallbackOptions),
                (),
                Object,
                usize,
            >(&mut CFunctionBuilder::new(), func),
        )
    }

    pub unsafe fn v8_Make_fn_Int64Representation_c0afb(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_5d84::internal_Build_0_693_ea199(
                &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                    unsafe fn(usize, usize, *mut FastApiCallbackOptions),
                    (),
                    Object,
                    Local<Value>,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_5d84::internal_Build_1_693_61bc2(
            &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                unsafe fn(usize, usize, *mut FastApiCallbackOptions),
                (),
                Object,
                Local<Value>,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl CFunction_ArgUnwrap<Option<unsafe fn(usize, *mut FastApiCallbackOptions)>> {
    pub unsafe fn v8_Make_fn_Int64Representation_9327e(
        func: Option<unsafe fn(usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_f892::internal_Build_0_693_3b5d0(
                &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                    unsafe fn(usize, *mut FastApiCallbackOptions),
                    (),
                    Object,
                    *mut FastApiCallbackOptions,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_f892::internal_Build_1_693_d2663(
            &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                unsafe fn(usize, *mut FastApiCallbackOptions),
                (),
                Object,
                *mut FastApiCallbackOptions,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_25807 {
    pub unsafe fn v8_Make_fn_Int64Representation_f9147(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> *mut rt::c_void>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_66ea::internal_Build_0_693_73b50(
                &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                    unsafe fn(usize, *const FastOneByteString) -> *mut rt::c_void,
                    *mut rt::c_void,
                    Object,
                    *const FastOneByteString,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_66ea::internal_Build_1_693_eea97(
            &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                unsafe fn(usize, *const FastOneByteString) -> *mut rt::c_void,
                *mut rt::c_void,
                Object,
                *const FastOneByteString,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}
