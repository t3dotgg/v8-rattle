// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-fast-api-calls.h

use crate::include::v8_fast_api_calls::{
    CFunction, CFunctionArgUnwrap_13, CFunctionArgUnwrap_20, CFunctionBuilder, CFunctionBuilderWithFunctionBoolI32None,
    CFunctionBuilderWithFunctionBoolIsizeNone, CFunctionBuilderWithFunctionBoolU32None,
    CFunctionBuilderWithFunctionBoolUsizeNone, CFunctionBuilderWithFunctionBoolVoid,
    CFunctionBuilderWithFunctionF32CTypeInfoBuilder,
    CFunctionBuilderWithFunctionF32CTypeInfoBuilderFastApiCallbackOptions,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsRefI32,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidPtrCTypeInfoBuilder, CFunctionBuilderWithFunctionI32,
    CFunctionBuilderWithFunctionI32FastApiCallbackOptions, CFunctionBuilderWithFunctionIsize,
    CFunctionBuilderWithFunctionIsizeIsize, CFunctionBuilderWithFunctionObjectF32Void,
    CFunctionBuilderWithFunctionObjectF64Void, CFunctionBuilderWithFunctionObjectObjectF64,
    CFunctionBuilderWithFunctionObjectObjectVoid, CFunctionBuilderWithFunctionObjectU32Bool,
    CFunctionBuilderWithFunctionObjectValueBool, CFunctionBuilderWithFunctionObjectValueF64,
    CFunctionBuilderWithFunctionObjectVoid, CFunctionBuilderWithFunctionU32,
    CFunctionBuilderWithFunctionU32CTypeInfoBuilder,
    CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsU32,
    CFunctionBuilderWithFunctionU32CTypeInfoBuilderNone, CFunctionBuilderWithFunctionUsize,
    CFunctionBuilderWithFunctionUsizeUsize, CFunctionBuilderWithFunctionVoid, CFunctionInfo, CFunctionInfoImplBoolI32,
    CFunctionInfoImplBoolIsize, CFunctionInfoImplBoolU32, CFunctionInfoImplBoolUsize, CFunctionInfoImplBoolVoidBigInt,
    CFunctionInfoImplBoolVoidNumber, CFunctionInfoImplF32CTypeInfoBuilderBigInt,
    CFunctionInfoImplF32CTypeInfoBuilderBigIntFastApiCallbackOptions, CFunctionInfoImplF32CTypeInfoBuilderNumber,
    CFunctionInfoImplF32CTypeInfoBuilderNumberFastApiCallbackOptions,
    CFunctionInfoImplFastApiCallbackOptionsRefCTypeInfoBuilder, CFunctionInfoImplFastApiCallbackOptionsRefI32BigInt,
    CFunctionInfoImplFastApiCallbackOptionsRefI32Number,
    CFunctionInfoImplFastApiCallbackOptionsRefVoidPtrCTypeInfoBuilderBigInt,
    CFunctionInfoImplFastApiCallbackOptionsRefVoidPtrCTypeInfoBuilderNumber, CFunctionInfoImplI32,
    CFunctionInfoImplI32FastApiCallbackOptionsBigInt, CFunctionInfoImplI32FastApiCallbackOptionsNumber,
    CFunctionInfoImplIsize, CFunctionInfoImplIsizeBigIntIsize, CFunctionInfoImplIsizeNumberIsize,
    CFunctionInfoImplObjectF32Number_2, CFunctionInfoImplObjectF64Number_2, CFunctionInfoImplObjectObjectBigInt,
    CFunctionInfoImplObjectObjectBigInt_2, CFunctionInfoImplObjectObjectNumber, CFunctionInfoImplObjectObjectNumber_2,
    CFunctionInfoImplObjectU32Bool, CFunctionInfoImplObjectU32Bool_2, CFunctionInfoImplObjectValueBool,
    CFunctionInfoImplObjectValueBool_2, CFunctionInfoImplObjectValueF64, CFunctionInfoImplObjectValueF64_2,
    CFunctionInfoImplObjectVoidBigInt, CFunctionInfoImplObjectVoidNumber, CFunctionInfoImplObject_2,
    CFunctionInfoImplU32, CFunctionInfoImplU32CTypeInfoBuilderBigInt,
    CFunctionInfoImplU32CTypeInfoBuilderFastApiCallbackOptionsBigInt,
    CFunctionInfoImplU32CTypeInfoBuilderFastApiCallbackOptionsNumber, CFunctionInfoImplU32CTypeInfoBuilderNone,
    CFunctionInfoImplU32CTypeInfoBuilderNumber, CFunctionInfoImplU32CTypeInfoBuilderU32, CFunctionInfoImplUsize,
    CFunctionInfoImplUsizeBigIntUsize, CFunctionInfoImplUsizeNumberUsize, CFunctionInfoImplVoidBigInt,
    CFunctionInfoImplVoidNumber, FastApiCallbackOptions, Int64Representation, TypeInfoHelperBool, TypeInfoHelperF32,
    TypeInfoHelperF64, TypeInfoHelperFastApiCallbackOptions, TypeInfoHelperFastOneByteString, TypeInfoHelperI32,
    TypeInfoHelperIsize, TypeInfoHelperObject, TypeInfoHelperU32, TypeInfoHelperUsize, TypeInfoHelperValue,
    TypeInfoHelperVoid, TypeInfoHelperVoidPtr,
};

