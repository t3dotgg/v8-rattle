// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-fast-api-calls.h

use crate::include::v8_fast_api_calls::{
    CFunction, CFunctionBuilder, CFunctionBuilderWithFunction_3f67, CFunctionBuilderWithFunction_d2c8, CFunctionInfo,
    CFunctionInfo_Int64Representation, CTypeInfo, CTypeInfoBuilder_FastApiCallbackOptions_ref,
    CTypeInfoBuilder_FastOneByteString_ref, CTypeInfoBuilder_Local_Object, CTypeInfoBuilder_Local_Value,
    CTypeInfoBuilder_bool, CTypeInfoBuilder_f32, CTypeInfoBuilder_f64, CTypeInfoBuilder_i32, CTypeInfoBuilder_isize,
    CTypeInfoBuilder_u32, CTypeInfoBuilder_usize, CTypeInfoBuilder_void, CTypeInfoBuilder_void_ptr,
    FastApiCallbackOptions, FastOneByteString, c_function_info_int64_representation,
};

impl CFunction {
    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_855f3(
        func: Option<unsafe fn(usize, bool) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_df0c5::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_2997c(
        func: Option<unsafe fn(usize, bool, *mut FastApiCallbackOptions) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_c2036::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_aeb4c(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_9efb0::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_a57d7(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_7f827::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_a233e(
        func: Option<unsafe fn(usize, f64) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_ec9b0::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_d0a50(
        func: Option<unsafe fn(usize, f64, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_7ab4f::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_22ade(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> f32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_450b4::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_5aafc(
        func: Option<unsafe fn(usize, f32) -> f32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_21239::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_2ee16(
        func: Option<unsafe fn(usize, f32, *mut FastApiCallbackOptions) -> f32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_36c25::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_d5619(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_2729b::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_1cf9d(
        func: Option<unsafe fn(usize, i32) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_b744b::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_8c0cf(
        func: Option<unsafe fn(usize, i32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_0be96::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_e3dcc(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> isize>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_1c4e2::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_ec7b7(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> u32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_9ca20::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_06535(
        func: Option<unsafe fn(usize, u32) -> u32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_eb5e9::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_f6144(
        func: Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> u32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_4a9d4::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_50763(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> usize>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_347f6::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_03dd3(
        func: Option<unsafe fn(usize, bool)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_c174e::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_a286f(
        func: Option<unsafe fn(usize, bool, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_1a5cb::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_025e1(
        func: Option<unsafe fn(usize, *const FastOneByteString)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_4a75f::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_365e1(
        func: Option<unsafe fn(usize, f64)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_2f3ab::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_e31c6(
        func: Option<unsafe fn(usize, f64, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_40c52::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_3b974(
        func: Option<unsafe fn(usize, f32)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_9cdeb::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_0853c(
        func: Option<unsafe fn(usize, f32, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_47d47::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_1686c(
        func: Option<unsafe fn(usize, i32)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_93aa3::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_73911(
        func: Option<unsafe fn(usize, isize)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_39e71::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_9cd59(
        func: Option<unsafe fn(usize, isize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_4eb09::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_2ba9a(
        func: Option<unsafe fn(usize, u32)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_fd0d4::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_e18a9(
        func: Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_db573::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_5ed3d(
        func: Option<unsafe fn(usize, usize)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_32ae0::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_35ce2(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_b75df::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_c6234(
        func: Option<unsafe fn(usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_816e4::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_e9cdf(
        func: Option<unsafe fn(usize, usize)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_0f050::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_49aa9(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_2348f::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_ebd08(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> *mut rt::c_void>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_25807::Make(func, int64_rep);
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_df0c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_c2036 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_9efb0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_7f827 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_ec9b0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_7ab4f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_450b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_21239 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_36c25 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_2729b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_b744b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_0be96 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_1c4e2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_9ca20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_eb5e9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_4a9d4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_347f6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_c174e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_1a5cb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_4a75f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_2f3ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_40c52 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_9cdeb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_47d47 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_93aa3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_39e71 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_4eb09 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_fd0d4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_db573 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_32ae0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_b75df {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_816e4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_0f050 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_2348f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_25807 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_6557 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_5adb {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_2a7c {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_598f {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_9dc2 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_90e8 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_9b88 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_9023 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_e692 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_34d4 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_fd53 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_7cc7 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_e098 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_dad1 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_fe64 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_aeb7 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_aa68 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_7de5 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_285f {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_5eb1 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_8cf7 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_7a0d {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_6799 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_088a {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_aa4e {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_2d53 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_3d97 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_827d {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_029f {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_a977 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_b9a0 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_b0dc {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_bed5 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_4128 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_52d2 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_d77c {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_c711 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_ca96 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_070a {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_187a {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_7d8c {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_7ef5 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_34cd {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_4165 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_051f {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_e5ca {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_aa32 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_892d {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_ba26 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_06ee {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_25fe {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_73a4 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_c171 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_7a18 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_d572 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_5e88 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_029e {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_85db {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_0200 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_fd5d {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_d522 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_6d84 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_e5d4 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_404b {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_a627 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_4702 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_744d {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_d730 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_7174 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_3f4a {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

impl CFunctionInfoImpl_1_6557 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_bool::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_bool::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_5adb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_bool::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_bool::Build()];
    }
}

impl CFunctionInfoImpl_1_2a7c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_bool::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ =
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastOneByteString_ref::Build()];
    }
}

impl CFunctionInfoImpl_1_598f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f64::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ =
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastOneByteString_ref::Build()];
    }
}

impl CFunctionInfoImpl_1_9dc2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f64::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_f64::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_90e8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f64::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_f64::Build()];
    }
}

impl CFunctionInfoImpl_1_9b88 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f32::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ =
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastOneByteString_ref::Build()];
    }
}

impl CFunctionInfoImpl_1_9023 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f32::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_f32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_e692 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f32::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_f32::Build()];
    }
}

impl CFunctionInfoImpl_1_34d4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_i32::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ =
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastOneByteString_ref::Build()];
    }
}

impl CFunctionInfoImpl_1_fd53 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_i32::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_7cc7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_i32::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_i32::Build()];
    }
}

impl CFunctionInfoImpl_1_e098 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_isize::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ =
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastOneByteString_ref::Build()];
    }
}

impl CFunctionInfoImpl_1_dad1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_u32::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ =
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastOneByteString_ref::Build()];
    }
}

impl CFunctionInfoImpl_1_fe64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_u32::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_aeb7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_u32::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_u32::Build()];
    }
}

impl CFunctionInfoImpl_1_aa68 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_usize::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ =
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastOneByteString_ref::Build()];
    }
}

impl CFunctionInfoImpl_1_7de5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void_ptr::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ =
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastOneByteString_ref::Build()];
    }
}

impl CFunctionInfoImpl_1_285f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_bool::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_5eb1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_bool::Build()];
    }
}

impl CFunctionInfoImpl_1_8cf7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ =
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastOneByteString_ref::Build()];
    }
}

impl CFunctionInfoImpl_1_7a0d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_f64::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_6799 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_f64::Build()];
    }
}

impl CFunctionInfoImpl_1_088a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_f32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_aa4e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_f32::Build()];
    }
}

impl CFunctionInfoImpl_1_2d53 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_i32::Build()];
    }
}

impl CFunctionInfoImpl_1_3d97 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_isize::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_827d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_isize::Build()];
    }
}

impl CFunctionInfoImpl_1_029f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_a977 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_u32::Build()];
    }
}

impl CFunctionInfoImpl_1_b9a0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_usize::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_b0dc {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_usize::Build()];
    }
}

impl CFunctionInfoImpl_1_bed5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ =
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastApiCallbackOptions_ref::Build()];
    }
}

impl CFunctionInfoImpl_1_4128 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_Local_Value::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_52d2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_Local_Value::Build()];
    }
}

impl CFunctionInfoImpl_0_d77c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_bool::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_bool::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_c711 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_bool::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_bool::Build()];
    }
}

