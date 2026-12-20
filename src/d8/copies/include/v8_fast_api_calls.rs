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
    CTypeInfoBuilder_u32, CTypeInfoBuilder_usize, CTypeInfoBuilder_void, CTypeInfoBuilder_void_ptr, CTypeInfo_Flags,
    FastApiCallbackOptions, FastOneByteString, TypeInfoHelper_f32, TypeInfoHelper_f64, TypeInfoHelper_i32,
    TypeInfoHelper_isize, TypeInfoHelper_u32, TypeInfoHelper_usize, c_function_info_int64_representation,
    c_type_info_flags,
};
use crate::src::copies::lib::__utility::integer_sequence::{
    integer_sequence_usize_0_1_2, integer_sequence_usize_0_1_2_3, integer_sequence_usize_0_1_2_3_4,
    integer_sequence_usize_0_1_2_3_4_5_6,
};

impl CFunction {
    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_0a2c2(
        func: Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_06979::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_e2d6b(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_c98e6::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_f92c0(
        func: Option<unsafe fn(usize, *mut rt::c_void, *mut rt::c_void, *mut FastApiCallbackOptions) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_2625b::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_39457(
        func: Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_7cef6::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_c0fa6(
        func: Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_86f52::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_6f3dd(
        func: Option<unsafe fn(usize, i32, u32, isize, usize, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_c6f97::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_16bdd(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_b8f41::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_c3478(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_70743::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_69af6(
        func: Option<unsafe fn(usize) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_221ca::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_1e05d(
        func: Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_72fac::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_b9bc4(
        func: Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_87c1e::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_d96de(
        func: Option<unsafe fn(usize, i32, i32, i32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_5d3d5::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_82c81(
        func: Option<unsafe fn(usize, i32, u32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_b8d95::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_5e907(
        func: Option<unsafe fn(usize, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_44f28::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_1aeb8(
        func: Option<unsafe fn(usize, *const FastOneByteString, usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_e5b5f::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_aaa48(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_2d9e9::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_9c036(
        func: Option<unsafe fn(usize, *mut FastApiCallbackOptions) -> *mut rt::c_void>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_acf3a::Make(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn v8_Make_fn_fn_Int64Representation_405_c20b8(
        func: Option<unsafe fn(usize, *mut rt::c_void, *mut FastApiCallbackOptions) -> *mut rt::c_void>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> Self {
        let result = v8_CFunction_ArgUnwrap_fn_e7f30::Make(func, int64_rep);
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_06979 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_c98e6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_2625b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_7cef6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_86f52 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_c6f97 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_b8f41 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_70743 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_221ca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_72fac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_87c1e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_5d3d5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_b8d95 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_44f28 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_e5b5f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_2d9e9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_acf3a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_CFunction_ArgUnwrap_fn_e7f30 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_50ba {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_01db {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_11b7 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_042e {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_f4a4 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 7],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_e27d {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_25ce {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_de52 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_905e {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 10],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_5fc4 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_8996 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 7],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_b5aa {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_723b {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_2422 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_59ac {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_4f6b {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_df5a {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_1c16 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_dfa1 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_1_f709 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_b263 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_bac3 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_118f {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_3580 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_398d {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_0b4b {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_0d77 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_e253 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_68d5 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_0f1d {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_06c0 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_f9df {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_7a2e {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 7],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_db06 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_57d5 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_a924 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_ee63 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 7],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_2dc9 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 10],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_e8d8 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_8915 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 7],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_7dc0 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_218b {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_94b2 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_cdf0 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_1999 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_8333 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_5e5a {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_fbe6 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_63f6 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_61be {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionInfoImpl_0_9611 {
    pub base: CFunctionInfo,
    pub arg_info_storage_: [CTypeInfo; 3],
}

impl CFunctionInfoImpl_1_50ba {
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
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_01db {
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
            CTypeInfoBuilder_Local_Value::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_11b7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_bool::Build(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_void_ptr::Build(),
            CTypeInfoBuilder_void_ptr::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_042e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f64::Build(),
            8,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_isize::Build(),
            CTypeInfoBuilder_usize::Build(),
            CTypeInfoBuilder_f32::Build(),
            CTypeInfoBuilder_f64::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_f4a4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f64::Build(),
            7,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_isize::Build(),
            CTypeInfoBuilder_usize::Build(),
            CTypeInfoBuilder_f32::Build(),
            CTypeInfoBuilder_f64::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_e27d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f64::Build(),
            6,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_isize::Build(),
            CTypeInfoBuilder_usize::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_25ce {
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
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_de52 {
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
            CTypeInfoBuilder_Local_Value::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_905e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_i32::Build(),
            10,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_5fc4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_i32::Build(),
            8,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_8996 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_i32::Build(),
            7,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_b5aa {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_i32::Build(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_723b {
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
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastApiCallbackOptions_ref::Build()];
    }
}

impl CFunctionInfoImpl_1_2422 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_i32::Build(),
            1,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build()];
    }
}

impl CFunctionInfoImpl_1_59ac {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_isize::Build(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_isize::Build(),
            CTypeInfoBuilder_isize::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_4f6b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_usize::Build(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_usize::Build(),
            CTypeInfoBuilder_usize::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_df5a {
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
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastApiCallbackOptions_ref::Build()];
    }
}

impl CFunctionInfoImpl_1_1c16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void_ptr::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_void_ptr::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_dfa1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            1,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_FastOneByteString_ref::Build(),
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_1_f709 {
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
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_b263 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_bool::Build(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_f64::Build(),
            CTypeInfoBuilder_i32_0_2::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_bac3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_bool::Build(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_f64::Build(),
            CTypeInfoBuilder_isize_0_2::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_118f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_bool::Build(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_f64::Build(),
            CTypeInfoBuilder_u32_0_2::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_3580 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_bool::Build(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_f64::Build(),
            CTypeInfoBuilder_usize_0_2::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_398d {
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
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_0b4b {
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
            CTypeInfoBuilder_Local_Value::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_0d77 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_bool::Build(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_void_ptr::Build(),
            CTypeInfoBuilder_void_ptr::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_e253 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f64::Build(),
            5,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_bool::Build(),
            CTypeInfoBuilder_f64::Build(),
            CTypeInfoBuilder_i32_0_4::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_68d5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f64::Build(),
            5,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_bool::Build(),
            CTypeInfoBuilder_f64::Build(),
            CTypeInfoBuilder_isize_0_4::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_0f1d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f64::Build(),
            5,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_bool::Build(),
            CTypeInfoBuilder_f64::Build(),
            CTypeInfoBuilder_u32_0_4::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_06c0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f64::Build(),
            5,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_bool::Build(),
            CTypeInfoBuilder_f64::Build(),
            CTypeInfoBuilder_usize_0_4::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_f9df {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f64::Build(),
            8,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_isize::Build(),
            CTypeInfoBuilder_usize::Build(),
            CTypeInfoBuilder_f32::Build(),
            CTypeInfoBuilder_f64::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_7a2e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f64::Build(),
            7,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_isize::Build(),
            CTypeInfoBuilder_usize::Build(),
            CTypeInfoBuilder_f32::Build(),
            CTypeInfoBuilder_f64::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_db06 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_f64::Build(),
            6,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_isize::Build(),
            CTypeInfoBuilder_usize::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_57d5 {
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
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_a924 {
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
            CTypeInfoBuilder_Local_Value::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_ee63 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_i32::Build(),
            7,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_i32_0_2::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_u32_0_2::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_2dc9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_i32::Build(),
            10,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_e8d8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_i32::Build(),
            8,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_8915 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_i32::Build(),
            7,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_7dc0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_i32::Build(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_i32::Build(),
            CTypeInfoBuilder_u32::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_218b {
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
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastApiCallbackOptions_ref::Build()];
    }
}

impl CFunctionInfoImpl_0_94b2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_i32::Build(),
            1,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [CTypeInfoBuilder_Local_Object::Build()];
    }
}

impl CFunctionInfoImpl_0_cdf0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_isize::Build(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_isize::Build(),
            CTypeInfoBuilder_isize::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_1999 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_usize::Build(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_usize::Build(),
            CTypeInfoBuilder_usize::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_8333 {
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
            [CTypeInfoBuilder_Local_Object::Build(), CTypeInfoBuilder_FastApiCallbackOptions_ref::Build()];
    }
}

impl CFunctionInfoImpl_0_5e5a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void_ptr::Build(),
            3,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_void_ptr::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_fbe6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CFunctionInfo::ctor(
            this as *mut CFunctionInfo,
            &CTypeInfoBuilder_void::Build(),
            4,
            &raw const (*this).arg_info_storage_ as *const CTypeInfo,
            0,
        );
        (*this).arg_info_storage_ = [
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_FastOneByteString_ref::Build(),
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_63f6 {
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
            CTypeInfoBuilder_f64_0_8::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_61be {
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
            CTypeInfoBuilder_f32_0_8::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

impl CFunctionInfoImpl_0_9611 {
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
            CTypeInfoBuilder_Local_Object::Build(),
            CTypeInfoBuilder_FastApiCallbackOptions_ref::Build(),
        ];
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_f64_0_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_f32_0_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_i32_0_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_i32_0_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_isize_0_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_isize_0_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_u32_0_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_u32_0_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_usize_0_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTypeInfoBuilder_usize_0_2 {
    pub _empty: u8,
}

impl CTypeInfoBuilder_f64_0_8 {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kIsRestrictedBit;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_f64::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_f32_0_8 {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kIsRestrictedBit;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_f32::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_i32_0_4 {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kClampBit;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_i32::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_i32_0_2 {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kEnforceRangeBit;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_i32::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_isize_0_4 {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kClampBit;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_isize::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_isize_0_2 {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kEnforceRangeBit;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_isize::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_u32_0_4 {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kClampBit;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_u32::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_u32_0_2 {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kEnforceRangeBit;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_u32::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_usize_0_4 {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kClampBit;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_usize::Type(), kFlags)
    }
}

impl CTypeInfoBuilder_usize_0_2 {
    #[inline]
    pub unsafe fn Build() -> CTypeInfo {
        let kFlags: CTypeInfo_Flags = c_type_info_flags::kEnforceRangeBit;
        // Return the same type with the merged flags.
        CTypeInfo::new(TypeInfoHelper_usize::Type(), kFlags)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_247d {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_cbf0 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_5546 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_eb13 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_d515 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_d5dc {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_d03b {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_1bf2 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_14cc {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_7ac6 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_293a {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_230c {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_4a85 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_c9a9 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_c01c {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_1297 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_ddef {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_0410 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_2ecd {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_f287 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_41ce {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_2f0d {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_f555 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_cdb0 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_00e1 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_61ba {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_a168 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_241f {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_3e84 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_f38c {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_2c1f {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_fea1 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_d59b {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_7f96 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_d4c0 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_4d84 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_75c6 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_48db {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_06cc {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunction_7d8b {
    pub fn_: *const rt::c_void,
}

impl CFunctionBuilderWithFunction_247d {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_cbf0 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_5546 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_eb13 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_d515 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_d5dc {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_d03b {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_1bf2 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_14cc {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_7ac6 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_293a {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_230c {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_4a85 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_c9a9 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_c01c {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_1297 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_ddef {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_0410 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_2ecd {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_f287 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_41ce {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_2f0d {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_f555 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_cdb0 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_00e1 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_61ba {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_a168 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_241f {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_3e84 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_f38c {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_2c1f {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_fea1 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_d59b {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_7f96 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_d4c0 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_4d84 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_75c6 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_48db {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_06cc {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_7d8b {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }
}

impl CFunctionBuilderWithFunction_cbf0 {
    #[inline]
    pub unsafe fn Arg_2_2(this: *mut Self) -> CFunctionBuilderWithFunction_247d {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        Self::ArgImpl_2_2_0_1_2_3(this, rt::zeroed!(integer_sequence_usize_0_1_2_3))
    }
}

impl CFunctionBuilderWithFunction_eb13 {
    #[inline]
    pub unsafe fn Arg_2_2(this: *mut Self) -> CFunctionBuilderWithFunction_5546 {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        Self::ArgImpl_2_2_0_1_2_3(this, rt::zeroed!(integer_sequence_usize_0_1_2_3))
    }
}

impl CFunctionBuilderWithFunction_d5dc {
    #[inline]
    pub unsafe fn Arg_2_2(this: *mut Self) -> CFunctionBuilderWithFunction_d515 {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        Self::ArgImpl_2_2_0_1_2_3(this, rt::zeroed!(integer_sequence_usize_0_1_2_3))
    }
}

impl CFunctionBuilderWithFunction_1bf2 {
    #[inline]
    pub unsafe fn Arg_2_2(this: *mut Self) -> CFunctionBuilderWithFunction_d03b {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        Self::ArgImpl_2_2_0_1_2_3(this, rt::zeroed!(integer_sequence_usize_0_1_2_3))
    }
}

impl CFunctionBuilderWithFunction_4a85 {
    #[inline]
    pub unsafe fn Arg_3_4(this: *mut Self) -> CFunctionBuilderWithFunction_230c {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        Self::ArgImpl_3_4_0_1_2_3_4(this, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
    }
}

impl CFunctionBuilderWithFunction_c01c {
    #[inline]
    pub unsafe fn Arg_3_4(this: *mut Self) -> CFunctionBuilderWithFunction_c9a9 {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        Self::ArgImpl_3_4_0_1_2_3_4(this, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
    }
}

impl CFunctionBuilderWithFunction_ddef {
    #[inline]
    pub unsafe fn Arg_3_4(this: *mut Self) -> CFunctionBuilderWithFunction_1297 {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        Self::ArgImpl_3_4_0_1_2_3_4(this, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
    }
}

impl CFunctionBuilderWithFunction_2ecd {
    #[inline]
    pub unsafe fn Arg_3_4(this: *mut Self) -> CFunctionBuilderWithFunction_0410 {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        Self::ArgImpl_3_4_0_1_2_3_4(this, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
    }
}

impl CFunctionBuilderWithFunction_61ba {
    #[inline]
    pub unsafe fn Arg_5_2(this: *mut Self) -> CFunctionBuilderWithFunction_00e1 {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        Self::ArgImpl_5_2_0_1_2_3_4_5_6(this, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5_6))
    }
}

impl CFunctionBuilderWithFunction_3e84 {
    #[inline]
    pub unsafe fn Arg_3_2(this: *mut Self) -> CFunctionBuilderWithFunction_61ba {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        Self::ArgImpl_3_2_0_1_2_3_4_5_6(this, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5_6))
    }
}

impl CFunctionBuilderWithFunction_d2c8 {
    #[inline]
    pub unsafe fn Arg_1_8(this: *mut Self) -> CFunctionBuilderWithFunction_48db {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        Self::ArgImpl_1_8_0_1_2(this, rt::zeroed!(integer_sequence_usize_0_1_2))
    }
}

impl CFunctionBuilderWithFunction_3f67 {
    #[inline]
    pub unsafe fn Arg_1_8(this: *mut Self) -> CFunctionBuilderWithFunction_06cc {
        // Return a copy of the builder with the Nth arg builder merged with
        // template parameter pack Flags.
        Self::ArgImpl_1_8_0_1_2(this, rt::zeroed!(integer_sequence_usize_0_1_2))
    }
}

impl CFunctionBuilderWithFunction_247d {
    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_247d_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_b263::ctor(CFunctionBuilderWithFunction_247d_Build_0_instance.p());
            CFunctionBuilderWithFunction_247d_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_247d_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_5546 {
    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_5546_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_bac3::ctor(CFunctionBuilderWithFunction_5546_Build_0_instance.p());
            CFunctionBuilderWithFunction_5546_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_5546_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_d515 {
    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_d515_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_118f::ctor(CFunctionBuilderWithFunction_d515_Build_0_instance.p());
            CFunctionBuilderWithFunction_d515_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_d515_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_d03b {
    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_d03b_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_3580::ctor(CFunctionBuilderWithFunction_d03b_Build_0_instance.p());
            CFunctionBuilderWithFunction_d03b_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_d03b_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_14cc {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_14cc_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_50ba::ctor(CFunctionBuilderWithFunction_14cc_Build_1_instance.p());
            CFunctionBuilderWithFunction_14cc_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_14cc_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_14cc_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_398d::ctor(CFunctionBuilderWithFunction_14cc_Build_0_instance.p());
            CFunctionBuilderWithFunction_14cc_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_14cc_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_7ac6 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_7ac6_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_01db::ctor(CFunctionBuilderWithFunction_7ac6_Build_1_instance.p());
            CFunctionBuilderWithFunction_7ac6_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_7ac6_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_7ac6_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_0b4b::ctor(CFunctionBuilderWithFunction_7ac6_Build_0_instance.p());
            CFunctionBuilderWithFunction_7ac6_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_7ac6_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_293a {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_293a_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_11b7::ctor(CFunctionBuilderWithFunction_293a_Build_1_instance.p());
            CFunctionBuilderWithFunction_293a_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_293a_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_293a_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_0d77::ctor(CFunctionBuilderWithFunction_293a_Build_0_instance.p());
            CFunctionBuilderWithFunction_293a_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_293a_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_230c {
    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_230c_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_e253::ctor(CFunctionBuilderWithFunction_230c_Build_0_instance.p());
            CFunctionBuilderWithFunction_230c_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_230c_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_c9a9 {
    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_c9a9_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_68d5::ctor(CFunctionBuilderWithFunction_c9a9_Build_0_instance.p());
            CFunctionBuilderWithFunction_c9a9_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_c9a9_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_1297 {
    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_1297_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_0f1d::ctor(CFunctionBuilderWithFunction_1297_Build_0_instance.p());
            CFunctionBuilderWithFunction_1297_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_1297_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_0410 {
    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_0410_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_06c0::ctor(CFunctionBuilderWithFunction_0410_Build_0_instance.p());
            CFunctionBuilderWithFunction_0410_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_0410_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_f287 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_f287_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_042e::ctor(CFunctionBuilderWithFunction_f287_Build_1_instance.p());
            CFunctionBuilderWithFunction_f287_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_f287_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_f287_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_f9df::ctor(CFunctionBuilderWithFunction_f287_Build_0_instance.p());
            CFunctionBuilderWithFunction_f287_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_f287_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_41ce {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_41ce_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_f4a4::ctor(CFunctionBuilderWithFunction_41ce_Build_1_instance.p());
            CFunctionBuilderWithFunction_41ce_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_41ce_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_41ce_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_7a2e::ctor(CFunctionBuilderWithFunction_41ce_Build_0_instance.p());
            CFunctionBuilderWithFunction_41ce_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_41ce_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_2f0d {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_2f0d_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_e27d::ctor(CFunctionBuilderWithFunction_2f0d_Build_1_instance.p());
            CFunctionBuilderWithFunction_2f0d_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_2f0d_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_2f0d_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_db06::ctor(CFunctionBuilderWithFunction_2f0d_Build_0_instance.p());
            CFunctionBuilderWithFunction_2f0d_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_2f0d_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_f555 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_f555_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_25ce::ctor(CFunctionBuilderWithFunction_f555_Build_1_instance.p());
            CFunctionBuilderWithFunction_f555_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_f555_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_f555_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_57d5::ctor(CFunctionBuilderWithFunction_f555_Build_0_instance.p());
            CFunctionBuilderWithFunction_f555_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_f555_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_cdb0 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_cdb0_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_de52::ctor(CFunctionBuilderWithFunction_cdb0_Build_1_instance.p());
            CFunctionBuilderWithFunction_cdb0_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_cdb0_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_cdb0_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_a924::ctor(CFunctionBuilderWithFunction_cdb0_Build_0_instance.p());
            CFunctionBuilderWithFunction_cdb0_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_cdb0_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_00e1 {
    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_00e1_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_ee63::ctor(CFunctionBuilderWithFunction_00e1_Build_0_instance.p());
            CFunctionBuilderWithFunction_00e1_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_00e1_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_a168 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_a168_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_905e::ctor(CFunctionBuilderWithFunction_a168_Build_1_instance.p());
            CFunctionBuilderWithFunction_a168_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_a168_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_a168_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_2dc9::ctor(CFunctionBuilderWithFunction_a168_Build_0_instance.p());
            CFunctionBuilderWithFunction_a168_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_a168_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_241f {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_241f_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_5fc4::ctor(CFunctionBuilderWithFunction_241f_Build_1_instance.p());
            CFunctionBuilderWithFunction_241f_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_241f_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_241f_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_e8d8::ctor(CFunctionBuilderWithFunction_241f_Build_0_instance.p());
            CFunctionBuilderWithFunction_241f_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_241f_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_3e84 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_3e84_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_8996::ctor(CFunctionBuilderWithFunction_3e84_Build_1_instance.p());
            CFunctionBuilderWithFunction_3e84_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_3e84_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_3e84_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_8915::ctor(CFunctionBuilderWithFunction_3e84_Build_0_instance.p());
            CFunctionBuilderWithFunction_3e84_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_3e84_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_f38c {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_f38c_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_b5aa::ctor(CFunctionBuilderWithFunction_f38c_Build_1_instance.p());
            CFunctionBuilderWithFunction_f38c_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_f38c_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_f38c_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_7dc0::ctor(CFunctionBuilderWithFunction_f38c_Build_0_instance.p());
            CFunctionBuilderWithFunction_f38c_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_f38c_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_2c1f {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_2c1f_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_723b::ctor(CFunctionBuilderWithFunction_2c1f_Build_1_instance.p());
            CFunctionBuilderWithFunction_2c1f_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_2c1f_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_2c1f_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_218b::ctor(CFunctionBuilderWithFunction_2c1f_Build_0_instance.p());
            CFunctionBuilderWithFunction_2c1f_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_2c1f_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_fea1 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_fea1_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_2422::ctor(CFunctionBuilderWithFunction_fea1_Build_1_instance.p());
            CFunctionBuilderWithFunction_fea1_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_fea1_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_fea1_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_94b2::ctor(CFunctionBuilderWithFunction_fea1_Build_0_instance.p());
            CFunctionBuilderWithFunction_fea1_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_fea1_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_d59b {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_d59b_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_59ac::ctor(CFunctionBuilderWithFunction_d59b_Build_1_instance.p());
            CFunctionBuilderWithFunction_d59b_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_d59b_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_d59b_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_cdf0::ctor(CFunctionBuilderWithFunction_d59b_Build_0_instance.p());
            CFunctionBuilderWithFunction_d59b_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_d59b_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_7f96 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_7f96_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_4f6b::ctor(CFunctionBuilderWithFunction_7f96_Build_1_instance.p());
            CFunctionBuilderWithFunction_7f96_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_7f96_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_7f96_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_1999::ctor(CFunctionBuilderWithFunction_7f96_Build_0_instance.p());
            CFunctionBuilderWithFunction_7f96_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_7f96_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_d4c0 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_d4c0_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_df5a::ctor(CFunctionBuilderWithFunction_d4c0_Build_1_instance.p());
            CFunctionBuilderWithFunction_d4c0_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_d4c0_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_d4c0_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_8333::ctor(CFunctionBuilderWithFunction_d4c0_Build_0_instance.p());
            CFunctionBuilderWithFunction_d4c0_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_d4c0_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_4d84 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_4d84_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_1c16::ctor(CFunctionBuilderWithFunction_4d84_Build_1_instance.p());
            CFunctionBuilderWithFunction_4d84_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_4d84_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_4d84_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_5e5a::ctor(CFunctionBuilderWithFunction_4d84_Build_0_instance.p());
            CFunctionBuilderWithFunction_4d84_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_4d84_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_75c6 {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_75c6_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_dfa1::ctor(CFunctionBuilderWithFunction_75c6_Build_1_instance.p());
            CFunctionBuilderWithFunction_75c6_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_75c6_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_75c6_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_fbe6::ctor(CFunctionBuilderWithFunction_75c6_Build_0_instance.p());
            CFunctionBuilderWithFunction_75c6_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_75c6_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_48db {
    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_48db_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_63f6::ctor(CFunctionBuilderWithFunction_48db_Build_0_instance.p());
            CFunctionBuilderWithFunction_48db_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_48db_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_06cc {
    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_06cc_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_61be::ctor(CFunctionBuilderWithFunction_06cc_Build_0_instance.p());
            CFunctionBuilderWithFunction_06cc_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_06cc_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }
}

impl CFunctionBuilderWithFunction_7d8b {
    #[inline]
    pub unsafe fn Build_1(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_7d8b_Build_1_instance_guard.begin() {
            CFunctionInfoImpl_1_f709::ctor(CFunctionBuilderWithFunction_7d8b_Build_1_instance.p());
            CFunctionBuilderWithFunction_7d8b_Build_1_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_7d8b_Build_1_instance.p() as *const CFunctionInfo,
            );
            v_1
        }
    }

    #[inline]
    pub unsafe fn Build_0(this: *mut Self) -> CFunction {
        if CFunctionBuilderWithFunction_7d8b_Build_0_instance_guard.begin() {
            CFunctionInfoImpl_0_9611::ctor(CFunctionBuilderWithFunction_7d8b_Build_0_instance.p());
            CFunctionBuilderWithFunction_7d8b_Build_0_instance_guard.end();
        }
        {
            let mut v_1 = rt::room!(CFunction);
            CFunction::ctor(
                &raw mut v_1,
                (*this).fn_,
                CFunctionBuilderWithFunction_7d8b_Build_0_instance.p() as *const CFunctionInfo,
            );
            v_1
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

pub static CFunctionBuilderWithFunction_fea1_Build_1_instance: rt::Global<CFunctionInfoImpl_1_2422> =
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

pub static CFunctionBuilderWithFunction_fea1_Build_0_instance: rt::Global<CFunctionInfoImpl_0_94b2> =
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

pub static CFunctionBuilderWithFunction_2f0d_Build_0_instance: rt::Global<CFunctionInfoImpl_0_db06> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_a168_Build_1_instance: rt::Global<CFunctionInfoImpl_1_905e> =
    rt::Global::zeroed();

pub static CFunctionBuilderWithFunction_2f0d_Build_1_instance: rt::Global<CFunctionInfoImpl_1_e27d> =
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

pub static CFunctionBuilderWithFunction_a168_Build_0_instance: rt::Global<CFunctionInfoImpl_0_2dc9> =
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

impl CFunctionBuilderWithFunction_cbf0 {
    // Return a copy of the CFunctionBuilder, but merges the Flags on
    // ArgBuilder index N with the new Flags passed in the template parameter
    // pack.
    #[inline]
    pub unsafe fn ArgImpl_2_2_0_1_2_3(
        this: *mut Self,
        p1: integer_sequence_usize_0_1_2_3,
    ) -> CFunctionBuilderWithFunction_247d {
        CFunctionBuilderWithFunction_247d::new((*this).fn_)
    }
}

impl CFunctionBuilderWithFunction_eb13 {
    #[inline]
    pub unsafe fn ArgImpl_2_2_0_1_2_3(
        this: *mut Self,
        p1: integer_sequence_usize_0_1_2_3,
    ) -> CFunctionBuilderWithFunction_5546 {
        CFunctionBuilderWithFunction_5546::new((*this).fn_)
    }
}

impl CFunctionBuilderWithFunction_d5dc {
    #[inline]
    pub unsafe fn ArgImpl_2_2_0_1_2_3(
        this: *mut Self,
        p1: integer_sequence_usize_0_1_2_3,
    ) -> CFunctionBuilderWithFunction_d515 {
        CFunctionBuilderWithFunction_d515::new((*this).fn_)
    }
}

impl CFunctionBuilderWithFunction_1bf2 {
    #[inline]
    pub unsafe fn ArgImpl_2_2_0_1_2_3(
        this: *mut Self,
        p1: integer_sequence_usize_0_1_2_3,
    ) -> CFunctionBuilderWithFunction_d03b {
        CFunctionBuilderWithFunction_d03b::new((*this).fn_)
    }
}

impl CFunctionBuilderWithFunction_4a85 {
    #[inline]
    pub unsafe fn ArgImpl_3_4_0_1_2_3_4(
        this: *mut Self,
        p1: integer_sequence_usize_0_1_2_3_4,
    ) -> CFunctionBuilderWithFunction_230c {
        CFunctionBuilderWithFunction_230c::new((*this).fn_)
    }
}

impl CFunctionBuilderWithFunction_c01c {
    #[inline]
    pub unsafe fn ArgImpl_3_4_0_1_2_3_4(
        this: *mut Self,
        p1: integer_sequence_usize_0_1_2_3_4,
    ) -> CFunctionBuilderWithFunction_c9a9 {
        CFunctionBuilderWithFunction_c9a9::new((*this).fn_)
    }
}

impl CFunctionBuilderWithFunction_ddef {
    #[inline]
    pub unsafe fn ArgImpl_3_4_0_1_2_3_4(
        this: *mut Self,
        p1: integer_sequence_usize_0_1_2_3_4,
    ) -> CFunctionBuilderWithFunction_1297 {
        CFunctionBuilderWithFunction_1297::new((*this).fn_)
    }
}

impl CFunctionBuilderWithFunction_2ecd {
    #[inline]
    pub unsafe fn ArgImpl_3_4_0_1_2_3_4(
        this: *mut Self,
        p1: integer_sequence_usize_0_1_2_3_4,
    ) -> CFunctionBuilderWithFunction_0410 {
        CFunctionBuilderWithFunction_0410::new((*this).fn_)
    }
}

impl CFunctionBuilderWithFunction_61ba {
    #[inline]
    pub unsafe fn ArgImpl_5_2_0_1_2_3_4_5_6(
        this: *mut Self,
        p1: integer_sequence_usize_0_1_2_3_4_5_6,
    ) -> CFunctionBuilderWithFunction_00e1 {
        CFunctionBuilderWithFunction_00e1::new((*this).fn_)
    }
}

impl CFunctionBuilderWithFunction_3e84 {
    #[inline]
    pub unsafe fn ArgImpl_3_2_0_1_2_3_4_5_6(
        this: *mut Self,
        p1: integer_sequence_usize_0_1_2_3_4_5_6,
    ) -> CFunctionBuilderWithFunction_61ba {
        CFunctionBuilderWithFunction_61ba::new((*this).fn_)
    }
}

impl CFunctionBuilderWithFunction_d2c8 {
    #[inline]
    pub unsafe fn ArgImpl_1_8_0_1_2(
        this: *mut Self,
        p1: integer_sequence_usize_0_1_2,
    ) -> CFunctionBuilderWithFunction_48db {
        CFunctionBuilderWithFunction_48db::new((*this).fn_)
    }
}

impl CFunctionBuilderWithFunction_3f67 {
    #[inline]
    pub unsafe fn ArgImpl_1_8_0_1_2(
        this: *mut Self,
        p1: integer_sequence_usize_0_1_2,
    ) -> CFunctionBuilderWithFunction_06cc {
        CFunctionBuilderWithFunction_06cc::new((*this).fn_)
    }
}

impl CFunctionBuilder {
    #[inline]
    pub unsafe fn Fn__bool_3fa1(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, f64, i32, *mut FastApiCallbackOptions) -> bool>,
    ) -> CFunctionBuilderWithFunction_cbf0 {
        CFunctionBuilderWithFunction_cbf0::new(
            rt::fn_address_with(fn_, rt::Signature::new(4, 0b10, false)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__bool_f807(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, f64, isize, *mut FastApiCallbackOptions) -> bool>,
    ) -> CFunctionBuilderWithFunction_eb13 {
        CFunctionBuilderWithFunction_eb13::new(
            rt::fn_address_with(fn_, rt::Signature::new(4, 0b10, false)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__bool_543d(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, f64, u32, *mut FastApiCallbackOptions) -> bool>,
    ) -> CFunctionBuilderWithFunction_d5dc {
        CFunctionBuilderWithFunction_d5dc::new(
            rt::fn_address_with(fn_, rt::Signature::new(4, 0b10, false)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__bool_c426(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, f64, usize, *mut FastApiCallbackOptions) -> bool>,
    ) -> CFunctionBuilderWithFunction_1bf2 {
        CFunctionBuilderWithFunction_1bf2::new(
            rt::fn_address_with(fn_, rt::Signature::new(4, 0b10, false)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__bool_3dfd(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> bool>,
    ) -> CFunctionBuilderWithFunction_14cc {
        CFunctionBuilderWithFunction_14cc::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__bool_3067(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> bool>,
    ) -> CFunctionBuilderWithFunction_7ac6 {
        CFunctionBuilderWithFunction_7ac6::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__bool_1193(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, *mut rt::c_void, *mut rt::c_void, *mut FastApiCallbackOptions) -> bool>,
    ) -> CFunctionBuilderWithFunction_293a {
        CFunctionBuilderWithFunction_293a::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__f64_Local_Object_0ce1(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, bool, f64, i32, *mut FastApiCallbackOptions) -> f64>,
    ) -> CFunctionBuilderWithFunction_4a85 {
        CFunctionBuilderWithFunction_4a85::new(
            rt::fn_address_with(fn_, rt::Signature::new(5, 0b100, true)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__f64_Local_Object_687d(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, bool, f64, isize, *mut FastApiCallbackOptions) -> f64>,
    ) -> CFunctionBuilderWithFunction_c01c {
        CFunctionBuilderWithFunction_c01c::new(
            rt::fn_address_with(fn_, rt::Signature::new(5, 0b100, true)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__f64_Local_Object_0891(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, bool, f64, u32, *mut FastApiCallbackOptions) -> f64>,
    ) -> CFunctionBuilderWithFunction_ddef {
        CFunctionBuilderWithFunction_ddef::new(
            rt::fn_address_with(fn_, rt::Signature::new(5, 0b100, true)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__f64_Local_Object_cf0f(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, bool, f64, usize, *mut FastApiCallbackOptions) -> f64>,
    ) -> CFunctionBuilderWithFunction_2ecd {
        CFunctionBuilderWithFunction_2ecd::new(
            rt::fn_address_with(fn_, rt::Signature::new(5, 0b100, true)) as *const rt::c_void
        )
    }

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
    pub unsafe fn Fn__f64_Local_Object_3f74(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64>,
    ) -> CFunctionBuilderWithFunction_f555 {
        CFunctionBuilderWithFunction_f555::new(
            rt::fn_address_with(fn_, rt::Signature::new(3, 0, true)) as *const rt::c_void
        )
    }

    #[inline]
    pub unsafe fn Fn__f64_Local_Object_b074(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64>,
    ) -> CFunctionBuilderWithFunction_cdb0 {
        CFunctionBuilderWithFunction_cdb0::new(
            rt::fn_address_with(fn_, rt::Signature::new(3, 0, true)) as *const rt::c_void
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
    pub unsafe fn Fn__i32_Local_Object_50b2(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, u32, *mut FastApiCallbackOptions) -> i32>,
    ) -> CFunctionBuilderWithFunction_f38c {
        CFunctionBuilderWithFunction_f38c::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__i32_Local_Object_992d(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, *mut FastApiCallbackOptions) -> i32>,
    ) -> CFunctionBuilderWithFunction_2c1f {
        CFunctionBuilderWithFunction_2c1f::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__i32_Local_Object(
        this: *mut Self,
        fn_: Option<unsafe fn(usize) -> i32>,
    ) -> CFunctionBuilderWithFunction_fea1 {
        CFunctionBuilderWithFunction_fea1::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__isize_5e02(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, isize, isize, *mut FastApiCallbackOptions) -> isize>,
    ) -> CFunctionBuilderWithFunction_d59b {
        CFunctionBuilderWithFunction_d59b::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__usize_d753(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, usize, usize, *mut FastApiCallbackOptions) -> usize>,
    ) -> CFunctionBuilderWithFunction_7f96 {
        CFunctionBuilderWithFunction_7f96::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__void_ptr_3a07(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, *mut FastApiCallbackOptions) -> *mut rt::c_void>,
    ) -> CFunctionBuilderWithFunction_d4c0 {
        CFunctionBuilderWithFunction_d4c0::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__void_ptr_8c73(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, *mut rt::c_void, *mut FastApiCallbackOptions) -> *mut rt::c_void>,
    ) -> CFunctionBuilderWithFunction_4d84 {
        CFunctionBuilderWithFunction_4d84::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__void_db33(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, *const FastOneByteString, usize, *mut FastApiCallbackOptions)>,
    ) -> CFunctionBuilderWithFunction_75c6 {
        CFunctionBuilderWithFunction_75c6::new(rt::fn_address(fn_) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Fn__void_b1d2(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions)>,
    ) -> CFunctionBuilderWithFunction_7d8b {
        CFunctionBuilderWithFunction_7d8b::new(rt::fn_address(fn_) as *const rt::c_void)
    }
}

impl v8_CFunction_ArgUnwrap_fn_06979 {
    // static
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_14cc::Build_0(&mut CFunctionBuilder::Fn__bool_3dfd(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_14cc::Build_1(&mut CFunctionBuilder::Fn__bool_3dfd(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_c98e6 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_7ac6::Build_0(&mut CFunctionBuilder::Fn__bool_3067(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_7ac6::Build_1(&mut CFunctionBuilder::Fn__bool_3067(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_2625b {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, *mut rt::c_void, *mut rt::c_void, *mut FastApiCallbackOptions) -> bool>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_293a::Build_0(&mut CFunctionBuilder::Fn__bool_1193(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_293a::Build_1(&mut CFunctionBuilder::Fn__bool_1193(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_7cef6 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_41ce::Build_0(&mut CFunctionBuilder::Fn__f64_Local_Object_03a0(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_41ce::Build_1(&mut CFunctionBuilder::Fn__f64_Local_Object_03a0(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_86f52 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_f287::Build_0(&mut CFunctionBuilder::Fn__f64_Local_Object_cf6b(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_f287::Build_1(&mut CFunctionBuilder::Fn__f64_Local_Object_cf6b(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_c6f97 {
    pub unsafe fn Make(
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
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_f555::Build_0(&mut CFunctionBuilder::Fn__f64_Local_Object_3f74(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_f555::Build_1(&mut CFunctionBuilder::Fn__f64_Local_Object_3f74(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_70743 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_cdb0::Build_0(&mut CFunctionBuilder::Fn__f64_Local_Object_b074(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_cdb0::Build_1(&mut CFunctionBuilder::Fn__f64_Local_Object_b074(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_221ca {
    pub unsafe fn Make(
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
    pub unsafe fn Make(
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
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_241f::Build_0(&mut CFunctionBuilder::Fn__i32_Local_Object_e910(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_241f::Build_1(&mut CFunctionBuilder::Fn__i32_Local_Object_e910(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_5d3d5 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, i32, i32, i32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_3e84::Build_0(&mut CFunctionBuilder::Fn__i32_Local_Object_efc9(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_3e84::Build_1(&mut CFunctionBuilder::Fn__i32_Local_Object_efc9(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_b8d95 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, i32, u32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_f38c::Build_0(&mut CFunctionBuilder::Fn__i32_Local_Object_50b2(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_f38c::Build_1(&mut CFunctionBuilder::Fn__i32_Local_Object_50b2(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_44f28 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_2c1f::Build_0(&mut CFunctionBuilder::Fn__i32_Local_Object_992d(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_2c1f::Build_1(&mut CFunctionBuilder::Fn__i32_Local_Object_992d(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_e5b5f {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, *const FastOneByteString, usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_75c6::Build_0(&mut CFunctionBuilder::Fn__void_db33(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_75c6::Build_1(&mut CFunctionBuilder::Fn__void_db33(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_2d9e9 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, usize, *mut FastApiCallbackOptions)>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_7d8b::Build_0(&mut CFunctionBuilder::Fn__void_b1d2(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_7d8b::Build_1(&mut CFunctionBuilder::Fn__void_b1d2(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_acf3a {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, *mut FastApiCallbackOptions) -> *mut rt::c_void>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_d4c0::Build_0(&mut CFunctionBuilder::Fn__void_ptr_3a07(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_d4c0::Build_1(&mut CFunctionBuilder::Fn__void_ptr_3a07(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}

impl v8_CFunction_ArgUnwrap_fn_e7f30 {
    pub unsafe fn Make(
        func: Option<unsafe fn(usize, *mut rt::c_void, *mut FastApiCallbackOptions) -> *mut rt::c_void>,
        int64_rep: CFunctionInfo_Int64Representation,
    ) -> CFunction {
        if int64_rep == c_function_info_int64_representation::kNumber {
            return CFunctionBuilderWithFunction_4d84::Build_0(&mut CFunctionBuilder::Fn__void_ptr_8c73(
                &mut CFunctionBuilder::new(),
                func,
            ));
        }
        CFunctionBuilderWithFunction_4d84::Build_1(&mut CFunctionBuilder::Fn__void_ptr_8c73(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}