impl CFunction {
    #[inline]
    pub unsafe fn make_6(
        func: Option<unsafe fn(usize, i32, u32, isize, usize, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: Int64Representation,
    ) -> Self {
        let result = CFunctionArgUnwrap_13::make_fn(func, int64_rep);
        result
    }

    #[inline]
    pub unsafe fn make_7(
        func: Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: Int64Representation,
    ) -> Self {
        let result = CFunctionArgUnwrap_20::make_fn(func, int64_rep);
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunctionFastApiCallbackOptionsRefCTypeInfoBuilder {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunctionU32CTypeInfoBuilderU32 {
    pub fn_: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionBuilderWithFunctionObject {
    pub fn_: *const rt::c_void,
}

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsRefCTypeInfoBuilder {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }

    #[inline]
    pub unsafe fn build_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_FAST_API_CALLBACK_OPTIONS_BIGINT_GUARD.begin() {
            CFunctionInfoImplFastApiCallbackOptionsRefCTypeInfoBuilder::<{ Int64Representation::BigInt as u8 }>::construct(BUILD_INSTANCE_I32_FAST_API_CALLBACK_OPTIONS_BIGINT.p());
            BUILD_INSTANCE_I32_FAST_API_CALLBACK_OPTIONS_BIGINT_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_I32_FAST_API_CALLBACK_OPTIONS_BIGINT.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_FAST_API_CALLBACK_OPTIONS_NUMBER_GUARD.begin() {
            CFunctionInfoImplFastApiCallbackOptionsRefCTypeInfoBuilder::<{ Int64Representation::Number as u8 }>::construct(BUILD_INSTANCE_I32_FAST_API_CALLBACK_OPTIONS_NUMBER.p());
            BUILD_INSTANCE_I32_FAST_API_CALLBACK_OPTIONS_NUMBER_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_I32_FAST_API_CALLBACK_OPTIONS_NUMBER.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionU32CTypeInfoBuilderU32 {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }

    #[inline]
    pub unsafe fn build_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_U32_U32_GUARD.begin() {
            CFunctionInfoImplU32CTypeInfoBuilderU32::<{ Int64Representation::BigInt as u8 }>::construct(
                BUILD_INSTANCE_I32_U32_U32_2.p(),
            );
            BUILD_INSTANCE_I32_U32_U32_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_I32_U32_U32_2.p() as *const CFunctionInfo));
            *v
        }
    }

    #[inline]
    pub unsafe fn build_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_U32_U32_2_GUARD.begin() {
            CFunctionInfoImplU32CTypeInfoBuilderU32::<{ Int64Representation::Number as u8 }>::construct(
                BUILD_INSTANCE_I32_U32_U32.p(),
            );
            BUILD_INSTANCE_I32_U32_U32_2_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_I32_U32_U32.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionObject {
    #[inline]
    pub unsafe fn new(fn_: *const rt::c_void) -> Self { Self { fn_ } }

    #[inline]
    pub unsafe fn build_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_BIGINT_GUARD.begin() {
            CFunctionInfoImplObject_2::<{ Int64Representation::BigInt as u8 }>::construct(BUILD_INSTANCE_BIGINT.p());
            BUILD_INSTANCE_BIGINT_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_BIGINT.p() as *const CFunctionInfo));
            *v
        }
    }

    #[inline]
    pub unsafe fn build_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_NUMBER_GUARD.begin() {
            CFunctionInfoImplObject_2::<{ Int64Representation::Number as u8 }>::construct(BUILD_INSTANCE_NUMBER.p());
            BUILD_INSTANCE_NUMBER_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_NUMBER.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionBoolI32None {
    #[inline]
    pub unsafe fn build_f64(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F64_I32_GUARD.begin() {
            CFunctionInfoImplBoolI32::construct::<TypeInfoHelperBool, TypeInfoHelperF64, TypeInfoHelperI32>(
                BUILD_INSTANCE_F64_I32.p(),
            );
            BUILD_INSTANCE_F64_I32_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F64_I32.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionBoolIsizeNone {
    #[inline]
    pub unsafe fn build_f64(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F64_ISIZE_GUARD.begin() {
            CFunctionInfoImplBoolIsize::construct::<TypeInfoHelperBool, TypeInfoHelperF64, TypeInfoHelperIsize>(
                BUILD_INSTANCE_F64_ISIZE.p(),
            );
            BUILD_INSTANCE_F64_ISIZE_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F64_ISIZE.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionBoolU32None {
    #[inline]
    pub unsafe fn build_f64(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F64_U32_GUARD.begin() {
            CFunctionInfoImplBoolU32::construct::<TypeInfoHelperBool, TypeInfoHelperF64, TypeInfoHelperU32>(
                BUILD_INSTANCE_F64_U32.p(),
            );
            BUILD_INSTANCE_F64_U32_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F64_U32.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionBoolUsizeNone {
    #[inline]
    pub unsafe fn build_f64(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F64_USIZE_GUARD.begin() {
            CFunctionInfoImplBoolUsize::construct::<TypeInfoHelperBool, TypeInfoHelperF64, TypeInfoHelperUsize>(
                BUILD_INSTANCE_F64_USIZE.p(),
            );
            BUILD_INSTANCE_F64_USIZE_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F64_USIZE.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionObjectU32Bool {
    #[inline]
    pub unsafe fn build_u32_bool_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_U32_BIGINT_GUARD.begin() {
            CFunctionInfoImplObjectU32Bool::construct::<TypeInfoHelperBool, TypeInfoHelperObject, TypeInfoHelperU32>(
                BUILD_INSTANCE_U32_BIGINT.p(),
            );
            BUILD_INSTANCE_U32_BIGINT_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_U32_BIGINT.p() as *const CFunctionInfo));
            *v
        }
    }

    #[inline]
    pub unsafe fn build_u32_bool_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_U32_NUMBER_GUARD.begin() {
            CFunctionInfoImplObjectU32Bool_2::construct::<TypeInfoHelperBool, TypeInfoHelperObject, TypeInfoHelperU32>(
                BUILD_INSTANCE_U32_NUMBER.p(),
            );
            BUILD_INSTANCE_U32_NUMBER_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_U32_NUMBER.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionObjectValueBool {
    #[inline]
    pub unsafe fn build_value_bool_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_VALUE_BIGINT_BOOL_GUARD.begin() {
            CFunctionInfoImplObjectValueBool::construct::<TypeInfoHelperBool, TypeInfoHelperObject, TypeInfoHelperValue>(
                BUILD_INSTANCE_VALUE_BIGINT_BOOL.p(),
            );
            BUILD_INSTANCE_VALUE_BIGINT_BOOL_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_VALUE_BIGINT_BOOL.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_value_bool_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_VALUE_NUMBER_BOOL_GUARD.begin() {
            CFunctionInfoImplObjectValueBool_2::construct::<
                TypeInfoHelperBool,
                TypeInfoHelperObject,
                TypeInfoHelperValue,
            >(BUILD_INSTANCE_VALUE_NUMBER_BOOL.p());
            BUILD_INSTANCE_VALUE_NUMBER_BOOL_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_VALUE_NUMBER_BOOL.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionBoolVoid {
    #[inline]
    pub unsafe fn build_void_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_VOID_BIGINT_BOOL_GUARD.begin() {
            CFunctionInfoImplBoolVoidBigInt::construct::<
                TypeInfoHelperBool,
                TypeInfoHelperVoidPtr,
                TypeInfoHelperVoidPtr,
            >(BUILD_INSTANCE_VOID_BIGINT_BOOL.p());
            BUILD_INSTANCE_VOID_BIGINT_BOOL_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_VOID_BIGINT_BOOL.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_void_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_VOID_NUMBER_BOOL_GUARD.begin() {
            CFunctionInfoImplBoolVoidNumber::construct::<
                TypeInfoHelperBool,
                TypeInfoHelperVoidPtr,
                TypeInfoHelperVoidPtr,
            >(BUILD_INSTANCE_VOID_NUMBER_BOOL.p());
            BUILD_INSTANCE_VOID_NUMBER_BOOL_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_VOID_NUMBER_BOOL.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionI32 {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_BOOL_I32_GUARD.begin() {
            CFunctionInfoImplI32::construct::<TypeInfoHelperI32>(BUILD_INSTANCE_BOOL_I32.p());
            BUILD_INSTANCE_BOOL_I32_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_BOOL_I32.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionIsize {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_BOOL_ISIZE_GUARD.begin() {
            CFunctionInfoImplIsize::construct::<TypeInfoHelperIsize>(BUILD_INSTANCE_BOOL_ISIZE.p());
            BUILD_INSTANCE_BOOL_ISIZE_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_BOOL_ISIZE.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionU32 {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_BOOL_U32_GUARD.begin() {
            CFunctionInfoImplU32::construct::<TypeInfoHelperU32>(BUILD_INSTANCE_BOOL_U32.p());
            BUILD_INSTANCE_BOOL_U32_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_BOOL_U32.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionUsize {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_BOOL_USIZE_GUARD.begin() {
            CFunctionInfoImplUsize::construct::<TypeInfoHelperUsize>(BUILD_INSTANCE_BOOL_USIZE.p());
            BUILD_INSTANCE_BOOL_USIZE_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_BOOL_USIZE.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionF32CTypeInfoBuilderFastApiCallbackOptions {
    #[inline]
    pub unsafe fn build_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_F32_BIGINT_GUARD.begin() {
            CFunctionInfoImplF32CTypeInfoBuilderBigIntFastApiCallbackOptions::construct::<
                TypeInfoHelperF64,
                TypeInfoHelperU32,
                TypeInfoHelperIsize,
                TypeInfoHelperUsize,
                TypeInfoHelperF32,
                TypeInfoHelperF64,
            >(BUILD_INSTANCE_I32_F32_BIGINT_2.p());
            BUILD_INSTANCE_I32_F32_BIGINT_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_I32_F32_BIGINT_2.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_F32_NUMBER_GUARD.begin() {
            CFunctionInfoImplF32CTypeInfoBuilderNumberFastApiCallbackOptions::construct::<
                TypeInfoHelperF64,
                TypeInfoHelperU32,
                TypeInfoHelperIsize,
                TypeInfoHelperUsize,
                TypeInfoHelperF32,
                TypeInfoHelperF64,
            >(BUILD_INSTANCE_I32_F32_NUMBER_2.p());
            BUILD_INSTANCE_I32_F32_NUMBER_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_I32_F32_NUMBER_2.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionF32CTypeInfoBuilder {
    #[inline]
    pub unsafe fn build_usize_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_F32_BIGINT_2_GUARD.begin() {
            CFunctionInfoImplF32CTypeInfoBuilderBigInt::construct::<
                TypeInfoHelperF64,
                TypeInfoHelperU32,
                TypeInfoHelperIsize,
                TypeInfoHelperUsize,
                TypeInfoHelperF32,
                TypeInfoHelperF64,
            >(BUILD_INSTANCE_I32_F32_BIGINT.p());
            BUILD_INSTANCE_I32_F32_BIGINT_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_I32_F32_BIGINT.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_usize_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_F32_NUMBER_2_GUARD.begin() {
            CFunctionInfoImplF32CTypeInfoBuilderNumber::construct::<
                TypeInfoHelperF64,
                TypeInfoHelperU32,
                TypeInfoHelperIsize,
                TypeInfoHelperUsize,
                TypeInfoHelperF32,
                TypeInfoHelperF64,
            >(BUILD_INSTANCE_I32_F32_NUMBER.p());
            BUILD_INSTANCE_I32_F32_NUMBER_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_I32_F32_NUMBER.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionObjectObjectF64 {
    #[inline]
    pub unsafe fn build_object_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_OBJECT_BIGINT_F64_GUARD.begin() {
            CFunctionInfoImplObjectObjectBigInt::construct::<
                TypeInfoHelperF64,
                TypeInfoHelperObject,
                TypeInfoHelperObject,
            >(BUILD_INSTANCE_OBJECT_BIGINT_F64.p());
            BUILD_INSTANCE_OBJECT_BIGINT_F64_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_OBJECT_BIGINT_F64.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_object_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_OBJECT_NUMBER_F64_GUARD.begin() {
            CFunctionInfoImplObjectObjectNumber::construct::<
                TypeInfoHelperF64,
                TypeInfoHelperObject,
                TypeInfoHelperObject,
            >(BUILD_INSTANCE_OBJECT_NUMBER_F64.p());
            BUILD_INSTANCE_OBJECT_NUMBER_F64_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_OBJECT_NUMBER_F64.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionObjectValueF64 {
    #[inline]
    pub unsafe fn build_value_f64_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_VALUE_BIGINT_F64_GUARD.begin() {
            CFunctionInfoImplObjectValueF64::construct::<TypeInfoHelperF64, TypeInfoHelperObject, TypeInfoHelperValue>(
                BUILD_INSTANCE_VALUE_BIGINT_F64.p(),
            );
            BUILD_INSTANCE_VALUE_BIGINT_F64_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_VALUE_BIGINT_F64.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_value_f64_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_VALUE_NUMBER_F64_GUARD.begin() {
            CFunctionInfoImplObjectValueF64_2::construct::<TypeInfoHelperF64, TypeInfoHelperObject, TypeInfoHelperValue>(
                BUILD_INSTANCE_VALUE_NUMBER_F64.p(),
            );
            BUILD_INSTANCE_VALUE_NUMBER_F64_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_VALUE_NUMBER_F64.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionU32CTypeInfoBuilderNone {
    #[inline]
    pub unsafe fn build_none(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_U32_2_GUARD.begin() {
            CFunctionInfoImplU32CTypeInfoBuilderNone::construct::<
                TypeInfoHelperI32,
                TypeInfoHelperI32,
                TypeInfoHelperI32,
                TypeInfoHelperU32,
                TypeInfoHelperU32,
                TypeInfoHelperFastApiCallbackOptions,
            >(BUILD_INSTANCE_I32_U32_3.p());
            BUILD_INSTANCE_I32_U32_2_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_I32_U32_3.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsU32 {
    #[inline]
    pub unsafe fn build_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_U32_FAST_API_CALLBACK_OPTIONS_GUARD.begin() {
            CFunctionInfoImplU32CTypeInfoBuilderFastApiCallbackOptionsBigInt::construct::<
                TypeInfoHelperI32,
                TypeInfoHelperI32,
                TypeInfoHelperI32,
                TypeInfoHelperU32,
                TypeInfoHelperU32,
                TypeInfoHelperU32,
            >(BUILD_INSTANCE_I32_U32_FAST_API_CALLBACK_OPTIONS_2.p());
            BUILD_INSTANCE_I32_U32_FAST_API_CALLBACK_OPTIONS_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_I32_U32_FAST_API_CALLBACK_OPTIONS_2.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_U32_FAST_API_CALLBACK_OPTIONS_2_GUARD.begin() {
            CFunctionInfoImplU32CTypeInfoBuilderFastApiCallbackOptionsNumber::construct::<
                TypeInfoHelperI32,
                TypeInfoHelperI32,
                TypeInfoHelperI32,
                TypeInfoHelperU32,
                TypeInfoHelperU32,
                TypeInfoHelperU32,
            >(BUILD_INSTANCE_I32_U32_FAST_API_CALLBACK_OPTIONS.p());
            BUILD_INSTANCE_I32_U32_FAST_API_CALLBACK_OPTIONS_2_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_I32_U32_FAST_API_CALLBACK_OPTIONS.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionU32CTypeInfoBuilder {
    #[inline]
    pub unsafe fn build_u32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_U32_3_GUARD.begin() {
            CFunctionInfoImplU32CTypeInfoBuilderBigInt::construct::<
                TypeInfoHelperI32,
                TypeInfoHelperI32,
                TypeInfoHelperI32,
                TypeInfoHelperU32,
                TypeInfoHelperU32,
                TypeInfoHelperFastApiCallbackOptions,
            >(BUILD_INSTANCE_I32_U32_2.p());
            BUILD_INSTANCE_I32_U32_3_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_I32_U32_2.p() as *const CFunctionInfo));
            *v
        }
    }

    #[inline]
    pub unsafe fn build_u32_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_U32_GUARD.begin() {
            CFunctionInfoImplU32CTypeInfoBuilderNumber::construct::<
                TypeInfoHelperI32,
                TypeInfoHelperI32,
                TypeInfoHelperI32,
                TypeInfoHelperU32,
                TypeInfoHelperU32,
                TypeInfoHelperFastApiCallbackOptions,
            >(BUILD_INSTANCE_I32_U32.p());
            BUILD_INSTANCE_I32_U32_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_I32_U32.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionI32FastApiCallbackOptions {
    #[inline]
    pub unsafe fn build_i32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_BIGINT_GUARD.begin() {
            CFunctionInfoImplI32FastApiCallbackOptionsBigInt::construct::<
                TypeInfoHelperI32,
                TypeInfoHelperI32,
                TypeInfoHelperU32,
            >(BUILD_INSTANCE_I32_BIGINT.p());
            BUILD_INSTANCE_I32_BIGINT_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_I32_BIGINT.p() as *const CFunctionInfo));
            *v
        }
    }

    #[inline]
    pub unsafe fn build_i32_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_I32_NUMBER_GUARD.begin() {
            CFunctionInfoImplI32FastApiCallbackOptionsNumber::construct::<
                TypeInfoHelperI32,
                TypeInfoHelperI32,
                TypeInfoHelperU32,
            >(BUILD_INSTANCE_I32_NUMBER.p());
            BUILD_INSTANCE_I32_NUMBER_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_I32_NUMBER.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsRefI32 {
    #[inline]
    pub unsafe fn build_fast_api_callback_options_i32_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_I32_GUARD.begin() {
            CFunctionInfoImplFastApiCallbackOptionsRefI32BigInt::construct::<
                TypeInfoHelperI32,
                TypeInfoHelperObject,
                TypeInfoHelperFastApiCallbackOptions,
            >(BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_I32.p());
            BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_I32_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_I32.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_fast_api_callback_options_i32_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_I32_GUARD.begin() {
            CFunctionInfoImplFastApiCallbackOptionsRefI32Number::construct::<
                TypeInfoHelperI32,
                TypeInfoHelperObject,
                TypeInfoHelperFastApiCallbackOptions,
            >(BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_I32.p());
            BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_I32_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_I32.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionIsizeIsize {
    #[inline]
    pub unsafe fn build_isize_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_ISIZE_BIGINT_GUARD.begin() {
            CFunctionInfoImplIsizeBigIntIsize::construct::<TypeInfoHelperIsize, TypeInfoHelperIsize, TypeInfoHelperIsize>(
                BUILD_INSTANCE_ISIZE_BIGINT.p(),
            );
            BUILD_INSTANCE_ISIZE_BIGINT_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_ISIZE_BIGINT.p() as *const CFunctionInfo));
            *v
        }
    }

    #[inline]
    pub unsafe fn build_isize_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_ISIZE_NUMBER_GUARD.begin() {
            CFunctionInfoImplIsizeNumberIsize::construct::<TypeInfoHelperIsize, TypeInfoHelperIsize, TypeInfoHelperIsize>(
                BUILD_INSTANCE_ISIZE_NUMBER.p(),
            );
            BUILD_INSTANCE_ISIZE_NUMBER_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_ISIZE_NUMBER.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionUsizeUsize {
    #[inline]
    pub unsafe fn build_usize_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_USIZE_BIGINT_GUARD.begin() {
            CFunctionInfoImplUsizeBigIntUsize::construct::<TypeInfoHelperUsize, TypeInfoHelperUsize, TypeInfoHelperUsize>(
                BUILD_INSTANCE_USIZE_BIGINT.p(),
            );
            BUILD_INSTANCE_USIZE_BIGINT_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_USIZE_BIGINT.p() as *const CFunctionInfo));
            *v
        }
    }

    #[inline]
    pub unsafe fn build_usize_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_USIZE_NUMBER_GUARD.begin() {
            CFunctionInfoImplUsizeNumberUsize::construct::<TypeInfoHelperUsize, TypeInfoHelperUsize, TypeInfoHelperUsize>(
                BUILD_INSTANCE_USIZE_NUMBER.p(),
            );
            BUILD_INSTANCE_USIZE_NUMBER_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_USIZE_NUMBER.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionFastApiCallbackOptionsRefVoidPtrCTypeInfoBuilder {
    #[inline]
    pub unsafe fn build_fast_api_callback_options_void_ptr_c_type_info_builder_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_VOID_GUARD.begin() {
            CFunctionInfoImplFastApiCallbackOptionsRefVoidPtrCTypeInfoBuilderBigInt::construct::<
                TypeInfoHelperVoidPtr,
                TypeInfoHelperObject,
                TypeInfoHelperFastApiCallbackOptions,
            >(BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_VOID.p());
            BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_VOID_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_VOID.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_fast_api_callback_options_void_ptr_c_type_info_builder_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_VOID_GUARD.begin() {
            CFunctionInfoImplFastApiCallbackOptionsRefVoidPtrCTypeInfoBuilderNumber::construct::<
                TypeInfoHelperVoidPtr,
                TypeInfoHelperObject,
                TypeInfoHelperFastApiCallbackOptions,
            >(BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_VOID.p());
            BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_VOID_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_VOID.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionObjectVoid {
    #[inline]
    pub unsafe fn build_void_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_VOID_BIGINT_VOID_GUARD.begin() {
            CFunctionInfoImplObjectVoidBigInt::construct::<
                TypeInfoHelperVoidPtr,
                TypeInfoHelperObject,
                TypeInfoHelperVoidPtr,
            >(BUILD_INSTANCE_VOID_BIGINT_VOID.p());
            BUILD_INSTANCE_VOID_BIGINT_VOID_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_VOID_BIGINT_VOID.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_void_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_VOID_NUMBER_VOID_GUARD.begin() {
            CFunctionInfoImplObjectVoidNumber::construct::<
                TypeInfoHelperVoidPtr,
                TypeInfoHelperObject,
                TypeInfoHelperVoidPtr,
            >(BUILD_INSTANCE_VOID_NUMBER_VOID.p());
            BUILD_INSTANCE_VOID_NUMBER_VOID_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_VOID_NUMBER_VOID.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionVoid {
    #[inline]
    pub unsafe fn build_fast_one_byte_string_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BIGINT_GUARD.begin() {
            CFunctionInfoImplVoidBigInt::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperFastOneByteString,
                TypeInfoHelperObject,
            >(BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BIGINT.p());
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BIGINT_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BIGINT.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_fast_one_byte_string_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_FAST_ONE_BYTE_STRING_NUMBER_GUARD.begin() {
            CFunctionInfoImplVoidNumber::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperFastOneByteString,
                TypeInfoHelperObject,
            >(BUILD_INSTANCE_FAST_ONE_BYTE_STRING_NUMBER.p());
            BUILD_INSTANCE_FAST_ONE_BYTE_STRING_NUMBER_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_FAST_ONE_BYTE_STRING_NUMBER.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionObjectF64Void {
    #[inline]
    pub unsafe fn build_f64_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F64_FAST_API_CALLBACK_OPTIONS_GUARD.begin() {
            CFunctionInfoImplObjectF64Number_2::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperF64>(
                BUILD_INSTANCE_F64_FAST_API_CALLBACK_OPTIONS.p(),
            );
            BUILD_INSTANCE_F64_FAST_API_CALLBACK_OPTIONS_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct(
                    (*this).fn_,
                    BUILD_INSTANCE_F64_FAST_API_CALLBACK_OPTIONS.p() as *const CFunctionInfo
                )
            );
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionObjectF32Void {
    #[inline]
    pub unsafe fn build_f32_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_F32_GUARD.begin() {
            CFunctionInfoImplObjectF32Number_2::construct::<TypeInfoHelperVoid, TypeInfoHelperObject, TypeInfoHelperF32>(
                BUILD_INSTANCE_F32.p(),
            );
            BUILD_INSTANCE_F32_GUARD.end();
        }
        {
            rt::local!(v = CFunction::construct((*this).fn_, BUILD_INSTANCE_F32.p() as *const CFunctionInfo));
            *v
        }
    }
}

impl CFunctionBuilderWithFunctionObjectObjectVoid {
    #[inline]
    pub unsafe fn build_object_bigint(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_OBJECT_BIGINT_VOID_GUARD.begin() {
            CFunctionInfoImplObjectObjectBigInt_2::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperObject,
                TypeInfoHelperObject,
            >(BUILD_INSTANCE_OBJECT_BIGINT_VOID.p());
            BUILD_INSTANCE_OBJECT_BIGINT_VOID_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_OBJECT_BIGINT_VOID.p() as *const CFunctionInfo)
            );
            *v
        }
    }

    #[inline]
    pub unsafe fn build_object_number(this: *mut Self) -> CFunction {
        if BUILD_INSTANCE_OBJECT_NUMBER_VOID_GUARD.begin() {
            CFunctionInfoImplObjectObjectNumber_2::construct::<
                TypeInfoHelperVoid,
                TypeInfoHelperObject,
                TypeInfoHelperObject,
            >(BUILD_INSTANCE_OBJECT_NUMBER_VOID.p());
            BUILD_INSTANCE_OBJECT_NUMBER_VOID_GUARD.end();
        }
        {
            rt::local!(
                v = CFunction::construct((*this).fn_, BUILD_INSTANCE_OBJECT_NUMBER_VOID.p() as *const CFunctionInfo)
            );
            *v
        }
    }
}

pub static BUILD_INSTANCE_USIZE_BIGINT: rt::Global<CFunctionInfoImplUsizeBigIntUsize> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F32: rt::Global<CFunctionInfoImplObjectF32Number_2> = rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_U32: rt::Global<CFunctionInfoImplU32> = rt::Global::zeroed();

pub static BUILD_INSTANCE_VALUE_BIGINT_BOOL: rt::Global<CFunctionInfoImplObjectValueBool> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_F32_BIGINT: rt::Global<CFunctionInfoImplF32CTypeInfoBuilderBigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_BIGINT: rt::Global<CFunctionInfoImplObject_2<{ Int64Representation::BigInt as u8 }>> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_U32_NUMBER: rt::Global<CFunctionInfoImplObjectU32Bool_2> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_F32_BIGINT_2: rt::Global<
    CFunctionInfoImplF32CTypeInfoBuilderBigIntFastApiCallbackOptions,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_I32: rt::Global<CFunctionInfoImplBoolI32> = rt::Global::zeroed();

pub static BUILD_INSTANCE_VALUE_BIGINT_F64: rt::Global<CFunctionInfoImplObjectValueF64> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_F32_NUMBER_2: rt::Global<
    CFunctionInfoImplF32CTypeInfoBuilderNumberFastApiCallbackOptions,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_USIZE: rt::Global<CFunctionInfoImplBoolUsize> = rt::Global::zeroed();

pub static BUILD_INSTANCE_NUMBER: rt::Global<CFunctionInfoImplObject_2<{ Int64Representation::Number as u8 }>> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_U32_FAST_API_CALLBACK_OPTIONS: rt::Global<
    CFunctionInfoImplU32CTypeInfoBuilderFastApiCallbackOptionsNumber,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_OBJECT_NUMBER_VOID: rt::Global<CFunctionInfoImplObjectObjectNumber_2> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_U32_3: rt::Global<CFunctionInfoImplU32CTypeInfoBuilderNone> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_I32: rt::Global<
    CFunctionInfoImplFastApiCallbackOptionsRefI32BigInt,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_ISIZE_BIGINT: rt::Global<CFunctionInfoImplIsizeBigIntIsize> = rt::Global::zeroed();

pub static BUILD_INSTANCE_OBJECT_NUMBER_F64: rt::Global<CFunctionInfoImplObjectObjectNumber> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_F32_NUMBER: rt::Global<CFunctionInfoImplF32CTypeInfoBuilderNumber> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_U32: rt::Global<CFunctionInfoImplU32CTypeInfoBuilderNumber> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_BIGINT: rt::Global<CFunctionInfoImplI32FastApiCallbackOptionsBigInt> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_VOID_NUMBER_VOID: rt::Global<CFunctionInfoImplObjectVoidNumber> = rt::Global::zeroed();

pub static BUILD_INSTANCE_VALUE_NUMBER_F64: rt::Global<CFunctionInfoImplObjectValueF64_2> = rt::Global::zeroed();

pub static BUILD_INSTANCE_ISIZE_NUMBER: rt::Global<CFunctionInfoImplIsizeNumberIsize> = rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_I32: rt::Global<CFunctionInfoImplI32> = rt::Global::zeroed();

pub static BUILD_INSTANCE_OBJECT_BIGINT_VOID: rt::Global<CFunctionInfoImplObjectObjectBigInt_2> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_U32: rt::Global<CFunctionInfoImplBoolU32> = rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_ISIZE: rt::Global<CFunctionInfoImplIsize> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_I32: rt::Global<
    CFunctionInfoImplFastApiCallbackOptionsRefI32Number,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_VOID: rt::Global<
    CFunctionInfoImplFastApiCallbackOptionsRefVoidPtrCTypeInfoBuilderBigInt,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_VOID_BIGINT_BOOL: rt::Global<CFunctionInfoImplBoolVoidBigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_U32_BIGINT: rt::Global<CFunctionInfoImplObjectU32Bool> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_FAST_API_CALLBACK_OPTIONS: rt::Global<CFunctionInfoImplObjectF64Number_2> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_VOID_BIGINT_VOID: rt::Global<CFunctionInfoImplObjectVoidBigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_FAST_API_CALLBACK_OPTIONS_NUMBER: rt::Global<
    CFunctionInfoImplFastApiCallbackOptionsRefCTypeInfoBuilder<{ Int64Representation::Number as u8 }>,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_U32_U32_2: rt::Global<
    CFunctionInfoImplU32CTypeInfoBuilderU32<{ Int64Representation::BigInt as u8 }>,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_FAST_API_CALLBACK_OPTIONS_BIGINT: rt::Global<
    CFunctionInfoImplFastApiCallbackOptionsRefCTypeInfoBuilder<{ Int64Representation::BigInt as u8 }>,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_OBJECT_BIGINT_F64: rt::Global<CFunctionInfoImplObjectObjectBigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BIGINT: rt::Global<CFunctionInfoImplVoidBigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_VOID: rt::Global<
    CFunctionInfoImplFastApiCallbackOptionsRefVoidPtrCTypeInfoBuilderNumber,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_F64_ISIZE: rt::Global<CFunctionInfoImplBoolIsize> = rt::Global::zeroed();

pub static BUILD_INSTANCE_VOID_NUMBER_BOOL: rt::Global<CFunctionInfoImplBoolVoidNumber> = rt::Global::zeroed();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_NUMBER: rt::Global<CFunctionInfoImplVoidNumber> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_NUMBER: rt::Global<CFunctionInfoImplI32FastApiCallbackOptionsNumber> =
    rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_U32_FAST_API_CALLBACK_OPTIONS_2: rt::Global<
    CFunctionInfoImplU32CTypeInfoBuilderFastApiCallbackOptionsBigInt,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_USIZE_NUMBER: rt::Global<CFunctionInfoImplUsizeNumberUsize> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_U32_U32: rt::Global<
    CFunctionInfoImplU32CTypeInfoBuilderU32<{ Int64Representation::Number as u8 }>,
> = rt::Global::zeroed();

pub static BUILD_INSTANCE_BOOL_USIZE: rt::Global<CFunctionInfoImplUsize> = rt::Global::zeroed();

pub static BUILD_INSTANCE_VALUE_NUMBER_BOOL: rt::Global<CFunctionInfoImplObjectValueBool_2> = rt::Global::zeroed();

pub static BUILD_INSTANCE_I32_U32_2: rt::Global<CFunctionInfoImplU32CTypeInfoBuilderBigInt> = rt::Global::zeroed();

pub static BUILD_INSTANCE_VALUE_NUMBER_BOOL_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_U32_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_VOID_BIGINT_BOOL_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_U32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_U32_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_F32_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_F32_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F64_U32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_U32_U32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F64_FAST_API_CALLBACK_OPTIONS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_OBJECT_BIGINT_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_BOOL_USIZE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_ISIZE_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_USIZE_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_U32_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_VOID_NUMBER_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_U32_U32_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_U32_3_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F64_I32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_ISIZE_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F64_USIZE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_OBJECT_NUMBER_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_F32_BIGINT_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_U32_FAST_API_CALLBACK_OPTIONS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_FAST_API_CALLBACK_OPTIONS_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_VOID_BIGINT_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_USIZE_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_BIGINT_I32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_BOOL_I32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_I32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_OBJECT_NUMBER_F64_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_BOOL_ISIZE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_OBJECT_BIGINT_F64_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F64_ISIZE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_BOOL_U32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_U32_FAST_API_CALLBACK_OPTIONS_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_BIGINT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_API_CALLBACK_OPTIONS_NUMBER_VOID_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_VALUE_BIGINT_F64_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_F32_NUMBER_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_F32_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_VALUE_NUMBER_F64_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_VOID_NUMBER_BOOL_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_FAST_ONE_BYTE_STRING_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_I32_FAST_API_CALLBACK_OPTIONS_NUMBER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static BUILD_INSTANCE_VALUE_BIGINT_BOOL_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CFunctionBuilder {
    #[inline]
    pub unsafe fn fn_i32_f64_fast_api_callback_options(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64, *mut FastApiCallbackOptions) -> f64>,
    ) -> CFunctionBuilderWithFunctionF32CTypeInfoBuilderFastApiCallbackOptions {
        CFunctionBuilderWithFunctionF32CTypeInfoBuilderFastApiCallbackOptions::new(rt::fn_address_with(
            fn_,
            rt::Signature::new(8, 0b1100000, true),
        ) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn fn_i32_f64_fn(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, u32, isize, usize, f32, f64) -> f64>,
    ) -> CFunctionBuilderWithFunctionF32CTypeInfoBuilder {
        CFunctionBuilderWithFunctionF32CTypeInfoBuilder::new(rt::fn_address_with(
            fn_,
            rt::Signature::new(7, 0b1100000, true),
        ) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn fn_i32_fn(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, u32, isize, usize, *mut FastApiCallbackOptions) -> f64>,
    ) -> CFunctionBuilderWithFunctionFastApiCallbackOptionsRefCTypeInfoBuilder {
        CFunctionBuilderWithFunctionFastApiCallbackOptionsRefCTypeInfoBuilder::new(rt::fn_address_with(
            fn_,
            rt::Signature::new(6, 0, true),
        ) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn fn_i32_u32_u32(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
    ) -> CFunctionBuilderWithFunctionU32CTypeInfoBuilderU32 {
        CFunctionBuilderWithFunctionU32CTypeInfoBuilderU32::new(rt::fn_address_with(
            fn_,
            rt::Signature::new(10, 0, false),
        ) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn fn_i32_u32_fast_api_callback_options(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
    ) -> CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsU32 {
        CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsU32::new(rt::fn_address_with(
            fn_,
            rt::Signature::new(8, 0, false),
        ) as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn fn_i32_fast_api_callback_options(
        this: *mut Self,
        fn_: Option<unsafe fn(usize, i32, i32, i32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
    ) -> CFunctionBuilderWithFunctionU32CTypeInfoBuilder {
        CFunctionBuilderWithFunctionU32CTypeInfoBuilder::new(
            rt::fn_address_with(fn_, rt::Signature::new(7, 0, false)) as *const rt::c_void
        )
    }
}

impl CFunctionArgUnwrap_13 {
    pub unsafe fn make_fn(
        func: Option<unsafe fn(usize, i32, u32, isize, usize, *mut FastApiCallbackOptions) -> f64>,
        int64_rep: Int64Representation,
    ) -> CFunction {
        if matches!(int64_rep, Int64Representation::Number) {
            return CFunctionBuilderWithFunctionFastApiCallbackOptionsRefCTypeInfoBuilder::build_number(
                &mut CFunctionBuilder::fn_i32_fn(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunctionFastApiCallbackOptionsRefCTypeInfoBuilder::build_bigint(
            &mut CFunctionBuilder::fn_i32_fn(&mut CFunctionBuilder::new(), func),
        )
    }
}

impl CFunctionArgUnwrap_20 {
    pub unsafe fn make_fn(
        func: Option<unsafe fn(usize, i32, i32, i32, u32, u32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32>,
        int64_rep: Int64Representation,
    ) -> CFunction {
        if matches!(int64_rep, Int64Representation::Number) {
            return CFunctionBuilderWithFunctionU32CTypeInfoBuilderU32::build_number(
                &mut CFunctionBuilder::fn_i32_u32_u32(&mut CFunctionBuilder::new(), func),
            );
        }
        CFunctionBuilderWithFunctionU32CTypeInfoBuilderU32::build_bigint(&mut CFunctionBuilder::fn_i32_u32_u32(
            &mut CFunctionBuilder::new(),
            func,
        ))
    }
}