impl CFunctionInfoImpl_0_ca96 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_bool::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ =
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastOneByteString_ref::Build()];
    }
}

impl CFunctionInfoImpl_0_070a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f64::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ =
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastOneByteString_ref::Build()];
    }
}

impl CFunctionInfoImpl_0_187a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f64::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_f64::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_7d8c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f64::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_f64::Build()];
    }
}

impl CFunctionInfoImpl_0_7ef5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f32::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ =
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastOneByteString_ref::Build()];
    }
}

impl CFunctionInfoImpl_0_34cd {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f32::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_f32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_4165 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f32::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_f32::Build()];
    }
}

impl CFunctionInfoImpl_0_051f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_i32::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ =
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastOneByteString_ref::Build()];
    }
}

impl CFunctionInfoImpl_0_e5ca {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_i32::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_aa32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_i32::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_i32::Build()];
    }
}

impl CFunctionInfoImpl_0_892d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_isize::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ =
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastOneByteString_ref::Build()];
    }
}

impl CFunctionInfoImpl_0_ba26 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_u32::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ =
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastOneByteString_ref::Build()];
    }
}

impl CFunctionInfoImpl_0_06ee {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_u32::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_25fe {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_u32::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_u32::Build()];
    }
}

impl CFunctionInfoImpl_0_73a4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_usize::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ =
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastOneByteString_ref::Build()];
    }
}

impl CFunctionInfoImpl_0_c171 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void_ptr::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ =
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastOneByteString_ref::Build()];
    }
}

impl CFunctionInfoImpl_0_7a18 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_bool::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_d572 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_bool::Build()];
    }
}

impl CFunctionInfoImpl_0_5e88 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ =
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastOneByteString_ref::Build()];
    }
}

impl CFunctionInfoImpl_0_029e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_f64::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_85db {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_f64::Build()];
    }
}

impl CFunctionInfoImpl_0_0200 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_f32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_fd5d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_f32::Build()];
    }
}

impl CFunctionInfoImpl_0_d522 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_i32::Build()];
    }
}

