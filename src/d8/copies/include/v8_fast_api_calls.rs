// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-fast-api-calls.h

use crate::include::v8_fast_api_calls::{
    CFunction, CFunctionBuilder, CFunctionBuilderWithFunction_00e1, CFunctionBuilderWithFunction_0410,
    CFunctionBuilderWithFunction_06cc, CFunctionBuilderWithFunction_1297, CFunctionBuilderWithFunction_14cc,
    CFunctionBuilderWithFunction_230c, CFunctionBuilderWithFunction_241f, CFunctionBuilderWithFunction_247d,
    CFunctionBuilderWithFunction_293a, CFunctionBuilderWithFunction_2c1f, CFunctionBuilderWithFunction_3e84,
    CFunctionBuilderWithFunction_41ce, CFunctionBuilderWithFunction_48db, CFunctionBuilderWithFunction_4d84,
    CFunctionBuilderWithFunction_5546, CFunctionBuilderWithFunction_75c6, CFunctionBuilderWithFunction_7ac6,
    CFunctionBuilderWithFunction_7d8b, CFunctionBuilderWithFunction_7f96, CFunctionBuilderWithFunction_c9a9,
    CFunctionBuilderWithFunction_cdb0, CFunctionBuilderWithFunction_d03b, CFunctionBuilderWithFunction_d4c0,
    CFunctionBuilderWithFunction_d515, CFunctionBuilderWithFunction_d59b, CFunctionBuilderWithFunction_f287,
    CFunctionBuilderWithFunction_f38c, CFunctionBuilderWithFunction_f555, CFunctionInfo, CFunctionInfoImpl_0_06c0,
    CFunctionInfoImpl_0_0b4b, CFunctionInfoImpl_0_0d77, CFunctionInfoImpl_0_0f1d, CFunctionInfoImpl_0_118f,
    CFunctionInfoImpl_0_1999, CFunctionInfoImpl_0_218b, CFunctionInfoImpl_0_3580, CFunctionInfoImpl_0_398d,
    CFunctionInfoImpl_0_57d5, CFunctionInfoImpl_0_5e5a, CFunctionInfoImpl_0_61be, CFunctionInfoImpl_0_63f6,
    CFunctionInfoImpl_0_68d5, CFunctionInfoImpl_0_7a2e, CFunctionInfoImpl_0_7dc0, CFunctionInfoImpl_0_8333,
    CFunctionInfoImpl_0_8915, CFunctionInfoImpl_0_9611, CFunctionInfoImpl_0_a924, CFunctionInfoImpl_0_b263,
    CFunctionInfoImpl_0_bac3, CFunctionInfoImpl_0_cdf0, CFunctionInfoImpl_0_e253, CFunctionInfoImpl_0_e8d8,
    CFunctionInfoImpl_0_ee63, CFunctionInfoImpl_0_f9df, CFunctionInfoImpl_0_fbe6, CFunctionInfoImpl_1_01db,
    CFunctionInfoImpl_1_042e, CFunctionInfoImpl_1_11b7, CFunctionInfoImpl_1_1c16, CFunctionInfoImpl_1_25ce,
    CFunctionInfoImpl_1_4f6b, CFunctionInfoImpl_1_50ba, CFunctionInfoImpl_1_59ac, CFunctionInfoImpl_1_5fc4,
    CFunctionInfoImpl_1_723b, CFunctionInfoImpl_1_8996, CFunctionInfoImpl_1_b5aa, CFunctionInfoImpl_1_de52,
    CFunctionInfoImpl_1_df5a, CFunctionInfoImpl_1_dfa1, CFunctionInfoImpl_1_f4a4, CFunctionInfoImpl_1_f709,
    CFunctionInfo_Int64Representation, CFunction_ArgUnwrap, CTypeInfo, FastApiCallbackOptions, FastOneByteString,
    TypeInfoHelper_f32, TypeInfoHelper_f64, c_function_info_int64_representation, c_type_info_flags,
    internal_CFunctionInfoImpl_82943, internal_CFunctionInfoImpl_adf73, internal_CFunctionInfoImpl_eb109,
    v8_CFunction_ArgUnwrap_fn_06979, v8_CFunction_ArgUnwrap_fn_2625b, v8_CFunction_ArgUnwrap_fn_44f28,
    v8_CFunction_ArgUnwrap_fn_5d3d5, v8_CFunction_ArgUnwrap_fn_72fac, v8_CFunction_ArgUnwrap_fn_7cef6,
    v8_CFunction_ArgUnwrap_fn_86f52, v8_CFunction_ArgUnwrap_fn_87c1e, v8_CFunction_ArgUnwrap_fn_acf3a,
    v8_CFunction_ArgUnwrap_fn_b75df, v8_CFunction_ArgUnwrap_fn_b8d95, v8_CFunction_ArgUnwrap_fn_b8f41,
    v8_CFunction_ArgUnwrap_fn_c6f97, v8_CFunction_ArgUnwrap_fn_c98e6, v8_CFunction_ArgUnwrap_fn_e5b5f,
    v8_CFunction_ArgUnwrap_fn_e7f30, v8_CTypeInfoBuilder_1571b, v8_CTypeInfoBuilder_d30bf,
};
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_value::Value;