impl CFunctionInfoImpl_0_6d84 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_isize::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_e5d4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_isize::Build()];
    }
}

impl CFunctionInfoImpl_0_404b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_a627 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_u32::Build()];
    }
}

impl CFunctionInfoImpl_0_4702 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_usize::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_744d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_usize::Build()];
    }
}

impl CFunctionInfoImpl_0_d730 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ =
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastApiCallbackOptions_ref::Build()];
    }
}

impl CFunctionInfoImpl_0_7174 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_Local_Value::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_3f4a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            2,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_Local_Value::Build()];
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_39d8 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_ccfb {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_e1b9 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_a13a {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_acc2 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_836c {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_78be {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_4a4c {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_52fa {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_66de {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_b08e {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_39f7 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_5a8a {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_609b {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_cc32 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_76a3 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_25ee {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_66ea {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_4403 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_aeb8 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_e7d2 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_0aad {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_87c0 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_37f1 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_a741 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_e6dc {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_acdc {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_752b {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_3fc4 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_3983 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_f892 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_5d84 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_4afe {
    pub fn_: *const rt::c_void,
}

impl CFunctionBuilderWithFunction_39d8 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_ccfb {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_e1b9 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_a13a {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_acc2 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_836c {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_78be {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_4a4c {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_52fa {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_66de {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_b08e {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_39f7 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_5a8a {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_609b {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_cc32 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_76a3 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_25ee {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_66ea {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_4403 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_aeb8 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_e7d2 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_0aad {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_87c0 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_37f1 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_a741 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_e6dc {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_acdc {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_752b {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_3fc4 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_3983 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_f892 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_5d84 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_4afe {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_39d8 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_39d8_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_6557::ctor(CFunctionBuilderWithFunction_39d8_Build_1_instance.p());
            CFunctionBuilderWithFunction_39d8_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_39d8_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_39d8_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_d77c::ctor(CFunctionBuilderWithFunction_39d8_Build_0_instance.p());
            CFunctionBuilderWithFunction_39d8_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_39d8_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_ccfb {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_ccfb_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_5adb::ctor(CFunctionBuilderWithFunction_ccfb_Build_1_instance.p());
            CFunctionBuilderWithFunction_ccfb_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_ccfb_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_ccfb_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_c711::ctor(CFunctionBuilderWithFunction_ccfb_Build_0_instance.p());
            CFunctionBuilderWithFunction_ccfb_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_ccfb_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_e1b9 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_e1b9_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_2a7c::ctor(CFunctionBuilderWithFunction_e1b9_Build_1_instance.p());
            CFunctionBuilderWithFunction_e1b9_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_e1b9_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_e1b9_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_ca96::ctor(CFunctionBuilderWithFunction_e1b9_Build_0_instance.p());
            CFunctionBuilderWithFunction_e1b9_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_e1b9_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_a13a {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_a13a_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_598f::ctor(CFunctionBuilderWithFunction_a13a_Build_1_instance.p());
            CFunctionBuilderWithFunction_a13a_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_a13a_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_a13a_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_070a::ctor(CFunctionBuilderWithFunction_a13a_Build_0_instance.p());
            CFunctionBuilderWithFunction_a13a_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_a13a_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_acc2 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_acc2_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_9dc2::ctor(CFunctionBuilderWithFunction_acc2_Build_1_instance.p());
            CFunctionBuilderWithFunction_acc2_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_acc2_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_acc2_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_187a::ctor(CFunctionBuilderWithFunction_acc2_Build_0_instance.p());
            CFunctionBuilderWithFunction_acc2_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_acc2_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_836c {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_836c_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_90e8::ctor(CFunctionBuilderWithFunction_836c_Build_1_instance.p());
            CFunctionBuilderWithFunction_836c_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_836c_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_836c_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_7d8c::ctor(CFunctionBuilderWithFunction_836c_Build_0_instance.p());
            CFunctionBuilderWithFunction_836c_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_836c_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_78be {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_78be_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_9b88::ctor(CFunctionBuilderWithFunction_78be_Build_1_instance.p());
            CFunctionBuilderWithFunction_78be_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_78be_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_78be_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_7ef5::ctor(CFunctionBuilderWithFunction_78be_Build_0_instance.p());
            CFunctionBuilderWithFunction_78be_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_78be_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_4a4c {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_4a4c_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_9023::ctor(CFunctionBuilderWithFunction_4a4c_Build_1_instance.p());
            CFunctionBuilderWithFunction_4a4c_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_4a4c_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_4a4c_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_34cd::ctor(CFunctionBuilderWithFunction_4a4c_Build_0_instance.p());
            CFunctionBuilderWithFunction_4a4c_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_4a4c_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_52fa {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_52fa_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_e692::ctor(CFunctionBuilderWithFunction_52fa_Build_1_instance.p());
            CFunctionBuilderWithFunction_52fa_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_52fa_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_52fa_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_4165::ctor(CFunctionBuilderWithFunction_52fa_Build_0_instance.p());
            CFunctionBuilderWithFunction_52fa_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_52fa_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_66de {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_66de_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_34d4::ctor(CFunctionBuilderWithFunction_66de_Build_1_instance.p());
            CFunctionBuilderWithFunction_66de_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_66de_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_66de_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_051f::ctor(CFunctionBuilderWithFunction_66de_Build_0_instance.p());
            CFunctionBuilderWithFunction_66de_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_66de_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_b08e {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_b08e_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_fd53::ctor(CFunctionBuilderWithFunction_b08e_Build_1_instance.p());
            CFunctionBuilderWithFunction_b08e_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_b08e_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_b08e_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_e5ca::ctor(CFunctionBuilderWithFunction_b08e_Build_0_instance.p());
            CFunctionBuilderWithFunction_b08e_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_b08e_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_39f7 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_39f7_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_7cc7::ctor(CFunctionBuilderWithFunction_39f7_Build_1_instance.p());
            CFunctionBuilderWithFunction_39f7_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_39f7_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_39f7_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_aa32::ctor(CFunctionBuilderWithFunction_39f7_Build_0_instance.p());
            CFunctionBuilderWithFunction_39f7_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_39f7_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_5a8a {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_5a8a_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_e098::ctor(CFunctionBuilderWithFunction_5a8a_Build_1_instance.p());
            CFunctionBuilderWithFunction_5a8a_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_5a8a_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_5a8a_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_892d::ctor(CFunctionBuilderWithFunction_5a8a_Build_0_instance.p());
            CFunctionBuilderWithFunction_5a8a_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_5a8a_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_609b {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_609b_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_dad1::ctor(CFunctionBuilderWithFunction_609b_Build_1_instance.p());
            CFunctionBuilderWithFunction_609b_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_609b_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_609b_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_ba26::ctor(CFunctionBuilderWithFunction_609b_Build_0_instance.p());
            CFunctionBuilderWithFunction_609b_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_609b_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_cc32 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_cc32_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_fe64::ctor(CFunctionBuilderWithFunction_cc32_Build_1_instance.p());
            CFunctionBuilderWithFunction_cc32_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_cc32_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_cc32_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_06ee::ctor(CFunctionBuilderWithFunction_cc32_Build_0_instance.p());
            CFunctionBuilderWithFunction_cc32_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_cc32_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_76a3 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_76a3_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_aeb7::ctor(CFunctionBuilderWithFunction_76a3_Build_1_instance.p());
            CFunctionBuilderWithFunction_76a3_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_76a3_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_76a3_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_25fe::ctor(CFunctionBuilderWithFunction_76a3_Build_0_instance.p());
            CFunctionBuilderWithFunction_76a3_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_76a3_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_25ee {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_25ee_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_aa68::ctor(CFunctionBuilderWithFunction_25ee_Build_1_instance.p());
            CFunctionBuilderWithFunction_25ee_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_25ee_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_25ee_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_73a4::ctor(CFunctionBuilderWithFunction_25ee_Build_0_instance.p());
            CFunctionBuilderWithFunction_25ee_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_25ee_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_66ea {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_66ea_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_7de5::ctor(CFunctionBuilderWithFunction_66ea_Build_1_instance.p());
            CFunctionBuilderWithFunction_66ea_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_66ea_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_66ea_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_c171::ctor(CFunctionBuilderWithFunction_66ea_Build_0_instance.p());
            CFunctionBuilderWithFunction_66ea_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_66ea_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_4403 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_4403_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_285f::ctor(CFunctionBuilderWithFunction_4403_Build_1_instance.p());
            CFunctionBuilderWithFunction_4403_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_4403_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_4403_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_7a18::ctor(CFunctionBuilderWithFunction_4403_Build_0_instance.p());
            CFunctionBuilderWithFunction_4403_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_4403_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_aeb8 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_aeb8_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_5eb1::ctor(CFunctionBuilderWithFunction_aeb8_Build_1_instance.p());
            CFunctionBuilderWithFunction_aeb8_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_aeb8_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_aeb8_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_d572::ctor(CFunctionBuilderWithFunction_aeb8_Build_0_instance.p());
            CFunctionBuilderWithFunction_aeb8_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_aeb8_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_e7d2 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_e7d2_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_8cf7::ctor(CFunctionBuilderWithFunction_e7d2_Build_1_instance.p());
            CFunctionBuilderWithFunction_e7d2_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_e7d2_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_e7d2_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_5e88::ctor(CFunctionBuilderWithFunction_e7d2_Build_0_instance.p());
            CFunctionBuilderWithFunction_e7d2_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_e7d2_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_d2c8 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_d2c8_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_7a0d::ctor(CFunctionBuilderWithFunction_d2c8_Build_1_instance.p());
            CFunctionBuilderWithFunction_d2c8_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_d2c8_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_d2c8_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_029e::ctor(CFunctionBuilderWithFunction_d2c8_Build_0_instance.p());
            CFunctionBuilderWithFunction_d2c8_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_d2c8_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_0aad {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_0aad_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_6799::ctor(CFunctionBuilderWithFunction_0aad_Build_1_instance.p());
            CFunctionBuilderWithFunction_0aad_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_0aad_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_0aad_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_85db::ctor(CFunctionBuilderWithFunction_0aad_Build_0_instance.p());
            CFunctionBuilderWithFunction_0aad_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_0aad_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_3f67 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_3f67_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_088a::ctor(CFunctionBuilderWithFunction_3f67_Build_1_instance.p());
            CFunctionBuilderWithFunction_3f67_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_3f67_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_3f67_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_0200::ctor(CFunctionBuilderWithFunction_3f67_Build_0_instance.p());
            CFunctionBuilderWithFunction_3f67_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_3f67_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_87c0 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_87c0_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_aa4e::ctor(CFunctionBuilderWithFunction_87c0_Build_1_instance.p());
            CFunctionBuilderWithFunction_87c0_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_87c0_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_87c0_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_fd5d::ctor(CFunctionBuilderWithFunction_87c0_Build_0_instance.p());
            CFunctionBuilderWithFunction_87c0_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_87c0_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_37f1 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_37f1_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_2d53::ctor(CFunctionBuilderWithFunction_37f1_Build_1_instance.p());
            CFunctionBuilderWithFunction_37f1_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_37f1_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_37f1_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_d522::ctor(CFunctionBuilderWithFunction_37f1_Build_0_instance.p());
            CFunctionBuilderWithFunction_37f1_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_37f1_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_a741 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_a741_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_3d97::ctor(CFunctionBuilderWithFunction_a741_Build_1_instance.p());
            CFunctionBuilderWithFunction_a741_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_a741_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_a741_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_6d84::ctor(CFunctionBuilderWithFunction_a741_Build_0_instance.p());
            CFunctionBuilderWithFunction_a741_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_a741_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_e6dc {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_e6dc_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_827d::ctor(CFunctionBuilderWithFunction_e6dc_Build_1_instance.p());
            CFunctionBuilderWithFunction_e6dc_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_e6dc_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_e6dc_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_e5d4::ctor(CFunctionBuilderWithFunction_e6dc_Build_0_instance.p());
            CFunctionBuilderWithFunction_e6dc_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_e6dc_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_acdc {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_acdc_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_029f::ctor(CFunctionBuilderWithFunction_acdc_Build_1_instance.p());
            CFunctionBuilderWithFunction_acdc_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_acdc_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_acdc_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_404b::ctor(CFunctionBuilderWithFunction_acdc_Build_0_instance.p());
            CFunctionBuilderWithFunction_acdc_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_acdc_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_752b {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_752b_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_a977::ctor(CFunctionBuilderWithFunction_752b_Build_1_instance.p());
            CFunctionBuilderWithFunction_752b_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_752b_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_752b_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_a627::ctor(CFunctionBuilderWithFunction_752b_Build_0_instance.p());
            CFunctionBuilderWithFunction_752b_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_752b_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_3fc4 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_3fc4_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_b9a0::ctor(CFunctionBuilderWithFunction_3fc4_Build_1_instance.p());
            CFunctionBuilderWithFunction_3fc4_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_3fc4_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_3fc4_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_4702::ctor(CFunctionBuilderWithFunction_3fc4_Build_0_instance.p());
            CFunctionBuilderWithFunction_3fc4_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_3fc4_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_3983 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_3983_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_b0dc::ctor(CFunctionBuilderWithFunction_3983_Build_1_instance.p());
            CFunctionBuilderWithFunction_3983_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_3983_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_3983_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_744d::ctor(CFunctionBuilderWithFunction_3983_Build_0_instance.p());
            CFunctionBuilderWithFunction_3983_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_3983_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_f892 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_f892_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_bed5::ctor(CFunctionBuilderWithFunction_f892_Build_1_instance.p());
            CFunctionBuilderWithFunction_f892_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_f892_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_f892_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_d730::ctor(CFunctionBuilderWithFunction_f892_Build_0_instance.p());
            CFunctionBuilderWithFunction_f892_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_f892_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_5d84 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_5d84_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_4128::ctor(CFunctionBuilderWithFunction_5d84_Build_1_instance.p());
            CFunctionBuilderWithFunction_5d84_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_5d84_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_5d84_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_7174::ctor(CFunctionBuilderWithFunction_5d84_Build_0_instance.p());
            CFunctionBuilderWithFunction_5d84_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_5d84_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_4afe {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_4afe_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_52d2::ctor(CFunctionBuilderWithFunction_4afe_Build_1_instance.p());
            CFunctionBuilderWithFunction_4afe_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_4afe_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_4afe_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_3f4a::ctor(CFunctionBuilderWithFunction_4afe_Build_0_instance.p());
            CFunctionBuilderWithFunction_4afe_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_4afe_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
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

impl CFunctionBuilder {
    #[inline]
    pub unsafe fn Fn__bool_8be9(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, bool, *mut FastApiCallbackOptions) -> bool>,
    ) -> CFunctionBuilderWithFunction_39d8 {
        CFunctionBuilderWithFunction_39d8::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__bool_Local_Object_bool(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, bool) -> bool>,
    ) -> CFunctionBuilderWithFunction_ccfb {
        CFunctionBuilderWithFunction_ccfb::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__bool_7ade(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, *const FastOneByteString) -> bool>,
    ) -> CFunctionBuilderWithFunction_e1b9 {
        CFunctionBuilderWithFunction_e1b9::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__f64_Local_Object_826a(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, *const FastOneByteString) -> f64>,
    ) -> CFunctionBuilderWithFunction_a13a {
        CFunctionBuilderWithFunction_a13a::new(
            rt::fn_address_with(fn_, rt::Signature::new(2, 0, true)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__f64_Local_Object_aa4d(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, f64, *mut FastApiCallbackOptions) -> f64>,
    ) -> CFunctionBuilderWithFunction_acc2 {
        CFunctionBuilderWithFunction_acc2::new(
            rt::fn_address_with(fn_, rt::Signature::new(3, 0b10, true)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__f64_Local_Object_f64(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, f64) -> f64>,
    ) -> CFunctionBuilderWithFunction_836c {
        CFunctionBuilderWithFunction_836c::new(
            rt::fn_address_with(fn_, rt::Signature::new(2, 0b10, true)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__f32_Local_Object_3568(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, *const FastOneByteString) -> f32>,
    ) -> CFunctionBuilderWithFunction_78be {
        CFunctionBuilderWithFunction_78be::new(
            rt::fn_address_with(fn_, rt::Signature::new(2, 0, true)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__f32_Local_Object_ae8e(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, f32, *mut FastApiCallbackOptions) -> f32>,
    ) -> CFunctionBuilderWithFunction_4a4c {
        CFunctionBuilderWithFunction_4a4c::new(
            rt::fn_address_with(fn_, rt::Signature::new(3, 0b10, true)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__f32_Local_Object_f32(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, f32) -> f32>,
    ) -> CFunctionBuilderWithFunction_52fa {
        CFunctionBuilderWithFunction_52fa::new(
            rt::fn_address_with(fn_, rt::Signature::new(2, 0b10, true)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__i32_Local_Object_2a10(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, *const FastOneByteString) -> i32>,
    ) -> CFunctionBuilderWithFunction_66de {
        CFunctionBuilderWithFunction_66de::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__i32_Local_Object_3705(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, *mut FastApiCallbackOptions) -> i32>,
    ) -> CFunctionBuilderWithFunction_b08e {
        CFunctionBuilderWithFunction_b08e::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__i32_Local_Object_i32(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32) -> i32>,
    ) -> CFunctionBuilderWithFunction_39f7 {
        CFunctionBuilderWithFunction_39f7::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__isize_ac1c(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, *const FastOneByteString) -> isize>,
    ) -> CFunctionBuilderWithFunction_5a8a {
        CFunctionBuilderWithFunction_5a8a::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__u32_Local_Object_a8b7(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, *const FastOneByteString) -> u32>,
    ) -> CFunctionBuilderWithFunction_609b {
        CFunctionBuilderWithFunction_609b::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__u32_Local_Object_bf9c(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> u32>,
    ) -> CFunctionBuilderWithFunction_cc32 {
        CFunctionBuilderWithFunction_cc32::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__u32_Local_Object_u32(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, u32) -> u32>,
    ) -> CFunctionBuilderWithFunction_76a3 {
        CFunctionBuilderWithFunction_76a3::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__usize_9f40(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, *const FastOneByteString) -> usize>,
    ) -> CFunctionBuilderWithFunction_25ee {
        CFunctionBuilderWithFunction_25ee::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__void_ptr_ba57(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, *const FastOneByteString) -> *mut rt::c_void>,
    ) -> CFunctionBuilderWithFunction_66ea {
        CFunctionBuilderWithFunction_66ea::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__void_9e84(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, bool, *mut FastApiCallbackOptions)>,
    ) -> CFunctionBuilderWithFunction_4403 {
        CFunctionBuilderWithFunction_4403::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__void_Local_Object_bool(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, bool)>,
    ) -> CFunctionBuilderWithFunction_aeb8 {
        CFunctionBuilderWithFunction_aeb8::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__void_28d0(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, *const FastOneByteString)>,
    ) -> CFunctionBuilderWithFunction_e7d2 {
        CFunctionBuilderWithFunction_e7d2::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__void_Local_Object_f64(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, f64)>,
    ) -> CFunctionBuilderWithFunction_0aad {
        CFunctionBuilderWithFunction_0aad::new(
            rt::fn_address_with(fn_, rt::Signature::new(2, 0b10, false)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__void_Local_Object_f32(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, f32)>,
    ) -> CFunctionBuilderWithFunction_87c0 {
        CFunctionBuilderWithFunction_87c0::new(
            rt::fn_address_with(fn_, rt::Signature::new(2, 0b10, false)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__void_Local_Object_i32(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32)>,
    ) -> CFunctionBuilderWithFunction_37f1 {
        CFunctionBuilderWithFunction_37f1::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__void_ad58(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, isize, *mut FastApiCallbackOptions)>,
    ) -> CFunctionBuilderWithFunction_a741 {
        CFunctionBuilderWithFunction_a741::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__void_Local_Object_isize(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, isize)>,
    ) -> CFunctionBuilderWithFunction_e6dc {
        CFunctionBuilderWithFunction_e6dc::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__void_a50b(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions)>,
    ) -> CFunctionBuilderWithFunction_acdc {
        CFunctionBuilderWithFunction_acdc::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__void_Local_Object_u32(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, u32)>,
    ) -> CFunctionBuilderWithFunction_752b {
        CFunctionBuilderWithFunction_752b::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__void_2444(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions)>,
    ) -> CFunctionBuilderWithFunction_3fc4 {
        CFunctionBuilderWithFunction_3fc4::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__void_Local_Object_usize(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, usize)>,
    ) -> CFunctionBuilderWithFunction_3983 {
        CFunctionBuilderWithFunction_3983::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__void_2720(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, *mut FastApiCallbackOptions)>,
    ) -> CFunctionBuilderWithFunction_f892 {
        CFunctionBuilderWithFunction_f892::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__void_b373(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions)>,
    ) -> CFunctionBuilderWithFunction_5d84 {
        CFunctionBuilderWithFunction_5d84::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__void_Local_Object_Local_Value(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, usize)>,
    ) -> CFunctionBuilderWithFunction_4afe {
        CFunctionBuilderWithFunction_4afe::new(rt::fn_address(fn_) as *const rt::c_void)
    }
}

impl v8_CFunction_ArgUnwrap_fn_df0c5 {
    // static
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, bool) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_ccfb::Build_0(&mut CFunctionBuilder::Fn__bool_Local_Object_bool(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_ccfb::Build_1(&mut CFunctionBuilder::Fn__bool_Local_Object_bool(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_c2036 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, bool, *mut FastApiCallbackOptions) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_39d8::Build_0(&mut CFunctionBuilder::Fn__bool_8be9(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_39d8::Build_1(&mut CFunctionBuilder::Fn__bool_8be9(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_9efb0 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_e1b9::Build_0(&mut CFunctionBuilder::Fn__bool_7ade(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_e1b9::Build_1(&mut CFunctionBuilder::Fn__bool_7ade(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_7f827 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_a13a::Build_0(&mut CFunctionBuilder::Fn__f64_Local_Object_826a(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_a13a::Build_1(&mut CFunctionBuilder::Fn__f64_Local_Object_826a(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_ec9b0 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, f64) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_836c::Build_0(&mut CFunctionBuilder::Fn__f64_Local_Object_f64(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_836c::Build_1(&mut CFunctionBuilder::Fn__f64_Local_Object_f64(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_7ab4f {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, f64, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_acc2::Build_0(&mut CFunctionBuilder::Fn__f64_Local_Object_aa4d(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_acc2::Build_1(&mut CFunctionBuilder::Fn__f64_Local_Object_aa4d(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_450b4 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> f32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_78be::Build_0(&mut CFunctionBuilder::Fn__f32_Local_Object_3568(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_78be::Build_1(&mut CFunctionBuilder::Fn__f32_Local_Object_3568(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_21239 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, f32) -> f32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_52fa::Build_0(&mut CFunctionBuilder::Fn__f32_Local_Object_f32(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_52fa::Build_1(&mut CFunctionBuilder::Fn__f32_Local_Object_f32(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_36c25 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, f32, *mut FastApiCallbackOptions) -> f32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_4a4c::Build_0(&mut CFunctionBuilder::Fn__f32_Local_Object_ae8e(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_4a4c::Build_1(&mut CFunctionBuilder::Fn__f32_Local_Object_ae8e(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_2729b {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_66de::Build_0(&mut CFunctionBuilder::Fn__i32_Local_Object_2a10(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_66de::Build_1(&mut CFunctionBuilder::Fn__i32_Local_Object_2a10(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_b744b {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, i32) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_39f7::Build_0(&mut CFunctionBuilder::Fn__i32_Local_Object_i32(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_39f7::Build_1(&mut CFunctionBuilder::Fn__i32_Local_Object_i32(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_0be96 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, i32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_b08e::Build_0(&mut CFunctionBuilder::Fn__i32_Local_Object_3705(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_b08e::Build_1(&mut CFunctionBuilder::Fn__i32_Local_Object_3705(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_1c4e2 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> isize>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_5a8a::Build_0(&mut CFunctionBuilder::Fn__isize_ac1c(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_5a8a::Build_1(&mut CFunctionBuilder::Fn__isize_ac1c(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_9ca20 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> u32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_609b::Build_0(&mut CFunctionBuilder::Fn__u32_Local_Object_a8b7(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_609b::Build_1(&mut CFunctionBuilder::Fn__u32_Local_Object_a8b7(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_eb5e9 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, u32) -> u32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_76a3::Build_0(&mut CFunctionBuilder::Fn__u32_Local_Object_u32(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_76a3::Build_1(&mut CFunctionBuilder::Fn__u32_Local_Object_u32(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_4a9d4 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> u32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_cc32::Build_0(&mut CFunctionBuilder::Fn__u32_Local_Object_bf9c(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_cc32::Build_1(&mut CFunctionBuilder::Fn__u32_Local_Object_bf9c(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_347f6 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> usize>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_25ee::Build_0(&mut CFunctionBuilder::Fn__usize_9f40(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_25ee::Build_1(&mut CFunctionBuilder::Fn__usize_9f40(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_c174e {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, bool)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_aeb8::Build_0(&mut CFunctionBuilder::Fn__void_Local_Object_bool(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_aeb8::Build_1(&mut CFunctionBuilder::Fn__void_Local_Object_bool(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_1a5cb {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, bool, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_4403::Build_0(&mut CFunctionBuilder::Fn__void_9e84(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_4403::Build_1(&mut CFunctionBuilder::Fn__void_9e84(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_4a75f {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, *const FastOneByteString)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_e7d2::Build_0(&mut CFunctionBuilder::Fn__void_28d0(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_e7d2::Build_1(&mut CFunctionBuilder::Fn__void_28d0(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_2f3ab {
    pub unsafe fn Make(func: Option<unsafe fn(usize, f64)>, int64_rep: CFunctionInfo_Int64Representation) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_0aad::Build_0(&mut CFunctionBuilder::Fn__void_Local_Object_f64(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_0aad::Build_1(&mut CFunctionBuilder::Fn__void_Local_Object_f64(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_40c52 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, f64, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_d2c8::Build_0(&mut CFunctionBuilder::Fn__void_6149(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_d2c8::Build_1(&mut CFunctionBuilder::Fn__void_6149(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_9cdeb {
    pub unsafe fn Make(func: Option<unsafe fn(usize, f32)>, int64_rep: CFunctionInfo_Int64Representation) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_87c0::Build_0(&mut CFunctionBuilder::Fn__void_Local_Object_f32(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_87c0::Build_1(&mut CFunctionBuilder::Fn__void_Local_Object_f32(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_47d47 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, f32, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_3f67::Build_0(&mut CFunctionBuilder::Fn__void_6114(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_3f67::Build_1(&mut CFunctionBuilder::Fn__void_6114(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_93aa3 {
    pub unsafe fn Make(func: Option<unsafe fn(usize, i32)>, int64_rep: CFunctionInfo_Int64Representation) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_37f1::Build_0(&mut CFunctionBuilder::Fn__void_Local_Object_i32(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_37f1::Build_1(&mut CFunctionBuilder::Fn__void_Local_Object_i32(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_39e71 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, isize)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_e6dc::Build_0(&mut CFunctionBuilder::Fn__void_Local_Object_isize(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_e6dc::Build_1(&mut CFunctionBuilder::Fn__void_Local_Object_isize(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_4eb09 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, isize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_a741::Build_0(&mut CFunctionBuilder::Fn__void_ad58(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_a741::Build_1(&mut CFunctionBuilder::Fn__void_ad58(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_fd0d4 {
    pub unsafe fn Make(func: Option<unsafe fn(usize, u32)>, int64_rep: CFunctionInfo_Int64Representation) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_752b::Build_0(&mut CFunctionBuilder::Fn__void_Local_Object_u32(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_752b::Build_1(&mut CFunctionBuilder::Fn__void_Local_Object_u32(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_db573 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_acdc::Build_0(&mut CFunctionBuilder::Fn__void_a50b(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_acdc::Build_1(&mut CFunctionBuilder::Fn__void_a50b(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_32ae0 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, usize)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_3983::Build_0(&mut CFunctionBuilder::Fn__void_Local_Object_usize(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_3983::Build_1(&mut CFunctionBuilder::Fn__void_Local_Object_usize(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_b75df {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_3fc4::Build_0(&mut CFunctionBuilder::Fn__void_2444(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_3fc4::Build_1(&mut CFunctionBuilder::Fn__void_2444(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_816e4 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_f892::Build_0(&mut CFunctionBuilder::Fn__void_2720(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_f892::Build_1(&mut CFunctionBuilder::Fn__void_2720(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_0f050 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, usize)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_4afe::Build_0(
                &mut CFunctionBuilder::Fn__void_Local_Object_Local_Value(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunction_4afe::Build_1(&mut CFunctionBuilder::Fn__void_Local_Object_Local_Value(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_2348f {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_5d84::Build_0(&mut CFunctionBuilder::Fn__void_b373(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_5d84::Build_1(&mut CFunctionBuilder::Fn__void_b373(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_25807 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, *const FastOneByteString) -> *mut rt::c_void>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_66ea::Build_0(&mut CFunctionBuilder::Fn__void_ptr_ba57(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_66ea::Build_1(&mut CFunctionBuilder::Fn__void_ptr_ba57(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}