impl CFunction {
    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_0a2c2(
        func: Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_06979::v8_Make_fn_Int64Representation_87d3f(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_e2d6b(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_c98e6::v8_Make_fn_Int64Representation_b22f3(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_f92c0(
        func: Option<unsafe fn(usize, *mut rt::c_void, *mut rt::c_void, *mut FastApiCallbackOptions) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_2625b::v8_Make_fn_Int64Representation_13f2d(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_39457(
        func: Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_7cef6::v8_Make_fn_Int64Representation_4f4ae(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_c0fa6(
        func: Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_86f52::v8_Make_fn_Int64Representation_26c20(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_6f3dd(
        func: Option<unsafe fn(usize, i32, u32, isize, usize, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_c6f97::v8_Make_fn_Int64Representation_f88c0(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_16bdd(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_b8f41::v8_Make_fn_Int64Representation_888a7(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_c3478(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_b8f41::v8_Make_fn_Int64Representation_a0dc7(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_69af6(
        func: Option<unsafe fn(usize) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = CFunction_ArgUnwrap::<Option<unsafe fn(usize) -> i32>>::v8_Make_fn_Int64Representation_0b865(
            func, int64_rep,
        );
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_1e05d(
        func: Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_72fac::v8_Make_fn_Int64Representation_47c83(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_b9bc4(
        func: Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_87c1e::v8_Make_fn_Int64Representation_5cc00(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_d96de(
        func: Option<unsafe fn(usize, i32, i32, i32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_5d3d5::v8_Make_fn_Int64Representation_7a3e7(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_82c81(
        func: Option<unsafe fn(usize, i32, u32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_b8d95::v8_Make_fn_Int64Representation_8e7b1(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_5e907(
        func: Option<unsafe fn(usize, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_44f28::v8_Make_fn_Int64Representation_c86d0(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_1aeb8(
        func: Option<unsafe fn(usize, *const FastOneByteString, usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_e5b5f::v8_Make_fn_Int64Representation_9f247(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_aaa48(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_b75df::v8_Make_fn_Int64Representation_acc21(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_9c036(
        func: Option<unsafe fn(usize, *mut FastApiCallbackOptions) -> *mut rt::c_void>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_acf3a::v8_Make_fn_Int64Representation_74513(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_c20b8(
        func: Option<unsafe fn(usize, *mut rt::c_void, *mut FastApiCallbackOptions) -> *mut rt::c_void>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_e7f30::v8_Make_fn_Int64Representation_cea1b(func, int64_rep);
        result
    }
}

impl CFunctionInfoImpl_0_b263 {
    #[inline]
    pub unsafe fn internal_ctor_c7465(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<bool>::v8_Build_72f34(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            v8_CTypeInfoBuilder_d30bf::<i32, 2>::v8_Build_9e149::<{ c_type_info_flags::kEnforceRangeBit }>(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl CFunctionInfoImpl_0_bac3 {
    #[inline]
    pub unsafe fn internal_ctor_9ebed(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<bool>::v8_Build_72f34(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            v8_CTypeInfoBuilder_d30bf::<isize, 2>::v8_Build_4240f::<{ c_type_info_flags::kEnforceRangeBit }>(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl CFunctionInfoImpl_0_118f {
    #[inline]
    pub unsafe fn internal_ctor_a7db1(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<bool>::v8_Build_72f34(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            v8_CTypeInfoBuilder_d30bf::<u32, 2>::v8_Build_93caf::<{ c_type_info_flags::kEnforceRangeBit }>(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl CFunctionInfoImpl_0_3580 {
    #[inline]
    pub unsafe fn internal_ctor_ae8b5(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<bool>::v8_Build_72f34(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            v8_CTypeInfoBuilder_d30bf::<usize, 2>::v8_Build_68463::<{ c_type_info_flags::kEnforceRangeBit }>(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl CFunctionInfoImpl_0_e253 {
    #[inline]
    pub unsafe fn internal_ctor_ffbf2(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            5,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<bool>::v8_Build_72f34(),
            v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            v8_CTypeInfoBuilder_d30bf::<i32, 4>::v8_Build_9e149::<{ c_type_info_flags::kClampBit }>(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl CFunctionInfoImpl_0_68d5 {
    #[inline]
    pub unsafe fn internal_ctor_0fd3a(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            5,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<bool>::v8_Build_72f34(),
            v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            v8_CTypeInfoBuilder_d30bf::<isize, 4>::v8_Build_4240f::<{ c_type_info_flags::kClampBit }>(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl CFunctionInfoImpl_0_0f1d {
    #[inline]
    pub unsafe fn internal_ctor_7b766(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            5,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<bool>::v8_Build_72f34(),
            v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            v8_CTypeInfoBuilder_d30bf::<u32, 4>::v8_Build_93caf::<{ c_type_info_flags::kClampBit }>(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl CFunctionInfoImpl_0_06c0 {
    #[inline]
    pub unsafe fn internal_ctor_917bf(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            5,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<bool>::v8_Build_72f34(),
            v8_CTypeInfoBuilder_1571b::<f64>::v8_Build_8c481(),
            v8_CTypeInfoBuilder_d30bf::<usize, 4>::v8_Build_68463::<{ c_type_info_flags::kClampBit }>(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl CFunctionInfoImpl_0_ee63 {
    #[inline]
    pub unsafe fn internal_ctor_141a8(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            7,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            v8_CTypeInfoBuilder_1571b::<i32>::v8_Build_b8620(),
            v8_CTypeInfoBuilder_d30bf::<i32, 2>::v8_Build_9e149::<{ c_type_info_flags::kEnforceRangeBit }>(),
            v8_CTypeInfoBuilder_1571b::<u32>::v8_Build_a77ac(),
            v8_CTypeInfoBuilder_d30bf::<u32, 2>::v8_Build_93caf::<{ c_type_info_flags::kEnforceRangeBit }>(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl CFunctionInfoImpl_0_63f6 {
    #[inline]
    pub unsafe fn internal_ctor_83966(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_d30bf::<f64, 8>::v8_Build_ef529(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl CFunctionInfoImpl_0_61be {
    #[inline]
    pub unsafe fn internal_ctor_3bbb0(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &v8_CTypeInfoBuilder_1571b::<()>::v8_Build_60e78(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            v8_CTypeInfoBuilder_1571b::<Local<Object>>::v8_Build_e1971(),
            v8_CTypeInfoBuilder_d30bf::<f32, 8>::v8_Build_3ce8f(),
            v8_CTypeInfoBuilder_1571b::<*mut FastApiCallbackOptions>::v8_Build_ae4b1(),
        ];
    }
}

impl v8_CTypeInfoBuilder_d30bf<f64, 8> {
    #[inline]
    pub unsafe fn v8_Build_ef529() -> CTypeInfo {
        let kFlags = c_type_info_flags::kIsRestrictedBit;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_f64::Type(), kFlags)
    }
}

impl v8_CTypeInfoBuilder_d30bf<f32, 8> {
    #[inline]
    pub unsafe fn v8_Build_3ce8f() -> CTypeInfo {
        let kFlags = c_type_info_flags::kIsRestrictedBit;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_f32::Type(), kFlags)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_2f0d {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_a168 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_fea1 {
    pub fn_: *const rt::c_void,
}

impl CFunctionBuilderWithFunction_2f0d {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }

    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_2f0d_Build_1_instance_guard.begin() {
            internal_CFunctionInfoImpl_82943::<1>::ctor(CFunctionBuilderWithFunction_2f0d_Build_1_instance.p());
            CFunctionBuilderWithFunction_2f0d_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_2f0d_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_2f0d_Build_0_instance_guard.begin() {
            internal_CFunctionInfoImpl_82943::<0>::ctor(CFunctionBuilderWithFunction_2f0d_Build_0_instance.p());
            CFunctionBuilderWithFunction_2f0d_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_2f0d_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_a168 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }

    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_a168_Build_1_instance_guard.begin() {
            internal_CFunctionInfoImpl_adf73::<1>::ctor(CFunctionBuilderWithFunction_a168_Build_1_instance.p());
            CFunctionBuilderWithFunction_a168_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_a168_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_a168_Build_0_instance_guard.begin() {
            internal_CFunctionInfoImpl_adf73::<0>::ctor(CFunctionBuilderWithFunction_a168_Build_0_instance.p());
            CFunctionBuilderWithFunction_a168_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_a168_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_fea1 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }

    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_fea1_Build_1_instance_guard.begin() {
            internal_CFunctionInfoImpl_eb109::<1>::ctor(CFunctionBuilderWithFunction_fea1_Build_1_instance.p());
            CFunctionBuilderWithFunction_fea1_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_fea1_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_fea1_Build_0_instance_guard.begin() {
            internal_CFunctionInfoImpl_eb109::<0>::ctor(CFunctionBuilderWithFunction_fea1_Build_0_instance.p());
            CFunctionBuilderWithFunction_fea1_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_fea1_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_247d {
    #[inline]
    pub unsafe fn internal_Build_0_693_aa601(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_247d_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_b263::internal_ctor_c7465(CFunctionBuilderWithFunction_247d_Build_0_instance.p());
            CFunctionBuilderWithFunction_247d_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_247d_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_5546 {
    #[inline]
    pub unsafe fn internal_Build_0_693_74d4c(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_5546_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_bac3::internal_ctor_9ebed(CFunctionBuilderWithFunction_5546_Build_0_instance.p());
            CFunctionBuilderWithFunction_5546_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_5546_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_d515 {
    #[inline]
    pub unsafe fn internal_Build_0_693_5bf8c(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_d515_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_118f::internal_ctor_a7db1(CFunctionBuilderWithFunction_d515_Build_0_instance.p());
            CFunctionBuilderWithFunction_d515_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_d515_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_d03b {
    #[inline]
    pub unsafe fn internal_Build_0_693_28c91(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_d03b_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_3580::internal_ctor_ae8b5(CFunctionBuilderWithFunction_d03b_Build_0_instance.p());
            CFunctionBuilderWithFunction_d03b_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_d03b_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_14cc {
    #[inline]
    pub unsafe fn internal_Build_1_693_9a119(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_14cc_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_50ba::internal_ctor_1b3ab(CFunctionBuilderWithFunction_14cc_Build_1_instance.p());
            CFunctionBuilderWithFunction_14cc_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_14cc_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_09dcd(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_14cc_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_398d::internal_ctor_1b3ab(CFunctionBuilderWithFunction_14cc_Build_0_instance.p());
            CFunctionBuilderWithFunction_14cc_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_14cc_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_7ac6 {
    #[inline]
    pub unsafe fn internal_Build_1_693_0ac8b(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_7ac6_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_01db::internal_ctor_d7c4f(CFunctionBuilderWithFunction_7ac6_Build_1_instance.p());
            CFunctionBuilderWithFunction_7ac6_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_7ac6_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_4fa3f(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_7ac6_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_0b4b::internal_ctor_d7c4f(CFunctionBuilderWithFunction_7ac6_Build_0_instance.p());
            CFunctionBuilderWithFunction_7ac6_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_7ac6_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_293a {
    #[inline]
    pub unsafe fn internal_Build_1_693_bf208(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_293a_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_11b7::internal_ctor_ccfa3(CFunctionBuilderWithFunction_293a_Build_1_instance.p());
            CFunctionBuilderWithFunction_293a_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_293a_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_f3089(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_293a_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_0d77::internal_ctor_ccfa3(CFunctionBuilderWithFunction_293a_Build_0_instance.p());
            CFunctionBuilderWithFunction_293a_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_293a_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_230c {
    #[inline]
    pub unsafe fn internal_Build_0_693_3718e(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_230c_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_e253::internal_ctor_ffbf2(CFunctionBuilderWithFunction_230c_Build_0_instance.p());
            CFunctionBuilderWithFunction_230c_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_230c_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_c9a9 {
    #[inline]
    pub unsafe fn internal_Build_0_693_097a0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_c9a9_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_68d5::internal_ctor_0fd3a(CFunctionBuilderWithFunction_c9a9_Build_0_instance.p());
            CFunctionBuilderWithFunction_c9a9_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_c9a9_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_1297 {
    #[inline]
    pub unsafe fn internal_Build_0_693_d8c8c(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_1297_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_0f1d::internal_ctor_7b766(CFunctionBuilderWithFunction_1297_Build_0_instance.p());
            CFunctionBuilderWithFunction_1297_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_1297_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_0410 {
    #[inline]
    pub unsafe fn internal_Build_0_693_5fff2(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_0410_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_06c0::internal_ctor_917bf(CFunctionBuilderWithFunction_0410_Build_0_instance.p());
            CFunctionBuilderWithFunction_0410_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_0410_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_f287 {
    #[inline]
    pub unsafe fn internal_Build_1_693_e0657(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_f287_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_042e::internal_ctor_6dfb7(CFunctionBuilderWithFunction_f287_Build_1_instance.p());
            CFunctionBuilderWithFunction_f287_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_f287_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_92efb(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_f287_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_f9df::internal_ctor_6dfb7(CFunctionBuilderWithFunction_f287_Build_0_instance.p());
            CFunctionBuilderWithFunction_f287_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_f287_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_41ce {
    #[inline]
    pub unsafe fn internal_Build_1_693_a1cbf(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_41ce_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_f4a4::internal_ctor_6208f(CFunctionBuilderWithFunction_41ce_Build_1_instance.p());
            CFunctionBuilderWithFunction_41ce_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_41ce_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_f4e8b(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_41ce_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_7a2e::internal_ctor_6208f(CFunctionBuilderWithFunction_41ce_Build_0_instance.p());
            CFunctionBuilderWithFunction_41ce_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_41ce_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_f555 {
    #[inline]
    pub unsafe fn internal_Build_1_693_9be01(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_f555_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_25ce::internal_ctor_b567f(CFunctionBuilderWithFunction_f555_Build_1_instance.p());
            CFunctionBuilderWithFunction_f555_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_f555_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_22aa4(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_f555_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_57d5::internal_ctor_b567f(CFunctionBuilderWithFunction_f555_Build_0_instance.p());
            CFunctionBuilderWithFunction_f555_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_f555_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_cdb0 {
    #[inline]
    pub unsafe fn internal_Build_1_693_522cb(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_cdb0_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_de52::internal_ctor_08379(CFunctionBuilderWithFunction_cdb0_Build_1_instance.p());
            CFunctionBuilderWithFunction_cdb0_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_cdb0_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_7918d(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_cdb0_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_a924::internal_ctor_08379(CFunctionBuilderWithFunction_cdb0_Build_0_instance.p());
            CFunctionBuilderWithFunction_cdb0_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_cdb0_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_00e1 {
    #[inline]
    pub unsafe fn internal_Build_0_693_0d596(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_00e1_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_ee63::internal_ctor_141a8(CFunctionBuilderWithFunction_00e1_Build_0_instance.p());
            CFunctionBuilderWithFunction_00e1_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_00e1_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_241f {
    #[inline]
    pub unsafe fn internal_Build_1_693_3d486(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_241f_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_5fc4::internal_ctor_c64ef(CFunctionBuilderWithFunction_241f_Build_1_instance.p());
            CFunctionBuilderWithFunction_241f_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_241f_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_69efe(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_241f_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_e8d8::internal_ctor_c64ef(CFunctionBuilderWithFunction_241f_Build_0_instance.p());
            CFunctionBuilderWithFunction_241f_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_241f_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_3e84 {
    #[inline]
    pub unsafe fn internal_Build_1_693_77067(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_3e84_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_8996::internal_ctor_7c34f(CFunctionBuilderWithFunction_3e84_Build_1_instance.p());
            CFunctionBuilderWithFunction_3e84_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_3e84_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_8cfdf(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_3e84_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_8915::internal_ctor_7c34f(CFunctionBuilderWithFunction_3e84_Build_0_instance.p());
            CFunctionBuilderWithFunction_3e84_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_3e84_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_f38c {
    #[inline]
    pub unsafe fn internal_Build_1_693_c630a(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_f38c_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_b5aa::internal_ctor_a685f(CFunctionBuilderWithFunction_f38c_Build_1_instance.p());
            CFunctionBuilderWithFunction_f38c_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_f38c_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_7cd46(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_f38c_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_7dc0::internal_ctor_a685f(CFunctionBuilderWithFunction_f38c_Build_0_instance.p());
            CFunctionBuilderWithFunction_f38c_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_f38c_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_2c1f {
    #[inline]
    pub unsafe fn internal_Build_1_693_3d1e2(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_2c1f_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_723b::internal_ctor_d6a8d(CFunctionBuilderWithFunction_2c1f_Build_1_instance.p());
            CFunctionBuilderWithFunction_2c1f_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_2c1f_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_89862(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_2c1f_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_218b::internal_ctor_d6a8d(CFunctionBuilderWithFunction_2c1f_Build_0_instance.p());
            CFunctionBuilderWithFunction_2c1f_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_2c1f_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_d59b {
    #[inline]
    pub unsafe fn internal_Build_1_693_25099(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_d59b_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_59ac::internal_ctor_85a4f(CFunctionBuilderWithFunction_d59b_Build_1_instance.p());
            CFunctionBuilderWithFunction_d59b_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_d59b_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_5e440(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_d59b_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_cdf0::internal_ctor_85a4f(CFunctionBuilderWithFunction_d59b_Build_0_instance.p());
            CFunctionBuilderWithFunction_d59b_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_d59b_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_7f96 {
    #[inline]
    pub unsafe fn internal_Build_1_693_d4f76(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_7f96_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_4f6b::internal_ctor_14cd5(CFunctionBuilderWithFunction_7f96_Build_1_instance.p());
            CFunctionBuilderWithFunction_7f96_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_7f96_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_48d23(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_7f96_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_1999::internal_ctor_14cd5(CFunctionBuilderWithFunction_7f96_Build_0_instance.p());
            CFunctionBuilderWithFunction_7f96_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_7f96_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_d4c0 {
    #[inline]
    pub unsafe fn internal_Build_1_693_9b5f7(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_d4c0_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_df5a::internal_ctor_d77dd(CFunctionBuilderWithFunction_d4c0_Build_1_instance.p());
            CFunctionBuilderWithFunction_d4c0_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_d4c0_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_06aa3(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_d4c0_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_8333::internal_ctor_d77dd(CFunctionBuilderWithFunction_d4c0_Build_0_instance.p());
            CFunctionBuilderWithFunction_d4c0_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_d4c0_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_4d84 {
    #[inline]
    pub unsafe fn internal_Build_1_693_7dea5(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_4d84_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_1c16::internal_ctor_e612d(CFunctionBuilderWithFunction_4d84_Build_1_instance.p());
            CFunctionBuilderWithFunction_4d84_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_4d84_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_968e1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_4d84_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_5e5a::internal_ctor_e612d(CFunctionBuilderWithFunction_4d84_Build_0_instance.p());
            CFunctionBuilderWithFunction_4d84_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_4d84_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_75c6 {
    #[inline]
    pub unsafe fn internal_Build_1_693_1f829(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_75c6_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_dfa1::internal_ctor_5c7e7(CFunctionBuilderWithFunction_75c6_Build_1_instance.p());
            CFunctionBuilderWithFunction_75c6_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_75c6_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_16b34(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_75c6_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_fbe6::internal_ctor_5c7e7(CFunctionBuilderWithFunction_75c6_Build_0_instance.p());
            CFunctionBuilderWithFunction_75c6_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_75c6_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_48db {
    #[inline]
    pub unsafe fn internal_Build_0_693_ac452(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_48db_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_63f6::internal_ctor_83966(CFunctionBuilderWithFunction_48db_Build_0_instance.p());
            CFunctionBuilderWithFunction_48db_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_48db_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_06cc {
    #[inline]
    pub unsafe fn internal_Build_0_693_2a56d(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_06cc_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_61be::internal_ctor_3bbb0(CFunctionBuilderWithFunction_06cc_Build_0_instance.p());
            CFunctionBuilderWithFunction_06cc_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_06cc_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

impl CFunctionBuilderWithFunction_7d8b {
    #[inline]
    pub unsafe fn internal_Build_1_693_87ff7(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_7d8b_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_f709::internal_ctor_d1323(CFunctionBuilderWithFunction_7d8b_Build_1_instance.p());
            CFunctionBuilderWithFunction_7d8b_Build_1_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_7d8b_Build_1_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn internal_Build_0_693_2b244(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_7d8b_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_9611::internal_ctor_d1323(CFunctionBuilderWithFunction_7d8b_Build_0_instance.p());
            CFunctionBuilderWithFunction_7d8b_Build_0_instance_guard.end();
        }
        {
            rt::local!(v_1, CFunction);
            CFunction::ctor(
                v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_7d8b_Build_0_instance.p() as *const CFunctionInfo,
            );
            *v_1
        }
    }
}

pub static CFunctionBuilderWithFunction_7f96_Build_1_instance: rt::Global<CFunctionInfoImpl_1_4f6b> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_06cc_Build_0_instance: rt::Global<CFunctionInfoImpl_0_61be> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_1297_Build_0_instance: rt::Global<CFunctionInfoImpl_0_0f1d> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_7ac6_Build_1_instance: rt::Global<CFunctionInfoImpl_1_01db> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_41ce_Build_1_instance: rt::Global<CFunctionInfoImpl_1_f4a4> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_fea1_Build_1_instance: rt::Global<internal_CFunctionInfoImpl_eb109<1>> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_14cc_Build_0_instance: rt::Global<CFunctionInfoImpl_0_398d> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_f287_Build_1_instance: rt::Global<CFunctionInfoImpl_1_042e> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_247d_Build_0_instance: rt::Global<CFunctionInfoImpl_0_b263> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_cdb0_Build_1_instance: rt::Global<CFunctionInfoImpl_1_de52> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_f287_Build_0_instance: rt::Global<CFunctionInfoImpl_0_f9df> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_d03b_Build_0_instance: rt::Global<CFunctionInfoImpl_0_3580> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_fea1_Build_0_instance: rt::Global<internal_CFunctionInfoImpl_eb109<0>> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_241f_Build_0_instance: rt::Global<CFunctionInfoImpl_0_e8d8> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_7d8b_Build_0_instance: rt::Global<CFunctionInfoImpl_0_9611> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_00e1_Build_0_instance: rt::Global<CFunctionInfoImpl_0_ee63> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_2c1f_Build_1_instance: rt::Global<CFunctionInfoImpl_1_723b> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_d59b_Build_1_instance: rt::Global<CFunctionInfoImpl_1_59ac> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_f555_Build_0_instance: rt::Global<CFunctionInfoImpl_0_57d5> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_41ce_Build_0_instance: rt::Global<CFunctionInfoImpl_0_7a2e> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_3e84_Build_0_instance: rt::Global<CFunctionInfoImpl_0_8915> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_f38c_Build_1_instance: rt::Global<CFunctionInfoImpl_1_b5aa> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_4d84_Build_0_instance: rt::Global<CFunctionInfoImpl_0_5e5a> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_cdb0_Build_0_instance: rt::Global<CFunctionInfoImpl_0_a924> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_d59b_Build_0_instance: rt::Global<CFunctionInfoImpl_0_cdf0> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_230c_Build_0_instance: rt::Global<CFunctionInfoImpl_0_e253> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_7d8b_Build_1_instance: rt::Global<CFunctionInfoImpl_1_f709> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_d515_Build_0_instance: rt::Global<CFunctionInfoImpl_0_118f> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_c9a9_Build_0_instance: rt::Global<CFunctionInfoImpl_0_68d5> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_2c1f_Build_0_instance: rt::Global<CFunctionInfoImpl_0_218b> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_d4c0_Build_1_instance: rt::Global<CFunctionInfoImpl_1_df5a> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_293a_Build_1_instance: rt::Global<CFunctionInfoImpl_1_11b7> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_14cc_Build_1_instance: rt::Global<CFunctionInfoImpl_1_50ba> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_48db_Build_0_instance: rt::Global<CFunctionInfoImpl_0_63f6> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_4d84_Build_1_instance: rt::Global<CFunctionInfoImpl_1_1c16> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_2f0d_Build_0_instance: rt::Global<internal_CFunctionInfoImpl_82943<0>> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_a168_Build_1_instance: rt::Global<internal_CFunctionInfoImpl_adf73<1>> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_2f0d_Build_1_instance: rt::Global<internal_CFunctionInfoImpl_82943<1>> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_f555_Build_1_instance: rt::Global<CFunctionInfoImpl_1_25ce> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_75c6_Build_1_instance: rt::Global<CFunctionInfoImpl_1_dfa1> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_d4c0_Build_0_instance: rt::Global<CFunctionInfoImpl_0_8333> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_5546_Build_0_instance: rt::Global<CFunctionInfoImpl_0_bac3> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_293a_Build_0_instance: rt::Global<CFunctionInfoImpl_0_0d77> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_75c6_Build_0_instance: rt::Global<CFunctionInfoImpl_0_fbe6> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_f38c_Build_0_instance: rt::Global<CFunctionInfoImpl_0_7dc0> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_241f_Build_1_instance: rt::Global<CFunctionInfoImpl_1_5fc4> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_7f96_Build_0_instance: rt::Global<CFunctionInfoImpl_0_1999> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_a168_Build_0_instance: rt::Global<internal_CFunctionInfoImpl_adf73<0>> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_0410_Build_0_instance: rt::Global<CFunctionInfoImpl_0_06c0> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_7ac6_Build_0_instance: rt::Global<CFunctionInfoImpl_0_0b4b> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_3e84_Build_1_instance: rt::Global<CFunctionInfoImpl_1_8996> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_7ac6_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_14cc_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_293a_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_3e84_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_00e1_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_f287_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_d4c0_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_f287_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_d515_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_a168_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_48db_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_7d8b_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_fea1_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_0410_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_d59b_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_7f96_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_14cc_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_4d84_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_a168_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_3e84_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_247d_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_d59b_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_d03b_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_7d8b_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_f38c_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_41ce_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_241f_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_75c6_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_2f0d_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_4d84_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_7f96_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_2c1f_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_230c_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_2c1f_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_f555_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_c9a9_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_f555_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_5546_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_1297_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_241f_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_fea1_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_d4c0_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_cdb0_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_41ce_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_f38c_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_06cc_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_cdb0_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_293a_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_75c6_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_2f0d_Build_0_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static CFunctionBuilderWithFunction_7ac6_Build_1_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

impl CFunctionBuilder {
    #[inline]
    pub unsafe fn Fn__f64_Local_Object_cf6b(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64, *mut FastApiCallbackOptions) -> f64>,
    ) -> CFunctionBuilderWithFunction_f287 {
        CFunctionBuilderWithFunction_f287::new(
            rt::fn_address_with(fn_, rt::Signature::new(8, 0b1100000, true)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__f64_Local_Object_03a0(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64) -> f64>,
    ) -> CFunctionBuilderWithFunction_41ce {
        CFunctionBuilderWithFunction_41ce::new(
            rt::fn_address_with(fn_, rt::Signature::new(7, 0b1100000, true)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__f64_Local_Object_4836(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, u32, isize, usize, *mut FastApiCallbackOptions) -> f64>,
    ) -> CFunctionBuilderWithFunction_2f0d {
        CFunctionBuilderWithFunction_2f0d::new(
            rt::fn_address_with(fn_, rt::Signature::new(6, 0, true)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__i32_Local_Object_5c1a(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
    ) -> CFunctionBuilderWithFunction_a168 {
        CFunctionBuilderWithFunction_a168::new(
            rt::fn_address_with(fn_, rt::Signature::new(10, 0, false)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__i32_Local_Object_e910(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
    ) -> CFunctionBuilderWithFunction_241f {
        CFunctionBuilderWithFunction_241f::new(
            rt::fn_address_with(fn_, rt::Signature::new(8, 0, false)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__i32_Local_Object_efc9(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, i32, i32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
    ) -> CFunctionBuilderWithFunction_3e84 {
        CFunctionBuilderWithFunction_3e84::new(
            rt::fn_address_with(fn_, rt::Signature::new(7, 0, false)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__i32_Local_Object(
        this: *mut Self,
        fn_: Option<unsafe fn(usize) -> i32>,
    ) -> CFunctionBuilderWithFunction_fea1 {
        CFunctionBuilderWithFunction_fea1::new(rt::fn_address(fn_) as *const rt::c_void)
    }
}

impl v8_CFunction_ArgUnwrap_fn_06979 {
    // static
    pub unsafe fn v8_Make_fn_Int64Representation_87d3f(
        func: Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_14cc::internal_Build_0_693_09dcd(
                &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                    unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> bool,
                    bool,
                    Object,
                    u32,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_14cc::internal_Build_1_693_9a119(
            &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> bool,
                bool,
                Object,
                u32,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_c98e6 {
    pub unsafe fn v8_Make_fn_Int64Representation_b22f3(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_7ac6::internal_Build_0_693_4fa3f(
                &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                    unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> bool,
                    bool,
                    Object,
                    Local<Value>,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_7ac6::internal_Build_1_693_0ac8b(
            &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> bool,
                bool,
                Object,
                Local<Value>,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_2625b {
    pub unsafe fn v8_Make_fn_Int64Representation_13f2d(
        func: Option<unsafe fn(usize, *mut rt::c_void, *mut rt::c_void, *mut FastApiCallbackOptions) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_293a::internal_Build_0_693_f3089(
                &mut CFunctionBuilder::internal_Fn__fn_737_4980f::<
                    unsafe fn(usize, *mut rt::c_void, *mut rt::c_void, *mut FastApiCallbackOptions) -> bool,
                    bool,
                    *mut rt::c_void,
                    *mut rt::c_void,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_293a::internal_Build_1_693_bf208(
            &mut CFunctionBuilder::internal_Fn__fn_737_4980f::<
                unsafe fn(usize, *mut rt::c_void, *mut rt::c_void, *mut FastApiCallbackOptions) -> bool,
                bool,
                *mut rt::c_void,
                *mut rt::c_void,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_7cef6 {
    pub unsafe fn v8_Make_fn_Int64Representation_4f4ae(
        func: Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_41ce::internal_Build_0_693_f4e8b(
                &mut CFunctionBuilder::Fn__f64_Local_Object_03a0(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_41ce::internal_Build_1_693_a1cbf(&mut CFunctionBuilder::Fn__f64_Local_Object_03a0(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_86f52 {
    pub unsafe fn v8_Make_fn_Int64Representation_26c20(
        func: Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_f287::internal_Build_0_693_92efb(
                &mut CFunctionBuilder::Fn__f64_Local_Object_cf6b(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_f287::internal_Build_1_693_e0657(&mut CFunctionBuilder::Fn__f64_Local_Object_cf6b(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_c6f97 {
    pub unsafe fn v8_Make_fn_Int64Representation_f88c0(
        func: Option<unsafe fn(usize, i32, u32, isize, usize, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_2f0d::Build_0(&mut CFunctionBuilder::Fn__f64_Local_Object_4836(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_2f0d::Build_1(&mut CFunctionBuilder::Fn__f64_Local_Object_4836(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_b8f41 {
    pub unsafe fn v8_Make_fn_Int64Representation_888a7(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_f555::internal_Build_0_693_22aa4(
                &mut CFunctionBuilder::internal_Fn__fn_737_da717::<Object>(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_f555::internal_Build_1_693_9be01(
            &mut CFunctionBuilder::internal_Fn__fn_737_da717::<Object>(&mut CFunctionBuilder::new(), func),
        )
    }

    pub unsafe fn v8_Make_fn_Int64Representation_a0dc7(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_cdb0::internal_Build_0_693_7918d(
                &mut CFunctionBuilder::internal_Fn__fn_737_da717::<Value>(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_cdb0::internal_Build_1_693_522cb(
            &mut CFunctionBuilder::internal_Fn__fn_737_da717::<Value>(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl CFunction_ArgUnwrap<Option<unsafe fn(usize) -> i32>> {
    pub unsafe fn v8_Make_fn_Int64Representation_0b865(
        func: Option<unsafe fn(usize) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_fea1::Build_0(&mut CFunctionBuilder::Fn__i32_Local_Object(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_fea1::Build_1(&mut CFunctionBuilder::Fn__i32_Local_Object(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_72fac {
    pub unsafe fn v8_Make_fn_Int64Representation_47c83(
        func: Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_a168::Build_0(&mut CFunctionBuilder::Fn__i32_Local_Object_5c1a(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_a168::Build_1(&mut CFunctionBuilder::Fn__i32_Local_Object_5c1a(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_87c1e {
    pub unsafe fn v8_Make_fn_Int64Representation_5cc00(
        func: Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_241f::internal_Build_0_693_69efe(
                &mut CFunctionBuilder::Fn__i32_Local_Object_e910(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_241f::internal_Build_1_693_3d486(&mut CFunctionBuilder::Fn__i32_Local_Object_e910(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_5d3d5 {
    pub unsafe fn v8_Make_fn_Int64Representation_7a3e7(
        func: Option<unsafe fn(usize, i32, i32, i32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_3e84::internal_Build_0_693_8cfdf(
                &mut CFunctionBuilder::Fn__i32_Local_Object_efc9(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_3e84::internal_Build_1_693_77067(&mut CFunctionBuilder::Fn__i32_Local_Object_efc9(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_b8d95 {
    pub unsafe fn v8_Make_fn_Int64Representation_8e7b1(
        func: Option<unsafe fn(usize, i32, u32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_f38c::internal_Build_0_693_7cd46(
                &mut CFunctionBuilder::internal_Fn__fn_737_4980f::<
                    unsafe fn(usize, i32, u32, *mut FastApiCallbackOptions) -> i32,
                    i32,
                    i32,
                    u32,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_f38c::internal_Build_1_693_c630a(
            &mut CFunctionBuilder::internal_Fn__fn_737_4980f::<
                unsafe fn(usize, i32, u32, *mut FastApiCallbackOptions) -> i32,
                i32,
                i32,
                u32,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_44f28 {
    pub unsafe fn v8_Make_fn_Int64Representation_c86d0(
        func: Option<unsafe fn(usize, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_2c1f::internal_Build_0_693_89862(
                &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                    unsafe fn(usize, *mut FastApiCallbackOptions) -> i32,
                    i32,
                    Object,
                    *mut FastApiCallbackOptions,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_2c1f::internal_Build_1_693_3d1e2(
            &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                unsafe fn(usize, *mut FastApiCallbackOptions) -> i32,
                i32,
                Object,
                *mut FastApiCallbackOptions,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_e5b5f {
    pub unsafe fn v8_Make_fn_Int64Representation_9f247(
        func: Option<unsafe fn(usize, *const FastOneByteString, usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_75c6::internal_Build_0_693_16b34(
                &mut CFunctionBuilder::internal_Fn__fn_737_4980f::<
                    unsafe fn(usize, *const FastOneByteString, usize, *mut FastApiCallbackOptions),
                    (),
                    *const FastOneByteString,
                    Local<Object>,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_75c6::internal_Build_1_693_1f829(
            &mut CFunctionBuilder::internal_Fn__fn_737_4980f::<
                unsafe fn(usize, *const FastOneByteString, usize, *mut FastApiCallbackOptions),
                (),
                *const FastOneByteString,
                Local<Object>,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_b75df {
    pub unsafe fn v8_Make_fn_Int64Representation_acc21(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_7d8b::internal_Build_0_693_2b244(
                &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                    unsafe fn(usize, usize, *mut FastApiCallbackOptions),
                    (),
                    Object,
                    Local<Object>,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_7d8b::internal_Build_1_693_87ff7(
            &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                unsafe fn(usize, usize, *mut FastApiCallbackOptions),
                (),
                Object,
                Local<Object>,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_acf3a {
    pub unsafe fn v8_Make_fn_Int64Representation_74513(
        func: Option<unsafe fn(usize, *mut FastApiCallbackOptions) -> *mut rt::c_void>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_d4c0::internal_Build_0_693_06aa3(
                &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                    unsafe fn(usize, *mut FastApiCallbackOptions) -> *mut rt::c_void,
                    *mut rt::c_void,
                    Object,
                    *mut FastApiCallbackOptions,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_d4c0::internal_Build_1_693_9b5f7(
            &mut CFunctionBuilder::internal_Fn__fn_737_e8453::<
                unsafe fn(usize, *mut FastApiCallbackOptions) -> *mut rt::c_void,
                *mut rt::c_void,
                Object,
                *mut FastApiCallbackOptions,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl v8_CFunction_ArgUnwrap_fn_e7f30 {
    pub unsafe fn v8_Make_fn_Int64Representation_cea1b(
        func: Option<unsafe fn(usize, *mut rt::c_void, *mut FastApiCallbackOptions) -> *mut rt::c_void>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_4d84::internal_Build_0_693_968e1(
                &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                    unsafe fn(usize, *mut rt::c_void, *mut FastApiCallbackOptions) -> *mut rt::c_void,
                    *mut rt::c_void,
                    Object,
                    *mut rt::c_void,
                >(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_4d84::internal_Build_1_693_7dea5(
            &mut CFunctionBuilder::internal_Fn__fn_737_f2adb::<
                unsafe fn(usize, *mut rt::c_void, *mut FastApiCallbackOptions) -> *mut rt::c_void,
                *mut rt::c_void,
                Object,
                *mut rt::c_void,
            >(&mut CFunctionBuilder::new(), func),
        )
    }
}
